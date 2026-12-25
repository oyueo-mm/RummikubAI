/** Minimal keyed DOM patching: templates stay plain HTML strings, but existing nodes
 *  (focus, scroll position, open <select>, running animations) survive every update. */
const keyOf=node=>node.nodeType===1?node.getAttribute('data-k'):null;
const compatible=(a,b)=>a.nodeType===b.nodeType&&a.nodeName===b.nodeName&&keyOf(a)===keyOf(b);

function patchAttributes(from,to){
  for(const {name} of [...from.attributes])if(!to.hasAttribute(name)&&!(name==='open'&&from.localName==='details'))from.removeAttribute(name);// a list that the person opened stays open
  for(const {name,value} of [...to.attributes])if(from.getAttribute(name)!==value)from.setAttribute(name,value);
}
function patchControl(from,to){
  if(from.nodeName==='SELECT'){
    const next=[...to.options].find(option=>option.hasAttribute('selected'))?.value;
    if(next!==undefined&&from.value!==next)from.value=next;
  }else if(from.nodeName==='INPUT'){
    if(from.type==='checkbox')from.checked=to.hasAttribute('checked');
    else if(document.activeElement!==from||from.type==='range'){const next=to.getAttribute('value')??'';if(from.value!==next)from.value=next;}
  }
}
function patchNode(from,to){
  if(from.nodeType!==1){if(from.nodeValue!==to.nodeValue)from.nodeValue=to.nodeValue;return;}
  patchAttributes(from,to);
  patchChildren(from,to);
  patchControl(from,to);
}
function patchChildren(parent,target){
  const keyed=new Map();
  for(const child of parent.childNodes){const key=keyOf(child);if(key!==null)keyed.set(key,child);}
  let cursor=parent.firstChild;
  for(const next of [...target.childNodes]){
    const key=keyOf(next);
    let match=null;
    if(key!==null){const found=keyed.get(key);if(found&&compatible(found,next))match=found;}
    else if(cursor&&compatible(cursor,next))match=cursor;
    if(!match){parent.insertBefore(next,cursor);continue;}
    if(match===cursor)cursor=cursor.nextSibling;
    else parent.insertBefore(match,cursor);
    patchNode(match,next);
  }
  while(cursor){const next=cursor.nextSibling;cursor.remove();cursor=next;}
}
/** Make `root` contain `html`, reusing every node that still matches. */
export function patch(root,html){
  const template=document.createElement('template');
  template.innerHTML=html;
  patchChildren(root,template.content);
}
