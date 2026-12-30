import {spawn} from 'node:child_process';import {createServer} from 'node:http';import {readFileSync,writeFileSync,mkdtempSync,mkdirSync} from 'node:fs';import {join,dirname} from 'node:path';import {tmpdir} from 'node:os'
// Opens a page of this folder in Chrome without a window. The page reads from and posts to the work folder
const REPO=join(import.meta.dirname,'../../..')
export const HERE=import.meta.dirname, WEB=join(REPO,'target/web'), WORK=process.env.WORK||join(REPO,'target/film')
mkdirSync(WORK,{recursive:true});process.chdir(WORK)
const TYPE={html:'text/html',js:'text/javascript',woff:'font/woff',png:'image/png',jpg:'image/jpeg',svg:'image/svg+xml'}
export const open=async(page='cap.html')=>{
 const srv=createServer((q,s)=>{const u=decodeURIComponent(q.url.split('?')[0]);if(q.method=='POST'){const b=[];q.on('data',d=>b.push(d));q.on('end',()=>{const p=join(WORK,u);mkdirSync(dirname(p),{recursive:true});writeFileSync(p,Buffer.concat(b));s.end('ok')});return}
  try{const p=u.startsWith('/web/')?join(WEB,u.slice(5)):u.endsWith('.html')?join(HERE,u):join(WORK,u);const d=readFileSync(p);s.setHeader('content-type',TYPE[p.split('.').pop()]??'application/octet-stream');s.end(d)}catch{s.statusCode=404;s.end()}})
 await new Promise(r=>srv.listen(0,'127.0.0.1',r));const port=srv.address().port
 const dir=mkdtempSync(join(tmpdir(),'cap-'))
 const chrome=spawn(process.env.CHROME??'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',['--headless=new','--mute-audio','--no-first-run','--user-data-dir='+dir,'--remote-debugging-port=0','--window-size=1920,1080','--force-device-scale-factor=1','about:blank'])
 const addr=await new Promise(f=>chrome.stderr.on('data',d=>{const m=/ws:\/\/([^/]+)/.exec(d);if(m)f(m[1])}))
 const tab=(await(await fetch(`http://${addr}/json`)).json()).find(t=>t.type=='page')
 const ws=new WebSocket(tab.webSocketDebuggerUrl),wait=new Map();await new Promise(r=>ws.onopen=r)
 ws.onmessage=({data})=>{const m=JSON.parse(data);wait.get(m.id)?.(m);wait.delete(m.id)}
 let id=0;const send=(method,params={})=>new Promise((ok,no)=>{wait.set(++id,m=>m.error?no(new Error(m.error.message)):ok(m.result));ws.send(JSON.stringify({id,method,params}))})
 const run=async e=>{const r=await send('Runtime.evaluate',{expression:e,returnByValue:true,awaitPromise:true});if(r.exceptionDetails)throw new Error(r.exceptionDetails.exception?.description??JSON.stringify(r.exceptionDetails));return r.result.value}
 await send('Page.enable');await send('Page.navigate',{url:`http://127.0.0.1:${port}/${page}`});await new Promise(r=>setTimeout(r,900))
 return{run,send,close(){chrome.kill();srv.close();ws.close()}}}
