// README의 첫 그림과 이야기가 쓰는 실제 대국. 관전 화면을 처음 열면 나오는 판과 같다.
import {createSpectator,spectatorFinished,stepSpectator} from '../../spectator.js';
import {playerObservation} from '../../engine.js';
import {CORE_MODELS,corePlan} from '../../research/rummi-core.js';
import {useWeights} from '../../server/weights.mjs';
await useWeights();
export const SEED=20261123;
export function replay(){
  const state=createSpectator(SEED,['value-net','strategic-plus']),hands=[[[0,14]],[[0,14]]],held=[],values=[];let before,laid=0;
  while(!spectatorFinished(state)){
    before=structuredClone(state.game);
    const {active:p,turn}=before,count=before.racks[p].length,most=p===0?corePlan(playerObservation(state.game,0),CORE_MODELS['exact-max']).plan?.used||0:0;
    stepSpectator(state);
    const after=state.game.racks[p].length;hands[p].push([turn,after]);
    const value=state.records.at(-1)?.value;if(p===0&&Number.isFinite(value))values.push([turn,value]); // AI가 스스로 예측한 승률
    if(most&&after>count)held.push({turn,count,most,after});
    laid=count-after;
  }
  const {turn,winner,racks,board}=state.game;
  if(winner!==0||racks[0].length)throw Error('기본 대국의 결과가 달라졌습니다. README 첫 부분의 설명을 직접 고치세요.');
  hands[1].push([turn,racks[1].length]);
  return{turn,laid,hands,held,values,rack:before.racks[0],before:before.board,after:board};
}
