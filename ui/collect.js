/** Sends finished games to a write-only form. Nothing here can read, change or delete what others sent. */
/** Public address of the form; submissions can only be read by the form's owner. */
export const FORM={action:'',field:''};
const MAX_QUEUE=40,MAX_SIZE=40000;

/**
 * Games wait in `storage` until a request goes through, so being offline loses nothing.
 * The form answers without CORS headers: a resolved request means "delivered", not "accepted".
 */
export function createCollector({form=FORM,read,write,send=(url,options)=>fetch(url,options),enabled=()=>true}){
  let busy=false;
  const queue=()=>{const list=read();return Array.isArray(list)?list:[];};
  async function flush(){
    if(busy||!form.action||!enabled())return 0;
    busy=true;let sent=0;
    try{
      for(let next;enabled()&&(next=queue()[0]);){
        await send(form.action,{method:'POST',mode:'no-cors',credentials:'omit',referrerPolicy:'no-referrer',body:new URLSearchParams({[form.field]:JSON.stringify(next)})});
        write(queue().filter(r=>r.id!==next.id));sent++;
      }
    }catch{/* offline: keep the queue for the next try */}finally{busy=false;}
    return sent;
  }
  return{
    available:!!form.action,
    flush,
    add(record){
      if(!form.action||!enabled()||JSON.stringify(record).length>MAX_SIZE)return Promise.resolve(0);
      write([...queue().filter(r=>r.id!==record.id),record].slice(-MAX_QUEUE));
      return flush();
    },
    clear:()=>write([])
  };
}
