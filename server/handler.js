/** The AI server: answers questions about positions with the network, whose weights never leave it.
 *  POST {v:1, asks:[{model, bytes, seed, judge}]} (bytes: base64 of encodeQuestion) -> {engine, answers:[{play, value, ...}]}.
 *  The body is sent as text/plain, so that browsers need no extra preflight request. */
import {CORE_MODELS,NET_MODELS,answerQuestion,startCore,weightsTag} from '../research/rummi-core.js';
import {MAX_ASKS,costOf} from '../research/remote.js';
const NT=53,HEAD=2*NT+8,EVENT=2*NT+2,MAX_BODY=16000;
/** Positions one visitor may ask about in a day: a game with its review needs about 100. */
export const DAILY=10000;

class Refusal extends Error{constructor(status,code){super(code);this.status=status;}}
const demand=condition=>{if(!condition)throw new Refusal(400,'bad-question');};
/** The bytes go straight into the core's memory, so only positions that can occur are let through. */
export function checkAsk(ask){
  demand(ask&&NET_MODELS.has(ask.model)&&typeof ask.bytes==='string'&&ask.bytes.length<=1200&&Number.isInteger(ask.seed)&&ask.seed>=0&&ask.seed<=0xffffffff);
  const config=CORE_MODELS[ask.model],judging=ask.judge===true;demand(!judging||ask.model==='value-net');
  let b;try{b=Uint8Array.from(atob(ask.bytes),c=>c.charCodeAt(0));}catch{demand(false);}
  demand(b.length>=HEAD);
  const sum=(from,to=from+NT)=>b.subarray(from,to).reduce((a,x)=>a+x,0),few=(from,most=()=>2)=>{for(let i=0;i<NT;i++)demand(b[from+i]<=most(i));};
  const [opponent,bag,opened,theyOpened,passes,,,events]=b.subarray(2*NT,HEAD);
  few(0,i=>2-b[NT+i]);few(NT);
  demand(sum(0)>0&&opponent>0&&sum(0)+sum(NT)+opponent+bag===106&&opened<2&&theyOpened<2&&passes<3);
  if(judging){demand(events===0&&b.length===HEAD+1+NT&&b[HEAD]<2);few(HEAD+1,i=>b[HEAD]?b[i]:0);demand(!b[HEAD]||sum(HEAD+1)>0);}
  else{
    demand(events<=(config.horizon?6:0)&&b.length===HEAD+events*EVENT);
    for(let p=HEAD;p<b.length;p+=EVENT){few(p);demand(b[p+NT]<2);few(p+NT+2);}
  }
  return{question:{bytes:b,seed:ask.seed},config,judging};
}
const short=x=>typeof x==='number'?Math.round(x*1e4)/1e4:x;
function answer({question,config,judging}){
  const {play,...numbers}=answerQuestion(question,config,judging);
  return{play:play&&Array.from(play).join(''),...Object.fromEntries(Object.entries(numbers).map(([k,x])=>[k,short(x)]))};
}

/** `spend(who, n)` counts n more positions for a visitor and resolves to the day's total; `origins` are the pages that may ask. */
export function createHandler({origins,spend=async()=>0,whoIs=async()=>'',daily=DAILY,log=console}){
  return async request=>{
    const origin=request.headers.get('origin'),headers={'content-type':'application/json','cache-control':'no-store',vary:'origin',...(origins.includes(origin)?{'access-control-allow-origin':origin}:{})};
    const reply=(status,body)=>new Response(JSON.stringify(body),{status,headers});
    try{
      if(request.method==='GET'){await spend('check',0);return reply(200,{ok:true,engine:weightsTag()});}
      if(request.method!=='POST')throw new Refusal(405,'method');
      if(!origins.includes(origin))throw new Refusal(403,'origin');
      const text=await request.text();demand(text.length<=MAX_BODY);
      let body;try{body=JSON.parse(text);}catch{demand(false);}
      demand(body?.v===1&&Array.isArray(body.asks)&&body.asks.length>0&&body.asks.length<=MAX_ASKS&&body.asks.reduce((n,a)=>n+costOf(a?.model),0)<=MAX_ASKS);
      const asks=body.asks.map(checkAsk);
      // Counting must never stop the game: if the counter is down, the question is answered.
      const used=await spend(await whoIs(request),asks.length).catch(error=>{log.error('counter',error?.message);return 0;});
      if(used>daily)throw new Refusal(429,'too-many');
      return reply(200,{engine:weightsTag(),answers:asks.map(answer)});
    }catch(error){
      if(error instanceof Refusal)return reply(error.status,{error:error.message});
      log.error('failed',error?.message);await startCore().catch(()=>{});
      return reply(500,{error:'failed'});
    }
  };
}
