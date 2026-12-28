import {createGame,validateMeld,verifyHumanMove,drawFor,endTurn,PAGE_MODELS} from './engine.js';
import {CORE_MODELS,NET_MODELS} from './research/rummi-core.js';
import {createSpectator,stepSpectator,seekSpectator,spectatorFinished} from './spectator.js';
import {pairedBootstrapCI} from './matchup.js';
import {startDraft,moveTiles,sortDraftRack,makeHistory,recordHistory,undoHistory,redoHistory} from './draft.js';
import {collectHold} from './hold.js';
import {createSoundSystem} from './sound.js';
import {patch} from './ui/dom.js';
import {anchor,capture,replay,settle} from './ui/motion.js';
import {fitBoard,fitRack,stableBoard} from './ui/layout.js';
import {arrange,cellWidth,freePlace,isTable,nearestFree,rowHeight,withSize} from './ui/table.js';
import {comingMelds,pauseBetween,thinkingTime,turnSpeed,turnSteps} from './ui/steps.js';
import {showcase} from './ui/showcase.js';
import {createThinker} from './ui/think.js';
import {closeRecord,dealOf,recordTurn,replayRecord,startRecord} from './ui/record.js';
import {decodeGame,encodeGame} from './ui/share.js';
import {betterFrame,momentsOf,nextMoment} from './ui/review.js';
import {createAnalyst} from './ui/analyst.js';
import {CHALLENGE_QUERY,NAME} from './ui/brand.js';
import {createCollector} from './ui/collect.js';
import {SERVER} from './research/remote.js';
import {DAILY_AI,dailyGame,dailyResult,dailyText,dayLabel,dayOf,dayStart,decodeDaily,encodeDaily,streakOf} from './ui/daily.js';
import {isRating,rate,rateAll,unrated} from './ui/rating.js';
import {challengeView,compareView,duelView,gamesView,handoffView,helpView,homeView,newGameView,levelOf,opponentName,playView,privacyView,recordNames,rematchView,resultView,sharedView,shareView,serverView,shellView,spectateView,toastView} from './ui/views.js';
import {isSavedGame} from './ui/save.js';

const root=document.getElementById('app');
const storage=(()=>{try{return window.localStorage;}catch{return null;}})();
const readStore=key=>{try{return JSON.parse(storage?.getItem(key)||'null');}catch{return null;}};
const writeStore=(key,value)=>{try{if(value===null)storage?.removeItem(key);else storage?.setItem(key,JSON.stringify(value));}catch{}};
const audio=createSoundSystem({AudioContextCtor:window.AudioContext||window.webkitAudioContext,storage});
const isModel=id=>PAGE_MODELS.some(m=>m.id===id);
const TABS=['home','play','review','spectate','compare'];
const VERSION=import.meta.url.match(/\/v-([\w-]+)\//)?.[1]||'dev';

/* ---------- state ---------- */
const prefs={marks:false,share:true,choice:'value-net',...readStore('rummikubai-prefs')};
if(!isModel(prefs.choice))prefs.choice='value-net';
let tab='home',mode='value-net',gameMode='ai',game=createGame(),hasStarted=false,handoff=false,busy=false;
let draft=startDraft(game),history=makeHistory(draft),selection=[],recent=new Set(),said='',rackCols=7,zoom=1;
let modal=null,pending='ai',resultOpen=false,resultTimer=null,notice=null,noticeTimer=null,nextAiTimer=null,returnFocus=null;
let watch=createSpectator(20261123,['value-net','strategic-plus']),watchRunning=false,watchTimer=null,watchSpeed=1,watchReveal=true,watchSeed=20261123;
let compareModels=['value-net','strategic-plus'],compareCount=20,compareSeed=6000,compareRun=0,experiment=null,experimentBusy=false;
let demo=null,demoTimer=null;
/* A turn on show: melds appear one by one while `game` still holds the position before it. */
let act=null,laid=0,stage=null,coming=[];
/* The turn being computed: a press meanwhile (hurry) shows it at once; `asked` tells answers that came too late. */
const thinker=createThinker(),watcher=createThinker();let hurry=false,asked=0;
/* Two players on one device: what the other player just laid. */
let passed=[];
/* The running game's record, the reel under review, and when the current turn began. */
let tape=null,review=null,lastRecord=null,turnBegan=performance.now();
/* The AI's opinion of the game under review; `better` shows its move in place of the one that was played. */
let study=null,better=false;
const analyst=createAnalyst({onProgress(found){if(tab==='review'&&found===study)renderSoon();}});
/* The link being sent, the game or day opened from a link, the game that starts once the running one may end, and how the same deal ended before. */
let sending=null,shared=null,duel=null,queued=null,rival=null;
/* A friend's result for the daily deal being played, what the last game did to the rating, and whether erasing was asked for once. */
let friend=null,gain=null,erasing=false;
/* Why the AI server did not answer (see research/remote.js). */
let trouble=null;
/* True while a visitor who followed the challenge link (?hard) has not started yet. */
let challenged=new URLSearchParams(location.search).has(CHALLENGE_QUERY.slice(1));
const reel=()=>tab==='review'?review:watch;
const reelEnded=r=>r.review?r.cursor>=r.records.length:spectatorFinished(r);
const pastGames=()=>{const list=readStore('rummikubai-games');return Array.isArray(list)?list:[];};
const loadRating=()=>{const kept=readStore('rummikubai-rating');return isRating(kept)?kept:rateAll(pastGames());};
let rating=loadRating();
const today=()=>dayOf(Date.now());
const dailyResults=()=>{const all=readStore('rummikubai-daily');return all&&typeof all==='object'?all:{};};
const dailyRunning=()=>inProgress()&&tape?.daily||0;
const collector=createCollector({server:SERVER,read:()=>readStore('rummikubai-outbox'),write:list=>writeStore('rummikubai-outbox',list.length?list:null),enabled:()=>prefs.share&&location.hostname.endsWith('.github.io')});

const playerIndex=()=>gameMode==='local'?game.active:0;
const canPlay=()=>tab==='play'&&hasStarted&&!modal&&!busy&&!handoff&&!game.finished&&(gameMode==='local'||game.active===0);
const rackColumns=()=>rackCols;
const lockedIds=()=>game.board.flat().map(t=>t.id);
const draftBoard=()=>draft.board.map(g=>g.tiles);
const tileById=id=>[...draft.rack,...draftBoard().flat()].find(t=>t.id===id);
const isLocked=id=>!game.opened[playerIndex()]&&lockedIds().includes(id);
/** Putting a whole meld somewhere else on the table is not a move. */
const boardKey=melds=>melds.map(tiles=>tiles.map(t=>t.id).sort().join()).sort().join('|');
const hasChanges=()=>boardKey(draftBoard())!==boardKey(game.board);
const openingPoints=()=>{const old=new Set(lockedIds());return draftBoard().filter(m=>!m.some(t=>old.has(t.id))).reduce((sum,m)=>{const v=validateMeld(m);return sum+(v.valid?v.score:0);},0);};

/* ---------- rendering ---------- */
function mainView(){
  if(tab==='play')return playView({game,draft,history,selection,recent,said,mode,laid,coming,long:!!act&&coming.length>4,reviewable:!!lastRecord,interactive:canPlay(),opened:game.opened[playerIndex()],locked:new Set(lockedIds()),local:gameMode==='local',other:gameMode==='local'?1-game.active:1,thinking:busy,handoff,changed:!busy&&hasChanges(),points:openingPoints(),check:verifyHumanMove(game,draftBoard(),draft.rack,playerIndex())});
  if(tab==='spectate'||tab==='review'){const suggested=better&&tab==='review'?{...review,...betterFrame(review,study.entries,review.cursor-1,stableBoard)}:null,shown=stage||suggested||reel();return spectateView({watch:shown,study,better,summary:tab==='review'&&(!review.cursor||reelEnded(review)&&!watchRunning&&!stage),fresh:stage?.fresh,coming:stage?.coming,running:watchRunning,speed:watchSpeed,reveal:watchReveal,finished:!stage&&shown.game.finished,ended:!stage&&!suggested&&reelEnded(shown)});}
  if(tab==='compare')return compareView({models:compareModels,count:compareCount,seed:compareSeed,experiment,busy:experimentBusy,interval:experimentInterval()});
  const day=today(),played=dailyResults();
  return homeView({daily:{day,label:dayLabel(day),result:played[day],running:dailyRunning()===day,streak:streakOf(played,day),hours:Math.max(1,Math.ceil((dayStart(day+1)-Date.now())/3600000))},rating,mode:prefs.choice,canResume:inProgress(),resumeLabel:(dailyRunning()?'오늘의 판 '+dailyRunning()+'번':gameMode==='local'?'사람과 플레이':opponentName(mode))+' · '+game.turn+'턴',demo,results,tally:tallyText(prefs.choice),games:pastGames().length,collects:collector.available,share:prefs.share});
}
function overlayView(){
  if(modal==='new')return newGameView({mode:prefs.choice,gameMode:pending,inProgress:inProgress(),daily:!!dailyRunning()});
  if(modal==='privacy')return privacyView({share:prefs.share,erasing});
  if(modal==='duel')return duelView({...duel,label:dayLabel(duel.day),mine:dailyResults()[duel.day],running:dailyRunning()===duel.day});
  if(modal==='help')return helpView({marks:prefs.marks});
  if(modal==='games')return gamesView({games:pastGames()});
  if(modal==='challenge')return challengeView({tally:tallyText('value-net'),hand:show.rack.slice(-5)});
  if(modal==='share')return shareView({...sending,native:!!navigator.share&&matchMedia('(pointer: coarse)').matches});
  if(modal==='server')return serverView({code:trouble,daily:!!dailyRunning()});
  if(modal==='shared')return sharedView({record:shared.record});
  if(modal==='rematch')return rematchView({title:queued.title,daily:!!dailyRunning()});
  if(tab!=='play')return '';
  if(handoff)return handoffView({player:game.active,said});
  if(game.finished&&resultOpen)return resultView({game,summary:lastRecord&&summarize(lastRecord),choice:prefs.choice,reviewable:!!lastRecord,rival,gain,daily:lastRecord?.daily&&!lastRecord.again?{day:lastRecord.daily,result:dailyResults()[lastRecord.daily],friend}:null,local:gameMode==='local',mode,record:gameMode==='ai'?readStore('rummikubai-record')?.[mode]:null});
  return '';
}
/** Patch the page, size the tiles, then replay tile motion. Returns the motion length in ms. */
function render(motion=null){
  const before=motion?motion.before||capture(root):null,focused=document.activeElement?.dataset?.tile,hadOverlay=!!root.querySelector('[aria-modal]');
  const overlay=overlayView();
  if(overlay&&!hadOverlay)returnFocus=document.activeElement;
  if(!motion)settle();
  patch(root,shellView({tab,hasStarted,sound:audio.isEnabled()},mainView(),overlay,notice?toastView(notice):''));
  document.documentElement.toggleAttribute('data-marks',prefs.marks);
  layout();
  if(focused&&document.activeElement===document.body)root.querySelector('[data-tile="'+focused+'"]')?.focus({preventScroll:true});
  if(overlay&&!hadOverlay)root.querySelector('[aria-modal] footer .is-main,[aria-modal]>.is-main')?.focus({preventScroll:true});
  else if(!overlay&&hadOverlay&&returnFocus?.isConnected)returnFocus.focus({preventScroll:true});
  return motion?replay(root,before,{...motion,origin:motion.from?anchor(root,motion.from):motion.origin||null}):0;
}
let soon=0;
/** Answers of the reviewer arrive many times a second; they never cut a motion short. */
function renderSoon(){if(!soon)soon=setTimeout(()=>{soon=0;if(tab!=='review')return;if(act||root.querySelector('.motion-layer')?.childElementCount)return renderSoon();render({});},120);}
const fitted={};
/** Tiles are sized from the free space so that neither the rack nor the table needs scrolling. */
function layout(){
  const set=(name,value)=>root.style.setProperty(name,value);
  const inner=el=>{const c=getComputedStyle(el);return{width:el.clientWidth-parseFloat(c.paddingLeft)-parseFloat(c.paddingRight),height:el.clientHeight-parseFloat(c.paddingTop)-parseFloat(c.paddingBottom)};};
  const tall=window.innerHeight,wide=window.innerWidth;
  const board=(selector,melds,max,name='--board-w',scale=1)=>{const el=root.querySelector(selector);if(!el)return;const box=inner(el);if(box.width>0){fitted[selector]=fitBoard(melds,box.width,box.height,{max,keep:fitted[selector]});set(name,Math.round(fitted[selector]*scale)+'px');}};
  if(tab==='play'){
    const rack=root.querySelector('.rack');if(!rack)return;
    const max=Math.max(26,Math.min(58,Math.floor(tall*.074)));
    const fit=fitRack(Math.max(draft.rack.length,game.racks[playerIndex()].length),inner(rack).width,{max,min:Math.min(36,max),maxRows:tall<520?2:4});
    rackCols=fit.cols;set('--rack-w',fit.w+'px');set('--rack-cols',fit.cols);set('--rack-rows',fit.rows);
    const view=root.querySelector('#boardViewport');if(view)setTable(inner(view),Math.max(fit.w,Math.min(60,max+2)));
  }else if(tab==='spectate'||tab==='review'){
    const shown=(stage||(better&&tab==='review'?betterFrame(review,study.entries,review.cursor-1,stableBoard):reel())).game;
    const seat=root.querySelector('.seat-tiles');if(!seat?.clientWidth)return;
    const max=tab==='review'&&wide<=760?Math.min(26,Math.floor((wide-13)/14)-3):Math.max(20,Math.min(46,Math.floor(tall*.056))),fit=fitRack(Math.max(...shown.racks.map(r=>r.length)),inner(seat).width,{max,min:Math.min(tall<700?22:26,max),rows:1,maxRows:3,gap:3,bucket:4,floor:16});
    set('--seat-w',fit.w+'px');set('--seat-rows',fit.rows);
    board('#watchBoard',[...shown.board.map(m=>m.length),...(stage?.coming||[])],Math.min(56,Math.floor(tall*.07)));
    const list=root.querySelector('.records ol'),current=list?.querySelector('[aria-current]');
    if(current){const top=current.offsetTop-list.offsetTop;if(top<list.scrollTop||top+current.offsetHeight>list.scrollTop+list.clientHeight)list.scrollTop=top-list.clientHeight/2;}
  }else if(tab==='home')board('#homeTable',show.after.map(m=>m.length),wide<700?34:46);
}
function clearNotice(){clearTimeout(noticeTimer);noticeTimer=null;notice=null;}
function inform(text='',error=false,action=null){clearNotice();if(error)audio.play('error');if(text){notice={text,error,action};noticeTimer=setTimeout(()=>{notice=null;root.querySelector('.toast')?.remove();},action?6000:3000);}render({});}

/* ---------- navigation ---------- */
const hashFor=id=>id==='home'?'':id==='review'&&review?.link?'#g='+review.link:'#'+id;
const setHash=hash=>window.history.replaceState(null,'',location.pathname+location.search+hash);
function goTab(next,push=true){
  if(next==='play'&&!hasStarted||next==='review'&&!review)next='home';
  if(tab!==next){
    clearHoldTimer();destroyDrag();selection=[];clearNotice();modal=null;
    if(tab==='play')act?.finish();
    if(tab==='review'){stopReel();analyst.stop();}
    if(tab==='spectate'&&next!=='spectate')stopReel();
    if(tab==='compare'&&next!=='compare')stopBenchmark();
    if(tab==='home'&&next!=='home')stopDemo();
    tab=next;
    if(next==='review')study=analyst.study(review);
    if(next==='home')startDemo();
    if(push&&location.hash!==hashFor(next))window.history.pushState(null,'',location.pathname+location.search+hashFor(next));
  }
  if(tab==='play')wakeGame();
  render();
}
/** The address may name a screen or hold a whole game. */
function followHash(){
  const id=location.hash.slice(1)||'home';
  if(id.startsWith('d=')){
    modal=null;goTab('home',false);
    try{duel=decodeDaily(id.slice(2),today());modal='duel';render();}catch(e){setHash('');inform(e.message,true);}
    return;
  }
  if(!id.startsWith('g='))return goTab(TABS.includes(id)?id:'home',false);
  modal=null;const link=id.slice(2);if(review?.link===link)return goTab('review',false);
  goTab('home',false);
  try{const record=decodeGame(link);replayRecord(record);shared={record,link};modal='shared';render();}
  catch{setHash('');inform('링크가 잘렸거나 올바르지 않아요. 링크 전체를 다시 받아 주세요.',true);}
}
window.addEventListener('popstate',followHash);

/* ---------- the play table ---------- */
/** `table` holds the place of every meld; `wish` is the place just chosen for one; `places` follows the undo history. */
let table=null,wish=null,places=[];
const stored=readStore('rummikubai-table');if(isTable(stored))table=stored;
const slotSize=()=>draft.board.length||selection.length?Math.min(13,selection.length||3):3;
function setTable({width,height},most){
  if(!(width>0&&height>0))return;
  // At least eight tiles fit side by side, so that a phone leaves a choice of places too.
  const max=Math.max(20,Math.min(most,Math.floor((width+2)/8-2)));
  const next=arrange(table,{melds:draft.board.map(g=>g.tiles.map(t=>t.id)),width,height,max,wish,extra:[...coming,3]});wish=null;
  if(JSON.stringify(next)!==JSON.stringify(table)&&!game.finished)writeStore('rummikubai-table',next);
  table=next;places[history.cursor]=next;
  root.style.setProperty('--board-w',Math.round(next.w*zoom)+'px');
  const grid=root.querySelector('#boardViewport .meld-grid');grid.style.setProperty('--u',next.u);grid.style.setProperty('--r',next.r);
  const at=new Map(next.spots.map(s=>[s.ids[0],s]));
  for(const g of draft.board){const s=at.get(g.tiles[0].id);putAt(grid.querySelector('[data-k="'+g.key+'"]'),s,g.tiles.length);}
  if(!drag){const n=slotSize(),spots=withSize(next.spots),free=freePlace(next,spots,n);putSlot(free||freePlace(next,spots,3),free?n:3);}
}
function putAt(el,{x,y},n){el.style.setProperty('--x',x);el.style.setProperty('--y',y);el.style.setProperty('--n',n);}
function putSlot(place,n){const slot=root.querySelector('.new-meld');if(slot&&place)putAt(slot,place,n);}
/** The free place for `ids` whose left end is nearest to a point on the screen; the tiles may come from the table itself. */
function placeNear(ids,left,middle){
  const box=root.querySelector('#boardViewport .meld-grid').getBoundingClientRect(),w=Math.round(table.w*zoom),leaving=new Set(ids);
  const spots=table.spots.flatMap(s=>{const kept=s.ids.map((id,i)=>leaving.has(id)?-1:i).filter(i=>i>=0);return kept.length?[{x:s.x+2*kept[0],y:s.y,n:kept.length}]:[];});
  const x=(left-box.left)/cellWidth(w),y=(middle-box.top)/rowHeight(w)-.42;
  return{want:{x,y},free:nearestFree(table,spots,ids.length,x,y)};
}

/* ---------- playing ---------- */
const inProgress=()=>hasStarted&&!game.finished;
const saveGame=()=>writeStore('rummikubai-save',game.finished?null:{version:1,game,gameMode,mode,tape,rival,friend});
function restoreGame(){
  const saved=readStore('rummikubai-save');
  if(!isSavedGame(saved)||!isModel(saved.mode))return;
  ({game,gameMode,mode}=saved);tape=saved.tape||null;rival=typeof saved.rival==='string'?saved.rival:null;friend=saved.friend||null;
  try{if(tape)replayRecord(closeRecord({...tape},game));}catch{tape=null;}
  hasStarted=true;handoff=gameMode==='local';resetDraft();
}
/** A saved or backgrounded game may still owe the AI its move. */
function wakeGame(){if(gameMode==='ai'&&game.active===1&&!game.finished&&!busy)aiTurn();}
/* ---------- records ---------- */
/** Which engine a recorded AI uses; the server names its weights with the first answer. */
function engineOf(id){
  return CORE_MODELS[id]?{weights:null,options:CORE_MODELS[id]}:null;
}
function beginTurn(){turnBegan=performance.now();}
/** Every finished game stays on this device; it is also sent for training unless the player opted out. */
function archive(){
  if(!tape)return;
  const record=closeRecord(tape,game);tape=null;
  if(record.daily&&!record.again)keepDaily(record);
  if(record.result==='quit'&&record.turns.length<6)return;
  lastRecord=record;writeStore('rummikubai-games',[record,...pastGames()].slice(0,30));collector.add(record);
}
/** Only the first try at a daily deal counts. */
function keepDaily(record){
  const all=dailyResults();if(all[record.daily])return;
  all[record.daily]=dailyResult(record);
  writeStore('rummikubai-daily',Object.fromEntries(Object.entries(all).sort((a,b)=>b[0]-a[0]).slice(0,400)));
}
/** Moves the rating by the game that just ended and remembers by how much. */
function rateGame(before,record){
  rating=rate(before,record);gain={why:unrated(record),from:Math.round(before.r),to:Math.round(rating.r),first:!before.n};
  if(rating!==before)writeStore('rummikubai-rating',rating);
}
/** Facts for the result: turns played and the most tiles each side laid at once. */
function summarize(record){
  const most=[0,0];try{for(const e of replayRecord(record).records)most[e.player]=Math.max(most[e.player],e.used);}catch{return null;}
  return{turns:record.turns.length,most};
}
/** Wins and losses against one opponent on this device. */
function tallyText(id){const t=readStore('rummikubai-record')?.[id];return t?t.w+'승 '+t.l+'패'+(t.d?' '+t.d+'무':''):'';}
const pageAddress=()=>location.origin+location.pathname;
/** What a game amounts to in one line, from the side of the person who played it. */
function outcomeText(record){
  const [me,other]=recordNames(record),turns=record.turns.length+'턴';
  if(record.result==='quit')return me+' 대 '+other+', '+turns+'에서 중단';
  return record.result==='draw'?me+' 대 '+other+' 무승부, '+turns:(record.result?other:me)+' 승리, '+turns;
}
function openShare(record=null){
  sending={record,url:pageAddress()+(record?'#g='+encodeGame(record):''),challenge:false,copied:false};
  modal='share';render();
}
function shareDaily(day){
  const result=dailyResults()[day];if(!result)return;
  sending={record:null,url:pageAddress()+'#d='+encodeDaily(day,result),text:dailyText(day,result,{name:NAME,level:levelOf(DAILY_AI)}),copied:false};
  modal='share';render();
}
async function copyLink(){
  try{await navigator.clipboard.writeText((sending.text?sending.text+'\n':'')+sending.url);sending.copied=true;render({});}
  catch{const field=root.querySelector('.link');field?.focus();field?.select();inform('위의 '+(sending.text?'글을':'링크를')+' 길게 눌러 복사해 주세요.',true);}
}
async function sendLink(){
  const {record,url}=sending;
  try{await navigator.share({title:NAME,text:sending.text||(record?NAME+' 한 판 · '+outcomeText({...record,app:'link'}):sending.challenge?NAME+' 매우 어려움 AI, 깰 수 있어?':'AI와 두는 '+NAME),url});}
  catch(e){if(e?.name!=='AbortError')copyLink();}
}
/** Tiles fall once over the result of a won game. */
function celebrate(){
  if(matchMedia('(prefers-reduced-motion: reduce)').matches)return;
  const rain=document.createElement('div'),colours=['red','blue','yellow','black'];rain.className='tile-rain';rain.setAttribute('aria-hidden','true');
  for(let i=0;i<26;i++){const t=document.createElement('span');t.className='tile '+colours[i%4];t.textContent=1+i*5%13;t.style.cssText='left:'+(i*37%100)+'%;animation-delay:'+(i*53%900)+'ms;--turn:'+(i%2?1:-1)*(120+i*17%200)+'deg';rain.append(t);}
  document.body.append(rain);setTimeout(()=>rain.remove(),3600);
}
/** Play the deal of a record from the start, against the same opponent. */
function rematch(){
  const from=modal==='shared'?shared.record:review.record;
  startOver('같은 패로 두기',()=>freshGame({from}));
}
/** Starts another game, after asking when a running one would be lost. */
function startOver(title,run){
  if(!inProgress()||game.turn<=2&&!dailyRunning())return run();
  queued={title,run};modal='rematch';render();
}
/** The deal of a day: carry on, play it, or show how it went. A link may bring a friend's result along. */
function startDaily(day,rivalResult=null){
  if(challenged)leaveChallenge();
  if(dailyRunning()===day){friend=rivalResult||friend;modal=null;saveGame();return tab==='play'?render():goTab('play');}
  if(dailyResults()[day]){duel={day,friend:rivalResult};modal='duel';return render();}
  startOver('오늘의 판',()=>freshGame({day,friend:rivalResult}));
}
/** A game of one's own opens on the summary; one that a friend sent starts playing. */
function openReview(record,link=null){
  let next;try{next=replayRecord(record);}catch(e){return inform(e.message,true);}
  if(tab==='review')stopReel();
  review=next;review.link=link;modal=null;resultOpen=false;
  if(tab==='review'){setHash(hashFor('review'));study=analyst.study(review);render();}else goTab('review');
  if(link)toggleWatch();
}
async function openRecordFile(file){
  if(!file)return;
  let record;try{if(file.size>1e6)throw 0;record=JSON.parse(await file.text());}catch{return inform('기보 파일을 읽지 못했어요.',true);}
  openReview(record);
}
function saveRecordFile(record){
  const link=document.createElement('a'),when=new Date(record.at-new Date(record.at).getTimezoneOffset()*60000).toISOString().slice(0,16).replace(/\D/g,'');
  link.href=URL.createObjectURL(new Blob([JSON.stringify(record)],{type:'application/json'}));link.download='rummikub-'+when+'.json';link.click();
  setTimeout(()=>URL.revokeObjectURL(link.href),10000);
}

/* ---------- showing a turn move by move ---------- */
/** Calls show(step,isLast) for each step, leaving a person's pause in between. */
function perform(steps,{delay=0,speed=1,show,finish}){
  const mine=act={finish(){clearTimeout(mine.timer);if(act===mine)act=null;finish();},timer:0};
  let i=0;
  const next=()=>{
    if(act!==mine)return;
    const step=steps[i++],last=i>=steps.length;if(last)act=null;
    const length=show(step,last);
    if(!last)mine.timer=setTimeout(next,length+pauseBetween()/speed);
  };
  if(delay)mine.timer=setTimeout(next,delay);else next();
}
function dropAct(){asked++;better=false;if(act)clearTimeout(act.timer);act=null;laid=0;stage=null;coming=[];}

function resetDraft(){clearHoldTimer();destroyDrag();gesture=null;draft=startDraft(game,playerIndex());history=makeHistory(draft);places=[];selection=[];recent=new Set();}
function applyDraft(next,motion={}){clearHoldTimer();draft=next;history=recordHistory(history,next,100);selection=[];recent=new Set();clearNotice();audio.play('drop');render(motion);}
function freshGame({from=null,day=0,friend:other=null}={}){
  if(inProgress())archive();
  clearTimeout(nextAiTimer);clearTimeout(resultTimer);dropAct();gameMode=from?from.mode:day?'ai':pending;mode=from?.ai||(day?DAILY_AI:prefs.choice);
  game=day?dailyGame(day):{...createGame(),...(from?dealOf(from):{})};rival=from&&outcomeText(from);friend=other;gain=null;game.racks=game.racks.map(rack=>sortDraftRack({board:[],rack,serial:0}).rack);
  tape=startRecord(game,{mode:gameMode,ai:mode,engine:engineOf(mode),app:VERSION,id:crypto.randomUUID()});if(from)tape.again=1;if(day)tape.daily=day;lastRecord=null;beginTurn();
  if(gameMode==='ai')thinker.warm();
  handoff=gameMode==='local';busy=false;modal=null;resultOpen=false;hasStarted=true;said='';passed=[];zoom=1;table=null;resetDraft();clearNotice();saveGame();
  if(tab==='play')render();else goTab('play');
}
/** Reloading or sharing the address later must not open the challenge again. */
function leaveChallenge(){challenged=false;window.history.replaceState(null,'',location.pathname+location.hash);}
function requestGame(which){if(challenged)leaveChallenge();pending=which;if(inProgress()&&(game.turn>2||dailyRunning())){modal='new';render();}else freshGame();}
function advanceHuman(){handoff=false;beginTurn();resetDraft();recent=new Set(passed);audio.play('pick');render();}
function finishGame(){
  const before=loadRating();handoff=false;archive();saveGame();if(lastRecord)rateGame(before,lastRecord);
  if(gameMode==='ai'&&!rival&&!lastRecord?.swap){const all=readStore('rummikubai-record')||{},own={w:0,l:0,d:0,...all[mode]};own[game.winner===null?'d':game.winner===0?'w':'l']++;writeStore('rummikubai-record',{...all,[mode]:own});}
  const ref=game;resultTimer=setTimeout(()=>{if(ref!==game)return;resultOpen=true;if(game.winner!==null&&(gameMode==='local'||game.winner===0))audio.play('win');render();if(gameMode==='ai'&&game.winner===0)celebrate();},900);
}
function afterHumanTurn(motion,note='',placed=[]){
  endTurn(game);clearNotice();said='';
  if(gameMode==='local'){handoff=true;said=note;passed=placed;selection=[];saveGame();render();}
  else{resetDraft();saveGame();aiTurn(motion);}
}
/** The AI thinks, then lays its melds one after another. Pressing the table jumps to the end of its turn. */
function aiTurn(motion={}){
  const ref=game;busy=true;const wait=render(motion);clearTimeout(nextAiTimer);
  hurry=false;const began=performance.now(),answer=thinker.ask(game,mode).catch(error=>({error}));
  nextAiTimer=setTimeout(async()=>{
    const {error,game:next,result}=await answer,held=game.racks[1].length;
    if(ref!==game||gameMode!=='ai')return;
    if(error){busy=false;if(tab!=='play')return;console.warn(error);trouble=error.code||'failed';if(modal)notice={text:'AI가 아직 두지 못했어요.',error:true,action:{id:'server-retry',label:'다시 시도'}};else modal='server';render();return;}
    if(tape?.engine&&result.engine)tape.engine.weights=result.engine;
    const steps=turnSteps(game.board,next.board),placed=steps.flatMap(s=>s.placed),speed=turnSpeed(steps),motionOf=step=>({order:step.placed,carried:step.carried,from:'opponent',staged:true,human:true,speed,onLand:()=>audio.play('ai')});
    if(steps.length)next.board=steps.at(-1).board;
    const commit=()=>{
      game=next;laid=0;coming=[];busy=false;if(tape)recordTurn(tape,1,result.action,game);
      resetDraft();recent=new Set(placed);beginTurn();
      said=result.action==='meld'?(held-game.racks[1].length)+'개 냈어요':result.action==='draw'?'뽑았어요':'패스';
      if(game.finished)finishGame();else saveGame();
    };
    const drawMotion=()=>{const from=anchor(root,'bag'),to=anchor(root,'opponent');return{late:'.said',back:result.action==='draw'&&from&&to?{from,to}:null,onLand:()=>audio.play('draw')};};
    const finish=()=>{const onTable=new Set(draftBoard().flat().map(t=>t.id));commit();if(tab==='play')render(steps.length?{order:placed.filter(id=>!onTable.has(id)),from:'opponent',onLand:()=>audio.play('ai')}:drawMotion());};
    if(tab!=='play')return commit();
    const spent=performance.now()-began-wait-60;
    perform(steps,{delay:Math.max(1,thinkingTime(steps)-spent),speed,finish,show(step,last){
      if(!step){commit();return render(drawMotion());}
      if(last){commit();return render({...motionOf(step),late:'.said'});}
      laid+=step.placed.length;recent=new Set(step.placed);coming=comingMelds(steps,steps.indexOf(step));
      draft={...draft,board:step.board.map((tiles,i)=>({key:'original-'+i,tiles}))};
      return render(motionOf(step));
    }});
    if(hurry)act?.finish();
  },wait+60);
}
function submitTurn(){
  const p=playerIndex(),result=verifyHumanMove(game,draftBoard(),draft.rack,p);
  const ms=performance.now()-turnBegan;
  if(!result.valid)return inform(hasChanges()?result.reason:'낼 타일을 테이블에 놓거나, 하나 뽑으세요.',true);
  const known=new Set(lockedIds()),placed=draftBoard().flat().filter(t=>!known.has(t.id)).map(t=>t.id);
  game.board=draftBoard().map(m=>m.slice());game.racks[p]=draft.rack.slice();game.opened[p]=true;game.passes=0;
  game.log.unshift('플레이어 '+(p+1)+' · '+result.added+'개 배치');audio.play('commit');
  if(tape)recordTurn(tape,p,'meld',game,{ms});
  if(!game.racks[p].length){game.finished=true;game.winner=p;resetDraft();finishGame();render();return;}
  afterHumanTurn({},result.added+'개 냈어요',placed);
}
function drawTile(){
  if(hasChanges())return inform('테이블에 놓은 타일이 있어요.',true,{id:'reset-draw',label:'되돌리고 뽑기'});
  const p=playerIndex(),hadTile=game.bag.length>0;
  game.racks[p]=draft.rack.slice();drawFor(game,p);game.log.unshift('플레이어 '+(p+1)+' · '+(hadTile?'타일 뽑기':'패스'));
  const drawn=hadTile?game.racks[p].at(-1).id:null;
  if(tape)recordTurn(tape,p,hadTile?'draw':'pass',game,{ms:performance.now()-turnBegan});
  resetDraft();audio.play('draw');
  if(game.finished){finishGame();render();return;}
  const motion=drawn&&gameMode==='ai'?{order:[drawn],from:'bag'}:{};
  afterHumanTurn(motion,drawn?'뽑았어요':'패스');
}
function commitMove(ids,target,motion){
  if(!canPlay())return;
  wish=null;
  const locked=lockedIds(),opened=game.opened[playerIndex()];
  if(!opened&&(ids.some(id=>locked.includes(id))||(target.kind==='meld'&&target.key.startsWith('original-'))))return inform('처음 30점을 낸 뒤에 테이블 조합을 바꿀 수 있어요.',true);
  const result=moveTiles(draft,ids,target,locked);
  if(!result.ok)return inform(result.reason,true);
  const same=s=>JSON.stringify([s.board.map(g=>g.tiles.map(t=>t.id)),s.rack.map(t=>t.id)]);
  if(target.kind==='board'&&target.at)wish={ids,...target.at};
  if(same(result.state)===same(draft)){render(motion||{});return;}
  applyDraft(result.state,motion);
}
function createNewMeld(){const slot=root.querySelector('.new-meld'),of=name=>Number(slot.style.getPropertyValue(name));if(selection.length)commitMove(selection,{kind:'board',at:of('--n')===selection.length?{x:of('--x'),y:of('--y')}:null});else inform('먼저 타일을 고르세요.');}
function moveBack(){if(selection.length)commitMove(selection,{kind:'rack',index:draft.rack.length});}
function useHistory(kind){
  if(!canPlay())return;
  const result=kind==='undo'?undoHistory(history):redoHistory(history);if(!result.changed)return;
  history=result.history;draft=result.state;table=places[history.cursor]||table;selection=[];recent=new Set();clearNotice();audio.play('undo');render({});
}
function resetTurn(){const first=places[0];resetDraft();if(first)table=first;clearNotice();audio.play('undo');render({});}
function toggleSelection(id){selection=selection.includes(id)?selection.filter(x=>x!==id):[...selection,id];audio.play('pick');render({});}
/** Tap: select, or drop an already selected hand group onto the tapped table meld. */
function tapTile(id){
  if(!canPlay()||!tileById(id))return;
  const meld=draft.board.find(g=>g.tiles.some(t=>t.id===id)),fromRack=selection.length&&selection.every(x=>draft.rack.some(t=>t.id===x));
  if(meld&&fromRack){commitMove(selection,{kind:'meld',key:meld.key,index:meld.tiles.length});return;}
  if(isLocked(id)){inform('처음 30점을 낸 뒤에 테이블 조합을 바꿀 수 있어요.');return;}
  toggleSelection(id);
}
function setZoom(value){zoom=Math.max(.7,Math.min(2,Math.round(value*20)/20));layout();}

/* ---------- spectating ---------- */
function pauseWatch(){watchRunning=false;clearTimeout(watchTimer);watchTimer=null;}
function stopReel(){pauseWatch();dropAct();}
function newWatch(seed=watchSeed,models=watch.models){stopReel();watchSeed=seed;watch=createSpectator(seed,models);render();}
/** Recorded turns are replayed from the record; new turns are only computed at the end of it.
 *  Melds are reordered for display only: `engine` keeps the order the models see, so a seed always gives the same match. */
async function watchNext(){
  dropAct();const mine=asked;const r=reel();
  if(reelEnded(r)){pauseWatch();render();return;}
  const previous=r.game;
  try{if(r.cursor<r.records.length)seekSpectator(r,r.cursor+1);else{
    const position=structuredClone(r.engine||r.game),played=await watcher.ask(position,r.models[position.active]);
    if(mine!==asked||reel()!==r)return;
    r.game=position;stepSpectator(r,g=>{Object.assign(g,played.game);return played.result;});r.engine=structuredClone(r.game);
  }}
  catch(e){if(mine!==asked)return;pauseWatch();inform('관전 중 오류: '+e.message,true);return;}
  if(reelEnded(r))pauseWatch();
  const {last}=r,steps=turnSteps(previous.board,r.game.board),speed=watchSpeed*turnSpeed(steps),placed=[];
  if(steps.length){r.game.board=steps.at(-1).board;r.frames[r.cursor].board=r.game.board.map(m=>m.slice());}
  perform(steps,{speed,finish(){stage=null;},show(step,end){
    let length;
    if(!step){stage=null;length=render({order:last.drawn,from:'bag',speed,late:'.seat .said',onLand:()=>audio.play('draw')});}
    else{
      placed.push(...step.placed);const gone=new Set(placed);
      stage=end?null:{...r,last:null,fresh:step.placed,coming:comingMelds(steps,steps.indexOf(step)),game:{...previous,board:step.board,racks:previous.racks.map((rack,p)=>p===last.player?rack.filter(t=>!gone.has(t.id)):rack)}};
      length=render({order:step.placed,carried:step.carried,staged:true,human:true,speed,late:'.seat .said',onLand:()=>audio.play('drop')});
    }
    if(end&&watchRunning)scheduleWatch(length+Math.max(40,(450+Math.random()*500)/watchSpeed));
    return length;
  }});
}
function watchSeek(index){
  stopReel();const r=reel();if(index===r.cursor+1)return watchNext();
  const before=capture(root);seekSpectator(r,index);render({before});
}
function scheduleWatch(delay=250){
  clearTimeout(watchTimer);if(!watchRunning)return;
  watchTimer=setTimeout(()=>{watchTimer=null;if(watchRunning)watchNext();},delay);
}
function toggleWatch(){
  if(watchRunning){pauseWatch();render({});return;}
  if(reelEnded(reel())){if(tab==='review')watchSeek(0);else newWatch(watchSeed+1);}
  watchRunning=true;render({});if(!act)scheduleWatch();
}

/* ---------- home table: the engine playing itself ---------- */
const show=showcase();
let results=null;
fetch(new URL('./docs/readme/results.json',import.meta.url)).then(r=>r.ok?r.json():null).then(found=>{results=found;if(found&&tab==='home')render({});}).catch(()=>{});
function setDemo(step){
  const gone=new Set(show.steps.slice(0,step).flatMap(s=>s.placed));
  demo={step,turn:show.turn,total:show.rack.length,board:step?show.steps[step-1].board:show.before,coming:step?comingMelds(show.steps,step-1):show.after.slice(show.before.length).map(m=>m.length),rack:show.rack.filter(t=>!gone.has(t.id))};
}
function stopDemo(){clearTimeout(demoTimer);demoTimer=null;}
function startDemo(){
  stopDemo();const still=window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  if(!demo||still)setDemo(0);
  if(still)return;
  demoTimer=setTimeout(()=>{
    if(tab!=='home')return;
    if(!document.hidden&&!modal){
      const before=capture(root),next=demo.step===show.steps.length?0:demo.step+1;setDemo(next);
      const {placed=[],carried=[]}=show.steps[next-1]||{};
      render(next?{before,order:placed,carried,staged:true,human:true,speed:1.1}:null);
    }
    startDemo();
  },demo.step===0?2600:demo.step===show.steps.length?5000:1150);
}

/* ---------- comparing ---------- */
let workers=[];
function stopBenchmark(){compareRun++;experimentBusy=false;workers.forEach(w=>w.terminate());workers=[];}
function experimentInterval(){
  const done=experiment?.outcomes||[],pairs=[],score={a:1,b:0,draw:.5};
  for(let i=0;i+1<done.length;i+=2)if(done[i]&&done[i+1])pairs.push((score[done[i]]+score[done[i+1]])/2);
  return pairs.length>=10?pairedBootstrapCI(pairs):null;
}
function runBenchmark(){
  if(experimentBusy)return;
  const seed=Number(root.querySelector('[data-compare-seed]')?.value);
  if(!Number.isSafeInteger(seed)||seed<0)return inform('시드는 0 이상의 정수여야 합니다.',true);
  if(compareModels.some(id=>NET_MODELS.has(id)))compareCount=20;
  compareSeed=seed;const run=++compareRun,total=compareCount;
  experiment={a:0,b:0,draw:0,done:0,total,capped:0,outcomes:[]};experimentBusy=true;render();
  let next=0;
  const fail=message=>{if(run!==compareRun)return;stopBenchmark();inform('비교 중 오류: '+message,true);};
  const send=worker=>{if(next<total)worker.postMessage({index:next++,seed,models:compareModels.slice()});};
  // Games against the server run side by side, so that their questions share requests.
  const asks=compareModels.some(id=>NET_MODELS.has(id)),open=asks?8:1,count=Math.min(asks?2:4,total,Math.max(1,(navigator.hardwareConcurrency||2)-1));
  for(let k=0;k<count;k++){
    const worker=new Worker(new URL('./ui/compare-worker.js',import.meta.url),{type:'module'});workers.push(worker);
    worker.onerror=event=>fail(event.message||'시작하지 못했어요.');
    worker.onmessage=({data})=>{
      if(run!==compareRun)return;
      if(data.ready){for(let i=0;i<open;i++)send(worker);return;}
      if(data.error)return fail(data.error);
      experiment[data.result]++;experiment.outcomes[data.index]=data.result;experiment.done++;if(data.capped)experiment.capped++;
      if(experiment.done===total)stopBenchmark();else send(worker);
      render();
    };
  }
}

/* ---------- commands ---------- */
const savePrefs=()=>writeStore('rummikubai-prefs',prefs);
const ACTIONS={
  'start-ai':()=>requestGame('ai'),
  'start-local':()=>requestGame('local'),
  'start-watch':()=>{goTab('spectate');if(!watchRunning)toggleWatch();},
  resume:()=>goTab('play'),
  games:()=>{modal='games';render();},
  review:()=>{if(lastRecord)openReview(lastRecord);},
  'record-save':()=>saveRecordFile(sending.record),
  'share-game':()=>openShare(tab==='review'?review.record:lastRecord),
  'copy-link':copyLink,
  skip:()=>act?.finish(),
  'server-retry':()=>{modal=null;clearNotice();wakeGame();},
  /** The game goes on with the strongest AI that needs no server. */
  'server-swap':()=>{modal=null;if(tape){tape.ai='exact-max';tape.engine=engineOf('exact-max');tape.swap=game.turn;}mode='exact-max';wakeGame();},
  accept:()=>{prefs.choice='value-net';savePrefs();modal=null;requestGame('ai');},
  'send-link':sendLink,
  'review-next':()=>{const turn=nextMoment(momentsOf(review,study.entries),review.cursor);if(turn)watchSeek(turn);},
  'review-better':()=>{if(!better&&!study.entries[review.cursor-1])return;pauseWatch();if(act)dropAct();const before=capture(root);better=!better;render({before});},
  'watch-shared':()=>openReview(shared.record,shared.link),
  rematch,
  'rematch-start':()=>queued.run(),
  daily:()=>startDaily(today()),
  'duel-start':()=>startDaily(duel.day,duel.friend),
  'share-daily':()=>shareDaily(modal==='duel'?duel.day:tab==='play'?lastRecord.daily:today()),
  privacy:()=>{erasing=false;modal='privacy';render();},
  erase:()=>{
    if(!erasing){erasing=true;return render({});}
    erasing=false;for(const kind of ['games','record','rating','daily'])writeStore('rummikubai-'+kind,null);
    collector.clear();rating=loadRating();gain=null;inform('이 기기의 기록을 지웠어요.');
  },
  home:()=>goTab('home'),
  share:()=>openShare(),
  ready:advanceHuman,
  restart:()=>{if(!modal)pending=gameMode;freshGame();},
  settings:()=>{pending=gameMode;modal='new';render();},
  help:()=>{modal='help';render();},
  close:()=>{if(modal==='server')notice={text:'AI 차례예요.',error:false,action:{id:'server-retry',label:'다시 시도'}};if(modal==='shared'||modal==='duel')setHash('');if(modal==='help'&&challenged)modal='challenge';else if(modal){if(modal==='challenge')leaveChallenge();modal=null;}else resultOpen=false;render();},
  sound:()=>{audio.setEnabled(!audio.isEnabled());if(audio.isEnabled())audio.play('pick');render({});},
  'watch-toggle':toggleWatch,
  'watch-step':()=>{if(!watchRunning&&!act&&!reelEnded(reel()))watchNext();},
  'watch-back':()=>{if(!watchRunning&&reel().cursor)watchSeek(reel().cursor-1);},
  'watch-new':()=>{newWatch(watchSeed+1);toggleWatch();},
  'watch-replay':()=>{watchSeek(0);toggleWatch();},
  'watch-reveal':()=>{watchReveal=!watchReveal;render();},
  benchmark:runBenchmark,
  'benchmark-stop':()=>{stopBenchmark();render();}
};
const TURN_ACTIONS={undo:()=>useHistory('undo'),redo:()=>useHistory('redo'),reset:resetTurn,newmeld:createNewMeld,backrack:moveBack,commit:submitTurn,draw:drawTile,'reset-draw':()=>{resetDraft();drawTile();}};
function onAction(action){if(ACTIONS[action])ACTIONS[action]();else if(TURN_ACTIONS[action]&&canPlay())TURN_ACTIONS[action]();}

root.addEventListener('click',event=>{
  if(suppressClick&&event.detail){suppressClick=false;return;}
  const act=event.target.closest('[data-action]');
  if(act&&(event.target===act||!act.classList.contains('backdrop'))){
    onAction(act.dataset.action);return;
  }
  const past=event.target.closest('[data-game]');if(past){openReview(pastGames()[Number(past.dataset.game)]);return;}
  const chances=event.target.closest('[data-chances]');if(chances){const box=chances.getBoundingClientRect();watchSeek(Math.max(0,Math.min(review.records.length,Math.round((event.clientX-box.left)/box.width*review.records.length))));return;}
  const seek=event.target.closest('[data-watch-seek]');if(seek){watchSeek(Number(seek.dataset.watchSeek));return;}
  const tabButton=event.target.closest('[data-tab]');if(tabButton){goTab(tabButton.dataset.tab);return;}
  const ai=event.target.closest('[data-mode]');if(ai){prefs.choice=ai.dataset.mode;savePrefs();render({});return;}
  const sort=event.target.closest('[data-sort]');if(sort&&canPlay()){applyDraft(sortDraftRack(draft,sort.dataset.sort));return;}
  if(!canPlay())return;
  const tile=event.target.closest('[data-tile]');if(tile){tapTile(tile.dataset.tile);return;}
  if(!selection.length)return;
  const meld=event.target.closest('.meld');
  if(meld)commitMove(selection,{kind:'meld',key:meld.dataset.key,index:draft.board.find(g=>g.key===meld.dataset.key).tiles.length});
  else if(event.target.closest('#boardViewport')){const w=Math.round(table.w*zoom);commitMove(selection,{kind:'board',at:placeNear(selection,event.clientX-selection.length*cellWidth(w),event.clientY).want});}
  else if(event.target.closest('.rack'))moveBack();
});
root.addEventListener('change',({target:el})=>{
  if(el.matches('[data-watch-model]')&&!watchRunning&&isModel(el.value)){const models=watch.models.slice();models[Number(el.dataset.watchModel)]=el.value;newWatch(watchSeed,models);}
  else if(el.matches('[data-watch-speed]')){watchSpeed=Number(el.value)||1;render({});if(watchRunning&&!act)scheduleWatch();}
  else if(el.matches('[data-compare-model]')&&!experimentBusy){compareModels[Number(el.dataset.compareModel)]=el.value;experiment=null;render();}
  else if(el.matches('[data-compare-count]')&&!experimentBusy){compareCount=Number(el.value)||20;experiment=null;render();}
  else if(el.matches('[data-compare-seed]')){const value=Number(el.value);if(Number.isSafeInteger(value)&&value>=0){compareSeed=value;experiment=null;render();}}
  else if(el.matches('[data-setting="marks"]')){prefs.marks=el.checked;savePrefs();render();}
  else if(el.matches('[data-setting="share"]')){prefs.share=el.checked;savePrefs();if(!prefs.share)collector.clear();render({});}
  else if(el.matches('[data-setting="challenge"]')){sending.challenge=el.checked;sending.url=pageAddress()+(el.checked?CHALLENGE_QUERY:'');sending.copied=false;render({});}
  else if(el.matches('[data-record-file]')){openRecordFile(el.files[0]);el.value='';}
});
root.addEventListener('input',({target:el})=>{if(el.matches('[data-watch-scrub]'))watchSeek(Math.min(Number(el.value),reel().records.length));});

/* ---------- pointer: tap, drag, hold, pan, pinch ---------- */
let gesture=null,drag=null,pan=null,pinch=null,highlight=null,suppressClick=false,holdTimer=null;
const fingers=new Map();
function clearHoldTimer(){clearTimeout(holdTimer);holdTimer=null;}
function beginDrag(ev,ids,held=false){
  clearHoldTimer();const grabbed=gesture;gesture=null;
  const nodes=ids.map(id=>root.querySelector('[data-tile="'+id+'"]')).filter(Boolean);if(!nodes.length)return;
  settle();
  const ghost=document.createElement('div');ghost.className='drag-ghost';ghost.style.setProperty('--tile-w',nodes[0].offsetWidth+'px');
  for(const node of nodes){const copy=node.cloneNode(true);copy.removeAttribute('data-k');copy.removeAttribute('data-tile');copy.dataset.ghost=node.dataset.tile;copy.classList.remove('is-selected','is-new');ghost.append(copy);node.classList.add('is-lifted');}
  document.body.append(ghost);document.body.classList.add('is-dragging');
  drag={ids:nodes.map(n=>n.dataset.tile),ghost,pointerId:ev.pointerId,held,x:ev.clientX,y:ev.clientY,moved:false,grab:Math.max(0,ids.indexOf(grabbed?.id)),touch:ev.pointerType==='touch'};
  positionGhost(ev.clientX,ev.clientY);
}
function positionGhost(x,y){
  const {ghost,grab,touch}=drag,w=ghost.firstChild.offsetWidth,h=ghost.firstChild.offsetHeight;
  const left=Math.max(4,Math.min(window.innerWidth-ghost.offsetWidth-4,x-(grab+.5)*w)),top=Math.max(4,y-h*(touch?1.15:.5));
  ghost.style.transform='translate('+left+'px,'+top+'px)';
}
function destroyDrag(){
  if(!drag)return;
  drag.ghost.remove();drag=null;clearHighlight();document.body.classList.remove('is-dragging');
  root.querySelectorAll('.is-lifted').forEach(el=>el.classList.remove('is-lifted'));
}
/** A finger covers what it holds, so the tiles float above it. On the table a point between the two counts: a finger on a meld means that meld, one on its upper edge the place above it. */
function aimOf(x,y){
  if(!drag.touch||document.elementFromPoint(x,y)?.closest('.rack'))return[x,y];
  const up=y-drag.ghost.firstChild.offsetHeight*.35,view=root.querySelector('#boardViewport').getBoundingClientRect();return[x,up>view.top?up:y];
}
function dropAt(px,py){
  const [x,y]=aimOf(px,py);
  const el=document.elementFromPoint(x,y);if(!el||!root.contains(el))return null;
  const rackZone=el.closest('.rack');
  if(rackZone){
    const tile=el.closest('[data-tile]');if(!tile)return{target:{kind:'rack',index:draft.rack.length},element:rackZone,edge:null};
    const box=tile.getBoundingClientRect(),after=x>box.left+box.width/2;
    return{target:{kind:'rack',index:Number(tile.dataset.index)+(after?1:0)},element:tile,edge:after?'after':'before'};
  }
  if(!el.closest('[data-zone="board"],.meld'))return null;
  let near=null,best=11;
  for(const node of root.querySelectorAll('#boardViewport .meld')){const r=node.getBoundingClientRect(),d=Math.max(r.left-x,x-r.right,r.top-y,y-r.bottom,0);if(d<best){best=d;near=node;}}
  if(!near){
    const slot=root.querySelector('.new-meld'),box=drag.ghost.getBoundingClientRect(),{want,free}=placeNear(drag.ids,box.left,y);
    putSlot(free,drag.ids.length);slot.classList.toggle('is-off',!free);return{target:{kind:'board',at:want},element:slot,edge:null};
  }
  let index=0,element=near,edge=null;
  for(const node of near.querySelectorAll('[data-tile]')){const r=node.getBoundingClientRect();if(x>r.left+r.width/2){index=Number(node.dataset.index)+1;element=node;edge='after';}else{if(!index){element=node;edge='before';}break;}}
  return{target:{kind:'meld',key:near.dataset.key,index},element,edge};
}
function clearHighlight(){highlight?.classList.remove('drop-over','drop-before','drop-after');highlight=null;}
function showHighlight(hit){clearHighlight();if(!hit?.element)return;highlight=hit.element;highlight.classList.add(hit.edge?'drop-'+hit.edge:'drop-over');}

/** A finished gesture has already been handled, so only the click it produces is ignored. */
document.addEventListener('pointerdown',()=>{suppressClick=false;},true);
root.addEventListener('pointerdown',ev=>{
  if(tab==='play'&&busy&&!act&&ev.target.closest('.play'))hurry=true;
  if(tab==='play'&&act&&!modal&&ev.target.closest('.play')){act.finish();suppressClick=true;return;}
  if(!canPlay())return;
  const board=ev.target.closest('#boardViewport'),tile=ev.target.closest('[data-tile]');
  if(board&&ev.pointerType==='touch'){
    fingers.set(ev.pointerId,{x:ev.clientX,y:ev.clientY});
    if(fingers.size===2){const [a,b]=[...fingers.values()];pinch={distance:Math.hypot(a.x-b.x,a.y-b.y),zoom};clearHoldTimer();gesture=null;destroyDrag();pan=null;return;}
  }
  audio.unlock();
  if(tile&&ev.button===0&&!isLocked(tile.dataset.tile)){
    if(drag||gesture)return;
    clearHoldTimer();gesture={id:tile.dataset.tile,zone:tile.dataset.zone,x:ev.clientX,y:ev.clientY,pointerId:ev.pointerId,pointerType:ev.pointerType};
    holdTimer=setTimeout(()=>activateHold(ev.pointerId),330);return;
  }
  if(board&&(ev.button===2||ev.pointerType==='touch'))pan={pointerId:ev.pointerId,x:ev.clientX,y:ev.clientY,left:board.scrollLeft,top:board.scrollTop,element:board,moved:false};
});
function activateHold(pointerId){
  holdTimer=null;const current=gesture;if(!current||current.pointerId!==pointerId||!canPlay()||pinch)return;
  const ids=collectHold(draft,current.id,current.zone,rackColumns());if(!ids.length)return;
  audio.play('pick');beginDrag({pointerId,clientX:current.x,clientY:current.y,pointerType:current.pointerType},ids,true);
}
document.addEventListener('pointermove',ev=>{
  if(fingers.has(ev.pointerId))fingers.set(ev.pointerId,{x:ev.clientX,y:ev.clientY});
  if(pinch&&fingers.size>=2){const [a,b]=[...fingers.values()],distance=Math.hypot(a.x-b.x,a.y-b.y);if(pinch.distance>0)setZoom(pinch.zoom*distance/pinch.distance);return;}
  if(pan?.pointerId===ev.pointerId){if(Math.hypot(ev.clientX-pan.x,ev.clientY-pan.y)>6)pan.moved=true;pan.element.scrollLeft=pan.left+pan.x-ev.clientX;pan.element.scrollTop=pan.top+pan.y-ev.clientY;return;}
  if(gesture?.pointerId===ev.pointerId&&Math.hypot(ev.clientX-gesture.x,ev.clientY-gesture.y)>7){beginDrag(ev,selection.includes(gesture.id)?selection.slice():[gesture.id]);if(drag)drag.moved=true;}
  if(drag?.pointerId===ev.pointerId){ev.preventDefault();if(Math.hypot(ev.clientX-drag.x,ev.clientY-drag.y)>7)drag.moved=true;positionGhost(ev.clientX,ev.clientY);if(drag.moved)showHighlight(dropAt(ev.clientX,ev.clientY));}
});
document.addEventListener('pointerup',ev=>{
  fingers.delete(ev.pointerId);if(fingers.size<2&&pinch){pinch=null;suppressClick=true;}
  if(pan?.pointerId===ev.pointerId){if(pan.moved)suppressClick=true;pan=null;return;}
  if(drag?.pointerId===ev.pointerId){
    const {ids,moved,ghost}=drag,hit=moved?dropAt(ev.clientX,ev.clientY):null,before=capture(root);
    for(const node of ghost.children){const r=node.getBoundingClientRect();before.set(node.dataset.ghost,{left:r.left,top:r.top,width:r.width,height:r.height,area:'ghost'});}
    destroyDrag();clearHoldTimer();suppressClick=true;
    if(hit)commitMove(ids,hit.target,{before});else{selection=moved?selection:ids;render({before});}
    return;
  }
  if(gesture?.pointerId===ev.pointerId){const {id}=gesture;gesture=null;clearHoldTimer();suppressClick=true;tapTile(id);}
});
document.addEventListener('pointercancel',ev=>{
  fingers.delete(ev.pointerId);if(fingers.size<2)pinch=null;clearHoldTimer();
  if(gesture?.pointerId===ev.pointerId)gesture=null;if(drag?.pointerId===ev.pointerId)destroyDrag();if(pan?.pointerId===ev.pointerId)pan=null;
});
document.addEventListener('contextmenu',ev=>{if(ev.target.closest?.('#boardViewport,[data-tile]'))ev.preventDefault();});
root.addEventListener('wheel',ev=>{if(ev.target.closest('#boardViewport')&&(ev.ctrlKey||ev.metaKey)){ev.preventDefault();setZoom(zoom+(ev.deltaY>0?-.05:.05));}},{passive:false});

/* ---------- keyboard ---------- */
function focusNeighbour(tile,key){
  const all=[...tile.closest('[data-area]').querySelectorAll('[data-tile]')],step={ArrowLeft:-1,ArrowRight:1,ArrowUp:-rackCols,ArrowDown:rackCols}[key];
  if(tile.dataset.zone==='board'){// melds lie anywhere, so the neighbour is the nearest tile in that direction
    const from=tile.getBoundingClientRect(),side=key==='ArrowLeft'||key==='ArrowRight',sign=key==='ArrowLeft'||key==='ArrowUp'?-1:1;let best=null,least=Infinity;
    for(const el of all){const r=el.getBoundingClientRect(),dx=r.left-from.left,dy=r.top-from.top,along=(side?dx:dy)*sign,off=Math.abs(side?dy:dx);if(along>1&&along+off*3<least&&(!side||off<r.height/2)){least=along+off*3;best=el;}}
    best?.focus();return;
  }
  all[all.indexOf(tile)+step]?.focus();
}
document.addEventListener('keydown',ev=>{
  const target=ev.target instanceof Element?ev.target:document.body,typing=/^(INPUT|SELECT|TEXTAREA)$/.test(target.tagName),key=ev.key.toLowerCase(),mod=ev.ctrlKey||ev.metaKey;
  if(ev.key==='Escape'){if(drag){destroyDrag();gesture=null;}else if(modal||resultOpen)ACTIONS.close();else if(selection.length){selection=[];render({});}return;}
  if(root.querySelector('[aria-modal]')||typing||ev.repeat&&!key.startsWith('arrow'))return;
  if((tab==='spectate'||tab==='review')&&!mod){
    if(ev.code==='Space'&&target.tagName!=='BUTTON'){ev.preventDefault();toggleWatch();}
    else if(ev.key==='ArrowRight'){ev.preventDefault();ACTIONS['watch-step']();}
    else if(ev.key==='ArrowLeft'){ev.preventDefault();ACTIONS['watch-back']();}
    return;
  }
  if(tab==='play'&&act&&!mod&&(key==='enter'||ev.code==='Space')&&target.tagName!=='BUTTON'){ev.preventDefault();act.finish();return;}
  if(!canPlay())return;
  const tile=target.closest('[data-tile]');
  if(mod){if(key==='z'||key==='y'){ev.preventDefault();useHistory(key==='y'||ev.shiftKey?'redo':'undo');}return;}
  if(tile&&key.startsWith('arrow')){ev.preventDefault();focusNeighbour(tile,ev.key);}
  else if(key==='enter'&&(tile||target.tagName!=='BUTTON')){ev.preventDefault();submitTurn();}
  else if(key==='d')drawTile();
});

/* ---------- start ---------- */
let resizeFrame=0;
window.addEventListener('resize',()=>{cancelAnimationFrame(resizeFrame);resizeFrame=requestAnimationFrame(()=>{settle();for(const key in fitted)delete fitted[key];layout();});});
restoreGame();
startDemo();
collector.flush();window.addEventListener('online',()=>collector.flush());
if(location.hash.length>1)followHash();else{if(challenged)modal='challenge';render();}
