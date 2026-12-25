// README 그림이 함께 쓰는 색, 글자, 타일. 글자는 Pretendard, 타일 숫자는 Rubik의 윤곽선으로 넣어 어느 기기에서나 같은 모양으로 보인다.
// 글꼴과 opentype.js는 처음 한 번 npm으로 임시 폴더에 받는다. 저장소에는 넣지 않는다.
import fs from 'node:fs';import os from 'node:os';import path from 'node:path';import {createRequire} from 'node:module';import {execFileSync} from 'node:child_process';
const root=new URL('../../',import.meta.url),cache=path.join(os.tmpdir(),'rummikub-readme-font');
if(!fs.existsSync(path.join(cache,'node_modules/pretendard/package.json'))){fs.mkdirSync(cache,{recursive:true});execFileSync('npm',['install','--silent','--no-audit','--no-fund','--prefix',cache,'opentype.js@1.3.4','pretendard@1.3.9','@fontsource/rubik@5.3.1'],{stdio:'inherit'});}
const opentype=createRequire(path.join(cache,'x.js'))('opentype.js'),fonts={};
const file=weight=>weight==='tile'?'@fontsource/rubik/files/rubik-latin-700-normal.woff':`pretendard/dist/public/static/Pretendard-${{500:'Medium',600:'SemiBold',700:'Bold',800:'ExtraBold'}[weight]}.otf`;
const font=weight=>fonts[weight]??=opentype.loadSync(path.join(cache,'node_modules',file(weight)));
export const read=p=>fs.readFileSync(new URL(p,root),'utf8');
export const write=(p,s)=>fs.writeFileSync(new URL(p,root),s);

/** 사이트(styles.css)와 같은 색이다. 사이트의 색이 바뀌면 여기만 고치고 모두 다시 만든다. */
export const TABLE={felt:'#1f4ab3',edge:'#173a92',rack:'#112d75',ink:'#ffffff',sub:'#c9d6f5',accent:'#ffc93c'};
export const TILE={face:'#fffdf7',edge:'#d9d3c4',red:'#d92b3a',blue:'#1d5ce0',yellow:'#e08600',black:'#1c2230',joker:'#7a45b5'};
const THEMES={
  light:{ink:'#141c2e',sub:'#566079',grid:'#dbe1ec',mark:'#1f4ab3',muted:'#7d8590',card:'#f1f4fa',edge:'#dbe2f0',soft:'#d9e3fb',surface:'#ffffff'},
  dark:{ink:'#e6edf3',sub:'#9198a1',grid:'#30363d',mark:'#5b9bff',muted:'#8b949e',card:'#131c2b',edge:'#28364d',soft:'#1d2f50',surface:'#0d1117'}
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
const STAR=Array.from({length:10},(_,i)=>{const a=-Math.PI/2+i*Math.PI/5,r=i%2?.44:1;return[Math.cos(a)*r,Math.sin(a)*r];});
/** 왼쪽 위가 (0,0)인 타일. t={color,value} */
export function face(t,w){
  const h=w*RATIO,mid=(h-w*.08)/2,ink=TILE[t.color];
  const mark=t.color==='joker'?`<path d="M${STAR.map(([a,b])=>n(w/2+a*w*.3)+' '+n(mid+b*w*.3)).join('L')}z" fill="${ink}"/>`:text(w/2,mid+w*.2,t.value,{fill:ink,size:w*.57,weight:'tile',anchor:'middle'});
  // 바닥면을 한 장 깔아 타일의 두께를 보인다. 전체 높이는 w*RATIO이다.
  return rect(0,0,w,h,w*.15,TILE.edge)+rect(0,0,w,h-w*.08,w*.15,TILE.face)+mark;
}
export const tile=(x,y,w,color,value,extra='')=>`<g transform="translate(${n(x)} ${n(y)})"${extra}>${face({color,value},w)}</g>`;
export const back=(x,y,w,fill='#8fa9d3')=>rect(x,y,w,w*RATIO,w*.12,fill);
/** 난이도마다 색과 표정이 다른 별. 우리 AI의 얼굴이다. */
export const LEVELS=[['쉬움','#2f9e5b'],['보통','#2f6fe8'],['어려움','#e8790c'],['매우 어려움','#7a45b5']];
export function star(x,y,r,level){
  const fill=LEVELS[level][1],ink='#141c2e',body=`<path d="M${STAR.map(([a,b],i)=>{const k=i%2?1.3:1;return n(a*r*.8*k)+' '+n(b*r*.8*k);}).join('L')}z" fill="${fill}" stroke="${fill}" stroke-width="${n(r*.36)}" stroke-linejoin="round"/>`;
  const eye=(dx,h)=>`<ellipse cx="${n(dx*r)}" cy="${n(-.04*r)}" rx="${n(r*.075)}" ry="${n(r*h)}" fill="#fff"/>`,mouth=d=>`<path d="${d.replace(/-?[\d.]+/g,v=>n(v*r))}" fill="none" stroke="#fff" stroke-width="${n(r*.075)}" stroke-linecap="round" stroke-linejoin="round"/>`;
  const faces=[
    eye(-.2,.11)+eye(.2,.11)+mouth('M-.15 .2Q0 .36 .15 .2'),
    eye(-.2,.11)+eye(.2,.11)+mouth('M-.13 .24L.13 .24'),
    eye(-.2,.08)+eye(.2,.08)+mouth('M-.34 -.24L-.1 -.15M.34 -.24L.1 -.15M-.13 .25Q0 .17 .13 .25'),
    `<path d="M${[-.46,-.17,.46,-.17,.42,.08,.1,.08,0,-.05,-.1,.08,-.42,.08].map((v,i)=>(i&&i%2===0?'L':i%2?' ':'')+n(v*r)).join('')}z" fill="${ink}" stroke="${ink}" stroke-width="${n(r*.08)}" stroke-linejoin="round"/><path d="M${n(-.34*r)} ${n(-.1*r)}L${n(-.24*r)} ${n(-.1*r)}M${n(.2*r)} ${n(-.1*r)}L${n(.3*r)} ${n(-.1*r)}" stroke="#fff" stroke-width="${n(r*.06)}" stroke-linecap="round"/>`+mouth('M-.1 .29Q.04 .35 .16 .23')];
  return`<g transform="translate(${n(x)} ${n(y)})">${body}${faces[level]}</g>`;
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
