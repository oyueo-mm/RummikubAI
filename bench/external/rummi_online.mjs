// Runs the bot of github.com/roman-luraschi/rummikub (rummi-online.com) for core/src/bin/versus.rs.
// Usage: node rummi_online.mjs REPO DIFFICULTY ESBUILD_MODULE [SIMULATIONS]     (its strongest is
// "extreme", 48 simulations a move; more of them give it more time to think)
// Its rules let a run wrap around (12 13 1 2). Ours do not, so the bundle below switches that off
// in four places. Everything else, including its time limit per move, is unchanged
// unless SIMULATIONS is given.
import path from 'node:path';
import readline from 'node:readline';
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const [repo, difficulty, esbuild, simulations] = process.argv.slice(2);
const dir = path.resolve(repo, 'web/src/engine');
const patches = {
  'runs.ts': [['const wrapGap = unique[0] + NUM_RANKS - unique[n - 1];\n  return [...gaps, wrapGap]', 'return [...gaps]']],
  'partition.ts': [['start <= MAX_RANK; start++', 'start + length - 1 <= MAX_RANK; start++']],
  'solver.ts': [['rank = prevRank(rank);\n      if (taken.has(rank)', 'rank = prevRank(rank);\n      if (rank === 13 || taken.has(rank)'],
    ['rank = nextRank(rank);\n        if (taken.has(rank)', 'rank = nextRank(rank);\n        if (rank === 1 || taken.has(rank)']],
  'bot.ts': [['if (!occupied.has(low))', 'if (low !== 13 && !occupied.has(low))'], ['if (!occupied.has(high))', 'if (high !== 1 && !occupied.has(high))']],
};
const { build } = await import(pathToFileURL(path.resolve(esbuild, 'lib/main.js')).href).then(m => m.default ?? m);
const out = await build({
  stdin: { contents: 'export * from "./bot"; export * from "./validator";', resolveDir: dir, loader: 'ts' },
  bundle: true, write: false, format: 'esm', platform: 'node',
  plugins: [{ name: 'no-wrap', setup(b) {
    b.onLoad({ filter: /\.ts$/ }, a => {
      let contents = readFileSync(a.path, 'utf8').replaceAll('\r\n', '\n');
      for (const [from, to] of patches[path.basename(a.path)] ?? []) {
        if (contents.split(from).length !== 2) throw new Error(`patch does not apply once: ${from}`);
        contents = contents.replace(from, to);
      }
      return { contents, loader: 'ts' };
    });
  } }],
});
const { CONFIGS, RummyBot, SeededRng, openSlots, tryMakeMeld } = await import(`data:text/javascript;base64,${Buffer.from(out.outputFiles[0].contents).toString('base64')}`);
if (simulations) CONFIGS[difficulty].simulationCount = +simulations;

const id = (t, copy) => ({ id: t === 52 ? 104 + copy : copy * 52 + t });
const type = t => (t.id >= 104 ? 52 : t.id % 52);
const num = t => t % 13;
/** Our melds are ordered runs or groups; its table wants tile objects with distinct ids. */
function table(melds, used) {
  return { melds: melds.map(m => tryMakeMeld(m.map(t => id(t, used[t]++)))) };
}
let bot, history;
for await (const line of readline.createInterface({ input: process.stdin })) {
  const q = JSON.parse(line), me = q.seat;
  if (q.new) { bot = new RummyBot(); history = []; }
  for (const e of q.events) {
    const tiles = (e.tiles ?? []).flatMap((n, t) => Array.from({ length: n }, (_, c) => id(t, c)));
    history.push({ playerId: e.seat, type: e.kind === 'play' ? 'play' : 'draw', tilesFromRack: tiles, tableHash: '',
      rackSize: e.n, drawn: e.kind === 'draw', openSlots: e.melds && openSlots(table(e.melds, Array(53).fill(0))) });
  }
  const used = Array(53).fill(0);
  const tab = table(q.melds, used);
  const rack = q.hand.flatMap((n, t) => Array.from({ length: n }, () => id(t, used[t]++)));
  const pair = (a, b) => (me === 0 ? [a, b] : [b, a]);
  const view = { playerId: me, rack, table: tab, rackSizes: pair(rack.length, q.opp_n), poolSize: q.bag_n, current: me,
    hasInitialMeld: pair(q.opened, q.opp_opened), scores: [0, 0], history, names: ['A', 'B'], isBot: [true, true],
    difficulties: [difficulty, difficulty], over: false, winner: null, seedPublic: null, round: 1, roundPoints: [0, 0],
    rackValues: [0, 0], matchOver: false };
  const mv = bot.chooseMove(view, difficulty, false, new SeededRng(q.seed * 10007 + q.turn));
  if (!mv.config) { process.stdout.write('D\n'); continue; }
  const mine = new Set(mv.config.rackUsed.map(t => t.id));
  const melds = q.opened ? mv.config.table.melds : mv.config.table.melds.filter(m => m.tiles.some(t => mine.has(t.id)));
  process.stdout.write(`P ${melds.map(m => m.tiles.map(type).sort((a, b) => num(a) - num(b)).join(' ')).join('|')}\n`);
}
