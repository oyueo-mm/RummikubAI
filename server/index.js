/** Entry point on Vercel (Node). scripts/build-server.mjs puts the weights and the counter's name next to it. */
import {loadWeights} from '../research/rummi-core.js';
import {COUNTER,WEIGHTS} from './weights-data.js';
import {createBudget} from './budget.js';
import {createHandler} from './handler.js';
import {serve} from './node.js';
import {DATABASE} from '../ui/collect.js';
loadWeights(WEIGHTS);
const cpu=()=>{const {user,system}=process.cpuUsage();return(user+system)/1000;};
/** Counted in memory only: addresses are never stored. */
const asked=new Map();let date='';
async function spend(who,more){
  const today=new Date().toISOString().slice(0,10);if(today!==date){asked.clear();date=today;}
  const total=(asked.get(who)||0)+more;asked.set(who,total);return total;
}
export default serve(createHandler({origins:['https://oyueo-mm.github.io'],spend,whoIs:async request=>request.headers.get('x-real-ip')||'',budget:createBudget({database:DATABASE,id:COUNTER,cpu})}));
