// README 차트가 함께 쓰는 색, 글꼴, 파일 입출력. GitHub의 밝은/어두운 화면마다 한 장씩 만든다.
import fs from 'node:fs';
const root=new URL('../../',import.meta.url);
export const read=p=>fs.readFileSync(new URL(p,root),'utf8');
const write=(p,s)=>fs.writeFileSync(new URL(p,root),s);
const THEMES={
  light:{ink:'#1f2328',sub:'#59636e',grid:'#d8dee4',mark:'#2a6fdb',muted:'#7d8590',surface:'#ffffff'},
  dark:{ink:'#e6edf3',sub:'#9198a1',grid:'#30363d',mark:'#4c8dee',muted:'#8b949e',surface:'#0d1117'}
};
const escape=s=>String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/"/g,'&quot;');
export const text=(x,y,value,{fill,size=14,weight=400,anchor='start'})=>`<text x="${x}" y="${y}" fill="${fill}" font-size="${size}" font-weight="${weight}" text-anchor="${anchor}">${escape(value)}</text>`;
export const line=(x1,y1,x2,y2,stroke,width=1,dash='')=>`<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="${stroke}" stroke-width="${width}"${dash?` stroke-dasharray="${dash}"`:''}/>`;
/** draw(theme) returns {height, body}; both files share one alt text. */
export function save(name,alt,draw,width=600){
  for(const [theme,colors] of Object.entries(THEMES)){
    const {height,body}=draw(colors);
    write(`docs/readme/${name}-${theme}.svg`,`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" font-family="system-ui,-apple-system,'Apple SD Gothic Neo','Malgun Gothic','Noto Sans KR',sans-serif" role="img" aria-label="${escape(alt)}">${body}</svg>\n`);
  }
  return `<picture>\n  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/${name}-dark.svg">\n  <img src="docs/readme/${name}-light.svg" width="${width}" alt="${escape(alt)}">\n</picture>`;
}
/** Replace what stands between <!-- name:start --> and <!-- name:end --> in README.md. */
export function fill(name,block){
  const start=`<!-- ${name}:start -->`,end=`<!-- ${name}:end -->`,readme=read('README.md'),from=readme.indexOf(start),to=readme.indexOf(end);
  if(from<0||to<from)throw Error(`README.md에 ${name} 표시가 없습니다.`);
  write('README.md',readme.slice(0,from+start.length)+'\n'+block+'\n'+readme.slice(to));
}
