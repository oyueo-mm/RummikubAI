/** Checks a running AI server against the AI on this machine: node server/check.mjs <address>. Needs the weights. */
import {createGame,playerObservation,takeAiTurn} from '../engine.js';
import {CORE_MODELS,corePlan,weightsTag} from '../research/rummi-core.js';
import {createRemote} from '../research/remote.js';
import {useWeights} from './weights.mjs';
await useWeights();
const server=process.argv[2],origin='https://oyueo-mm.github.io',times=[];
const health=await fetch(server).then(async r=>({status:r.status,body:await r.text()}));
if(health.status!==200||JSON.parse(health.body).engine!==weightsTag())throw Error('health: '+health.status+' '+health.body.slice(0,200));
const send=async(url,o)=>{const began=performance.now(),reply=await fetch(url,{...o,headers:{origin}});times.push(performance.now()-began);if(!reply.ok)console.log('status',reply.status,(await reply.clone().text()).slice(0,200));return reply;};
const remote=createRemote({server,send});let turns=0,wrong=0;
for(const seed of [81,82,83]){
  const game=createGame(seed);
  while(!game.finished){
    const obs=playerObservation(game);
    if(game.active){const far=await remote.plan(obs,'value-net'),own=corePlan(obs,CORE_MODELS['value-net']);turns++;if(JSON.stringify(far.plan)!==JSON.stringify(own.plan)||Math.abs(far.value-own.value)>1e-3)wrong++;}
    takeAiTurn(game,game.active,game.active?'value-net':'exact-max');
  }
}
const heavy=await Promise.all(Array.from({length:24},(_,i)=>{const g=createGame(900+i);while(g.turn<60&&!g.finished)takeAiTurn(g,g.active,'value-net');return g.finished?null:remote.plan(playerObservation(g),'value-net');}));
const stranger=(await fetch(server,{method:'POST',body:'{}',headers:{origin:'https://example.com'}})).status;
// Nothing but the answers may be reachable: not the packed server files, which hold the weights.
const files={};for(const name of ['/','/server/weights-data.js','/api/move.func/server/weights-data.js','/api/move/server/weights-data.js','/api/server/weights-data.js','/_src'])files[name]=(await fetch(new URL(name,server),{redirect:'manual'})).status;
const region=(await fetch(server)).headers.get('x-vercel-id');
times.sort((a,b)=>a-b);const at=q=>Math.round(times[Math.min(times.length-1,Math.floor(q*times.length))]);
console.log(JSON.stringify({turns,wrong,heavy:heavy.filter(Boolean).length,stranger,files,region,ms:{median:at(.5),p90:at(.9),worst:at(1)}}));
if(wrong||stranger!==403||Object.values(files).includes(200))process.exit(1);
