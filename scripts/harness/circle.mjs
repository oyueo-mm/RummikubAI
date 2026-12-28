// Matches on CircleCI, see .circleci/config.yml. A job there may take one hour, so matches are cut into short parts.
// Usage: circle.mjs play (the parts of machine CIRCLE_NODE_INDEX) | circle.mjs total (all parts added up)
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,readdirSync,writeFileSync} from 'node:fs';
const {matches,part=20}=JSON.parse(readFileSync(process.env.CIRCLE_FILE||'core/experiments/circle.json','utf8'));
const parts=matches.flatMap((m,i)=>Array.from({length:Math.ceil(m.pairs/part)},(_,k)=>({i,k,a:m.a,b:m.b,seed:m.seed+k*part,pairs:Math.min(part,m.pairs-k*part)})));
if(process.argv[2]==='play'){
  const [node,nodes]=[+(process.env.CIRCLE_NODE_INDEX||0),+(process.env.CIRCLE_NODE_TOTAL||1)],limit=+(process.env.MINUTES||45)*6e4,t0=Date.now();
  mkdirSync('circle-out',{recursive:true});
  let longest=0;
  for(const [n,p] of parts.entries()){
    if(n%nodes!==node)continue;
    if(Date.now()-t0+longest>limit){console.log('시간이 다 되어 남은 부분을 두지 않음');break;}
    const t=Date.now(),out=execFileSync('target/release/arena',[p.a,p.b,String(p.pairs),String(p.seed)],{cwd:'core',encoding:'utf8'});
    longest=Math.max(longest,Date.now()-t);
    writeFileSync(`circle-out/${p.i}-${p.k}.txt`,out);
    console.log(out.trim());
  }
}else{
  const done=new Set(readdirSync('circle-out'));
  for(const [i,m] of matches.entries()){
    let n=0,sum=0,sq=0;
    for(const p of parts)if(p.i===i&&done.has(`${i}-${p.k}.txt`)){
      const x=readFileSync(`circle-out/${i}-${p.k}.txt`,'utf8').match(/^SUM pairs (\S+) total (\S+) squares (\S+)/m);
      n+=+x[1];sum+=+x[2];sq+=+x[3];
    }
    const mean=sum/n,se=Math.sqrt((sq/n-mean*mean)/(n-1)),f=x=>(100*x).toFixed(2);
    // Stopping by the clock leaves out slow parts, which may differ in strength, so a missing part is always shown.
    console.log(`${m.a} vs ${m.b}: games ${2*n} score ${f(mean)}% 95% CI [${f(mean-1.96*se)},${f(mean+1.96*se)}] (pairs)${n<m.pairs?` 미완: ${m.pairs}쌍 중 ${n}쌍`:''}`);
  }
}
