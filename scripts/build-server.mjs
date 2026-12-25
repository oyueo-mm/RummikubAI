/** Assemble the AI server for `vercel deploy --prebuilt`: node scripts/build-server.mjs <directory, normally .vercel/output>.
 *  The result contains the weights: never commit or publish it. Needs WEIGHTS_KEY. */
import fs from 'node:fs';import path from 'node:path';import {createHmac} from 'node:crypto';
import {packedWeights} from '../server/weights.mjs';
const out=process.argv[2];if(!out||!process.env.WEIGHTS_KEY)throw Error('Usage: WEIGHTS_KEY=... build-server.mjs <directory>');
const folder=path.join(out,'functions/api/move.func'),put=(name,text)=>{const file=path.join(folder,name);fs.mkdirSync(path.dirname(file),{recursive:true});fs.writeFileSync(file,text);};
fs.rmSync(out,{recursive:true,force:true});fs.mkdirSync(path.join(out,'static'),{recursive:true});
for(const name of ['research/rummi-data.js','research/rummi-core.js','research/remote.js','ui/collect.js','server/handler.js','server/budget.js','server/node.js','server/index.js'])put(name,fs.readFileSync(name));
const counter=createHmac('sha256',process.env.WEIGHTS_KEY).update('cpu counter').digest('hex').slice(0,40);
put('server/weights-data.js','export const COUNTER='+JSON.stringify(counter)+',WEIGHTS='+JSON.stringify(await packedWeights())+';\n');
put('package.json','{"type":"module"}\n');
put('.vc-config.json',JSON.stringify({runtime:'nodejs22.x',handler:'server/index.js',launcherType:'Nodejs',regions:['icn1'],maxDuration:10}));
fs.writeFileSync(path.join(out,'config.json'),JSON.stringify({version:3}));
