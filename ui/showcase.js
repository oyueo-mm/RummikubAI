/** The last turn of a real game, shown on the home page: seed 20261123, Value Net against Strategic+, the first game of the spectator page. */
import {replayRecord} from './record.js';
import {decodeGame} from './share.js';
import {turnSteps} from './steps.js';
const GAME='FgD76PEOAjQp3NnHr0xerMQgzJidwvhDqQHAGQYRK9Kp8tApbHpMSK-sHDHgUm_qt1LYsNE4ySGPcukXEA_olgbWSDnssy6iGmnrkDStUpRRdfMbwMFSONJWtZVOi502CBBEIMMHEBsX1gAEPDB0VQAicN0tqACJELsX1jEWGXfWA2LLOhIYACN8SLGjyI_4cyzmCR_DlVxIk_4cO62oowcE1pDaDZwbVsDDAgtAai6qDhxIoZyieDchg5FxTeV4Fq5eHKrsBXTsQJfD0qdRDWR2CSBGNHkSSxcwHNTZwxQuALjyMWTMZ';
/** Two turns before the end the AI could have laid most of its hand and drew instead (checked by tests/ui.test.js). */
export const HELD={turn:63,count:41,most:38};
export function showcase(){
  const record=decodeGame(GAME),{frames}=replayRecord(record),before=frames.at(-2),own=frames.at(-1).winner,steps=turnSteps(before.board,frames.at(-1).board),rack=before.racks[own].slice().sort((a,b)=>a.value-b.value||a.color.localeCompare(b.color));
  return{turn:record.turns.length,before:before.board,rack,steps,after:steps.at(-1).board,frames,own};
}
