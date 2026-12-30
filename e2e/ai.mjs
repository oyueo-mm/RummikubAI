// The AI server of the checks in a thread of its own: a long move must not keep the pages from their files.
import {parentPort} from 'node:worker_threads';
import {createHandler} from '../server/handler.js';
import {useWeights} from '../server/weights.mjs';
await useWeights();
const answer=createHandler({origins:['page'],log:{error(){}}});
parentPort.on('message',async({id,body})=>{
  const reply=await answer(new Request('http://x/',{method:'POST',body,headers:{origin:'page'}}));
  parentPort.postMessage({id,status:reply.status,text:await reply.text()});
});
