/** How soon can a hand make the first 30 points? Deals one player's hand and draws one tile at a time until the exact
 *  solver finds a legal opening from the hand alone. Numbers on the public rule and strategy pages come from here.
 *  node bench/opening-odds.mjs [hands=1000000] [first seed=91000000] */
import {createGame,playerObservation,solveRack} from '../engine.js';
import {corePlan,CORE_MODELS} from '../research/rummi-core.js';
const hands=Number(process.argv[2]||1000000),seed=Number(process.argv[3]||91000000);
const at={},byJokers=[[0,0],[0,0],[0,0]];let checked=0;
for(let k=0;k<hands;k++){
  const game=createGame(seed+k),order=[...game.racks[0],...game.bag],jokers=order.slice(0,14).filter(t=>t.color==='joker').length;
  let n=14;
  for(;;n++){
    game.racks[0]=order.slice(0,n);
    const {plan}=corePlan(playerObservation(game,0),CORE_MODELS['exact-max']),opens=!!plan&&plan.used>0;
    // the older solver was written separately: every thousandth hand is asked twice
    if(n===14&&k%1000===0){const other=solveRack(game.racks[0]).used>0;if(other!==opens)throw Error('solvers disagree on seed '+(seed+k));checked++;}
    if(opens)break;
  }
  at[n]=(at[n]||0)+1;byJokers[jokers][0]++;if(n===14)byJokers[jokers][1]++;
}
let sum=0;
for(const n of Object.keys(at).map(Number).sort((a,b)=>a-b)){sum+=at[n];console.log(n+' tiles (after '+(n-14)+' draws): '+(100*sum/hands).toFixed(2)+'%');}
byJokers.forEach(([all,open],j)=>console.log(j+' jokers in the first 14: '+all+' hands, '+(100*open/all).toFixed(2)+'% open at once'));
console.log(hands+' hands, seeds '+seed+'-'+(seed+hands-1)+', '+checked+' compared with the second solver');
