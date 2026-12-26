/** Keeps the server inside the free plan. Vercel counts computing time for the whole account and, once it is used up, may stop
 *  every site of the account, not only this one. So all copies of the server add their time to one counter in the game database
 *  and stop well before that. `id` is the counter's secret name: nobody else can find it.
 *  Vercel looks at the last 30 days, not at a calendar month, so this does too: two months that meet could otherwise use both
 *  allowances within days. */
export const DAYS=30,MONTH=2*3600e3,DAY=30*60e3;
export function createBudget({database,id,cpu,month=MONTH,day=DAY,now=()=>new Date(),send=(url,options)=>fetch(url,options)}){
  let told=0,closed='',before={};
  const today=()=>now().toISOString().slice(0,10);
  /** What the 29 days before `date` used; they no longer change, so each copy reads them once a day. */
  async function earlier(date){
    if(before.date===date)return before.used;
    const reply=await send(database+'/cpu/'+id+'.json',{signal:AbortSignal.timeout(2500)});
    if(!reply.ok)throw Error('counter '+reply.status);
    const first=new Date(Date.parse(date)-(DAYS-1)*86400e3).toISOString().slice(0,10);let used=0;
    for(const [key,ms] of Object.entries(await reply.json()||{}))if(key.startsWith('d-')&&key.slice(2)>=first&&key.slice(2)<date)used+=ms;
    before={date,used};return used;
  }
  async function add(key,ms){
    const reply=await send(database+'/cpu/'+id+'/'+key+'.json',{method:'PUT',body:JSON.stringify({'.sv':{increment:ms}}),signal:AbortSignal.timeout(2500)});
    if(!reply.ok)throw Error('counter '+reply.status);
    return reply.json();
  }
  return{
    /** False until tomorrow once this copy has seen the limit reached. */
    open:()=>closed!==today(),
    /** Reports the time used since the last report; resolves to false when the day or the last 30 days are used up. */
    async settle(){
      const date=today(),spent=cpu()-told;told+=spent;
      let left=Math.max(1,Math.ceil(spent)),used;
      // The rules accept at most a minute at once.
      do{const part=Math.min(left,60000);left-=part;used=await add('d-'+date,part);}while(left>0);
      if(used>day||used+await earlier(date)>month){closed=date;return false;}
      return true;
    }
  };
}
