/** Has a whole game judged in the background, the turns of the first player first. */
import {questionOf} from './review.js';
/** `slots` questions are open at a time, so that the worker can put several into one request to the server. */
export function createAnalyst({onProgress,open=()=>new Worker(new URL('./review-worker.js',import.meta.url),{type:'module'}),slots=12}){
  let worker=null,run=0;const seen=new Map();
  function stop(){run++;worker?.terminate();worker=null;}
  /** Returns {entries, done, total, failed}; it fills up while the worker answers. Asking again continues where it stopped. */
  function study(reel){
    stop();
    const {record}=reel,key=record.id+' '+record.at+' '+record.turns.length,total=reel.records.length;
    const study=seen.get(key)||{entries:Array(total).fill(null),done:0,total,failed:false};
    seen.delete(key);seen.set(key,study);if(seen.size>8)seen.delete(seen.keys().next().value);
    study.failed=false;
    const mine=run,queue=[0,1].flatMap(p=>reel.records.flatMap((r,i)=>r.player===p&&!study.entries[i]?[i]:[]));
    study.done=total-queue.length;
    if(!queue.length)return study;
    const drop=()=>{if(mine!==run)return;stop();study.failed=true;onProgress(study);};
    const next=()=>{const index=queue.shift();if(index!==undefined)worker.postMessage({index,...questionOf(reel,index)});};
    try{worker=open();}catch{drop();return study;}
    worker.onerror=drop;
    worker.onmessage=({data})=>{
      if(mine!==run)return;
      if('ready' in data){if(!data.ready)return drop();for(let i=0;i<slots;i++)next();return;}
      if(data.error)return drop();
      study.entries[data.index]=data.entry;study.done++;next();
      if(study.done===total)stop();
      onProgress(study);
    };
    return study;
  }
  return{study,stop};
}
