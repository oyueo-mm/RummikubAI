/** Tile motion keyed by physical tile id. State is always rendered first; motion only replays how it got there. */
const SETTLE='cubic-bezier(.22,.8,.24,1)',TRAVEL='cubic-bezier(.45,.05,.25,1)';
const reduced=()=>window.matchMedia('(prefers-reduced-motion: reduce)').matches;
const live=new Set();
let layer=null,timers=[];

const zoneOf=el=>el.closest('[data-area]')?.dataset.area||'';
const boxOf=el=>{const r=el.getBoundingClientRect();return{left:r.left,top:r.top,width:r.width,height:r.height};};
export function capture(root){
  const seen=new Map();
  for(const el of root.querySelectorAll('[data-tile]'))seen.set(el.dataset.tile,{...boxOf(el),area:zoneOf(el)});
  return seen;
}
/** A place on the page that tiles come from or go to, such as the bag or the opponent. Only its centre matters. */
export function anchor(root,name){
  for(const el of root.querySelectorAll('[data-anchor="'+name+'"]')){const r=el.getBoundingClientRect();if(r.width)return{x:r.left+r.width/2,y:r.top+r.height/2,size:22};}
  return null;
}
const tileAt=(point,to)=>{const width=Math.min(point.size,to.width),height=to.height*width/to.width;return{left:point.x-width/2,top:point.y-height/2,width,height,area:'anchor',appears:true};};

/** Finish everything immediately; the DOM already shows the final state. */
export function settle(){
  for(const animation of live)animation.cancel();
  live.clear();timers.forEach(clearTimeout);timers=[];
  layer?.replaceChildren();
}
function run(el,frames,options){
  const animation=el.animate(frames,{easing:SETTLE,fill:'backwards',...options});
  live.add(animation);
  const done=()=>live.delete(animation);
  animation.finished.then(done,done);
  return animation;
}
function overlay(){
  if(!layer){layer=document.createElement('div');layer.className='motion-layer';layer.setAttribute('aria-hidden','true');document.body.append(layer);}
  return layer;
}
const shift=(from,to)=>'translate('+(from.left-to.left)+'px,'+(from.top-to.top)+'px) scale('+from.width/to.width+')';

const centred=(from,to)=>'translate('+(from.left+from.width/2-to.left-to.width/2)+'px,'+(from.top+from.height/2-to.top-to.height/2)+'px)';
const place=(node,box)=>{Object.assign(node.style,{left:box.left+'px',top:box.top+'px'});node.style.setProperty('--tile-w',box.width+'px');overlay().append(node);};
const dropWhenDone=(animation,node)=>animation.finished.then(()=>node.remove(),()=>node.remove());

/** A copy travels above every scroll container while the real tile waits, invisible, at its destination. */
function fly(el,from,to,{start,flight,lift,raise}){
  const copy=el.cloneNode(true);
  copy.removeAttribute('data-tile');copy.removeAttribute('data-k');copy.tabIndex=-1;copy.classList.add('is-flying');
  place(copy,to);
  const end=start+flight,at=time=>Math.min(1,time/end),here=centred(from,to),size=' scale('+from.width/to.width+')',frames=[];
  if(from.appears)frames.push({offset:0,transform:here+size,opacity:0},{offset:at(start),transform:here+size,opacity:0,easing:TRAVEL},{offset:at(start+flight*.18),opacity:1});
  else if(lift)frames.push({offset:0,transform:here+size,easing:SETTLE},{offset:at(lift),transform:here+' translateY(-10px)'+size},{offset:at(start),transform:here+' translateY(-10px)'+size,easing:TRAVEL});
  else frames.push({offset:0,transform:here+size},{offset:at(start),transform:here+size,easing:SETTLE});
  frames.push({offset:1,transform:'translate(0,0) scale(1)',...(from.appears?{opacity:1}:{})});
  dropWhenDone(run(copy,frames,{duration:end,easing:'linear'}),copy);
  if(raise)run(copy,[{scale:1},{scale:1.12},{scale:1}],{delay:start,duration:flight,easing:'ease-in-out'});
  run(el,[{opacity:0},{opacity:0}],{duration:end,easing:'linear'});
}
/** Face-down tile between two anchors: a hidden draw never reveals its face. */
function flyBack(from,to,duration){
  const back=document.createElement('span'),width=30,height=width*1.32;back.className='tile is-back is-flying';
  place(back,{left:to.x-width/2,top:to.y-height/2,width});
  const start='translate('+(from.x-to.x)+'px,'+(from.y-to.y)+'px) scale(1)',end='translate(0,0) scale('+to.size/width+')';
  dropWhenDone(run(back,[{transform:start},{transform:end}],{duration,easing:TRAVEL}),back);
  run(back,[{opacity:0},{opacity:1,offset:.12},{opacity:1,offset:.85},{opacity:0}],{duration,easing:'linear'});
}
/**
 * Replay the change from `before` to the current DOM and return its length in ms.
 * order:  ids played from a hand, or drawn; without an old position they start at `origin`
 * staged: show a move - pick up, make room on the table, then set the tiles down one by one
 * carried: ids moved between melds; they travel above the table like tiles from a hand
 * human:  uneven pace, as if a person were laying the tiles
 * late:   selector of elements that only appear once the last tile has landed
 */
export function replay(root,before,{order=[],origin=null,back=null,speed=1,staged=false,carried=[],human=false,late='',onLand=null}={}){
  settle();
  if(document.hidden||reduced()||!root.animate)return 0;
  const ms=value=>value/speed,sequence=new Map([...carried,...order].map((id,i)=>[id,i])),moved=new Set(carried),slides=[],flights=[];
  for(const el of root.querySelectorAll('[data-tile]')){
    const id=el.dataset.tile,known=before.get(id);
    if(!known&&!(sequence.has(id)&&origin))continue;
    const to=boxOf(el);if(!to.width)continue;
    const from=known||tileAt(origin,to);
    if(Math.abs(from.left-to.left)+Math.abs(from.top-to.top)+Math.abs(from.width-to.width)<1.5)continue;
    (from.area===zoneOf(el)&&!moved.has(id)?slides:flights).push({el,from,to,rank:sequence.get(id)??0});
  }
  flights.sort((a,b)=>a.rank-b.rank);
  // Tiles from a hidden hand arrive side by side, as the meld a person carries, not as a stack.
  const hidden=human?flights.filter(m=>m.from.appears):[],middle=hidden.reduce((sum,m)=>sum+m.to.left,0)/(hidden.length||1),level=hidden.reduce((sum,m)=>sum+m.to.top,0)/(hidden.length||1);
  for(const m of hidden){const scale=m.from.width/m.to.width;m.from={...m.from,left:m.from.left+(m.to.left-middle)*scale,top:m.from.top+(m.to.top-level)*scale};}
  const lift=staged&&flights.some(m=>!m.from.appears)?ms(260):0,opens=staged&&flights.length&&slides.some(m=>m.from.area==='board');
  const slide=ms(staged?380:230),flight=ms(human?520:staged?420:order.length?380:230),even=ms(staged?Math.min(130,1000/Math.max(1,flights.length)):18);
  const first=lift+(opens?slide*.85:0),starts=[];
  // A meld is set down as one group, its tiles only a moment apart.
  for(const [i,m] of flights.entries())starts.push(i?starts[i-1]+(human?ms(55):even):first);
  for(const m of slides)run(m.el,[{transform:shift(m.from,m.to)},{transform:'none'}],{delay:opens&&m.from.area==='board'?lift:opens?first:0,duration:slide,easing:staged?TRAVEL:SETTLE});
  flights.forEach((m,i)=>{
    const start=starts[i];fly(m.el,m.from,m.to,{start,flight,lift,raise:staged||order.length>0});
    if(onLand)timers.push(setTimeout(onLand,Math.max(0,start+flight-50)));
  });
  let landing=flights.length?starts.at(-1)+flight:slides.length?slide:0;
  if(back){flyBack(back.from,back.to,ms(560));landing=Math.max(landing,ms(560));if(onLand)timers.push(setTimeout(onLand,ms(480)));}
  if(late&&landing)for(const el of root.querySelectorAll(late))run(el,[{opacity:0},{opacity:0}],{duration:landing,easing:'linear'});
  return landing;
}
