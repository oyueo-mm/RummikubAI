// docs/research/ELO.md의 표로 학습 차수별 Elo 그래프를 만든다. 숫자는 그 문서에서만 고친다.
import {TABLE,dot,fill,line,read,rect,save,text} from './art.mjs';
const doc=read('docs/research/ELO.md'),num=s=>Number(s.replace(/[,+]/g,'')),comma=v=>v.toLocaleString('en-US');
const rounds=[...doc.matchAll(/^\| \**(\d+)차 \(([^)]*)\)\** \| \**([\d,]+)\** \|/gm)].map(([,k,,elo])=>({k:+k,elo:num(elo)}));
const last=Math.max(...rounds.map(r=>r.k)),web={k:last+1.4,elo:num(doc.match(/^\| \*\*지금 웹 \([^)]*\)\*\* \| \*\*([\d,]+)\*\* \|/m)?.[1]||'')},rival=num(doc.match(/Adaptive Hoarder ([\d,]+)/)[1]),missing=Array.from({length:last},(_,i)=>i+1).filter(k=>!rounds.some(r=>r.k===k));
if(!web.elo||rounds.length<2)throw Error('ELO.md의 표를 읽지 못했습니다.');
fill('elo',save('elo',`학습 차수별 Elo. ${rounds.map(r=>`${r.k}차 ${comma(r.elo)}`).join(', ')}. 지금 웹 ${comma(web.elo)}. 한 턴 최대 AI는 1,000, 가장 강한 외부 AI는 ${comma(rival)}이다.`,({c,mobile:m,width})=>{
  const left=m?52:72,right=width-(m?26:44),top=m?98:104,bottom=m?330:350,min=900,max=2200,x=k=>left+(m?14:28)+(right-left-(m?28:56))*(k-1)/(web.k-1),y=v=>bottom-(bottom-top)*(v-min)/(max-min),small=m?12:14;
  let body=rect(.5,.5,width-1,bottom+(m?55:59),16,c.card,` stroke="${c.edge}"`)+text(m?18:28,m?34:42,'학습 차수별 Elo',{fill:c.ink,size:m?17:19,weight:700})+text(m?18:28,m?56:66,'한 턴에 가장 많이 내는 AI가 1,000점',{fill:c.sub,size:m?13:14});
  for(const v of [1000,1500,2000])body+=line(left,y(v),right,y(v),c.grid)+text(left-9,y(v)+5,comma(v),{fill:c.sub,size:small,anchor:'end'});
  body+=line(left,y(rival),right,y(rival),c.muted,1.5,' stroke-dasharray="5 5"')+text(right,y(rival)+(m?18:21),`가장 강한 외부 AI ${comma(rival)}`,{fill:c.sub,size:m?13:14,weight:600,anchor:'end'});
  body+=`<path class="l" pathLength="1" d="${rounds.map((r,i)=>(i?'L':'M')+x(r.k).toFixed(1)+' '+y(r.elo).toFixed(1)).join('')}" fill="none" stroke="${c.mark}" stroke-width="3" stroke-linejoin="round"/>`;
  for(const r of [...rounds,web]){
    body+=r===web?dot(x(r.k),y(r.elo),m?7:9,TABLE.accent,` stroke="${c.mark}" stroke-width="3"`):dot(x(r.k),y(r.elo),m?4.5:5.5,c.mark,` stroke="${c.card}" stroke-width="2"`);
    if(r!==web)body+=text(x(r.k),bottom+22,m?r.k:r.k+'차',{fill:c.ink,size:m?12:15,weight:600,anchor:'middle'});
    // 오르막의 점수는 선과 겹치지 않게 오른쪽 아래에 적는다. 6차 뒤에는 점수가 서로 겹치지 않게 짝수 차수는 위, 홀수 차수는 아래에 적고, 좁은 화면에서는 생략한다. 웹의 AI는 학습 한 차수가 아니라 여러 신경망의 평균이라 선으로 잇지 않는다.
    if(r.k<6)body+=text(x(r.k)+(m?7:10),y(r.elo)+(m?18:22),comma(r.elo),{fill:c.ink,size:m?13:15,weight:600});
    else if(!m||r===web||r.k===6)body+=text(x(r.k),y(r.elo)+(r===web?-30:r.k%2?27:-15),comma(r.elo),{fill:c.ink,size:r===web?(m?15:18):15,weight:r===web?800:600,anchor:'middle'});
  }
  body+=text(x(web.k),bottom+22,m?'웹':'지금 웹',{fill:c.mark,size:m?13:14,weight:700,anchor:'middle'});
  for(const k of missing)body+=text(x(k),bottom+22,m?k:k+'차',{fill:c.muted,size:m?12:14,anchor:'middle'});
  return{height:bottom+(m?56:60),body,css:'.l{stroke-dasharray:1;animation:l 2s ease-out both}@keyframes l{from{stroke-dashoffset:1}to{stroke-dashoffset:0}}'};
}));
