/** Check collected game records before training: node scripts/harness/games.mjs <export.csv|records.jsonl> [out.jsonl]
 *  Anyone can submit to the form, so every record is replayed under the rules; forged, damaged and repeated ones are dropped. */
import fs from 'node:fs';
import {replayRecord} from '../../ui/record.js';
const [input,out]=process.argv.slice(2);
if(!input)throw Error('Usage: games.mjs <export.csv|records.jsonl> [out.jsonl]');
/** Cells of a CSV export, or the lines of a JSONL file. */
function cells(text){
  if(text.trimStart().startsWith('{'))return text.split('\n');
  const found=[];for(const match of text.matchAll(/"((?:[^"]|"")*)"|[^,\r\n]+/g))found.push(match[1]===undefined?match[0]:match[1].replaceAll('""','"'));return found;
}
const good=new Map(),refused={};let repeated=0;
for(const cell of cells(fs.readFileSync(input,'utf8')))if(cell.trimStart().startsWith('{')){
  try{const record=JSON.parse(cell);replayRecord(record);if(good.has(record.id))repeated++;else good.set(record.id,record);}
  catch(error){const why=error.message.replace(/\d+번째/,'N번째');refused[why]=(refused[why]||0)+1;}
}
const list=[...good.values()],tally=key=>list.reduce((all,r)=>{const k=key(r);all[k]=(all[k]||0)+1;return all;},{});
console.log('valid '+list.length+', repeated '+repeated+', refused',refused);
console.log('by opponent',tally(r=>r.ai||r.mode),'results (0 = person)',tally(r=>r.result),'turns',list.reduce((n,r)=>n+r.turns.length,0));
if(out)fs.writeFileSync(out,list.map(r=>JSON.stringify(r)+'\n').join(''));
