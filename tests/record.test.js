import test from 'node:test';import assert from 'node:assert/strict';
import {createGame,takeAiTurn,validateMeld} from '../engine.js';
import {turnSteps,thinkingTime,turnSpeed} from '../ui/steps.js';
import {cleanRecord,closeRecord,recordTurn,replayRecord,startRecord} from '../ui/record.js';
import {createCollector} from '../ui/collect.js';
import {useWeights} from '../server/weights.mjs';
await useWeights();
const ids=board=>board.flat().map(t=>t.id).sort();
/** One whole game between two models, with its record and every table change. */
function play(seed,models,turns=200){
  const game=createGame(seed),record=startRecord(game,{mode:'ai',ai:models[1],id:'g'+seed,at:0}),tables=[];
  while(!game.finished&&record.turns.length<turns){
    const p=game.active,before=game.board.map(m=>m.slice()),{action}=takeAiTurn(game,p,models[p]);
    tables.push([before,game.board.map(m=>m.slice())]);recordTurn(record,p,action,game,p?{}:{ms:1234.5});
  }
  return{game,record:JSON.parse(JSON.stringify(closeRecord(record,game))),tables};
}
const games=[1,2,3].map(seed=>play(seed,['exact-max','value-net']));
test('a turn is shown meld by meld without losing, doubling or leaving a tile behind',()=>{
  let several=0;
  for(const {tables} of games)for(const [before,after] of tables){
    const steps=turnSteps(before,after),hand=new Set(ids(after).filter(id=>!ids(before).includes(id))),seen=new Set(ids(before));
    if(!hand.size){assert.deepEqual(steps,[]);continue;}
    if(steps.length>1)several++;
    for(const step of steps){
      step.placed.forEach(id=>{assert.ok(hand.has(id)&&!seen.has(id));seen.add(id);});
      assert.deepEqual(ids(step.board),[...seen].sort());
    }
    const key=board=>board.map(m=>m.map(t=>t.id).join()).sort();
    assert.deepEqual(key(steps.at(-1).board),key(after));assert.ok(steps.at(-1).board.every(m=>validateMeld(m).valid));
    assert.ok(thinkingTime(steps,()=>1)<=3300&&thinkingTime(steps,()=>0)>=700&&turnSpeed(steps)>=1);
  }
  assert.ok(several>5,'the sample must contain turns with several steps');
});
test('a meld gives its tiles away before it is closed',()=>{
  const m=(...names)=>names.map(id=>({id})),steps=turnSteps([m('a','b','c','d')],[m('a','b','c'),m('d','x','y')]);
  assert.deepEqual(steps.map(s=>[s.placed,s.carried]),[[['x','y'],['d']]]);assert.deepEqual(steps[0].board.map(x=>x.length),[3,3]);
});
test('a record replays to the same game and stays small',()=>{
  for(const {game,record} of games){
    const reel=replayRecord(record);assert.equal(reel.records.length,record.turns.length);
    const end=reel.frames.at(-1);assert.equal(end.finished,true);assert.equal(end.winner,game.winner);
    assert.deepEqual(end.board.map(m=>m.map(t=>t.id)),game.board.map(m=>m.map(t=>t.id)));assert.deepEqual(end.racks.map(r=>r.map(t=>t.id).sort()),game.racks.map(r=>r.map(t=>t.id).sort()));
    assert.ok(JSON.stringify(record).length<20000);assert.equal(record.turns[0].ms,1235);
  }
  const {record}=play(5,['greedy','greedy'],8);assert.equal(record.result,'quit');assert.equal(record.quit,0);assert.equal(replayRecord(record).records.length,8);
});
test('forged or damaged records are refused',()=>{
  const base=games[0].record,bad=change=>{const r=structuredClone(base);change(r);assert.throws(()=>replayRecord(r));};
  const meld=base.turns.findIndex(t=>t.a==='m');
  bad(r=>{r.result=1-r.result;});bad(r=>{r.left[0]++;});bad(r=>{r.turns.pop();});bad(r=>{r.deal[0]=r.deal[1];});bad(r=>{r.deal[2]=r.deal[2].slice(2);});
  bad(r=>{r.turns[meld].b=r.turns[meld].b.slice(2);});bad(r=>{r.turns[meld].b+='.zz';});bad(r=>{r.turns[0].p=1;});bad(r=>{r.rules='other';});
  for(const junk of [null,{},[],'x'])assert.throws(()=>replayRecord(junk));
});
test('a record from a stranger keeps nothing but the known fields',()=>{
  const id='0f8fad5b-d9cb-469f-a165-70867728950e',base={...structuredClone(games[0].record),id},clean=cleanRecord(base);
  assert.deepEqual(clean,base);assert.ok(JSON.stringify(clean).startsWith('{"v":1,"id":"'+id+'"'));
  const noisy=structuredClone(base);noisy.junk='x'.repeat(9000);noisy.turns[0].junk=1;noisy.engine={weights:'r1',options:{keep:8,deep:true},junk:1};
  assert.deepEqual(cleanRecord(noisy),{...base,engine:{weights:'r1',options:{keep:8,deep:true}}});
  for(const change of [r=>{r.id='../cpu';},r=>{r.at='<b>';},r=>{r.ai='<img src=x>';},r=>{r.app='<b>';},r=>{r.daily='1';},r=>{r.turns[0].ms=-1;},r=>{r.engine={weights:{}};},r=>{r.engine={weights:null,options:{a:'long text'}};},r=>{r.left[0]++;}]){const r=structuredClone(base);change(r);assert.throws(()=>cleanRecord(r),undefined,String(change));}
});
test('finished games wait offline, are sent once and respect the switch',async()=>{
  let list=null,on=true,status=0;const sent=[];
  const c=createCollector({server:'https://ai.test',read:()=>list,write:next=>{list=next;},enabled:()=>on,send:async(url,options)=>{if(!status)throw Error('offline');sent.push([url,options]);return{ok:status<300,status};}});
  await c.add({id:'a'});await c.add({id:'b'});await c.add({id:'b'});assert.equal(list.length,2);
  status=503;await c.flush();assert.equal(list.length,2,'a server problem keeps the games');sent.length=0;
  status=204;assert.equal(await c.flush(),2);assert.deepEqual(list,[]);
  assert.deepEqual(sent.map(([url,o])=>[url,o.method,o.credentials,JSON.parse(o.body).game.id]),['a','b'].map(id=>['https://ai.test','POST','omit',id]));
  for(status of [400,429])await c.add({id:'a'});assert.equal(list.length,1,'only 422 is final');
  status=422;assert.equal(await c.flush(),0);assert.deepEqual(list,[],'a refused record is not sent forever');
  on=false;await c.add({id:'c'});assert.deepEqual(list,[]);
  const none=createCollector({server:'',read:()=>null,write:()=>assert.fail(),send:()=>assert.fail()});await none.add({id:'z'});assert.equal(none.available,false);
});
test('collected exports are checked record by record',async()=>{
  const {execFileSync}=await import('node:child_process'),fs=await import('node:fs'),os=await import('node:os'),path=await import('node:path');
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'games-')),good=games[0].record,forged={...games[1].record,left:[1,2]},quote=r=>'"'+JSON.stringify(r).replaceAll('"','""')+'"';
  fs.writeFileSync(path.join(dir,'in.csv'),['time,record',...[good,good,forged].map(r=>'2026-12-24 1:00,'+quote(r)),'2026-12-24 1:00,hello'].join('\n'));
  const text=execFileSync('node',['scripts/harness/games.mjs',path.join(dir,'in.csv'),path.join(dir,'out.jsonl')],{encoding:'utf8'});
  fs.writeFileSync(path.join(dir,'db.json'),JSON.stringify({games:{b:JSON.stringify(forged)},inbox:{x:{a:JSON.stringify(good)}}}));
  assert.match(execFileSync('node',['scripts/harness/games.mjs',path.join(dir,'db.json')],{encoding:'utf8'}),/valid 1, repeated 0/);
  assert.match(text,/valid 1, repeated 1/);assert.deepEqual(JSON.parse(fs.readFileSync(path.join(dir,'out.jsonl'),'utf8')),good);fs.rmSync(dir,{recursive:true});
});
