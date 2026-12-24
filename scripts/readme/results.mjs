// docs/readme/results.json으로 README의 성능 차트와 표를 다시 만든다.
import {fill,line,read,save,text} from './svg.mjs';
const {groups,updated}=JSON.parse(read('docs/readme/results.json')),pct=x=>x.toFixed(1)+'%',count=n=>n.toLocaleString('en-US')+'판';
const open=r=>r.low<=50&&r.high>=50; // 구간이 50%를 포함하면 우열을 말하지 않는다.
const rows=groups.flatMap(g=>g.rows);

const picture=save('results','Value Net의 점수율. '+rows.map(r=>`${r.name} 상대 ${pct(r.score)}`).join(', '),c=>{
  const left=205,right=430,step=46,x=v=>left+(right-left)*v/100;let y=30,body='';
  body+=text(x(50),14,'50% = 대등',{fill:c.sub,size:13,anchor:'middle'});
  for(const group of groups){
    body+=text(0,y+10,group.title,{fill:c.sub,size:13,weight:600});y+=22;
    const top=y,bottom=y+step*group.rows.length;
    for(const v of [0,50,100])body+=line(x(v),top,x(v),bottom,v===50?c.muted:c.grid,1,v===50?'4 4':'');
    for(const r of group.rows){
      const mid=y+step/2,color=open(r)?c.muted:c.mark;
      body+=text(0,mid-3,r.name,{fill:c.ink,size:16,weight:600})+text(0,mid+15,r.about,{fill:c.sub,size:13});
      body+=line(x(r.low),mid,x(r.high),mid,color,2)+[r.low,r.high].map(v=>line(x(v),mid-6,x(v),mid+6,color,2)).join('');
      body+=`<circle cx="${x(r.score)}" cy="${mid}" r="5" fill="${open(r)?c.surface:color}" stroke="${color}" stroke-width="2"/>`;
      body+=text(right+22,mid-3,pct(r.score),{fill:c.ink,size:17,weight:600})+(open(r)?text(598,mid-3,'우열 불분명',{fill:c.sub,size:13,anchor:'end'}):'');
      body+=text(right+22,mid+15,`${r.low.toFixed(1)}–${pct(r.high)}`,{fill:c.sub,size:13});
      y+=step;
    }
    y+=16;
  }
  for(const v of [0,50,100])body+=text(x(v),y+2,v+'%',{fill:c.sub,size:13,anchor:'middle'});
  return{height:y+10,body};
});

const table=g=>`**${g.title}**\n\n| 상대 | 점수율 | 95% 신뢰구간 | 대국 수 | 수당 평균 시간 (Value Net / 상대) |\n| --- | ---: | ---: | ---: | ---: |\n${g.rows.map(r=>`| ${r.name} | ${pct(r.score)} | ${r.low.toFixed(1)}–${pct(r.high)} | ${count(r.games)} | ${r.time} |`).join('\n')}\n\n${g.source}`;
fill('results',`${picture}

<details>
<summary>대국 수, 계산 시간, 시드 보기</summary>

${groups.map(table).join('\n\n')}

기록 갱신일: ${updated}

</details>`);
