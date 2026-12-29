/** Asks the AI server about positions. Only what the player to move can see is sent. */
import {CORE_MODELS,encodeQuestion,readAnswer} from './rummi-core.js';
/** Public address of the server (server/handler.js); the weights stay there. Moving the server changes only this line. */
export const SERVER='https://tile-ai-server.vercel.app/api/move';
/** Questions in one request. One with an empty bag takes the server seconds and goes alone. */
export const MAX_ASKS=4;

/** `code`: 'too-many' when this visitor's day is used up, 'resting' when the server has used what the free plan allows, else 'unreachable'. */
const SAY={'too-many':'오늘 서버에 물어볼 수 있는 횟수를 다 썼어요.',resting:'AI 서버가 잠시 쉬고 있어요.',unreachable:'AI 서버에 연결하지 못했어요.'};
export class ServerError extends Error{
  constructor(code){super(SAY[code]);this.name='ServerError';this.code=code;}
}
const pause=ms=>new Promise(ok=>setTimeout(ok,ms));
const base64=bytes=>btoa(String.fromCharCode(...bytes));

/** Questions that come within a few milliseconds share a request. */
export function createRemote({server=SERVER,send=(url,options)=>fetch(url,options),wait=pause,timeout=15000,tries=3}={}){
  let queue=[],timer=null;
  /** The answers, or null when asking again may help. */
  async function post(asks){
    const stop=new AbortController(),timer=setTimeout(()=>stop.abort(),timeout);
    try{
      const reply=await send(server,{method:'POST',credentials:'omit',referrerPolicy:'no-referrer',signal:stop.signal,body:JSON.stringify({v:1,asks})});
      if(reply.status===429)throw new ServerError('too-many');
      if(reply.status===503)throw new ServerError('resting');
      const body=reply.ok?await reply.json():null;
      return body?.answers?.length===asks.length?body:null;
    }catch(error){if(error instanceof ServerError)throw error;return null;}
    finally{clearTimeout(timer);}
  }
  async function deliver(batch,left=tries){
    try{
      const body=await post(batch.map(job=>job.ask));
      if(body)return batch.forEach((job,i)=>{const {play,...rest}=body.answers[i];job.resolve({play:play&&Array.from(play,Number),...rest,engine:body.engine});});
      if(left<=1)throw new ServerError('unreachable');
    }catch(error){return batch.forEach(job=>job.reject(error));}
    await wait(500*3**(tries-left));
    // Too much work for one request would fail again: ask in halves.
    const half=batch.length>1?Math.ceil(batch.length/2):batch.length;
    await Promise.all([batch.slice(0,half),batch.slice(half)].filter(part=>part.length).map(part=>deliver(part,left-1)));
  }
  function flush(){
    timer=null;const light=queue.filter(job=>!job.heavy);
    while(light.length)deliver(light.splice(0,MAX_ASKS));
    for(const job of queue)if(job.heavy)deliver([job]);
    queue=[];
  }
  function put(obs,model,placed){
    const {bytes,seed}=encodeQuestion(obs,CORE_MODELS[model],placed);
    return new Promise((resolve,reject)=>{
      queue.push({heavy:!obs.bagCount,ask:{model,bytes:base64(bytes),seed,judge:!!placed},resolve,reject});
      timer??=setTimeout(flush,8);
    }).then(({engine,...answer})=>({engine,answer:readAnswer(obs,answer)}));
  }
  return{
    /** Like corePlan, plus the server's `engine` tag. */
    plan:(obs,model)=>put(obs,model,null).then(({engine,answer})=>({...answer,engine})),
    /** Like coreJudge. */
    judge:(obs,placed)=>put(obs,'value-net',placed).then(({answer})=>answer)
  };
}
