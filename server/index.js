/** Entry point on Supabase Edge Functions (Deno). scripts/build-server.mjs puts the weights next to it. */
import {loadWeights} from '../research/rummi-core.js';
import {WEIGHTS} from './weights-data.js';
import {createHandler} from './handler.js';
loadWeights(WEIGHTS);
const env=name=>Deno.env.get(name)||'',base=env('SUPABASE_URL'),key=env('SUPABASE_SERVICE_ROLE_KEY')||JSON.parse(env('SUPABASE_SECRET_KEYS')||'{}').default;
const text=new TextEncoder(),secret=crypto.subtle.importKey('raw',text.encode(key),{name:'HMAC',hash:'SHA-256'},false,['sign']);
/** A visitor's address, unreadable without the server's key and different every day. */
async function whoIs(request){
  const address=request.headers.get('cf-connecting-ip')||(request.headers.get('x-forwarded-for')||'').split(',')[0].trim();
  const sign=await crypto.subtle.sign('HMAC',await secret,text.encode(new Date().toISOString().slice(0,10)+' '+address));
  return Array.from(new Uint8Array(sign).subarray(0,12),x=>x.toString(16).padStart(2,'0')).join('');
}
async function spend(who,more){
  const reply=await fetch(base+'/rest/v1/rpc/spend',{method:'POST',headers:{apikey:key,authorization:'Bearer '+key,'content-type':'application/json'},body:JSON.stringify({who,more}),signal:AbortSignal.timeout(1500)});
  if(!reply.ok)throw Error('counter '+reply.status);
  return reply.json();
}
Deno.serve(createHandler({origins:['https://oyueo-mm.github.io'],spend,whoIs}));
