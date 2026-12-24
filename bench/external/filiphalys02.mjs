// Runs the browser AI of github.com/filiphalys02/Rummikub-AI for core/src/bin/versus.rs.
// Usage: node filiphalys02.mjs REPO      Its move choice, solver and network are used unchanged;
// only the loading of the two WebAssembly libraries it ships is done from disk instead of a page.
import fs from 'node:fs';
import path from 'node:path';
import readline from 'node:readline';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';

const app = path.resolve(process.argv[2], 'app');
const load = f => import(pathToFileURL(path.join(app, f)).href);
const [{ chooseMove }, { Solver }, ort] = await Promise.all([load('ai.js'), load('solver.js'), load('vendor/ort.wasm.min.mjs')]);
ort.env.wasm.numThreads = 1;
ort.env.wasm.wasmPaths = pathToFileURL(path.join(app, 'vendor') + '/').href;
const session = await ort.InferenceSession.create(fs.readFileSync(path.join(app, 'model.onnx')), { executionProviders: ['wasm'], graphOptimizationLevel: 'all' });
const src = fs.readFileSync(path.join(app, 'vendor/highs.js'), 'utf8');
const factory = new Function('require', '__dirname', '__filename', `${src}\n;return Module;`)(createRequire(path.join(app, 'vendor/highs.js')), path.join(app, 'vendor'), path.join(app, 'vendor/highs.js'));
const solver = new Solver(await factory({ locateFile: f => path.join(app, 'vendor', f) }));

async function evalFn(racks, tables, scals) {
  const n = racks.length;
  const flat = (rows, w) => { const a = new Float32Array(n * w); rows.forEach((r, i) => a.set(r, i * w)); return new ort.Tensor('float32', a, [n, w]); };
  return (await session.run({ rack: flat(racks, 53), table: flat(tables, 53), scal: flat(scals, 4) })).value.data;
}
const num = t => t % 13;
/** Melds come as unordered tile lists; the referee accepts any order. */
const text = m => [...m].sort((a, b) => num(a) - num(b)).join(' ');
for await (const line of readline.createInterface({ input: process.stdin })) {
  const q = JSON.parse(line);
  solver.lastError = undefined;
  const mv = await chooseMove(solver, evalFn, { table: Int8Array.from(q.table), rack: Int8Array.from(q.hand),
    melded: q.opened, oppMelded: q.opp_opened, oppN: q.opp_n, poolN: q.bag_n });
  if (solver.lastError && !/nfeasible/.test(solver.lastError)) process.stderr.write(`solver: ${solver.lastError}\n`);
  process.stdout.write(mv.type === 'draw' ? 'D\n' : `P ${mv.cand.melds.map(text).join('|')}\n`);
}
