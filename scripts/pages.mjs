/** The pages people reach from a search: pages/*.html become plain HTML that reads without scripts, next to sitemap.xml and llms.txt.
 *  A page starts with one line of JSON, then ---, then its body. {{red 4 5 6 joker 0}} draws tiles, {{results}} the table from results.json.
 *  When the text of a page changes, change its "updated" too: the sitemap and the message to search engines go by that date. */
import fs from 'node:fs';import path from 'node:path';
import {SITE} from '../ui/brand.js';
/** Proves to IndexNow (Naver, Bing) that the message comes from this site. Public on purpose: it is served as KEY.txt. */
export const INDEXNOW_KEY='0fba11b8ff36d19bb8f20cff20c39a20';
/** Shows Google Search Console that 호호 owns the site. It has to stay: without it the site drops out of the console. */
export const GOOGLE_FILE='google8ef0f65437952111.html';
/** Date of the last change to the words of the home page (index.html). */
export const HOME_UPDATED='2026-12-30';
const root=path.resolve(import.meta.dirname,'..'),read=name=>fs.readFileSync(path.join(root,name),'utf8');
const escape=text=>String(text).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/"/g,'&quot;');
const TILE={red:'빨강',blue:'파랑',yellow:'노랑',black:'검정',joker:'조커'},TILE_EN={red:'red',blue:'blue',yellow:'yellow',black:'black',joker:'joker'};
const rows=JSON.parse(read('docs/readme/results.json')).groups[0].rows.slice().sort((a,b)=>a.score-b.score);
/** English names of the methods in results.json; a new opponent must be added here. */
const ABOUT_EN={'adaptive-hoarder':'waits to go out at once, then defends','lab-hoarder':'waits to go out at once',m5:'neural network + chance to go out',hoarder99:'waits to go out at once',tactician99:'waits, and saves jokers',tactician:'plays only 3 or more tiles',kenequirosm:'most tiles, saves jokers','marcos-pimc':'Monte Carlo search from a paper',monash:'reinforcement learning network','lab-hybrid':'rules + exact solver','rummi-online':'Monte Carlo search',filiphalys02:'integer programming + network','marcos-saver':'best rule bot of a paper','marcos-net':'best network of a paper',luvagu:'most tiles in one turn'};
function resultsTable(lang){
  const en=lang==='en',head=en?['Opponent','Games','Our score','95% interval']:['상대','판','점수율','95% 신뢰구간'];
  return '<table><caption>'+(en?'Our score against public Rummikub AIs':'공개 루미큐브 AI 상대 점수율')+'</caption><thead><tr>'+head.map(h=>'<th scope="col">'+h+'</th>').join('')+'</tr></thead><tbody>'+
    rows.map(r=>{if(en&&!ABOUT_EN[r.name])throw Error('scripts/pages.mjs needs an English description of '+r.name);return '<tr><td>'+escape(r.name)+'<small>'+escape(en?ABOUT_EN[r.name]:r.about)+'</small></td><td>'+r.games.toLocaleString('en-US')+'</td><td>'+r.score.toFixed(1)+'%</td><td>'+r.low.toFixed(1)+'~'+r.high.toFixed(1)+'%</td></tr>';}).join('')+'</tbody></table>';
}
function tiles(words,lang){
  const out=[],names=[];let color='';
  for(const word of words.split(' ')){if(TILE[word]){color=word;continue;}const joker=color==='joker';names.push(joker?(lang==='en'?'joker':'조커'):(lang==='en'?TILE_EN:TILE)[color]+' '+word);out.push('<span class="tile '+color+'">'+(joker?'★':Number(word))+'</span>');}
  return '<span class="meld" role="img" aria-label="'+names.join(', ')+'">'+out.join('')+'</span>';
}
const VALUES={foes:rows.length,games:rows.reduce((sum,r)=>sum+r.games,0).toLocaleString('en-US'),low:rows[0].score.toFixed(1),high:rows.at(-1).score.toFixed(1)};
/** Every page as {path, lang, title, description, name, updated, article, body}. */
export function loadPages(){
  return ['rules','strategy','ai','en'].map(file=>{
    const text=read('pages/'+file+'.html'),cut=text.indexOf('\n---\n'),page=JSON.parse(text.slice(0,cut));
    page.body=text.slice(cut+5).trim().replace(/\{\{([^}]+)\}\}/g,(_,what)=>{
      if(what==='results')return '<div class="wide">'+resultsTable(page.lang)+'</div>';
      if(VALUES[what]!==undefined)return VALUES[what];
      if(/^(?:(?:red|blue|yellow|black|joker)(?: \d+)+ ?)+$/.test(what))return tiles(what,page.lang);
      throw Error(file+': unknown {{'+what+'}}');
    });
    return page;
  });
}
const STYLE=`:root{--ink:#141c2e;--muted:#566179;--line:#dde3ee;--paper:#fff;--wash:#f1f4fa;--link:#1f56d8;color-scheme:light;color:var(--ink);background:var(--paper);font:17px/1.75 Pretendard,"Apple SD Gothic Neo","Noto Sans KR","Malgun Gothic",system-ui,sans-serif}
@media(prefers-color-scheme:dark){:root{color-scheme:dark;--ink:#eaf0fc;--muted:#a3b0c9;--line:#2c3753;--paper:#0e1424;--wash:#18213a;--link:#8fb1ff}}
*{box-sizing:border-box}body{margin:0;word-break:keep-all;overflow-wrap:break-word}
a{color:var(--link)}:focus-visible{outline:3px solid #7aa2ff;outline-offset:2px}
.top{background:#173a92}.top div{max-width:760px;margin:auto;padding:12px 20px;display:flex;flex-wrap:wrap;align-items:center;gap:4px 18px}
.top a{color:#d9e4ff;text-decoration:none;font-size:15px;font-weight:600;padding:6px 0}.top a:hover,.top [aria-current]{color:#fff;text-decoration:underline;text-underline-offset:6px}
.top .home{display:flex;align-items:center;gap:9px;margin-right:auto;color:#fff;font-size:19px;font-weight:800;text-decoration:none}.top .home img{width:30px;height:30px}
main{max-width:760px;margin:auto;padding:36px 20px 24px}
h1{margin:0 0 18px;font-size:clamp(30px,6vw,42px);line-height:1.25;letter-spacing:-.03em}
h2{margin:52px 0 12px;font-size:25px;line-height:1.35;letter-spacing:-.02em}h3{margin:28px 0 6px;font-size:18.5px}
p,ul,ol{margin:0 0 16px}ul,ol{padding-left:24px}li{margin:7px 0}img{max-width:100%;height:auto}main>img{display:block;margin:28px 0;border-radius:16px}
.answer{padding:20px 22px;border-radius:14px;background:var(--wash);font-size:18.5px}
.wide{overflow-x:auto}table{width:100%;margin:18px 0 22px;border-collapse:collapse;font-size:15.5px;font-variant-numeric:tabular-nums}
caption{padding-bottom:8px;text-align:left;color:var(--muted);font-size:14.5px}th,td{padding:9px 12px 9px 0;border-bottom:1px solid var(--line);text-align:left}td small{display:block;color:var(--muted);font-size:13.5px;line-height:1.4}th{font-size:14px;color:var(--muted)}
.source,footer,time{color:var(--muted);font-size:14.5px}
.meld{display:inline-flex;gap:3px;margin:2px 14px 6px 0;vertical-align:middle}
.tile{width:36px;height:47px;display:grid;place-items:center;border-radius:7px;border-bottom:3px solid #d9d3c4;background:#fffdf7;box-shadow:0 0 0 1px #d9d3c4;font:700 21px/1 Rubik,sans-serif}
.red{color:#d92b3a}.blue{color:#1d5ce0}.yellow{color:#dc7f00}.black{color:#1c2230}.joker{color:#7b3fd1}
.button{display:inline-block;padding:13px 26px;border-bottom:3px solid #d59a00;border-radius:14px;background:#ffc93c;color:#141c2e;font-weight:800;text-decoration:none}
.play{margin:56px 0 0;padding:28px 24px;border-radius:18px;background:#1f4ab3;color:#fff}.play b{display:block;margin-bottom:14px;font-size:22px;line-height:1.4}
footer{max-width:760px;margin:auto;padding:20px 20px 48px}footer p{margin:0 0 6px}
@media(max-width:560px){.top .home{width:100%}table{font-size:14.5px}th,td{padding-right:9px}}`;
const NAV=[['rules/','규칙'],['strategy/','이기는 법'],['ai/','AI의 실력'],['en/','English']];
export const DISCLAIMER='루미큐브(Rummikub)는 권리자의 상표예요. 이 사이트는 공식 제품이나 권리자와 관계없는 비공식 프로젝트예요.',DISCLAIMER_EN='Rummikub is a trademark of its owner. This is an unofficial project with no connection to the owner or the official product.';
const person={'@type':'Person',name:'oyueo-mm',url:'https://github.com/oyueo-mm'};
function structured(page){
  const url=SITE+page.path,graph=[{'@type':'BreadcrumbList',itemListElement:[{'@type':'ListItem',position:1,name:page.lang==='en'?'RummikubAI':'루미큐브 AI',item:SITE},{'@type':'ListItem',position:2,name:page.name,item:url}]}];
  if(page.article)graph.push({'@type':'Article',headline:page.title,description:page.description,inLanguage:page.lang,mainEntityOfPage:url,image:SITE+'og.png',datePublished:'2026-12-29',dateModified:page.updated,author:person});
  return JSON.stringify({'@context':'https://schema.org','@graph':graph}).replace(/</g,'\\u003c');
}
export function renderPage(page){
  const en=page.lang==='en',url=SITE+page.path;
  return '<!doctype html>\n<html lang="'+page.lang+'">\n<head>\n<meta charset="UTF-8">\n'+
    '<meta http-equiv="Content-Security-Policy" content="default-src \'none\'; style-src \'self\' \'unsafe-inline\'; img-src \'self\'; font-src \'self\'; base-uri \'none\'; form-action \'none\'">\n'+
    '<meta name="viewport" content="width=device-width,initial-scale=1">\n<meta name="theme-color" content="#173a92">\n'+
    '<title>'+escape(page.title)+'</title>\n<meta name="description" content="'+escape(page.description)+'">\n<link rel="canonical" href="'+url+'">\n'+
    '<meta property="og:type" content="article">\n<meta property="og:locale" content="'+(en?'en_US':'ko_KR')+'">\n<meta property="og:site_name" content="RummikubAI">\n<meta property="og:title" content="'+escape(page.title)+'">\n<meta property="og:description" content="'+escape(page.description)+'">\n<meta property="og:url" content="'+url+'">\n<meta property="og:image" content="'+SITE+'og.png">\n<meta property="og:image:width" content="1200">\n<meta property="og:image:height" content="630">\n<meta name="twitter:card" content="summary_large_image">\n'+
    '<link rel="icon" href="../icon.svg" type="image/svg+xml">\n<link rel="apple-touch-icon" href="../icon.png">\n<link rel="stylesheet" href="../fonts/fonts.css">\n<style>'+STYLE+'</style>\n<script type="application/ld+json">'+structured(page)+'</script>\n</head>\n<body>\n'+
    '<header class="top"><div><a class="home" href="../"><img src="../icon.svg" width="30" height="30" alt="">'+(en?'RummikubAI':'루미큐브 AI')+'</a>'+NAV.map(([to,label])=>'<a href="../'+to+'"'+(to===page.path?' aria-current="page"':'')+(to==='en/'&&!en?' lang="en" hreflang="en"':'')+'>'+label+'</a>').join('')+'</div></header>\n'+
    '<main>\n'+page.body+'\n<section class="play"><b>'+(en?'Think you can beat it?':'다음 도전자는 누구죠?')+'</b><a class="button" href="../">'+(en?'Play now':'AI에게 도전하기')+'</a></section>\n</main>\n'+
    '<footer><p>'+(en?'Updated ':'고친 날: ')+'<time datetime="'+page.updated+'">'+page.updated+'</time> · <a href="https://github.com/oyueo-mm/RummikubAI">GitHub</a></p><p>'+(en?DISCLAIMER_EN:DISCLAIMER)+'</p></footer>\n</body>\n</html>\n';
}
export const sitemap=pages=>'<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'+[{path:'',updated:HOME_UPDATED},...pages].map(p=>'<url><loc>'+SITE+p.path+'</loc><lastmod>'+p.updated+'</lastmod></url>\n').join('')+'</urlset>\n';
const llms=pages=>'# RummikubAI (루미큐브 AI)\n\n> 브라우저에서 무료로 두는 비공식 2인전 루미큐브 SOTA 인공지능. 직접 붙여 본 공개 AI '+VALUES.foes+'종과 모두 '+VALUES.games+'판을 둬 상대마다 앞섰다(점수율 '+VALUES.low+'~'+VALUES.high+'%, 2026-12-30 아침의 AI). 사람을 상대로 한 실력은 재지 않았다.\n\n## 페이지\n\n- [루미큐브 AI와 두기]('+SITE+'): 네 단계 AI, 관전, 대국 리뷰\n'+pages.map(p=>'- ['+p.name+']('+SITE+p.path+'): '+p.description+'\n').join('')+'\n## 원자료\n\n- [대결 기록과 방법](https://github.com/oyueo-mm/RummikubAI/blob/main/bench/external/README.md)\n- [연구 기록](https://github.com/oyueo-mm/RummikubAI/blob/main/docs/research/README.md)\n';
/** Writes the pages into the published directory and returns the file names. */
export function writePages(out){
  const pages=loadPages(),files={'sitemap.xml':sitemap(pages),'llms.txt':llms(pages),[INDEXNOW_KEY+'.txt']:INDEXNOW_KEY,[GOOGLE_FILE]:'google-site-verification: '+GOOGLE_FILE};
  for(const page of pages)files[page.path+'index.html']=renderPage(page);
  for(const [name,text] of Object.entries(files)){const target=path.join(out,name);fs.mkdirSync(path.dirname(target),{recursive:true});fs.writeFileSync(target,text);}
  return Object.keys(files);
}
