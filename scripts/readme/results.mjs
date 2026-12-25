// docs/readme/results.json으로 README의 성능 차트와 표를 다시 만든다.
import {fill,line,read,rect,save,text} from './art.mjs';
const {groups,updated}=JSON.parse(read('docs/readme/results.json')),pct=x=>x.toFixed(1)+'%',count=n=>n.toLocaleString('en-US')+'판';
const open=r=>r.low<=50&&r.high>=50; // 구간이 50%를 포함하면 우열을 말하지 않는다.
const rows=groups.flatMap(g=>g.rows),from=rows.some(r=>r.low<50)?0:50;

const picture=save('results','Value Net의 점수율. '+rows.map(r=>`${r.name} 상대 ${pct(r.score)}`).join(', '),({c,mobile:m,width})=>{
  const pad=m?18:28,left=m?pad:300,right=width-pad-(m?0:150),step=m?68:46,x=v=>left+(right-left)*(v-from)/(100-from);let y=m?36:44,body='',i=0;
  body+=text(pad,y,'Value Net의 점수율',{fill:c.ink,size:m?17:19,weight:700});y+=m?14:10;
  for(const group of groups){
    y+=m?24:26;body+=text(pad,y,group.title,{fill:c.sub,size:14,weight:600});y+=m?10:12;
    for(const r of group.rows){
      const mid=y+(m?54:step/2),color=open(r)?c.muted:c.mark,textY=m?y+22:mid,start=Math.min(x(50),x(r.score));
      body+=m?text(pad,textY,r.name,{fill:c.ink,size:16,weight:700})+text(pad,textY+17,r.about,{fill:c.sub,size:12}):text(pad,mid-3,r.name,{fill:c.ink,size:16,weight:700})+text(pad,mid+15,r.about,{fill:c.sub,size:13});
      body+=rect(left,mid-5,right-left,10,5,c.soft)+rect(start,mid-5,Math.abs(x(r.score)-x(50)),10,5,color,` class="b" style="animation-delay:${(.06*i).toFixed(2)}s"`);
      // 95% 신뢰구간
      body+=line(x(r.low),mid,x(r.high),mid,c.ink,2)+[r.low,r.high].map(v=>line(x(v),mid-8,x(v),mid+8,c.ink,2)).join('');
      body+=text(width-pad,m?textY:mid+3,pct(r.score),{fill:c.ink,size:m?18:20,weight:800,anchor:'end'})+(open(r)?text(width-pad-(m?70:76),m?textY:mid+3,'우열 불분명',{fill:c.sub,size:13,anchor:'end'}):'');
      if(!m)body+=text(width-pad,mid+20,`${r.low.toFixed(1)}–${pct(r.high)}`,{fill:c.sub,size:12,anchor:'end'});else body+=text(width-pad,textY+17,`${r.low.toFixed(1)}–${pct(r.high)}`,{fill:c.sub,size:12,anchor:'end'});
      y+=step;i++;
    }
  }
  y+=18;
  for(const v of from?[50,75,100]:[0,50,100])body+=text(x(v),y,v===50?'50% (대등)':v+'%',{fill:c.sub,size:13,anchor:v===from?'start':v===100?'end':'middle'});
  y+=m?18:24;
  return{height:y,css:'.b{transform-box:fill-box;transform-origin:0 50%;animation:b .9s cubic-bezier(.2,.8,.3,1) both}@keyframes b{from{transform:scaleX(0)}}',body:rect(.5,.5,width-1,y-1,16,c.card,` stroke="${c.edge}"`)+body};
});

const table=g=>`**${g.title}**\n\n| 상대 | 점수율 | 95% 신뢰구간 | 대국 수 | 수당 평균 시간 (Value Net / 상대) |\n| --- | ---: | ---: | ---: | ---: |\n${g.rows.map(r=>`| ${r.name} | ${pct(r.score)} | ${r.low.toFixed(1)}–${pct(r.high)} | ${count(r.games)} | ${r.time} |`).join('\n')}\n\n${g.source}`;
fill('results',`${picture}

<details>
<summary>대국 수, 계산 시간, 시드 보기</summary>

${groups.map(table).join('\n\n')}

기록 갱신일: ${updated}

</details>`);
await import('./hero.mjs'); // 첫 그림에도 점수율이 들어간다.
