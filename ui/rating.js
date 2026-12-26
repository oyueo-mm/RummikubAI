/** The player's own strength, on the scale where the level "어려움" (exact-max) stands at 1,000. Pure functions.
 *  Glicko-1 (Glickman 1999) with one game per period and opponents whose strength is known. */
const Q=Math.LN10/400;
export const START=800;
const FIRST_DOUBT=250,LEAST_DOUBT=60,SETTLED=120,MAX_LOG=200;
/** Strength of the four levels, from games between them: see docs/research/PLAYER_RATING.md. */
export const LEVEL_RATINGS={greedy:70,'strategic-plus':730,'exact-max':1000,'value-net':2019};

export const newRating=()=>({v:1,r:START,d:FIRST_DOUBT,n:0,log:[]});
/** Why a finished game leaves the rating alone, or null when it counts. */
export function unrated(record){
  if(record.mode!=='ai'||!(record.ai in LEVEL_RATINGS))return 'opponent';
  if(record.result==='quit')return 'quit';
  if(record.again)return 'again';
  if(record.swap)return 'swap';
  return record.turns.some(turn=>turn.p===0&&turn.h)?'hint':null;
}
export const chanceAgainst=(rating,ai)=>1/(1+10**((LEVEL_RATINGS[ai]-rating)/400));
/** The rating after one finished game; games that do not count return it unchanged. */
export function rate(rating,record){
  if(unrated(record))return rating;
  const expected=chanceAgainst(rating.r,record.ai),score=record.result==='draw'?.5:record.result===0?1:0;
  const precision=1/rating.d**2+Q*Q*expected*(1-expected),r=Math.max(0,rating.r+Q/precision*(score-expected));
  return{v:1,r,d:Math.max(LEAST_DOUBT,Math.sqrt(1/precision)),n:rating.n+1,log:[...rating.log,{at:record.at,r:Math.round(r),ai:record.ai,s:score}].slice(-MAX_LOG)};
}
/** The rating that the games kept on this device lead to, oldest first. */
export const rateAll=records=>records.slice().sort((a,b)=>a.at-b.at).reduce(rate,newRating());
/** Until enough games against opponents of similar strength were played, the number is only a first guess. */
export const isSettled=rating=>rating.d<=SETTLED;
/** The level whose games tell the most now: the one closest to an even match. */
export const bestTest=rating=>Object.keys(LEVEL_RATINGS).reduce((a,b)=>Math.abs(LEVEL_RATINGS[b]-rating.r)<Math.abs(LEVEL_RATINGS[a]-rating.r)?b:a);
export const isRating=x=>x?.v===1&&Number.isFinite(x.r)&&Number.isFinite(x.d)&&x.d>0&&Number.isSafeInteger(x.n)&&Array.isArray(x.log)&&x.log.every(e=>Number.isFinite(e?.r));
