// node still.mjs <look> : light and words on the poster, see still.py
import {open} from './lib.mjs'
const b=await open('still.html');await b.run(`Promise.all([document.fonts.load('700 20px JB'),document.fonts.load('400 20px JB')]).then(()=>0)`);await b.run(`poster('${process.argv[2]??'poster'}')`);b.close();process.exit()
