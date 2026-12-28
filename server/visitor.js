/** Who a request counts for. One IPv6 subscriber owns at least a /64 and can use a new address for every request, so only that part counts. */
export function visitor(address){
  const text=String(address||'').toLowerCase().split('%')[0];
  if(!text.includes(':'))return text;
  const four=/^(?:0*:)*:?(?:0*:)*ffff:(\d+\.\d+\.\d+\.\d+)$/.exec(text);if(four)return four[1];
  const [head,tail]=text.split('::'),front=head?head.split(':'):[],back=tail?tail.split(':'):[];
  const full=tail===undefined?front:[...front,...Array(Math.max(0,8-front.length-back.length)).fill('0'),...back];
  return full.slice(0,4).map(part=>part.replace(/^0+(?=.)/,'')).join(':')+'::/64';
}
