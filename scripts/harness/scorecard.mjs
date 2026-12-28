// The report card of an AI (docs/research/STRENGTH.md): the same measurements for every one.
// Usage: node scripts/harness/scorecard.mjs plan AGENT SEED   writes core/experiments/measure.json; push it to run (SEED: 5,000 new seeds)
//        node scripts/harness/scorecard.mjs read RUN...       the card from the logs of one or more runs
import {execFileSync} from 'node:child_process';
import {writeFileSync} from 'node:fs';
// Never change these: a card is only worth something next to the others. Ratings as published in ELO.md.
export const OPPONENTS=[['r6','6차','old:weights/r6pool.bin',1979],['r14','14차','old:pool/r14fleet.bin',2034],
  ['web26','12월 26일의 웹','old:pool/ship3.bin',2019],['web28','12월 28일의 웹','web19:pool/web19.bin:5-2:300000',2070],['miser','Miser','miser',null]];
const DEFENDER='prove:pool/web19.bin:5-2:300000:3000000',ZERO='web19:pool/web19.bin:5-2:300000';
const JUDGE='judge:pool/r15fleet.bin+pool/r16fleet.bin+pool/r18fleet.bin+pool/r20a.bin';
const PAIRS=400;
export function plan(agent,seed){
  return{note:`Report card of ${agent}`,parallel:4,jobs:[
    ...OPPONENTS.map(([id,,name],i)=>({name:id,args:[`arena ${agent} ${name} ${PAIRS} ${seed+i*1000}`]})),
    {name:'endings',args:[`bench convert bench/endings.txt ${DEFENDER} ${agent}`]},
    {name:'decisions',args:[`bench mid bench/decisions.txt out/moves.txt 1 ${JUDGE} ${ZERO} ${agent}`]}]};
}
/** The rating that best explains the scores against opponents of known rating, every opponent with the same weight, and half of its 95% interval. */
export function rating(games){
  let r=2000;const chance=o=>1/(1+10**((o-r)/400)),K=Math.LN10/400;
  for(let i=0;i<100;i++){
    const slope=games.reduce((s,g)=>s+K*chance(g.elo)*(1-chance(g.elo)),0);
    r+=Math.max(-200,Math.min(200,games.reduce((s,g)=>s+g.score-chance(g.elo),0)/slope));
  }
  const slope=games.reduce((s,g)=>s+K*chance(g.elo)*(1-chance(g.elo)),0);
  return{elo:r,half:Math.sqrt(games.reduce((s,g)=>s+g.half**2,0))/slope};
}
export function card(log){
  const lines=log.split('\n').map(l=>l.replace(/^\S+Z /,'').trimEnd()),out=[],games=[];
  for(const [,label,name,elo] of OPPONENTS)for(const l of lines){
    const m=l.match(/^\S+ vs (\S+): games (\d+) score ([\d.]+)% 95% CI \[([\d.-]+),([\d.-]+)\].*ms\/move ([\d.]+)/);
    if(!m||m[1]!==name)continue;
    out.push(`${label} 상대 ${(+m[3]).toFixed(1)}% [${(+m[4]).toFixed(1)}, ${(+m[5]).toFixed(1)}] · ${m[2]}판 · 한 수 ${Math.round(m[6])}ms`);
    if(elo)games.push({elo,score:m[3]/100,half:(m[5]-m[4])/200});
  }
  if(games.length){const {elo,half}=rating(games);out.unshift(`Elo ${Math.round(elo)} ±${Math.round(half)} (고정 상대 ${games.length}종)`);}
  for(const l of lines){
    const ends=l.match(/converts ([\d.]+)% \[([\d.]+), ([\d.]+)\]/);
    if(ends)out.push(`필승 전환율 ${ends[1]}% [${ends[2]}, ${ends[3]}]`);
    const moves=l.match(/^(\S+): same \d+% \| tiles in the bag (\S+) ±(\S+) \| before own opening (\S+) ±(\S+) \| bag over 30 (\S+) ±(\S+) \| bag 1-30 (\S+) ±(\S+)/);
    if(moves&&moves[1]!==ZERO)out.push(`한 판의 실수 크기 ${moves[2]}%p ±${moves[3]} (등록 전 ${moves[4]} ±${moves[5]}, 더미 30장 초과 ${moves[6]} ±${moves[7]}, 30장 이하 ${moves[8]} ±${moves[9]})`);
  }
  return out.join('\n');
}
if(process.argv[1]?.endsWith('scorecard.mjs')){
  const [what,...rest]=process.argv.slice(2);
  if(what==='plan'&&rest[0]&&/^\d+$/.test(rest[1]||''))writeFileSync('core/experiments/measure.json',JSON.stringify(plan(rest[0],+rest[1]),null,2)+'\n');
  else if(what==='read'&&rest.length){
    const api=path=>execFileSync('gh',['api',`repos/oyueo-mm/RummikubAI/actions/${path}`],{encoding:'utf8',maxBuffer:1<<28});
    console.log(card(rest.flatMap(run=>JSON.parse(api(`runs/${run}/jobs?per_page=100`)).jobs.filter(j=>j.conclusion==='success'&&j.name!=='plan').map(j=>api(`jobs/${j.id}/logs`))).join('\n')));
  }else throw Error('Usage: scorecard.mjs plan AGENT SEED | read RUN...');
}
