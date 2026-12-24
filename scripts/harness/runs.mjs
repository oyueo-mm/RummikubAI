// Short digest of a GitHub Actions run: result lines of finished jobs, the tail of failed ones.
// Usage: node scripts/harness/runs.mjs <run id> [owner/repo]
import {execFileSync} from 'node:child_process';
const [run,repo='oyueo-mm/RummikubAI']=process.argv.slice(2);
if(!/^\d+$/.test(run||''))throw Error('Usage: node scripts/harness/runs.mjs <run id> [owner/repo]');
const api=path=>execFileSync('gh',['api',`repos/${repo}/actions/${path}`],{encoding:'utf8',maxBuffer:1<<28});
const RESULT=/ vs .*score [\d.]+%|^# (pass|fail) \d+|^it \d+ /;
const {jobs,total_count}=JSON.parse(api(`runs/${run}/jobs?per_page=100`));
if(total_count>jobs.length)console.log(`(작업 ${total_count}개 중 ${jobs.length}개만 표시)`);
for(const j of jobs){
  console.log(`${j.conclusion||j.status}\t${j.name}`);
  if(j.status!=='completed'||j.conclusion==='skipped')continue;
  const lines=api(`jobs/${j.id}/logs`).split('\n').map(l=>l.replace(/^\S+Z /,'').trimEnd());
  const hits=lines.filter(l=>RESULT.test(l)),epochs=hits.filter(l=>l.startsWith('it '));
  const shown=j.conclusion==='success'?[...epochs.slice(-1),...hits.filter(l=>!l.startsWith('it '))]:lines.filter(Boolean).slice(-25);
  for(const l of shown)console.log('  '+l);
}
