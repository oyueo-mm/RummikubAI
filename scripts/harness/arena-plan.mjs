// Writes core/experiments/arena.json. Usage: node scripts/harness/arena-plan.mjs NOTE PARALLEL PARTS PAIRS SEED "A B"...
// Every match "A B" is split into PARTS jobs of PAIRS pairs; all matches get the same deals, from SEED on.
import {writeFileSync} from 'node:fs';
const [note,parallel,parts,pairs,seed,...games]=process.argv.slice(2);
if(!games.length)throw Error('Usage: arena-plan.mjs NOTE PARALLEL PARTS PAIRS SEED "A B"...');
const matches=[...Array(+parts).keys()].flatMap(i=>games.map(g=>{const [a,b]=g.split(' ');return{a,b,pairs:+pairs,seed:+seed+i*pairs};}));
writeFileSync('core/experiments/arena.json',JSON.stringify({note,parallel:+parallel,matches},null,2)+'\n');
