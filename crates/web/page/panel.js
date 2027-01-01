/* Runs the machines on the canvas and fills its parent with them. Needs sound.js */
const Panel = ({ canvas, remember = false, listens = () => true, travel, onframe = () => {}, onfit = () => {} }) => {
const g = canvas.getContext('2d'), room = canvas.parentElement
const sound = Sound(), { wake, feed, heard } = sound
const NAMED = { ArrowLeft: 1, ArrowRight: 2, ArrowUp: 3, ArrowDown: 4, Enter: 9, Backspace: 10, Tab: 11, Escape: 13 }
const BRAILLE = [[1, 8], [2, 16], [4, 32], [64, 128]]
let wasm, cols = 80, rows = 24, cw = 9, ch = 18, font = 15, shown = []
// Something happened that the next frame has to show
let stirred = true

const code = e => {
  // Windows sends AltGr as Ctrl with Alt. What it types is a character like any other
  const typed = e.key.length == 1 && !e.metaKey && (e.ctrlKey && e.altKey || e.getModifierState?.('AltGraph'))
  // Undo and redo, the only keys with Ctrl or Cmd
  if ((e.ctrlKey || e.metaKey) && !typed) return e.altKey ? 0 : { z: e.shiftKey ? 23 : 22, y: e.ctrlKey ? 23 : 0 }[e.key.toLowerCase()] ?? 0
  if (/^F[1-8]$/.test(e.key)) return 13 + +e.key[1]
  const c = NAMED[e.key] ?? (e.key.length == 1 ? e.key.codePointAt(0) : 0)
  return e.shiftKey && c >= 1 && c <= 4 ? c + 4 : e.shiftKey && c == 11 ? 12 : c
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
  } else if (c == 0x25cb) {
    g.beginPath()
    g.arc(a + w / 2, b + h / 2, w * .36, 0, 7)
    g.lineWidth = Math.max(1, w * .13)
    g.strokeStyle = css(fg)
    g.stroke()
  } else {
    g.font = (fg >> 24 ? '700 ' : '400 ') + font * d + 'px "JetBrains Mono",Menlo,monospace'
    g.fillText(String.fromCodePoint(c), a + w / 2, b + h / 2 + d * .5)
  }
}
/* True if the picture changed */
const frame = () => {
  const at = wasm.draw(cols, rows, performance.now(), heard())
  const cells = new Uint32Array(wasm.memory.buffer, at, cols * rows * 3)
  let changed = false
  for (let i = 0; i < cells.length; i += 3) {
    const [c, fg, bg] = [cells[i], cells[i + 1], cells[i + 2]]
    if (shown[i] == c && shown[i + 1] == fg && shown[i + 2] == bg) continue
    paint(i / 3 % cols, i / 3 / cols | 0, c, fg, bg)
    shown[i] = c, shown[i + 1] = fg, shown[i + 2] = bg
    changed = true
  }
  return changed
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
  stirred = true
  onfit(font)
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

/* Like the terminal, the program gets the time before each key and each move of the pointer */
const sync = () => { stirred = true; wasm.sync(performance.now(), heard()) }
const press = c => { wake(); sync(); wasm.key(c); feed() }
const touch = (kind, x, y) => { sync(); wasm.pointer(kind, x, y); feed() }
const restore = sound.load
sound.load = session => { stirred = true; return restore(session) }
/* The icon of the tab and of the home screen wears a light case. A dark one keeps the amber icon.
   The files come from icons.mjs */
let worn = ''
const wear = () => {
  const name = sound.tell(3)[0]?.[0] ?? ''
  if (name == worn) return
  worn = name
  const put = (rel, file) => document.querySelector(`link[rel="${rel}"]`)?.setAttribute('href', file)
  put('icon', name ? `icon-${name}.svg` : 'icon.svg')
  put('apple-touch-icon', name ? `icon-180-${name}.png` : 'icon-180.png')
}
const bind = () => {
  // Tab belongs to the program. Escape twice, with nothing open that it would close, lets the keyboard
  // out to the line above. Tab then walks through the page until another key is pressed on the panel
  const OPEN = ['Piano', 'Pads', 'Mute', 'Jump', 'Themes', 'Help']
  let escaped = -Infinity, away = false
  const leave = on => { away = on; canvas.classList.toggle('away', on) }
  const out = e => {
    const pair = e.key == 'Escape' && e.timeStamp - escaped < 500
    escaped = e.key == 'Escape' && !pair && !OPEN.includes(sound.tell(2).find(([name]) => name == 'context')?.[1]) ? e.timeStamp : -Infinity
    const link = pair && [...document.querySelectorAll('.bar a, .bar button')].find(l => l.offsetParent)
    if (!link) return false
    leave(true)
    link.focus()
    return true
  }
  // As in a terminal the keys work at once, without a click on the panel
  document.addEventListener('keydown', e => {
    if (!listens()) return
    if (e.target.closest('input') || e.target.closest('a,button') && ['Enter', ' ', 'Tab'].includes(e.key)) return
    if (away && e.key == 'Tab') return
    const c = code(e)
    if (!c || e.altKey && e.key.length > 1) return
    e.preventDefault()
    if (out(e)) return
    if (!e.target.closest('a,button')) leave(false)
    press(c)
  })
  const point = (kind, e) => {
    // The offset is right even when the panel is zoomed or tilted
    const at = (v, n) => Math.max(0, Math.min(n - 1, Math.floor(v)))
    touch(kind, at(e.offsetX / canvas.clientWidth * cols, cols), at(e.offsetY / canvas.clientHeight * rows, rows))
  }
  canvas.oncontextmenu = e => { e.preventDefault(); point(5, e) }
  canvas.onpointerdown = e => { if (e.button) return; wake(); leave(false); canvas.setPointerCapture(e.pointerId); grab(e); point(0, e) }
  // A knob turns with the way of the hand on the screen, however large the panel is, and also beyond its edge
  let grip = null
  const grab = e => {
    const col = Math.floor(e.offsetX / canvas.clientWidth * cols), row = Math.floor(e.offsetY / canvas.clientHeight * rows)
    const spot = sound.tell(1).find(([kind, , x, y, w, h]) => kind == 'control' && col >= +x && col < +x + +w && row >= +y && row < +y + +h)
    const range = spot && sound.tell(0).find(([what, n]) => what == 'control' && n == spot[1])?.at(-1).split(' to ').map(Number)
    grip = range?.length == 2 ? { col, row, x: e.clientX, y: e.clientY, range: range[1] - range[0], way: travel ?? canvas.clientHeight / rows * 16 } : null
  }
  canvas.onpointermove = e => {
    if (!(e.buttons & 1)) return
    if (!grip) return point(1, e)
    const { range, way } = grip, by = Math.max(-range, Math.min(range, Math.round((grip.y - e.clientY) / way * range + (e.clientX - grip.x) / way * range / 6)))
    // The program counts 16 rows for the whole range and a column for one step
    const lines = Math.trunc(by / range * 16)
    touch(1, grip.col + by - Math.trunc(lines * range / 16), grip.row - lines)
  }
  // For a finger only lifting it counts as a gesture that may start the sound
  canvas.onpointerup = e => { if (e.button) return; wake(); point(2, e) }
  // A notch of a wheel is one step, however far it says it went. A trackpad sends many small moves
  // and goes on after the fingers left, so there the way counts: one step for every NOTCH pixels
  const NOTCH = 40, UNIT = [1, 100 / 3, 100]
  let rolled = 0, way = 0, last = -Infinity
  canvas.addEventListener('wheel', e => {
    e.preventDefault()
    const by = e.deltaY * (UNIT[e.deltaMode] ?? 1)
    if (!by) return
    // The first move after a pause or a turn counts at once
    const fresh = e.timeStamp - last > 200 || Math.sign(by) != way
    last = e.timeStamp
    way = Math.sign(by)
    rolled = fresh ? NOTCH : rolled + Math.abs(by)
    if (rolled < NOTCH) return
    // What is left over would make a wheel count some of its notches twice
    rolled = 0
    point(by < 0 ? 3 : 4, e)
  }, { passive: false })
  new ResizeObserver(fit).observe(room)
  if (!remember) return
  addEventListener('pagehide', save)
  document.addEventListener('visibilitychange', save)
}

const begin = async () => {
  wasm = await sound.begin()
  if (remember) load()
  fit()
  bind()
  document.fonts?.ready.then(() => { shown = []; stirred = true })
  let last = 0, drawn = 0, moving = true
  const loop = now => {
    if (now - last > 30) {
      last = now
      // The picture only changes with the sound or with a key, a click or a session. Without them it
      // is drawn a few times a second, to be sure
      if (stirred || moving || !sound.idle() || now - drawn > 250) {
        // The case only changes with a key, a click or a session
        if (stirred) wear()
        stirred = false
        drawn = now
        moving = frame()
      }
      onframe()
    }
    requestAnimationFrame(loop)
  }
  requestAnimationFrame(loop)
}
return {
  ready: begin(),
  press: key => { press(typeof key == 'string' ? key.codePointAt(0) : key); canvas.focus({ preventScroll: true }) },
  running: () => wasm.is_running(),
  tell: sound.tell,
  sound,
  // A click without turning anything
  select: (x, y) => { touch(0, x, y); touch(2, x, y) },
  save: () => { const length = wasm.save(), at = wasm.saved(); return new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, at, length)) },
  cell: () => ({ width: cw, height: ch, cols, rows }),
}
}
