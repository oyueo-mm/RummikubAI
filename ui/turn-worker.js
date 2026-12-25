/** Computes one AI turn off the main thread: with a large hand a turn can take seconds, and the page must not freeze. */
import {takeTurn} from './turn.js';
self.onmessage=async({data:{id,game,model}})=>{
  try{const {action,method,value,engine}=await takeTurn(game,model);self.postMessage({id,game,result:{action,method,value,engine}});}
  catch(error){self.postMessage({id,error:error.message,code:error.code});}
};
// The engine loads with a top-level await; work sent before this point would be lost.
self.postMessage({ready:true});
