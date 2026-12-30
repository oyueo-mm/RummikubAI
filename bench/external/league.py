"""The Elo table of the public AIs: plans the matches, then fits one score per AI. Needs numpy.

Usage: python league.py plan ROUND [SCREEN_DIR] > core/experiments/versus.json   (0 check, 14 screening, 15 table)
       python league.py fit DIR...              DIR holds the unpacked logs, LEFT~RIGHT.jsonl anywhere below it
"""
import json
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np

TOP = ["rival-late", "rival-prove", "web", "adaptive-hoarder"]
REST = ["lab-hoarder", "greedy", "hoarder99", "tactician99", "tactician", "m5", "lab-hybrid", "luvagu", "kenequirosm",
        "marcos-saver", "marcos-net", "marcos-pimc", "monash", "rummi-online", "filiphalys02", "gregorias",
        "ollie-tiles", "ollie-value", "rostskadat", "nachogoro"]
SHARDS = 14
PARALLEL = 8  # the thread that opens later needs the other 8 of our 16 machines
SLOW = "nachogoro"
KNOWN = {"web~rival-late", "web~rival-prove"}  # round 12 played these with the same three programs, 2,000 games each
WEB = 2170  # our web AI on the scale of docs/research/STRENGTH.md


def read(dirs):
    """Match -> seed -> scores of the left side, whole pairs only."""
    games = defaultdict(lambda: defaultdict(list))
    for d in dirs:
        for f in sorted(Path(d).rglob("*.jsonl")):
            name = {"strong:open=40,prove=1000000,extra=16000000": "web~rival-late",
                    "strong:prove=1000000,extra=16000000": "web~rival-prove"}.get(f.stem, f.stem)
            if "~" in name:
                for line in f.read_text().splitlines():
                    g = json.loads(line)
                    games[tuple(name.split("~"))][g["seed"]].append(g["a_score"])
    return {m: np.array([np.mean(v) for v in s.values() if len(v) == 2]) for m, s in games.items()}


def fit(names, rows):
    """Bradley-Terry by Newton's method. rows: left, right, points of the left side, games.
    Half a win for each side of every match keeps a match without a loss finite."""
    at = {n: i for i, n in enumerate(names)}
    a, b = (np.array([at[r[k]] for r in rows]) for k in (0, 1))
    won, n = np.array([r[2] + 0.5 for r in rows]), np.array([r[3] + 1.0 for r in rows])
    x = np.zeros(len(names))
    for _ in range(200):
        p = 1 / (1 + np.exp(x[b] - x[a]))
        g, h = np.zeros(len(x)), np.eye(len(x)) * 1e-9
        np.add.at(g, a, won - n * p); np.add.at(g, b, n * p - won)
        w = n * p * (1 - p)
        np.add.at(h, (a, a), w); np.add.at(h, (b, b), w); np.add.at(h, (a, b), -w); np.add.at(h, (b, a), -w)
        step = np.clip(np.linalg.lstsq(h, g, rcond=None)[0], -1, 1)
        x += step
        if abs(step).max() < 1e-9:
            break
    x *= 400 / np.log(10)
    return x - x[at["web"]] + WEB if "web" in at else x


def scores(games):
    names = sorted({n for m in games for n in m})
    return dict(zip(names, fit(names, [(*m, s.sum() * 2, len(s) * 2) for m, s in games.items()])))


def plan(rnd, dirs):
    if rnd == 0:
        matches = [f"{n}~greedy@1@{9900 + i}" for i, n in enumerate(TOP[1:] + REST) if n != "greedy"]
    elif rnd == 14:
        pairs = [(n, r) for r in ("greedy", "lab-hoarder") for n in REST if n not in ("greedy", r, SLOW)] + [(SLOW, "greedy")]
        matches = [f"{a}~{b}@{14 if SLOW == a else 56}@{1000 * i}" for i, (a, b) in enumerate(pairs)]
    else:
        # In order of the screening, everyone meets the next three below. The four of TOP come first.
        s = scores(read(dirs))
        order = TOP + sorted(REST, key=lambda n: -s[n])
        pairs = [(order[i], order[j]) for i in range(len(order)) for j in range(i + 1, min(i + 4, len(order)))]
        pairs = [p for p in pairs if not {"~".join(p), "~".join(p[::-1])} & KNOWN]
        matches = [f"{a}~{b}@{28 if SLOW in (a, b) else 280}@{1000 * i}" for i, (a, b) in enumerate(pairs)]
        matches.sort(key=lambda m: SLOW in m)
    shards = 1 if rnd == 0 else SHARDS
    json.dump({"parallel": PARALLEL, "jobs": [{"round": rnd, "names": " ".join(matches), "shard": f"{k}/{shards}"}
                                              for k in range(shards)]}, sys.stdout, indent=1)
    print()


def report(dirs):
    games = read(dirs)
    s = scores(games)
    rng = np.random.default_rng(1)
    boot = [scores({m: rng.choice(v, len(v)) for m, v in games.items()}) for _ in range(1000)]
    for i, n in enumerate(sorted(s, key=lambda n: -s[n]), 1):
        lo, hi = np.percentile([b[n] for b in boot], [2.5, 97.5])
        played = sum(2 * len(v) for m, v in games.items() if n in m)
        print(f"{i:2} {n:18}{s[n]:7.0f} [{lo:.0f}, {hi:.0f}]  {played} games")
    print("\nmatch, games, points of the left side, what the scores expect")
    for (a, b), v in sorted(games.items(), key=lambda x: -s[x[0][0]] - s[x[0][1]]):
        m, e = v.mean(), 1.96 * v.std(ddof=1) / len(v) ** 0.5
        want = 1 / (1 + 10 ** ((s[b] - s[a]) / 400))
        print(f"{a}~{b}: {2 * len(v)}, {100 * m:.1f}% [{100 * (m - e):.1f}, {100 * (m + e):.1f}], {100 * want:.1f}%")


if sys.argv[1] == "plan":
    plan(int(sys.argv[2]), sys.argv[3:])
else:
    report(sys.argv[2:])
