// 관전 화면의 기본 대국을 다시 두어 README 첫 부분의 설명과 손패 그래프를 만든다.
import {createSpectator,spectatorFinished,stepSpectator} from '../../spectator.js';
import {playerObservation} from '../../engine.js';
import {CORE_MODELS,corePlan} from '../../research/rummi-core.js';
import {fill,line,save,text} from './svg.mjs';
const state=createSpectator(20261123,['value-net','strategic-plus']),hands=[[[0,14]],[[0,14]]],held=[];let last=0;
while(!spectatorFinished(state)){
  const {active:p,turn}=state.game,before=state.game.racks[p].length;
  const could=p===0?corePlan(playerObservation(state.game,0),CORE_MODELS['exact-max']).plan?.used||0:0;
  stepSpectator(state);
  const after=state.game.racks[p].length;hands[p].push([turn,after]);
  if(could&&after>before)held.push([turn,after]);
  last=before-after;
}
const {turn,winner,racks}=state.game;
if(winner!==0||racks[0].length)throw Error('기본 대국의 결과가 달라졌습니다. README 첫 부분의 설명을 직접 고치세요.');
hands[1].push([turn,racks[1].length]);

const story=`낼 수 있는데도 ${held.length}번 뽑았고, ${turn}턴에 남은 ${last}개를 한 번에 내려놓고 이겼습니다.`;
const chart=save('story',`한 대국에서 두 AI의 손패 수. Value Net은 ${Math.max(...hands[0].map(h=>h[1]))}개까지 모은 뒤 ${turn}턴에 0개가 된다.`,c=>{
  const left=28,right=590,top=58,bottom=250,max=Math.ceil(Math.max(...hands.flat().map(h=>h[1]))/10)*10,x=t=>left+(right-left)*t/turn,y=n=>bottom-(bottom-top)*n/max;
  const path=points=>points.map(([t,n],i)=>(i?'L':'M')+x(t).toFixed(1)+' '+y(n).toFixed(1)).join(' ');
  let body=text(0,16,'손패 수',{fill:c.ink,size:15,weight:600});
  body+=`<circle cx="6" cy="34" r="4" fill="${c.mark}"/>`+text(18,39,'낼 수 있는데 뽑은 차례',{fill:c.sub,size:13});
  for(let n=0;n<=max;n+=10)body+=line(left,y(n),right,y(n),c.grid)+text(left-8,y(n)+4,n,{fill:c.sub,size:13,anchor:'end'});
  for(let t=10;t<turn-3;t+=10)body+=text(x(t),bottom+20,t,{fill:c.sub,size:13,anchor:'middle'});
  body+=text(right,bottom+20,turn+'턴',{fill:c.sub,size:13,anchor:'end'});
  body+=`<path d="${path(hands[1])}" fill="none" stroke="${c.muted}" stroke-width="2" stroke-linejoin="round"/><path d="${path(hands[0])}" fill="none" stroke="${c.mark}" stroke-width="2.5" stroke-linejoin="round"/>`;
  body+=held.map(([t,n])=>`<circle cx="${x(t).toFixed(1)}" cy="${y(n).toFixed(1)}" r="4" fill="${c.mark}" stroke="${c.surface}" stroke-width="1.5"/>`).join('');
  const label=hands[0].find(([t])=>t>=turn*.35),other=hands[1].find(([t])=>t>=turn*.35);
  body+=text(x(label[0])-6,y(label[1])-14,'Value Net',{fill:c.ink,size:15,weight:600,anchor:'end'})+text(x(other[0]),y(other[1])+36,'Strategic+',{fill:c.sub,size:15});
  body+=text(right,top-18,`${last}개를 한 번에`,{fill:c.ink,size:15,weight:600,anchor:'end'});
  return{height:bottom+30,body};
});
fill('story',`![Value Net과 Strategic+의 대국. Value Net이 손패를 모으다가 ${turn}턴에 ${last}개를 한 번에 내려놓고 이긴다.](docs/readme/spectate.gif)

아래쪽이 이 저장소의 기본 AI인 Value Net입니다. ${story}

${chart}`);
console.log(story);
