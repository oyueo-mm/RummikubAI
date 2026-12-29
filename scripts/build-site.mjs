/** Assemble the published site: node scripts/build-site.mjs <directory> <version>
 *  Code and styles live in a folder named after the version. Browsers cache files for minutes, and
 *  with fixed names a returning visitor could run a mix of old and new modules. */
import fs from 'node:fs';import path from 'node:path';
import {writePages} from './pages.mjs';
const [out,version]=process.argv.slice(2);
if(!out||!/^[\w-]+$/.test(version||''))throw Error('Usage: build-site.mjs <directory> <version>');
const top=['icon.svg','icon.png','og.png','manifest.webmanifest',...['fonts','art'].flatMap(folder=>fs.readdirSync(folder).map(name=>folder+'/'+name))],code=['app.js','engine.js','draft.js','hold.js','tile-layout.js','spectator.js','matchup.js','sound.js','styles.css','docs/readme/results.json'];
for(const folder of ['ui','research'])for(const name of fs.readdirSync(folder))if(name.endsWith('.js'))code.push(folder+'/'+name);
if(!/SERVER='https:/.test(fs.readFileSync('research/remote.js','utf8')))throw Error('research/remote.js has no server address');
const copy=(name,to)=>{const target=path.join(out,to);fs.mkdirSync(path.dirname(target),{recursive:true});fs.copyFileSync(name,target);};
for(const name of top)copy(name,name);
for(const name of code)copy(name,'v-'+version+'/'+name);
/** Every module the page imports, so that the browser can fetch them together instead of one level at a time. */
const needed=new Set();
(function follow(name){
  if(needed.has(name))return;needed.add(name);
  for(const [,ref] of fs.readFileSync(name,'utf8').matchAll(/^import\s(?:[^;'"]+\sfrom\s)?['"](\.[^'"]+)['"]/gm))follow(path.posix.join(path.posix.dirname(name),ref));
})('app.js');
const preload=[...needed].filter(name=>name!=='app.js'&&name!=='research/rummi-data.js').map(name=>'<link rel="modulepreload" href="./'+name+'">\n').join('');
const page=fs.readFileSync('index.html','utf8').replace('</head>',preload+'</head>').replace(/(["'])\.\/((?:[\w-]+\/)*[\w-]+\.(?:js|css))\1/g,(match,quote,name)=>{
  if(top.includes(name))return match;
  if(!code.includes(name))throw Error('index.html uses an unpublished file: '+name);
  return quote+'./v-'+version+'/'+name+quote;
});
fs.writeFileSync(path.join(out,'index.html'),page);
const pages=writePages(out);
console.log('Built '+(top.length+code.length+pages.length+1)+' files for version '+version);
