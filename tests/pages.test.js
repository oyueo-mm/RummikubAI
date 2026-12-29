import test from 'node:test';import assert from 'node:assert/strict';
import {existsSync,mkdtempSync,readFileSync,rmSync} from 'node:fs';import os from 'node:os';import path from 'node:path';
import {GOOGLE_FILE,INDEXNOW_KEY,loadPages,renderPage,sitemap,writePages} from '../scripts/pages.mjs';
import {changed} from '../scripts/indexnow.mjs';
import {SITE} from '../ui/brand.js';
const root=path.resolve(import.meta.dirname,'..'),home=readFileSync(path.join(root,'index.html'),'utf8'),pages=loadPages();
const data=html=>JSON.parse(html.match(/<script type="application\/ld\+json">(.*?)<\/script>/)[1]);
const one=(html,pattern)=>{const all=[...html.matchAll(pattern)];assert.equal(all.length,1,String(pattern));return all[0][1];};
test('every page can stand alone in a search result',()=>{
  const seen=new Set();
  for(const [address,html] of [['',home],...pages.map(p=>[p.path,renderPage(p)])]){
    const title=one(html,/<title>([^<]+)<\/title>/g),about=one(html,/<meta name="description" content="([^"]+)">/g);
    assert.equal(one(html,/<link rel="canonical" href="([^"]+)">/g),SITE+address);assert.equal(one(html,/<meta property="og:url" content="([^"]+)">/g),SITE+address);
    one(html,/<h1>([^<]+)<\/h1>/g);assert.ok(title.length<=60&&about.length>=50&&about.length<=160,address+' '+title.length+' '+about.length);
    assert.ok(!seen.has(title)&&!seen.has(about));seen.add(title).add(about);
    assert.match(html,/비공식|unofficial/,'says that it is not the official product');assert.doesNotMatch(html,/\{\{|noindex/);
    assert.equal(data(html)['@context'],'https://schema.org');assert.doesNotMatch(JSON.stringify(data(html)),/aggregateRating|reviewRating|"review/i,'no invented ratings');
  }
});
test('links between the pages, and to their pictures, lead somewhere',()=>{
  const out=mkdtempSync(path.join(os.tmpdir(),'pages-'));
  try{
    const files=writePages(out),exists=name=>files.includes(name)||existsSync(path.join(root,name));
    for(const page of [{path:'',html:home},...pages.map(p=>({path:p.path,html:renderPage(p)}))])for(const [,ref] of page.html.matchAll(/(?:href|src)="(\.[^"]*)"/g)){
      const [file,anchor]=ref.split('#'),name=path.posix.join(page.path,file.split('?')[0]).replace(/^\.\/$/,'').replace(/(^|\/)$/,'$1index.html');
      assert.ok(exists(name),page.path+' links to '+ref);if(anchor)assert.match(readFileSync(path.join(out,name),'utf8'),new RegExp('id="'+anchor+'"'));
    }
    assert.equal(readFileSync(path.join(out,INDEXNOW_KEY+'.txt'),'utf8'),INDEXNOW_KEY);assert.equal(readFileSync(path.join(out,GOOGLE_FILE),'utf8'),'google-site-verification: '+GOOGLE_FILE);
    for(const page of pages)assert.match(readFileSync(path.join(out,'llms.txt'),'utf8'),new RegExp(SITE+page.path));
  }finally{rmSync(out,{recursive:true});}
});
test('the numbers written into descriptions agree with the results',()=>{
  const rows=JSON.parse(readFileSync(path.join(root,'docs/readme/results.json'),'utf8')).groups[0].rows,games=rows.reduce((sum,r)=>sum+r.games,0).toLocaleString('en-US');
  for(const name of ['ai/','en/']){const about=pages.find(p=>p.path===name).description;assert.ok(about.includes(String(rows.length))&&about.includes(games),name);}
  assert.ok(rows.every(r=>r.low>50),'the pages say that every opponent was beaten');
});
test('search engines hear only about pages whose date changed',()=>{
  const now=sitemap(pages),all=changed(now,'');assert.equal(all.length,pages.length+1);assert.deepEqual(changed(now,now),[]);
  assert.deepEqual(changed(sitemap(pages.map(p=>p.path==='rules/'?{...p,updated:'2099-01-01'}:p)),now),[SITE+'rules/']);
});
