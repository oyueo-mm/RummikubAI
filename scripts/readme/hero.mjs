// 첫 그림: 실제 대국의 손패가 쌓이다가 마지막 턴에 한꺼번에 테이블로 올라가고, 외부 AI와의 대결 결과가 나온다.
import {RATIO,TABLE,TILE,fill,measure,read,rect,save,sheet,text,tile} from './art.mjs';
import {replay} from './game.mjs';
const game=replay(),SECONDS=13;
const {rows:rivals,source}=JSON.parse(read('docs/readme/results.json')).groups[0],scores=rivals.map(r=>r.score),total=rivals.reduce((n,r)=>n+r.games,0).toLocaleString('en-US');
// "SOTA"는 지금 기본 AI가 붙어 본 외부 AI를 모두 이긴 동안에만 쓴다.
if(source.includes('직전 버전')||rivals.some(r=>r.low<=50))throw Error('외부 AI를 모두 이긴 최신 결과가 아닙니다. README의 SOTA 문구를 다시 정하세요.');
const TAGLINE='루미큐브 SOTA 인공지능',CLAIM=`공개 AI ${rivals.length}종 상대 점수율 ${Math.min(...scores).toFixed(1)}~${Math.max(...scores).toFixed(1)}%`,SCOPE=`2인 대국, 같은 패로 자리를 바꿔 둔 ${total}판`;
const pct=v=>(Math.round(v*1e4)/100)+'%';
/** 조합을 줄 수에 맞춰 고르게 나눈다. */
function rows(melds,count,width,step,gap){
  const size=m=>m.length*step,out=Array.from({length:count},()=>({melds:[],used:0}));
  for(const m of melds.slice().sort((a,b)=>b.length-a.length)){const row=out.reduce((a,b)=>b.used<a.used?b:a);row.used+=size(m)+(row.melds.length?gap:0);row.melds.push(m);}
  if(out.some(r=>r.used>width))throw Error('타일이 줄을 넘칩니다.');
  return out.sort((a,b)=>b.used-a.used);
}
function place(melds,count,box,w,gap,lead){
  const step=w+2,at=new Map();
  rows(melds,count,box.w,step,gap).forEach((row,i)=>{let x=box.x+(box.w-row.used+2)/2;for(const m of row.melds){for(const t of m){at.set(t.id,[x,box.y+i*(w*RATIO+lead)]);x+=step;}x+=gap;}});
  return at;
}
/** 조합이 모두 들어가는 가장 적은 줄 수. least보다 적게 쓰지 않는다. */
function fits(melds,least,width,step,gap){for(let n=least;;n++)try{rows(melds,n,width,step,gap);return n;}catch(e){if(n>9)throw e;}}
function draw({mobile,width}){
  const w=mobile?25:36,step=w+2,side=mobile?16:40,top=mobile?142:172,lead=mobile?8:11,gap=mobile?9:14,cols=mobile?14:21,inner=width-2*side,lines=fits(game.after,mobile?6:4,inner,step,gap);
  const box={x:side,y:top,w:inner},rackTop=top+lines*(w*RATIO+lead)+(mobile?14:18),rackRows=Math.ceil(game.rack.length/cols),rackH=rackRows*(w*RATIO+4)+(mobile?48:56),height=rackTop+rackH;
  const to=place(game.after,lines,box,w,gap,lead),from=place(game.before,fits(game.before,mobile?3:2,inner,step,gap),{...box,y:top+(mobile?60:58)},w,gap,lead);
  const rackX=(width-cols*step+2)/2,rackY=rackTop+(mobile?36:42);
  game.rack.forEach((t,i)=>from.set(t.id,[rackX+i%cols*step,rackY+Math.floor(i/cols)*(w*RATIO+4)]));
  const drawn=new Map(game.rack.map((t,i)=>[t.id,i])),art=sheet(w);let css='',body='';
  // 테이블의 조합이 먼저 갈라지고, 손패가 조합 순서대로 그 위에 올라간다.
  const all=game.after.flat(),order=[...all.filter(t=>!drawn.has(t.id)),...all.filter(t=>drawn.has(t.id))],old=order.length-game.rack.length;
  order.forEach((t,i)=>{
    const [x,y]=to.get(t.id),[fx,fy]=from.get(t.id),r=drawn.get(t.id),go=i<old?.44:.475+.125*(i-old)/game.rack.length,shift=`translate(${(fx-x).toFixed(1)}px,${(fy-y).toFixed(1)}px)`;
    const seen=r===undefined||r<14?0:.05+.3*(r-14)/(game.rack.length-14);
    const enter=seen?`0%,${pct(seen)}{transform:translate(${(fx-x).toFixed(1)}px,${(fy-y-14).toFixed(1)}px);opacity:0}${pct(seen+.012)}`:`0%{transform:${shift};opacity:0}2.5%`;
    css+=`.a${i}{animation:a${i} ${SECONDS}s -.6s infinite}@keyframes a${i}{${enter},${pct(go)}{transform:${shift};opacity:1;animation-timing-function:cubic-bezier(.3,.7,.2,1)}${pct(go+.055)},96%{transform:none;opacity:1}99%,100%{transform:none;opacity:0}}`;
    body+=`<g transform="translate(${x.toFixed(1)} ${y.toFixed(1)})"><g class="a${i}">${art.use(t)}</g></g>`;
  });
  // 손패 수는 숫자를 세로로 이어 붙이고 창 하나로 하나씩 보여 준다.
  const labelY=rackTop+(mobile?24:28),size=mobile?14:16,name='Value Net의 손패',numX=side+measure(name,size,600)+8,numH=30;
  const numbers=Array.from({length:game.rack.length-13},(_,i)=>text(numX,labelY+i*numH,14+i,{fill:TABLE.accent,size,weight:800})).join('');
  const steps=game.rack.length-14;
  css+=`.n{animation:n ${SECONDS}s -.6s infinite}@keyframes n{0%,5%{transform:none;animation-timing-function:steps(${steps},end)}35%,100%{transform:translateY(${-steps*numH}px)}}`;
  css+=`.w{animation:w ${SECONDS}s -.6s infinite}@keyframes w{0%,42%{opacity:1}46%,100%{opacity:0}}.d{animation:d ${SECONDS}s -.6s infinite}@keyframes d{0%,66%{opacity:0;transform:translateY(8px)}69%,96%{opacity:1;transform:none}99%,100%{opacity:0}}`;
  const midY=rackTop+rackH/2,big=mobile?21:30;
  // 사이트 머리글처럼 흰 타일 위의 별과 노란 AI를 이름에 붙인다.
  const title=(y,size)=>{const lw=size*.78,a=measure('Rummikub',size,800),x=(width-lw-size*.26-a-measure('AI',size,800))/2+lw+size*.26;return tile(x-lw-size*.26,y-size*.36-lw*RATIO/2,lw,'joker',0)+text(x,y,'Rummikub',{fill:TABLE.ink,size,weight:800})+text(x+a,y,'AI',{fill:TABLE.accent,size,weight:800});};
  const head=mobile?title(62,42)+text(width/2,98,TAGLINE,{fill:TABLE.ink,size:21,weight:700,anchor:'middle'})
    :title(86,64)+text(width/2,128,TAGLINE,{fill:TABLE.ink,size:27,weight:700,anchor:'middle'});
  return{height,css,body:art.defs()+`<defs><clipPath id="c"><rect width="${width}" height="${height}" rx="16"/></clipPath><clipPath id="v"><rect x="${numX-4}" y="${labelY-20}" width="60" height="26"/></clipPath></defs><g clip-path="url(#c)">`
    +rect(0,0,width,height,0,TABLE.felt)+rect(0,rackTop,width,rackH,0,TABLE.rack)+head
    +`<g class="w" opacity="0">${text(side,labelY,name,{fill:TABLE.ink,size,weight:600})}<g clip-path="url(#v)"><g class="n">${numbers}</g></g></g>`
    +`<g class="d">${text(width/2,midY-(mobile?2:4),CLAIM,{fill:TABLE.ink,size:big,weight:800,anchor:'middle'})}${text(width/2,midY+(mobile?24:30),SCOPE,{fill:TABLE.sub,size:mobile?14:16,anchor:'middle'})}</g>`
    +body+'</g>'};
}
fill('hero',`<p align="center"><a href="https://oyueo-mm.github.io/RummikubAI/">${save('hero',`RummikubAI. ${TAGLINE}. ${CLAIM}. ${SCOPE}. 그림은 실제 대국에서 손패를 ${game.rack.length}개까지 모은 뒤 ${game.turn}턴에 모두 내려놓고 이기는 장면이다.`,draw,{themed:false})}</a></p>`);
