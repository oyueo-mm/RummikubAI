/**
 * Game records: everything needed to replay one game exactly, without any information about the people.
 * Pure functions, also usable from Node to turn collected records into training positions.
 *
 * {v, id, at, rules, app, mode, ai, engine:{weights, options}, deal:[hand 0, hand 1, bag], turns:[{p,a,b,ms,h}], result, left, quit}
 *   deal, b  tiles as two base-36 characters each (the number in the tile id), melds separated by '.'; the bag is drawn from its end
 *   a        'm' meld, 'd' draw, 'p' pass;  b: the whole table after a meld
 *   ms, h    a person's thinking time, and 1 when a hint was shown (only in games from before the hint was removed)
 *   result   0 or 1 (winner), 'draw', or 'quit' for a game that was left unfinished
 *   left     points left in both hands
 *   daily    number of the day when it was that day's shared deal (see daily.js)
 *   again    1 when the person chose to play a deal they had already seen
 *   swap     turn from which `ai` stood in for the AI on the server, which could not be reached
 *   quit     seat that left an unfinished game; it stopped after turns.length turns
 *   engine   tag of the network weights (null when the AI has none) and the options in rummi-core.js that it played with
 */
import {buildTiles,drawFor,endTurn,isAiModel,rackPenalty,verifyHumanMove} from '../engine.js';
export const RULES='2p-open30-joker0';
const TILES=new Map(buildTiles().map(t=>[t.id,t]));
const code=t=>Number(t.id.slice(1)).toString(36).padStart(2,'0');
const packRow=tiles=>tiles.map(code).join('');
const packTable=board=>board.map(packRow).join('.');
function unpackRow(text){
  if(typeof text!=='string'||text.length%2||!/^[0-9a-z]*$/.test(text))throw Error('타일 기록이 올바르지 않습니다.');
  return (text.match(/../g)||[]).map(pair=>{const tile=TILES.get('t'+parseInt(pair,36));if(!tile)throw Error('없는 타일이 기록되어 있습니다.');return tile;});
}
const unpackTable=text=>text===''?[]:String(text).split('.').map(unpackRow);

export function startRecord(game,{mode,ai=null,engine=null,app='dev',id,at=Date.now()}){
  return{v:1,id,at,rules:RULES,app,mode,ai:mode==='ai'?ai:null,engine:mode==='ai'?engine:null,deal:[...game.racks,game.bag].map(packRow),turns:[],result:null,left:null};
}
/** Add the turn that player `p` just finished; `game` is the position after it. */
export function recordTurn(record,p,action,game,{ms,hint}={}){
  const turn={p,a:{meld:'m',draw:'d',pass:'p'}[action]};
  if(action==='meld')turn.b=packTable(game.board);
  if(Number.isFinite(ms))turn.ms=Math.round(Math.min(ms,600000));
  if(hint)turn.h=1;
  record.turns.push(turn);
}
export function closeRecord(record,game){
  record.result=!game.finished?'quit':game.winner===null?'draw':game.winner;
  record.left=game.racks.map(rackPenalty);
  if(!game.finished)record.quit=record.mode==='ai'?0:game.active;
  return record;
}
/** The starting position of a record, to play the same deal again. */
export function dealOf(record){
  const [first,second,bag]=record.deal.map(unpackRow);
  return{bag,racks:[first,second]};
}
export const tilesOf=unpackRow,tableOf=unpackTable,rowText=packRow,tableText=packTable;
const copy=g=>({...g,bag:g.bag.slice(),racks:g.racks.map(r=>r.slice()),board:g.board.map(m=>m.slice()),opened:g.opened.slice(),log:[]});

/** Play the turns of a record under the rules. Throws when any tile or move is not what the rules allow. */
function play(record){
  if(record?.v!==1||record.rules!==RULES||!['ai','local'].includes(record.mode)||typeof record.id!=='string'||!Array.isArray(record.deal)||record.deal.length!==3||!Array.isArray(record.turns)||record.turns.length>400||record.mode==='ai'&&!isAiModel(record.ai)||!Number.isSafeInteger(record.at)||Math.abs(record.at)>8.64e15)throw Error('기보 파일이 아니거나 지원하지 않는 형식입니다.');
  const [first,second,bag]=record.deal.map(unpackRow),all=[...first,...second,...bag];
  if(first.length!==14||second.length!==14||all.length!==106||new Set(all.map(t=>t.id)).size!==106)throw Error('시작 타일이 올바르지 않습니다.');
  const game={seed:null,bag,racks:[first,second],board:[],opened:[false,false],active:0,turn:1,passes:0,finished:false,winner:null,history:[],log:[]};
  const frames=[copy(game)],records=[];
  for(const [i,turn] of record.turns.entries()){
    const p=game.active,entry={index:i+1,turn:game.turn,player:p,action:'draw',used:0,placed:[],drawn:[]},wrong=why=>Error((i+1)+'번째 턴이 규칙에 맞지 않습니다. '+why);
    if(game.finished||turn.p!==p)throw wrong('차례가 다릅니다.');
    if(turn.a==='m'){
      const board=unpackTable(turn.b),laid=new Set(board.flat().map(t=>t.id)),rack=game.racks[p].filter(t=>!laid.has(t.id)),check=verifyHumanMove(game,board,rack,p);
      if(!check.valid)throw wrong(check.reason);
      entry.action='meld';entry.placed=game.racks[p].filter(t=>laid.has(t.id)).map(t=>t.id);entry.used=entry.placed.length;
      game.board=board;game.racks[p]=rack;game.opened[p]=true;game.passes=0;
      if(!rack.length){game.finished=true;game.winner=p;}
    }else{
      const more=game.bag.length>0;
      if(turn.a!==(more?'d':'p'))throw wrong('뽑기와 패스가 더미와 맞지 않습니다.');
      drawFor(game,p);if(more)entry.drawn=[game.racks[p].at(-1).id];else entry.action='pass';
    }
    endTurn(game);records.push(entry);frames.push(copy(game));
  }
  return{game,frames,records};
}
/** A copy that holds nothing but the known fields, for records from strangers. Throws unless the game is legal and finished as stated. */
export function cleanRecord(record){
  replayRecord(record);
  const demand=ok=>{if(!ok)throw Error('기보 파일이 아니거나 지원하지 않는 형식입니다.');},whole=(n,most)=>{demand(Number.isInteger(n)&&n>=0&&n<=most);return n;};
  const word=text=>{demand(typeof text==='string'&&/^[\w.:+-]{1,64}$/.test(text));return text;},own=(key,most)=>record[key]===undefined?{}:{[key]:whole(record[key],most)};
  demand(/^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/.test(record.id)&&record.app!=='link');
  let engine=null;
  if(record.mode==='ai'&&record.engine!=null){
    const {weights,options}=record.engine,known=Object.entries(options??{});demand(known.length<=20);
    engine={weights:weights==null?null:word(weights),options:options==null?null:Object.fromEntries(known.map(([k,x])=>{demand(typeof x==='boolean'||Number.isFinite(x)||x===null);return[word(k),x];}))};
  }
  const turns=record.turns.map(({p,a,b,ms,h})=>{const turn={p,a};if(a==='m'){demand(typeof b==='string');turn.b=b;}if(ms!==undefined)turn.ms=whole(ms,600000);if(h)turn.h=1;return turn;});
  return{v:1,id:record.id,at:whole(record.at,4102444800000),rules:RULES,app:word(record.app),mode:record.mode,ai:record.mode==='ai'?record.ai:null,engine,deal:record.deal.map(String),turns,
    result:record.result,left:record.left.map(Number),...own('daily',99999),...own('again',1),...own('swap',1000),...own('quit',1)};
}
/** Fill in how a record without a result ended. */
export const completeRecord=record=>closeRecord(record,play(record).game);
/** Everything needed to show a record; also refuses one whose stated result is wrong. */
export function replayRecord(record){
  const {game,frames,records}=play(record),closed=closeRecord({},game);
  if(closed.result!==record.result||JSON.stringify(closed.left)!==JSON.stringify(record.left))throw Error('기보의 결과가 실제 진행과 다릅니다.');
  return{review:true,record,models:[null,null],game:copy(frames[0]),frames,records,history:[],cursor:0,last:null,capped:false,limit:Infinity};
}
