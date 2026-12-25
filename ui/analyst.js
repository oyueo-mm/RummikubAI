/** Has a whole game judged in the background, the turns of the first player first. */
import {questionOf} from './review.js';
export function createAnalyst({onProgress,open=()=>new Worker(new URL('./review-worker.js',import.meta.url),{type:'module'}),size=()=>Math.min(3,Math.max(1,(globalThis.navigator?.hardwareConcurrency||2)-1))}){
  let workers=[],run=0;const seen=new Map();
  function stop(){run++;workers.forEach(w=>w.terminate());workers=[];}
  /** Returns {entries, done, total, failed}; it fills up while the workers answer. Asking again continues where it stopped. */
  function study(reel){
    stop();
    const {record}=reel,key=record.id+' '+record.at+' '+record.turns.length,total=reel.records.length;
    const study=seen.get(key)||{entries:Array(total).fill(null),done:0,total,failed:false};
    seen.delete(key);seen.set(key,study);if(seen.size>8)seen.delete(seen.keys().next().value);
    study.failed=false;
    const mine=run,queue=[0,1].flatMap(p=>reel.records.flatMap((r,i)=>r.player===p&&!study.entries[i]?[i]:[]));
    study.done=total-queue.length;
    const count=Math.min(size(),queue.length);let waiting=count;
    const lose=(worker,index)=>{
      worker.terminate();if(index!==null)queue.unshift(index);
      if(--waiting===0&&study.done<total){study.failed=true;onProgress(study);}
    };
    for(let k=0;k<count;k++){
      let worker,current=null,lost=false;
      const drop=()=>{if(mine!==run||lost)return;lost=true;lose(worker,current);};
      const next=()=>{current=queue.shift()??null;if(current===null){worker.terminate();waiting--;return;}worker.postMessage({index:current,...questionOf(reel,current)});};
      try{worker=open();}catch{worker={terminate(){}};drop();continue;}
      workers.push(worker);worker.onerror=drop;
      worker.onmessage=({data})=>{
        if(mine!==run||lost)return;
        if('ready' in data)return data.ready?next():drop();
        if(data.error)return drop();
        study.entries[data.index]=data.entry;study.done++;next();onProgress(study);
      };
    }
    return study;
  }
  return{study,stop};
}
