/** Tell search engines which pages changed (https://www.indexnow.org, shared by Naver and Bing among others).
 *  Before the deployment: node scripts/indexnow.mjs changed site/sitemap.xml   prints the addresses that differ from the live sitemap, as JSON.
 *  After it:              URLS='[...]' node scripts/indexnow.mjs send */
import fs from 'node:fs';
import {SITE} from '../ui/brand.js';
import {INDEXNOW_KEY} from './pages.mjs';
export const entries=xml=>new Map([...xml.matchAll(/<loc>([^<]+)<\/loc><lastmod>([^<]+)</g)].map(m=>[m[1],m[2]]));
export const changed=(next,live)=>{const old=entries(live);return[...entries(next)].filter(([url,date])=>old.get(url)!==date).map(([url])=>url);};
const [mode,file]=process.argv.slice(2);
if(mode==='changed'){
  const reply=await fetch(SITE+'sitemap.xml',{cache:'no-store'}).catch(()=>null);
  // no sitemap yet: everything is new. No answer at all: say nothing rather than repeat every page.
  console.log(JSON.stringify(reply?.ok||reply?.status===404?changed(fs.readFileSync(file,'utf8'),reply.ok?await reply.text():''):[]));
}else if(mode==='send'){
  const urlList=JSON.parse(process.env.URLS||'[]').filter(url=>url.startsWith(SITE));
  if(!urlList.length)console.log('No page changed');
  else for(const engine of ['https://searchadvisor.naver.com/indexnow','https://www.bing.com/indexnow']){
    const reply=await fetch(engine,{method:'POST',headers:{'content-type':'application/json; charset=utf-8'},body:JSON.stringify({host:new URL(SITE).host,key:INDEXNOW_KEY,keyLocation:SITE+INDEXNOW_KEY+'.txt',urlList})}).catch(error=>({status:error.message}));
    console.log(new URL(engine).host+': '+reply.status+' for '+urlList.length+' pages');
  }
}
