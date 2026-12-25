/** The review of a finished game: grades for every turn, in words and numbers. Pure functions; the judging itself is coreJudge
 *  in research/rummi-core.js, which only sees what the player could see at that moment.
 *  An entry is {value, mine, second, risk, mineRisk, options, best:{board, placed}|null}; best is null when drawing was best. */
import {playerObservation} from '../engine.js';

/** Best to worst. A loss is a drop in the predicted chance to win; the limits are the ones chess.com publishes for its reviews. */
export const GRADES=[
  {id:'great',label:'결정적인 수',mark:'!'},
  {id:'best',label:'최고의 수',mark:'★'},
  {id:'good',label:'좋은 수',mark:'✓'},
  {id:'inaccuracy',label:'아쉬운 수',mark:'?!'},
  {id:'mistake',label:'실수',mark:'?'},
  {id:'blunder',label:'큰 실수',mark:'??'}
];
const SAME=.005,ONLY=.1;
const WORTH_A_LOOK=new Set(['inaccuracy','mistake','blunder']);
export const gradeInfo=id=>GRADES.find(g=>g.id===id)||null;

/** What the reviewer is asked about turn `index` (0-based): the position as its player saw it and the tiles they laid. */
export function questionOf(reel,index){
  const {player,placed}=reel.records[index],obs=playerObservation(reel.frames[index],player),laid=new Set(placed);
  return{obs,placed:obs.rack.filter(t=>laid.has(t.id))};
}
export const answerOf=({plan,...numbers},obs)=>{
  if(!plan)return{...numbers,best:null};
  const left=new Set(plan.remaining.map(t=>t.id));
  return{...numbers,best:{board:plan.board,placed:obs.rack.filter(t=>!left.has(t.id)).map(t=>t.id)}};
};

const winsNow=(entry,hand)=>!!entry.best&&entry.best.placed.length===hand;
/** null for a turn without a choice. */
export function gradeOf(entry,hand){
  if(!entry||entry.options<2)return null;
  const loss=entry.value-entry.mine;
  if(loss<=SAME)return entry.second!==null&&entry.value-entry.second>=ONLY&&!winsNow(entry,hand)?'great':'best';
  if(loss>=.2)return 'blunder';
  if(loss>=.1||winsNow(entry,hand))return 'mistake';
  return loss>=.05?'inaccuracy':'good';
}
export const gradesOf=(reel,entries)=>reel.records.map((r,i)=>gradeOf(entries[i],reel.frames[i].racks[r.player].length));

/** 0 to 100: how close the turns with a choice came to the best move (the per-move curve that lichess publishes). */
export function accuracyOf(reel,entries,player){
  const own=entries.filter((e,i)=>e&&e.options>1&&reel.records[i].player===player);
  if(!own.length)return null;
  const score=e=>Math.max(0,Math.min(100,103.1668*Math.exp(-4.354*(e.value-e.mine))-3.1669));
  return Math.round(own.reduce((sum,e)=>sum+score(e),0)/own.length);
}
/** Per player: accuracy and how many turns got each grade. */
export function summaryOf(reel,entries){
  const grades=gradesOf(reel,entries);
  return[0,1].map(p=>({accuracy:accuracyOf(reel,entries,p),counts:GRADES.map(g=>grades.filter((x,i)=>x===g.id&&reel.records[i].player===p).length)}));
}
/** The chance to win of player 0, as they could judge it, before the first turn and after every turn; null where not known yet. */
export function chancesOf(reel,entries){
  const {records,record}=reel,points=[entries[0]?.value??null];
  records.forEach((r,i)=>points.push(r.player===0?entries[i]?.mine??null:i+1<records.length?entries[i+1]?.value??null:points.at(-1)));
  if(record.result!=='quit')points[records.length]=record.result==='draw'?.5:1-record.result;
  return points;
}
/** Turn numbers (from 1) worth another look: the first player's own, or both players' when two people played. */
export const momentsOf=(reel,entries)=>gradesOf(reel,entries).flatMap((g,i)=>WORTH_A_LOOK.has(g)&&(reel.record.mode==='local'||reel.records[i].player===0)?[i+1]:[]);
export const nextMoment=(moments,cursor)=>moments.find(n=>n>cursor)??moments[0]??null;

const percent=x=>Math.round(x*100)+'%';
/** One or two sentences about a turn. */
export function commentOf(reel,entries,index){
  const entry=entries[index],r=reel.records[index],frame=reel.frames[index],hand=frame.racks[r.player].length,grade=gradeOf(entry,hand);
  if(!entry)return '';
  const skip=frame.bag.length?'뽑':'패스하',most=entry.best?.placed.length||0,lay=n=>n===hand?'남은 타일을 모두 내':n+'개를 내';
  if(!grade)return frame.opened[r.player]?'낼 수 있는 타일이 없었어요.':'아직 30점을 만들 수 없었어요.';
  if(grade==='great'||grade==='best'){
    const done=r.used===hand?'남은 타일을 모두 내고 이겼어요.':r.used?r.used+'개를 낸 게 가장 좋았어요.':'낼 수 있었지만 참은 게 가장 좋았어요.';
    return done+(grade==='great'?' 다른 수를 뒀다면 크게 불리해졌어요.':'');
  }
  if(winsNow(entry,hand))return '남은 타일 '+hand+'개를 모두 내고 끝낼 수 있었어요.';
  const better=!entry.best?'내지 않고 '+skip+'는 편이 나았어요.':
    !r.used?lay(most)+'는 편이 나았어요.':
    most===r.used?'같은 '+most+'개라도 다른 타일을 내는 편이 나았어요.':
    r.used+'개 대신 '+most+'개를 내는 편이 나았어요.';
  const danger=entry.risk!==null&&entry.mineRisk-entry.risk>=.1?' 상대가 바로 끝낼 확률이 '+percent(entry.risk)+' 대신 '+percent(entry.mineRisk)+'가 됐어요.':'';
  return better+danger;
}
/** The table and hands as they would have been after the best move, to look at in place of what happened. */
export function betterFrame(reel,entries,index,arrange=(before,after)=>after){
  const entry=entries[index],r=reel.records[index],frame=reel.frames[index],placed=entry.best?.placed||[],gone=new Set(placed);
  return{
    last:{...r,action:placed.length?'meld':frame.bag.length?'draw':'pass',used:placed.length,placed,drawn:[]},
    game:{...frame,board:entry.best?arrange(frame.board,entry.best.board):frame.board,racks:frame.racks.map((rack,p)=>p===r.player?rack.filter(t=>!gone.has(t.id)):rack)}
  };
}
