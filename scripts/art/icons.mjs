/** Draw the app icon and the link preview: node scripts/art/icons.mjs (needs Playwright) */
import fs from 'node:fs';import {createRequire} from 'node:module';import {star} from '../../ui/star.js';
const {chromium}=createRequire(import.meta.url)('playwright'),root=new URL('../../',import.meta.url),read=name=>fs.readFileSync(new URL(name,root));
const css='.star-body{fill:#8a4be0;stroke:#8a4be0;stroke-width:15;stroke-linejoin:round}.star g{fill:#fffdf7}.star .star-line{fill:none;stroke:#fffdf7;stroke-width:4.4;stroke-linecap:round}';
const mark=(x,y,size)=>star('value-net').replace('<svg ','<svg x="'+x+'" y="'+y+'" width="'+size+'" height="'+size+'" ');
const icon='<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 180 180"><style>'+css+'</style><rect width="180" height="180" fill="#1f4ab3"/><rect x="42" y="27" width="96" height="127" rx="15" fill="#d9d3c4"/><rect x="42" y="27" width="96" height="119" rx="15" fill="#fffdf7"/>'+mark(51,47,78)+'</svg>';
fs.writeFileSync(new URL('icon.svg',root),icon);
const data=(name,type)=>'data:'+type+';base64,'+read(name).toString('base64');
const og='<style>'+read('fonts/fonts.css').toString().replace(/url\(\.\/([\w.-]+)\)/g,(_,n)=>'url('+data('fonts/'+n,'font/woff2')+')')+'body{margin:0;width:1200px;height:630px;overflow:hidden;position:relative;background:#1f4ab3;color:#fff;font-family:Pretendard}img{position:absolute;right:-30px;top:18px;width:800px}h1{position:absolute;left:64px;top:182px;margin:0;font-size:78px;line-height:1.14;letter-spacing:-.045em;font-weight:800}p{position:absolute;left:66px;top:384px;margin:0;font-size:31px;font-weight:500;color:#d9e4ff}</style><img src="'+data('art/hero-still.webp','image/webp')+'"><h1>루미큐브<br>인공지능</h1><p>깰 수 있어요?</p>';
const browser=await chromium.launch();
for(const [name,html,width,height] of [['icon.png','<style>body{margin:0}</style>'+icon.replace('viewBox','width="512" height="512" viewBox'),512,512],['og.png',og,1200,630]]){
  const page=await browser.newPage({viewport:{width,height}});await page.setContent(html);await page.evaluate(()=>document.fonts.ready);await page.waitForTimeout(300);
  fs.writeFileSync(new URL(name,root),await page.screenshot());
}
await browser.close();
