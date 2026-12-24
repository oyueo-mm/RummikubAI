import test from 'node:test';import assert from 'node:assert/strict';
import {createGame} from '../engine.js';
import {createThinker} from '../ui/think.js';
/** A stand-in for the worker: records what it is sent, answers when told to. */
const fake=()=>{const made=[];return{made,open(){const w={sent:[],postMessage:m=>w.sent.push(m),terminate(){w.dead=true;}};made.push(w);return w;}};};
const reply=(w,extra={})=>w.onmessage({data:{id:w.sent.at(-1).id,game:{turn:2},result:{action:'draw'},...extra}});
test('questions wait until the worker is ready and get their own answer',async()=>{
  const {made,open}=fake(),thinker=createThinker(open),answer=thinker.ask({turn:1},'value-net');assert.equal(made[0].sent.length,0);
  made[0].onmessage({data:{ready:true}});assert.equal(made[0].sent.length,1);reply(made[0]);assert.deepEqual(await answer,{game:{turn:2},result:{action:'draw'}});
  const next=thinker.ask({turn:3},'value-net');assert.equal(made.length,1,'the worker is reused');reply(made[0],{error:'bad'});await assert.rejects(next,/bad/);
});
test('a new question stops a computation that nobody waits for',async()=>{
  const {made,open}=fake(),thinker=createThinker(open);let late=false;thinker.ask({turn:1},'a').then(()=>{late=true;});made[0].onmessage({data:{ready:true}});
  const second=thinker.ask({turn:5},'b');assert.ok(made[0].dead);made[1].onmessage({data:{ready:true}});reply(made[1]);await second;assert.equal(late,false);
});
test('without a worker the turn is computed on the page',async()=>{
  const game=createGame(1),before=JSON.stringify(game);
  for(const open of [()=>{throw Error('no worker');},()=>{const w={postMessage(){},terminate(){}};queueMicrotask(()=>w.onerror());return w;}]){
    const {game:next,result}=await createThinker(open).ask(game,'greedy');assert.equal(next.turn,2);assert.ok(['meld','draw'].includes(result.action));assert.equal(JSON.stringify(game),before);
  }
});
