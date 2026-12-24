/** Plays comparison games off the main thread so the page stays responsive. */
import {simulateMatch} from '../engine.js';
import {matchupPlayers,matchupSeed,matchupWinner} from '../matchup.js';
self.onmessage=({data:{index,seed,models}})=>{
  try{
    const outcome=simulateMatch(matchupSeed(seed,index),matchupPlayers(models[0],models[1],index),180);
    self.postMessage({index,result:matchupWinner(outcome.winner,index),capped:outcome.capped});
  }catch(error){self.postMessage({index,error:error.message});}
};
// The engine loads with a top-level await; work sent before this point would be lost.
self.postMessage({ready:true});
