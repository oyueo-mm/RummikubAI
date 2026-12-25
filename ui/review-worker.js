/** Judges turns that were already played, off the main thread. */
import {coreJudge,coreReady} from '../research/rummi-core.js';
import {answerOf} from './review.js';
self.onmessage=({data:{index,obs,placed}})=>{
  try{self.postMessage({index,entry:answerOf(coreJudge(obs,placed),obs)});}
  catch(error){self.postMessage({index,error:error.message});}
};
self.postMessage({ready:coreReady()});
