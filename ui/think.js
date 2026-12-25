/** Asks the worker for AI turns, one at a time. A new question drops the one before it. */
import {takeTurn} from './turn.js';
const local=async(game,model)=>{const next=structuredClone(game),{action,method,value,engine}=await takeTurn(next,model);return{game:next,result:{action,method,value,engine}};};

export function createThinker(open=()=>new Worker(new URL('./turn-worker.js',import.meta.url),{type:'module'}),compute=local){
  let worker=null,ready=false,broken=false,job=null,count=0;
  const send=()=>{if(ready&&job&&!job.sent){job.sent=true;worker.postMessage({id:job.id,game:job.game,model:job.model});}};
  /** Without a working worker the turn is computed here, as slow as it may be. */
  const fallBack=()=>{broken=true;worker?.terminate();worker=null;const last=job;job=null;if(last)try{last.resolve(compute(last.game,last.model));}catch(error){last.reject(error);}};
  function warm(){
    if(worker||broken)return;
    ready=false;
    try{worker=open();}catch{return fallBack();}
    worker.onerror=fallBack;
    worker.onmessage=({data})=>{
      if(data.ready){ready=true;return send();}
      if(data.id!==job?.id)return;
      const {resolve,reject}=job;job=null;
      if(data.error)reject(Object.assign(Error(data.error),{code:data.code}));else resolve({game:data.game,result:data.result});
    };
  }
  return{
    warm,
    /** Resolves to {game, result}: the position after the turn of game.active. A dropped question never settles. */
    ask(game,model){
      if(job?.sent){worker?.terminate();worker=null;}
      return new Promise((resolve,reject)=>{job={id:++count,game,model,resolve,reject,sent:false};if(broken)return fallBack();warm();send();});
    }
  };
}
