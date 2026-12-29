/** Checks a running AI server against the AI on this machine: node server/check.mjs <address>. Needs the weights. */
import {createGame,playerObservation,takeAiTurn} from '../engine.js';
import {CORE_MODELS,coreJudge,corePlan,weightsTag} from '../research/rummi-core.js';
import {createRemote} from '../research/remote.js';
import {useWeights} from './weights.mjs';
await useWeights();
const server=process.argv[2],origin='https://oyueo-mm.github.io',times=[];
// For some seconds after a deploy the version before it still answers: wait for ten answers in a row from this one.
let health;for(let good=0,tries=0;good<10;tries++){
  health=await fetch(server).then(async r=>({status:r.status,body:await r.text()}));
  good=health.status===200&&JSON.parse(health.body).engine===weightsTag()?good+1:0;
  if(tries>=90)throw Error('health: '+health.status+' '+health.body.slice(0,200));
  await new Promise(done=>setTimeout(done,1000));
}
// Vercel's firewall lets one address ask 120 times a minute (SECURITY.md); a deploy check must stay below that.
let next=0;const turn=()=>{const now=performance.now(),at=Math.max(now,next);next=at+550;return new Promise(done=>setTimeout(done,at-now));};
const send=async(url,o)=>{await turn();const began=performance.now(),reply=await fetch(url,{...o,headers:{origin}});times.push(performance.now()-began);if(!reply.ok)console.log('status',reply.status,(await reply.clone().text()).slice(0,200));return reply;};
const remote=createRemote({server,send});let turns=0,wrong=0;
for(const seed of [81,82,83]){
  const game=createGame(seed);
  while(!game.finished){
    const obs=playerObservation(game);
    if(game.active){const far=await remote.plan(obs,'value-net'),own=corePlan(obs,CORE_MODELS['value-net']);turns++;const other=JSON.stringify(far.plan)!==JSON.stringify(own.plan);if(other||'value' in far){wrong++;console.log('wrong at turn',turns,other?'another move':'a win chance in the answer');}}
    takeAiTurn(game,game.active,game.active?'value-net':'exact-max');
  }
}
// Review grades: of a draw in an ordinary game, and of a pass once the bag is empty.
let grades=0;
for(const [seed,empty] of [[91,false],[92,false],[701,true]]){
  const g=createGame(seed);while(!g.finished&&(empty?g.bag.length:g.turn<24))takeAiTurn(g,g.active,'value-net');if(g.finished)throw Error('no position to grade, seed '+seed);
  const obs=playerObservation(g),far=await remote.judge(obs,[]),own=coreJudge(obs,[]);grades++;
  if(JSON.stringify(far.plan)!==JSON.stringify(own.plan)||!(Math.abs(far.value-own.value)<1e-3&&Math.abs(far.mine-own.mine)<1e-3)){wrong++;console.log('wrong grade, seed',seed);}
}
const heavy=await Promise.all(Array.from({length:24},(_,i)=>{const g=createGame(900+i);while(g.turn<60&&!g.finished)takeAiTurn(g,g.active,'value-net');return g.finished?null:remote.plan(playerObservation(g),'value-net');}));
// The longest thinking: the bag has just run out in a game of two strong players. The page gives up after 15 seconds.
const late=[];
for(let seed=700;late.length<8&&seed<800;seed++){
  const g=createGame(seed);while(!g.finished&&g.bag.length)takeAiTurn(g,g.active,'value-net');if(g.finished)continue;
  const obs=playerObservation(g),began=performance.now(),far=await remote.plan(obs,'value-net');late.push(Math.round(performance.now()-began));
  if(JSON.stringify(far.plan)!==JSON.stringify(corePlan(obs,CORE_MODELS['value-net']).plan)){wrong++;console.log('wrong with an empty bag, seed',seed);}
}
const stranger=(await fetch(server,{method:'POST',body:'{}',headers:{origin:'https://example.com'}})).status;
// Nothing but the answers may be reachable: not the packed server files, which hold the weights.
const files={};for(const name of ['/','/server/weights-data.js','/api/move.func/server/weights-data.js','/api/move/server/weights-data.js','/api/server/weights-data.js','/_src'])files[name]=(await fetch(new URL(name,server),{redirect:'manual'})).status;
const region=(await fetch(server)).headers.get('x-vercel-id');
times.sort((a,b)=>a-b);const at=q=>Math.round(times[Math.min(times.length-1,Math.floor(q*times.length))]);
console.log(JSON.stringify({turns,grades,wrong,heavy:heavy.filter(Boolean).length,stranger,files,region,late,ms:{median:at(.5),p90:at(.9),worst:at(1)}}));
if(wrong||Math.max(...late)>7000||stranger!==403||Object.values(files).includes(200))process.exit(1);
