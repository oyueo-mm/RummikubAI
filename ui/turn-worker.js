/** Computes one AI turn off the main thread: with a large hand a turn can take seconds, and the page must not freeze. */
import {takeAiTurn} from '../engine.js';
self.onmessage=({data:{id,game,model}})=>{
  try{const {action,method,value}=takeAiTurn(game,game.active,model);self.postMessage({id,game,result:{action,method,value}});}
  catch(error){self.postMessage({id,error:error.message});}
};
// The engine loads with a top-level await; work sent before this point would be lost.
self.postMessage({ready:true});
