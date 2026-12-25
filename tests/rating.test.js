import test from 'node:test';import assert from 'node:assert/strict';
import {LEVELS} from '../ui/views.js';
import {LEVEL_RATINGS,START,bestTest,chanceAgainst,isRating,isSettled,newRating,rate,rateAll,unrated} from '../ui/rating.js';
import {seededRandom} from '../engine.js';
const game=(ai,result,more={})=>({mode:'ai',ai,result,at:1,turns:[{p:0,a:'d'},{p:1,a:'d'}],...more});
test('the four levels have strengths in the order in which they are offered',()=>{
  const values=LEVELS.map(l=>LEVEL_RATINGS[l.id]);assert.deepEqual(values,values.slice().sort((a,b)=>a-b));assert.equal(new Set(values).size,4);assert.equal(Object.keys(LEVEL_RATINGS).length,4);
});
test('winning raises the rating, losing lowers it, and an expected loss costs next to nothing',()=>{
  const from=newRating(),won=rate(from,game('exact-max',0)),lost=rate(from,game('exact-max',1)),drawn=rate(from,game('exact-max','draw'));
  assert.ok(won.r>drawn.r&&drawn.r>lost.r&&won.r>START&&lost.r<START);assert.ok(won.d<from.d);assert.deepEqual([from.n,won.n,won.log.length],[0,1,1]);
  const hopeless=rate(from,game('value-net',1));assert.ok(hopeless.r<=START&&START-hopeless.r<2);assert.ok(rate(from,game('value-net',0)).r>START+200);
});
test('only finished games against a level, on an unknown deal and without hints, count',()=>{
  const from=newRating();
  for(const [record,why] of [[game('exact-max','quit'),'quit'],[game('exact-max',0,{again:1}),'again'],[game('belief-net',0),'opponent'],[game(null,0,{mode:'local'}),'opponent'],[game('greedy',0,{turns:[{p:0,a:'d',h:1}]}),'hint']]){assert.equal(unrated(record),why);assert.equal(rate(from,record),from);}
  assert.equal(unrated(game('greedy',0,{daily:3})),null);
});
test('the rating finds a player of known strength from far away and keeps following them',()=>{
  const random=seededRandom(7),ids=Object.keys(LEVEL_RATINGS);
  for(const strength of [400,1000,1500]){
    let rating=newRating(),sum=0,at=0;
    const some=n=>{for(let i=0;i<n;i++){const ai=bestTest(rating);rating=rate(rating,game(ai,random()<chanceAgainst(strength,ai)?0:1,{at:at++}));}};
    some(60);assert.ok(isSettled(rating));for(let i=0;i<200;i++){some(1);sum+=rating.r;}
    assert.ok(Math.abs(sum/200-strength)<90,strength+' was rated '+Math.round(sum/200));assert.ok(isRating(JSON.parse(JSON.stringify(rating)))&&rating.log.length===200);
  }
  assert.ok(ids.includes(bestTest(newRating())));
});
test('past games give the same rating in any order of storage; a rating never falls below zero',()=>{
  const list=[game('greedy',0,{at:1}),game('exact-max',1,{at:2}),game('strategic-plus',0,{at:3})];assert.deepEqual(rateAll(list),rateAll(list.slice().reverse()));
  assert.ok(rateAll(Array.from({length:80},(_,at)=>game('greedy',1,{at}))).r>=0);
  for(const bad of [null,{},{...newRating(),r:NaN},{...newRating(),log:[{}]}])assert.ok(!isRating(bad));
});
