// node post.mjs <film> <frames: from-to or list> : grades frames and writes them to post/<film>
import {open} from './lib.mjs';import {readFileSync,existsSync} from 'node:fs'
const [,,name,list]=process.argv,J=JSON.stringify,d=JSON.parse(readFileSync(`cap/${name}.json`));delete d.states;if(name=='blackout')d.end=29;if(name=='track')d.anchor=JSON.parse(readFileSync('cap/track-anchor.json'));d.tail=d.end-d.start-d.bar*({studio:24,track:24}[name]??12)
let fr=list.includes('-')?(([a,b])=>Array.from({length:b-a},(_,i)=>a+i))(list.split('-').map(Number)):list.split(',').map(Number)
const b=await open('post.html');await b.run(`Promise.all([document.fonts.load('700 20px JB'),document.fonts.load('400 20px JB')]).then(()=>0)`)
for(const n of fr)await b.run(`post.frame(${J(name)},${n},${J(d)},'/post/${name}/${String(n).padStart(4,'0')}.jpg')`)
b.close();process.exit()
