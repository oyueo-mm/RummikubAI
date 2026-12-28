/** Runs a Request -> Response handler as a Node (req, res) function. */
const LIMIT=50000;
export const serve=handler=>async(req,res)=>{
  if(Number(req.headers['content-length'])>LIMIT){res.writeHead(413).end();return;}
  let body='';req.setEncoding('utf8');for await(const part of req)if(body.length<=LIMIT)body+=part;
  const headers=new Headers();for(const [name,value] of Object.entries(req.headers))if(typeof value==='string')headers.set(name,value);
  const reply=await handler(new Request('http://server/',{method:req.method,headers,...(req.method==='GET'||req.method==='HEAD'?{}:{body})}));
  res.writeHead(reply.status,Object.fromEntries(reply.headers));res.end(await reply.text());
};
