/** The star joker is the face of our AI: one shape, one colour and expression for each level. */
const SHAPE=Array.from({length:10},(_,i)=>{const a=-Math.PI/2+i*Math.PI/5,r=i%2?25:38;return(50+r*Math.cos(a)).toFixed(1)+' '+(53+r*Math.sin(a)).toFixed(1);}).join('L');
const eyes=(ry,y)=>'<ellipse cx="40" cy="'+y+'" rx="4.6" ry="'+ry+'"/><ellipse cx="60" cy="'+y+'" rx="4.6" ry="'+ry+'"/>',mouth=d=>'<path class="star-line" d="'+d+'"/>';
const GLASSES='<path d="M29 41.600h42a2.4 2.4 0 0 1 0 4.800H29a2.4 2.4 0 0 1 0-4.800Z"/><path d="M28 44h20c0 8-3.5 13-9.5 13S28 52 28 44ZM52 44h20c0 8-4.5 13-10.5 13S52 52 52 44Z"/>';
const FACES={
  easy:eyes(6.4,49)+mouth('M39 61q11 11 22 0'),
  normal:eyes(5.6,50)+mouth('M42 64q8 3 16 0'),
  hard:'<path d="M33.5 45l12 5.500a6 6 0 0 1-11.5 1ZM66.5 45l-12 5.500a6 6 0 0 0 11.5 1Z"/>'+mouth('M42 65q10 1 17-4'),
  best:GLASSES+mouth('M41 66.500q10 2 18-4'),
  beaten:mouth('M35.5 45.500l8 8m0-8l-8 8M56.5 45.500l8 8m0-8l-8 8')+mouth('M41 67q9-8 18 0')
};
const LEVEL_FACES={greedy:'easy','strategic-plus':'normal','exact-max':'hard','value-net':'best'};
/** `mood` replaces the usual expression; study models share the plain face in grey. */
export const star=(model,mood='')=>{const own=LEVEL_FACES[model]||'normal';return '<svg class="star star-'+(LEVEL_FACES[model]?own:'other')+'" viewBox="7 8 86 86" aria-hidden="true"><path class="star-body" d="M'+SHAPE+'Z"/><g>'+FACES[mood||own]+'</g></svg>';};
