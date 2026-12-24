"""Does a larger or differently shaped value network predict the winner better from the same positions?

python compare.py --data DIR [--models small,wide,...] [--epochs 4] [--limit N] [--minutes 0] [--out DIR]
DIR holds test.bin.gz and train*.bin.gz from core/src/bin/dump.rs. Every model sees the same training
positions. The last 5% of the training games choose the checkpoint; test games are read once per model.
Results are appended to OUT/results.json after each model, and a finished model is not trained again.
"""
import argparse, glob, gzip, json, math, os, time
import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

NT, REC = 53, 127
VALUE = [i % 13 + 1 for i in range(52)] + [30]


def load(paths):
    raw = b"".join(gzip.open(p, "rb").read() for p in paths)
    a = np.frombuffer(raw, np.uint8).reshape(-1, REC)
    # Games are numbered from 0 in every file: make the numbers unique across files.
    n = [len(gzip.open(p, "rb").read()) // REC for p in paths] if len(paths) > 1 else [len(a)]
    game = a[:, 123:127].copy().view("<u4").ravel().astype(np.int64) + np.repeat(np.arange(len(n)), n) * 10_000_000
    return torch.from_numpy(a.copy()), torch.from_numpy(game)


def split_fields(b):
    b = b.long()
    hand, table = b[:, :NT], b[:, NT:2 * NT]
    byte = b[:, 113:121]
    singles = torch.stack([(byte[:, t // 8] >> (t % 8)) & 1 for t in range(NT)], 1)
    return hand, table, b[:, 106:113], singles, b[:, 121].float() / 2


def one(x, n):
    return F.one_hot(x.clamp(0, n - 1), n).float()


def scalars(hand, table, s, singles):
    """The non-tile inputs of core/src/net.rs, in the same order."""
    opp, bag, opened, opp_opened, passes, streak, left = s.unbind(1)
    unseen = 2 - hand - table
    n = hand.sum(1)
    mine = ((hand >= 1) & (singles == 1)).sum(1)
    theirs = (unseen * singles).sum(1)
    pen = (hand * torch.tensor(VALUE, device=hand.device)).sum(1)
    low_bag = one(bag, 8) * (bag < 8).float()[:, None]
    return torch.cat([one(opp, 21), one(n, 21), one(bag // 4, 21), low_bag, opened[:, None].float(), opp_opened[:, None].float(),
                      one(passes, 3), one(pen // 10, 21), one(streak, 6), one(n - mine, 21),
                      one(theirs * 26 // (opp + bag).clamp(min=1), 27), one(left, 21)], 1)


def tile_inputs(hand, table, singles):
    u = 2 - hand - table
    f = [hand >= 1, hand == 2, u >= 1, u == 2, (singles == 1) & (hand >= 1), (singles == 1) & (u >= 1)]
    return torch.stack([x.float() for x in f], 1)  # [batch, 6, 53]


class MLP(nn.Module):
    def __init__(self, sizes):
        super().__init__()
        d, layers = 6 * NT + 172, []
        for h in sizes:
            layers += [nn.Linear(d, h), nn.ReLU()]
            d = h
        self.net = nn.Sequential(*layers, nn.Linear(d, 1))

    def forward(self, hand, table, s, singles):
        return self.net(torch.cat([tile_inputs(hand, table, singles).flatten(1), scalars(hand, table, s, singles)], 1))[:, 0]


class Residual(nn.Module):
    def __init__(self, d, blocks):
        super().__init__()
        self.inp = nn.Linear(6 * NT + 172, d)
        self.blocks = nn.ModuleList(nn.Sequential(nn.LayerNorm(d), nn.Linear(d, d), nn.GELU(), nn.Linear(d, d)) for _ in range(blocks))
        self.out = nn.Sequential(nn.LayerNorm(d), nn.Linear(d, 1))

    def forward(self, hand, table, s, singles):
        x = self.inp(torch.cat([tile_inputs(hand, table, singles).flatten(1), scalars(hand, table, s, singles)], 1))
        for b in self.blocks:
            x = x + b(x)
        return self.out(x)[:, 0]


class Attention(nn.Module):
    def __init__(self, d, heads):
        super().__init__()
        self.heads, self.norm, self.qkv, self.out = heads, nn.LayerNorm(d), nn.Linear(d, 3 * d), nn.Linear(d, d)

    def forward(self, x):
        b, n, d = x.shape
        q, k, v = self.qkv(self.norm(x)).view(b, n, 3, self.heads, d // self.heads).permute(2, 0, 3, 1, 4)
        return x + self.out(F.scaled_dot_product_attention(q, k, v).transpose(1, 2).reshape(b, n, d))


class Axial(nn.Module):
    """4 x 13 tile grid. Attention along a colour (runs), then along a value (groups), each together with
    two global tokens (counts, jokers). No colour embedding, so the network treats all colours alike."""

    def __init__(self, d, layers, heads):
        super().__init__()
        self.tile, self.rank = nn.Linear(6, d), nn.Parameter(torch.randn(13, d) * 0.02)
        self.glob, self.joker = nn.Linear(172, d), nn.Linear(6, d)
        self.runs = nn.ModuleList(Attention(d, heads) for _ in range(layers))
        self.groups = nn.ModuleList(Attention(d, heads) for _ in range(layers))
        self.ff = nn.ModuleList(nn.Sequential(nn.LayerNorm(d), nn.Linear(d, 4 * d), nn.GELU(), nn.Linear(4 * d, d)) for _ in range(layers))
        self.out = nn.Sequential(nn.LayerNorm(3 * d), nn.Linear(3 * d, d), nn.GELU(), nn.Linear(d, 1))

    def forward(self, hand, table, s, singles):
        f = tile_inputs(hand, table, singles)
        b = len(f)
        x = self.tile(f[:, :, :52].view(b, 6, 4, 13).permute(0, 2, 3, 1)) + self.rank  # [b, 4, 13, d]
        g = torch.stack([self.glob(scalars(hand, table, s, singles)), self.joker(f[:, :, 52])], 1)  # [b, 2, d]
        d = x.shape[-1]
        for runs, groups, ff in zip(self.runs, self.groups, self.ff):
            y = runs(torch.cat([x.reshape(b * 4, 13, d), g.repeat_interleave(4, 0)], 1))
            x, g = y[:, :13].view(b, 4, 13, d), y[:, 13:].view(b, 4, 2, d).mean(1)
            y = groups(torch.cat([x.transpose(1, 2).reshape(b * 13, 4, d), g.repeat_interleave(13, 0)], 1))
            x, g = y[:, :4].view(b, 13, 4, d).transpose(1, 2), y[:, 4:].view(b, 13, 2, d).mean(1)
            x, g = x + ff(x), g + ff(g)
        return self.out(torch.cat([x.mean((1, 2)), g.flatten(1)], 1))[:, 0]


MODELS = {
    "small": lambda: MLP([192, 32]),  # the size the game uses now
    "wide": lambda: MLP([1024, 128]),
    "deep": lambda: Residual(1024, 4),
    "axial": lambda: Axial(96, 4, 4),
    "axial-large": lambda: Axial(192, 6, 6),
}


def recolour(b):
    """One random colour permutation per row (hand, table and playable bits move together)."""
    p = torch.rand(len(b), 4, device=b.device).argsort(1)
    idx = (p[:, :, None] * 13 + torch.arange(13, device=b.device)).flatten(1)
    idx = torch.cat([idx, torch.full((len(b), 1), 52, device=b.device)], 1)
    hand, table, s, singles, y = split_fields(b)
    return hand.gather(1, idx), table.gather(1, idx), s, singles.gather(1, idx), y


def losses(model, data, dev, amp):
    model.eval()
    out = []
    with torch.no_grad(), torch.autocast(dev, enabled=amp):
        for b in data.split(8192):
            *x, y = split_fields(b.to(dev))
            out.append(F.binary_cross_entropy_with_logits(model(*x).float(), y, reduction="none").cpu())
    model.train()
    return torch.cat(out)


def by_game(x, game):
    """Mean over positions and its standard error with whole games as the unit."""
    _, g = game.unique(return_inverse=True)
    n = torch.bincount(g).double()
    d = torch.bincount(g, weights=(x - x.mean()).double())
    return x.mean().item(), (d.square().sum().sqrt() / n.sum()).item()


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--data", default="data")
    p.add_argument("--out", default="out")
    p.add_argument("--models", default=",".join(MODELS))
    p.add_argument("--epochs", type=float, default=4)
    p.add_argument("--limit", type=int, default=0, help="use only this many training positions")
    p.add_argument("--batch", type=int, default=2048)
    a = p.parse_args()
    dev = "cuda" if torch.cuda.is_available() else "cpu"
    amp = dev == "cuda"
    os.makedirs(a.out, exist_ok=True)
    test, test_game = load([f"{a.data}/test.bin.gz"])
    train, game = load(sorted(glob.glob(f"{a.data}/train*.bin.gz")))
    if a.limit:
        train, game = train[:a.limit], game[:a.limit]
    ids = game.unique()
    held = torch.isin(game, ids[-max(1, len(ids) // 20):])
    valid, train = train[held], train[~held]
    # On the CPU side by default; moved to the GPU when it fits.
    keep = dev if dev == "cuda" and train.numel() < 6e9 else "cpu"
    train = train.to(keep)
    print(f"{dev}: {len(train):,} training, {len(valid):,} validation, {len(test):,} test positions, {len(ids):,} training games", flush=True)
    path = f"{a.out}/results.json"
    done = json.load(open(path)) if os.path.exists(path) else {}
    base = None
    for name in a.models.split(","):
        saved = f"{a.out}/{name}.test.pt"
        if name not in done:
            torch.manual_seed(1)
            model = MODELS[name]().to(dev)
            size = sum(q.numel() for q in model.parameters())
            axial = name.startswith("axial")
            top = 1e-3 if not axial else 5e-4
            opt = torch.optim.AdamW(model.parameters(), lr=top, weight_decay=0.01)
            scaler = torch.amp.GradScaler(dev, enabled=amp)
            steps = max(1, int(a.epochs * len(train) / a.batch))
            check = max(1, steps // 16)
            best, state, t0 = math.inf, None, time.time()
            for step in range(1, steps + 1):
                for g in opt.param_groups:
                    g["lr"] = top * min(1, step / (0.03 * steps + 1)) * (0.02 + 0.98 * 0.5 * (1 + math.cos(math.pi * step / steps)))
                b = train[torch.randint(len(train), (a.batch,), device=keep)].to(dev)
                *x, y = recolour(b)
                with torch.autocast(dev, enabled=amp):
                    loss = F.binary_cross_entropy_with_logits(model(*x).float(), y)
                opt.zero_grad(set_to_none=True)
                scaler.scale(loss).backward()
                scaler.unscale_(opt)
                nn.utils.clip_grad_norm_(model.parameters(), 1.0)
                scaler.step(opt)
                scaler.update()
                if step % check == 0 or step == steps:
                    v = losses(model, valid, dev, amp).mean().item()
                    print(f"  {name} {100 * step // steps}% train {loss.item():.4f} valid {v:.4f} {time.time() - t0:.0f}s", flush=True)
                    if v < best:
                        best, state = v, {k: t.detach().clone() for k, t in model.state_dict().items()}
            seconds = time.time() - t0
            model.load_state_dict(state)
            x = losses(model, test, dev, amp)
            torch.save(x, saved)
            torch.save(state, f"{a.out}/{name}.weights.pt")
            mean, se = by_game(x, test_game)
            done[name] = dict(parameters=size, valid=best, test=mean, test_se=se, seconds=round(seconds), positions=len(train), epochs=a.epochs)
            json.dump(done, open(path, "w"), indent=2)
        x = torch.load(saved)
        base = x if base is None else base
        gain, se = by_game(base - x, test_game)  # paired: the same test positions
        r = done[name]
        print(f"RESULT {name}: {r['parameters']:,} parameters, test loss {r['test']:.4f}, "
              f"better than {a.models.split(',')[0]} by {gain:.4f} +- {1.96 * se:.4f}, {r['seconds']}s", flush=True)


if __name__ == "__main__":
    main()
