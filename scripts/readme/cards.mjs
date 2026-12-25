// 기능 카드, 규칙 그림, 제목 옆 타일, 버튼을 만든다.
import fs from 'node:fs';import os from 'node:os';import path from 'node:path';import {execFileSync} from 'node:child_process';import {fileURLToPath} from 'node:url';
import {LEVELS,RATIO,TABLE,back,dot,face,fill,line,rect,save,star,text,tile} from './art.mjs';
import {replay} from './game.mjs';
const SITE='https://oyueo-mm.github.io/RummikubAI/',game=replay(),W=412,H=226;
const frame=(c,title,sub,art)=>rect(.5,.5,W-1,H-1,16,c.card,` stroke="${c.edge}"`)+text(24,42,title,{fill:c.ink,size:20,weight:800})+text(24,66,sub,{fill:c.sub,size:14.5})+art;
const FLOAT=(name,dy,sec,delay)=>`.${name}{animation:${name} ${sec}s ${delay}s ease-in-out infinite}@keyframes ${name}{50%{transform:translateY(${dy}px)}}`;
const cards=[
  ['ai','AI와 플레이','네 가지 난이도에서 고릅니다',()=>({
    body:LEVELS.map(([name],i)=>`<g class="s${i}">${star(66+i*93.3,136,34,i)}</g>`).join(''),
    label:(c)=>LEVELS.map(([name],i)=>text(66+i*93.3,203,name,{fill:c.ink,size:14,weight:600,anchor:'middle'})).join(''),
    css:LEVELS.map((_,i)=>FLOAT('s'+i,-6,2.6,-.5*i)).join('')})],
  ['watch','AI 대국 관전','두 AI의 손패와 예측 승률을 함께 봅니다',c=>{
    const v=game.values,x=t=>24+(W-48)*t/game.turn,y=p=>192-190*(p-.5),last=v.at(-1);
    return{body:line(24,y(.5),W-24,y(.5),c.muted,1,' stroke-dasharray="4 4"')+text(24,y(.5)+20,'50%',{fill:c.sub,size:13})+`<path class="l" pathLength="1" d="${v.map(([t,p],i)=>(i?'L':'M')+x(t).toFixed(1)+' '+y(p).toFixed(1)).join('')}" fill="none" stroke="${c.mark}" stroke-width="3" stroke-linejoin="round" stroke-linecap="round"/>`+dot(x(last[0]),y(last[1]),6,c.mark,` stroke="${c.card}" stroke-width="2"`)+text(W-24,y(1)+36,'승리',{fill:c.ink,size:14,weight:700,anchor:'end'}),
      css:'.l{stroke-dasharray:1;animation:l 6s -3.7s linear infinite}@keyframes l{0%{stroke-dashoffset:1}60%,100%{stroke-dashoffset:0}}'};}],
  ['review','지난 대국 다시 보기','한 턴씩 되짚고 AI의 리뷰를 봅니다',c=>{
    const meld=[['red',6],['red',7],['red',8],['red',9]],w=38;
    return{body:rect(24,88,W-48,82,12,TABLE.felt)+meld.map(([color,value],i)=>`<g class="r${i}">${tile(W/2-2*(w+3)+1.5+i*(w+3),104,w,color,value)}</g>`).join('')
      +rect(24,192,W-48,8,4,c.soft)+`<g class="q">${dot(W-32,196,9,c.mark,` stroke="${c.card}" stroke-width="3"`)}</g>`,
      css:meld.map((_,i)=>`.r${i}{animation:r${i} 5s -4s infinite}@keyframes r${i}{0%,${12+i*18}%{opacity:0;transform:translateY(-10px)}${17+i*18}%,95%{opacity:1;transform:none}100%{opacity:0}}`).join('')+`.q{animation:q 5s -4s infinite linear}@keyframes q{0%{transform:translateX(${-(W-64)}px)}80%,100%{transform:none}}`};}],
  ['share','판 보내기','링크를 받은 사람이 같은 패로 둡니다',c=>{
    const hand=[['black',4],['red',11],['yellow',7],['blue',2]],w=27,rack=(x,k)=>rect(x,96,136,60,12,TABLE.rack)+hand.map(([a,b],i)=>`<g${k&&` class="h${i}"`}>${tile(x+11+i*(w+2),108,w,a,b)}</g>`).join('');
    return{body:rack(24,'')+rack(W-160,1)+`<path d="M170 126H238" stroke="${c.mark}" stroke-width="3" stroke-dasharray="2 9" stroke-linecap="round" class="g"/><path d="M234 118l9 8-9 8" fill="none" stroke="${c.mark}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>`+text(92,184,'내가 둔 판',{fill:c.sub,size:14,weight:600,anchor:'middle'})+text(W-92,184,'친구의 도전',{fill:c.sub,size:14,weight:600,anchor:'middle'}),
      css:'.g{animation:g 1s linear infinite}@keyframes g{to{stroke-dashoffset:-11}}'+hand.map((_,i)=>`.h${i}{animation:h${i} 4s -2.2s infinite}@keyframes h${i}{0%,${10+i*7}%{opacity:0;transform:translateX(-14px)}${16+i*7}%,94%{opacity:1;transform:none}100%{opacity:0}}`).join('')};}],
  ['two','사람과 플레이','한 기기에서 손패를 가리며 번갈아 둡니다',()=>{
    const w=34,mine=[['blue',10],['blue',11],['blue',12],['joker',0],['red',1],['yellow',1],['black',1],['yellow',13]],x=i=>W/2-4*(w+4)+2+i*(w+4);
    return{body:rect(24,86,W-48,60,12,TABLE.edge)+mine.map((_,i)=>back(x(i),93.5,w)).join('')+rect(24,154,W-48,60,12,TABLE.rack)+mine.map(([a,b],i)=>`<g class="o${i}">${tile(x(i),161.5,w,a,b)}</g>`).join(''),
      css:mine.map((_,i)=>`.o${i}{transform-box:fill-box;transform-origin:center;animation:o${i} 5s -1.8s infinite}@keyframes o${i}{0%,${4+i*2}%{transform:scaleX(0)}${10+i*2}%,${84+i}%{transform:none}${90+i}%,100%{transform:scaleX(0)}}`).join('')};}],
  // node bench/matchup.mjs 100 9000 exact-max strategic-plus의 결과
  ['compare','AI 비교','AI 13종 중 둘을 골라 최대 100판을 붙입니다',c=>{
    const cell=13,gap=3.2,cols=20,left=(W-cols*(cell+gap)+gap)/2;let body='';
    for(let i=0;i<100;i++)body+=rect(left+i%cols*(cell+gap),88+Math.floor(i/cols)*(cell+gap),cell,cell,3,i<84?c.mark:TABLE.accent,` class="z" style="animation-delay:${(i*.02).toFixed(2)}s"`);
    return{body:body+text(24,202,'Exact Max 84승',{fill:c.ink,size:15,weight:700})+text(W-24,202,'Strategic+ 16승',{fill:c.sub,size:15,weight:600,anchor:'end'}),css:'.z{animation:z .3s both}@keyframes z{from{opacity:0}}'};}]
];
// 아래 8은 카드 사이 간격이다. 반복하는 움직임은 음수 지연으로 완성된 장면부터 보여 준다.
const pictures=cards.map(([id,title,sub,art])=>save('card-'+id,`${title}: ${sub}`,({c})=>{const {body,css,label}=art(c);return{height:H+8,css,body:frame(c,title,sub,body+(label?label(c):''))};},{widths:[W],shown:String(W)}));
fill('cards',`<div align="center">\n\n${pictures.map(p=>`<a href="${SITE}">${p}</a>`).join('\n')}\n\n</div>`);

// 규칙
const rules=[['묶음','같은 숫자, 다른 색 3~4개',[['red',9],['blue',9],['yellow',9],['black',9]]],['연속','같은 색, 이어진 숫자 3개 이상',[['blue',3],['blue',4],['blue',5],['blue',6]]],['첫 등록','손패만으로 합이 30 이상',[['black',10],['black',11],['joker',0]]]];
fill('rules',save('rules',rules.map(([a,b])=>`${a}: ${b}`).join('. '),({c,mobile:m,width})=>{
  const w=m?34:40,row=m?88:0,colW=(width-56)/3;let body='';
  rules.forEach(([name,about,tiles],i)=>{const x=m?18:28+i*colW,y=m?18+i*row:30;
    if(m){body+=text(x,y+24,name,{fill:c.ink,size:17,weight:800})+text(x,y+46,about,{fill:c.sub,size:13});tiles.forEach(([a,b],k)=>{body+=tile(width-18-(tiles.length-k)*(w+2)+2,y+8,w,a,b);});}
    else{tiles.forEach(([a,b],k)=>{body+=tile(x+k*(w+3),y,w,a,b);});body+=text(x,y+90,name,{fill:c.ink,size:18,weight:800})+text(x,y+114,about,{fill:c.sub,size:14.5});}
  });
  const height=m?18+3*row:170;return{height,body:rect(.5,.5,width-1,height-1,16,c.card,` stroke="${c.edge}"`)+body};
}));

// 제목 옆 타일은 절마다 하나씩 이어져 연속 조합이 된다.
for(let i=1;i<=9;i++)save('h'+i,'',()=>({height:40,body:face({color:'red',value:i},40/RATIO)}),{widths:[Math.ceil(40/RATIO)],themed:false});
const button=(name,label,fillColor,ink,level)=>save(name,label,()=>({height:62,body:rect(0,3,232,53,14,level?'#d59a00':'#112d75')+rect(0,0,232,52,14,fillColor)+(level?star(36,25,17,3):`<path d="M28 16l18 10-18 10z" fill="${ink}" stroke="${ink}" stroke-width="3" stroke-linejoin="round"/>`)+text(level?132:130,32.500,label,{fill:ink,size:18,weight:800,anchor:'middle'})}),{widths:[232],themed:false,shown:'232'});
fill('buttons',`<p align="center">\n<a href="${SITE}">${button('btn-play','지금 플레이하기',TABLE.felt,'#ffffff')}</a>\n<a href="${SITE}?hard">${button('btn-hard','매우 어려움 도전',TABLE.accent,'#141c2e',1)}</a>\n</p>`);

// 마지막 그림: 사이트의 3D 장면을 줄여 넣는다(ffmpeg 필요).
const small=path.join(os.tmpdir(),'rummikub-scene.webp'); // webp는 크기를 나중에 적으므로 파일로 받아야 한다.
execFileSync('ffmpeg',['-loglevel','error','-y','-i',fileURLToPath(new URL('../../art/hero-still.webp',import.meta.url)),'-vf','scale=960:-1:flags=lanczos','-c:v','libwebp','-quality','82',small]);
const scene=fs.readFileSync(small).toString('base64');
fill('invite',`<p align="center"><a href="${SITE}?hard">${save('invite','이제 여러분 차례입니다. 매우 어려움에 도전해 보세요.',({mobile:m,width})=>{
  const height=m?470:330,iw=m?430:470,button=(x,y)=>rect(x,y+3,196,49,13,'#d59a00')+rect(x,y,196,48,13,TABLE.accent)+text(x+98,y+30.5,'매우 어려움 도전',{fill:'#141c2e',size:17,weight:800,anchor:'middle'});
  return{height,body:rect(0,0,width,height,16,TABLE.felt)+`<image href="data:image/webp;base64,${scene}" x="${m?5:width-iw-6}" y="${m?142:-8}" width="${iw}" height="${iw*.75}"/>`
    +(m?text(width/2,56,'이제 여러분 차례입니다',{fill:'#fff',size:28,weight:800,anchor:'middle'})+button(width/2-98,84):text(48,130,'이제 여러분',{fill:'#fff',size:42,weight:800})+text(48,182,'차례입니다',{fill:'#fff',size:42,weight:800})+button(48,218))};
},{themed:false})}</a></p>`);
