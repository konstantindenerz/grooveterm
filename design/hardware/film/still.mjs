// node still.mjs poster                light and words on the poster, see still.py
// node still.mjs prompt                the prompt of the loop
// node still.mjs loop <folder> [n,n]   the words on every frame of the loop
import {open} from './lib.mjs'
const [what='poster',dir,only]=process.argv.slice(2),b=await open('still.html');await b.run(`Promise.all([document.fonts.load('700 20px JB'),document.fonts.load('400 20px JB')]).then(()=>0)`)
if(what=='prompt')await b.run('prompt_()')
else if(what=='loop')for(const i of only?only.split(','):Array(215).keys())await b.run(`loop('${dir}',${i})`)
else await b.run(`poster('${what}')`)
b.close();process.exit()
