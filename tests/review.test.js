import test from 'node:test';import assert from 'node:assert/strict';
import {createGame,takeAiTurn,verifyHumanMove} from '../engine.js';
import {closeRecord,recordTurn,replayRecord,startRecord} from '../ui/record.js';
import {CORE_MODELS,coreJudge,corePlan} from '../research/rummi-core.js';
import {GRADES,accuracyOf,answerOf,betterFrame,chancesOf,commentOf,gradeOf,gradesOf,momentsOf,nextMoment,questionOf,summaryOf} from '../ui/review.js';
import {createAnalyst} from '../ui/analyst.js';
import {useWeights} from '../server/weights.mjs';
await useWeights();
function reelOf(seed,models,turns=200){
  const game=createGame(seed),record=startRecord(game,{mode:'ai',ai:models[1],id:'g'+seed,at:0});
  while(!game.finished&&record.turns.length<turns){const p=game.active,{action}=takeAiTurn(game,p,models[p]);recordTurn(record,p,action,game);}
  return replayRecord(closeRecord(record,game));
}
const judge=reel=>reel.records.map((_,i)=>{const {obs,placed}=questionOf(reel,i);return answerOf(coreJudge(obs,placed),obs);});
const games=[7,8].map(seed=>{const reel=reelOf(seed,['strategic-plus','value-net']);return{reel,entries:judge(reel)};});
const entry=(value,mine,more={})=>({value,mine,second:null,risk:0,mineRisk:0,options:5,best:null,...more});

test('the reviewer is the default AI: it agrees with every turn that AI played',()=>{
  let turns=0;
  for(const {reel,entries} of games)reel.records.forEach((r,i)=>{
    const {obs}=questionOf(reel,i),plan=corePlan(obs,CORE_MODELS['value-net']).plan;
    if(entries[i].mine<=entries[i].value&&(entries[i].mine<entries[i].value||r.player))assert.deepEqual(entries[i].best?.placed.map(id=>obs.rack.find(t=>t.id===id)).map(t=>t.color+t.value).sort()||[],(plan?obs.rack.filter(t=>!plan.remaining.some(x=>x.id===t.id)):[]).map(t=>t.color+t.value).sort());
    if(r.player!==1)return;
    turns++;assert.equal(entries[i].mine,entries[i].value,'turn '+(i+1));assert.ok([null,'best','great'].includes(gradesOf(reel,entries)[i]));
  });
  assert.ok(turns>40);assert.equal(accuracyOf(games[0].reel,games[0].entries,1),100);
});
test('the move shown instead is legal, keeps every tile and matches the comment',()=>{
  let shown=0;
  for(const {reel,entries} of games)for(const n of momentsOf(reel,entries)){
    const i=n-1,frame=reel.frames[i],r=reel.records[i],{game,last}=betterFrame(reel,entries,i);
    assert.equal(r.player,0);assert.ok(entries[i].mine<entries[i].value&&commentOf(reel,entries,i).endsWith('요.'));
    if(entries[i].best)assert.ok(verifyHumanMove(frame,game.board,game.racks[r.player],r.player).valid);
    assert.equal(new Set([...game.board.flat(),...game.racks.flat(),...game.bag].map(t=>t.id)).size,106);assert.equal(last.used,entries[i].best?.placed.length||0);shown++;
  }
  assert.ok(shown>2);
});
test('grades follow the loss, and a turn without a choice gets none',()=>{
  const grade=(...x)=>gradeOf(entry(...x),14);
  assert.deepEqual([[.6,.6],[.6,.58],[.6,.54],[.6,.45],[.6,.3]].map(x=>grade(...x)),['best','good','inaccuracy','mistake','blunder']);
  assert.equal(grade(.6,.6,{second:.4}),'great');assert.equal(grade(.6,.6,{options:1}),null);assert.equal(gradeOf(null,14),null);
  const win={board:[],placed:Array(14).fill('t1')};
  assert.equal(grade(1,1,{second:.4,best:win}),'best','going out is no surprise');assert.equal(grade(1,.99,{best:win}),'mistake','a missed win is never a good move');
});
test('the comment names what would have been better',()=>{
  const tile=i=>({id:'t'+i,color:'red',value:1}),reel=(used,bag=[tile(90)])=>({records:[{player:0,used,placed:[]}],frames:[{bag,opened:[true,true],racks:[Array.from({length:14},(_,i)=>tile(i)),[]]}]});
  const say=(used,e,bag)=>commentOf(reel(used,bag),[e],0),best=n=>({board:[],placed:Array.from({length:n},(_,i)=>'t'+i)});
  assert.equal(say(3,entry(.6,.5)),'내지 않고 뽑는 편이 나았어요.');assert.equal(say(3,entry(.6,.5),[]),'내지 않고 패스하는 편이 나았어요.');
  assert.equal(say(0,entry(.6,.5,{best:best(4)})),'4개를 내는 편이 나았어요.');assert.equal(say(3,entry(.6,.5,{best:best(4),risk:.1,mineRisk:.4})),'3개 대신 4개를 내는 편이 나았어요. 상대가 바로 끝낼 확률이 10% 대신 40%가 됐어요.');
  assert.equal(say(3,entry(.6,.5,{best:best(3)})),'같은 3개라도 다른 타일을 내는 편이 나았어요.');assert.equal(say(0,entry(1,.5,{best:best(14)})),'남은 타일 14개를 모두 내고 끝낼 수 있었어요.');
  assert.equal(say(14,entry(1,1,{best:best(14)})),'남은 타일을 모두 내고 이겼어요.');assert.equal(say(0,entry(.5,.5,{options:1})),'낼 수 있는 타일이 없었어요.');
});
test('the graph runs from the first turn to the real result; the summary counts every graded turn',()=>{
  for(const {reel,entries} of games){
    const points=chancesOf(reel,entries);assert.equal(points.length,reel.records.length+1);assert.ok(points.every(x=>x>=0&&x<=1));assert.equal(points.at(-1),reel.record.result==='draw'?.5:1-reel.record.result);
    const sum=summaryOf(reel,entries);assert.equal(sum.flatMap(s=>s.counts).reduce((a,b)=>a+b),gradesOf(reel,entries).filter(Boolean).length);assert.equal(sum[0].counts.length,GRADES.length);
    const partial=entries.map((e,i)=>i<5?e:null);assert.equal(chancesOf(reel,partial)[9],null);assert.doesNotThrow(()=>summaryOf(reel,partial));
  }
  assert.deepEqual([nextMoment([3,9],0),nextMoment([3,9],3),nextMoment([3,9],9),nextMoment([],2)],[3,9,3,null]);
});
test('the analyst asks for each turn once, continues after a stop and reports a broken worker',()=>{
  const {reel}=games[0],total=reel.records.length,asked=[];let limit=10,broken=false,last=null;
  const open=()=>{const w={terminate(){w.dead=true;},postMessage({index}){asked.push(index);if(asked.length<=limit)queueMicrotask(()=>!w.dead&&w.onmessage({data:{index,entry:entry(.5,.5)}}));}};queueMicrotask(()=>!w.dead&&(broken?w.onerror():w.onmessage({data:{ready:true}})));return w;};
  const analyst=createAnalyst({open,slots:2,onProgress:s=>{last=s;}}),settle=()=>new Promise(r=>setTimeout(r,20));
  return (async()=>{
    analyst.study(reel);await settle();analyst.stop();const done=last.done;assert.equal(done,10);assert.equal(reel.records[asked[0]].player,0);
    asked.length=0;limit=1e9;const again=analyst.study(reel);assert.equal(again.done,done);await settle();
    assert.equal(again.done,total);assert.ok(again.entries.every(Boolean)&&!again.failed);assert.equal(new Set(asked).size,asked.length);assert.equal(asked.length,total-done);
    broken=true;const other=analyst.study(games[1].reel);await settle();assert.equal(other.failed,true);assert.equal(last,other);
  })();
});
