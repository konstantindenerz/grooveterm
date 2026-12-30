// Cuts the pictures for the page out of the graded frames: one for each shot and one for each film
import {execFileSync as run} from 'node:child_process'
import {FILMS as ALL} from './shots.mjs'
// node pics.mjs track dark: only these films
const FILMS=process.argv.length>2?ALL.filter(f=>process.argv.includes(f.id)):ALL
const pad=(n,l)=>String(n).padStart(l,'0'),POSTER={studio:250,blackout:452,track:858,dark:549}
for(const f of FILMS){const pic=(n,w,out)=>run('ffmpeg',['-y','-loglevel','error','-i',`post/${f.id}/${pad(n,4)}.jpg`,'-vf',`scale=${w}:-1`,'-q:v','4',`site/${f.id}-${out}.jpg`])
 f.shots.forEach((s,i)=>pic(Math.round(s.at*30),640,pad(i+1,2)));pic(POSTER[f.id],1600,'poster')}
