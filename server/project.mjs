/** Finds the Supabase project of the AI server, creates it the first time, and installs schema.sql.
 *  Prints `ref=...` for the workflow. Needs SUPABASE_ACCESS_TOKEN. Refuses any organization that is not on the free plan. */
import fs from 'node:fs';import {randomBytes} from 'node:crypto';
const NAME='rummikub-ai',REGION='ap-northeast-2',token=process.env.SUPABASE_ACCESS_TOKEN;
if(!token)throw Error('SUPABASE_ACCESS_TOKEN is missing');
async function api(path,body){
  const reply=await fetch('https://api.supabase.com/v1'+path,{method:body?'POST':'GET',headers:{authorization:'Bearer '+token,'content-type':'application/json'},body:body&&JSON.stringify(body)}),text=await reply.text();
  if(!reply.ok)throw Error((body?'POST ':'GET ')+path+' '+reply.status+' '+text.slice(0,300));
  return JSON.parse(text||'null');
}
const wait=ms=>new Promise(ok=>setTimeout(ok,ms));
let project=(await api('/projects')).find(p=>p.name===NAME);
const orgs=await api('/organizations'),slug=project?.organization_slug||orgs[0]?.slug||orgs[0]?.id;
if(!project&&orgs.length!==1)throw Error('expected one organization, found '+orgs.length);
const {plan}=await api('/organizations/'+slug);if(plan!=='free')throw Error('the organization is on the plan "'+plan+'", not free: ask before going on');
if(!project){project=await api('/projects',{name:NAME,organization_slug:slug,region_selection:{type:'specific',code:REGION},db_pass:randomBytes(24).toString('base64url')});console.error('created',project.region);}
const ref=project.ref||project.id;
for(let i=0;;i++){
  const {status}=await api('/projects/'+ref);if(status==='ACTIVE_HEALTHY')break;
  if(i>40)throw Error('the project is '+status);
  console.error(status);await wait(10000);
}
const schema=fs.readFileSync(new URL('./schema.sql',import.meta.url),'utf8');
for(let i=0;;i++)try{await api('/projects/'+ref+'/database/query',{query:schema});break;}catch(error){if(i>5)throw error;console.error(error.message);await wait(10000);}
console.log('ref='+ref);
