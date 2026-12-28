/** Keeps the server inside the free plan. Vercel counts computing time for the whole account and, once it is used up, may stop
 *  every site of the account, not only this one. So all copies of the server add their time to one counter in the game database
 *  and stop well before that. `id` is the counter's secret name: nobody else can find it.
 *  Vercel looks at the last 30 days, not at a calendar month, so this does too: two months that meet could otherwise use both
 *  allowances within days. */
export const DAYS=30,MONTH=2*3600e3,DAY=30*60e3;
export function createBudget({database,id,cpu,month=MONTH,day=DAY,now=()=>new Date(),send=(url,options)=>fetch(url,options)}){
  let told=0,closed='',scarce='',before={};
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
    /** True for the rest of the day once more than half of the day or of the last 30 days is used up. */
    scarce:()=>scarce===today(),
    /** True when a second or more of computing has not been reported yet. */
    due:()=>cpu()-told>=1000,
    /** Reports the time used since the last report; resolves to false when the day or the last 30 days are used up. */
    async settle(){
      const date=today(),spent=cpu()-told;told+=spent;
      let left=Math.max(1,Math.ceil(spent)),used;
      // The rules accept at most a minute at once.
      do{const part=Math.min(left,60000);left-=part;used=await add('d-'+date,part);}while(left>0);
      const recent=used+await earlier(date);if(used>day/2||recent>month/2)scarce=date;
      if(used>day||recent>month){closed=date;return false;}
      return true;
    }
  };
}
