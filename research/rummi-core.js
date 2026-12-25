import {WASM_BASE64,WEIGHTS_BASE64,WEIGHT_SCALE} from './rummi-data.js';
/** Bridge to the Rust core (core/): exact turn solver, value network and belief search.
 *  Everything here works on a playerObservation, so hidden tiles are never available. */
const NT=53,COLORS=['red','blue','yellow','black'];
const typeOf=t=>t.color==='joker'?52:COLORS.indexOf(t.color)*13+t.value-1;
const bytes=b64=>Uint8Array.from(atob(b64),c=>c.charCodeAt(0));
let core=null;
try{
  core=(await WebAssembly.instantiate(bytes(WASM_BASE64),{})).instance.exports;
  const w=new Int16Array(bytes(WEIGHTS_BASE64).buffer);
  if(w.length!==core.weights_len())throw Error('weight shape mismatch');
  new Int16Array(core.memory.buffer,core.weights_ptr(),w.length).set(w);
  core.load_weights(WEIGHT_SCALE);
}catch(error){core=null;console.warn('Rummikub core unavailable, using the JavaScript fallback.',error);}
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
/** Fill the shared buffer with a position; returns where the next field goes. */
function writePosition(obs,events){
  const b=io();let p=2*NT;
  b.set(counts(obs.rack),0);b.set(counts(obs.board.flat()),NT);
  for(const x of [obs.opponentTileCount,obs.bagCount,+obs.opened,+obs.opponentOpened,Math.min(2,obs.passes||0),streak(obs,obs.player),streak(obs,1-obs.player),events])b[p++]=x;
  return p;
}
/** Returns {plan,value}; plan is null when the best action is to draw. */
export function corePlan(obs,config){
  if(!core)return null;
  const events=opponentDraws(obs),b=io();
  let p=writePosition(obs,events.length);
  for(const e of events){b.set(e.table,p);p+=NT;b[p++]=+e.opened;b[p++]=e.sinceDraws;b.set(e.since,p);p+=NT;}
  const play=core.decide(config.worlds,config.keep,config.horizon,config.prior,config.margin,seedOf(obs)),value=core.last_value();
  return{plan:play?planOf(obs):null,value};
}
/** The tiles for the counts the core left in the shared buffer, laid out on the table. */
function planOf(obs){
  const want=io().slice(0,NT),placed=[],remaining=[];
  for(const t of obs.rack){const k=typeOf(t);if(want[k]){want[k]--;placed.push(t);}else remaining.push(t);}
  const board=obs.opened?rebuildBoard(obs.board,placed):[...obs.board.map(m=>m.slice()),...arrange(placed,true)];
  return{board,remaining,used:placed.length};
}
/** What the default AI thinks of a turn that was already played: `placed` holds the tiles laid, empty for a draw or pass.
 *  value and mine are the chances to win after the best move and after the one played, risk and mineRisk the chances that
 *  the opponent goes out next turn; second is the best of the other moves. null means not known. */
export function coreJudge(obs,placed,config=CORE_MODELS['value-net']){
  if(!core)return null;
  const p=writePosition(obs,0),b=io();
  b[p]=placed.length?1:0;b.set(counts(placed),p+1);
  const play=core.judge(config.worlds,config.keep,seedOf(obs));
  const [value,mine,second,risk,mineRisk,options]=[0,1,2,3,4,5].map(i=>core.judged(i)),known=x=>x<0?null:x;
  return{plan:play?planOf(obs):null,value,mine,second:known(second),risk:known(risk),mineRisk:known(mineRisk),options};
}
