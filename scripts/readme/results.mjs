// docs/readme/results.json으로 README의 성능 차트와 표를 다시 만든다.
import {fill,measure,read,rect,save,text} from './art.mjs';
const {groups,updated}=JSON.parse(read('docs/readme/results.json')),pct=x=>x.toFixed(1)+'%',count=n=>n.toLocaleString('en-US')+'판';
// 무승부는 반 판으로 센다. lost가 있으면 반올림하지 않은 실제 값이다.
const lost=r=>r.lost??(100-r.score)*r.games/100,perfect=r=>lost(r)===0;
const rows=groups.flatMap(g=>g.rows),COLS=50,LOSS={light:'#e0483a',dark:'#e8604e'};

/** 점수율이 98~100%에 몰려 막대로는 차이가 안 보인다. 100판을 타일 100개로 놓고 내준 판만 색을 바꾼다. 전승한 상대는 한데 모은다. */
const picture=save('results','Value Net이 100판을 두면 이기는 판. '+rows.map(r=>`${r.name} 상대 ${pct(r.score)}`).join(', '),({c,theme,mobile:m,width})=>{
  const pad=m?18:28,left=m?pad:236,right=width-pad-(m?0:128),pitch=(right-left)/COLS,gap=m?1.5:2,w=pitch-gap,h=w*1.3,loss=LOSS[theme];let y=m?38:48,body='',i=0;
  const cell=(k,fill,part=1)=>rect((COLS-1-(k>>1))*pitch+w*(1-part),(k&1)*(h+gap),w*part,h,part<1?0:w*.22,fill); // 오른쪽 끝부터 센다.
  const board=`<defs><g id="t">${Array.from({length:2*COLS},(_,k)=>cell(k,c.mark)).join('')}</g></defs>`;
  body+=text(pad,y,'100판을 두면 몇 판을 이길까',{fill:c.ink,size:m?19:22,weight:800});y+=m?26:28;
  for(const [color,label,x] of [[c.mark,'이긴 판',pad],[loss,'내준 판',pad+72]])body+=rect(x,y-11,9.5,12.4,2,color)+text(x+15,y,label,{fill:c.sub,size:13});
  for(const group of groups){
    y+=m?36:40;body+=text(pad,y,group.title,{fill:c.sub,size:14,weight:700});y+=m?6:8;
    for(const r of group.rows.filter(r=>!perfect(r)).sort((a,b)=>a.score-b.score)){
      const top=m?y+30:y+10,base=m?y+20:y+22,miss=100*lost(r)/r.games,ci=`${r.low.toFixed(1)}–${pct(r.high)}`;
      body+=text(pad,base,r.name,{fill:c.ink,size:16,weight:700})+(m?text(pad+measure(r.name,16,700)+7,base,r.about,{fill:c.sub,size:12}):text(pad,base+17,r.about,{fill:c.sub,size:13}));
      body+=`<g transform="translate(${left} ${top})"><use href="#t"/><g class="l" style="animation-delay:${(.2+.08*i++).toFixed(2)}s">${Array.from({length:Math.ceil(miss)},(_,k)=>cell(k,loss,Math.min(1,miss-k))).join('')}</g></g>`;
      body+=text(width-pad,m?base:base+1,pct(r.score),{fill:c.ink,size:m?18:21,weight:800,anchor:'end'})+(m?'':text(width-pad,base+18,ci,{fill:c.sub,size:12,anchor:'end'}));
      y+=m?66:50;
    }
    const all=group.rows.filter(perfect);if(!all.length)continue;
    // 전승: 타일 100개가 모두 같으므로 이름과 전적만 적는다.
    const cols=m?1:2,cw=(width-2*pad-(cols-1)*12)/cols,ch=m?34:46;y+=m?18:20;
    body+=text(pad,y+4,`한 판도 안 진 상대${all.length>1?` ${all.length}종`:''}`,{fill:c.ink,size:m?16:17,weight:800});y+=16;
    all.forEach((r,k)=>{const x=pad+(k%cols)*(cw+12),t=y+Math.floor(k/cols)*(ch+8),mid=t+ch/2,w=k===all.length-1&&k%cols===0?width-2*pad:cw; // 혼자 남은 마지막 칸은 줄을 채운다.
      body+=rect(x,t,w,ch,10,c.soft)+text(x+14,mid+5,r.name,{fill:c.ink,size:15,weight:700})+text(x+14+measure(r.name,15,700)+8,mid+5,r.about,{fill:c.sub,size:12})+text(x+w-14,mid+5,`${r.games}전 전승`,{fill:c.ink,size:14,weight:700,anchor:'end'});});
    y+=Math.ceil(all.length/cols)*(ch+8)-8;
  }
  y+=m?20:26;
  return{height:y,css:'.l{animation:l .5s ease-out both}@keyframes l{from{opacity:0}}',body:board+rect(.5,.5,width-1,y-1,16,c.card,` stroke="${c.edge}"`)+body};
});

const table=g=>`**${g.title}**\n\n| 상대 | 점수율 | 95% 신뢰구간 | 대국 수 | 수당 평균 시간 (Value Net / 상대) |\n| --- | ---: | ---: | ---: | ---: |\n${g.rows.map(r=>`| ${r.name} | ${pct(r.score)} | ${r.low.toFixed(1)}–${pct(r.high)} | ${count(r.games)} | ${r.time} |`).join('\n')}\n\n${g.source}`;
fill('results',`${picture}

<details>
<summary>대국 수, 계산 시간, 시드 보기</summary>

${groups.map(table).join('\n\n')}

기록 갱신일: ${updated}

</details>`);
await import('./hero.mjs'); // 첫 그림에도 점수율이 들어간다.
