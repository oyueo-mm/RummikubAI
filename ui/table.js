/** Where every meld lies on the play table (pure, no DOM). The player chooses the place; the rest never moves without need.
 *  The table is a grid of rows and half-tile columns. `u` and `r` count them and grow when the tiles have to become smaller.
 *  table: {w, u, r, width, height, spots:[{ids, x, y}]}, where w is the tile width in pixels and x counts half tiles. */
import {TILE_GAP,TILE_RATIO} from './layout.js';
export const cellWidth=w=>(w+TILE_GAP)/2;
export const rowHeight=w=>w*TILE_RATIO+Math.max(7,w*.26);
const ROW=3.2;// a row is about as far as this many half tiles
const room=(width,height,w)=>({u:Math.floor((width+TILE_GAP)/cellWidth(w)),r:Math.floor((height+rowHeight(w)-w*TILE_RATIO)/rowHeight(w))});
/** The free place nearest to (x, y) for `n` tiles, with at least half a tile between melds, or null. */
export function nearestFree({u,r},spots,n,x,y,rowCost=ROW){
  let best=null,least=Infinity;
  for(let row=0;row<r;row++){
    const down=Math.abs(row-y)*rowCost;if(down>=least)continue;
    const others=spots.filter(s=>s.y===row);
    for(let col=0;col+2*n<=u;col++){
      const cost=down+Math.abs(col-x);
      if(cost<least&&others.every(s=>col+2*n<s.x||s.x+2*s.n<col)){least=cost;best={x:col,y:row};}
    }
  }
  return best;
}
/** Near the middle, along the rows first: where a meld goes when nobody chose a place. */
export const freePlace=(table,spots,n)=>nearestFree(table,spots,n,(table.u-2*n)/2,(table.r-1)/2,6);
export const withSize=spots=>spots.map(s=>({...s,n:s.ids.length}));

/** Where a meld would like to be: where it was, or where most of its tiles were, each tile staying in its place. */
function wanted(ids,spots){
  let best=null,most=0;
  for(const spot of spots){
    const shared=ids.filter(id=>spot.ids.includes(id));
    if(shared.length>most){most=shared.length;best={x:spot.x+2*(spot.ids.indexOf(shared[0])-ids.indexOf(shared[0])),y:spot.y,same:shared.length===ids.length&&spot.ids.length===ids.length};}
  }
  return best;
}
/** How far everything moves when the grid changes size: the middle stays the middle, and nothing falls off while there is room. */
function shiftOf(before,after,low,high){
  const middle=Math.floor((after-before)/2);
  return high-low>after?middle:Math.min(after-high,Math.max(-low,middle));
}
function attempt(table,size,wishes,extra){
  if(wishes.some(m=>2*m.ids.length>size.u))return null;
  const old=table?.spots||[],dx=old.length?shiftOf(table.u,size.u,Math.min(...old.map(s=>s.x)),Math.max(...old.map(s=>s.x+2*s.ids.length))):0,dy=old.length?shiftOf(table.r,size.r,Math.min(...old.map(s=>s.y)),Math.max(...old.map(s=>s.y+1))):0;
  const placed=[];let moved=0;
  // What already lies there comes first, then what the player or the AI changed, then what is new.
  for(const m of [...wishes].sort((a,b)=>a.rank-b.rank)){
    const n=m.ids.length,at=m.at&&{x:m.at.x+dx,y:m.at.y+dy},spot=at?nearestFree(size,placed,n,at.x,at.y):freePlace(size,placed,n);
    if(!spot)return null;
    if(m.rank===0&&(spot.x!==at.x||spot.y!==at.y))moved++;
    placed.push({ids:m.ids,n,...spot});
  }
  const spots=placed.map(({ids,x,y})=>({ids,x,y}));
  for(const n of extra){const spot=freePlace(size,placed,Math.min(n,Math.floor(size.u/2)));if(!spot)return null;placed.push({n,...spot});}
  return{spots,moved};
}
/** Everything in reading order, row by row and centred; only used when the places chosen before would make the tiles far smaller. */
function pack(size,wishes,extra){
  const rows=[[]];let x=0;
  const items=[...[...wishes].sort((a,b)=>(a.at?a.at.y:99)-(b.at?b.at.y:99)||(a.at?a.at.x:0)-(b.at?b.at.x:0)).map(m=>({ids:m.ids,n:m.ids.length})),...extra.map(n=>({n}))];
  for(const item of items){
    if(2*item.n>size.u)return null;
    if(x&&x+1+2*item.n>size.u){rows.push([]);x=0;}
    if(x)x++;rows.at(-1).push({...item,x});x+=2*item.n;
  }
  const top=Math.max(0,Math.floor((size.r-rows.length)/2));
  return{rows:rows.length,spots:rows.flatMap((row,y)=>{const end=row.at(-1),left=Math.floor((size.u-(end?end.x+2*end.n:0))/2);return row.filter(m=>m.ids).map(m=>({ids:m.ids,x:m.x+left,y:y+top}));})};
}
/** The next table for `melds` (lists of tile ids). wish: {ids, x, y}, the place the player chose for one meld. extra: sizes that must still fit. */
export function arrange(table,{melds,width,height,max,min=20,wish=null,extra=[]}){
  const old=table?.spots||[],chosen=wish&&[...wish.ids].sort().join();
  const wishes=melds.map(ids=>{
    if(chosen&&[...ids].sort().join()===chosen)return{ids,at:{x:wish.x,y:wish.y},rank:1};
    const at=wanted(ids,old);return{ids,at,rank:!at?2:at.same?0:1};
  });
  const same=table&&table.width===width&&table.height===height,first=same?Math.min(table.w,max):max;
  const done=(w,size,spots)=>({w,...size,width,height,spots});
  let packed=null,loose=null;
  // A full table on a small phone takes somewhat smaller tiles rather than scroll.
  for(let w=max;w>=Math.min(min,16)&&!packed;w--){const size=room(width,height,w),p=pack(size,wishes,extra);if(p&&p.rows<=size.r)packed={w,size,spots:p.spots};}
  // Sizes are left in steps, so that one more meld does not resize the table every turn.
  for(let w=first;w>=min;w=same&&w===first?Math.floor(w*.92):w-1){
    if(packed&&w<packed.w*.72)break;
    const size=room(width,height,w),a=attempt(table,size,wishes,extra);if(!a)continue;
    if(!a.moved)return loose&&w<loose.w*.85?done(loose.w,loose.size,loose.spots):done(w,size,a.spots);
    loose||={w,size,spots:a.spots};
  }
  if(loose)return done(loose.w,loose.size,loose.spots);
  if(packed)return done(packed.w,packed.size,packed.spots);
  const w=Math.max(8,Math.min(min,Math.floor((width+TILE_GAP)/Math.max(1,...melds.map(m=>m.length))-TILE_GAP))),size=room(width,height,w),p=pack(size,wishes,extra);
  return done(w,{u:size.u,r:Math.max(size.r,p.rows)},p.spots);
}
export function isTable(t){
  const whole=n=>Number.isSafeInteger(n)&&n>=0;
  return !!t&&[t.w,t.u,t.r].every(n=>whole(n)&&n>0&&n<2000)&&[t.width,t.height].every(Number.isFinite)&&Array.isArray(t.spots)&&t.spots.length<200&&t.spots.every(s=>whole(s?.x)&&whole(s.y)&&Array.isArray(s.ids)&&s.ids.length>0&&s.ids.every(id=>typeof id==='string'));
}
