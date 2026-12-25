import test from 'node:test';import assert from 'node:assert/strict';
import {takeAiTurn} from '../engine.js';
import {closeRecord,recordTurn,replayRecord,startRecord} from '../ui/record.js';
import {compareResults,dailyGame,dailyResult,dailyText,dayLabel,dayOf,dayStart,decodeDaily,encodeDaily,squaresOf,streakOf} from '../ui/daily.js';
import {useWeights} from '../server/weights.mjs';
await useWeights();
const NAMES={name:'이름',level:'매우 어려움'};
function play(day,limit=400){
  const game=dailyGame(day),record=startRecord(game,{mode:'ai',ai:'value-net',id:'x',at:dayStart(day)+5});record.daily=day;
  while(!game.finished&&record.turns.length<limit){const p=game.active,{action}=takeAiTurn(game,p,p?'value-net':'exact-max');recordTurn(record,p,action,game,{hint:p===0&&record.turns.length===2});}
  return closeRecord(record,game);
}
test('the day changes at midnight in Korea',()=>{
  assert.equal(dayOf(Date.UTC(2026,11,25,14,59,59)),0);assert.equal(dayOf(Date.UTC(2026,11,25,15)),1);assert.equal(dayOf(Date.UTC(2026,11,26,15)),2);
  assert.equal(dayOf(dayStart(400)),400);assert.equal(dayOf(dayStart(400)-1),399);assert.equal(dayLabel(1),'12월 26일');assert.equal(dayLabel(7),'1월 1일');
});
test('everyone gets the same deal on a day, forever, and another one the next day',()=>{
  const deal=day=>startRecord(dailyGame(day),{mode:'ai',ai:'value-net',id:'x'}).deal.join();
  assert.ok(deal(1).startsWith('0f2h0w0z0x281l0s2r1i230l2m05,000a1n171a2x1m1o1u2q13041y29'),'a published deal must never change');
  assert.equal(new Set(Array.from({length:800},(_,i)=>deal(i+1))).size,800);
});
test('the opponent answers the same moves in the same way, so results can be compared',()=>assert.deepEqual(play(3).turns.map(t=>[t.a,t.b]),play(3).turns.map(t=>[t.a,t.b])));
test('a result matches the game and the pasted text gives no tile away',()=>{
  const record=play(1),r=dailyResult(record),reel=replayRecord(record);
  assert.equal(r.o,record.result===0?'w':record.result===1?'l':'d');assert.equal(r.t,record.turns.length);assert.equal(r.l,reel.frames.at(-1).racks[0].length);assert.equal(r.h,1);assert.equal(r.on,1);
  assert.equal(squaresOf(r).length,record.turns.filter(t=>t.p===0).length);assert.equal(squaresOf({s:'0136 7z'.replace(' ','')}).join(''),'011233');
  const text=dailyText(1,r,NAMES);assert.match(text,/^이름 오늘의 판 1번\nAI\(매우 어려움\) 상대 .*힌트 1번\n[⬜🟨🟧🟥\n…]+$/u);
  const left=dailyResult(play(1,5));assert.equal(left.o,'q');assert.equal(left.t,5);
  assert.ok(dailyText(1,{...r,s:'0'.repeat(120)},NAMES).split('\n').length<=7);
});
test('links carry a day and a result; damaged and future ones are refused',()=>{
  const r=dailyResult(play(2));assert.deepEqual(decodeDaily(encodeDaily(2,r),2),{day:2,friend:{o:r.o,t:r.t,l:r.l,m:r.m,h:r.h}});assert.deepEqual(decodeDaily('2',9),{day:2,friend:null});
  for(const bad of ['','0','x','3','2-w','2-w-10-0-5','2-w-10-0-5-<b>','2-w-999-0-5-0','-1','2-w-10-0-5-0-1'])assert.throws(()=>decodeDaily(bad,2),Error,bad);
});
test('better results are ordered: wins, quick wins, draws, close losses, given up',()=>{
  const list=[{o:'w',t:30,l:0},{o:'w',t:50,l:0},{o:'d',t:90,l:3},{o:'l',t:40,l:2},{o:'l',t:20,l:9},{o:'q',t:4,l:14}];
  for(let i=0;i<list.length;i++)for(let j=0;j<list.length;j++)assert.equal(Math.sign(compareResults(list[i],list[j])),Math.sign(j-i));
});
test('a streak counts finished games started on their own day and survives until the day is over',()=>{
  const on={o:'l',on:1};
  assert.equal(streakOf({},5),0);assert.equal(streakOf({3:on,4:on},5),2);assert.equal(streakOf({3:on,4:on,5:on},5),3);assert.equal(streakOf({3:on},5),0);
  assert.equal(streakOf({3:on,4:{o:'l',on:0},5:on},5),1,'a day played later does not mend the gap');assert.equal(streakOf({4:on,5:{o:'q',on:1}},5),1);
});
