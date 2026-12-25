/** Keeps the server inside the free plan. Vercel counts computing time for the whole account and, once it is used up, may stop
 *  every site of the account, not only this one. So all copies of the server add their time to one counter in the game database
 *  and stop well before that. `id` is the counter's secret name: nobody else can find it. */
export const MONTH=2*3600e3,DAY=10*60e3;
export function createBudget({database,id,cpu,month=MONTH,day=DAY,now=()=>new Date(),send=(url,options)=>fetch(url,options)}){
  let told=0,closed='';
  const today=()=>now().toISOString().slice(0,10);
  async function add(key,ms){
    const reply=await send(database+'/cpu/'+id+'/'+key+'.json',{method:'PUT',body:JSON.stringify({'.sv':{increment:ms}}),signal:AbortSignal.timeout(2500)});
    if(!reply.ok)throw Error('counter '+reply.status);
    return reply.json();
  }
  return{
    /** False until tomorrow once this copy has seen the limit reached. */
    open:()=>closed!==today(),
    /** Reports the time used since the last report; resolves to false when the day or the month is used up. */
    async settle(){
      const date=today(),spent=cpu()-told;told+=spent;
      let left=Math.max(1,Math.ceil(spent)),used;
      // The rules accept at most a minute at once.
      do{const part=Math.min(left,60000);left-=part;used=await Promise.all([add('d-'+date,part),add('m-'+date.slice(0,7),part)]);}while(left>0);
      if(used[0]>day||used[1]>month){closed=date;return false;}
      return true;
    }
  };
}
