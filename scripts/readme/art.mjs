// README 그림이 함께 쓰는 색, 글자, 타일. 글자는 Pretendard, 타일 숫자는 Rubik의 윤곽선으로 넣어 어느 기기에서나 같은 모양으로 보인다.
// 글꼴과 opentype.js는 처음 한 번 npm으로 임시 폴더에 받는다. 저장소에는 넣지 않는다.
import fs from 'node:fs';import os from 'node:os';import path from 'node:path';import {createRequire} from 'node:module';import {execFileSync} from 'node:child_process';
import {star as siteStar} from '../../ui/star.js';
const root=new URL('../../',import.meta.url),cache=path.join(os.tmpdir(),'rummikub-readme-font');
if(!fs.existsSync(path.join(cache,'node_modules/pretendard/package.json'))){fs.mkdirSync(cache,{recursive:true});execFileSync('npm',['install','--silent','--no-audit','--no-fund','--prefix',cache,'opentype.js@1.3.4','pretendard@1.3.9','@fontsource/rubik@5.3.1'],{stdio:'inherit'});}
const opentype=createRequire(path.join(cache,'x.js'))('opentype.js'),fonts={};
const file=weight=>weight==='tile'?'@fontsource/rubik/files/rubik-latin-700-normal.woff':`pretendard/dist/public/static/Pretendard-${{500:'Medium',600:'SemiBold',700:'Bold',800:'ExtraBold'}[weight]}.otf`;
const font=weight=>fonts[weight]??=opentype.loadSync(path.join(cache,'node_modules',file(weight)));
export const read=p=>fs.readFileSync(new URL(p,root),'utf8');
export const write=(p,s)=>fs.writeFileSync(new URL(p,root),s);

/** 사이트 styles.css의 :root와 같은 색이다. 사이트의 색이 바뀌면 여기만 고치고 모두 다시 만든다. */
export const TABLE={felt:'#1f4ab3',edge:'#173a92',rack:'#112d75',ink:'#ffffff',sub:'#c9d6f5',accent:'#ffc93c'};
export const TILE={face:'#fffdf7',edge:'#d9d3c4',red:'#d92b3a',blue:'#1d5ce0',yellow:'#dc7f00',black:'#1c2230',joker:'#8a4be0',back:'#f0ebdd',backEdge:'#c9c2b0'};
const THEMES={
  light:{ink:'#141c2e',sub:'#566179',grid:'#dde3ee',mark:'#1f56d8',muted:'#7d8590',card:'#f1f4fa',edge:'#dde3ee',soft:'#dbe5fc',surface:'#ffffff'},
  dark:{ink:'#eaf0fc',sub:'#a3b0c9',grid:'#2c3753',mark:'#6f9bff',muted:'#8391ad',card:'#131b30',edge:'#2c3753',soft:'#1d2f61',surface:'#0d1117'}
};
export const esc=s=>String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/"/g,'&quot;');
const n=v=>String(Math.round(v*100)/100);

const TRACK=-.015;
export const measure=(s,size,weight=500)=>[...String(s)].reduce((w,c)=>w+font(weight).charToGlyph(c).advanceWidth*size/font(weight).unitsPerEm+TRACK*size,0);
export function text(x,y,value,{fill,size=14,weight=500,anchor='start'}={}){
  const f=font(weight),k=size/f.unitsPerEm;x-={start:0,middle:.5,end:1}[anchor]*measure(value,size,weight);let d='';
  for(const c of String(value)){
    const g=f.charToGlyph(c);if(!g.index)throw Error('글꼴에 없는 글자: '+c);
    for(const p of g.path.commands)d+=p.type+['x1','y1','x2','y2','x','y'].filter(a=>a in p).map(a=>n(a[0]==='x'?x+p[a]*k:y-p[a]*k)).join(' ');
    x+=g.advanceWidth*k+TRACK*size;
  }
  return`<path d="${d}" fill="${fill}"/>`;
}
export const rect=(x,y,w,h,r,fill,extra='')=>`<rect x="${n(x)}" y="${n(y)}" width="${n(w)}" height="${n(h)}" rx="${n(r)}" fill="${fill}"${extra}/>`;
export const line=(x1,y1,x2,y2,stroke,width=1,extra='')=>`<line x1="${n(x1)}" y1="${n(y1)}" x2="${n(x2)}" y2="${n(y2)}" stroke="${stroke}" stroke-width="${width}"${extra}/>`;
export const dot=(x,y,r,fill,extra='')=>`<circle cx="${n(x)}" cy="${n(y)}" r="${n(r)}" fill="${fill}"${extra}/>`;

export const RATIO=1.32;
/** 왼쪽 위가 (0,0)인 타일. t={color,value} */
export function face(t,w){
  const h=w*RATIO,mid=(h-w*.08)/2,ink=TILE[t.color];
  const mark=t.color==='joker'?star(w/2,mid,w*.4,3):text(w/2,mid+w*.2,t.value,{fill:ink,size:w*.57,weight:'tile',anchor:'middle'});
  // 바닥면을 한 장 깔아 타일의 두께를 보인다. 전체 높이는 w*RATIO이다.
  return rect(0,0,w,h,w*.15,TILE.edge)+rect(0,0,w,h-w*.08,w*.15,TILE.face)+mark;
}
export const tile=(x,y,w,color,value,extra='')=>`<g transform="translate(${n(x)} ${n(y)})"${extra}>${face({color,value},w)}</g>`;
export const back=(x,y,w)=>rect(x,y,w,w*RATIO,w*.15,TILE.backEdge)+rect(x,y,w,w*RATIO-w*.08,w*.15,TILE.back);
/** 난이도마다 색과 표정이 다른 별. 사이트의 ui/star.js 그림에 색을 직접 적어 넣는다. */
export const LEVELS=[['쉬움','#2fae6d','greedy'],['보통','#3f8cff','strategic-plus'],['어려움','#f07f1b','exact-max'],['매우 어려움','#8a4be0','value-net']];
export function star(x,y,r,level){
  const [,fill,model]=LEVELS[level],body=siteStar(model).replace(/^<svg[^>]*>|<\/svg>$/g,'').replace('class="star-body"',`fill="${fill}" stroke="${fill}" stroke-width="15" stroke-linejoin="round"`).replace('<g>','<g fill="#fffdf7">').replaceAll('class="star-line"','fill="none" stroke="#fffdf7" stroke-width="4.4" stroke-linecap="round"');
  return`<g transform="translate(${n(x)} ${n(y)}) scale(${(r/43).toFixed(4)}) translate(-50 -51)">${body}</g>`;
}
/** 같은 타일 그림은 한 번만 적고 다시 쓴다. */
export function sheet(w){
  const defs=new Map();
  return{use:t=>{const id=t.color+t.value;if(!defs.has(id))defs.set(id,`<g id="${id}">${face(t,w)}</g>`);return`<use href="#${id}"/>`;},defs:()=>`<defs>${[...defs.values()].join('')}</defs>`};
}

const svg=(w,h,alt,body,css)=>`<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${n(h)}" viewBox="0 0 ${w} ${n(h)}" role="img" aria-label="${esc(alt)}">${css?`<style>@media (prefers-reduced-motion:no-preference){${css}}</style>`:''}${body}</svg>\n`;
/** draw({c,mobile,width})는 {height,body,css}를 돌려준다. 밝은/어두운 화면, 넓은/좁은 화면마다 한 장씩 만들고 README에 넣을 태그를 돌려준다. */
export function save(name,alt,draw,{widths=[880,440],themed=true,shown='100%'}={}){
  const dir='docs/readme/art/',file=(mobile,theme)=>`${dir}${name}${mobile?'-m':''}${themed?'-'+theme:''}.svg`,sources=[];
  widths.forEach((width,i)=>{for(const theme of themed?['light','dark']:['light']){const {height,body,css}=draw({c:THEMES[theme],theme,mobile:i===1,width});write(file(i===1,theme),svg(width,height,alt,body,css));}});
  const dark='(prefers-color-scheme: dark)',narrow='(max-width: 600px)';
  if(widths.length>1){if(themed)sources.push([`${narrow} and ${dark}`,file(true,'dark')]);sources.push([narrow,file(true,'light')]);}
  if(themed)sources.push([dark,file(false,'dark')]);
  const img=`<img src="${file(false,'light')}" width="${shown}" alt="${esc(alt)}">`;
  return sources.length?`<picture>${sources.map(([m,s])=>`<source media="${m}" srcset="${s}">`).join('')}${img}</picture>`:img;
}
/** README.md에서 <!-- name:start -->와 <!-- name:end --> 사이를 바꾼다. */
export function fill(name,block){
  const start=`<!-- ${name}:start -->`,end=`<!-- ${name}:end -->`,readme=read('README.md'),from=readme.indexOf(start),to=readme.indexOf(end);
  if(from<0||to<from)throw Error(`README.md에 ${name} 표시가 없습니다.`);
  write('README.md',readme.slice(0,from+start.length)+'\n'+block+'\n'+readme.slice(to));
}
