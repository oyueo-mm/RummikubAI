// Runs three browser AIs for core/src/bin/versus.rs. They look only at the hand and the table.
// Usage: node table_bots.mjs mwell45r REPO STRATEGY     github.com/mwell45r/rummikub-strategy-lab (AH, H, A, B, D)
//        node table_bots.mjs luvagu REPO LEVEL [MS]     github.com/luvagu/rummikub-online (5 is its strongest, 900 ms at most)
//        node table_bots.mjs kenequirosm REPO LEVEL ESBUILD_MODULE     github.com/KeneQuirosM/Rummikub ("hard" is its strongest)
// Their code is used unchanged but for one line: mwell45r's search has no time limit and now and then
// needs many minutes, so after SEARCH_MS it plays the best move it has found so far. When another part
// of its search is what takes long, it draws after GIVE_UP_MS.
import path from 'node:path';
import readline from 'node:readline';
import vm from 'node:vm';
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const [bot, repo, level, extra] = process.argv.slice(2);
const SEARCH_MS = 5000, GIVE_UP_MS = 15000;
const load = f => import(pathToFileURL(path.resolve(f)).href);
/** Tile numbers of all three: 0-103 as copy * 52 + type, then the two jokers. */
const id = (t, copy) => (t === 52 ? 104 + copy : copy * 52 + t);
const type = i => (i >= 104 ? 52 : i % 52);

/** Each takes (q, rack ids, table of ids) and gives the whole new table, or null to draw. */
const bots = {
  async mwell45r() {
    const line = "if ((visited & 2047) === 0) progress('Proving the best move', best ? best.count : 0);";
    const parts = readFileSync(path.join(repo, 'index.html'), 'utf8').match(/<script id="engine-source">([\s\S]*?)<\/script>/)[1].split(line);
    if (parts.length !== 2) throw new Error('patch does not apply once');
    const source = parts.join(`${line}\nif ((visited & 2047) === 0 && performance.now() - start > ${SEARCH_MS}) { foundAbsolute = true; return; }`);
    const context = { performance, console };
    vm.runInNewContext(`${source}\nthis.create = createRummikubEngine;`, context);
    let started;
    const newEngine = () => context.create(() => { if (performance.now() - started > GIVE_UP_MS) throw new Error('search gave up'); });
    let engine = newEngine();
    const tile = i => (i >= 104 ? { id: i, n: 0, c: -1, j: true } : { id: i, n: type(i) % 13 + 1, c: Math.floor(type(i) / 13), j: false });
    /** Its jokers carry the face they stand for. */
    const set = ids => {
      const tiles = ids.map(tile), first = tiles.findIndex(t => !t.j), base = tiles[first];
      const natural = tiles.filter(t => !t.j);
      const group = natural.every(t => t.n === base.n) && (natural.length > 1 || first === 0);
      const free = [0, 1, 2, 3].filter(c => !natural.some(t => t.c === c));
      tiles.forEach((t, k) => {
        if (t.j) Object.assign(t, group ? { asN: base.n, asC: free.shift() } : { asN: base.n + k - first, asC: base.c });
      });
      return { kind: group ? 'group' : 'run', tiles };
    };
    const hidden = n => Array.from({ length: n }, () => ({ id: -1 }));
    return (q, rack, table) => {
      const mine = { kind: level, rack: rack.map(tile), opened: q.opened, passed: false };
      const theirs = { kind: level, rack: hidden(q.opp_n), opened: q.opp_opened, passed: q.passes > 0 };
      const game = { deckPoints: 788, pool: hidden(q.bag_n), table: table.map(set), players: q.seat ? [theirs, mine] : [mine, theirs], turn: q.seat };
      if (!game.table.every(engine.validSet)) throw new Error('table not understood');
      started = performance.now();
      let move;
      try {
        ({ move } = engine.chooseMove(game, q.seat));
      } catch (e) {
        if (e.message !== 'search gave up') throw e;
        process.stderr.write(`search gave up, seed ${q.seed} turn ${q.turn}\n`);
        engine = newEngine();
      }
      return move && engine.validMove(game, q.seat, move) ? move.table.map(s => s.tiles.map(t => t.id)) : null;
    };
  },
  async luvagu() {
    const { BOT, botMove } = await load(path.join(repo, 'src/engine/game.js'));
    if (extra) Object.assign(BOT[level], { ms: +extra, nodes: Infinity });
    return (q, rack, table) => botMove(rack, table, q.opened, +level)?.board;
  },
  async kenequirosm() {
    const { build } = await load(path.join(extra, 'lib/main.js')).then(m => m.default ?? m);
    const out = await build({
      stdin: { contents: 'export * from "./bot"; export * from "./rules";', resolveDir: path.resolve(repo, 'shared/src'), loader: 'ts' },
      bundle: true, write: false, format: 'esm', platform: 'node',
    });
    const { planBotTurn, applyMove } = await import(`data:text/javascript;base64,${Buffer.from(out.outputFiles[0].contents).toString('base64')}`);
    return (q, rack, table) => {
      const ctx = { opened: q.opened, start: { rack, table: table.map((tiles, k) => ({ id: `t${k}`, tiles })) } };
      const plan = planBotTurn(ctx, undefined, { level });
      if (!plan.play) return null;
      let now = ctx.start, made = 0;
      for (const { tileId, to } of plan.moves) {
        const target = to.kind === 'with' ? { kind: 'meld', meldId: now.table.find(m => m.tiles.includes(to.anchor)).id, index: to.index } : to;
        const r = applyMove(ctx, now, tileId, target, () => `n${made++}`);
        if (!r.ok) throw new Error(`its own move fails: ${r.error}`);
        now = r.snapshot;
      }
      return now.table.map(m => m.tiles);
    };
  },
};
const choose = await bots[bot]();
for await (const line of readline.createInterface({ input: process.stdin })) {
  const q = JSON.parse(line), used = Array(53).fill(0);
  const table = q.melds.map(m => m.map(t => id(t, used[t]++)));
  const rack = q.hand.flatMap((n, t) => Array.from({ length: n }, () => id(t, used[t]++)));
  const mine = new Set(rack);
  const after = choose(q, rack, table)?.filter(m => q.opened || m.every(i => mine.has(i)));
  process.stdout.write(after ? `P ${after.map(m => m.map(type).join(' ')).join('|')}\n` : 'D\n');
}
