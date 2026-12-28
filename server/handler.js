/** The AI server: answers questions about positions with the network, whose weights never leave it.
 *  POST {v:1, asks:[{model, bytes, seed, judge}]} (bytes: base64 of encodeQuestion) -> {engine, answers:[{play, value, ...}]}.
 *  The body is sent as text/plain, so that browsers need no extra preflight request. */
import {CORE_MODELS,answerQuestion,isTable,startCore,weightsTag} from '../research/rummi-core.js';
import {MAX_ASKS} from '../research/remote.js';
/** The only model that is served: Belief Net can take longer than a free server allows. */
const MODEL='value-net',NT=53,HEAD=2*NT+8,MAX_BODY=4000;
/** Positions one visitor may ask about in a day: a game with its review needs about 100. Phones of one carrier can share an address.
 *  Grades (`judge`) say how good a position is, which is what someone copying the network would collect, so they have a smaller allowance. */
export const DAILY=2000,JUDGED=800;

class Refusal extends Error{constructor(status,code){super(code);this.status=status;}}
const demand=condition=>{if(!condition)throw new Refusal(400,'bad-question');};
/** The bytes go straight into the core's memory, so only positions that can occur are let through. */
export function checkAsk(ask){
  demand(ask&&ask.model===MODEL&&typeof ask.bytes==='string'&&ask.bytes.length<=400&&Number.isInteger(ask.seed)&&ask.seed>=0&&ask.seed<=0xffffffff);
  const config=CORE_MODELS[MODEL],judging=ask.judge===true;
  let b;try{b=Uint8Array.from(atob(ask.bytes),c=>c.charCodeAt(0));}catch{demand(false);}
  demand(b.length>=HEAD);
  const sum=(from,to=from+NT)=>b.subarray(from,to).reduce((a,x)=>a+x,0),few=(from,most=()=>2)=>{for(let i=0;i<NT;i++)demand(b[from+i]<=most(i));};
  const [opponent,bag,opened,theyOpened,passes,,,events]=b.subarray(2*NT,HEAD);
  few(0,i=>2-b[NT+i]);few(NT);
  demand(events===0&&sum(0)>0&&opponent>0&&sum(0)+sum(NT)+opponent+bag===106&&opened<2&&theyOpened<2&&passes<3);
  if(judging){demand(b.length===HEAD+1+NT&&b[HEAD]<2);few(HEAD+1,i=>b[HEAD]?b[i]:0);demand(!b[HEAD]||sum(HEAD+1)>0);}
  else demand(b.length===HEAD);
  // The core trusts the table to be made of melds, and that it is empty until somebody opened.
  demand(sum(NT)?(opened||theyOpened)&&isTable(b.slice(NT,2*NT)):!opened&&!theyOpened);
  return{question:{bytes:b,seed:ask.seed},config,judging};
}
const short=x=>typeof x==='number'?Math.round(x*1e4)/1e4:x;
function answer({question,config,judging}){
  const {play,...numbers}=answerQuestion(question,config,judging);
  if(!judging)delete numbers.value; // the page only needs the move
  return{play:play&&Array.from(play).join(''),...Object.fromEntries(Object.entries(numbers).map(([k,x])=>[k,short(x)]))};
}

/** `spend(who, n)` counts n more positions for a visitor and resolves to the day's total; `origins` are the pages that may ask;
 *  `budget` (budget.js) stops the server before the free plan is used up. */
export function createHandler({origins,spend=async()=>0,whoIs=async()=>'',daily=DAILY,judged=JUDGED,budget={open:()=>true,settle:async()=>true},log=console}){
  return async request=>{
    const origin=request.headers.get('origin'),headers={'content-type':'application/json','cache-control':'no-store',vary:'origin',...(origins.includes(origin)?{'access-control-allow-origin':origin}:{})};
    const reply=(status,body)=>new Response(JSON.stringify(body),{status,headers});
    try{
      const settle=()=>budget.settle().catch(error=>{log.error('budget',error?.message);return false;});
      if(request.method==='GET')return await settle()?reply(200,{ok:true,engine:weightsTag()}):reply(503,{error:'resting'});
      if(request.method!=='POST')throw new Refusal(405,'method');
      if(!origins.includes(origin))throw new Refusal(403,'origin');
      const text=await request.text();demand(text.length<=MAX_BODY);
      let body;try{body=JSON.parse(text);}catch{demand(false);}
      demand(body?.v===1&&Array.isArray(body.asks)&&body.asks.length>0&&body.asks.length<=MAX_ASKS);
      const asks=body.asks.map(checkAsk);
      if(!budget.open())throw new Refusal(503,'resting');
      const who=await whoIs(request),grades=asks.filter(ask=>ask.judging).length;
      if(await spend(who,asks.length)>daily||grades&&await spend('judge '+who,grades)>judged)throw new Refusal(429,'too-many');
      const answers=asks.map(answer);
      // Without a working counter nobody knows how much is left, so then the server rests too.
      if(!await settle())throw new Refusal(503,'resting');
      return reply(200,{engine:weightsTag(),answers});
    }catch(error){
      if(error instanceof Refusal)return reply(error.status,{error:error.message});
      log.error('failed',error?.message);await startCore().catch(()=>{});
      return reply(500,{error:'failed'});
    }
  };
}
