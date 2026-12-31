// Checks the pages in a headless Chrome: keys, focus, wheel, the sound that is sent and what is kept.
// It needs no package, only Node and Chrome.
//
//   crates/web/build.sh && node crates/web/test.mjs [part of a name ...]
//
// CHROME sets the path of the browser, WEB the folder with the built pages.
import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const HERE = dirname(fileURLToPath(import.meta.url)), WEB = resolve(process.env.WEB ?? join(HERE, '../../target/web'))
const CHROME = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
const sleep = ms => new Promise(done => setTimeout(done, ms))

/* Runs in every page before its own scripts: keeps the program and the sound within reach */
const reach = () => {
  const t = window.__t = { blocks: [], keys: [], draws: 0, size: [0, 0] }
  const instantiate = WebAssembly.instantiate
  WebAssembly.instantiate = async (...a) => {
    const r = await instantiate(...a), real = r.instance.exports
    t.wasm = real
    const draw = (cols, rows, ms, heard) => { t.draws++; t.size = [cols, rows]; return real.draw(cols, rows, ms, heard) }
    return { module: r.module, instance: { exports: { ...real, draw } } }
  }
  window.AudioContext = class extends AudioContext { constructor(...a) { super(...a); t.audio = this } }
  // Every block of samples: when it plays, when it was sent, how loud it is
  const start = AudioBufferSourceNode.prototype.start
  AudioBufferSourceNode.prototype.start = function (when) {
    t.blocks.push([when, t.audio.currentTime, this.buffer.length, this.buffer.getChannelData(0).reduce((p, v) => Math.max(p, Math.abs(v)), 0)])
    return start.call(this, when)
  }
  document.addEventListener('keydown', () => t.keys.push([t.audio?.currentTime ?? 0, t.blocks.length]), true)
  const text = length => new TextDecoder().decode(new Uint8Array(t.wasm.memory.buffer, t.wasm.saved(), length))
  const lines = what => text(t.wasm.tell(what)).split('\n').filter(Boolean).map(l => l.split('\t'))
  t.state = () => Object.fromEntries(lines(2))
  t.spots = () => lines(1).map(([kind, n, x, y, w, h]) => ({ kind, n: +n, x: +x, y: +y, w: +w, h: +h }))
  t.controls = () => lines(0).filter(l => l[0] == 'control')
  t.session = () => text(t.wasm.save())
  // The middle of a control on the page
  t.at = name => {
    const n = +t.controls().find(c => c[4] == name)[1], s = t.spots().find(s => s.kind == 'control' && s.n == n)
    const r = document.getElementById('screen').getBoundingClientRect()
    return [r.left + (s.x + s.w / 2) * r.width / t.size[0], r.top + (s.y + s.h / 2) * r.height / t.size[1]]
  }
}

/* ---- The browser */
const profile = mkdtempSync(join(tmpdir(), 'pages-'))
const chrome = spawn(CHROME, ['--headless=new', '--mute-audio', '--no-first-run', `--user-data-dir=${profile}`,
  '--remote-debugging-port=0', '--window-size=1280,800', 'about:blank'])
const address = await new Promise((found, failed) => {
  chrome.once('error', failed)
  chrome.stderr.on('data', d => { const m = /ws:\/\/([^/]+)/.exec(d); if (m) found(m[1]) })
})
const tab = (await (await fetch(`http://${address}/json`)).json()).find(t => t.type == 'page')
const socket = new WebSocket(tab.webSocketDebuggerUrl), waiting = new Map()
await new Promise(open => { socket.onopen = open })
// What a question of the page is answered with, and the questions that came
let answer = true, asked = []
socket.onmessage = ({ data }) => {
  const m = JSON.parse(data)
  if (m.method == 'Page.javascriptDialogOpening') {
    asked.push(m.params.message)
    send('Page.handleJavaScriptDialog', { accept: answer })
  }
  waiting.get(m.id)?.(m)
  waiting.delete(m.id)
}
let id = 0
const send = (method, params = {}) => new Promise((done, failed) => {
  waiting.set(++id, m => m.error ? failed(new Error(method + ': ' + m.error.message)) : done(m.result))
  socket.send(JSON.stringify({ id, method, params }))
})
const run = async expression => {
  const r = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true })
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text)
  return r.result.value
}
const until = async (expression, ms = 5000) => {
  for (const end = Date.now() + ms; Date.now() < end; await sleep(25)) if (await run(expression)) return
  throw new Error('It never came: ' + expression)
}
await send('Page.enable')
await send('Performance.enable')
await send('Page.addScriptToEvaluateOnNewDocument', { source: `(${reach})()` })

/* Opens a page with nothing but `stored` in the store of the browser, and waits for the panel */
const open = async (file, { width = 1280, height = 800, mobile = false, stored = {}, keep = false } = {}) => {
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: mobile ? 3 : 1, mobile })
  await send('Emulation.setTouchEmulationEnabled', { enabled: mobile })
  const fill = `localStorage.clear();for (const [k, v] of Object.entries(${JSON.stringify(stored)})) localStorage.setItem(k, v)`
  const once = keep ? null : await send('Page.addScriptToEvaluateOnNewDocument', { source: fill })
  await send('Page.navigate', { url: pathToFileURL(join(WEB, file)).href })
  await until(`window.__t?.wasm && __t.draws > 2 && document.fonts.status == 'loaded'`)
  if (once) await send('Page.removeScriptToEvaluateOnNewDocument', once)
  asked = []
  answer = true
}
const CODES = { Tab: 9, Enter: 13, Escape: 27, ' ': 32, PageUp: 33, PageDown: 34, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, '[': 219, ']': 221, '?': 191 }
/* A key as the keyboard sends it. `mods` holds letters of alt, ctrl, meta and shift */
const key = async (name, mods = '') => {
  const modifiers = [...mods].reduce((all, m) => all | { a: 1, c: 2, m: 4, s: 8 }[m], 0)
  const code = CODES[name] ?? (/^F\d$/.test(name) ? 111 + +name[1] : name.toUpperCase().charCodeAt(0))
  const event = { key: name, code: name.length > 1 ? name : '', windowsVirtualKeyCode: code, modifiers }
  await send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...event })
  await send('Input.dispatchKeyEvent', { type: 'keyUp', ...event })
}
const keys = async (...names) => { for (const name of names) await key(name) }
/* A click with the mouse on the middle of an element */
const click = async selector => {
  const [x, y] = await run(`(() => { const r = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2] })()`)
  for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 })
}
/* Wheel events on a control, all at once like a swipe on a trackpad that runs on */
const wheel = (name, events) => run(`(() => { const [clientX, clientY] = __t.at(${JSON.stringify(name)})
  for (const [deltaY, deltaX = 0, deltaMode = 0] of ${JSON.stringify(events)})
    document.getElementById('screen').dispatchEvent(new WheelEvent('wheel', { deltaY, deltaX, deltaMode, clientX, clientY, bubbles: true, cancelable: true })) })()`)
const state = () => run('__t.state()')
const focus = () => run(`(e => e == document.body ? 'body' : e.id || e.tagName + ':' + e.textContent.trim())(document.activeElement)`)
const median = list => list.toSorted((a, b) => a - b)[list.length >> 1]
const ms = seconds => Math.round(seconds * 1000)

/* ---- The checks */
const tests = []
const test = (name, check) => tests.push([name, check])

test('a key reaches the program with the time of now, not of the last frame', async () => {
  await open('index.html')
  await run('window.requestAnimationFrame = () => 0')
  await sleep(100)
  await key(' ')
  await sleep(1000)
  assert.equal((await state()).step, '', 'no frame, so the program knows no step yet')
  await key('ArrowRight')
  assert.notEqual((await state()).step, '', 'the key brought the time along')
})

/* ---- Run */
const wanted = process.argv.slice(2)
let failed = 0
try {
  for (const [name, check] of tests) {
    if (wanted.length && !wanted.some(w => name.includes(w))) continue
    try {
      await check()
      console.log('ok   ' + name)
    } catch (e) {
      failed++
      console.log('FAIL ' + name + '\n     ' + String(e.message).split('\n').join('\n     '))
    }
  }
} finally {
  chrome.kill()
  await new Promise(done => chrome.once('exit', done))
  rmSync(profile, { recursive: true, force: true, maxRetries: 5 })
}
console.log(failed ? `${failed} failed` : 'All fine')
process.exit(failed ? 1 : 0)
