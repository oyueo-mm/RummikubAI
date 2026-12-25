/** One AI turn, wherever that AI lives: the network models are asked from the server, all others are computed here. */
import {createGame,playerObservation,takeAiTurn} from '../engine.js';
import {NET_MODELS,coreReady} from '../research/rummi-core.js';
import {createRemote} from '../research/remote.js';
const shared=createRemote();
export async function takeTurn(game,model,remote=shared){
  const p=game.active;
  if(game.finished||!NET_MODELS.has(model)||!coreReady())return takeAiTurn(game,p,model);
  const {engine,...decision}=await remote.plan(playerObservation(game,p),model);
  return{...takeAiTurn(game,p,model,decision),engine};
}
/** A whole game between two models, for comparisons. */
export async function playMatch(seed,models,turnLimit){
  const game=createGame(seed);
  while(!game.finished&&game.turn<=turnLimit)await takeTurn(game,models[game.active]);
  return{winner:game.finished?game.winner:null,capped:!game.finished};
}
