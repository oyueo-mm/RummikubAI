/** Static guards on the page source. Behaviour is checked in a real browser by e2e/ui.mjs. */
import test from 'node:test';import assert from 'node:assert/strict';import {readFileSync} from 'node:fs';
const read=name=>readFileSync(new URL('../'+name,import.meta.url),'utf8');
const app=read('app.js'),views=read('ui/views.js'),worker=read('ui/compare-worker.js'),dom=read('ui/dom.js'),page=app+views,css=read('styles.css');
const has=(source,...tokens)=>{for(const token of tokens)assert.ok(source.includes(token),token);};
test('hold collects physically trailing compatible tiles rather than whole-rack or pointer sweep',()=>{has(app,'collectHold(draft,current.id,current.zone,rackColumns())');for(const gone of ['startManualHold(','visitManualHold(','getHoldOptions('])assert.equal(page.includes(gone),false);});
test('home chooses two honest play modes and local turn hides private hand',()=>{has(page,"'start-ai'","'start-local'",'같은 기기 · 2인',"handoff?'':s.draft.rack.map(");});
test('player-specific validation and AI strategy are connected',()=>{has(app,'verifyHumanMove(game,draftBoard(),draft.rack,p)','thinker.ask(game,mode)',"mode='value-net'");has(worker,'simulateMatch(');});
test('flat UI, no persistent instructional clutter or visual glow',()=>{assert.equal(/(?:linear|radial)-gradient|box-shadow|text-shadow|drop-shadow|glow/i.test(css),false);for(const label of ['첫 조합을 내려놓으세요','꾹 누르기 · 묶음 이동','내 차례','남은 타일 14개'])assert.equal(page.includes(label),false,'unwanted copy '+label);});
test('sound, undo, and drop remain wired',()=>{has(page,'data-action="sound"',"audio.play('drop')","useHistory('undo')");});
test('AI spectator is reachable from home and navigation, with play/pause/step/replay controls',()=>{has(page,"'start-watch'","item('spectate'",'data-action="watch-toggle"',"iconButton('watch-step'","iconButton('watch-replay'","iconButton('watch-new'","iconButton('watch-reveal'",'data-watch-speed','data-watch-model');});
test('model lab supports arbitrary registered pair and user-selectable sample size',()=>{has(page,'modelOptions(models[i])','data-compare-count','data-compare-seed','data-action="benchmark-stop"');has(worker,'matchupSeed(seed,index)','matchupPlayers(models[0],models[1],index)');});
test('spectating and comparison timers stop when leaving respective pages',()=>{has(app,"if(tab==='spectate'&&next!=='spectate')stopReel()","if(tab==='compare'&&next!=='compare')stopBenchmark()");});
test('every page is patched in place: the live DOM is never replaced through innerHTML',()=>{assert.equal(/innerHTML\s*=/.test(app),false);assert.deepEqual(dom.match(/\w+\.innerHTML\s*=/g),['template.innerHTML=']);has(app,'patch(root,','seekSpectator(r');});
test('human rack does not silently re-sort at turn boundaries or after drawing',()=>{has(app,'draft=startDraft(game,playerIndex())','game.racks[p]=draft.rack.slice();drawFor(game,p)');assert.equal(app.includes('draft=sortDraftRack(startDraft(game,playerIndex()),sortMode)'),false);});
test('the home page says "best" only when the current AI beat every outside AI',async()=>{
  const {strengthOf}=await import('../ui/views.js'),rows=[{low:60},{low:51}];
  assert.equal(strengthOf({groups:[{rows,source:'확정 결과'}]}).proven,true);
  assert.equal(strengthOf({groups:[{rows:[...rows,{low:49.6}],source:''}]}).proven,false);
  assert.equal(strengthOf({groups:[{rows,source:'직전 버전(r2l60)의 결과입니다.'}]}).proven,false);
  assert.equal(strengthOf(null).proven,false);
  const real=JSON.parse(read('docs/readme/results.json')).groups[0];assert.ok(real.rows.length&&real.rows.every(r=>r.name&&Number.isFinite(r.score)&&Number.isFinite(r.low)&&r.games>0));
});
test('the home page tells the true story of its game: the AI could lay 38 of 41 tiles, drew, and laid 42 at once two turns later',async()=>{
  const {HELD,showcase}=await import('../ui/showcase.js'),{corePlan,CORE_MODELS}=await import('../research/rummi-core.js'),{playerObservation}=await import('../engine.js');
  const {turn,rack,frames,own}=showcase(),then=frames[HELD.turn-1];
  assert.deepEqual([turn,rack.length,then.active,then.racks[own].length],[65,42,own,HELD.count]);
  assert.equal(corePlan(playerObservation(then,own),CORE_MODELS['exact-max']).plan.used,HELD.most);
  assert.ok(frames[HELD.turn].racks[own].length>HELD.count,'it drew');
});
test('every asset the page names is in the repository, fonts with their licences',()=>{
  for(const [,name] of (page+read('index.html')).matchAll(/\.\/((?:art|fonts)\/[\w.-]+)/g))assert.ok(readFileSync(new URL('../'+name,import.meta.url)).length,name);
  for(const [,name] of read('fonts/fonts.css').matchAll(/url\(\.\/([\w.-]+)\)/g))assert.ok(readFileSync(new URL('../fonts/'+name,import.meta.url)).length,name);
  for(const name of ['Pretendard','Rubik'])assert.match(read('fonts/'+name+'-LICENSE.txt'),/SIL OPEN FONT LICENSE/i);
});
