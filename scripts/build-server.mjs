/** Assemble the AI server: node scripts/build-server.mjs <directory>. The result contains the weights: never commit or publish it. */
import fs from 'node:fs';import path from 'node:path';
import {packedWeights} from '../server/weights.mjs';
const out=process.argv[2];if(!out)throw Error('Usage: build-server.mjs <directory>');
fs.rmSync(out,{recursive:true,force:true});
for(const name of ['research/rummi-data.js','research/rummi-core.js','research/remote.js','server/handler.js','server/index.js']){fs.mkdirSync(path.join(out,path.dirname(name)),{recursive:true});fs.copyFileSync(name,path.join(out,name));}
fs.writeFileSync(path.join(out,'server/weights-data.js'),'export const WEIGHTS='+JSON.stringify(await packedWeights())+';\n');
fs.writeFileSync(path.join(out,'index.ts'),"import './server/index.js';\n");
