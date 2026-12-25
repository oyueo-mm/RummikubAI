import test from 'node:test';import assert from 'node:assert/strict';
import {buildTiles,createGame,drawFor,endTurn,playerObservation,takeAiTurn,validateMeld,verifyHumanMove,solveBoardRearrangement} from '../engine.js';
import {CORE_MODELS,corePlan,coreReady,streak} from '../research/rummi-core.js';
import {useWeights} from '../server/weights.mjs';
await useWeights();
const t=(id,color,value)=>({id,color,value});
const check=g=>{const ids=[...g.bag,...g.racks.flat(),...g.board.flat()].map(x=>x.id);assert.equal(ids.length,106);assert.equal(new Set(ids).size,106);assert.ok(g.board.every(m=>validateMeld(m).valid));};

test('WebAssembly core and weights load',()=>assert.equal(coreReady(),true));

test('core models play whole games legally and keep all 106 tiles',()=>{
  for(const [model,seeds] of [['exact-max',12],['value-net',4]])for(let seed=700;seed<700+seeds;seed++){
    const g=createGame(seed);
    while(!g.finished&&g.turn<200){takeAiTurn(g,g.active,g.active===0?model:'greedy');check(g);}
    assert.ok(g.finished,model+' '+seed);
  }
});

test('belief search plays legally in mid-game positions',()=>{
  const g=createGame(41);while(!g.finished&&g.turn<24)takeAiTurn(g,g.active,'exact-max');
  for(let i=0;i<2&&!g.finished;i++){takeAiTurn(g,g.active,'belief-net');check(g);}
});

test('exact-max is never worse than the old bounded exact cover',()=>{
  let compared=0;
  for(let seed=1;seed<=25;seed++){
    const g=createGame(seed);
    while(!g.finished&&g.turn<60){
      const o=playerObservation(g);
      if(o.opened&&o.board.flat().length+o.rack.length<=15){
        const old=solveBoardRearrangement(o.board,o.rack),now=corePlan(o,CORE_MODELS['exact-max']).plan;
        assert.ok((now?.used??0)>=(old?.used??0));compared++;
      }
      takeAiTurn(g,g.active,'greedy');
    }
  }
  assert.ok(compared>5,String(compared));
});

test('opening melds never touch the existing table and score at least 30',()=>{
  let opened=0;
  for(let seed=1;seed<=40;seed++){
    const g=createGame(seed);
    while(!g.finished&&g.turn<60&&!(g.opened[0]&&g.opened[1])){
      const o=playerObservation(g),plan=corePlan(o,CORE_MODELS['exact-max']).plan;
      if(plan&&!o.opened){assert.ok(verifyHumanMove(g,plan.board,plan.remaining,g.active).valid);opened++;}
      takeAiTurn(g,g.active,'exact-max');
    }
  }
  assert.ok(opened>=40);
});

test('decisions depend only on public information',()=>{
  const g=createGame(88);while(g.turn<20&&!g.finished)takeAiTurn(g,g.active,'exact-max');
  const p=g.active,q=1-p,hidden=[...g.bag,...g.racks[q]].reverse(),n=g.racks[q].length;
  const h={...g,racks:g.racks.slice(),bag:hidden.slice(n)};h.racks[q]=hidden.slice(0,n);
  for(const model of ['value-net','belief-net'])assert.deepEqual(corePlan(playerObservation(h,p),CORE_MODELS[model]),corePlan(playerObservation(g,p),CORE_MODELS[model]));
});

test('public turn log records placements and draws without revealing the drawn tile',()=>{
  const g=createGame(5);for(let i=0;i<30&&!g.finished;i++)takeAiTurn(g,g.active,'exact-max');
  const o=playerObservation(g),seen=new Set(o.board.flat().map(x=>x.id));
  assert.ok(o.history.some(e=>e.action==='draw')&&o.history.some(e=>e.action==='meld'));
  for(const e of o.history){assert.equal(e.action==='meld',e.placed.length>0);for(const x of [...e.placed,...e.table])assert.ok(seen.has(x.id));}
});

test('untouched melds stay as they are when a play does not need them',()=>{
  const board=[[t('a','red',1),t('b','red',2),t('c','red',3)],[t('d','blue',9),t('e','yellow',9),t('f','black',9)]];
  const obs={player:0,turn:9,active:0,opened:true,opponentOpened:true,rack:[t('g','red',9)],board,opponentTileCount:5,bagCount:20};
  const {plan}=corePlan(obs,CORE_MODELS['exact-max']);
  assert.equal(plan.used,1);assert.deepEqual(plan.board[0].map(x=>x.id),['a','b','c']);
});

test('a failing core hands the turn to the JavaScript AI',()=>{
  const g=createGame(5),warn=console.warn,config=CORE_MODELS['value-net'];let warned=0;
  console.warn=()=>warned++;CORE_MODELS['value-net']={get worlds(){throw Error('core failure');}};
  try{const r=takeAiTurn(g,0,'value-net');assert.equal(g.active,1);assert.notEqual(r.action,'none');assert.equal(warned,1);check(g);}
  finally{console.warn=warn;CORE_MODELS['value-net']=config;}
});

test('turns in a row without a meld are counted beyond the kept history',()=>{
  const game=createGame(7);
  for(let i=0;i<60;i++){drawFor(game,game.active);endTurn(game);}
  const obs=playerObservation(game);
  assert.ok(obs.history.length<60);
  assert.equal(streak(obs,0),30);
  assert.equal(streak(obs,1),30);
  const old={...obs,history:obs.history.map(({dry,...e})=>e)};
  assert.equal(streak(old,0),12);
});
