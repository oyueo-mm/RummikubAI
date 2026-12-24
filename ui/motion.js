/** Tile motion keyed by physical tile id. State is always rendered first; motion only replays how it got there. */
const EASE='cubic-bezier(.22,.8,.24,1)';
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
export const anchor=(root,name)=>{const el=root.querySelector('[data-anchor="'+name+'"]');return el&&el.getClientRects().length?{...boxOf(el),area:'anchor'}:null;};

/** Finish everything immediately; the DOM already shows the final state. */
export function settle(){
  for(const animation of live)animation.cancel();
  live.clear();timers.forEach(clearTimeout);timers=[];
  layer?.replaceChildren();
}
function run(el,frames,options){
  const animation=el.animate(frames,{easing:EASE,fill:'backwards',...options});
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

/** A copy travels above every scroll container while the real tile waits, invisible, at its destination. */
function fly(el,from,to,{delay,duration,lift}){
  const copy=el.cloneNode(true);
  copy.removeAttribute('data-tile');copy.removeAttribute('data-k');copy.tabIndex=-1;
  copy.classList.add('is-flying');
  Object.assign(copy.style,{left:to.left+'px',top:to.top+'px'});
  copy.style.setProperty('--tile-w',to.width+'px');
  overlay().append(copy);
  const start=shift(from,to),frames=[{transform:start,offset:0}];
  const total=lift+duration;
  if(lift)frames.push({transform:'translateY(-9px) '+start,offset:.55*lift/total},{transform:'translateY(-9px) '+start,offset:lift/total});
  frames.push({transform:'none',offset:1});
  run(copy,frames,{delay,duration:total}).finished.then(()=>copy.remove(),()=>copy.remove());
  run(el,[{opacity:0},{opacity:0}],{delay:0,duration:delay+total,easing:'linear'});
}
/** Face-down tile between two anchors: a hidden draw never reveals its face. */
function flyBack(from,to,duration){
  const back=document.createElement('span');back.className='tile is-back is-flying';
  Object.assign(back.style,{left:to.left+'px',top:to.top+'px'});
  const width=Math.max(18,Math.min(34,to.width));back.style.setProperty('--tile-w',width+'px');
  overlay().append(back);
  run(back,[{transform:'translate('+(from.left+from.width/2-to.left-width/2)+'px,'+(from.top+from.height/2-to.top-width*.66)+'px)'},{transform:'none',offset:.85,opacity:1},{transform:'none',opacity:0}],{duration}).finished.then(()=>back.remove(),()=>back.remove());
}
/**
 * Replay the change from `before` to the current DOM and return its length in ms.
 * order: ids played from a hand, moved one after another once the table has been rearranged.
 */
export function replay(root,before,{order=[],origin=null,back=null,speed=1,staged=false,onLand=null}={}){
  settle();
  if(document.hidden||reduced()||!root.animate)return 0;
  const ms=value=>value/speed,sequence=new Map(order.map((id,i)=>[id,i]));
  const moves=[];
  for(const el of root.querySelectorAll('[data-tile]')){
    const id=el.dataset.tile,from=before.get(id)||(sequence.has(id)?origin:null);
    if(!from)continue;
    const to=boxOf(el),area=zoneOf(el);
    if(!to.width||Math.abs(from.left-to.left)+Math.abs(from.top-to.top)+Math.abs(from.width-to.width)<1.5)continue;
    moves.push({el,id,from,to,flies:from.area!==area});
  }
  const slides=moves.filter(m=>!m.flies),flights=moves.filter(m=>m.flies).sort((a,b)=>(sequence.get(a.id)??0)-(sequence.get(b.id)??0));
  const lift=staged&&flights.length?ms(300):0,slide=ms(staged?430:230),flight=ms(staged?420:230),gap=ms(staged?Math.min(90,520/Math.max(1,flights.length)):18);
  const opens=staged&&slides.some(m=>m.from.area==='board');
  for(const m of slides)run(m.el,[{transform:shift(m.from,m.to)},{transform:'none'}],{delay:opens?lift*.6:0,duration:slide});
  const start=opens?lift*.6+slide*.55:0;
  flights.forEach((m,i)=>fly(m.el,m.from,m.to,{delay:start+i*gap,duration:flight,lift}));
  if(back)flyBack(back.from,back.to,ms(520));
  const landing=flights.length?start+lift+flight+(flights.length-1)*gap:slides.length?(opens?lift*.6:0)+slide:back?ms(520):0;
  if(onLand&&landing)timers.push(setTimeout(onLand,Math.max(0,landing-60)));
  return landing;
}
