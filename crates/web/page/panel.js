/* Runs the machines on the canvas and fills its parent with them. Both pages use this. */
const Panel = ({ canvas, remember = false, onframe = () => {} }) => {
const g = canvas.getContext('2d'), room = canvas.parentElement
const BLOCK = 2048, AHEAD = .12
const NAMED = { ArrowLeft: 1, ArrowRight: 2, ArrowUp: 3, ArrowDown: 4, Enter: 9, Backspace: 10, Tab: 11, Escape: 13 }
const BRAILLE = [[1, 8], [2, 16], [4, 32], [64, 128]]
let wasm, cols = 80, rows = 24, cw = 9, ch = 18, font = 15, audio, next = 0, first = 0, sent = 0, shown = []

const code = e => {
  if (/^F[1-8]$/.test(e.key)) return 13 + +e.key[1]
  const c = NAMED[e.key] ?? (e.key.length == 1 ? e.key.codePointAt(0) : 0)
  return e.shiftKey && c >= 1 && c <= 4 ? c + 4 : e.shiftKey && c == 11 ? 12 : c
}

/* Sound: blocks of samples are queued a little ahead of the clock */
const wake = () => { audio.resume() }
const heard = () => Math.max(0, (audio.currentTime - first) * audio.sampleRate)
const feed = () => {
  if (audio.state != 'running') return
  if (next < audio.currentTime) {
    // Late or just started: the count of heard samples starts from here
    next = audio.currentTime + .02
    first = next - sent / audio.sampleRate
  }
  while (next < audio.currentTime + AHEAD) {
    const block = audio.createBuffer(1, BLOCK, audio.sampleRate), source = audio.createBufferSource()
    // The call can move the memory, so the view comes after it
    const at = wasm.render(BLOCK)
    block.copyToChannel(new Float32Array(wasm.memory.buffer, at, BLOCK), 0)
    source.buffer = block
    source.connect(audio.destination)
    source.start(next)
    next += block.duration
    sent += BLOCK
  }
}

/* Screen: only cells that changed are painted */
const css = c => '#' + (c & 0xffffff).toString(16).padStart(6, '0')
const sextant = c => {
  if (c == 0x258c) return 21
  if (c == 0x2590) return 42
  if (c == 0x2588) return 63
  const n = c - 0x1fb00 + 1
  return n < 1 || n > 60 ? 0 : n + (n > 20) + (n > 40)
}
const paint = (x, y, c, fg, bg) => {
  const d = devicePixelRatio || 1, X = i => Math.round(i * cw * d), Y = i => Math.round(i * ch * d)
  const a = X(x), b = Y(y), w = X(x + 1) - a, h = Y(y + 1) - b, mask = sextant(c)
  g.fillStyle = css(bg)
  g.fillRect(a, b, w, h)
  if (c == 32) return
  g.fillStyle = css(fg)
  if (mask) {
    const mid = w >> 1, cut = [0, Math.round(h / 3), Math.round(h * 2 / 3), h]
    for (let k = 0; k < 6; k++) if (mask >> k & 1) {
      const r = k >> 1
      g.fillRect(a + (k & 1 ? mid : 0), b + cut[r], k & 1 ? w - mid : mid, cut[r + 1] - cut[r])
    }
  } else if (c >= 0x2800 && c <= 0x28ff) {
    const r = Math.min(w / 4, h / 8) * .86
    g.beginPath()
    BRAILLE.forEach((bits, j) => bits.forEach((bit, i) => {
      if (!(c - 0x2800 & bit)) return
      const px = a + w * (.25 + i * .5), py = b + h * (.125 + j * .25)
      g.moveTo(px + r, py)
      g.arc(px, py, r, 0, 7)
    }))
    g.fill()
  } else if (c == 0x2580) g.fillRect(a, b, w, h >> 1)
  else if (c == 0x2500 || c == 0x2501 || c == 0x2578) {
    const line = Math.round((c == 0x2500 ? 1.4 : 3) * d)
    g.fillRect(a, b + (h - line >> 1), c == 0x2578 ? w / 2 : w, line)
  } else if (c == 0x258f) g.fillRect(a, b, Math.max(1, w / 8), h)
  else if (c == 0x25cf) {
    g.beginPath()
    g.arc(a + w / 2, b + h / 2, w * .44, 0, 7)
    g.fill()
  } else {
    g.font = (fg >> 24 ? '700 ' : '400 ') + font * d + 'px "JetBrains Mono",Menlo,monospace'
    g.fillText(String.fromCodePoint(c), a + w / 2, b + h / 2 + d * .5)
  }
}
const frame = () => {
  const at = wasm.draw(cols, rows, performance.now(), heard())
  const cells = new Uint32Array(wasm.memory.buffer, at, cols * rows * 3)
  for (let i = 0; i < cells.length; i += 3) {
    const [c, fg, bg] = [cells[i], cells[i + 1], cells[i + 2]]
    if (shown[i] == c && shown[i + 1] == fg && shown[i + 2] == bg) continue
    paint(i / 3 % cols, i / 3 / cols | 0, c, fg, bg)
    shown[i] = c, shown[i + 1] = fg, shown[i + 2] = bg
  }
  onframe()
}
/* The biggest layout that stays readable: both machines with room, both, or one without knobs */
const LAYOUTS = [[176, 50, 12], [136, 34, 7], [80, 24, 0]]
let fitted = ''
const fit = () => {
  const d = devicePixelRatio || 1, W = room.clientWidth, H = room.clientHeight
  if (!W || !H || fitted == [W, H, d].join()) return
  fitted = [W, H, d].join()
  for (const [c, r, least] of LAYOUTS) {
    font = Math.min(20, W / c / .6, H / r / 1.25)
    if (font >= least) break
  }
  cw = font * .6
  ch = font * 1.25
  cols = Math.max(80, Math.floor(W / cw + .001))
  // Upright, a panel as high as the screen would mostly be gaps
  rows = Math.max(24, Math.min(Math.floor(H / ch + .001), Math.round(cols * .6)))
  canvas.width = Math.round(cols * cw * d)
  canvas.height = Math.round(rows * ch * d)
  canvas.style.width = cols * cw + 'px'
  canvas.style.height = rows * ch + 'px'
  g.textAlign = 'center'
  g.textBaseline = 'middle'
  shown = []
}

/* The session stays in this browser */
const STORE = 'rack-session'
const load = () => {
  try {
    const stored = localStorage.getItem(STORE) ?? '', text = new TextEncoder().encode(stored)
    const at = wasm.text(text.length)
    new Uint8Array(wasm.memory.buffer, at, text.length).set(text)
    // Leaving the page writes a new session, so keep one that can not be read
    if (!wasm.restore()) localStorage.setItem(STORE + '-unreadable', stored)
  } catch {}
}
const save = () => {
  const length = wasm.save(), at = wasm.saved()
  try { localStorage.setItem(STORE, new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, at, length))) } catch {}
}

const press = c => { wake(); wasm.key(c); feed() }
const bind = () => {
  // As in a terminal the keys work at once, without a click on the panel
  document.addEventListener('keydown', e => {
    if (e.target.closest('input') || e.target.closest('a,button') && ['Enter', ' ', 'Tab'].includes(e.key)) return
    const c = code(e)
    if (!c || e.metaKey || e.ctrlKey || e.altKey && e.key.length > 1) return
    e.preventDefault()
    press(c)
  })
  const point = (kind, e) => {
    const r = canvas.getBoundingClientRect(), at = (v, n) => Math.max(0, Math.min(n - 1, Math.floor(v)))
    wasm.pointer(kind, at((e.clientX - r.left) / cw, cols), at((e.clientY - r.top) / ch, rows))
  }
  canvas.oncontextmenu = e => { e.preventDefault(); point(5, e) }
  canvas.onpointerdown = e => { if (e.button) return; wake(); canvas.setPointerCapture(e.pointerId); point(0, e) }
  canvas.onpointermove = e => { if (e.buttons & 1) point(1, e) }
  // For a finger only lifting it counts as a gesture that may start the sound
  canvas.onpointerup = e => { if (e.button) return; wake(); point(2, e) }
  canvas.addEventListener('wheel', e => {
    e.preventDefault()
    point(e.deltaY < 0 ? 3 : 4, e)
  }, { passive: false })
  new ResizeObserver(fit).observe(room)
  if (!remember) return
  addEventListener('pagehide', save)
  document.addEventListener('visibilitychange', save)
}

const begin = async () => {
  const bytes = Uint8Array.from(atob(MODULE), c => c.charCodeAt(0))
  wasm = (await WebAssembly.instantiate(bytes, {})).instance.exports
  // Otherwise the silent switch of an iPhone mutes the page
  if (navigator.audioSession) navigator.audioSession.type = 'playback'
  audio = new AudioContext({ latencyHint: 'interactive' })
  wasm.start(audio.sampleRate, Date.now() >>> 0 || 1)
  if (remember) load()
  fit()
  bind()
  document.fonts?.ready.then(() => { shown = [] })
  setInterval(feed, 20)
  let last = 0
  const loop = now => {
    if (now - last > 30) { last = now; frame() }
    requestAnimationFrame(loop)
  }
  requestAnimationFrame(loop)
}
/* Names, keys, areas and state, as lines of fields. See guide.rs */
const tell = what => {
  const length = wasm.tell(what), at = wasm.saved()
  const text = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, at, length))
  return text.split('\n').filter(Boolean).map(l => l.split('\t'))
}
return {
  ready: begin(),
  press: key => { press(typeof key == 'string' ? key.codePointAt(0) : key); canvas.focus({ preventScroll: true }) },
  running: () => wasm.is_running(),
  tell,
  cell: () => ({ width: cw, height: ch }),
}
}
