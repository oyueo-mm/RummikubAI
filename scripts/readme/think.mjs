// AI가 한 수를 고르는 과정을 실제 국면의 숫자로 그린다. Rust가 필요하다(core/src/bin/explain.rs).
import {execFileSync} from 'node:child_process';import {fileURLToPath} from 'node:url';
import {createSpectator,stepSpectator} from '../../spectator.js';
import {playerObservation} from '../../engine.js';
import {streak} from '../../research/rummi-core.js';
import {RATIO,TABLE,dot,face,fill,line,measure,rect,save,sheet,text} from './art.mjs';
import {SEED,replay} from './game.mjs';
const COLORS=['red','blue','yellow','black'],typeOf=t=>t.color==='joker'?52:COLORS.indexOf(t.color)*13+t.value-1,tileOf=k=>k===52?{color:'joker',value:0}:{color:COLORS[Math.floor(k/13)],value:k%13+1};
const counts=tiles=>{const c=Array(53).fill(0);for(const t of tiles)c[typeOf(t)]++;return c;};
const game=replay(),turn=game.held.reduce((a,b)=>b.most>=a.most?b:a).turn,state=createSpectator(SEED,['value-net','strategic-plus']);
while(state.game.turn<turn)stepSpectator(state);
const o=playerObservation(state.game,0),seed=(o.turn*2654435761+o.rack.reduce((h,t)=>Math.imul(h^typeOf(t),16777619),2166136261))>>>0;
const input=[seed,...counts(o.rack),...counts(o.board.flat()),o.opponentTileCount,o.bagCount,+o.opened,+o.opponentOpened,Math.min(2,o.passes||0),streak(o,0),streak(o,1)].join(' ')+'\n';
const moves=execFileSync('cargo',['run','--release','--quiet','--bin','explain'],{cwd:fileURLToPath(new URL('../../core/',import.meta.url)),input}).toString().trim().split('\n').map(l=>{const [best,value,ends,...placed]=l.split(' ').map(Number);return{best:!!best,value,ends,tiles:placed.flatMap((n,k)=>Array(n).fill(tileOf(k)))};});
const draw=moves.find(m=>!m.tiles.length),big=moves.reduce((a,b)=>b.tiles.length>a.tiles.length?b:a),small=moves.filter(m=>m.tiles.length&&m.ends>=0).slice(0,2);
if(!draw.best)throw Error('이 국면에서 AI가 더는 뽑지 않습니다. 그림의 설명을 고치세요.');
const shown=[draw,...small,big],pct=v=>v<.001?(v*100).toFixed(2)+'%':(v*100).toFixed(1)+'%',name=m=>m.tiles.length?`${m.tiles.length}개 내기`:'뽑기';

const alt=`${turn}턴의 실제 국면. 손패 ${o.rack.length}개로 할 수 있는 수 ${moves.length}가지를 견준다. `+shown.map(m=>`${name(m)}는 이길 확률 ${pct(m.value)}`).join(', ')+'. AI는 뽑기를 고른다.';
const picture=save('think',alt,({c,mobile:m,width})=>{
  const pad=m?18:28,w=m?17:25,tray=sheet(w);let body='',css='',y=m?34:42;
  body+=text(pad,y,`${turn}턴, AI의 손패 ${o.rack.length}개`,{fill:c.ink,size:m?17:19,weight:700})+text(m?pad:width-pad,m?y+22:y,`상대 손패 ${o.opponentTileCount}개, 남은 더미 ${o.bagCount}개`,{fill:c.sub,size:m?13:14,anchor:m?'start':'end'});
  y+=m?38:20;
  const step=w+(m?2:2),cols=Math.floor((width-2*pad+2)/step),sorted=o.rack.slice().sort((a,b)=>COLORS.indexOf(a.color)-COLORS.indexOf(b.color)||a.value-b.value);
  const trayRows=Math.ceil(sorted.length/cols),trayPad=m?8:10;body+=rect(pad-trayPad,y,width-2*pad+2*trayPad,trayRows*(w*RATIO+4)-4+2*trayPad,12,TABLE.rack);y+=trayPad;
  sorted.forEach((t,i)=>{body+=`<g transform="translate(${(pad+i%cols*step).toFixed(1)} ${(y+Math.floor(i/cols)*(w*RATIO+4)).toFixed(1)})">${tray.use(t)}</g>`;});
  y+=trayRows*(w*RATIO+4)+trayPad+(m?20:24);
  // 열: 1 후보, 2 예측, 3 상대가 끝낼 위험
  const x2=m?pad:300,x3=m?0:628,head=(x,i,title,sub)=>dot(x+11,y+5,11,c.mark)+text(x+11,y+10,i,{fill:c.surface,size:13,weight:700,anchor:'middle'})+text(x+30,y+10,title,{fill:c.ink,size:15,weight:700})+text(x+30,y+30,sub,{fill:c.sub,size:13});
  const heads=[['둘 수 있는 수 찾기',`이 국면에서는 ${moves.length}가지`],['이길 확률 예측','신경망이 수마다 계산'],['상대가 끝낼 위험','상대 손패를 64번 가정']];
  if(m){heads.forEach(([a,b],i)=>{body+=head(pad,i+1,a,b);y+=44;});y+=4;}else{body+=head(pad,1,...heads[0])+head(x2,2,...heads[1])+head(x3,3,...heads[2]);y+=48;}
  const rowH=m?96:74,barX=m?pad+14:x2,barW=m?width-2*pad-28-74:220;
  shown.forEach((mv,i)=>{
    const top=y+i*rowH,mid=top+(rowH-10)/2,delay=.3+i*.25;
    body+=rect(pad-(m?0:10),top,width-2*pad+(m?0:20),rowH-10,12,mv.best?c.soft:c.surface,` stroke="${mv.best?c.mark:c.edge}" stroke-width="${mv.best?2:1}"`);
    const tx=pad+(m?14:8),ty=m?top+28:mid+6;
    body+=text(tx,ty,name(mv),{fill:c.ink,size:16,weight:700});
    const tw=m?20:27,after=tx+measure(name(mv),16,700)+12,list=mv.tiles.length>3?mv.tiles.slice(0,m?6:5):mv.tiles;
    list.forEach((t,k)=>{body+=`<g transform="translate(${(after+k*(tw+2)).toFixed(1)} ${((m?top+22:mid)-tw*RATIO/2).toFixed(1)})">${face(t,tw)}</g>`;});
    if(mv.tiles.length>list.length)body+=text(after+list.length*(tw+2)+6,ty,'…',{fill:c.sub,size:16,weight:700});
    const by=m?top+rowH-32:mid;
    body+=rect(barX,by-6,barW,12,6,mv.best?c.surface:c.grid)+rect(barX,by-6,Math.max(4,barW*mv.value),12,6,mv.best?c.mark:c.muted,` class="b" style="animation-delay:${delay}s"`);
    body+=text(barX+barW+(m?68:78),by+6,pct(mv.value),{fill:c.ink,size:17,weight:700,anchor:'end'});
    const note=mv.ends<0?'예측이 낮아 제외':`64번 중 ${mv.ends}번`;
    body+=m?text(width-pad-14,ty,note,{fill:c.sub,size:13,anchor:'end'}):text(x3+12,mid+6,note,{fill:mv.ends<0?c.sub:c.ink,size:15,weight:600});
    if(mv.best){const kx=m?after:width-pad-58,ky=m?top+22:mid;body+=`<g class="k">${rect(kx,ky-15,58,30,15,c.mark)}${text(kx+29,ky+5.5,'선택',{fill:c.surface,size:14,weight:700,anchor:'middle'})}</g>`;}
  });
  css='.b{transform-box:fill-box;transform-origin:0 50%;animation:b .9s cubic-bezier(.2,.8,.3,1) both}@keyframes b{from{transform:scaleX(0)}}.k{transform-box:fill-box;transform-origin:center;animation:k .4s 1.6s cubic-bezier(.3,1.6,.6,1) both}@keyframes k{from{transform:scale(0)}}';
  y+=shown.length*rowH+(m?8:12);
  return{height:y,css,body:tray.defs()+rect(.5,.5,width-1,y-1,16,c.card,` stroke="${c.edge}"`)+body};
});
fill('think',picture);
console.log(alt);
