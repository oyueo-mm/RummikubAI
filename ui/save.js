import {buildTiles,validateMeld} from '../engine.js';
/** A stored game is only resumed when it is a complete, legal 106-tile position. */
export function isSavedGame(saved){
  try{
    if(saved?.version!==1||!['ai','local'].includes(saved.gameMode))return false;
    const g=saved.game,known=new Map(buildTiles().map(t=>[t.id,t])),tiles=[...g.bag,...g.racks.flat(),...g.board.flat()];
    return g.racks.length===2&&!g.finished&&(g.active===0||g.active===1)&&Number.isSafeInteger(g.turn)&&Array.isArray(g.history)&&Array.isArray(g.log)&&g.opened.length===2&&
      tiles.length===106&&new Set(tiles.map(t=>t.id)).size===106&&tiles.every(t=>known.get(t.id)?.color===t.color&&known.get(t.id).value===t.value)&&g.board.every(m=>validateMeld(m).valid);
  }catch{return false;}
}
