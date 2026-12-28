/** Puts checked games into the database. `id` is the secret name that the rules ask for, so nobody can write past this server.
 *  Resolves to false when the game is already there: the rules never let a game be changed. */
export function createKeeper({database,id,send=(url,options)=>fetch(url,options)}){
  // The second place is where games went before the rules asked for the name; it only answers until those rules are published.
  const places=['inbox/'+id,'games'];
  return async record=>{
    for(const place of places){
      const reply=await send(database+'/'+place+'/'+record.id+'.json?print=silent',{method:'PUT',body:JSON.stringify(JSON.stringify(record)),signal:AbortSignal.timeout(2500)});
      if(reply.ok)return true;
      if(reply.status!==401)throw Error('database '+reply.status);
    }
    return false;
  };
}
