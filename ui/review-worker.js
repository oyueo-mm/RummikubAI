/** Has turns that were already played judged by the server; laying out its answers would stutter on the page itself. */
import {coreReady} from '../research/rummi-core.js';
import {createRemote} from '../research/remote.js';
import {answerOf} from './review.js';
const remote=createRemote();
self.onmessage=async({data:{index,obs,placed}})=>{
  try{self.postMessage({index,entry:answerOf(await remote.judge(obs,placed),obs)});}
  catch(error){self.postMessage({index,error:error.message});}
};
self.postMessage({ready:coreReady()});
