// Session briefing: hand-off, branch state and open incidents. Usage: node scripts/harness/start.mjs
import {execFileSync} from 'node:child_process';
import fs from 'node:fs';
const root=new URL('../../',import.meta.url);
const read=p=>fs.readFileSync(new URL(p,root),'utf8');
const git=(...a)=>{try{return execFileSync('git',a,{cwd:root,encoding:'utf8',stdio:['ignore','pipe','ignore']}).trim();}catch{return '(확인 불가)';}};
console.log(read('.context/NEXT_CHAT.md').trim());
console.log('\n## 브랜치\n'+git('status','-sb','--short'));
console.log('main에 없는 커밋:\n'+(git('log','--oneline','-12','origin/main..HEAD')||'없음'));
const open=read('.context/INCIDENTS.md').split('\n').filter(l=>l.startsWith('- [열림]'));
console.log('\n## 열린 사건\n'+(open.join('\n')||'없음'));
