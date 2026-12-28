/** The AI server: answers questions about positions with the network, whose weights never leave it.
 *  POST {v:1, asks:[{model, bytes, seed, judge}]} (bytes: base64 of encodeQuestion) -> {engine, answers:[{play, value, ...}]}.
 *  POST {v:1, game: record} (ui/record.js) -> {stored}: a finished game for training. 422 when it is not a legal game.
 *  The body is sent as text/plain, so that browsers need no extra preflight request. */
import {CORE_MODELS,answerQuestion,isTable,startCore,weightsTag} from '../research/rummi-core.js';
import {MAX_ASKS} from '../research/remote.js';
import {cleanRecord} from '../ui/record.js';
/** The only model that is served: Belief Net can take longer than a free server allows. */
const MODEL='value-net',NT=53,HEAD=2*NT+8,MAX_BODY=4000,MAX_GAME=45000;
/** Positions one visitor may ask about in a day: a game with its review needs about 100. Phones of one carrier can share an address.
 *  Grades (`judge`) say how good a position is, which is what someone copying the network would collect, so they have a smaller allowance. */
export const DAILY=2000,JUDGED=800;

class Refusal extends Error{constructor(status,code){super(code);this.status=status;}}
const demand=condition=>{if(!condition)throw new Refusal(400,'bad-question');};
/** Finished games one visitor may add in a day, and all visitors together (per copy of the server). */
export const GAMES=60,ALL_GAMES=2000;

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
 *  `budget` (budget.js) stops the server before the free plan is used up, and says when little is left: then each visitor gets a quarter,
 *  so that a few greedy ones cannot take the rest from everybody. `keep(record)` stores a game. */
export function createHandler({origins,spend=async()=>0,whoIs=async()=>'',daily=DAILY,judged=JUDGED,games=GAMES,allGames=ALL_GAMES,keep=null,budget={open:()=>true,settle:async()=>true},log=console}){
  async function store(game,request,reply,settle){
    if(!keep||!budget.open())throw new Refusal(503,'resting');
    const who=await whoIs(request);
    if(await spend('game '+who,1)>games)throw new Refusal(429,'too-many');
    let record;try{record=cleanRecord(game);}catch{throw new Refusal(422,'bad-game');}
    if(await spend('games',1)>allGames)throw new Refusal(503,'resting');
    const stored=await keep(record);await settle();
    return reply(200,{stored});
  }
  return async request=>{
    const origin=request.headers.get('origin'),headers={'content-type':'application/json','cache-control':'no-store','x-content-type-options':'nosniff','content-security-policy':"default-src 'none'; frame-ancestors 'none'",'referrer-policy':'no-referrer',vary:'origin',...(origins.includes(origin)?{'access-control-allow-origin':origin}:{})};
    const reply=(status,body)=>new Response(JSON.stringify(body),{status,headers});
    const settle=()=>budget.settle().catch(error=>{log.error('budget',error?.message);return false;});
    // Refused requests cost computing time too: it is reported now and then, not with a database call for each.
    const settleLater=async()=>{if(budget.due?.())await settle();};
    try{
      if(request.method==='GET'){await settleLater();return budget.open()?reply(200,{ok:true,engine:weightsTag()}):reply(503,{error:'resting'});}
      if(request.method!=='POST')throw new Refusal(405,'method');
      if(!origins.includes(origin))throw new Refusal(403,'origin');
      const text=await request.text();demand(text.length<=MAX_GAME);
      let body;try{body=JSON.parse(text);}catch{demand(false);}
      demand(body?.v===1);
      if(body.game!==undefined)return await store(body.game,request,reply,settle);
      demand(text.length<=MAX_BODY&&Array.isArray(body.asks)&&body.asks.length>0&&body.asks.length<=MAX_ASKS);
      const asks=body.asks.map(checkAsk);
      if(!budget.open())throw new Refusal(503,'resting');
      const who=await whoIs(request),grades=asks.filter(ask=>ask.judging).length,part=budget.scarce?.()?4:1;
      if(await spend(who,asks.length)>daily/part||grades&&await spend('judge '+who,grades)>judged/part)throw new Refusal(429,'too-many');
      const answers=asks.map(answer);
      // Without a working counter nobody knows how much is left, so then the server rests too.
      if(!await settle())throw new Refusal(503,'resting');
      return reply(200,{engine:weightsTag(),answers});
    }catch(error){
      if(error instanceof Refusal){await settleLater();return reply(error.status,{error:error.message});}
      log.error('failed',error?.message);await startCore().catch(()=>{});
      return reply(500,{error:'failed'});
    }
  };
}
