/** Assemble the AI server for `vercel deploy --prebuilt`: node scripts/build-server.mjs <directory, normally .vercel/output>.
 *  The result contains the weights: never commit or publish it. Needs WEIGHTS_KEY. */
import fs from 'node:fs';import path from 'node:path';
import {databaseName} from './harness/rules.mjs';
import {packedWeights} from '../server/weights.mjs';
const out=process.argv[2];if(!out||!process.env.WEIGHTS_KEY)throw Error('Usage: WEIGHTS_KEY=... build-server.mjs <directory>');
const folder=path.join(out,'functions/api/move.func'),put=(name,text)=>{const file=path.join(folder,name);fs.mkdirSync(path.dirname(file),{recursive:true});fs.writeFileSync(file,text);};
fs.rmSync(out,{recursive:true,force:true});fs.mkdirSync(path.join(out,'static'),{recursive:true});
for(const name of ['research/rummi-data.js','research/rummi-core.js','research/remote.js','ui/record.js','engine.js','research/policy.js','research/belief-search.js','research/global-cover.js','server/handler.js','server/budget.js','server/games.js','server/visitor.js','server/node.js','server/index.js'])put(name,fs.readFileSync(name));
const counter=databaseName();
put('server/weights-data.js','export const COUNTER='+JSON.stringify(counter)+',WEIGHTS='+JSON.stringify(await packedWeights())+';\n');
put('package.json','{"type":"module"}\n');
put('.vc-config.json',JSON.stringify({runtime:'nodejs22.x',handler:'server/index.js',launcherType:'Nodejs',regions:['icn1'],maxDuration:10}));
fs.writeFileSync(path.join(out,'config.json'),JSON.stringify({version:3,routes:[
  // Turned away at the edge, before the function starts: these cost none of the computing time.
  {src:'/.*',methods:['PUT','PATCH','DELETE','OPTIONS'],mitigate:{action:'deny'}},
  {src:'/.*',methods:['POST'],missing:[{type:'header',key:'origin',value:{eq:'https://oyueo-mm.github.io'}}],mitigate:{action:'deny'}},
  {handle:'filesystem'}
]}));
