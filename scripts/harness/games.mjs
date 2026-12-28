/** Check collected game records before training: node scripts/harness/games.mjs <database export.json|.csv|.jsonl> [out.jsonl]
 *  Anyone can submit a record, so every record is replayed under the rules; forged, damaged and repeated ones are dropped. */
import fs from 'node:fs';
import {replayRecord} from '../../ui/record.js';
const [input,out]=process.argv.slice(2);
if(!input)throw Error('Usage: games.mjs <database export.json|.csv|.jsonl> [out.jsonl]');
/** The records of a database export, the cells of a CSV file, or the lines of a JSONL file. */
function cells(text){
  try{const all=JSON.parse(text);if(all.games||all.inbox||!all.v)return(all.games||all.inbox?[all.games,...Object.values(all.inbox||{})]:[all]).flatMap(part=>Object.values(part||{})).map(String);}catch{/* not one JSON document */}
  if(text.trimStart().startsWith('{'))return text.split('\n');
  const found=[];for(const match of text.matchAll(/"((?:[^"]|"")*)"|[^,\r\n]+/g))found.push(match[1]===undefined?match[0]:match[1].replaceAll('""','"'));return found;
}
/** Two games played by a script while the collection was set up (2026-12-24), not by people. */
const TESTS=new Set(['00000000-0000-4000-8000-000000000001','151770d6-7428-4be2-8eea-7e282e713b99']);
const good=new Map(),refused={};let repeated=0;
for(const cell of cells(fs.readFileSync(input,'utf8')))if(cell.trimStart().startsWith('{')){
  try{const record=JSON.parse(cell);if(TESTS.has(record.id))continue;replayRecord(record);if(good.has(record.id))repeated++;else good.set(record.id,record);}
  catch(error){const why=error.message.replace(/\d+번째/,'N번째');refused[why]=(refused[why]||0)+1;}
}
const list=[...good.values()],tally=key=>list.reduce((all,r)=>{const k=key(r);all[k]=(all[k]||0)+1;return all;},{});
console.log('valid '+list.length+', repeated '+repeated+', refused',refused);
console.log('by opponent',tally(r=>r.ai||r.mode),'results (0 = person)',tally(r=>r.result),'known deals',list.filter(r=>r.again).length,'turns',list.reduce((n,r)=>n+r.turns.length,0));
if(out)fs.writeFileSync(out,list.map(r=>JSON.stringify(r)+'\n').join(''));
