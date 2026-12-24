/** Sends finished games to a database that only accepts new records: its rules let nobody read, change or delete them. */
/** Public address of the database (not a secret). What it accepts is decided by database.rules.json. */
export const DATABASE='https://rummikub-games-default-rtdb.asia-southeast1.firebasedatabase.app';
const MAX_QUEUE=40,MAX_SIZE=40000;

/**
 * Games wait in `storage` until the database has answered, so being offline loses nothing.
 * A refusal is final: the record is already there, or the rules will never accept it.
 */
export function createCollector({database=DATABASE,read,write,send=(url,options)=>fetch(url,options),enabled=()=>true}){
  let busy=false;
  const queue=()=>{const list=read();return Array.isArray(list)?list:[];};
  async function flush(){
    if(busy||!database||!enabled())return 0;
    busy=true;let sent=0;
    try{
      for(let next;enabled()&&(next=queue()[0]);){
        const reply=await send(database+'/games/'+next.id+'.json?print=silent',{method:'PUT',credentials:'omit',referrerPolicy:'no-referrer',body:JSON.stringify(JSON.stringify(next))});
        if(!reply.ok&&![400,401,403].includes(reply.status))break;
        write(queue().filter(r=>r.id!==next.id));if(reply.ok)sent++;
      }
    }catch{/* offline: keep the queue for the next try */}finally{busy=false;}
    return sent;
  }
  return{
    available:!!database,
    flush,
    add(record){
      if(!database||!enabled()||JSON.stringify(record).length>MAX_SIZE)return Promise.resolve(0);
      write([...queue().filter(r=>r.id!==record.id),record].slice(-MAX_QUEUE));
      return flush();
    },
    clear:()=>write([])
  };
}
