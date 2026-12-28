/** Sends finished games to our server, which replays each one under the rules and puts it into the database (server/games.js). */
const MAX_QUEUE=40,MAX_SIZE=40000;

/**
 * Games wait in `storage` until the server has answered, so being offline loses nothing.
 * Only 422 is a final refusal: this record will never be accepted.
 */
export function createCollector({server,read,write,send=(url,options)=>fetch(url,options),enabled=()=>true}){
  let busy=false;
  const queue=()=>{const list=read();return Array.isArray(list)?list:[];};
  async function flush(){
    if(busy||!server||!enabled())return 0;
    busy=true;let sent=0;
    try{
      for(let next;enabled()&&(next=queue()[0]);){
        const reply=await send(server,{method:'POST',credentials:'omit',referrerPolicy:'no-referrer',body:JSON.stringify({v:1,game:next})});
        if(!reply.ok&&reply.status!==422)break;
        write(queue().filter(r=>r.id!==next.id));if(reply.ok)sent++;
      }
    }catch{/* offline: keep the queue for the next try */}finally{busy=false;}
    return sent;
  }
  return{
    available:!!server,
    flush,
    add(record){
      if(!server||!enabled()||JSON.stringify(record).length>MAX_SIZE)return Promise.resolve(0);
      write([...queue().filter(r=>r.id!==record.id),record].slice(-MAX_QUEUE));
      return flush();
    },
    clear:()=>write([])
  };
}
