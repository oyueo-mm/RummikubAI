/** One deal a day, the same for everyone. Pure functions: nothing is looked up on a server, so a day number is enough to rebuild its deal. */
import {createGame} from '../engine.js';
import {replayRecord} from './record.js';
/** Every daily deal is played against the strongest level, so that results can be compared. */
export const DAILY_AI='value-net';
const DAY=86400000,FIRST=Date.UTC(2026,11,26),KOREA=9*3600000,OUTCOMES=['w','l','d','q'];
/** The day changes at midnight in Korea for everybody. Day 1 is 2026-12-26. */
export const dayOf=at=>Math.floor((at+KOREA-FIRST)/DAY)+1;
export const dayStart=day=>FIRST+(day-1)*DAY-KOREA;
export const dayLabel=day=>{const d=new Date(FIRST+(day-1)*DAY);return(d.getUTCMonth()+1)+'월 '+d.getUTCDate()+'일';};
/** The deal of a day. Changing this line changes every past and coming deal. */
export const dailyGame=day=>createGame(Math.imul(day+20261226,0x9e3779b1)>>>0);

/**
 * How a daily game went for the person: {o, t, l, m, h, s, on}
 *   o  'w' won, 'l' lost, 'd' draw, 'q' given up     t  turns of both sides      l  tiles left in the hand
 *   m  most tiles laid in one turn    h  turns with a hint    s  tiles laid in each own turn, one base-36 digit
 *   on 1 when it was started on its own day
 */
export function dailyResult(record){
  const reel=replayRecord(record),own=reel.records.filter(e=>e.player===0),laid=own.map(e=>e.used);
  return{o:record.result==='quit'?'q':record.result==='draw'?'d':record.result===0?'w':'l',t:record.turns.length,l:reel.frames.at(-1).racks[0].length,m:Math.max(0,...laid),
    h:record.turns.filter(turn=>turn.p===0&&turn.h).length,s:laid.map(n=>Math.min(n,35).toString(36)).join(''),on:dayOf(record.at)===record.daily?1:0};
}
/** Days in a row, up to today or yesterday, whose game was started on its day and played to the end. */
export function streakOf(results,today){
  const kept=day=>results[day]?.on&&results[day].o!=='q';let day=kept(today)?today:today-1,count=0;
  while(kept(day)){count++;day--;}
  return count;
}
/** Above 0 when `a` did better than `b`: a win, then a draw, then a loss; quicker wins and fewer tiles left decide between equals. */
export function compareResults(a,b){
  const rank={w:3,d:2,l:1,q:0};
  return rank[a.o]-rank[b.o]||(a.o==='w'?b.t-a.t:a.o==='q'?0:b.l-a.l);
}
export const outcomeOf=r=>r.o==='w'?r.t+'턴 만에 승리':r.o==='l'?r.l+'개 남기고 패배':r.o==='d'?'무승부':'중단';

/** The part of a link after '#d=': the day alone, or the day and the sender's result. It never tells anything about the tiles. */
export const encodeDaily=(day,r)=>r?[day,r.o,r.t,r.l,r.m,r.h].join('-'):String(day);
export function decodeDaily(text,today){
  const found=/^(\d{1,5})(?:-([wldq])-(\d{1,3})-(\d{1,3})-(\d{1,2})-(\d{1,3}))?$/.exec(text),day=Number(found?.[1]);
  if(!found||day<1)throw Error('링크가 잘렸거나 올바르지 않아요.');
  if(day>today)throw Error('아직 열리지 않은 판이에요.');
  const [t,l,m,h]=found.slice(3).map(Number);
  if(found[2]&&(t>400||l>106||m>92||h>t))throw Error('링크가 잘렸거나 올바르지 않아요.');
  return{day,friend:found[2]?{o:found[2],t,l,m,h}:null};
}

/** Own turns as a row of squares: 0 drew, 1 up to three tiles, 2 up to six, 3 more. */
export const squaresOf=r=>[...r.s||''].map(c=>{const n=parseInt(c,36);return n>6?3:n>3?2:n?1:0;});
/** What gets pasted into a chat: the course of the game without giving away a tile. */
export function dailyText(day,r,{name,level}){
  const squares=squaresOf(r).map(n=>['⬜','🟨','🟧','🟥'][n]),rows=[];
  for(let i=0;i<Math.min(squares.length,50);i+=10)rows.push(squares.slice(i,i+10).join(''));
  if(squares.length>50)rows[4]+='…';
  return[name+' 오늘의 판 '+day+'번','AI('+level+') 상대 '+outcomeOf(r)+(r.h?' · 힌트 '+r.h+'번':''),...rows].join('\n');
}
