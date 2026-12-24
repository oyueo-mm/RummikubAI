/** Static guards on the page source. Behaviour is checked in a real browser by e2e/ui.mjs. */
import test from 'node:test';import assert from 'node:assert/strict';import {readFileSync} from 'node:fs';
const read=name=>readFileSync(new URL('../'+name,import.meta.url),'utf8');
const app=read('app.js'),views=read('ui/views.js'),worker=read('ui/compare-worker.js'),dom=read('ui/dom.js'),page=app+views,css=read('styles.css');
const has=(source,...tokens)=>{for(const token of tokens)assert.ok(source.includes(token),token);};
test('hold collects physically trailing compatible tiles rather than whole-rack or pointer sweep',()=>{has(app,'collectHold(draft,current.id,current.zone,rackColumns())');for(const gone of ['startManualHold(','visitManualHold(','getHoldOptions('])assert.equal(page.includes(gone),false);});
test('home chooses two honest play modes and local turn hides private hand',()=>{has(page,"'start-ai'","'start-local'",'같은 기기 · 2인',"handoff?'':s.draft.rack.map(");});
test('player-specific validation and AI strategy are connected',()=>{has(app,'verifyHumanMove(game,draftBoard(),draft.rack,p)','applyAiTurn(game,mode)',"mode='value-net'");has(worker,'simulateMatch(');});
test('flat UI, no persistent instructional clutter or visual glow',()=>{assert.equal(/(?:linear|radial)-gradient|box-shadow|text-shadow|drop-shadow|glow/i.test(css),false);for(const label of ['첫 조합을 내려놓으세요','꾹 누르기 · 묶음 이동','내 차례','남은 타일 14개'])assert.equal(page.includes(label),false,'unwanted copy '+label);});
test('sound, undo, and drop remain wired',()=>{has(page,'data-action="sound"',"audio.play('drop')","useHistory('undo')");});
test('AI spectator is reachable from home and navigation, with play/pause/step/replay controls',()=>{has(page,"'start-watch'","item('spectate'",'data-action="watch-toggle"',"iconButton('watch-step'","iconButton('watch-replay'","iconButton('watch-new'","iconButton('watch-reveal'",'data-watch-speed','data-watch-model');});
test('model lab supports arbitrary registered pair and user-selectable sample size',()=>{has(page,'modelOptions(models[i])','data-compare-count','data-compare-seed','data-action="benchmark-stop"');has(worker,'matchupSeed(seed,index)','matchupPlayers(models[0],models[1],index)');});
test('spectating and comparison timers stop when leaving respective pages',()=>{has(app,"if(tab==='spectate'&&next!=='spectate')pauseWatch()","if(tab==='compare'&&next!=='compare')stopBenchmark()");});
test('every page is patched in place: the live DOM is never replaced through innerHTML',()=>{assert.equal(/innerHTML\s*=/.test(app),false);assert.deepEqual(dom.match(/\w+\.innerHTML\s*=/g),['template.innerHTML=']);has(app,'patch(root,','seekSpectator(watch');});
test('human rack does not silently re-sort at turn boundaries or after drawing',()=>{has(app,'draft=startDraft(game,playerIndex())','game.racks[p]=draft.rack.slice();drawFor(game,p)');assert.equal(app.includes('draft=sortDraftRack(startDraft(game,playerIndex()),sortMode)'),false);});
