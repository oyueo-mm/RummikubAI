// README용 화면 이미지를 다시 찍는다. Playwright(Chromium)와 ffmpeg가 필요하다.
// 사용: node scripts/readme/capture.mjs
import http from 'node:http';import fs from 'node:fs';import os from 'node:os';import path from 'node:path';import {createRequire} from 'node:module';import {execFileSync} from 'node:child_process';import {fileURLToPath} from 'node:url';
import {createHandler} from '../../server/handler.js';import {serve} from '../../server/node.js';import {useWeights} from '../../server/weights.mjs';
const {chromium}=createRequire(import.meta.url)('playwright');
const root=fileURLToPath(new URL('../../',import.meta.url)),out=path.join(root,'docs/readme'),frames=fs.mkdtempSync(path.join(os.tmpdir(),'rummikub-readme-'));
const types={'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml','.webp':'image/webp','.json':'application/json','.woff2':'font/woff2'};
// AI 서버 대신 여기서 답한다(e2e/ui.mjs와 같은 방식). 공개 서버의 무료 한도를 쓰지 않고, 신경망 파일이 필요하다.
await useWeights();const askAI=serve(createHandler({origins:['page']}));
const server=http.createServer((req,res)=>{
  if(req.url==='/ai'){req.headers.origin='page';return void askAI(req,res);}
  if(req.url.split('?')[0]==='/research/remote.js'){res.writeHead(200,{'content-type':'text/javascript'}).end(fs.readFileSync(path.join(root,'research/remote.js'),'utf8').replace(/SERVER='[^']*'/,`SERVER='${url}ai'`));return;}
  const name=path.join(root,decodeURIComponent(req.url.split('?')[0]).replace(/\/$/,'/index.html'));if(!name.startsWith(root)||!fs.existsSync(name)||!fs.statSync(name).isFile()){res.writeHead(404).end();return;}res.writeHead(200,{'content-type':types[path.extname(name)]||'application/octet-stream'}).end(fs.readFileSync(name));});
await new Promise(done=>server.listen(0,'127.0.0.1',done));
const url=`http://127.0.0.1:${server.address().port}/`,browser=await chromium.launch(),errors=[];
async function open(viewport,scale){
  const page=await browser.newPage({viewport,deviceScaleFactor:scale,reducedMotion:'reduce',colorScheme:'light'});
  page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(()=>{Date.now=()=>1766534400000;}); // 매번 같은 패가 나오게 한다.
  await page.goto(url);await page.waitForSelector('[data-action="start-watch"]');return page;
}

// 1. 관전 한 판을 한 턴씩 찍어 GIF로 만든다.
const watch=await open({width:1100,height:1000},1);
await watch.click('[data-action="start-watch"]');await watch.click('[data-action="watch-toggle"]');
const shots=[],shoot=async()=>shots.push(await watch.screenshot()),look=()=>watch.evaluate(()=>document.querySelector('main').innerText);
await watch.waitForTimeout(300);await shoot();
for(let turn=0;turn<200&&!await watch.locator('[data-action="watch-step"]').isDisabled();turn++){
  const first=shots.length;let seen=await look(),still=0;
  await watch.click('[data-action="watch-step"]');await watch.mouse.move(0,0);
  // AI는 조합을 하나씩 놓는다. 화면이 0.9초 동안 그대로면 턴이 끝난 것으로 본다.
  while(still<9){await watch.waitForTimeout(100);const now=await look();if(now===seen){still++;continue;}seen=now;still=0;await shoot();}
  if(shots.length-first<6)shots.splice(first,shots.length-first-1); // 짧은 턴은 결과만, 많이 내는 턴은 과정까지 남긴다.
}
if(!(await look()).includes('승리'))throw Error('대국이 끝나기 전에 촬영이 멈췄습니다.');
shots.forEach((image,i)=>fs.writeFileSync(path.join(frames,String(i).padStart(3,'0')+'.png'),image));
execFileSync('ffmpeg',['-loglevel','error','-y','-framerate','3','-i',path.join(frames,'%03d.png'),'-vf','tpad=stop_mode=clone:stop_duration=3,scale=900:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=96:stats_mode=full[p];[b][p]paletteuse=dither=none:diff_mode=rectangle',path.join(out,'spectate.gif')]);

// 2. 실제로 몇 턴을 둔 플레이 화면.
const play=await open({width:1200,height:800},2);
await play.click('[data-action="start-ai"]');
for(let turn=0;turn<14;turn++){
  await play.waitForSelector('[data-action="draw"]:not([disabled])');
  const melds=await play.evaluate(async opened=>{const {solveRack}=await import('./engine.js');const names={'빨강':'red','파랑':'blue','노랑':'yellow','검정':'black','조커':'joker'};const rack=[...document.querySelectorAll('[data-tile][data-zone="rack"]')].map(el=>{const [color,value]=el.getAttribute('aria-label').split(' ');return{id:el.dataset.tile,color:names[color],value:Number(value)||0};});return solveRack(rack,opened).melds.map(m=>m.map(t=>t.id));},play.opened===true);
  const mine=await play.locator('[data-tile][data-zone="rack"]').count(),table=await play.locator('[data-tile][data-zone="board"]').count();
  if(play.opened&&table>=18&&mine<=20)break;
  if(!melds.length){await play.click('[data-action="draw"]');continue;}
  for(const meld of melds){for(const id of meld)await play.click(`[data-tile="${id}"]`);await play.click('[data-action="newmeld"]');}
  await play.click('[data-action="commit"]');play.opened=true;
}
await play.mouse.move(0,0);await play.waitForTimeout(3000);
await play.screenshot({path:path.join(out,'play.png')});
await browser.close();server.close();fs.rmSync(frames,{recursive:true});
if(errors.length)throw Error('화면 오류: '+errors.join(' / '));
console.log(`spectate.gif ${shots.length}장, play.png 저장: ${out}`);
