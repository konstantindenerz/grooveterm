// Plays the films on the real program: one PNG per frame, the sound, and the state of every frame
//   node perf.mjs <film> [sketch|quick]: sketch is small and enough to judge music and timing
import {open} from './lib.mjs';import {writeFileSync,mkdirSync} from 'node:fs'
const J=JSON.stringify,FPS=30,only=process.argv[2],quick=process.argv[3]=='quick',sketch=process.argv[3]=='sketch',[CW,CH]=sketch?[14,29]:[30,62]
const sweep=(from,bars,keys)=>keys.map((k,i)=>[from+bars*i/keys.length,k]),x=(n,k)=>Array(n).fill(k)
// What is typed on a step of a bar. A bit late, as a person would, so the program takes it for this step
const on=(bar,step,keys)=>[...keys].map((k,i)=>[bar+(step-1+.12+i*.16)/16,k])
export const FILMS={
// Rough, not chirping: square wave, little resonance, much drive and the pedal from the first note. Drums in front
 track:{bpm:134,start:3,bars:26,tail:1.6,
  session:'curves = 2\ncase = "silver"\nlook = "night"\npinned = "drive"\n[badge]\nmodded = "evil"\n[knobs]\ntempo = 134\nshuffle = 0\nwaveform = 1\ncutoff = 30\nreso = 59\nenvelope = 40\ndecay = 80\naccent = 60\nsoft_attack = 0\nnormal_decay = 50\naccent_decay = 40\ntracking = 0\ndrive = 45\nslide = 20\nmuffler = 3\nvolume = 62\nbass_drum = 90\nbd_tune = 16\nbd_decay = 50\nhi_hat = 60\nsnare = 50\ncymbal_clap = 60\nhat_decay = 24\ndrum_volume = 84\n[bassline]\npatterns = ["","9_as 9_ - 12a - 9_a 9 - 7as 7 5_a - 4_a 7a - 9a"]\n[drums]\npatterns = [{}]\n',
  events:[[-.3,'i'],[0,' '],
   // the bassline, letter by letter, in three rounds
   ...on(0,1,'hoovb'),...on(0,6,'hoov'),...on(0,9,'gvb'),...on(0,13,'hoov'),
   ...on(1,2,'hoo'),...on(1,4,'hv'),...on(1,7,'h'),...on(1,10,'g'),...on(1,14,'hv'),
   ...on(2,11,'goov'),...on(2,16,'kv'),[2.99,'Esc'],[3,'1'],
   // the filter, then more level into it
   ...sweep(3.02,.93,x(30,'Up')),...sweep(4,.93,x(35,']')),
   // written into the steps
   [4.98,'i'],...sweep(5,.5,x(3,'SUp')),...sweep(5.5,.5,x(5,'SDown')),[6,'Esc'],[6.02,{click:[43,27]}],
   // the beat, key by key, each just before it plays
   [7,'0'],[7.02,'7'],...[0,1,2,3].flatMap(i=>[...x(4,'Right').map((k,j)=>[7.04+i*.25+j*.02,k]),[7.17+i*.25,'Enter']]),
   ...x(7,'Down').map((k,j)=>[8.02+j*.02,k]),[8.22,'e'],[8.47,'e'],[8.72,'e'],
   [9.02,'Up'],...[0,1,2,3].flatMap(i=>[...x(i?4:2,'Right').map((k,j)=>[8.99+i*.25+j*.015+(i?0:.04),k]),[9.08+i*.25,'Enter']]),
   [10.02,'Up'],...x(6,'Right').map((k,j)=>[10.03+j*.02,k]),[10.2,'Enter'],...x(8,'Right').map((k,j)=>[10.3+j*.04,k]),[10.7,'Enter'],
   // no kick, filter shut and up again, drop
   [12,'F1'],[12.02,'0'],[12.03,'1'],...sweep(12.05,.4,x(42,'Down')),...sweep(12.6,1.35,x(56,'Up')),
   [14,'F1'],...sweep(15,.9,x(10,'Down')),
   [15.86,{click:[19,31]}],[15.9,'Enter'],[15.92,'1'],
   [17,'T'],[17,'Down'],[17,'Enter'],[17,'v'],[18,'T'],[18,'Down'],[18,'Enter'],[18,'v'],[18,'v'],[19,'T'],[19,'Down'],[19,'Enter'],[19,'v'],
   [20,'T'],[20,'Down'],[20,'Enter'],...sweep(20,.95,x(12,'Up')),
   [21,'0'],[23,'0'],[23.02,'1'],...sweep(24,1.9,x(48,'Down')),[26,' ']]},
 // The teaser: the bassline alone in the dark, hats without a kick, a breath, and Drum 6 comes up with the drop
 dark:{bpm:132,start:3.2,bars:14,tail:1.6,
  session:'curves = 2\ncase = "modded"\nlook = "night"\npinned = "reso"\nmuted = ["drums"]\n[badge]\nmodded = "evil"\n[knobs]\ntempo = 132\nshuffle = 0\nwaveform = 0\ncutoff = 6\nreso = 88\nenvelope = 34\naccent = 88\ndrive = 58\nmuffler = 0\nbass_drum = 92\nbd_tune = 14\nbd_decay = 52\nhi_hat = 60\nsnare = 56\ncymbal_clap = 62\nhat_decay = 26\ndrum_volume = 76\n[bassline]\npatterns = ["0a 0s 12 0 1as 0 0^ - 0a 6s 7 0 1 0^as 0 -"]\n[drums]\npatterns = [{BD = "x...x...x...x...", CP = "....x.......x...", OH = "..x...x...x...x.", CH = "xxxxxxxxxxxxxxxx", LT = "...........x..x.", AC = "..x...x...x...x."}]\n',
  // up to the drop the bass is the one of film 2: a deep saw without the pedal. The pedal comes with the drop
  events:[[0,' '],...sweep(1,3,x(22,'Up')),[4,'M'],[4,'F1'],...sweep(4,3,x(20,'Up')),...sweep(6,1.7,x(10,'[')),
   [7,'M'],...sweep(7,.95,x(36,'Up')),
   [8,'M'],[8,'F1'],[8,{click:[109,9]}],[8.004,'1'],...x(3,'SDown').map(k=>[8.006,k]),[8.01,'0'],[8.03,'7'],[10,'0'],[10.02,'1'],...sweep(10,.9,x(14,'Up')),...sweep(11,.95,x(20,'Up')),...sweep(12,1.9,x(56,'Down')),[14,' ']]},
 // The loop for the README, see still.py: the program runs from its second bar on, and CUTOFF turns while the key is held
 loop:{bpm:134,start:.3,bars:5,tail:.3,
  session:'curves = 2\ncase = "silver"\nlook = "night"\npinned = "drive"\n[knobs]\ntempo = 134\nshuffle = 0\nwaveform = 1\ncutoff = 22\nreso = 59\nenvelope = 40\ndecay = 80\naccent = 60\nsoft_attack = 0\nnormal_decay = 50\naccent_decay = 40\ntracking = 0\ndrive = 80\nslide = 20\nmuffler = 3\nvolume = 62\nbass_drum = 90\nbd_tune = 16\nbd_decay = 50\nhi_hat = 60\nsnare = 50\ncymbal_clap = 60\nhat_decay = 24\ndrum_volume = 84\n[bassline]\npatterns = ["9_as 9_ - 12a - 9_a 9 - 7as 7 5_a - 4_a 7a - 9a"]\n[drums]\npatterns = [{BD = "x...x...x...x...", CP = "....x.......x...", OH = "..x...x...x...x.", CH = "xxxxxxxxxxxxxxxx"}]\n',
  events:[[-.1,'1'],[0,' '],...sweep(1.12,.75,x(52,'Up'))]}}
if(import.meta.main){
 const b=await open()
 for(const [name,f] of Object.entries(FILMS)){ if(only&&only!='all'&&only!=name)continue
  const bar=240/f.bpm,ev=f.events.map(([t,e],i)=>[f.start+t*bar,e,i]).sort((a,b)=>a[0]-b[0]||a[2]-b[2]),end=f.start+f.bars*bar+f.tail,N=Math.round(end*FPS)
  const out=sketch?name+'-sketch':name;mkdirSync(`cap/${out}`,{recursive:true})
  if(!await b.run(`film.init(${J({cols:136,rows:34,cw:CW,ch:CH,session:f.session})})`))throw new Error('session refused')
  const st=[];let k=0,spots=[]
  for(let n=0;n<N;n++){const t=n/FPS;
   while(k<ev.length&&ev[k][0]<=t+1e-6){const[at,e]=ev[k++];await b.run(`film.to(${at})`);await b.run(e.click?`(wasm.pointer(0,${e.click}),wasm.pointer(2,${e.click}))`:`film.key(${J(e)})`)}
   const r=await b.run(`(film.to(${t}),{leds:film.draw(${t},${!quick}),state:Object.fromEntries(film.tell(2).filter(l=>l.length==2&&!/bass|drums|locks/.test(l[0])))})`)
   st.push(r); if(!quick)await b.run(`film.post('/cap/${out}/${String(n).padStart(4,'0')}.png')`)}
  await b.run(`film.to(${end})`);await b.run(`film.sound('/cap/${out}.f32')`)
  writeFileSync(`cap/${out}.json`,J({fps:FPS,frames:N,start:f.start,bar,end,states:st}));console.log(name,N,end)
  if(quick){await b.run(`(shown=[],film.draw(${end},true),film.post('/tmp/end-${name}.png'))`)}
 }
 b.close();process.exit()}
