// Plays both films on the real program: one PNG per frame, the sound, and the state of every frame
import {open} from './lib.mjs';import {writeFileSync,mkdirSync} from 'node:fs'
const J=JSON.stringify,FPS=30,only=process.argv[2],quick=process.argv[3]=='quick'
const sweep=(from,bars,keys)=>keys.map((k,i)=>[from+bars*i/keys.length,k]),x=(n,k)=>Array(n).fill(k)
const cell=(c,r)=>({click:[c,r]})
export const FILMS={
 studio:{bpm:128,start:3,bars:24,tail:4.6,
  session:'curves = 2\ncase = "silver"\nlook = "night"\nmuted = ["drums"]\n[knobs]\ntempo = 128\n',
  events:[[0,' '],[2,'M'],
   ...sweep(4,1.1,x(30,'Up')),...sweep(5.1,.8,x(36,'Down')),
   ...sweep(6,.95,x(34,'[')),...sweep(6.05,.9,x(16,'Up')),...sweep(7,.9,x(34,']')),...sweep(7.05,.9,x(12,'Down')),
   [9,'F1'],[10,'F1'],
   [9.98,'i'],...sweep(10,.5,x(4,'SUp')),...sweep(10.5,.5,x(5,'SDown')),[11,'Esc'],
   [12,cell(85,13)],[12.02,'1'],[13.96,cell(76,13)],[13.97,'1'],
   [14,'F1'],...sweep(14,.3,x(24,'Down')),...sweep(14.4,1.55,x(40,'Up')),[16,'F1'],...sweep(16,.3,x(14,'Down')),
   [16,'T'],[16,'Down'],[16,'Enter'],[16,'v'],[17,'T'],[17,'Down'],[17,'Enter'],[17,'v'],[17,'v'],[18,'T'],[18,'Down'],[18,'Enter'],[18,'v'],
   [19,'T'],[19,'Down'],[19,'Enter'],[19,'v'],[19.25,'v'],[19.5,'v'],[19.75,'v'],
   [19.9,{click:[19,31]}],[19.95,'Enter'],[19.96,'1'],
   ...sweep(20,1.7,x(40,'Up')),...sweep(22,.5,x(30,'Down')),...sweep(22.5,1.4,x(34,'Up')),[24,' ']]},
 blackout:{bpm:132,start:1.6,bars:12,tail:3.4,
  session:'curves = 2\ncase = "modded"\nlook = "night"\nmuted = ["drums"]\n[badge]\nmodded = "evil"\n[knobs]\ntempo = 132\ncutoff = 6\nreso = 88\nenvelope = 34\nmuffler = 0\naccent = 88\ndrive = 58\nwaveform = 0\n[bassline]\npattern = 5\ntrack = [5]\npatterns = ["","","","","0a 0s 12 0 1as 0 0^ - 0a 6s 7 0 1 0^as 0 -"]\n[drums]\npattern = 5\ntrack = [5]\npatterns = [{},{},{},{},{BD="x...x...x...x...",SD="....x.......x...",CP="....x.......x...",CH="xxxxxxxxxxxxxxxx",OH="..x...x...x...x.",AC="..x...x...x...x."}]\n',
  events:[[0,' '],...sweep(1,3,x(22,'Up')),[4,'M'],[4,'F1'],...sweep(4,3,x(20,'Up')),...sweep(6,1.7,x(10,'[')),
   [7,'M'],...sweep(7,.74,x(36,'Up')),[7.75,{click:[2,14]}],[7.76,'1'],
   [8,'M'],[8,'F1'],[8,cell(85,13)],[8.01,'1'],...sweep(8,.6,x(30,'Down')),...sweep(9,1,x(24,'Up')),...sweep(10,1,x(24,'Down')),...sweep(11,.95,x(34,'Up')),[12,' ']]}}
if(import.meta.main){
 const b=await open()
 for(const [name,f] of Object.entries(FILMS)){ if(only&&only!='all'&&only!=name)continue
  const bar=240/f.bpm,ev=f.events.map(([t,e],i)=>[f.start+t*bar,e,i]).sort((a,b)=>a[0]-b[0]||a[2]-b[2]),end=f.start+f.bars*bar+f.tail,N=Math.round(end*FPS)
  mkdirSync(`cap/${name}`,{recursive:true})
  if(!await b.run(`film.init(${J({cols:136,rows:34,cw:30,ch:62,session:f.session})})`))throw new Error('session refused')
  const st=[];let k=0,spots=[]
  for(let n=0;n<N;n++){const t=n/FPS;
   while(k<ev.length&&ev[k][0]<=t+1e-6){const[at,e]=ev[k++];await b.run(`film.to(${at})`);await b.run(e.click?`(wasm.pointer(0,${e.click}),wasm.pointer(2,${e.click}))`:`film.key(${J(e)})`)}
   const r=await b.run(`(film.to(${t}),{leds:film.draw(${t},${!quick}),state:Object.fromEntries(film.tell(2).filter(l=>l.length==2&&!/bass|drums|locks/.test(l[0])))})`)
   st.push(r); if(!quick)await b.run(`film.post('/cap/${name}/${String(n).padStart(4,'0')}.png')`)}
  await b.run(`film.to(${end})`);await b.run(`film.sound('/cap/${name}.f32')`)
  writeFileSync(`cap/${name}.json`,J({fps:FPS,frames:N,start:f.start,bar,end,states:st}));console.log(name,N,end)
  if(quick){await b.run(`(shown=[],film.draw(${end},true),film.post('/tmp/end-${name}.png'))`)}
 }
 b.close();process.exit()}
