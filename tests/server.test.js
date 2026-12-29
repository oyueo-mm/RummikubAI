import test from 'node:test';import assert from 'node:assert/strict';
import fs from 'node:fs';import {execFileSync} from 'node:child_process';
import {createGame,playerObservation,takeAiTurn} from '../engine.js';
import {CORE_MODELS,coreJudge,corePlan,encodeQuestion,weightsTag} from '../research/rummi-core.js';
import {MAX_ASKS,SERVER,ServerError,createRemote} from '../research/remote.js';
import {createBudget} from '../server/budget.js';
import {checkAsk,createHandler} from '../server/handler.js';
import {createKeeper} from '../server/games.js';
import {visitor} from '../server/visitor.js';
import {databaseName,rulesFor} from '../scripts/harness/rules.mjs';
import {closeRecord,recordTurn,startRecord} from '../ui/record.js';
import {playMatch,takeTurn} from '../ui/turn.js';
import {useWeights} from '../server/weights.mjs';
await useWeights();
const PAGE='https://site.test',quiet={error(){}};
const connect=(options={},remote={})=>{
  const sizes=[],handler=createHandler({origins:[PAGE],log:quiet,...options});
  const send=(url,o)=>{sizes.push(JSON.parse(o.body).asks.length);return handler(new Request('https://ai.test/',{method:o.method,body:o.body,headers:{origin:PAGE}}));};
  return{sizes,handler,remote:createRemote({server:'x',send,wait:async()=>{},...remote})};
};
const positions=(seed,models,every=5)=>{const g=createGame(seed),out=[];while(!g.finished){if(g.turn%every===0)out.push(playerObservation(g));takeAiTurn(g,g.active,models[g.active]);}return out;};
const ask=(obs,more={})=>{const {bytes,seed}=encodeQuestion(obs,CORE_MODELS['value-net']);return{model:'value-net',bytes:Buffer.from(bytes).toString('base64'),seed,judge:false,...more};};
const post=(handler,body,headers={origin:PAGE})=>handler(new Request('https://ai.test/',{method:'POST',body:typeof body==='string'?body:JSON.stringify(body),headers}));

test('the server gives the same moves and grades as the AI on this machine',async()=>{
  const {remote,sizes}=connect(),list=[...positions(3,['value-net','exact-max']),...positions(4,['strategic-plus','value-net'])];assert.ok(list.length>15);
  const near=(a,b)=>a===b||Math.abs(a-b)<=5.1e-5;
  const plans=await Promise.all(list.map(obs=>remote.plan(obs,'value-net')));
  list.forEach((obs,i)=>{const own=corePlan(obs,CORE_MODELS['value-net']);assert.deepEqual(plans[i].plan,own.plan);assert.ok(!('value' in plans[i]),'a move comes without its value');assert.equal(plans[i].engine,weightsTag());});
  assert.ok(sizes.every(n=>n<=MAX_ASKS)&&sizes[0]===MAX_ASKS,'questions share requests');
  const light=list.filter(obs=>obs.bagCount).length;assert.equal(sizes.length,Math.ceil(light/MAX_ASKS)+list.length-light,'a question with an empty bag goes alone');
  const laid=list.map(obs=>corePlan(obs,CORE_MODELS['exact-max']).plan),graded=await Promise.all(list.map((obs,i)=>{const left=new Set(laid[i]?.remaining.map(t=>t.id));return remote.judge(obs,laid[i]?obs.rack.filter(t=>!left.has(t.id)):[]);}));
  list.forEach((obs,i)=>{const left=new Set(laid[i]?.remaining.map(t=>t.id)),own=coreJudge(obs,laid[i]?obs.rack.filter(t=>!left.has(t.id)):[]);assert.deepEqual(graded[i].plan,own.plan);for(const k of ['value','mine','second','risk','mineRisk','options'])assert.ok(near(graded[i][k],own[k]),k);});
});
test('games against the server are played to the end and only name what a player sees',async()=>{
  const seen=[],{handler}=connect(),remote=createRemote({server:'x',send:(url,o)=>{seen.push(o);return post(handler,o.body);}});
  const game=createGame(12);let result;while(!game.finished){result=await takeTurn(game,game.active?'value-net':'exact-max',remote);if(result.method==='value-net')assert.equal(result.engine,weightsTag());}
  const same=createGame(12);while(!same.finished)takeAiTurn(same,same.active,same.active?'value-net':'exact-max');
  assert.deepEqual([game.winner,game.turn,game.board],[same.winner,same.turn,same.board]);
  assert.ok(seen.length>5&&seen.every(o=>o.credentials==='omit'&&!o.headers),'a plain request needs no preflight');
  assert.deepEqual(await playMatch(5,['greedy','exact-max'],180),await playMatch(5,['greedy','exact-max'],180));
});
test('bad, foreign and too many questions are refused',async()=>{
  const obs=positions(3,['greedy','greedy'])[1],{handler}=connect(),good=ask(obs),status=async(body,headers)=>(await post(handler,body,headers)).status;
  assert.equal(await status({v:1,asks:[good]}),200);
  assert.equal(await status({v:1,asks:[good]},{origin:'https://other.test'}),403);assert.equal(await status({v:1,asks:[good]},{}),403);
  const bytes=change=>{const b=Buffer.from(good.bytes,'base64');change(b);return{...good,bytes:b.toString('base64')};};
  for(const bad of [bytes(b=>{b[0]=3;}),bytes(b=>{b[107]++;}),bytes(b=>{b[113]=7;}),bytes(b=>{b[108]=2;}),{...good,bytes:good.bytes.slice(0,40)},{...good,bytes:'*'},{...good,model:'exact-max'},{...good,seed:-1},{...good,judge:true},bytes(b=>{b[53]++;b[107]--;}),null])assert.throws(()=>checkAsk(bad),{message:'bad-question'});
  for(const body of ['{','null',{v:1,asks:[]},{v:1,asks:Array(MAX_ASKS+1).fill(good)},{v:1,asks:[null]},{v:2,asks:[good]},{v:1,asks:[good,{...good,model:'belief-net'}]},'x'.repeat(20000)])assert.equal(await status(body),400);
  assert.equal((await handler(new Request('https://ai.test/',{method:'DELETE'}))).status,405);
  const text=JSON.stringify(await(await post(handler,{v:1,asks:[good]})).json())+JSON.stringify(await(await handler(new Request('https://ai.test/'))).json());assert.ok(text.length<600,'answers are small');
});
test('the allowances of a visitor, a day and 30 days end the answers',async()=>{
  const obs=positions(3,['greedy','greedy'])[1];let used=0;
  const {remote}=connect({daily:3,whoIs:async()=>'a',spend:async(who,n)=>used+=n});
  await remote.plan(obs,'value-net');await assert.rejects(Promise.all([1,2,3].map(()=>remote.plan(obs,'value-net'))),e=>e instanceof ServerError&&e.code==='too-many');
  const spent=new Map(),visitor=connect({daily:9,judged:2,whoIs:async()=>'a',spend:async(who,n)=>{spent.set(who,(spent.get(who)||0)+n);return spent.get(who);}}).remote;
  for(let i=0;i<2;i++)await visitor.judge(obs,[]);await assert.rejects(visitor.judge(obs,[]),e=>e.code==='too-many','grades have a smaller allowance');
  await visitor.plan(obs,'value-net');
  let reads=0;const counts={},budget=(more={})=>createBudget({database:'db',id:'x',cpu:()=>clock,day:1000,month:1500,now:()=>new Date(date),send:async(url,o)=>{if(!o.method){reads++;return Response.json(Object.fromEntries(Object.entries(counts).map(([k,v])=>[k.slice(2,-5),v])));}const key=url.slice(7);return Response.json(counts[key]=(counts[key]||0)+JSON.parse(o.body)['.sv'].increment);},...more});
  let clock=400,date='2027-01-30T01:00:00Z';const one=budget(),server=connect({budget:one});
  await server.remote.plan(obs,'value-net');clock=900;await server.remote.plan(obs,'value-net');assert.deepEqual(counts,{'x/d-2027-01-30.json':900});assert.equal(reads,1,'the days before are read once');
  clock=1200;await assert.rejects(server.remote.plan(obs,'value-net'),e=>e.code==='resting');assert.equal(one.open(),false);assert.equal(server.sizes.length,3,'a resting server is not asked again');
  date='2027-01-31T01:00:00Z';clock=1300;assert.ok(await server.remote.plan(obs,'value-net'));clock=1600;await assert.rejects(server.remote.plan(obs,'value-net'),e=>e.code==='resting','the last 30 days count too');
  date='2027-02-01T01:00:00Z';clock=1700;await assert.rejects(server.remote.plan(obs,'value-net'),e=>e.code==='resting','a new month does not start again');
  date='2027-03-01T01:00:00Z';assert.ok(await server.remote.plan(obs,'value-net'));
  const long=[];clock=130500;await budget({day:1e9,month:1e9,send:async(url,o)=>{if(!o.method)return Response.json(null);long.push(JSON.parse(o.body)['.sv'].increment);return Response.json(1);}}).settle();assert.deepEqual(long,[60000,60000,10500]);
  await assert.rejects(connect({budget:budget({send:async()=>{throw Error('down');}})}).remote.plan(obs,'value-net'),e=>e.code==='resting','without a counter it rests');
});
test('when little is left every visitor gets a quarter, and refused requests are counted now and then',async()=>{
  const obs=positions(3,['greedy','greedy'])[1];let low=false,late=0,due=false,used=0;
  const {remote,handler}=connect({daily:8,whoIs:async()=>'a',spend:async(who,n)=>used+=n,budget:{open:()=>true,scarce:()=>low,due:()=>due,settle:async()=>{late++;return true;}}});
  for(let i=0;i<3;i++)await remote.plan(obs,'value-net');low=true;await assert.rejects(remote.plan(obs,'value-net'),e=>e.code==='too-many');
  late=0;await post(handler,'x');await handler(new Request('https://ai.test/'));assert.equal(late,0);due=true;await post(handler,'x');assert.equal(late,1);
  let clock=0;const b=createBudget({database:'db',id:'x',cpu:()=>clock,day:1000,month:9000,send:async(url,o)=>Response.json(o.method?clock:null)});
  clock=500;await b.settle();assert.equal(b.scarce(),false);clock=1400;assert.equal(b.due(),false);clock=1500;assert.equal(b.due(),true);clock=600;await b.settle();assert.equal(b.scarce(),true);assert.equal(b.open(),true);
});
test('finished games are checked before they are stored, and only with the secret name',async()=>{
  const game=createGame(21),record=startRecord(game,{mode:'ai',ai:'greedy',id:'0f8fad5b-d9cb-469f-a165-70867728950e',at:1.79e12});
  while(!game.finished){const p=game.active;recordTurn(record,p,takeAiTurn(game,p,'greedy').action,game);}closeRecord(record,game);
  const kept=[],{handler}=connect({games:3,whoIs:async()=>'a',spend:(()=>{const n={};return async(who,k)=>n[who]=(n[who]||0)+k;})(),keep:async r=>{kept.push(r);return true;}});
  const sent=await post(handler,{v:1,game:record});assert.equal(sent.status,200);assert.deepEqual(kept,[record]);assert.equal(sent.headers.get('x-content-type-options'),'nosniff');
  assert.equal((await post(handler,{v:1,game:{...record,left:[1,1]}})).status,422);assert.equal((await post(handler,{v:1,game:null})).status,422);assert.equal((await post(handler,{v:1,game:record})).status,429);assert.equal(kept.length,1);
  assert.equal((await post(connect().handler,{v:1,game:record})).status,503);assert.equal((await post(handler,{v:1,game:record},{origin:'https://other.test'})).status,403);
  const calls=[],keeper=replies=>createKeeper({database:'db',id:'k',send:async(url,o)=>{calls.push([url,JSON.parse(JSON.parse(o.body)).id]);return new Response('',{status:replies.shift()});}});
  assert.equal(await keeper([200])(record),true);assert.equal(await keeper([401,200])(record),true);assert.equal(await keeper([401,401])(record),false);await assert.rejects(keeper([500])(record));
  assert.deepEqual(calls.slice(0,3).map(c=>c[0].replace(record.id,'ID')),['db/inbox/k/ID.json?print=silent','db/inbox/k/ID.json?print=silent','db/games/ID.json?print=silent']);
  const name=databaseName({WEIGHTS_KEY:'x'});assert.match(name,/^[0-9a-f]{40}$/);assert.throws(()=>databaseName({DATABASE_NAME:'short'}));
  const rules=JSON.parse(rulesFor(name)).rules;assert.deepEqual(Object.keys(rules),['.read','.write','inbox','cpu']);assert.deepEqual([Object.keys(rules.inbox),Object.keys(rules.cpu)],[[name],[name]]);
});
test('an address counts once however it is written',()=>{
  assert.equal(visitor('203.0.113.9'),'203.0.113.9');assert.equal(visitor('::ffff:203.0.113.9'),'203.0.113.9');assert.equal(visitor(null),'');
  assert.equal(visitor('2001:db8:1:2:3:4:5:6'),visitor('2001:0DB8:1:2::9'));assert.notEqual(visitor('2001:db8:1:2::1'),visitor('2001:db8:1:3::1'));assert.equal(visitor('2001:db8::1'),'2001:db8:0:0::/64');
});
test('the page only runs and reaches what it needs',()=>{
  const page=fs.readFileSync(new URL('../index.html',import.meta.url),'utf8'),policy=/Content-Security-Policy" content="([^"]+)"/.exec(page)[1];
  assert.ok(policy.includes("default-src 'none'")&&policy.includes("script-src 'self' 'wasm-unsafe-eval';")&&policy.includes("connect-src 'self' "+new URL(SERVER).origin+';'));
  // the description for search engines is data: browsers never run a script element of this type
  assert.ok(!/<script(?! type="application\/ld\+json">)(?![^>]*\ssrc="\.\/)|\son\w+=/.test(page),'no inline scripts');
});
test('a lost answer is asked again, a heavy request in halves, and a dead server is reported',async()=>{
  const obs=positions(3,['greedy','greedy'])[1],{handler}=connect();let calls=[];
  const over=limit=>createRemote({server:'x',wait:async()=>{},send:async(url,o)=>{const n=JSON.parse(o.body).asks.length;calls.push(n);return n>limit?new Response('',{status:546}):post(handler,o.body);}});
  await Promise.all([1,2,3,4].map(()=>over(1).plan(obs,'value-net')));calls=[];
  const one=over(1);await Promise.all([1,2,3,4].map(()=>one.plan(obs,'value-net')));assert.deepEqual(calls.slice(0,3),[4,2,2]);assert.equal(calls.length,7);
  calls=[];const dead=over(0);await assert.rejects(dead.plan(obs,'value-net'),e=>e.code==='unreachable');assert.equal(calls.length,3);
  const [a,b]=positions(4,['greedy','greedy']),{seed}=ask(a),picky=createRemote({server:'x',wait:async()=>{},send:async(url,o)=>o.body.includes('"seed":'+seed+',')?new Response('',{status:400}):post(handler,o.body)});
  const [refused,fine]=await Promise.allSettled([picky.plan(a,'value-net'),picky.plan(b,'value-net')]);assert.equal(refused.reason.code,'unreachable');assert.equal(fine.status,'fulfilled','one refused question does not take the others with it');
});
test('every weight file in the repository is encrypted',()=>{
  const root=new URL('../',import.meta.url),files=execFileSync('git',['ls-files','-z'],{cwd:root,encoding:'utf8'}).split('\0').filter(Boolean);
  assert.deepEqual(files.filter(name=>/\.(bin|part|npy|npz|safetensors|onnx|pt)$/.test(name)),[]);
  const sealed=files.filter(name=>name.endsWith('.enc'));assert.ok(sealed.length>=3);
  for(const name of sealed)assert.equal(fs.readFileSync(new URL(name,root)).subarray(0,8).toString('latin1'),'Salted__',name);
  const key=process.env.WEIGHTS_KEY;if(key)for(const name of files)assert.ok(!fs.readFileSync(new URL(name,root)).includes(key),'the key is in '+name);
});
test('the published files hold no weights',()=>{
  const data=fs.readFileSync(new URL('../research/rummi-data.js',import.meta.url),'utf8');assert.ok(!/WEIGHT/.test(data)&&data.length<400000);
  for(const file of ['app.js','engine.js','research/rummi-core.js','research/remote.js','ui/turn.js'])assert.ok(!/from '[^']*server\//.test(fs.readFileSync(new URL('../'+file,import.meta.url),'utf8')),file);
});
