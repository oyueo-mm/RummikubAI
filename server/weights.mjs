/** The network weights for Node: tests, benchmarks and the server build. They are never published in the clear.
 *  Reads core/weights/value.bin, or decrypts core/weights/value.bin.enc with WEIGHTS_KEY. */
import fs from 'node:fs';import {createDecipheriv,pbkdf2Sync} from 'node:crypto';
import {loadWeights} from '../research/rummi-core.js';
import {WASM_BASE64} from '../research/rummi-data.js';
const PLAIN=new URL('../core/weights/value.bin',import.meta.url),SEALED=new URL('../core/weights/value.bin.enc',import.meta.url);
/** The format of `openssl enc -aes-256-cbc -pbkdf2 -iter 200000 -salt` (scripts/harness/seal.sh). */
function unseal(data,key){
  const secret=pbkdf2Sync(key,data.subarray(8,16),200000,48,'sha256'),cipher=createDecipheriv('aes-256-cbc',secret.subarray(0,32),secret.subarray(32));
  return Buffer.concat([cipher.update(data.subarray(16)),cipher.final()]);
}
function read(){
  if(fs.existsSync(PLAIN))return fs.readFileSync(PLAIN);
  if(fs.existsSync(SEALED)&&process.env.WEIGHTS_KEY)return unseal(fs.readFileSync(SEALED),process.env.WEIGHTS_KEY);
  throw Error('No network weights: put them at core/weights/value.bin, or set WEIGHTS_KEY (see AGENTS.md)');
}
/** Fixed-point weights as loadWeights takes them. */
export async function packedWeights(){
  const raw=read();let w=new Float32Array(raw.buffer.slice(raw.byteOffset,raw.byteOffset+raw.byteLength));
  // Weights from before an input was added get zero rows for it, as Net::load in core/src/net.rs does.
  const H1=192,H2=32,TAIL=H1+H1*H2+2*H2+1;
  // A file with several networks (core/src/bin/bundle.rs) already has the current shape.
  const size=(await WebAssembly.instantiate(Buffer.from(WASM_BASE64,'base64'),{})).instance.exports.weights_len(),missing=w.length%size?size-w.length:0;
  if(missing<0||missing%H1)throw Error('weight shape mismatch');
  if(missing){const full=new Float32Array(size);full.set(w.subarray(0,w.length-TAIL));full.set(w.subarray(w.length-TAIL),size-TAIL);w=full;}
  let max=0;for(const x of w)max=Math.max(max,Math.abs(x));
  const scale=max/32767,q=Int16Array.from(w,x=>Math.round(x/scale));
  return{base64:Buffer.from(q.buffer).toString('base64'),scale};
}
/** After this, corePlan and takeAiTurn play the network models in this process. */
export const useWeights=async()=>loadWeights(await packedWeights());
