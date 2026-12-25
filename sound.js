/** Synthesized tile effects; audio initializes on first user gesture.
 *  A note is [frequency, seconds, volume, delay]. The volumes of notes that sound together stay below 1, so nothing clips. */
export const SOUNDS={pick:[[400,.05,.28]],add:[[530,.05,.26]],remove:[[320,.05,.24]],drop:[[330,.05,.3],[450,.07,.26,.029]],undo:[[300,.08,.26]],draw:[[350,.07,.26]],commit:[[460,.09,.34],[620,.13,.3,.052]],error:[[190,.12,.3]],win:[[440,.11,.34],[550,.13,.32,.09],[660,.24,.32,.18]],ai:[[360,.06,.22]]};
export function createSoundSystem({AudioContextCtor=null,storage=null}={}){
  let context=null;let enabled=true;try{enabled=storage?.getItem('rummikubai-sound')!=='off';}catch{}
  function unlock(){if(!enabled||!AudioContextCtor)return null;try{if(!context)context=new AudioContextCtor();if(context.state==='suspended')context.resume?.().catch?.(()=>{});return context;}catch{return null;}}
  function play(kind){if(!enabled)return false;const ctx=unlock(),notes=SOUNDS[kind];if(!ctx||!notes)return false;try{for(const [freq,duration,volume,delay=0] of notes){const o=ctx.createOscillator(),gain=ctx.createGain(),start=ctx.currentTime+delay;o.type='triangle';o.frequency.setValueAtTime(freq,start);gain.gain.setValueAtTime(.0001,start);gain.gain.linearRampToValueAtTime(volume,start+.006);gain.gain.exponentialRampToValueAtTime(.0001,start+duration);o.connect(gain);gain.connect(ctx.destination);o.start(start);o.stop(start+duration+.005);}return true;}catch{return false;}}
  function setEnabled(value){enabled=!!value;try{storage?.setItem('rummikubai-sound',enabled?'on':'off');}catch{}return enabled;}
  return{play,unlock,setEnabled,isEnabled:()=>enabled};
}
