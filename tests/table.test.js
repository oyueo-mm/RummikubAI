import test from 'node:test';import assert from 'node:assert/strict';
import {arrange,isTable} from '../ui/table.js';
import {seededRandom} from '../engine.js';
const VIEW={width:900,height:420,max:58};
const meld=(name,n)=>Array.from({length:n},(_,i)=>name+i);
const at=(table,ids)=>table.spots.find(s=>s.ids.join()===ids.join());
function sound(table,melds){
  assert.equal(table.spots.length,melds.length);assert.ok(isTable(table));
  for(const s of table.spots){assert.ok(s.x>=0&&s.y>=0&&s.y<table.r&&s.x+2*s.ids.length<=table.u,'inside the table');
    for(const o of table.spots)assert.ok(o===s||o.y!==s.y||o.x>s.x+2*s.ids.length||s.x>o.x+2*o.ids.length,'a gap between melds');}
}
test('a meld lands where the player puts it and stays there',()=>{
  const a=meld('a',3),b=meld('b',4);let t=arrange(null,{...VIEW,melds:[a],wish:{ids:a,x:1.2,y:0}});
  assert.deepEqual([at(t,a).x,at(t,a).y],[1,0]);
  t=arrange(t,{...VIEW,melds:[a,b],wish:{ids:b,x:t.u-8,y:t.r-1}});assert.deepEqual([at(t,a).x,at(t,a).y,at(t,b).x,at(t,b).y],[1,0,t.u-8,t.r-1]);
  const c=meld('c',3);t=arrange(t,{...VIEW,melds:[a,b,c],wish:{ids:c,x:3,y:0}});sound(t,[a,b,c]);assert.deepEqual([at(t,a).x,at(t,a).y],[1,0],'the one that lay there first stays');
  assert.deepEqual(arrange(t,{...VIEW,melds:[a,b,c]}),t,'drawing again changes nothing');
});
test('tiles keep their place when a meld grows at the front or is split',()=>{
  const m=meld('a',7);let t=arrange(null,{...VIEW,melds:[m],wish:{ids:m,x:6,y:2}});
  const longer=['z',...m];let u=arrange(t,{...VIEW,melds:[longer]});assert.deepEqual([at(u,longer).x,at(u,longer).y],[4,2]);
  const left=m.slice(0,3),right=m.slice(4);u=arrange(t,{...VIEW,melds:[left,right]});assert.deepEqual([at(u,left).x,at(u,right).x,at(u,right).y],[6,14,2]);
});
test('a filling table never overlaps, and only makes room when it must',()=>{
  for(const view of [VIEW,{width:358,height:330,max:44},{width:600,height:150,max:28}])for(let seed=1;seed<=12;seed++){
    const random=seededRandom(seed),melds=[];let t=null,resizes=0,used=0;
    while(true){
      const n=3+Math.floor(random()*(random()<.2?8:2));if(used+n>106)break;used+=n;
      const ids=meld('m'+melds.length+'-',n);melds.push(ids);
      const next=arrange(t,{...view,melds,extra:[3],wish:random()<.6?{ids,x:random()*30,y:random()*6}:null});sound(next,melds);
      if(!t||next.w!==t.w||t.spots.some(s=>at(next,s.ids).x!==s.x||at(next,s.ids).y!==s.y))resizes++;
      t=next;
    }
    // a phone held sideways is truly full in the end; elsewhere the whole game needs only a few steps
    if(view.height>200)assert.ok(resizes<=11,'resized '+resizes+' times');
    const turned=arrange(t,{width:view.height+200,height:view.width-60,max:view.max,melds,extra:[3]});sound(turned,melds);
  }
});
