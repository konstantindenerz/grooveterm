// Records docs/demo/demo.mp4 from the browser page, without a microphone or a screen.
// The page runs on a clock of its own, one frame at a time, so picture and sound match exactly.
//
//   crates/web/build.sh && node docs/demo/record.mjs
//
// Needs ffmpeg and Chrome. CHROME sets the path of the browser.
// GitHub only plays uploaded videos: drop the file into the README editor there and use the link it gives.
import { spawn, execFileSync } from 'node:child_process'
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const HERE = dirname(fileURLToPath(import.meta.url)), PAGE = join(HERE, '../../target/web/index.html')
const CHROME = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
// The encoder that comes with ffmpeg hangs on this recording on a Mac
const AAC = process.platform == 'darwin' ? 'aac_at' : 'aac'
const FPS = 30, RATE = 48000, BAR = 4 * 60 / 128, START = 1

/* What happens: bar, keys, and the line below the panel */
const script = []
const at = (bar, keys, cap, text) => script.push({ time: START + bar * BAR, keys, cap, text })
const sweep = (from, bars, steps) => steps.forEach((key, i) => at(from + bars * i / steps.length, [key]))
const times = (n, key) => Array(n).fill(key)

at(-START / BAR, [], '', 'grooveterm, acid bassline and drum machine for your terminal')
at(0, [' '], 'Space', 'runs both machines on one clock')
at(2, [], '↑ ↓', 'turn the selected knob, here CUTOFF')
sweep(2, 1.2, times(26, 'ArrowUp'))
sweep(3.2, .8, times(26, 'ArrowDown'))
at(4, [], '[ ]', 'turn a second knob at the same time, here RESO')
sweep(4, 1, times(36, '['))
sweep(5, .9, times(40, ']'))
at(6, ['0'], '0', 'brings the drums to the front')
at(7, ['F1'], 'F1', 'mutes the bass drum')
at(8, ['F1'], 'F1', 'and brings it back')
at(9, ['0', 'i'], 'i', 'writes: a moving knob is recorded step by step')
sweep(9, .5, times(8, '+ArrowUp').slice(0, 4))
sweep(9.5, .5, times(5, '+ArrowDown'))
at(10, ['Escape'], '', 'the recorded move plays from here on')
// Four themes and four looks, so both end where they started
at(12, ['T'], 'T', 'picks a theme')
sweep(12.5, 2.5, times(4, 'ArrowDown'))
at(15, [], '← →', 'picks a look')
sweep(15.25, 1.75, times(4, 'ArrowRight'))
at(17.25, ['Escape'], '', 'grooveterm, acid bassline and drum machine for your terminal')
at(18, [' '], '', 'grooveterm, acid bassline and drum machine for your terminal')
const END = START + 18 * BAR + 1

/* What the panel looks like at the start */
const SESSION = 'curves = 2\ncase = "silver"\nlook = "night"\n'

/* Runs in the page before its own script and takes over time and sound */
const takeOver = rate => {
  let now = 0
  const frames = [], timers = [], sound = []
  performance.now = () => now * 1000
  window.requestAnimationFrame = f => frames.push(f)
  window.setInterval = f => timers.push(f)
  window.AudioContext = class {
    sampleRate = rate
    state = 'suspended'
    get currentTime() { return now }
    async resume() { this.state = 'running' }
    async close() {}
    createGain() { return { connect() {} } }
    createBuffer(_, length) { return { duration: length / rate, copyToChannel(x) { this.data = x.slice() } } }
    createBufferSource() { return { connect() {}, start(when) { sound.push([Math.round(when * rate), this.buffer.data]) } } }
  }
  const out = document.createElement('canvas'), g = out.getContext('2d')
  let caption = {}
  window.film = {
    key: name => {
      const shiftKey = name.length > 1 && name[0] == '+'
      const e = new KeyboardEvent('keydown', { key: shiftKey ? name.slice(1) : name, shiftKey, cancelable: true, bubbles: true })
      document.getElementById('screen').dispatchEvent(e)
    },
    caption: (cap, text) => { caption = { cap, text } },
    frame: time => {
      now = time
      timers.forEach(f => f())
      frames.splice(0).forEach(f => f(now * 1000))
      const screen = document.getElementById('screen'), bar = 64
      out.width = screen.width & ~1
      out.height = screen.height + bar & ~1
      g.fillStyle = '#111214'
      g.fillRect(0, 0, out.width, out.height)
      g.drawImage(screen, 0, 0)
      const y = screen.height + bar / 2
      let x = 24
      g.textBaseline = 'middle'
      if (caption.cap) {
        g.font = '700 24px "JetBrains Mono",Menlo,monospace'
        const width = g.measureText(caption.cap).width + 28
        g.fillStyle = '#d8203a'
        g.beginPath()
        g.roundRect(x, y - 20, width, 40, 6)
        g.fill()
        g.fillStyle = '#fff'
        g.fillText(caption.cap, x + 14, y + 1)
        x += width + 18
      }
      g.font = '400 24px "JetBrains Mono",Menlo,monospace'
      g.fillStyle = '#e8e8e4'
      g.fillText(caption.text ?? '', x, y + 1)
      return out.toDataURL('image/jpeg', .95).slice(23)
    },
    sound: seconds => {
      const all = new Int16Array(seconds * rate)
      for (const [start, data] of sound)
        data.forEach((v, i) => { if (start + i < all.length) all[start + i] = Math.round(v * 32767) })
      let text = ''
      const bytes = new Uint8Array(all.buffer)
      for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode(...bytes.subarray(i, i + 32768))
      return btoa(text)
    },
  }
}

const dir = mkdtempSync(join(tmpdir(), 'demo-'))
const chrome = spawn(CHROME, ['--headless=new', '--mute-audio', '--no-first-run', `--user-data-dir=${dir}/profile`,
  '--remote-debugging-port=0', '--window-size=1640,1200', '--allow-file-access-from-files', 'about:blank'])
const address = await new Promise((found, failed) => {
  chrome.once('error', failed)
  chrome.stderr.on('data', d => { const m = /ws:\/\/([^/]+)/.exec(d); if (m) found(m[1]) })
})
try {
  const tab = (await (await fetch(`http://${address}/json`)).json()).find(t => t.type == 'page')
  const socket = new WebSocket(tab.webSocketDebuggerUrl), waiting = new Map()
  await new Promise(open => { socket.onopen = open })
  socket.onmessage = ({ data }) => { const m = JSON.parse(data); waiting.get(m.id)?.(m); waiting.delete(m.id) }
  let id = 0
  const send = (method, params = {}) => new Promise((done, failed) => {
    waiting.set(++id, m => m.error ? failed(new Error(m.error.message)) : done(m.result))
    socket.send(JSON.stringify({ id, method, params }))
  })
  const run = async expression => {
    const r = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true })
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description)
    return r.result.value
  }
  await send('Page.enable')
  await send('Page.addScriptToEvaluateOnNewDocument', { source: `localStorage.setItem('rack-session', ${JSON.stringify(SESSION)});(${takeOver})(${RATE})` })
  await send('Page.navigate', { url: pathToFileURL(PAGE).href })
  await new Promise(done => setTimeout(done, 1500))
  await run('document.fonts.ready.then(() => 0)')

  const video = join(dir, 'video.mp4')
  const encoder = spawn('ffmpeg', ['-y', '-loglevel', 'error', '-f', 'image2pipe', '-c:v', 'mjpeg', '-r', FPS, '-i', '-',
    '-c:v', 'libx264', '-crf', '20', '-preset', 'medium', '-pix_fmt', 'yuv420p', video], { stdio: ['pipe', 'inherit', 'inherit'] })
  const encoded = new Promise(done => encoder.once('close', done))
  script.sort((a, b) => a.time - b.time)
  // The panel only shows once the clock moves, and players take the first frame as the preview
  await run(`film.frame(${1 / FPS})`)
  for (let n = 0; n < END * FPS; n++) {
    const now = n / FPS
    while (script[0]?.time <= now) {
      const { keys, cap, text } = script.shift()
      if (text) await run(`film.caption(${JSON.stringify(cap)}, ${JSON.stringify(text)})`)
      for (const key of keys) await run(`film.key(${JSON.stringify(key)})`)
    }
    encoder.stdin.write(Buffer.from(await run(`film.frame(${now})`), 'base64'))
  }
  encoder.stdin.end()
  await encoded
  const pcm = join(dir, 'sound.pcm')
  const sound = Buffer.from(await run(`film.sound(${END})`), 'base64')
  if (sound.every(byte => !byte)) throw new Error('The recording is silent, so the keys did not reach the panel')
  writeFileSync(pcm, sound)
  const ffmpeg = (...args) => execFileSync('ffmpeg', ['-nostdin', '-y', '-loglevel', 'error', ...args], { timeout: 60000 })
  ffmpeg('-i', video, '-f', 's16le', '-ar', RATE, '-ac', 1, '-i', pcm,
    '-c:v', 'copy', '-c:a', AAC, '-b:a', '192k', '-movflags', '+faststart', join(HERE, 'demo.mp4'))
} finally {
  chrome.kill()
  await new Promise(done => chrome.once('exit', done))
  rmSync(dir, { recursive: true, force: true, maxRetries: 5 })
}
