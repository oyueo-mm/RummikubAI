import test from 'node:test';import assert from 'node:assert/strict';
import {AI_MODELS,createGame,takeAiTurn} from '../engine.js';
import {closeRecord,recordTurn,replayRecord,startRecord} from '../ui/record.js';
import {decodeGame,encodeGame} from '../ui/share.js';
import {useWeights} from '../server/weights.mjs';
await useWeights();
function play(seed,models,limit=300,mode='ai'){
  const game=createGame(seed),record=startRecord(game,{mode,ai:models[1],id:'x',at:Date.UTC(2026,11,25,3,4)});
  while(!game.finished&&record.turns.length<limit){const p=game.active,{action}=takeAiTurn(game,p,models[p]);recordTurn(record,p,action,game,{});}
  return closeRecord(record,game);
}
test('a game survives the trip through a link that messengers can carry',()=>{
  const sizes=[];
  for(const record of [...[1,2,3,4,5,6].map(s=>play(s,['exact-max','value-net'])),play(7,['greedy','greedy'],9),play(8,['strategic-plus','exact-max'],300,'local')]){
    const text=encodeGame(record),back=decodeGame(text);sizes.push(text.length);assert.match(text,/^[\w-]+$/);
    for(const key of ['at','mode','ai','deal','result','left','quit'])assert.deepEqual(back[key],record[key],key);
    assert.deepEqual(back.turns,record.turns.map(({p,a,b})=>b===undefined?{p,a}:{p,a,b}));assert.equal(replayRecord(back).records.length,record.turns.length);
  }
  console.log('link sizes',sizes.join());assert.ok(Math.max(...sizes)<1900);
});
test('a cut or altered link is refused, never shown as a different game',()=>{
  const text=encodeGame(play(2,['exact-max','value-net']));
  for(const bad of ['','A','!!',text.slice(0,200),text.slice(0,-20),'B'.repeat(900)])assert.throws(()=>decodeGame(bad));
});
test('new models go to the end of the list: links store the position of the opponent',()=>{
  const known=['random','greedy','joker-safe','exact','strategic','strategic-plus','global-cover','belief-uct','belief-puct','exit-apprentice','exact-max','value-net','belief-net'];
  assert.deepEqual(AI_MODELS.slice(0,known.length).map(m=>m.id),known);
});
