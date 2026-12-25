/** Real-browser checks of the page. Usage: [SITE=built-directory] [BROWSER=chromium|firefox|webkit] node e2e/ui.mjs [name filter] */
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {buildTiles,createGame,playerObservation,takeAiTurn,validateMeld} from '../engine.js';
import {CORE_MODELS,corePlan} from '../research/rummi-core.js';
import {closeRecord,dealOf,recordTurn,replayRecord,startRecord} from '../ui/record.js';
import {encodeGame} from '../ui/share.js';
import {dailyGame,dayStart} from '../ui/daily.js';
import {createHandler} from '../server/handler.js';
import {useWeights} from '../server/weights.mjs';
await useWeights();
const engine=process.env.BROWSER||'chromium',launcher=createRequire(import.meta.url)('playwright')[engine];

const site=path.resolve(process.env.SITE||path.resolve(import.meta.dirname,'..')),types={'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml','.png':'image/png','.webmanifest':'application/manifest+json'};
/** The AI server runs here too: the page's copy of research/remote.js gets this address. */
const answer=createHandler({origins:['page'],log:{error(){}}});
async function askAI(req,res){
  const parts=[];for await(const part of req)parts.push(part);
  const reply=await answer(new Request('http://x/',{method:'POST',body:Buffer.concat(parts),headers:{origin:'page'}}));
  res.writeHead(reply.status,{'content-type':'application/json'}).end(await reply.text());
}
const server=http.createServer((req,res)=>{
  if(req.url==='/ai')return void askAI(req,res);
  const file=path.join(site,decodeURIComponent(new URL(req.url,'http://x').pathname).replace(/\/$/,'/index.html'));
  if(!file.startsWith(site+path.sep)||!fs.existsSync(file)){res.writeHead(404).end();return;}
  if(file.endsWith(path.join('research','remote.js'))){res.writeHead(200,{'content-type':'text/javascript'}).end(fs.readFileSync(file,'utf8').replace(/SERVER='[^']*'/,"SERVER='"+url+"ai'"));return;}
  res.writeHead(200,{'content-type':types[path.extname(file)]||'application/octet-stream'});fs.createReadStream(file).pipe(res);
});
await new Promise(ok=>server.listen(0,'127.0.0.1',ok));
const url='http://127.0.0.1:'+server.address().port+'/';
const DESKTOP={viewport:{width:1366,height:768}},PHONE={viewport:{width:390,height:844},hasTouch:true,...(engine==='firefox'?{}:{isMobile:true})};

/* ---------- fixtures ---------- */
const tiles=buildTiles(),pickTile=(color,value,copy=0)=>tiles.filter(t=>t.color===color&&t.value===value)[copy];
const run=(color,from,to,copy=0)=>Array.from({length:to-from+1},(_,i)=>pickTile(color,from+i,copy));
/** A legal saved game with the given hands and table; everything else stays in the bag. */
function saved({hand,other,board=[],opened=[true,true],mode='value-net',gameMode='ai'}){
  const used=new Set([...hand,...(other||[]),...board.flat()].map(t=>t.id)),rest=tiles.filter(t=>!used.has(t.id));
  const second=other||rest.splice(0,10);
  return{version:1,gameMode,mode,game:{seed:1,bag:rest,racks:[hand,second],board,opened,active:0,turn:9,passes:0,finished:false,winner:null,history:[],log:[]}};
}
const start=async(context,state,options={})=>{
  const page=await context.newPage();
  if(state)await page.addInitScript(s=>{if(!sessionStorage.getItem('seeded')){sessionStorage.setItem('seeded','1');localStorage.setItem('rummikubai-save',JSON.stringify(s));}},state);
  await page.goto(url+(options.hash||(state?'#play':'')));await page.waitForSelector('.app-shell');
  return page;
};
const ids=(page,selector)=>page.$$eval(selector+' [data-tile]',els=>els.map(e=>e.dataset.tile));
const myTurn=page=>page.waitForSelector('.my-turn');
const still=page=>page.waitForFunction(()=>!document.querySelector('.motion-layer')?.childElementCount&&!document.getAnimations().some(a=>a.effect.getTiming().iterations!==Infinity));
/** Firefox can deliver a click a moment after the press was sent, so the turn number is awaited, not read once. */
const turnShown=(page,n)=>page.waitForFunction(n=>document.querySelector('.scrub output').textContent.startsWith(n+' /'),n);
const save=page=>page.evaluate(()=>JSON.parse(localStorage.getItem('rummikubai-save')));
const centre=async(page,selector)=>{const b=await page.locator(selector).boundingBox();return[b.x+b.width/2,b.y+b.height/2];};
const drag=async(page,from,to)=>{await page.mouse.move(...from);await page.mouse.down();await page.mouse.move(from[0]+12,from[1]-12);await page.mouse.move(...to,{steps:4});await page.mouse.up();};
const tile=t=>'[data-tile="'+t.id+'"]';

/* ---------- checks ---------- */
const checks={
  async 'tap, undo, redo and commit an opening of 30 points'(browser){
    const page=await start(await browser.newContext(DESKTOP),saved({hand:[...run('red',9,11),...run('blue',1,4)],opened:[false,false]}));
    await myTurn(page);await page.evaluate(()=>{window.kept=[document.querySelector('.app-shell'),document.querySelector('#boardViewport'),document.querySelector('.rack')];});
    for(const t of run('red',9,11))await page.click(tile(t));
    assert.equal(await page.locator('.is-selected').count(),3);
    await page.click('[data-action="newmeld"]');
    assert.deepEqual(await ids(page,'#boardViewport'),run('red',9,11).map(t=>t.id));
    assert.match(await page.locator('.commit small').innerText(),/30\/30/);
    await page.keyboard.press('Control+z');assert.equal((await ids(page,'#boardViewport')).length,0);
    await page.keyboard.press('Control+y');assert.equal((await ids(page,'#boardViewport')).length,3);
    assert.ok(await page.evaluate(()=>window.kept.every(el=>el.isConnected)),'the page must be patched, never rebuilt');
    await page.click('[data-action="commit"]');await page.waitForFunction(()=>JSON.parse(localStorage.getItem('rummikubai-save')).game.turn===11);
    assert.equal((await save(page)).game.opened[0],true);
  },
  async 'an opening below 30 points is refused with a reason'(browser){
    const page=await start(await browser.newContext(DESKTOP),saved({hand:[...run('blue',1,4),...run('red',9,10)],board:[run('black',4,6)],opened:[false,true]}));
    await myTurn(page);for(const t of run('blue',1,3))await page.click(tile(t));await page.click('[data-action="newmeld"]');
    await page.locator('[data-action="commit"]').dispatchEvent('click');assert.match(await page.locator('.toast').innerText(),/30점/);
    await page.locator(tile(pickTile('black',5))).dispatchEvent('click');assert.equal(await page.locator('.is-selected').count(),0,'table tiles stay locked before the opening');
    assert.equal((await save(page)).game.turn,9);
  },
  async 'drag to the table, onto a meld and within the rack'(browser){
    const hand=[pickTile('red',7),pickTile('blue',2),pickTile('black',9),pickTile('yellow',5),...run('blue',10,12)];
    const page=await start(await browser.newContext(DESKTOP),saved({hand,board:[run('red',4,6),run('black',1,3)]}));
    await myTurn(page);const box=await page.locator('#boardViewport').boundingBox();
    await drag(page,await centre(page,tile(hand[0])),await centre(page,tile(pickTile('red',6))));
    assert.equal(await page.locator('.meld:has('+tile(hand[0])+') [data-tile]').count(),4);await still(page);
    await drag(page,await centre(page,tile(hand[1])),[box.x+box.width-60,box.y+box.height-30]);
    assert.equal(await page.locator('.meld.invalid').count(),1);await still(page);
    const target=await page.locator(tile(hand[2])).boundingBox();
    await drag(page,await centre(page,tile(hand[6])),[target.x+4,target.y+target.height/2]);
    assert.equal((await ids(page,'.rack'))[0],hand[6].id);await still(page);
    await page.mouse.move(...await centre(page,tile(hand[4])));await page.mouse.down();await page.waitForSelector('.drag-ghost');
    assert.equal(await page.locator('.drag-ghost .tile').count(),2,'holding collects the tiles that follow in sequence');await page.mouse.up();
    assert.equal(await page.locator('.drag-ghost').count(),0);
  },
  async 'a meld lies where the player put it, through undo, the turn of the AI and a reload'(browser){
    const hand=[...run('red',1,3),...run('blue',1,3),pickTile('black',13)],page=await start(await browser.newContext({...DESKTOP,reducedMotion:'reduce'}),saved({hand,other:[pickTile('red',12),pickTile('blue',9)],board:[run('yellow',4,8)]}));
    await myTurn(page);const box=await page.locator('#boardViewport').boundingBox(),place=t=>centre(page,tile(t)),near=(a,b,by=40)=>assert.ok(Math.hypot(a[0]-b[0],a[1]-b[1])<by,a+' is not near '+b);
    for(const t of run('red',1,3))await page.click(tile(t));
    const corner=[box.x+box.width-190,box.y+box.height-50];await page.mouse.click(...corner);const red=await place(run('red',1,3)[1]);near(red,corner);
    const other=[box.x+120,box.y+60];for(const t of run('blue',1,3))await page.click(tile(t));await page.mouse.click(...other);const blue=await place(run('blue',1,3)[1]);near(blue,other);assert.deepEqual(await place(run('red',1,3)[1]),red);
    // a whole meld can be put elsewhere, which is not a move of its own
    const whole=run('yellow',4,8),first=await place(whole[0]);for(const t of whole)await page.click(tile(t));await drag(page,first,[first[0],box.y+box.height-50]);const yellow=await place(whole[0]);assert.ok(yellow[1]>first[1]+60);
    await page.keyboard.press('Control+z');near(await place(whole[0]),first,2);await page.keyboard.press('Control+y');near(await place(whole[0]),yellow,2);
    await page.click('[data-action="commit"]');await page.waitForFunction(()=>JSON.parse(localStorage.getItem('rummikubai-save'))?.game.turn===11);await myTurn(page);
    const lying=async()=>[await place(run('red',1,3)[1]),await place(run('blue',1,3)[1]),await place(whole[0])];
    assert.deepEqual(await lying(),[red,blue,yellow]);await page.reload();await myTurn(page);assert.deepEqual(await lying(),[red,blue,yellow]);
    const boxes=await page.$$eval('#boardViewport .meld',els=>els.map(e=>e.getBoundingClientRect().toJSON()));for(const a of boxes)for(const b of boxes)assert.ok(a===b||a.right<b.left||b.right<a.left||a.bottom<b.top||b.bottom<a.top);
  },
  async 'drawn tile lands at the end and the AI answers with motion'(browser){
    const page=await start(await browser.newContext(DESKTOP));await page.click('[data-action="start-ai"]');await myTurn(page);
    await page.click('[data-sort="number"]');const before=await ids(page,'.rack');
    await page.click('[data-action="draw"]');await page.waitForSelector('.motion-layer .is-flying');
    const after=await ids(page,'.rack');assert.equal(after.length,15);assert.deepEqual(after.slice(0,14),before);
    await myTurn(page);assert.ok(await page.locator('.said').innerText());assert.deepEqual(await ids(page,'.rack'),after);
    await still(page);assert.equal(await page.locator('.rack .is-back').count(),0);
  },
  async 'AI tiles travel one by one at a natural size and a draw leaves the table alone'(browser){
    const board=[run('red',4,6),run('black',1,4),run('yellow',7,11)],hand=run('red',1,3);
    const film=async other=>{
      const state=saved({hand,other,board,mode:'exact-max'});state.game.active=1;
      const page=await start(await browser.newContext(DESKTOP),state);
      const still=await page.$$eval('#boardViewport [data-tile]',els=>els.map(e=>Math.round(e.getBoundingClientRect().left)+','+Math.round(e.getBoundingClientRect().top)));
      await page.waitForFunction(()=>{if(!document.querySelector('.motion-layer .is-flying'))return false;window.film=document.getAnimations();window.film.forEach(a=>a.pause());return true;},null,{polling:'raf'});
      const frames=await page.evaluate(()=>{const ends=window.film.map(a=>a.effect.getComputedTiming().endTime),end=Math.max(...ends),out=[];for(let i=0;i<=40;i++){window.film.forEach((a,k)=>{a.currentTime=Math.min(end*i/40,ends[k]-.01);});out.push([...document.querySelectorAll('.motion-layer .is-flying')].filter(e=>Number(getComputedStyle(e).opacity)>.5).map(e=>{const r=e.getBoundingClientRect();return{w:r.width,x:r.left+r.width/2,y:r.top+r.height/2};}));}return out;});
      const now=await page.$$eval('#boardViewport [data-tile]',els=>els.map(e=>Math.round(e.getBoundingClientRect().left)+','+Math.round(e.getBoundingClientRect().top)));
      return{frames,still,now,size:await page.locator('#boardViewport [data-tile]').first().evaluate(e=>e.offsetWidth)};
    };
    const played=await film([...run('blue',5,8),pickTile('black',13)]);
    assert.ok(played.frames.flat().length>20);
    assert.ok(played.frames.flat().every(t=>t.w<=played.size*1.2),'a travelling tile is never much larger than a table tile');
    assert.ok(played.frames.every(tiles=>tiles.every((a,i)=>tiles.every((b,k)=>i===k||Math.hypot(a.x-b.x,a.y-b.y)>8))),'tiles do not travel as one stack');
    const drew=await film([pickTile('yellow',1),pickTile('blue',12)]);
    assert.deepEqual(drew.now,drew.still,'the table must not move when the AI only draws');
  },
  async 'the AI lays its melds one after another and a press skips to the end'(browser){
    const other=[...run('blue',5,7),...run('yellow',9,11),pickTile('red',4),pickTile('black',13)],state=saved({hand:run('red',1,3,1),other,board:[run('red',1,3)],mode:'exact-max'});state.game.active=1;
    const page=await start(await browser.newContext(DESKTOP),state),count=()=>page.locator('#boardViewport [data-tile]').count();
    const seen=new Set([await count()]),began=Date.now();
    // Both numbers come from one call: a meld may land between two.
    const both=()=>page.evaluate(()=>[document.querySelectorAll('#boardViewport [data-tile]').length,Number(document.querySelector('.count').textContent)]);
    while(!await page.locator('.my-turn').count()){const [table,hand]=await both();seen.add(table);assert.equal(table+hand,11);await page.waitForTimeout(30);}
    assert.ok(Date.now()-began>700,'the AI takes a moment to think');assert.deepEqual([...seen,await count()].filter((n,i,a)=>a.indexOf(n)===i).length,4,[...seen].join());assert.equal(await count(),10);
    const quick=await start(await browser.newContext(DESKTOP),state);await quick.waitForTimeout(200);const from=Date.now();await quick.click('#boardViewport',{position:{x:20,y:20}});await myTurn(quick);
    assert.ok(Date.now()-from<400);assert.equal(await quick.locator('#boardViewport [data-tile]').count(),10);assert.equal(await quick.locator('.is-selected').count(),0);
  },
  async 'a turn of many melds stays readable: what lies on the table does not move, and it can be skipped'(browser){
    const other=[...run('red',1,3),...run('blue',1,3),...run('yellow',1,3),...run('black',1,3),...run('red',5,7),...run('blue',5,7),...run('yellow',5,7),...run('black',5,7)],state=saved({hand:run('red',9,12),other,board:[run('black',9,12)],mode:'exact-max'});state.game.active=1;
    const page=await start(await browser.newContext(DESKTOP),state),mark=tile(pickTile('black',9)),count=()=>page.locator('#boardViewport [data-tile]').count();
    await page.waitForFunction(()=>document.querySelectorAll('#boardViewport [data-tile]').length>4);
    // Layout places, which a running slide does not change. The skip button is there while more than four melds are to come, so no time is spent waiting here.
    const place=()=>page.locator('#boardViewport '+mark).evaluate(e=>{const m=e.closest('.meld');return [m.offsetLeft+e.offsetLeft,m.offsetTop,e.offsetWidth].join();}),first=await place(),from=await count(),began=Date.now();
    await page.waitForFunction(n=>document.querySelectorAll('#boardViewport [data-tile]').length>=n+6,from);assert.ok(Date.now()-began>900,'two more melds take a second or longer');assert.equal(await place(),first);
    await page.click('[data-action="skip"]');await page.waitForSelector('.is-over,.my-turn',{timeout:1000});assert.equal(await count(),28);
  },
  async 'a whole game can be played to its result, tiles conserved every turn'(browser){
    const context=await browser.newContext({...DESKTOP,reducedMotion:'reduce'}),page=await start(context);
    await page.click('[data-mode="greedy"]');await page.click('[data-action="start-ai"]');
    let turns=0;
    for(;turns<130;turns++){
      await page.waitForSelector('.my-turn,.dialog.result');if(await page.locator('.dialog.result').count())break;
      const state=(await save(page))?.game;if(!state)break;
      const all=[...state.bag,...state.racks.flat(),...state.board.flat()].map(t=>t.id);assert.equal(new Set(all).size,106);assert.equal(all.length,106);assert.ok(state.board.every(m=>validateMeld(m).valid));
      // The strongest plan of the solver, laid by hand: table tiles are picked before hand tiles, because a tap on a meld with hand tiles picked adds to it.
      const plan=corePlan(playerObservation(state,0),CORE_MODELS['exact-max']).plan,key=meld=>meld.map(t=>t.id).sort().join(),kept=new Set(state.board.map(key)),held=new Set(state.racks[0].map(t=>t.id));
      if(plan?.used)for(const meld of plan.board.filter(m=>!kept.has(key(m)))){for(const t of [...meld].sort((a,b)=>held.has(a.id)-held.has(b.id)))await page.click(tile(t));await page.click('[data-action="newmeld"]');}
      await page.click('[data-action="'+(plan?.used?'commit':'draw')+'"]');
      await page.evaluate(()=>new Promise(done=>{const press=()=>{if(document.querySelector('.my-turn,.dialog.result,.is-over'))return done();document.querySelector('#boardViewport').dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}));setTimeout(press,40);};press();}));
    }
    await page.waitForSelector('.dialog.result');assert.ok(turns>4);
    assert.equal(await page.evaluate(()=>localStorage.getItem('rummikubai-save')),null);
    const [record]=await page.evaluate(()=>JSON.parse(localStorage.getItem('rummikubai-games'))),reel=replayRecord(record);
    assert.equal(record.ai,'greedy');assert.equal(reel.frames.at(-1).finished,true);assert.ok(record.turns.some(t=>t.p===0&&t.a==='m'&&t.ms>=0));
    assert.match(await page.locator('.result-facts').innerText(),new RegExp('^'+record.turns.length+'턴'));
    await page.click('.dialog [data-mode="strategic-plus"]');assert.equal(await page.locator('.dialog [data-mode="strategic-plus"]').getAttribute('aria-pressed'),'true');
    await page.click('.dialog [data-action="review"]');await page.waitForSelector('.seat-name');
    assert.equal(await page.locator('.seat-0 .seat-name').innerText(),'나');assert.equal(await page.locator('.records li').count(),record.turns.length);
    await page.waitForFunction(()=>document.querySelector('.coach')&&!document.querySelector('.coach progress'),null,{timeout:20000});await turnShown(page,0);assert.equal(await page.locator('.scores tbody tr').count(),2);
    await page.click('.play-toggle');await page.waitForFunction(()=>!document.querySelector('.scrub output').textContent.startsWith('0 '));
    if(await page.locator('.play-toggle[aria-label="일시정지"]').count())await page.click('.play-toggle');
    await page.click('[data-watch-seek="'+record.turns.length+'"]');await page.waitForFunction(()=>document.querySelector('[data-action="watch-step"]').disabled&&document.querySelector('.is-winner,.is-draw'));
    const [file]=await Promise.all([page.waitForEvent('download'),page.click('[data-action="share-game"]').then(()=>page.click('[data-action="record-save"]'))]);assert.deepEqual(JSON.parse(fs.readFileSync(await file.path(),'utf8')),record);await page.keyboard.press('Escape');
    await page.click('[data-action="home"]');await page.click('[data-action="games"]');assert.equal(await page.locator('.games li').count(),1);
    await page.click('[data-game="0"]');await page.waitForSelector('.seat-name');await page.click('[data-action="home"]');await page.click('[data-action="games"]');
    await page.setInputFiles('[data-record-file]',{name:'x.json',mimeType:'application/json',buffer:Buffer.from('{"v":1}')});assert.match(await page.locator('.toast').innerText(),/기보/);
    await page.setInputFiles('[data-record-file]',{name:'x.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(record))});await page.waitForSelector('.seat-name');
    await page.click('[data-tab="play"]');await page.click('[data-k="again"]');await myTurn(page);assert.match(await page.locator('.opponent b').innerText(),/보통/,'the opponent picked in the result plays next');assert.equal((await ids(page,'.rack')).length,14);
  },
  async 'the review grades every turn, shows the better move and returns to the real one'(browser){
    const game=createGame(7),record=startRecord(game,{mode:'ai',ai:'value-net',id:'graded'});
    while(!game.finished){const p=game.active,{action}=takeAiTurn(game,p,p?'value-net':'strategic-plus');recordTurn(record,p,action,game,{});}
    closeRecord(record,game);const reel=replayRecord(record);
    for(const device of [DESKTOP,PHONE,{viewport:{width:360,height:640}},{viewport:{width:844,height:390}}]){
      const context=await browser.newContext({...device,reducedMotion:'reduce'});await context.addInitScript(r=>{if(location.protocol==='http:')localStorage.setItem('rummikubai-games',JSON.stringify([r]));},record);
      const page=await start(context);await page.click('[data-action="games"]');await page.click('[data-game="0"]');
      await page.waitForFunction(()=>document.querySelector('.coach')&&!document.querySelector('.coach progress'),null,{timeout:20000});
      const scores=await page.$$eval('.scores td b',els=>els.map(e=>Number(e.textContent)));assert.ok(scores[0]>0&&scores[0]<100);assert.equal(scores[1],100,'the strongest level agrees with itself');
      await page.click('[data-action="review-next"]');await page.waitForSelector('[data-action="review-better"]');
      const turn=await page.evaluate(()=>parseInt(document.querySelector('.coach-say b').textContent.replace(/^\D+/,'')));
      assert.equal(reel.records[turn-1].player,0);
      const shown=()=>page.evaluate(()=>[...document.querySelectorAll('#watchBoard [data-tile]')].map(e=>e.dataset.tile).sort()),all=()=>page.$$eval('.arena-table [data-tile]',els=>new Set(els.map(e=>e.dataset.tile)).size);
      const real=await shown();assert.deepEqual(real,reel.frames[turn].board.flat().map(t=>t.id).sort());
      await page.click('[data-action="review-better"]');await page.waitForSelector('[data-action="review-better"][aria-pressed="true"]');
      assert.notDeepEqual(await shown(),real);assert.equal(await all(),106-reel.frames[turn-1].bag.length,'no tile is lost or doubled');
      assert.ok(await page.$$eval('.watch-board .meld:not(.is-room)',els=>els.every(e=>e.children.length>=3)));
      await page.click('[data-action="review-better"]');await page.waitForSelector('[data-action="review-better"][aria-pressed="false"]');assert.deepEqual(await shown(),real);
      const box=await page.locator('.chances').boundingBox();await page.mouse.click(box.x+box.width-1,box.y+box.height/2);await page.waitForSelector('.coach.is-summary');
      assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth&&[...document.querySelectorAll('.coach .button,.transport button')].filter(b=>b.offsetParent).every(b=>{const r=b.getBoundingClientRect();return r.left>=0&&r.right<=innerWidth&&r.bottom<=innerHeight;})),'controls stay on the screen');
    }
  },
  async 'only the published site sends finished games, once, and only while the player agrees'(browser){
    const live='https://oyueo-mm.github.io/RummikubAI/',sent=[],cors={'access-control-allow-origin':'*','access-control-allow-methods':'PUT'};
    const open=async address=>{
      const context=await browser.newContext({...DESKTOP,reducedMotion:'reduce'});
      await context.route(live+'**',route=>{const name=new URL(route.request().url()).pathname.replace('/RummikubAI/','')||'index.html';route.fulfill({path:path.join(site,name),contentType:types[path.extname(name)]});});
      await context.route('https://*.firebasedatabase.app/**',route=>{if(route.request().method()==='PUT')sent.push([route.request().url(),JSON.parse(JSON.parse(route.request().postData()))]);route.fulfill({status:204,headers:cors});});
      const page=await context.newPage();
      await page.goto(address);return page;
    };
    /** Draw and wait until the given number of turns has been played, then abandon the game for a new one. */
    const abandon=async page=>{
      await page.click('[data-mode="greedy"]');await page.click('[data-action="start-ai"]');
      for(let i=0;i<4;i++){await myTurn(page);await page.click('[data-action="draw"]');await page.waitForFunction(()=>!document.querySelector('.my-turn'));await page.click('#boardViewport',{position:{x:9,y:9}});}
      await myTurn(page);await page.click('[data-action="settings"]');await page.click('[data-action="restart"]');await myTurn(page);
    };
    const page=await open(live);await abandon(page);await page.waitForFunction(()=>!localStorage.getItem('rummikubai-outbox'));
    assert.equal(sent.length,1);const [address,record]=sent[0];assert.ok(address.includes('/games/'+record.id+'.json'));assert.equal(record.result,'quit');replayRecord(record);
    await page.click('[data-action="home"]');await page.uncheck('[data-setting="share"]');await page.reload();assert.equal(await page.locator('[data-setting="share"]').isChecked(),false);
    await page.click('[data-action="start-ai"]');await myTurn(page);await page.click('[data-action="home"]');await abandon(page);assert.equal(sent.length,1,'nothing leaves the device after opting out');
    const local=await open(url);await abandon(local);assert.equal(sent.length,1,'development pages never send');
  },
  async 'a game survives a reload; damaged saves are ignored'(browser){
    const context=await browser.newContext(DESKTOP),page=await start(context,saved({hand:run('red',1,8)}));
    await myTurn(page);await page.goto(url);await page.click('[data-action="resume"]');await myTurn(page);assert.equal((await ids(page,'.rack')).length,8);
    await page.evaluate(()=>{const s=JSON.parse(localStorage.getItem('rummikubai-save'));s.game.bag.pop();localStorage.setItem('rummikubai-save',JSON.stringify(s));});
    await page.goto(url);await page.reload();assert.equal(await page.locator('[data-action="resume"]').count(),0);
  },
  async 'two players: the hand stays hidden until the next player is ready'(browser){
    const page=await start(await browser.newContext(DESKTOP));await page.click('[data-action="start-local"]');
    assert.equal((await ids(page,'.rack')).length,0);await page.click('[data-action="ready"]');const first=await ids(page,'.rack');
    await page.click('[data-action="draw"]');await page.waitForSelector('.handoff');assert.equal((await ids(page,'.rack')).length,0);
    assert.match(await page.locator('.handoff p').innerText(),/플레이어 1 · 뽑았어요/);await page.click('.handoff [data-action="home"]');await page.click('[data-action="resume"]');
    await page.click('[data-action="ready"]');const second=await ids(page,'.rack');assert.equal(second.length,14);assert.ok(second.every(id=>!first.includes(id)));
    const laid=run('red',10,12),shared=await start(await browser.newContext(DESKTOP),saved({hand:[...laid,pickTile('blue',1)],gameMode:'local'}));
    await shared.click('[data-action="ready"]');for(const t of laid)await shared.click(tile(t));await shared.click('[data-action="newmeld"]');await shared.click('[data-action="commit"]');
    assert.match(await shared.locator('.handoff p').innerText(),/3개 냈어요/);await shared.click('[data-action="ready"]');assert.deepEqual(await shared.$$eval('.is-new',els=>els.map(e=>e.dataset.tile)),laid.map(t=>t.id),'the next player sees what was laid');
  },
  async 'spectating keeps the focused select, its node and the page still'(browser){
    const page=await start(await browser.newContext(DESKTOP));await page.click('[data-action="start-watch"]');
    await page.locator('[data-watch-speed]').selectOption('8');
    await page.evaluate(()=>{const el=document.querySelector('[data-watch-speed]');el.focus();window.kept={el,board:document.querySelector('#watchBoard')};});
    await page.waitForSelector('.motion-layer .is-flying');
    await page.waitForFunction(()=>document.querySelectorAll('.records li').length>=12);
    assert.ok(await page.evaluate(()=>window.kept.el.isConnected&&window.kept.board.isConnected&&document.activeElement===window.kept.el&&scrollY===0));
    await page.click('[data-action="watch-toggle"]');const count=await page.locator('.records li').count();
    await page.click('[data-watch-seek="4"]');await turnShown(page,4);
    await page.keyboard.press('ArrowLeft');await turnShown(page,3);
    await page.click('[data-action="watch-step"]');await turnShown(page,4);
    assert.equal(await page.locator('.records li').count(),count,'stepping through the past keeps the record');
    await page.click('[data-action="watch-reveal"]');assert.equal(await page.locator('.seat-tiles .face').count(),0);
    await page.click('[data-action="watch-toggle"]');await page.click('[data-tab="home"]');await page.waitForTimeout(400);
    await page.goBack();assert.ok(await page.locator('.spectate').count(),'browser back returns to the match');
    assert.equal(await page.locator('[data-action="watch-toggle"]').getAttribute('aria-label'),'재생','leaving pauses the match');
  },
  async 'comparison runs off the main thread, finishes and can be stopped'(browser){
    const page=await start(await browser.newContext(DESKTOP),null,{hash:'#compare'});
    await page.locator('[data-compare-model="0"]').selectOption('exact-max');await page.locator('[data-compare-model="1"]').selectOption('greedy');
    await page.click('[data-action="benchmark"]');
    const lag=await page.evaluate(async()=>{let worst=0,last=performance.now();for(let i=0;i<20;i++){await new Promise(r=>setTimeout(r,10));worst=Math.max(worst,performance.now()-last);last=performance.now();}return worst;});
    await page.waitForSelector('[data-action="benchmark"]');assert.match(await page.locator('.duel-note').innerText(),/20 \/ 20판.*95% 구간/);
    assert.ok(lag<400,'main thread blocked for '+lag+'ms');
    let requests=0;page.on('request',r=>{if(r.url().endsWith('/ai'))requests++;});await page.locator('[data-compare-model="0"]').selectOption('value-net');await page.click('[data-action="benchmark"]');
    await page.waitForFunction(()=>/20 \/ 20판/.test(document.querySelector('.duel-note').textContent)&&document.querySelector('[data-action="benchmark"]'),null,{timeout:60000});assert.ok(requests>20&&requests<450,requests+' requests: games side by side share them');
    await page.locator('[data-compare-model="1"]').selectOption('strategic-plus');await page.click('[data-action="benchmark"]');await page.click('[data-tab="home"]');await page.click('[data-tab="compare"]');
    assert.equal(await page.locator('[data-action="benchmark-stop"]').count(),0);
  },
  async 'every tile and control stays inside the screen at every size'(browser){
    const wide=[run('red',1,13),run('blue',1,13),run('yellow',1,8),run('black',1,3),run('black',5,7),run('black',9,12),run('red',2,5,1),run('blue',6,9,1)];
    const used=new Set(wide.flat().map(t=>t.id)),hand=tiles.filter(t=>!used.has(t.id)).slice(0,30);
    for(const [width,height] of [[1920,1080],[1366,768],[1024,768],[768,1024],[430,932],[390,844],[360,640],[844,390]]){
      const context=await browser.newContext({viewport:{width,height},reducedMotion:'reduce'}),page=await start(context,saved({hand,board:wide}));await myTurn(page);
      const bad=await page.evaluate(()=>{const out=[];for(const el of document.querySelectorAll('.tile,.tools button,.turn-button,.topbar button,.opponent')){const r=el.getBoundingClientRect();if(!r.width)continue;if(r.left<-1||r.top<-1||r.right>innerWidth+1||r.bottom>innerHeight+1)out.push((el.dataset.tile||el.className)+' '+Math.round(r.left)+','+Math.round(r.top));}const b=document.querySelector('#boardViewport');if(b.scrollHeight>b.clientHeight+1||b.scrollWidth>b.clientWidth+1)out.push('table scrolls '+b.scrollHeight+'>'+b.clientHeight);return out;});
      assert.deepEqual(bad,[],width+'x'+height);
      for(const hash of ['#spectate','#compare','']){await page.goto(url+hash);assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth&&[...document.querySelectorAll('main')].every(m=>m.scrollWidth<=m.clientWidth+1)),width+'x'+height+' '+hash+' overflows sideways');}
      await context.close();
    }
  },
  async 'touch: tap to place and finger drag'(browser){
    const hand=[...run('red',9,12),pickTile('blue',4)],context=await browser.newContext(PHONE),page=await start(context,saved({hand,board:[run('blue',1,3)]}));
    await myTurn(page);for(const t of hand.slice(0,3))await page.tap(tile(t));
    const box=await page.locator('#boardViewport').boundingBox();await page.touchscreen.tap(box.x+30,box.y+box.height-20);
    assert.equal(await page.locator('.meld').count(),2,'tapping the empty table places the selection');await still(page);
    if(engine!=='chromium')return;// raw touch events can only be sent through Chromium
    const cdp=await context.newCDPSession(page),touch=(type,p)=>cdp.send('Input.dispatchTouchEvent',{type,touchPoints:p?[{x:p[0],y:p[1]}]:[]});
    const from=await centre(page,tile(hand[4])),to=await centre(page,tile(pickTile('blue',3)));
    await touch('touchStart',from);await touch('touchMove',[from[0],from[1]-20]);await touch('touchMove',to);await touch('touchEnd');
    assert.equal(await page.locator('.meld:has('+tile(hand[4])+') [data-tile]').count(),4);
  },
  async 'a first visitor can read the rules and share the site'(browser){
    const context=await browser.newContext(DESKTOP),page=await context.newPage();
    await page.addInitScript(()=>{Object.defineProperty(navigator,'share',{value:undefined});Object.defineProperty(navigator,'clipboard',{value:{writeText:async text=>{window.copied=text;}}});});
    await page.goto(url);await page.waitForSelector('.strength');assert.equal(await page.locator('.strength li').count(),JSON.parse(fs.readFileSync(path.resolve(import.meta.dirname,'../docs/readme/results.json'),'utf8')).groups[0].rows.length);
    // the hardest opponent is in view; the others unfold and stay open while the page redraws itself
    const hardest=JSON.parse(fs.readFileSync(path.resolve(import.meta.dirname,'../docs/readme/results.json'),'utf8')).groups[0].rows.sort((a,b)=>a.score-b.score)[0].name;assert.equal(await page.locator('.strength li b').first().textContent(),hardest);
    if(await page.locator('.strength details').count()){const last=page.locator('.strength li').last();assert.equal(await last.isVisible(),false);await page.click('.strength summary');assert.equal(await last.isVisible(),true);await page.click('.levels button >> nth=0');assert.equal(await last.isVisible(),true);}
    await page.click('.home-links [data-action="help"]');assert.equal(await page.locator('.rules li').count(),5);
    assert.ok(await page.$$eval('.rule-tiles',els=>els.every(e=>e.scrollWidth<=e.clientWidth)));await page.click('.dialog footer [data-action="close"]');
    await page.click('[data-action="share"]');assert.equal(await page.locator('[data-action="send-link"]').count(),0);await page.click('[data-action="copy-link"]');await page.waitForFunction(()=>/복사했/.test(document.querySelector('[data-action="copy-link"]').textContent));assert.equal(await page.evaluate(()=>window.copied),url);
    await page.check('[data-setting="challenge"]');await page.click('[data-action="copy-link"]');await page.waitForFunction(()=>window.copied.endsWith('?hard'));
    const html=fs.readFileSync(path.join(site,'index.html'),'utf8');assert.match(html,/og:image" content="https:.*og\.png/);assert.ok(fs.existsSync(path.join(site,'og.png')));
  },
  async 'a link carries a whole game: watch it, play the same deal, and refuse a damaged one'(browser){
    const game=createGame(3),record=startRecord(game,{mode:'ai',ai:'exact-max',id:'x'});
    while(!game.finished){const p=game.active,{action}=takeAiTurn(game,p,'exact-max');recordTurn(record,p,action,game);}closeRecord(record,game);
    const hash='#g='+encodeGame(record),context=await browser.newContext({...PHONE,reducedMotion:'reduce'}),page=await start(context,null,{hash});
    assert.match(await page.locator('.dialog.shared').innerText(),new RegExp(record.turns.length+'턴'));
    await page.click('[data-action="watch-shared"]');await page.waitForSelector('.seat-name');assert.equal(await page.locator('.seat-0 .seat-name').innerText(),'보낸 사람');assert.ok(page.url().endsWith(hash));
    assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
    // It plays by itself; on a phone the deal can be played again from the first and the last screen. Pressing the start of the graph goes there.
    await page.waitForFunction(()=>!document.querySelector('.scrub output').textContent.startsWith('0 '));await page.locator('.chances').click({position:{x:1,y:10}});
    await page.click('[data-action="rematch"]');await myTurn(page);const now=await save(page);
    assert.deepEqual(now.tape.deal[2],record.deal[2]);assert.deepEqual(now.game.racks.map(r=>r.map(t=>t.id).sort()),dealOf(record).racks.map(r=>r.map(t=>t.id).sort()));assert.equal(now.tape.again,1);assert.equal(now.mode,'exact-max');
    // A second link while a game is running must not end that game without asking.
    await page.click('[data-action="draw"]');await page.waitForFunction(()=>JSON.parse(localStorage.getItem('rummikubai-save')).game.turn>=3);await myTurn(page);
    await page.evaluate(h=>{location.hash=h;},'#g='+encodeGame({...record,at:record.at+6e7}));await page.click('.dialog.shared [data-action="rematch"]');await page.waitForSelector('.rematch-dialog');
    await page.click('.rematch-dialog [data-action="close"]');assert.ok((await save(page)).game.turn>=3);
    const bad=await start(await browser.newContext(DESKTOP),null,{hash:hash.slice(0,80)});assert.match(await bad.locator('.toast').innerText(),/링크/);assert.equal(await bad.locator('.home').count(),1);
  },
  async 'the deal of the day: one try, a rating, a result to send, a friend to compare with, and a way to erase it all'(browser){
    // The game is played up to the last turn, which the AI takes on the page.
    const game=dailyGame(1),record=startRecord(game,{mode:'ai',ai:'value-net',id:'today',at:dayStart(1)+36e5});record.daily=1;let last;
    while(!game.finished){const p=game.active;last={game:structuredClone(game),tape:structuredClone(record)};const {action}=takeAiTurn(game,p,p?'value-net':'exact-max');recordTurn(record,p,action,game,{});}
    assert.deepEqual([last.game.active,game.winner],[1,1],'this day ends with a move of the AI');
    const open=async(state,hash='')=>{
      const context=await browser.newContext({...PHONE,reducedMotion:'reduce'}),page=await context.newPage();await page.clock.setFixedTime(dayStart(1)+72e5);
      await page.addInitScript(s=>{Object.defineProperty(navigator,'share',{value:undefined});Object.defineProperty(navigator,'clipboard',{value:{writeText:async text=>{window.copied=text;}}});if(s&&!sessionStorage.getItem('seeded')){sessionStorage.setItem('seeded','1');localStorage.setItem('rummikubai-save',JSON.stringify(s));}},state);
      await page.goto(url+hash);await page.waitForSelector('.app-shell');return page;
    };
    const fits=page=>page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth&&[...document.querySelectorAll('.dialog,.dialog-body,.card')].every(e=>e.scrollWidth<=e.clientWidth+1));
    const page=await open();assert.ok(await fits(page));await page.click('.hero [data-action="daily"]');await myTurn(page);
    assert.deepEqual((await ids(page,'.rack')).sort(),dailyGame(1).racks[0].map(t=>t.id).sort());const now=await save(page);assert.equal(now.tape.daily,1);assert.equal(now.mode,'value-net');
    await page.click('[data-action="settings"]');assert.match(await page.locator('.dialog').innerText(),/그만둔 것으로/);await page.keyboard.press('Escape');
    await page.click('[data-tab="home"]');assert.equal(await page.locator('.hero [data-action="daily"]').count(),0);assert.match(await page.locator('.home-resume').innerText(),/오늘의 판 1번/);
    await page.click('[data-action="start-ai"]');await page.click('.dialog [data-action="restart"]');await myTurn(page);await page.click('[data-tab="home"]');
    assert.match(await page.locator('.card-main').first().innerText(),/중단/,'a daily game that was left cannot be started again');assert.equal(await page.locator('[data-action="daily"]').count(),0);

    const done=await open({version:1,gameMode:'ai',mode:'value-net',rival:null,friend:{o:'w',t:30,l:0,m:9,h:1},...last},'#play');await done.waitForSelector('.dialog.result');
    const result=await done.locator('.dialog.result').innerText();assert.match(result,/오늘의 판 1번/);assert.match(result,/친구가 앞섰어요/);assert.match(result,/실력 점수\s*[\d,]+/);assert.ok(await fits(done));
    await done.click('.dialog [data-action="share-daily"]');await done.click('[data-action="copy-link"]');await done.waitForFunction(()=>window.copied);
    const text=await done.evaluate(()=>window.copied);assert.equal(await done.locator('textarea.link').inputValue(),text);assert.match(text,/\n[⬜🟨🟧🟥]+\nhttp\S+#d=1-l-\d+-\d+-\d+-0$/u);assert.ok(await fits(done));
    await done.keyboard.press('Escape');await done.click('.dialog [data-action="close"]');await done.click('[data-tab="home"]');
    assert.equal(await done.locator('.card .squares i').count(),record.turns.filter(t=>t.p===0).length);assert.equal(await done.locator('.scale>b').count(),1);assert.ok(await fits(done));
    await done.evaluate(()=>{location.hash='#d=1-l-90-14-0-0';});assert.match(await done.locator('.dialog.shared').innerText(),/내가 앞섰어요/);await done.keyboard.press('Escape');assert.ok(!done.url().includes('#d'));
    await done.click('.home-links [data-action="privacy"]');assert.ok(await fits(done));await done.click('[data-action="erase"]');assert.ok(await done.evaluate(()=>localStorage.getItem('rummikubai-games')));await done.click('[data-action="erase"]');
    assert.deepEqual(await done.evaluate(()=>['games','record','rating','daily'].filter(k=>localStorage.getItem('rummikubai-'+k))),[]);

    const invited=await open(null,'#d=1-w-30-0-9-1');assert.match(await invited.locator('.dialog.shared').innerText(),/30턴 만에 승리 · 힌트 1번/);await invited.click('[data-action="duel-start"]');await myTurn(invited);assert.equal((await save(invited)).friend.t,30);
    for(const bad of ['#d=99','#d=1-w-3'])assert.match(await(await open(null,bad)).locator('.toast').innerText(),/않/);
  },
  async 'the challenge link works inside an app browser: one press starts the strongest level, and a refused clipboard still leaves the link to copy'(browser){
    const userAgent='Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 Instagram 390.0.0.0 (iPhone15,2; iOS 18_5; ko_KR)';
    const page=await(await browser.newContext({...PHONE,viewport:{width:390,height:640},userAgent})).newPage();
    // App browsers often offer no share sheet and refuse the clipboard.
    await page.addInitScript(()=>{Object.defineProperty(navigator,'share',{value:undefined});Object.defineProperty(navigator,'clipboard',{value:{writeText:async()=>{throw Error('denied');}}});});
    await page.goto(url+'?hard&fbclid=x');await page.click('.challenge [data-action="help"]');await page.click('.dialog.help footer [data-action="close"]');
    await page.click('.challenge [data-action="accept"]');await myTurn(page);assert.match(await page.locator('.opponent b').innerText(),/매우 어려움/);assert.equal(page.url(),url+'#play');
    const state=await save(page),used=[pickTile('red',9),...run('red',6,8)],rest=tiles.filter(t=>!used.some(u=>u.id===t.id));
    // One move from the end; the record is a real finished game so that it can be sent.
    await page.evaluate(s=>localStorage.setItem('rummikubai-save',JSON.stringify(s)),{...state,tape:null,game:{...state.game,bag:rest.slice(10),racks:[[used[0]],rest.slice(0,10)],board:[used.slice(1)],opened:[true,true]}});
    await page.reload();await page.click(tile(used[0]));await page.click('.meld');await page.click('[data-action="commit"]');await page.waitForSelector('.dialog.result');
    await page.waitForSelector('.tile-rain');await page.waitForSelector('.tile-rain',{state:'detached'});await page.click('.dialog [data-action="close"]');await page.click('[data-tab="home"]');assert.match(await page.locator('.level-about').innerText(),/1승 0패/);
    await page.click('.home-links [data-action="share"]');
    await page.click('[data-action="copy-link"]');assert.match(await page.locator('.toast').innerText(),/길게/);assert.ok(await page.evaluate(()=>{const f=document.querySelector('.link');return f.selectionEnd-f.selectionStart===f.value.length;}));
  },
  async 'without the AI server the game waits, can try again, or goes on with a level that runs on the device'(browser){
    const page=await start(await browser.newContext(DESKTOP));
    await page.route('**/ai',route=>route.fulfill({status:500}));
    await page.click('[data-action="start-ai"]');await myTurn(page);await page.click('[data-action="draw"]');await page.waitForSelector('.dialog.server');
    assert.equal((await save(page)).game.active,1,'the turn is still open');await page.click('[data-action="server-retry"]');await page.waitForSelector('.dialog.server',{state:'detached'});await page.waitForSelector('.dialog.server');
    await page.keyboard.press('Escape');await page.unroute('**/ai');await page.click('.toast [data-action="server-retry"]');await myTurn(page);assert.match(await page.locator('.opponent b').innerText(),/매우 어려움/);
    await page.unroute('**/ai');await page.route('**/ai',route=>route.fulfill({status:429}));await page.click('[data-action="draw"]');assert.match(await page.locator('.dialog.server').innerText(),/오늘은 여기까지/);
    await page.click('[data-action="server-swap"]');await myTurn(page);assert.match(await page.locator('.opponent b').innerText(),/어려움/);const now=await save(page);assert.equal(now.mode,'exact-max');assert.ok(now.tape.swap>1);
  },
  async 'watching a match while the server thinks about the own game loses neither'(browser){
    const page=await start(await browser.newContext(DESKTOP));await page.click('[data-action="start-ai"]');await myTurn(page);
    await page.route('**/ai',async route=>{await new Promise(ok=>setTimeout(ok,1500));await route.continue().catch(()=>{});});
    await page.click('[data-action="draw"]');await page.click('[data-tab="spectate"]');await page.click('[data-action="watch-toggle"]');await turnShown(page,1);
    await page.click('[data-tab="play"]');await myTurn(page);assert.equal((await save(page)).game.turn,3);
  },
  async 'dialogs trap focus, close with Escape and give focus back'(browser){
    const page=await start(await browser.newContext(DESKTOP));await page.click('[data-action="help"]');
    assert.ok(await page.evaluate(()=>document.querySelector('.app-shell').inert&&document.activeElement.closest('.dialog')));
    await page.keyboard.press('Escape');await page.click('[data-action="start-ai"]');await page.click('[data-action="settings"]');await page.click('.dialog [data-mode="greedy"]');
    assert.equal(await page.locator('.dialog [data-mode="greedy"]').getAttribute('aria-pressed'),'true','a level can be chosen inside the dialog');await page.keyboard.press('Escape');await page.click('[data-action="help"]');
    await page.check('[data-setting="marks"]');await page.keyboard.press('Escape');
    assert.equal(await page.evaluate(()=>document.activeElement.dataset.action),'help');assert.equal(await page.locator('[data-marks]').count(),1);
  }
};

const wanted=Object.entries(checks).filter(([name])=>name.includes(process.argv[2]||''));let failed=0;
/** WebKit reports a request as an error when the page is left or reloaded before it ends. The first visitor's check proves that the file loads. */
const cutOff=/results\.json due to access control checks/;
/** WebKit also reports requests of a worker in the page. The check without a server refuses them itself, with these two answers. */
const refused=/responded with a status of (500|429) /;
/** What a failed check leaves on screen, and the last presses the page received. */
const trace=()=>{window.presses=[];for(const type of ['pointerdown','pointerup','click'])window.addEventListener(type,e=>{const el=e.target.closest?.('[data-action],[data-k]')||e.target;window.presses.push(Math.round(e.timeStamp)+' '+type+' '+(el.dataset?.action||el.dataset?.k||el.nodeName));window.presses.splice(0,window.presses.length-12);},true);};
const scene=page=>page.evaluate(()=>[location.hash,[...document.querySelectorAll('main,[aria-modal],.toast,.my-turn')].map(e=>e.className).join(' | '),window.presses?.join(', ')].join('\n    ')).catch(e=>e.message);
const one=async(browser,[name,check])=>{
  const contexts=[],errors=[],watch={newContext:async options=>{const c=await browser.newContext(options);contexts.push(c);await c.addInitScript(trace);c.setDefaultTimeout(15000);const note=text=>{if(!cutOff.test(text)&&!(name.startsWith('without the AI server')&&refused.test(text)))errors.push(text);};c.on('weberror',e=>note(e.error().message));c.on('console',m=>{if(m.type()==='error')note(m.text());});return c;}};
  const began=Date.now();
  try{await check(watch);assert.deepEqual(errors,[]);console.log('ok   '+name+' ('+(Date.now()-began)+'ms)');}
  catch(error){failed++;console.log('FAIL '+name+'\n'+String(error.stack).split('\n').slice(0,9).join('\n'));for(const page of contexts.flatMap(c=>c.pages()))console.log('  page '+await scene(page));if(errors.length)console.log('  errors '+errors.join(' | '));}
  // A finished page would keep playing and slow the checks after it.
  for(const context of contexts)await context.close();
};
const queue=Array.from({length:Number(process.env.REPEAT)||1},()=>wanted).flat();
// Checks that run side by side get a browser each: Firefox can hand one page's mouse events to another page of the same browser (microsoft/playwright#43631).
await Promise.all(Array.from({length:3},async()=>{const browser=await launcher.launch();while(queue.length)await one(browser,queue.shift());await browser.close();}));
server.close();process.exit(failed||!wanted.length?1:0);
