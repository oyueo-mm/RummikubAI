/** Puts a whole game into a link: no server, no upload. Only the moves are kept, not thinking times or hints. */
import {AI_MODELS,buildTiles} from '../engine.js';
import {RULES,completeRecord,rowText,tableOf,tableText,tilesOf} from './record.js';
const VERSION=1,EPOCH=Date.UTC(2026,0,1),ALPHABET='ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';
const TILES=buildTiles(),number=t=>Number(t.id.slice(1)),row=meld=>meld.map(number).join();

function writer(){
  let text='',held=0,bits=0;
  const put=(value,size)=>{for(let i=size-1;i>=0;i--){held=held<<1|value>>>i&1;if(++bits===6){text+=ALPHABET[held];held=bits=0;}}};
  /* Messengers leave a closing '-' or '_' out of a link, so it always ends in a letter; the reader ignores it. */
  return{put,end(){while(bits)put(0,1);return text+'Z';}};
}
function reader(text){
  let at=0;
  return size=>{let value=0;for(let i=0;i<size;i++,at++){const six=ALPHABET.indexOf(text[Math.floor(at/6)]??'?');if(six<0)throw Error('링크가 잘렸거나 올바르지 않아요.');value=value<<1|six>>>5-at%6&1;}return value;};
}
/** Melds that did not change cost one bit, so a whole game fits into a link that messengers accept. */
export function encodeGame(record){
  const {put,end}=writer();
  put(VERSION,4);put(record.mode==='ai'?AI_MODELS.findIndex(m=>m.id===record.ai)+1:0,5);put(Math.max(0,Math.floor((record.at-EPOCH)/60000)),26);
  for(const t of record.deal.flatMap(tilesOf))put(number(t),7);
  put(record.turns.length,9);
  let table=[];
  for(const turn of record.turns){
    put(turn.a==='m'?1:0,1);if(turn.a!=='m')continue;
    const next=tableOf(turn.b),old=table.map(row);put(next.length,6);
    next.forEach((meld,i)=>{
      const known=old.indexOf(row(meld));
      if(known===i&&known>=0)return put(1,1);
      put(0,1);
      if(known>=0){put(1,1);put(known,6);}else{put(0,1);put(meld.length,4);meld.forEach(t=>put(number(t),7));}
    });
    table=next;
  }
  return end();
}
export function decodeGame(text){
  const take=reader(text),tiles=n=>Array.from({length:n},()=>{const t=TILES[take(7)];if(!t)throw Error('링크가 잘렸거나 올바르지 않아요.');return t;});
  if(take(4)!==VERSION)throw Error('이 링크는 새 버전에서 만들어졌어요. 새로고침해 주세요.');
  const ai=take(5),at=EPOCH+take(26)*60000,deal=[14,14,78].map(n=>rowText(tiles(n))),count=take(9),turns=[];
  if(ai>AI_MODELS.length)throw Error('링크가 잘렸거나 올바르지 않아요.');
  let table=[],bag=78;
  for(let i=0;i<count;i++){
    const p=i%2;
    if(!take(1)){turns.push({p,a:bag>0?'d':'p'});bag--;continue;}
    const old=table;
    table=Array.from({length:take(6)},(_,k)=>{const meld=take(1)?old[k]:take(1)?old[take(6)]:tiles(take(4));if(!meld)throw Error('링크가 잘렸거나 올바르지 않아요.');return meld;});
    turns.push({p,a:'m',b:tableText(table)});
  }
  return completeRecord({v:1,id:'shared',at,rules:RULES,app:'link',mode:ai?'ai':'local',ai:ai?AI_MODELS[ai-1].id:null,engine:null,deal,turns});
}
