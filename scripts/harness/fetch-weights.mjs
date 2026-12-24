// Read the weights printed by the `export` job of arena.yml. Usage: node scripts/harness/fetch-weights.mjs <run id> <out file>
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import fs from 'node:fs';
const [run,out]=process.argv.slice(2),repo='oyueo-mm/RummikubAI';
if(!/^\d+$/.test(run||'')||!out)throw Error('Usage: node scripts/harness/fetch-weights.mjs <run id> <out file>');
const api=path=>execFileSync('gh',['api',`repos/${repo}/actions/${path}`],{encoding:'utf8',maxBuffer:1<<28});
const job=JSON.parse(api(`runs/${run}/jobs?per_page=100`)).jobs.find(j=>j.name==='export');
if(job?.conclusion!=='success')throw Error('export job is not finished: '+(job?.status||'missing'));
const lines=api(`jobs/${job.id}/logs`).split('\n').map(l=>l.replace(/^\S+Z /,'').trim());
const data=Buffer.from(lines.slice(lines.indexOf('BEGIN-WEIGHTS')+1,lines.indexOf('END-WEIGHTS')).join(''),'base64');
const want=lines.find(l=>/^[0-9a-f]{64}\s+value\.bin$/.test(l))?.slice(0,64),got=createHash('sha256').update(data).digest('hex');
if(want!==got)throw Error('checksum mismatch');
fs.writeFileSync(out,data);console.log('wrote',out,data.length,'bytes',got.slice(0,12));
