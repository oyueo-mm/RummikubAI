import {WASM_BASE64} from './rummi-data.js';
/** Bridge to the Rust core (core/): exact turn solver, value network and belief search.
 *  Everything here works on a playerObservation, so hidden tiles are never available.
 *  The page has no network weights: models in NET_MODELS are asked from the server (remote.js), which runs this same file
 *  after loadWeights. Tests and benchmarks load the weights with server/weights.mjs. */
const NT=53,COLORS=['red','blue','yellow','black'];
const typeOf=t=>t.color==='joker'?52:COLORS.indexOf(t.color)*13+t.value-1;
const bytes=b64=>Uint8Array.from(atob(b64),c=>c.charCodeAt(0));
let core=null,weights=null;
function fillWeights(){
  const size=core.weights_len(),{values,scale}=weights;
  if(!values.length||values.length%size)throw Error('weight shape mismatch');
  // Several networks one after the other: the core averages their estimates.
  for(let i=0;i*size<values.length;i++){new Int16Array(core.memory.buffer,core.weights_ptr(),size).set(values.subarray(i*size,(i+1)*size));core.load_weights(scale,i);}
}
/** Also used to start over after the core trapped: its memory cannot be trusted then. */
export async function startCore(){
  const fresh=(await WebAssembly.instantiate(bytes(WASM_BASE64),{})).instance.exports;
  core=fresh;if(weights)fillWeights();
}
try{await startCore();}catch(error){core=null;console.warn('Rummikub core unavailable, using the JavaScript fallback.',error);}
/** `base64` holds the fixed-point weights of step `scale` (see scripts/pack-core.mjs). */
export function loadWeights({base64,scale}){
  let hash=0x811c9dc5;for(let i=0;i<base64.length;i++)hash=Math.imul(hash^base64.charCodeAt(i),0x01000193);
  weights={values:new Int16Array(bytes(base64).buffer),scale,tag:(hash>>>0).toString(16).padStart(8,'0')};fillWeights();
}
/** Short name of the loaded weights (FNV-1a), written into game records; null without weights. */
export const weightsTag=()=>weights?.tag??null;
export const coreReady=()=>core!==null;
const io=()=>new Uint8Array(core.memory.buffer,core.io_ptr(),4096);
const counts=tiles=>{const c=new Uint8Array(NT);for(const t of tiles)c[typeOf(t)]++;return c;};

/** horizon 0 with worlds: value network, weighed by the opponent's chance to go out next turn.
 *  worlds: <0 exact "most tiles", 0 value network, >0 belief search with that many worlds. */
export const CORE_MODELS={
  'exact-max':{worlds:-1,keep:0,horizon:0,prior:0,margin:0},
  'value-net':{worlds:64,keep:8,horizon:0,prior:0,margin:0},
  'belief-net':{worlds:96,keep:8,horizon:250,prior:8,margin:.08}
};
/** Models that cannot play without the network weights. */
export const NET_MODELS=new Set(['value-net','belief-net']);
const usesNet=config=>config.worlds>=0;
const needNet=()=>{if(!weights)throw Error('network weights are not loaded');};

/** The opponent's recent draws, reconstructed from the public turn log. */
function opponentDraws(obs){
  const events=[],log=obs.history||[];
  for(const e of log){
    if(e.player===obs.player)continue;
    if(e.action==='meld'){for(const ev of events)for(const t of e.placed)ev.since[typeOf(t)]++;}
    else{
      if(e.action==='draw')for(const ev of events)ev.sinceDraws++;
      events.push({table:counts(e.table),opened:e.opened,sinceDraws:e.action==='draw'?1:0,since:new Uint8Array(NT)});
      if(events.length>6)events.shift();
    }
  }
  return events;
}
export function streak(obs,player){
  let n=0;const own=(obs.history||[]).filter(e=>e.player===player),last=own[own.length-1];
  // The log keeps only the last 24 turns; its entries carry the full count.
  if(last?.dry!==undefined)return Math.min(255,last.dry);
  for(let i=own.length-1;i>=0&&own[i].action!=='meld';i--)n++;
  return n;
}
function readMelds(){
  const b=io(),out=[];let i=1;
  for(let k=0;k<b[0];k++){const n=b[i++];out.push(Array.from(b.subarray(i,i+n)));i+=n;}
  return out;
}
/** Cover the given tile objects with melds; null when impossible. */
function arrange(tiles,opening){
  io().set(counts(tiles));
  if(!core.arrange(opening?1:0))return null;
  const stock=new Map();for(const t of tiles){const k=typeOf(t);if(!stock.has(k))stock.set(k,[]);stock.get(k).push(t);}
  return readMelds().map(m=>m.map(k=>stock.get(k).shift()));
}
/** Whether all tiles, given as counts, can lie on the table together. */
export function isTable(tiles){io().set(tiles);return !!core.arrange(0);}
/** Leave as many existing table melds untouched as possible (purely cosmetic for the viewer). */
function rebuildBoard(board,placed){
  const loose=new Set(board.map((_,i)=>i));
  for(let i=0;i<board.length;i++){
    loose.delete(i);
    const rest=[...board.filter((_,k)=>loose.has(k)).flat(),...placed];
    io().set(counts(rest));
    if(!core.arrange(0))loose.add(i);
  }
  const made=arrange([...board.filter((_,k)=>loose.has(k)).flat(),...placed],false);
  return made&&[...board.filter((_,k)=>!loose.has(k)).map(m=>m.slice()),...made];
}
const seedOf=obs=>(obs.turn*2654435761+obs.rack.reduce((h,t)=>Math.imul(h^typeOf(t),16777619),2166136261))>>>0;
/** A question to the core as bytes, laid out as core/src/wasm.rs describes; `placed` turns it into a question about that turn. */
export function encodeQuestion(obs,config,placed=null){
  const events=!placed&&config.horizon?opponentDraws(obs):[],b=new Uint8Array(2*NT+8+(placed?1+NT:events.length*(2*NT+2)));let p=2*NT;
  b.set(counts(obs.rack),0);b.set(counts(obs.board.flat()),NT);
  for(const x of [obs.opponentTileCount,obs.bagCount,+obs.opened,+obs.opponentOpened,Math.min(2,obs.passes||0),streak(obs,obs.player),streak(obs,1-obs.player),events.length])b[p++]=x;
  if(placed){b[p]=placed.length?1:0;b.set(counts(placed),p+1);}
  for(const e of events){b.set(e.table,p);p+=NT;b[p++]=+e.opened;b[p++]=e.sinceDraws;b.set(e.since,p);p+=NT;}
  return{bytes:b,seed:seedOf(obs)};
}
/** The core's answer: `play` holds how many tiles of each kind to lay, null for a draw. */
export function answerQuestion({bytes,seed},config,judging=false){
  if(usesNet(config))needNet();
  io().set(bytes);
  if(!judging){
    const play=core.decide(config.worlds,config.keep,config.horizon,config.prior,config.margin,seed),value=core.last_value();
    return{play:play?io().slice(0,NT):null,value};
  }
  const play=core.judge(config.worlds,config.keep,seed),[value,mine,second,risk,mineRisk,options]=[0,1,2,3,4,5].map(i=>core.judged(i)),known=x=>x<0?null:x;
  return{play:play?io().slice(0,NT):null,value,mine,second:known(second),risk:known(risk),mineRisk:known(mineRisk),options};
}
/** Turns an answer into {plan, ...numbers}; plan is null when the best action is to draw. */
export const readAnswer=(obs,{play,...numbers})=>({plan:play?planOf(obs,play):null,...numbers});
export function corePlan(obs,config){
  if(!core)return null;
  return readAnswer(obs,answerQuestion(encodeQuestion(obs,config),config));
}
/** The tiles for the counts in `play`, laid out on the table. */
function planOf(obs,play){
  const want=Uint8Array.from(play),placed=[],remaining=[];
  for(const t of obs.rack){const k=typeOf(t);if(want[k]){want[k]--;placed.push(t);}else remaining.push(t);}
  if(want.some(Boolean))throw Error('the answer does not fit the hand');
  const board=obs.opened?rebuildBoard(obs.board,placed):[...obs.board.map(m=>m.slice()),...arrange(placed,true)];
  return{board,remaining,used:placed.length};
}
/** What the default AI thinks of a turn that was already played: `placed` holds the tiles laid, empty for a draw or pass.
 *  value and mine are the chances to win after the best move and after the one played, risk and mineRisk the chances that
 *  the opponent goes out next turn; second is the best of the other moves. null means not known. */
export function coreJudge(obs,placed,config=CORE_MODELS['value-net']){
  if(!core)return null;
  return readAnswer(obs,answerQuestion(encodeQuestion(obs,config,placed),config,true));
}
