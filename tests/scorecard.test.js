import test from 'node:test';
import assert from 'node:assert/strict';
import {card,plan,rating,OPPONENTS} from '../scripts/harness/scorecard.mjs';

test('the rating reproduces a player whose scores are exactly as expected',()=>{
  const games=[1979,2034,2019,2070].map(elo=>({elo,score:1/(1+10**((elo-2100)/400)),half:.02})),{elo,half}=rating(games);
  assert.ok(Math.abs(elo-2100)<.01);
  // Four matches of ±2 points each, 100 rating points being about 14 score points.
  assert.ok(half>6&&half<8,String(half));
});
test('a card is read from logs of all its jobs and leaves out the zero line',()=>{
  const time='2026-12-28T22:00:00.0000000Z ';
  const log=[
    `prove:x vs ${OPPONENTS[0][2]}: games 800 score 70.00% 95% CI [67.00,73.00] (pairs) ms/move 170.4 / 60.0 turns 116.4 A-holds/game 39.09`,
    'prove:x vs miser: games 800 score 86.20% 95% CI [84.00,88.40] (pairs) ms/move 170.4 / 60.0 turns 116.4 A-holds/game 39.09',
    'prove:x: converts 100.0% [100.0, 100.0] of 338',
    'web19:pool/web19.bin:5-2:300000: same 100% | tiles in the bag +0.00 ±0.00 | before own opening +0.00 ±0.00 | bag over 30 +0.00 ±0.00 | bag 1-30 +0.00 ±0.00 | bag empty +0.00 ±0.00',
    'prove:x: same 80% | tiles in the bag -5.10 ±0.90 | before own opening -0.40 ±0.30 | bag over 30 -0.80 ±0.30 | bag 1-30 -3.30 ±0.80 | bag empty -1.00 ±1.70',
  ].map(l=>time+l).join('\n'),lines=card(log).split('\n');
  assert.equal(lines.length,5);
  assert.match(lines[0],/^Elo 2126 ±\d+ \(고정 상대 1종\)$/);
  assert.match(lines[4],/^한 판의 실수 크기 -5\.10%p ±0\.90 \(등록 전 -0\.40/);
});
test('every card uses new seeds that do not overlap and the same sets',()=>{
  const {jobs}=plan('old:pool/r20a.bin',88300000),seeds=jobs.slice(0,5).map(j=>+j.args[0].split(' ').at(-1));
  assert.deepEqual(seeds,[0,1,2,3,4].map(i=>88300000+i*1000));
  assert.equal(new Set(jobs.map(j=>j.name)).size,7);
});
