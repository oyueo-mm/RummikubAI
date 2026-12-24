/** Draws a vertical picture (1080 × 1920) for stories and messengers. Flat colours, same tiles as the table. */
import {levelOf,modelInfo} from './views.js';
import {NAME,SITE} from './brand.js';
const W=1080,H=1920,FONT='Pretendard,"Apple SD Gothic Neo","Noto Sans KR","Malgun Gothic",Inter,system-ui,sans-serif';
const INK={red:'#cf2f3f',blue:'#1f5bd0',yellow:'#c07600',black:'#1d2632',joker:'#7a45b5'};
const ADDRESS=SITE.replace(/^https:\/\/|\/$/g,'');

function box(ctx,x,y,w,h,r,fill){
  ctx.beginPath();ctx.moveTo(x+r,y);ctx.arcTo(x+w,y,x+w,y+h,r);ctx.arcTo(x+w,y+h,x,y+h,r);ctx.arcTo(x,y+h,x,y,r);ctx.arcTo(x,y,x+w,y,r);ctx.closePath();ctx.fillStyle=fill;ctx.fill();
}
function text(ctx,value,x,y,size,{color='#fff',weight=800,align='center',max=W-140}={}){
  ctx.font=weight+' '+size+'px '+FONT;while(ctx.measureText(value).width>max&&size>20)ctx.font=weight+' '+(size-=2)+'px '+FONT;
  ctx.fillStyle=color;ctx.textAlign=align;ctx.textBaseline='middle';ctx.fillText(value,x,y);
}
function tile(ctx,t,x,y,w,fresh){
  const h=w*1.32;if(fresh)box(ctx,x-5,y-5,w+10,h+10,w*.14,'#ffd166');
  box(ctx,x,y,w,h,w*.1,t?'#fffdf8':'#8fa9d3');if(t)text(ctx,t.color==='joker'?'★':String(t.value),x+w/2,y+h*.53,w*.54,{color:INK[t.color]});
}
/** Melds in centred rows, as large as the space allows. */
function table(ctx,melds,top,height,fresh){
  const room=W-120;let rows,w=106;
  do{
    w-=2;rows=[];
    for(const meld of melds){const width=meld.length*w*1.05-w*.05,row=rows.at(-1);if(row&&row.width+w*.42+width<=room){row.width+=w*.42+width;row.melds.push(meld);}else rows.push({width,melds:[meld]});}
  }while(w>24&&(rows.length*w*1.62-w*.3>height||rows.some(row=>row.width>room)));
  const gap=w*.05,space=w*.42,line=w*1.62;
  let y=top+(height-(rows.length*line-w*.3))/2;
  for(const row of rows){let x=(W-row.width)/2;for(const meld of row.melds){for(const t of meld){tile(ctx,t,x,y,w,fresh.has(t.id));x+=w+gap;}x+=space-gap;}y+=line;}
}
function start(canvas){
  canvas.width=W;canvas.height=H;const ctx=canvas.getContext('2d');
  ctx.fillStyle='#1a3560';ctx.fillRect(0,0,W,H);ctx.fillStyle='#24467c';ctx.fillRect(0,690,W,830);return ctx;
}
/** The picture of a finished game. `reel` is the replayed record. */
export function drawResult(canvas,record,reel){
  const ctx=start(canvas),end=reel.frames.at(-1),ai=record.mode==='ai',level=ai&&(levelOf(record.ai)||modelInfo(record.ai).name);
  const [first,second]=record.result==='draw'?[ai?level+' AI와':'둘이서','비겼어요']:record.result==='quit'?[ai?level+' AI와':'둘이서','두던 판']:ai?[level+' AI'+(record.result?'에게':'를'),record.result?'졌어요':'이겼어요!']:['플레이어 '+(record.result+1),'승리'];
  text(ctx,NAME,W/2,290,44,{color:'#b9cbe8',weight:700});
  text(ctx,first,W/2,400,92);text(ctx,second,W/2,520,120,{color:record.result===0&&ai?'#ffd166':'#fff'});
  text(ctx,record.turns.length+'턴',W/2,630,44,{color:'#dfe8f7',weight:700});
  const last=[...reel.records].reverse().find(r=>r.action==='meld');
  table(ctx,end.board,730,750,new Set(last?.placed||[]));
  text(ctx,ai&&record.result===0?'너도 이겨 볼래?':'한 판 둬 볼래?',W/2,1590,56);
  text(ctx,ADDRESS,W/2,1660,38,{color:'#b9cbe8',weight:600});
}
/** The picture that invites people to beat the strongest level; the empty band is for a story's link sticker. */
export function drawChallenge(canvas,melds){
  const ctx=start(canvas);
  text(ctx,NAME+' AI',W/2,290,48,{color:'#b9cbe8',weight:700});
  text(ctx,levelOf('value-net'),W/2,410,132,{color:'#ffd166'});text(ctx,'깰 수 있어?',W/2,560,132);
  table(ctx,melds,730,750,new Set());
  return ctx;
}
