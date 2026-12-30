// A flat version of the track film, to judge music, timing and words before anything is rendered.
//   node perf.mjs track sketch && node sketch.mjs
import {open} from './lib.mjs';import {readFileSync} from 'node:fs';import {execFileSync} from 'node:child_process'
const d=JSON.parse(readFileSync('cap/track-sketch.json')),run=(...a)=>execFileSync('ffmpeg',['-y','-loglevel','error',...a]),PARTS=3
await Promise.all(Array.from({length:PARTS},async(_,p)=>{const b=await open('sketch.html');await b.run(`Promise.all([document.fonts.load('700 20px JB'),document.fonts.load('400 20px JB')]).then(()=>0)`)
 for(let n=p;n<d.frames;n+=PARTS)await b.run(`sketch(${n},${d.start},${d.bar},${d.end})`);b.close()}))
run('-framerate','30','-i','post/track-sketch/%04d.jpg','-f','f32le','-ar','48000','-ac','1','-i','cap/track-sketch.f32','-af','volume=5.5dB,alimiter=limit=0.76:attack=2:release=60:level=0','-vf','scale=out_color_matrix=bt709:out_range=tv','-pix_fmt','yuv420p','-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709','-c:v','libx264','-crf','18','-c:a',process.platform=='darwin'?'aac_at':'aac','-b:a','192k','-t',String(d.end),'-movflags','+faststart','site/track-sketch.mp4')
process.exit()
