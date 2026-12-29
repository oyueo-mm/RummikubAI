/** HTML templates only. Every function is pure: state in, markup out (see dom.js for patching). */
import {AI_MODELS,PAGE_MODELS,LABELS,rackPenalty,validateMeld} from '../engine.js';
import {NET_MODELS} from '../research/rummi-core.js';
import {ICONS} from './icons.js';
import {NAME,SITE} from './brand.js';
import {QR} from './qr.js';
import {star} from './star.js';
import {HELD} from './showcase.js';
import {DAILY_AI,compareResults,outcomeOf,squaresOf} from './daily.js';
import {LEVEL_RATINGS,bestTest,isSettled} from './rating.js';
import {GRADES,chancesOf,commentOf,gradeInfo,gradesOf,momentsOf,summaryOf} from './review.js';

const timeLabel=at=>new Date(at).toLocaleString('ko-KR',{month:'long',day:'numeric',hour:'numeric',minute:'2-digit'});
/** Names of both sides of a recorded game, and how it ended for the first of them. */
export const recordNames=r=>r.mode==='ai'?[r.app==='link'?'보낸 사람':'나',opponentName(r.ai)]:['플레이어 1','플레이어 2'];
const recordOutcome=r=>r.result==='quit'?'중단':r.result==='draw'?'무승부':r.mode==='ai'?(r.result===0?'승리':'패배'):'플레이어 '+(r.result+1)+' 승리';

export const LEVELS=[
  {id:'greedy',label:'쉬움',about:'몸풀기 상대예요. 처음이라면 여기부터'},
  {id:'strategic-plus',label:'보통',about:'만만하게 보면 져요. 슬슬 진심이에요'},
  {id:'exact-max',label:'어려움',about:'테이블을 통째로 갈아엎고 탈탈 털어 내요'},
  {id:'value-net',label:'매우 어려움',about:'160만 판 넘게 둔 괴물이에요. 이겨 보세요'}
];
export const modelInfo=id=>AI_MODELS.find(m=>m.id===id)||AI_MODELS[0];
export const levelOf=id=>LEVELS.find(level=>level.id===id)?.label||null;
export const opponentName=id=>levelOf(id)?'AI · '+levelOf(id):modelInfo(id).name;
const escapeHTML=value=>String(value).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const off=condition=>condition?' disabled':'';
const muted=condition=>condition?' aria-disabled="true"':'';
export const tileName=t=>t.color==='joker'?'조커':LABELS[t.color]+' '+t.value;
const face=t=>'<span class="face">'+(t.color==='joker'?star('value-net'):t.value)+'</span>';
const iconButton=(action,label,icon,extra='')=>'<button type="button" class="icon-button" data-action="'+action+'" title="'+label+'" aria-label="'+label+'"'+extra+'>'+icon+'</button>';
const levelPicker=selected=>'<div class="levels" role="group" aria-label="AI 난이도">'+LEVELS.map(level=>'<button type="button" data-mode="'+level.id+'" aria-pressed="'+(selected===level.id)+'">'+star(level.id)+'<span>'+level.label+'</span></button>').join('')+'</div>';
/** The four levels first; the nine study models form their own group. */
const modelOptions=selected=>{
  const option=(id,name)=>'<option value="'+id+'"'+(selected===id?' selected':'')+'>'+name+'</option>';
  return '<optgroup label="난이도">'+LEVELS.slice().reverse().map(l=>option(l.id,l.label+' · '+modelInfo(l.id).name)).join('')+'</optgroup><optgroup label="연구 모델">'+PAGE_MODELS.filter(m=>!levelOf(m.id)).map(m=>option(m.id,m.name)).join('')+'</optgroup>';
};

/* ---------- play ---------- */
function playTile(t,zone,key,index,s){
  const selected=s.selection.includes(t.id),locked=zone==='board'&&!s.opened&&s.locked.has(t.id);
  const state=(selected?' is-selected':'')+(s.recent.has(t.id)?' is-new':'');
  return '<button type="button" class="tile '+t.color+state+'" data-k="'+t.id+'" data-tile="'+t.id+'" data-zone="'+zone+'" data-key="'+escapeHTML(key)+'" data-index="'+index+'" aria-label="'+tileName(t)+'" aria-pressed="'+selected+'"'+muted(locked||!s.interactive)+'>'+face(t)+'</button>';
}
/** Room kept for melds that are about to be laid. */
export const roomFor=sizes=>(sizes||[]).map((n,i)=>'<div class="meld is-room" data-k="room-'+i+'" style="--n:'+n+'"></div>').join('');
function playBoard(s){
  const melds=s.draft.board.map(g=>{
    const valid=s.thinking||validateMeld(g.tiles).valid;
    return '<div class="meld'+(valid?'':' invalid')+'" data-k="'+g.key+'" data-zone="meld" data-key="'+g.key+'" role="group" aria-label="'+(valid?'조합':'미완성 조합')+'">'+g.tiles.map((t,i)=>playTile(t,'board',g.key,i,s)).join('')+'</div>';
  }).join('');
  const slot='<button type="button" class="new-meld'+(s.draft.board.length||!s.interactive?'':' is-only')+(s.selection.length&&s.interactive?' is-ready':'')+'" data-k="slot" data-action="newmeld" data-zone="board" aria-label="새 조합으로 놓기"'+off(!s.interactive)+'>'+ICONS.plus+'</button>';
  return '<div class="meld-grid">'+melds+slot+'</div>';
}
function opponent(s){
  const count=s.game.racks[s.other].length-s.laid,backs='<i></i>'.repeat(count);
  const said=s.thinking?'<span class="said is-thinking" role="status" aria-label="생각하는 중"><i></i><i></i><i></i></span>':s.said?'<span class="said" role="status">'+escapeHTML(s.said)+'</span>':'';
  return '<div class="opponent'+(s.thinking?' on-turn':'')+'"><span class="avatar'+(s.local?'':' is-star')+'">'+(s.local?s.other+1:star(s.mode,s.game.winner===0?'beaten':''))+'</span><b>'+escapeHTML(s.local?'플레이어 '+(s.other+1):opponentName(s.mode))+'</b><span class="backs" aria-hidden="true" data-anchor="opponent">'+backs+'</span><span class="count" data-anchor="opponent" aria-label="손패 '+count+'개">'+count+'</span></div>'+(s.long?'<button type="button" class="skip" data-action="skip">건너뛰기</button>':said);
}
const tool=(target,name,label,icon,disabled)=>'<button type="button" class="icon-button" '+target+' title="'+label+'" aria-label="'+label+'"'+off(disabled)+'>'+icon+'<small>'+name+'</small></button>';
export function playView(s){
  const {interactive:on,history}=s,atStart=history.cursor===0,atEnd=history.cursor===history.snapshots.length-1;
  const bag=s.game.bag.length,fromBoard=s.selection.some(id=>!s.draft.rack.some(t=>t.id===id));
  return '<div class="play'+(on?' my-turn':'')+'">'+
    '<div class="table-top">'+opponent(s)+'</div>'+
    '<section class="board-viewport" id="boardViewport" data-zone="board" data-area="board" aria-label="테이블">'+playBoard(s)+'</section>'+
    '<section class="dock" aria-label="내 타일">'+
      (fromBoard&&on?'<button type="button" class="float-button" data-k="back" data-action="backrack">손패로 가져오기</button>':'')+
      '<div class="tools" data-k="tools">'+
        tool('data-sort="color"','색상','색상순 정렬',ICONS.byColor,!on)+
        tool('data-sort="number"','숫자','숫자순 정렬','<b class="icon">123</b>',!on)+
        tool('data-action="undo"','취소','되돌리기 (Ctrl+Z)',ICONS.undo,!on||atStart)+
        tool('data-action="redo"','다시','다시 실행 (Ctrl+Y)',ICONS.redo,!on||atEnd)+
        tool('data-action="reset"','처음','이번 턴 처음으로',ICONS.reset,!on||atStart)+
      '</div>'+
      '<div class="rack" data-k="rack" data-zone="rack" data-area="rack"><div class="rack-tiles">'+(s.handoff?'':s.draft.rack.map((t,i)=>playTile(t,'rack','',i,s)).join(''))+'</div></div>'+
      (s.game.finished?'<div class="turn-actions is-over" data-k="over">'+(s.reviewable?'<button type="button" class="turn-button" data-k="review" data-action="review">'+ICONS.history+'<span>대국 리뷰</span></button>':'')+'<button type="button" class="turn-button is-main" data-k="again" data-action="restart">'+ICONS.play+'<span>다시 플레이</span></button></div>':
      '<div class="turn-actions" data-k="turn">'+
        '<button type="button" class="turn-button draw'+(on&&!s.changed?' is-main':'')+'" data-action="draw" data-anchor="bag" title="'+(bag?'타일 뽑기 (D)':'패스 (D)')+'"'+off(!on)+muted(on&&s.changed)+'>'+ICONS.back+'<span>'+(bag?'뽑기':'패스')+'</span><small aria-label="더미 '+bag+'개">'+bag+'</small></button>'+
        '<button type="button" class="turn-button commit'+(s.check.valid?' is-main':'')+'" data-action="commit" title="턴 완료 (Enter)"'+off(!on)+muted(on&&!s.check.valid)+'>'+ICONS.check+'<span>완료</span>'+(!s.opened&&on?'<small aria-label="첫 등록 '+s.points+'점, 30점 필요">'+s.points+'/30</small>':'')+'</button>'+
      '</div>')+
    '</section></div>';
}

/* ---------- home ---------- */
/** Results against other people's AIs, from docs/readme/results.json. Only a finished, winning rematch of the current AI allows the word "best". */
export function strengthOf(results){
  const group=results?.groups?.[0],rows=group?.rows||[],previous=/직전 버전/.test(group?.source||'');
  return{rows,previous,proven:rows.length>0&&!previous&&rows.every(row=>row.low>50)};
}
/** The hardest opponents are always in view; the rest unfold. */
const FOES=5;
const foe=row=>'<li><span><b>'+escapeHTML(row.name)+'</b><small>'+escapeHTML(row.about)+'</small></span><i class="score-bar" aria-hidden="true"><i style="width:'+row.score+'%"></i></i><strong>'+row.score.toFixed(1)+'%</strong><small>'+row.games.toLocaleString('ko-KR')+'판</small></li>';
/** Loud words, true numbers: everything counted here comes from the measured results. */
function boast(hardest){
  const games=hardest.reduce((sum,row)=>sum+row.games,0),wins=Math.floor(hardest[0].score/10),beaten=hardest.filter(row=>row.score===100).length;
  return '인터넷을 뒤져 찾은 루미큐브 AI '+hardest.length+'종과 '+games.toLocaleString('ko-KR')+'판을 붙었어요. '+(wins>5?'제일 센 상대도 10판 중 '+wins+'판을 졌어요. ':'')+(beaten?beaten+'종은 한 판도 못 이겼어요.':'');
}
/** Pages made by scripts/pages.mjs; they exist only on the published site, so the links are full addresses. */
const GUIDES=[['strategy/','루미큐브 이기는 법'],['rules/','루미큐브 규칙'],['ai/','AI의 실력'],['en/','English']];
export function homeView(s){
  const choice=(action,art,title,meta)=>'<button type="button" class="home-choice" data-action="'+action+'"><i class="choice-art" aria-hidden="true">'+art+'</i><span><b>'+title+'</b><small>'+meta+'</small></span></button>';
  const number=(color,value)=>'<span class="tile '+color+'">'+face({color,value})+'</span>';
  const {rows,previous,proven}=strengthOf(s.results),held=s.demo.rack.length,hardest=[...rows].sort((a,b)=>a.score-b.score);
  return '<div class="home"><section class="hero"><div class="hero-in"><div class="hero-text"><h1>최고 성능'+(proven?'':'에 도전하는')+'<br>'+NAME+' 인공지능</h1>'+
    '<p class="hero-lead">'+(proven?'AI '+rows.length+'종이 덤볐다가 전부 졌어요.<br>다음 도전자는 누구죠?':'160만 판 넘게 두고 왔어요. 덤벼 보세요.')+'</p>'+
    (s.canResume?'<button type="button" class="home-resume" data-k="resume" data-action="resume"><span>이어하기</span><small>'+s.resumeLabel+'</small></button>':'')+
    '<div class="home-ai" data-k="ai">'+levelPicker(s.mode)+'<p class="level-about">'+(LEVELS.find(level=>level.id===s.mode)?.about||modelInfo(s.mode).name+' · '+modelInfo(s.mode).description)+(s.tally?' <b>'+s.tally+'</b>':'')+'</p>'+
    '<button type="button" class="home-start" data-action="start-ai">AI에게 도전하기'+ICONS.arrow+'</button>'+
    (s.daily.result||s.daily.running?'':'<button type="button" class="home-resume" data-k="daily" data-action="daily"><span>오늘의 판</span><small>모두 같은 패로 하루 한 판</small></button>')+
    (s.collects?'<div class="share-row" data-k="share"><label class="share"><input type="checkbox" data-setting="share"'+(s.share?' checked':'')+'><span>둔 판을 이름 없이 AI 학습에 보내기</span></label><button type="button" data-action="privacy">자세히</button></div>':'')+'</div></div>'+
    '<picture class="hero-art"><source media="(prefers-reduced-motion:reduce)" srcset="./art/hero-still.webp"><img src="./art/hero-move.webp" width="1280" height="960" alt="" fetchpriority="high"></picture></div></section>'+
    '<div class="home-more"><section class="mine" data-k="mine" aria-label="내 기록">'+dailyCard(s.daily)+ratingCard(s.rating)+'</section><section class="showcase" data-k="showcase"><header><h2>'+s.demo.total+'개를 한 방에 쏟아 내요</h2><p>꾸며 낸 장면이 아니에요. '+HELD.most+'개를 낼 수 있는데도 꾹 참더니, 바로 다음 차례에 '+s.demo.total+'개를 몽땅 털고 끝냈어요.</p></header>'+
    '<div class="showcase-stage" aria-hidden="true"><div class="home-table" data-area="board" id="homeTable"><div class="meld-grid">'+s.demo.board.map(m=>'<div class="meld">'+m.map(showTile).join('')+'</div>').join('')+roomFor(s.demo.coming)+'</div></div>'+
    '<div class="showcase-rack"><b>'+(held?'AI의 손패 '+held+'개':s.demo.total+'개, 한 방에 끝!')+'</b><div class="showcase-tiles" data-area="rack">'+s.demo.rack.map(showTile).join('')+'</div></div></div></section>'+
    '<section class="home-modes" data-k="modes">'+
    choice('start-watch',star('value-net')+star('exact-max'),'AI 대국 관전','괴물끼리 붙으면 어떻게 될까요?')+
    choice('start-local',number('red',1)+number('blue',2),'사람과 플레이','같은 기기 · 2인')+
    (s.games?choice('games',number('black',7)+number('yellow',8)+number('red',9),'지난 대국','AI의 리뷰 · 링크로 보내기'):'')+'</section>'+
    (rows.length?'<section class="strength" data-k="strength"><header><h2>'+(proven?'아직 적수를 못 찾았어요':'얼마나 강하냐고요?')+'</h2><p>'+boast(hardest)+(previous?' 바로 전 버전의 기록이고, 지금 버전은 다시 두는 중이에요.':'')+'</p></header><ul>'+hardest.slice(0,FOES).map(foe).join('')+'</ul>'+
      (rows.length>FOES?'<details data-k="more-foes"><summary><span>나머지 '+(rows.length-FOES)+'종도 보기</span><span>접기</span></summary><ul>'+hardest.slice(FOES).map(foe).join('')+'</ul></details>':'')+
      '<p class="strength-note">같은 패로 자리를 바꿔 두 번씩 둔 점수율이에요. 가운데 선이 50%예요. <a href="https://github.com/oyueo-mm/RummikubAI/blob/main/bench/external/README.md" target="_blank" rel="noopener noreferrer">자세히 보기</a></p></section>':'')+
    '<div class="home-foot" data-k="foot"><div class="home-links"><button type="button" data-action="help">'+ICONS.help+'규칙 보기</button><button type="button" data-action="share">'+ICONS.share+'공유하기</button><button type="button" data-action="privacy">'+ICONS.lock+'개인정보</button></div>'+
    '<nav class="home-guides" aria-label="읽을거리">'+GUIDES.map(([to,label])=>'<a href="'+SITE+to+'">'+label+'</a>').join('')+'</nav><p class="home-legal">공식 Rummikub 제품이나 권리자와 관계없는 비공식 프로젝트예요.</p></div></div></div>';
}
const showTile=t=>'<span class="tile '+t.color+'" data-k="'+t.id+'" data-tile="'+t.id+'">'+face(t)+'</span>';

/* ---------- daily deal and rating ---------- */
const LAID=['뽑음','1~3개','4~6개','7개 이상'];
const squares=r=>'<span class="squares" role="img" aria-label="차례마다 낸 타일 수">'+squaresOf(r).map(n=>'<i class="laid-'+n+'"></i>').join('')+'</span>';
const legend='<span class="legend" aria-hidden="true">'+LAID.map((name,n)=>'<span><i class="laid-'+n+'"></i>'+name+'</span>').join('')+'</span>';
function dailyCard({day,label,result:r,running,streak,hours}){
  const again=streak>1?'<em>'+streak+'일째 두는 중</em>':'';
  return '<article class="card" data-k="daily"><header><h2>오늘의 판</h2><small>'+day+'번 · '+label+'</small></header>'+
    (r?'<p class="card-main">'+escapeHTML(outcomeOf(r))+again+'</p>'+squares(r)+legend+'<p>다음 판은 약 '+hours+'시간 뒤에 열려요.</p><button type="button" class="button is-main" data-action="share-daily">'+ICONS.share+'결과 보내기</button>':
      '<p class="card-main">모두 같은 패로 겨뤄요'+again+'</p><p>하루 한 판, 상대는 '+levelOf(DAILY_AI)+' AI예요. 결과를 보내면 친구도 같은 패로 둘 수 있어요.</p><button type="button" class="button is-main" data-action="daily">'+(running?'이어서 두기':'오늘의 판 두기')+'</button>')+'</article>';
}
/** Where the player stands between the four levels, and the way there. */
const LOW=0,HIGH=2100,place=r=>Math.max(2,Math.min(98,100*(r-LOW)/(HIGH-LOW))).toFixed(1);
const signed=n=>(n>0?'+':n<0?'−':'')+Math.abs(n);
function ratingCard(rating){
  const log=rating.log.slice(-30).map(e=>e.r),now=Math.round(rating.r),test=levelOf(bestTest(rating)),change=log.length>1?now-log.at(-2):0;
  const lo=Math.min(...log)-20,hi=Math.max(...log)+20,line=log.map((r,i)=>(100*i/(log.length-1)).toFixed(1)+' '+(100-100*(r-lo)/(hi-lo)).toFixed(1)).join('L');
  const scale='<div class="scale" role="img" aria-label="'+LEVELS.map(l=>l.label+' '+LEVEL_RATINGS[l.id].toLocaleString('ko-KR')+'점').join(', ')+'"><i class="rail"></i>'+LEVELS.map(l=>'<span style="left:'+place(LEVEL_RATINGS[l.id])+'%">'+star(l.id)+'<small>'+LEVEL_RATINGS[l.id].toLocaleString('ko-KR')+'</small></span>').join('')+(rating.n?'<b style="left:'+place(now)+'%">나</b>':'')+'</div>';
  return '<article class="card" data-k="rating"><header><h2>실력 점수</h2>'+(rating.n?'<small>'+rating.n+'판</small>':'')+'</header>'+
    (rating.n?'<p class="card-main"><strong>'+now.toLocaleString('ko-KR')+'</strong>'+(change?'<em>'+signed(change)+'</em>':'')+'</p>':'<p class="card-main">나는 어느 AI쯤일까요?</p>')+scale+
    (log.length>2?'<svg class="trend" viewBox="0 0 100 100" preserveAspectRatio="none" role="img" aria-label="최근 '+log.length+'판의 점수 변화, '+log[0]+'점에서 '+now+'점"><path d="M'+line+'"/></svg>':'')+
    '<p>'+(!rating.n?'AI와 한 판을 끝내면 점수가 나와요.':isSettled(rating)?'최고 '+Math.max(...rating.log.map(e=>e.r)).toLocaleString('ko-KR')+'점 · 어려움 AI가 1,000점이에요.':'아직 어림이에요. '+test+' AI와 몇 판 두면 정확해져요.')+'</p></article>';
}
const versus=(mine,friend)=>{const d=compareResults(mine,friend);return d>0?'내가 앞섰어요!':d<0?'친구가 앞섰어요':'친구와 똑같아요';};
const duelRows=(mine,friend)=>'<div class="duel-rows">'+[['나',mine],['친구',friend]].filter(([,r])=>r).map(([who,r])=>'<div><b>'+who+'</b><span>'+escapeHTML(outcomeOf(r))+(r.h?' · 힌트 '+Number(r.h)+'번':'')+'</span></div>').join('')+'</div>';
/** Opened from a friend's link to a daily deal. */
export function duelView({day,label,friend,mine,running}){
  const body=duelRows(mine,friend)+(mine?(friend?'<p class="duel-end">'+versus(mine,friend)+'</p>':'')+squares(mine)+legend:'<p>'+label+'에 모두가 받은 패예요. 상대는 '+levelOf(DAILY_AI)+' AI이고, 한 번만 기록돼요.</p>');
  return dialog('오늘의 판 '+day+'번',body,mine?'<button type="button" class="button" data-action="close">닫기</button><button type="button" class="button is-main" data-action="share-daily">내 결과 보내기</button>':'<button type="button" class="button" data-action="close">나중에</button><button type="button" class="button is-main" data-action="duel-start">'+(running?'이어서 두기':'같은 패로 도전')+'</button>','shared');
}
/** What the game did to the rating, or why it did nothing. */
function gainLine(g){
  if(!g||g.why&&g.why!=='hint')return '';
  if(g.why)return '<p class="result-score"><span>힌트를 쓴 판은 실력 점수에 넣지 않아요.</span></p>';
  return '<p class="result-score"><span>실력 점수</span><b>'+g.to.toLocaleString('ko-KR')+'</b>'+(g.first?'':'<em>'+(g.to===g.from?'그대로':signed(g.to-g.from))+'</em>')+'</p>';
}
const dailyBlock=d=>d?.result?'<div class="result-daily"><b>오늘의 판 '+d.day+'번</b>'+(d.friend?duelRows(d.result,d.friend)+'<p class="duel-end">'+versus(d.result,d.friend)+'</p>':'')+squares(d.result)+legend+'<button type="button" class="button send-game" data-action="share-daily">'+ICONS.share+'결과 보내기</button></div>':'';
/** What is kept, what is sent and how to stop it. Keep it in step with ui/record.js, ui/collect.js and the README. */
export function privacyView({share,erasing}){
  return dialog('기록과 개인정보','<h3>이 기기에만 남는 것</h3><p>지난 대국 30판, 전적, 실력 점수, 오늘의 판 결과, 두던 판, 설정</p>'+
    '<h3>AI 학습에 보내는 것</h3><p>끝낸 판과 6턴 이상 두고 그만둔 판의 패, 둔 수, 걸린 시간, 상대, 둔 날짜와 시각, 오늘의 판 번호, 결과예요. 사람과 둔 판도 들어가요.</p>'+
    '<label class="toggle"><input type="checkbox" data-setting="share"'+(share?' checked':'')+'><span>둔 판을 이름 없이 AI 학습에 보내기</span></label>'+
    '<h3>모으지 않는 것</h3><p>이름, 연락처, 계정, 위치, 실력 점수. 광고와 방문 분석 도구도 쓰지 않아요.</p>'+
    '<h3>보관하는 곳</h3><p>구글 Firebase의 싱가포르 서버에 기한 없이 보관해요. 누구의 판인지 적혀 있지 않아서, 보낸 뒤에는 한 사람의 판만 골라 지울 수 없어요. 기록은 Vercel 서버가 규칙에 맞는지 확인한 뒤 옮겨 담아요. 접속할 때 IP 주소는 사이트를 띄우는 GitHub, 기록을 받고 AI를 계산하는 Vercel에 전달돼요.</p>'+
    '<h3>링크로 보낼 때</h3><p>판이나 결과가 링크 안에 들어 있어요. 링크를 받은 사람은 누구나 볼 수 있어요.</p>'+
    '<h3>매우 어려움 AI와 둘 때</h3><p>그 AI와 대국 리뷰는 서버에서 계산해요. 두는 쪽이 볼 수 있는 타일만 서울의 Vercel 서버로 보내고, 답을 준 뒤 저장하지 않아요. 하루 횟수를 세는 동안에만 IP 주소를 기억하고, 우리가 따로 보관하지 않아요.</p>'+
    '<p><a href="https://github.com/oyueo-mm/RummikubAI/issues" target="_blank" rel="noopener noreferrer">궁금한 점 남기기</a></p>',
    '<button type="button" class="button'+(erasing?' is-danger':'')+'" data-action="erase">'+(erasing?'정말 지우기':'기기의 기록 지우기')+'</button><button type="button" class="button is-main" data-action="close">확인</button>','help privacy');
}

/* ---------- review ---------- */
const badge=id=>{const g=gradeInfo(id);return g?'<i class="grade grade-'+id+'" title="'+g.label+'">'+g.mark+'</i>':'<i class="grade"></i>';};
/** The first player's predicted chance to win over the game; a press goes to that turn. */
function chanceGraph(reel,study,grades){
  const points=chancesOf(reel,study.entries),n=points.length-1,known=points.flatMap((y,x)=>y===null?[]:[[x,100-100*y]]);
  if(known.length<2)return '<div class="chances" data-k="chances" data-chances></div>';
  const line=known.map(([x,y])=>x+' '+y.toFixed(1)).join('L'),spots=momentsOf(reel,study.entries).filter(i=>points[i]!==null);
  return '<div class="chances" data-k="chances" data-chances role="img" aria-label="'+escapeHTML(recordNames(reel.record)[0])+'의 예상 승률 변화"><svg viewBox="0 0 '+n+' 100" preserveAspectRatio="none"><path class="under" d="M'+known[0][0]+' 100L'+line+'L'+known.at(-1)[0]+' 100Z"/><path class="half" d="M0 50H'+n+'"/><path class="line" d="M'+line+'"/></svg>'+
    spots.map(i=>'<i class="spot grade-'+grades[i-1]+'" style="left:'+100*i/n+'%;top:'+(100-100*points[i])+'%"></i>').join('')+'<i class="now" style="left:'+100*reel.cursor/n+'%"></i></div>';
}
function scoreTable(reel,study){
  const names=recordNames(reel.record);
  return '<table class="scores"><thead><tr><th><span class="sr">플레이어</span></th><th>정확도</th>'+GRADES.map(g=>'<th>'+badge(g.id)+'<span class="sr">'+g.label+'</span></th>').join('')+'</tr></thead><tbody>'+
    summaryOf(reel,study.entries).map((s,p)=>'<tr><th>'+escapeHTML(names[p])+'</th><td><b>'+(s.accuracy??'–')+'</b></td>'+s.counts.map(c=>'<td'+(c?'':' class="none"')+'>'+c+'</td>').join('')+'</tr>').join('')+'</tbody></table>';
}
/** What the strongest AI says: the whole game before the first and after the last turn, one turn in between. */
function coachView({watch:reel,study,better,summary},grades){
  const i=reel.cursor-1,entry=study.entries[i],grade=grades[i],moments=momentsOf(reel,study.entries),busy=study.done<study.total&&!study.failed,names=recordNames(reel.record);
  const next=moments.length?'<button type="button" class="button'+(summary?' is-main':'')+'" data-k="next" data-action="review-next">'+(summary?'아쉬운 수 보기 '+moments.length:'다음 아쉬운 수')+'</button>':'';
  let say,extra='',buttons='';
  if(summary){
    say=study.failed?'<b>판을 다 살펴보지 못했어요</b><p>이 화면을 다시 열면 이어서 살펴봐요.</p>':busy?'<b>한 수씩 살펴보는 중이에요</b><p>'+study.done+' / '+study.total+'턴</p>':
      '<b>'+(moments.length?'다시 볼 만한 수가 '+moments.length+'번 있었어요':'크게 아쉬운 수가 없었어요')+'</b><p>'+levelOf('value-net')+' AI가 그때 볼 수 있던 타일만으로 판단했어요.</p>';
    extra=(busy?'<progress max="'+study.total+'" value="'+study.done+'"></progress>':'')+scoreTable(reel,study);buttons=next;
  }else{
    const r=reel.records[i],who=r.turn+'턴 · '+names[r.player]+' · ',changed=entry&&entry.options>1&&grade!=='great'&&grade!=='best';
    say=!entry?'<b>'+escapeHTML(who)+ACTION(r)+'</b><p>'+(study.failed?'이 수는 살펴보지 못했어요.':'살펴보는 중이에요.')+'</p>':
      '<b>'+(grade?badge(grade):'')+escapeHTML(who+(grade?gradeInfo(grade).label:ACTION(r)))+'</b><p>'+commentOf(reel,study.entries,i)+(grade?' <span class="chance">예상 승률 '+(changed?Math.round(entry.value*100)+'% <span aria-label="에서">→</span> ':'')+'<b>'+Math.round(entry.mine*100)+'%</b></span>':'')+'</p>';
    buttons=(changed?'<button type="button" class="button'+(better?'':' is-main')+'" data-k="better" data-action="review-better" aria-pressed="'+better+'">'+(better?'실제로 둔 수 보기':'AI라면 둔 수 보기')+'</button>':'')+next;
  }
  return '<section class="coach'+(summary?' is-summary':'')+'" data-k="coach" aria-label="대국 리뷰"><div class="coach-say" data-k="say">'+star('value-net')+'<div role="status">'+say+'</div></div>'+extra+(buttons?'<div class="coach-buttons" data-k="buttons">'+buttons+'</div>':'')+chanceGraph(reel,study,grades)+'</section>';
}

/* ---------- spectate ---------- */
const ACTION=e=>e.action==='meld'?e.used+'개 냄':e.action==='draw'?'뽑음':'패스';
export function spectateView(s){
  const {watch,running,speed,reveal,finished,ended}=s,g=watch.game,last=watch.last,fresh=new Set(s.fresh||[...(last?.placed||[]),...(last?.drawn||[])]),review=watch.review,names=review?recordNames(watch.record):['AI 1','AI 2'],grades=review&&s.study?gradesOf(watch,s.study.entries):null;
  const starOf=p=>review?(watch.record.mode==='ai'&&p?watch.record.ai:null):watch.models[p];
  const tile=(t,hidden)=>'<span class="tile '+(hidden?'is-back':t.color)+(!hidden&&fresh.has(t.id)?' is-new':'')+'" data-k="'+t.id+'" data-tile="'+t.id+'"'+(hidden?'':' title="'+tileName(t)+'"')+'>'+(hidden?'':face(t))+'</span>';
  const seat=p=>'<section class="seat seat-'+p+(g.active===p&&!finished?' on-turn':'')+(finished&&g.winner===p?' is-winner':'')+'" aria-label="'+escapeHTML(names[p])+'"><header><span class="avatar'+(starOf(p)?' is-star':'')+'">'+(starOf(p)?star(starOf(p),finished&&g.winner===1-p?'beaten':''):p+1)+'</span>'+(review?'<b class="seat-name">'+escapeHTML(names[p])+'</b>':'<label class="model-select"><span class="sr">AI '+(p+1)+' 모델</span><select data-watch-model="'+p+'"'+off(running)+'>'+modelOptions(watch.models[p])+'</select></label>')+'<span class="count" aria-label="손패 '+g.racks[p].length+'개">'+g.racks[p].length+'</span>'+(last&&last.player===p?'<span class="said">'+ACTION(last)+'</span>':'')+(finished&&g.winner===p?'<span class="said is-win">승리</span>':'')+'</header><div class="seat-tiles" data-area="seat-'+p+'">'+g.racks[p].map(t=>tile(t,!reveal)).join('')+'</div></section>';
  const total=watch.records.length;
  return '<div class="spectate'+(review?' is-review':'')+(review&&s.summary?' at-summary':'')+'"><h1 class="sr">'+(review?'대국 리뷰':'AI 대국 관전')+'</h1><div class="arena-table">'+seat(1)+
    '<section class="watch-board" id="watchBoard" data-area="board" aria-label="테이블"><div class="meld-grid">'+g.board.map((m,i)=>'<div class="meld">'+m.map(t=>tile(t,false)).join('')+'</div>').join('')+roomFor(s.coming)+'</div><span class="bag" data-anchor="bag">더미 '+g.bag.length+'</span>'+(ended&&g.winner===null?'<span class="bag is-draw">'+(review&&watch.record.result==='quit'?'여기서 그만뒀어요':'무승부')+'</span>':'')+'</section>'+seat(0)+'</div>'+
    '<div class="transport"><div class="transport-buttons">'+
      iconButton('watch-replay','처음부터 다시 보기',ICONS.first)+
      iconButton('watch-back','이전 턴 (←)',ICONS.prev,off(running||watch.cursor===0))+
      '<button type="button" class="play-toggle" data-action="watch-toggle" title="'+(running?'일시정지':'재생')+' (Space)" aria-label="'+(running?'일시정지':ended&&!review?'새 대국 재생':'재생')+'">'+(running?ICONS.pause:ended&&!review?ICONS.shuffle:ICONS.play)+'</button>'+
      iconButton('watch-step','한 턴씩 (→)',ICONS.next,off(running||ended))+
      (review?iconButton('share-game','이 판 보내기',ICONS.share):iconButton('watch-new','새 대국',ICONS.shuffle))+'</div>'+
      '<label class="scrub"><span class="sr">턴 이동</span><input type="range" min="0" max="'+Math.max(1,total)+'" value="'+watch.cursor+'" data-watch-scrub'+off(!total)+'><output>'+watch.cursor+' / '+total+'턴</output></label>'+
      '<label class="speed"><span class="sr">속도</span><select data-watch-speed>'+[.5,1,2,4,8].map(v=>'<option value="'+v+'"'+(speed===v?' selected':'')+'>'+v+'×</option>').join('')+'</select></label>'+
      iconButton('watch-reveal',reveal?'손패 숨기기':'손패 보기',ICONS.eye,' aria-pressed="'+reveal+'"')+
      (review?'<button type="button" class="button rematch" data-action="rematch">같은 패로 두기</button>':'')+
    '</div>'+
    (grades?coachView(s,grades):'')+
    '<aside class="records" aria-label="대국 기록"><header><b>대국 기록</b><small>'+(review?timeLabel(watch.record.at):'시드 '+watch.seed)+'</small></header><ol>'+watch.records.map(e=>'<li data-k="r'+e.index+'"><button type="button" data-watch-seek="'+e.index+'"'+((review?e.index===watch.cursor:e===last)?' aria-current="true"':'')+' aria-label="'+e.turn+'턴으로 이동'+(grades?.[e.index-1]?', '+gradeInfo(grades[e.index-1]).label:'')+'"><span>'+e.turn+'</span><i class="seat-dot seat-dot-'+e.player+'">'+(e.player+1)+'</i><b>'+ACTION(e)+'</b>'+(grades?badge(grades[e.index-1]):'')+(Number.isFinite(e.value)?'<small title="이 모델이 스스로 예측한 승률">'+Math.round(e.value*100)+'%</small>':'')+'</button></li>').join('')+'</ol></aside></div>';
}

/* ---------- compare ---------- */
export function compareView(s){
  const {models,count,seed,experiment:x,busy,interval}=s,total=x?.done||0,share=v=>total?Math.round(v/total*100):0;
  const scoreA=total?(x.a+.5*x.draw)/total:0;
  const pick=(i,name)=>'<label>모델 '+name+'<select data-compare-model="'+i+'"'+off(busy)+'>'+modelOptions(models[i])+'</select></label>';
  const side=(i,name)=>'<div class="duelist">'+star(models[i],total&&!busy&&(i?scoreA>.5:scoreA<.5)?'beaten':'')+'<strong>'+modelInfo(models[i]).name+'</strong><small>'+modelInfo(models[i]).family+'</small><output>'+(total?(i?x.b:x.a)+'승':'–')+'</output></div>';
  return '<div class="compare"><header><h1>AI 성능 비교</h1><p>같은 패를 자리를 바꿔 두 번씩 둬요</p></header>'+
    '<div class="compare-form">'+pick(0,'A')+pick(1,'B')+'<label>대국 수<select data-compare-count'+off(busy)+'>'+(models.some(id=>NET_MODELS.has(id))?[20]:[20,40,100]).map(n=>'<option value="'+n+'"'+(count===n?' selected':'')+'>'+n+'판</option>').join('')+'</select></label><label>시드<input type="number" min="0" data-compare-seed value="'+seed+'"'+off(busy)+'></label>'+
    (busy?'<button type="button" class="button" data-k="stop" data-action="benchmark-stop">중지</button>':'<button type="button" class="button is-main" data-k="go" data-action="benchmark">비교 시작</button>')+'</div>'+
    '<section class="duel" aria-live="off"><div class="duel-sides">'+side(0,'A')+'<div class="duel-score"><b>'+(total?Math.round(scoreA*100)+'%':'–')+'</b><small>A 점수율</small></div>'+side(1,'B')+'</div>'+
    '<div class="meter" role="img" aria-label="A '+share(x?.a||0)+'%, 무승부 '+share(x?.draw||0)+'%, B '+share(x?.b||0)+'%"><i class="a" style="width:'+(total?100*x.a/total:0)+'%"></i><i class="draw" style="width:'+(total?100*x.draw/total:0)+'%"></i><i class="b" style="width:'+(total?100*x.b/total:0)+'%"></i></div>'+
    '<div class="outcomes" aria-hidden="true">'+Array.from({length:x?.total||count},(_,i)=>'<i class="'+(x?.outcomes[i]||'pending')+'"></i>').join('')+'</div>'+
    '<p class="duel-note" role="status">'+(total?total+' / '+x.total+'판'+(x.draw?' · 무승부 '+x.draw:'')+(x.capped?' · 턴 제한 '+x.capped+'판':'')+(interval?' · 95% 구간 '+Math.round(interval.lower*100)+'–'+Math.round(interval.upper*100)+'%':''):'결과가 여기에 표시돼요')+(interval&&interval.lower<=.5&&interval.upper>=.5&&!busy?'<br>이 표본으로는 우열을 가릴 수 없어요.':'')+'</p></section>'+
    '<section class="models"><h2>모델 '+PAGE_MODELS.length+'종</h2><ul>'+PAGE_MODELS.slice().reverse().map(m=>'<li>'+star(m.id)+'<b>'+m.name+(levelOf(m.id)?' <em>'+levelOf(m.id)+'</em>':'')+'</b><small>'+m.family+'</small><span>'+m.description+'</span></li>').join('')+'</ul><p>결과는 이 프로젝트의 규칙과 구현에만 해당해요. 모델마다 한 수에 쓰는 계산 시간이 달라요.</p></section></div>';
}

/* ---------- dialogs ---------- */
const dialog=(title,body,footer,extra='')=>'<div class="backdrop" data-k="dialog-'+extra+'" data-action="close"><section class="dialog '+extra+'" role="dialog" aria-modal="true" aria-labelledby="dialog-title"><header><h2 id="dialog-title">'+title+'</h2>'+iconButton('close','닫기',ICONS.close)+'</header><div class="dialog-body">'+body+'</div><footer>'+footer+'</footer></section></div>';
/** The AI server did not answer: try again, or go on with an AI that runs on this device. A daily deal stays with its AI. */
export function serverView({code,daily}){
  const spent=code==='too-many',resting=code==='resting',broken=code==='failed';
  return dialog(spent?'오늘은 여기까지 둘 수 있어요':resting?'AI 서버가 쉬고 있어요':broken?'AI가 두지 못했어요':'AI 서버에 연결하지 못했어요','<p>'+(spent?'매우 어려움 AI와 둘 수 있는 하루 횟수를 다 썼어요. 내일 오전 9시에 다시 이어 둘 수 있어요.':resting?'무료 서버가 쓸 수 있는 계산량을 다 썼어요. 두던 판은 그대로 있으니 내일 오전 9시가 지나면 다시 시도해 주세요.':broken?'두던 판은 그대로 있어요. 다시 시도해 주세요.':'두던 판은 그대로 있어요. 인터넷 연결을 확인하고 다시 시도해 주세요.')+'</p>'+(daily?'':'<p>어려움 AI로 이어 두면 이 판은 전적과 실력 점수에 넣지 않아요.</p>'),
    (daily?'':'<button type="button" class="button" data-action="server-swap">어려움 AI로 이어 하기</button>')+'<button type="button" class="button is-main" data-action="server-retry">다시 시도</button>','server');
}
const ending=daily=>daily?'지금 두던 오늘의 판은 그만둔 것으로 남고, 다시 둘 수 없어요.':'지금 두던 판은 끝나요.';
export function newGameView(s){
  const option=(m,label,about)=>'<button type="button" data-mode="'+m.id+'" aria-pressed="'+(s.mode===m.id)+'">'+star(m.id)+'<b>'+(label||m.name)+'</b><small>'+(about||m.description)+'</small></button>';
  const others=PAGE_MODELS.filter(m=>!levelOf(m.id));
  const body=s.gameMode==='ai'?'<div class="options">'+LEVELS.map(level=>option(modelInfo(level.id),level.label,level.about)).join('')+'</div><details'+(levelOf(s.mode)?'':' open')+'><summary>다른 연구 모델 '+others.length+'종</summary><div class="options">'+others.map(m=>option(m)).join('')+'</div></details>':'<p>한 기기를 주고받으며 번갈아 둬요.</p>';
  return dialog('새 게임',(s.inProgress?'<p>'+ending(s.daily)+'</p>':'')+body,'<button type="button" class="button" data-action="close">취소</button><button type="button" class="button is-main" data-action="restart">시작</button>','new-game');
}
export function helpView(s){
  const row=(...tiles)=>'<span class="meld" aria-hidden="true">'+tiles.map(([color,value])=>'<span class="tile '+color+'">'+face({color,value})+'</span>').join('')+'</span>',same=(color,...values)=>values.map(v=>[color,v]);
  const rule=(title,text,...melds)=>'<li><div class="rule-tiles">'+melds.join('')+'</div><div><b>'+title+'</b><p>'+text+'</p></div></li>';
  const body='<p class="goal">손패를 먼저 다 내면 이겨요.</p><ol class="rules">'+
    rule('이어진 숫자','같은 색으로 3개 이상',row(...same('red',4,5,6)))+
    rule('같은 숫자','서로 다른 색으로 3개나 4개',row(['red',9],['blue',9],['black',9]))+
    rule('처음에는 30점','숫자를 더해 30점 이상을 손패로만 내요',row(...same('blue',9,10,11)))+
    rule('그다음부터','테이블 조합에 붙이거나 다시 짜도 돼요',row(...same('yellow',5,6,7))+'<i>+</i>'+row(['yellow',8]))+
    rule('조커','어떤 타일이든 대신해요. 손에 남으면 벌점 30점',row(['black',2],['joker',0],['black',4]))+
    '</ol><p class="goal">낼 것이 없으면 하나 뽑고 차례를 넘겨요.</p>'+
  '<h3>조작</h3><ul><li>타일을 끌어서 놓거나, 눌러서 고른 뒤 놓을 곳을 눌러요.</li><li>길게 누르면 오른쪽으로 이어진 타일까지 함께 잡혀요.</li><li>AI가 두는 동안 화면을 누르면 바로 넘어가요.</li><li>두 손가락으로 테이블을 확대해요.<span class="pc"> PC에서는 Ctrl+휠을 써요.</span></li></ul>'+
  '<p class="keys"><kbd>D</kbd> 뽑기 <kbd>Enter</kbd> 완료 <kbd>Ctrl</kbd>+<kbd>Z</kbd> 되돌리기 <kbd>Esc</kbd> 선택 해제</p>'+
  '<label class="toggle"><input type="checkbox" data-setting="marks"'+(s.marks?' checked':'')+'><span>색을 구분하는 도형 함께 표시</span></label>';
  return dialog('규칙과 조작',body,'<a class="button" href="https://github.com/oyueo-mm/RummikubAI" target="_blank" rel="noopener noreferrer">GitHub</a><button type="button" class="button is-main" data-action="close">확인</button>','help');
}
export function resultView(s){
  const {game,local,record}=s,won=game.winner===0,title=game.winner===null?'무승부':local?'플레이어 '+(game.winner+1)+' 승리':won?'승리했어요!':'AI가 이겼어요';
  const left=game.racks[0].length,near=!local&&game.winner===1&&left<=5?'<p>'+left+'개만 더 냈으면 이겼어요.</p>':'';
  const row=p=>'<div class="result-row'+(game.winner===p?' is-winner':'')+'"><b>'+(local?'플레이어 '+(p+1):p?opponentName(s.mode):'나')+'</b><small>남은 점수 '+rackPenalty(game.racks[p])+'</small><div class="result-tiles">'+(game.racks[p].map(t=>'<span class="tile '+t.color+'">'+face(t)+'</span>').join('')||'<em>모두 냈어요</em>')+'</div></div>';
  return dialog(title,(local?'':'<div class="result-face'+(won?' is-won':'')+'">'+star(s.mode,won?'beaten':'')+'</div>')+near+dailyBlock(s.daily)+gainLine(s.gain)+row(0)+row(1)+(s.summary?'<p class="result-facts"><span>'+s.summary.turns+'턴</span><span>한 번에 가장 많이 낸 타일 '+(local?'1번 ':'나 ')+s.summary.most[0]+'개, '+(local?'2번 ':'AI ')+s.summary.most[1]+'개</span></p>':'')+(record?'<p>'+opponentName(s.mode)+' 상대 전적 '+record.w+'승 '+record.l+'패'+(record.d?' '+record.d+'무':'')+'</p><h3>다음 상대</h3>'+levelPicker(s.choice):'')+(s.rival?'<p class="result-facts"><span>같은 패의 지난 판: '+escapeHTML(s.rival)+'</span></p>':'')+(s.reviewable&&!s.daily?.result?'<button type="button" class="button send-game" data-action="share-game">'+ICONS.share+(!s.local&&game.winner===0?'친구에게 자랑하기':'이 판 보내기')+'</button>':''),(s.reviewable?'<button type="button" class="button" data-action="review">대국 리뷰</button>':'')+'<button type="button" class="button is-main" data-action="restart">다시 플레이</button>','result');
}
export function gamesView(s){
  const row=(r,i)=>'<li data-k="'+escapeHTML(r.id)+'"><button type="button" data-game="'+i+'"><b>'+escapeHTML(recordOutcome(r))+'</b><span>'+escapeHTML(r.mode==='ai'?recordNames(r)[1]:'사람과 플레이')+'</span><small>'+(r.daily?'오늘의 판 '+Number(r.daily)+'번 · ':'')+timeLabel(r.at)+' · '+r.turns.length+'턴</small></button></li>';
  return dialog('지난 대국','<ol class="games">'+s.games.map(row).join('')+'</ol>','<label class="button">기보 파일 열기<input type="file" class="sr" accept=".json,application/json" data-record-file></label><button type="button" class="button is-main" data-action="close">닫기</button>','games-list');
}
/** Send the site, or one whole game, to someone. The system's own sheet is only offered on phones. */
export function shareView({url,record,text,native,challenge,copied}){
  return dialog(record?'이 판 보내기':text?'결과 보내기':'친구에게 보내기',(text?'<p>패는 보이지 않아요. 친구는 링크를 눌러 같은 패로 둘 수 있어요.</p>':record?'<p>링크를 열면 이 판을 다시 보거나 같은 패로 둘 수 있어요.</p>':(QR[url]?QR[url]+'<p class="qr-note">휴대폰 카메라로 비추면 바로 열려요.</p>':'')+'<label class="toggle"><input type="checkbox" data-setting="challenge"'+(challenge?' checked':'')+'><span>'+levelOf('value-net')+' 도전으로 바로 열기</span></label>')+
    (text?'<textarea class="link" readonly rows="'+(text.split('\n').length+2)+'" aria-label="보낼 글">'+escapeHTML(text+'\n'+url)+'</textarea>':'<input class="link" readonly value="'+escapeHTML(url)+'" aria-label="보낼 링크">')+(record?'<button type="button" class="text-button" data-action="record-save">기보 파일로 저장</button>':''),
    (native?'<button type="button" class="button" data-action="send-link">보내기</button>':'')+'<button type="button" class="button is-main" data-action="copy-link">'+(copied?'복사했어요':text?'복사':'링크 복사')+'</button>','share-link');
}
/** What a person sees first after opening the link of a game: playing the deal yourself is more fun before watching it. */
export function sharedView({record}){
  const [me,other]=recordNames(record),end=record.result==='quit'?'중간에 그만둔 판이에요':record.result==='draw'?'무승부로 끝났어요':(record.result?other:me)+' 승리';
  return dialog('친구가 보낸 판','<div class="shared-game"><b>'+escapeHTML(me)+' 대 '+escapeHTML(other)+'</b><span>'+escapeHTML(end)+' · '+record.turns.length+'턴</span></div>',
    '<button type="button" class="button" data-action="rematch">같은 패로 두기</button><button type="button" class="button is-main" data-action="watch-shared">다시 보기</button>','shared');
}
export const rematchView=({title,daily})=>dialog(title,'<p>'+ending(daily)+'</p>','<button type="button" class="button" data-action="close">취소</button><button type="button" class="button is-main" data-action="rematch-start">시작</button>','rematch-dialog');
/** Landing page of the challenge link: one press starts the strongest level. */
export const challengeView=({tally,hand})=>'<div class="handoff challenge" data-k="challenge" role="dialog" aria-modal="true" aria-labelledby="challenge-title"><div class="challenge-art" aria-hidden="true">'+star('value-net')+'<div class="challenge-tiles">'+hand.map(showTile).join('')+'</div></div><h2 id="challenge-title"><em>'+levelOf('value-net')+'</em> 깰 수 있어요?</h2><p>'+(tally||'160만 판 넘게 두며 자란 '+NAME+' 괴물이에요')+'</p><button type="button" data-action="accept" class="button is-main">도전하기</button><div><button type="button" data-action="help" class="handoff-exit">규칙 보기</button><button type="button" data-action="close" class="handoff-exit">다른 난이도</button></div></div>';
export const handoffView=({player:p,said})=>'<div class="handoff" data-k="handoff" role="dialog" aria-modal="true" aria-label="다음 플레이어 차례"><span class="avatar">'+(p+1)+'</span><h2>플레이어 '+(p+1)+' 차례</h2>'+(said?'<p>플레이어 '+(2-p)+' · '+escapeHTML(said)+'</p>':'')+'<button type="button" data-action="ready" class="button is-main">패 보기</button><button type="button" data-action="home" class="handoff-exit">홈으로</button></div>';
export const toastView=s=>'<div class="toast'+(s.error?' is-error':'')+'" data-k="toast" role="status"><span>'+escapeHTML(s.text)+'</span>'+(s.action?'<button type="button" data-action="'+s.action.id+'">'+s.action.label+'</button>':'')+'</div>';

export function shellView(s,main,overlay,toast){
  const item=(id,long,short)=>'<button type="button" data-k="'+id+'" data-tab="'+id+'"'+(s.tab===id||id==='play'&&s.tab==='review'?' class="active" aria-current="page"':'')+'><span class="nav-long">'+long+'</span><span class="nav-short">'+short+'</span></button>';
  return '<div class="app-shell"'+(overlay?' inert':'')+'><header class="topbar"><button type="button" class="wordmark" data-action="home" aria-label="RummikubAI 홈"><i>'+star('value-net')+'</i><span>Rummikub<em>AI</em></span></button><nav aria-label="메뉴">'+item('home','홈','홈')+(s.hasStarted?item('play','플레이','플레이'):'')+item('spectate','AI 대국 관전','관전')+item('compare','AI 비교','비교')+'</nav><div class="header-tools">'+
    (s.tab==='play'&&s.hasStarted?iconButton('settings','새 게임',ICONS.plus,' data-k="new"'):'')+
    '<button type="button" class="icon-button" data-k="sound" data-action="sound" title="'+(s.sound?'효과음 끄기':'효과음 켜기')+'" aria-label="효과음" aria-pressed="'+s.sound+'">'+(s.sound?ICONS.soundOn:ICONS.soundOff)+'</button>'+
    iconButton('help','도움말',ICONS.help,' data-k="help"')+'</div></header><main data-k="main-'+s.tab+'" class="main-'+s.tab+'">'+main+'</main></div>'+overlay+toast;
}
