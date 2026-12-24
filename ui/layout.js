/** Pure sizing and ordering helpers for the table and the racks (no DOM access). */
export const TILE_RATIO=1.32;
export const TILE_GAP=2;
export const meldGapX=w=>Math.max(8,Math.round(w*.36));
export const meldGapY=w=>Math.max(7,Math.round(w*.26));

/** Height of melds (given as tile counts) wrapped into `width`, or Infinity when one cannot fit. */
export function boardHeight(melds,width,w){
  const gapX=meldGapX(w),gapY=meldGapY(w),rowHeight=Math.round(w*TILE_RATIO);
  let rows=1,x=0;
  for(const n of melds){
    const size=n*w+(n-1)*TILE_GAP;
    if(size>width)return Infinity;
    if(x&&x+gapX+size>width){rows++;x=size;}else x+=(x?gapX:0)+size;
  }
  return rows*rowHeight+(rows-1)*gapY;
}
/** Largest tile width that shows the whole table without scrolling. */
export function fitBoard(melds,width,height,{min=20,max=60,keep=0}={}){
  let best=min;
  for(let w=max;w>min;w--)if(boardHeight(melds,width,w)<=height){best=w;break;}
  // One more meld should not resize the whole table: stay at the previous size while it fits and is not far too small.
  return keep>=min&&keep<=best&&best<keep*1.25?keep:best;
}
/** Rack grid that never needs horizontal scrolling. Counts are bucketed so one draw rarely resizes it. */
export function fitRack(count,width,{min=36,max=58,rows=2,maxRows=4,gap=4,bucket=2,floor=14}={}){
  const slots=Math.max(floor,Math.ceil(count/bucket)*bucket);
  let best=null;
  for(let r=rows;r<=maxRows;r++){
    const cols=Math.ceil(slots/r),w=Math.min(max,Math.floor((width-(cols-1)*gap)/cols));
    if(!best||w>best.w)best={cols,w,rows:r};
    if(w>=min)return best;
  }
  return {...best,w:Math.max(16,best.w)};
}
/** Keep surviving melds in the slot where the viewer last saw them; melds are only reordered, never changed. */
export function stableBoard(before,after){
  const slots=new Array(before.length).fill(null),rest=[];
  const pairs=[];
  after.forEach((meld,j)=>before.forEach((old,i)=>{
    const ids=new Set(old.map(t=>t.id)),shared=meld.filter(t=>ids.has(t.id)).length;
    if(shared)pairs.push({i,j,shared});
  }));
  pairs.sort((a,b)=>b.shared-a.shared||a.i-b.i||a.j-b.j);
  const placed=new Set();
  for(const {i,j} of pairs)if(!slots[i]&&!placed.has(j)){slots[i]=after[j];placed.add(j);}
  after.forEach((meld,j)=>{if(!placed.has(j))rest.push(meld);});
  return [...slots.filter(Boolean),...rest];
}
