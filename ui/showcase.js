/** The last turn of a real game (seed 310, Value Net against Strategic+), shown on the home page. */
import {replayRecord} from './record.js';
import {decodeGame} from './share.js';
import {turnSteps} from './steps.js';
const GAME='FgD7uA_Zl3Ca7JDHXweUDN3M1oKWFoxM-jIrjWghOyhNlkdJeVOcD3EBi39NaoAJGDTFKUIDEK1SrpE8i8ciIlVwSW7YIHhyxTiTjM2gesqHUCZn0Cm8OM1ywT9sfhx1QRIghyZRcAABChs00AEPDuw6AicO3BnAi-GGDvAARvhlUS-P-HjYZQCR_DfPxgAk_4eEnUKiChIwbSDODADbYY6fcDBDzgbeJRDUKdAZAjGDDE8IZ4_UGpU0CFEjEkSZRcOtX0iLl-RiG_mZhwroO8EvhYYybaGKFS0swZZ';
export function showcase(){
  const record=decodeGame(GAME),{frames}=replayRecord(record),before=frames.at(-2),steps=turnSteps(before.board,frames.at(-1).board),rack=before.racks[1].slice().sort((a,b)=>a.value-b.value||a.color.localeCompare(b.color));
  return{turn:record.turns.length,before:before.board,rack,steps,after:steps.at(-1).board};
}
