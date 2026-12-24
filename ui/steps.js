/** Splits a finished turn into the moves a person would make: one meld at a time (no DOM access). */
const idsOf=meld=>new Set(meld.map(t=>t.id));
const same=(a,b)=>a.length===b.length&&a.every((t,i)=>t.id===b[i].id);

/**
 * Tables between `before` and `after`, each finishing one meld of `after`.
 * Every step holds the whole table, so a skipped or interrupted turn can jump to the last one.
 * placed: ids that come from the hand in this step. carried: ids moved here from another meld.
 */
export function turnSteps(before,after){
  const known=idsOf(before.flat()),cells=before.map(tiles=>({tiles:tiles.slice(),goal:-1})),open=new Set(),steps=[];
  const pairs=after.flatMap((meld,j)=>cells.map((cell,i)=>{const ids=idsOf(cell.tiles);return{i,j,shared:meld.filter(t=>ids.has(t.id)).length};})).filter(p=>p.shared);
  pairs.sort((a,b)=>b.shared-a.shared||a.i-b.i||a.j-b.j);
  const home=new Array(after.length).fill(null);
  for(const {i,j} of pairs)if(cells[i].goal<0&&!home[j]){cells[i].goal=j;home[j]=cells[i];}
  after.forEach((meld,j)=>{if(!home[j]||!same(home[j].tiles,meld))open.add(j);});
  while(open.size){
    // Take tiles out of a meld before closing it, so nothing is left lying loose if it can be avoided.
    const cost=j=>{const goal=idsOf(after[j]);return home[j]?home[j].tiles.filter(t=>!goal.has(t.id)).length:0;};
    const j=[...open].sort((a,b)=>cost(a)-cost(b)||a-b)[0],goal=idsOf(after[j]);open.delete(j);
    let cell=home[j];
    if(!cell)cells.push(cell=home[j]={tiles:[],goal:j});
    if(same(cell.tiles,after[j]))continue;
    const loose=cell.tiles.filter(t=>!goal.has(t.id)),own=idsOf(cell.tiles);
    const placed=after[j].filter(t=>!known.has(t.id)).map(t=>t.id),carried=after[j].filter(t=>known.has(t.id)&&!own.has(t.id)).map(t=>t.id);
    for(const other of cells)if(other!==cell)other.tiles=other.tiles.filter(t=>!goal.has(t.id));
    cell.tiles=after[j].slice();
    if(loose.length)cells.splice(cells.indexOf(cell)+1,0,{tiles:loose,goal:-1});
    steps.push({board:cells.filter(c=>c.tiles.length).map(c=>c.tiles.slice()),placed,carried});
  }
  return steps;
}
/** Time to look at the table before the first tile moves: longer for bigger turns, never quite the same. */
export function thinkingTime(steps,random=Math.random){
  const tiles=steps.reduce((n,s)=>n+s.placed.length+s.carried.length,0);
  return Math.round(Math.min(2600,700+steps.length*160+tiles*50)+random()*700);
}
/** Pause between two melds, long enough to read the one that just landed. */
export const pauseBetween=(random=Math.random)=>Math.round(330+random()*300);
/** A turn of many melds goes a little faster, never so fast that they blur: someone in a hurry can press to skip. */
export const turnSpeed=steps=>Math.min(1.3,Math.max(1,steps.length/9));
/** Sizes of the melds still to come. Their room is kept free from the start, so that what already lies there stays put. */
export const comingMelds=(steps,i)=>steps.at(-1).board.slice(steps[i].board.length).map(meld=>meld.length);
