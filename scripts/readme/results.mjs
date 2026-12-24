// docs/readme/results.json으로 README의 성능 표와 차트(밝은/어두운 화면)를 다시 만든다.
import fs from 'node:fs';
const root=new URL('../../',import.meta.url),read=p=>fs.readFileSync(new URL(p,root),'utf8'),write=(p,s)=>fs.writeFileSync(new URL(p,root),s);
const {rows,updated}=JSON.parse(read('docs/readme/results.json')),pct=x=>x.toFixed(1)+'%',count=n=>n.toLocaleString('en-US')+'판';

function chart({ink,sub,grid,mark}){
  const width=800,left=230,right=600,top=52,step=62,bottom=top+step*rows.length,x=v=>left+(right-left)*v/100;
  const ticks=[0,25,50,75,100].map(v=>`<line x1="${x(v)}" x2="${x(v)}" y1="${top}" y2="${bottom}" stroke="${v===50?sub:grid}"${v===50?' stroke-dasharray="4 4"':''}/><text x="${x(v)}" y="${bottom+22}" text-anchor="middle" fill="${sub}" font-size="13">${v}%</text>`).join('');
  const body=rows.map((r,i)=>{const y=top+step*(i+.5);return `<text x="0" y="${y-3}" fill="${ink}" font-size="16" font-weight="600">${r.a}</text><text x="0" y="${y+17}" fill="${sub}" font-size="13">상대: ${r.b}</text><line x1="${x(r.low)}" x2="${x(r.high)}" y1="${y}" y2="${y}" stroke="${mark}" stroke-width="2"/>${[r.low,r.high].map(v=>`<line x1="${x(v)}" x2="${x(v)}" y1="${y-6}" y2="${y+6}" stroke="${mark}" stroke-width="2"/>`).join('')}<circle cx="${x(r.score)}" cy="${y}" r="5" fill="${mark}"/><text x="${right+30}" y="${y-3}" fill="${ink}" font-size="18" font-weight="600">${pct(r.score)}</text><text x="${right+30}" y="${y+17}" fill="${sub}" font-size="13">${r.low.toFixed(1)}–${pct(r.high)}, ${count(r.games)}</text>`;}).join('');
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${bottom+34}" font-family="system-ui,-apple-system,'Apple SD Gothic Neo','Malgun Gothic','Noto Sans KR',sans-serif" role="img" aria-label="모델별 점수율과 95% 신뢰구간"><text x="0" y="18" fill="${ink}" font-size="16" font-weight="600">점수율과 95% 신뢰구간</text><text x="${x(50)}" y="${top-10}" text-anchor="middle" fill="${sub}" font-size="13">50% = 대등</text>${ticks}${body}</svg>\n`;
}
write('docs/readme/results-light.svg',chart({ink:'#1f2328',sub:'#59636e',grid:'#d8dee4',mark:'#2a6fdb'}));
write('docs/readme/results-dark.svg',chart({ink:'#e6edf3',sub:'#9198a1',grid:'#30363d',mark:'#4c8dee'}));

const alt=rows.map(r=>`${r.a} 대 ${r.b} ${pct(r.score)}`).join(', ');
const block=`<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/results-dark.svg">
  <img src="docs/readme/results-light.svg" width="800" alt="${alt}">
</picture>

| 모델 | 상대 | 점수율 | 95% 신뢰구간 | 대국 수 | 수당 평균 시간 (모델 / 상대) |
| --- | --- | ---: | ---: | ---: | ---: |
${rows.map(r=>`| ${r.a} | ${r.b} | **${pct(r.score)}** | ${r.low.toFixed(1)}–${pct(r.high)} | ${count(r.games)} | ${r.time} |`).join('\n')}

<details>
<summary>측정에 쓴 시드와 실행 환경</summary>

${rows.map(r=>`- **${r.a} 대 ${r.b}:** ${r.source}`).join('\n')}
- 기록 갱신일: ${updated}

</details>`;
const start='<!-- results:start -->',end='<!-- results:end -->',readme=read('README.md'),from=readme.indexOf(start),to=readme.indexOf(end);
if(from<0||to<from)throw Error('README.md에 results 표시가 없습니다.');
write('README.md',readme.slice(0,from+start.length)+'\n'+block+'\n'+readme.slice(to));
