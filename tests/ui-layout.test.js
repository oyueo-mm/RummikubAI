import test from 'node:test';import assert from 'node:assert/strict';
import {boardHeight,fitBoard,fitRack,stableBoard} from '../ui/layout.js';
import {isSavedGame} from '../ui/save.js';
import {createGame} from '../engine.js';
import {createSpectator,stepSpectator} from '../spectator.js';
import {useWeights} from '../server/weights.mjs';
await useWeights();
test('table tiles shrink only as far as needed to stay visible',()=>{
  assert.equal(fitBoard([3,3],900,400),60);
  const melds=Array(16).fill(4),w=fitBoard(melds,900,300);assert.ok(w<60&&boardHeight(melds,900,w)<=300&&boardHeight(melds,900,w+1)>300);
  assert.equal(fitBoard([3,3],900,400,{keep:52}),52,'small gains do not resize the table');assert.equal(fitBoard(melds,900,300,{keep:58}),w,'a size that no longer fits is dropped');
  assert.equal(boardHeight([13],300,24),Infinity);
});
test('rack grid always fits its width and a single draw rarely changes it',()=>{
  for(let count=1;count<=40;count++)for(const width of [300,366,700,1000]){const {cols,w,rows}=fitRack(count,width);assert.ok(cols*w+(cols-1)*4<=width,count+'@'+width);assert.ok(cols*rows>=count);}
  assert.deepEqual(fitRack(15,366),fitRack(16,366));
});
test('stable order keeps surviving melds in place and never changes their tiles',()=>{
  const m=(...ids)=>ids.map(id=>({id})),after=[m('x','y','z'),m('g','h','i','n'),m('a','b','c')];
  const result=stableBoard([m('a','b','c'),m('g','h','i')],after);
  assert.deepEqual(result.map(x=>x.map(t=>t.id).join('')),['abc','ghin','xyz']);assert.ok(result.every(x=>after.includes(x)));
});
test('saved games must be complete and legal',()=>{
  const game=createGame(3),wrap=g=>JSON.parse(JSON.stringify({version:1,gameMode:'ai',mode:'value-net',game:g}));
  assert.equal(isSavedGame(wrap(game)),true);assert.equal(isSavedGame(null),false);
  const lost=wrap(game);lost.game.bag.pop();assert.equal(isSavedGame(lost),false);
  const twin=wrap(game);twin.game.bag[0]=twin.game.bag[1];assert.equal(isSavedGame(twin),false);
});
test('only networks report a win estimate to the viewer',()=>{
  const watch=createSpectator(4,['value-net','greedy']);stepSpectator(watch);stepSpectator(watch);
  assert.ok(watch.records[0].value>0&&watch.records[0].value<1);assert.equal(watch.records[1].value,undefined);
});
