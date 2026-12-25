// 첫 그림과 같은 대국의 손패 수 그래프와 설명을 만든다.
import {dot,fill,line,rect,save,text} from './art.mjs';
import {replay} from './game.mjs';
const {turn,laid,hands,held}=replay(),peak=Math.max(...hands[0].map(h=>h[1])),best=held.reduce((a,b)=>b.most>=a.most?b:a);
const chart=save('story',`한 대국에서 두 AI의 손패 수. Value Net은 ${best.turn}턴에 ${best.count}개 중 ${best.most}개를 낼 수 있었지만 뽑았고, ${turn}턴에 ${laid}개를 모두 내려놓았다. 상대는 10~20개 사이를 오간다.`,({c,mobile,width})=>{
  const m=mobile,left=m?40:58,right=width-(m?20:32),top=m?104:96,bottom=m?320:330,max=Math.ceil(peak/10)*10,x=t=>left+(right-left)*t/turn,y=v=>bottom-(bottom-top)*v/max,small=m?13:14;
  const path=points=>points.map(([t,v],i)=>(i?'L':'M')+x(t).toFixed(1)+' '+y(v).toFixed(1)).join('');
  let body=rect(.5,.5,width-1,bottom+(m?43:47),16,c.card,` stroke="${c.edge}"`)+text(m?18:28,m?34:42,'손패 수',{fill:c.ink,size:m?17:19,weight:700});
  body+=dot(m?24:34,m?55:66,5,c.mark)+text(m?36:47,m?60:71,'낼 수 있었지만 뽑은 차례',{fill:c.sub,size:small});
  for(let v=0;v<=max;v+=10)body+=line(left,y(v),right,y(v),c.grid)+text(left-10,y(v)+5,v,{fill:c.sub,size:small,anchor:'end'});
  for(let t=10;t<turn-(m?8:3);t+=10)body+=text(x(t),bottom+24,t,{fill:c.sub,size:small,anchor:'middle'});
  body+=text(right,bottom+24,turn+'턴',{fill:c.sub,size:small,anchor:'end'});
  const mine=hands[0].slice(0,-1),fall=hands[0].slice(-2);
  body+=`<path class="l" pathLength="1" d="${path(hands[1])}" fill="none" stroke="${c.muted}" stroke-width="2" stroke-linejoin="round"/>`;
  body+=`<path class="l" pathLength="1" d="${path(mine)}" fill="none" stroke="${c.mark}" stroke-width="3" stroke-linejoin="round"/><path class="f" pathLength="1" d="${path(fall)}" fill="none" stroke="${c.mark}" stroke-width="3"/>`;
  body+='<g>'+held.map(h=>dot(x(h.turn),y(h.after),m?3.6:4.5,c.mark,` stroke="${c.card}" stroke-width="1.5" class="p" style="animation-delay:${(3*h.turn/turn).toFixed(2)}s"`)).join('')+'</g>';
  const at=(h,share)=>h.find(([t])=>t>=turn*share),a=at(hands[0],.36),b=at(hands[1],.36);
  body+=text(x(a[0])-10,y(a[1])-16,'Value Net',{fill:c.ink,size:m?15:17,weight:700,anchor:'end'})+text(x(b[0]),y(b[1])+(m?36:40),'Strategic+',{fill:c.sub,size:m?14:16,weight:600});
  const lx=x(turn)-(m?0:0);
  body+=`<g class="e">${text(lx,top-(m?14:32),`${laid}개를 한 번에`,{fill:c.ink,size:m?15:17,weight:700,anchor:'end'})}</g>`;
  const css='.l{stroke-dasharray:1;animation:l 3s linear both}@keyframes l{from{stroke-dashoffset:1}to{stroke-dashoffset:0}}.f{stroke-dasharray:1;animation:l .5s 3.2s ease-in both}.p{animation:p .3s both}@keyframes p{from{opacity:0}to{opacity:1}}.e{animation:p .4s 3.7s both}';
  return{height:bottom+(m?44:48),body,css};
});
fill('story',`${chart}

맨 위 그림과 같은 대국입니다. Value Net은 낼 수 있는 차례에도 ${held.length}번 뽑았습니다. ${best.turn}턴에는 손패 ${best.count}개 가운데 ${best.most}개를 낼 수 있었는데도 뽑았고, ${turn}턴에 남은 ${laid}개를 한 번에 내려놓고 이겼습니다.`);
console.log({turn,laid,held:held.length,best});
