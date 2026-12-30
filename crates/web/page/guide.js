/* The guide. Names, texts and keys of the controls come from the program, see guide.rs */
{
const $ = id => document.getElementById(id), canvas = $('screen'), mark = $('mark')
const html = s => s.replace(/[&<>]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[c])
const keys = s => html(s).replace(/`([^`]+)`/g, '<kbd>$1</kbd>')
let controls = {}, table = [], tab = 'tour', shown = '', target = null, still = 0

/* ---- Tour. A step is done when the program says so, not when a button is pressed */
const changed = name => (now, start) => now[name] != start[name]
const TOUR = [
  { title: 'Start the pattern', text: 'Press `Space`. The same key stops it. All keys go to the panel, as in a terminal.',
    at: ['run'], done: s => s.running == 'true' },
  { title: 'Open the filter', text: 'CUTOFF is selected. Turn it with `↑` and `↓`, hold Shift for steps of 10. Or drag the knob up and down. This is the sound of acid.',
    before: s => s.machine != 'Bassline' ? ['0', '1'] : ['1'], at: ['control', 1], done: (s, a) => Math.abs(s.cutoff - a.cutoff) > 7 },
  { title: 'Turn a second knob', text: '`[` and `]` turn RESO, no matter what is selected. On a German keyboard use `ö` and `ä`. High RESO makes it chirp.',
    at: ['control', 2], done: changed('reso') },
  { title: 'Jump to a section', text: 'Each section has a number on the panel. Press `2` for MODS, then use `←` and `→` to pick a knob.',
    at: ['section', 1], done: s => s.section == 2 },
  { title: 'Jump to any knob', text: 'Press `f`. Every control gets a letter. Type one and you are there.',
    done: (s, a, seen) => seen.has('Jump') && s.context != 'Jump' },
  { title: 'Bring the drums to the front', text: '`0` switches between the two machines. Both keep playing.',
    at: ['other'], done: s => s.machine == 'Drums' },
  { title: 'Set a drum', text: 'Click a dot in the grid. With the keys: `7` for the steps, arrows to move, `Enter` to set or clear.',
    before: s => s.machine != 'Drums' ? ['0'] : [], at: ['voice'], done: changed('drums') },
  { title: 'Mute a drum', text: '`F1` to `F8` mute single drums. If your F keys control the Mac, press `,` and then a letter: `a` is the bass drum. The same keys bring it back.',
    at: ['mute', 1], done: changed('muted') },
  { title: 'Play your own line', text: 'Back to the bassline with `0`, then `i` for write mode. The letters are a piano: `a` is C, `w` is C#, `s` is D and so on. While the pattern runs they are recorded in time. `v` accents the last note, `b` slides it.',
    at: ['note'], done: (s, a, seen) => seen.has('Piano') && s.bass != a.bass },
  { title: 'Lock a knob to a step', text: 'Stay in write mode and press `↑` or `↓`. The knob position now belongs to that step. While the pattern runs, this records the whole move. `Esc` leaves write mode.',
    before: s => s.context == 'Piano' ? [] : [...s.machine != 'Bassline' ? ['0'] : [], 'i'], at: ['step'], done: changed('locks') },
  { title: 'Undo, themes and help', text: '`z` takes anything back. `T` opens the themes. `?` shows the keys for where you are. That is all you need.',
    done: (s, a, seen) => seen.has('Themes') || seen.has('Help') },
]
let step = 0, start = null, seen = new Set(), finished = false

const showTour = () => {
  const t = TOUR[step], last = step == TOUR.length - 1
  start = null
  seen = new Set()
  finished = false
  target = t.at ?? null
  $('tour').innerHTML = `<ol class="steps" aria-hidden="true">${TOUR.map((_, i) => `<li class="${i <= step ? 'on' : ''}"></li>`).join('')}</ol>
<p class="dim">Step ${step + 1} of ${TOUR.length}</p><h2>${html(t.title)}</h2><p>${keys(t.text)}</p><p class="done" role="status" id="done"></p>
<div class="row">${step ? '<button id="back">Back</button>' : ''}<button class="go" id="next">${last ? 'Explore the panel' : 'Next'}</button></div>`
  $('next').onclick = () => last ? open('point') : go(1)
  if (step) $('back').onclick = () => go(-1)
}
const go = by => {
  step += by
  // Puts the program where the text expects it, also if a step was skipped
  const s = state()
  if (TOUR[step].before) {
    if (['Piano', 'Pads', 'Help', 'Themes', 'Jump', 'Mute'].includes(s.context) && !(step == 9 && s.context == 'Piano')) panel.press(13)
    for (const k of TOUR[step].before(state())) panel.press(k)
  }
  showTour()
  canvas.focus({ preventScroll: true })
}
const watch = () => {
  const now = state()
  start ??= now
  seen.add(now.context)
  if (finished || !TOUR[step].done(now, start, seen)) return
  finished = true
  $('done').innerHTML = 'Got it. <kbd>PgDn</kbd> goes on.'
}

/* ---- What is this? */
const ABOUT = {
  run: ['Run and stop', 'Starts and stops both machines.', [['Space', 'run, stop']]],
  write: ['Write mode', 'The letter keys become a piano. Notes go into the pattern.', 'Piano'],
  step: ['Steps', 'A pattern has up to 16 steps. The curve shows the pitch, below are note, accent, slide and locks. Click a step to edit it.', 'BassSteps'],
  accent: ['Accents', 'An accented step is louder and opens the filter more. Several in a row climb.', 'BassSteps'],
  slide: ['Slides', 'A slid step glides into the next one without a new attack.', 'BassSteps'],
  note: ['Keyboard', 'Sets the pitch of the selected step. The lamps show the note that sounds. The numbers below the keys pick a pattern.', 'Piano'],
  gate: ['Note, tie, rest', 'A note starts, a tie holds the one before, a rest is silent.', 'BassSteps'],
  octave: ['Octave', 'Moves the note one octave down or up.', 'BassSteps'],
  voice: ['Drum steps', 'One row for each drum, one column for each step. Row AC accents everything on that step. Click a dot to set or clear it.', 'DrumSteps'],
  mute: ['Mute a drum', 'Click the lamp next to a name to silence that drum, and again to bring it back. In the small view of the drums, click the name.', 'Live'],
  accents: ['ACCENT', 'Click it to accent all notes at once. The knob ACCENT sets how hard they hit.', [['A', 'accent all notes']]],
  timing: ['Length and triplets', 'Patterns can be shorter than 16 steps. Triplets put three steps on a beat instead of four.', [['( )', 'last step'], ['%', 'triplets'], ['R', 'start both machines over at the next bar']]],
  pattern: ['Patterns', 'Eight for each machine. While running, the new one starts when the current one ends.', 'Patterns'],
  track: ['Track', 'A chain of patterns. Turn MODE to TRACK to play it.', 'Track'],
  other: ['The other machine', 'Click it to bring it to the front.', [['0', 'other machine'], ['M', 'mute other machine']]],
  queue: ['Pattern of the other machine', 'Changes it without leaving the machine you are on.', [['< >', 'pattern of other machine']]],
}
const SECTIONS = { STEPS: 'step', PATTERN: 'pattern', TRACK: 'track' }
const list = rows => `<dl>${rows.map(([k, does]) => `<dt><kbd>${html(k)}</kbd></dt><dd>${html(does)}</dd>`).join('')}</dl>`
const keysOf = place => Array.isArray(place) ? place : table.filter(k => k[0] == place).map(k => k.slice(1))

const explain = (kind, n) => {
  if (kind == 'section') {
    const digit = n + 1, own = Object.values(controls).filter(c => c.machine == state().machine && c.section.startsWith(digit))
    if (!own.length) kind = ['step', 'pattern', 'track'][n - 6]
    else return `<h2>${html(own[0].section.slice(2))}</h2><p>Press <kbd>${digit}</kbd> to get here.</p><dl>${own.map(c => `<dt><b>${html(c.name)}</b></dt><dd>${html(c.text)}</dd>`).join('')}</dl>`
  }
  if (kind == 'step' && state().machine == 'Drums') kind = 'voice'
  if (kind == 'control') {
    const c = controls[n], sw = !/ to /.test(c.values)
    return `<h2>${html(c.name)}</h2><p>${html(c.text)}.</p><p class="dim">${sw ? 'Positions: ' + html(c.values.replaceAll(' ', ', ')) : 'Goes from ' + html(c.values)}</p>
<h3>Keys</h3>${list([[c.section[0], 'go to ' + c.section.slice(2)], ...sw && /DIST|OUT/.test(c.section) ? [['Enter', 'next position'], ...keysOf('Knobs')] : keysOf(sw ? 'Switches' : 'Knobs')])}
<h3>Mouse</h3><p>${sw ? 'Click a position, or use the wheel.' : 'Drag up and down, or use the wheel. The right button pins it, so <kbd>[</kbd> and <kbd>]</kbd> turn it from anywhere.'}</p>`
  }
  const a = ABOUT[kind]
  return a && `<h2>${a[0]}</h2><p>${a[1]}</p><h3>Keys</h3>${list(keysOf(a[2]))}`
}
const showPoint = (kind, n) => {
  const text = kind && explain(kind, n)
  $('point').innerHTML = text || `<h2>Point at anything</h2><p>Move the mouse over the panel, or tap it. You get the name, what it does and its keys.</p><p class="dim">This is the real program, so everything you click also works.</p>`
}
const lookup = e => {
  if (tab != 'point') return
  const r = canvas.getBoundingClientRect(), { cols, rows } = panel.cell()
  const x = (e.clientX - r.left) / r.width * cols, y = (e.clientY - r.top) / r.height * rows
  const hit = spots().findLast(s => x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h)
  if (!hit || !explain(hit.kind, hit.n)) return
  const id = hit.kind + hit.n
  // A whole row of steps is one thing, a knob is its own
  target = ['control', 'section'].includes(hit.kind) ? [hit.kind, hit.n, hit.y, hit.x] : hit.kind == 'pattern' ? [hit.kind, null, hit.y] : [hit.kind]
  if (id != shown) showPoint(hit.kind, hit.n)
  shown = id
}

/* ---- All keys */
const PLACES = {
  Everywhere: 'Everywhere', Live: 'While playing live', Knobs: 'On a knob', Switches: 'On a switch', BassSteps: 'Steps of the bassline',
  DrumSteps: 'Steps of the drums', Patterns: 'Patterns', Track: 'Track', Piano: 'Write mode, bassline', Pads: 'Write mode, drums',
  Mute: 'After the comma', Jump: 'After f', Themes: 'In the themes',
}
const showKeys = () => {
  const words = $('find').value.toLowerCase().split(/\s+/).filter(Boolean)
  const fits = k => words.every(w => `${k[1]} ${k[2]} ${PLACES[k[0]]}`.toLowerCase().includes(w))
  const parts = Object.entries(PLACES).map(([place, title]) => [title, table.filter(k => k[0] == place && fits(k)).map(k => k.slice(1))])
  $('list').innerHTML = parts.filter(p => p[1].length).map(([title, rows]) => `<h3>${title}</h3>${list(rows)}`).join('') || '<p style="margin-top:16px">No key for that.</p>'
}
$('find').oninput = showKeys

/* Keys of the guide itself, which the program does not use */
const turn = by => {
  if (tab != 'tour') return open('tour')
  if (TOUR[step + by]) go(by)
  else if (by > 0) open('point')
}
$('prev').onclick = () => turn(-1)
$('skip').onclick = () => turn(1)
document.addEventListener('keydown', e => {
  const by = { PageUp: -1, PageDown: 1 }[e.key]
  if (!by) return
  e.preventDefault()
  turn(by)
})

/* ---- Frame */
const state = () => Object.fromEntries(panel.tell(2))
const spots = () => panel.tell(1).map(([kind, n, x, y, w, h]) => ({ kind, n: +n, x: +x, y: +y, w: +w, h: +h }))
const place = () => {
  let all = target ? spots().filter(s => s.kind == target[0] && (target[1] == null || s.n == target[1])) : []
  // MODS has three signs and the patterns are there twice, so only one of them is framed
  if (target && ['section', 'pattern'].includes(target[0])) {
    const y = target[2] ?? all[0]?.y, x = target[3]
    all = all.filter(s => s.y == y && (x == null || s.x == x))
  }
  const spot = tab == 'tour' && !finished && all.length > 0
  mark.hidden = !all.length
  mark.classList.toggle('spot', spot)
  if (!spot) $('zoom').style.transform = 'none'
  if (!all.length) return
  const { width, height } = panel.cell(), pad = 3
  const x = Math.min(...all.map(s => s.x)), y = Math.min(...all.map(s => s.y))
  const right = Math.max(...all.map(s => s.x + s.w)), bottom = Math.max(...all.map(s => s.y + s.h))
  mark.style.left = canvas.offsetLeft + x * width - pad + 'px'
  mark.style.top = canvas.offsetTop + y * height - pad + 'px'
  mark.style.width = (right - x) * width + pad * 2 + 'px'
  mark.style.height = (bottom - y) * height + pad * 2 + 'px'
  if (!spot) return
  // The camera goes closer to what the step is about, never past the edge of the panel
  const W = $('zoom').clientWidth, H = $('zoom').clientHeight, w = (right - x) * width, h = (bottom - y) * height
  const scale = Math.max(1, Math.min(W < 700 ? 2.2 : 1.6, W * .8 / w, H * .7 / h))
  const to = (from, size, room) => Math.min(0, Math.max(room - room * scale, room / 2 - (from + size / 2) * scale))
  $('zoom').style.transform = `translate(${to(canvas.offsetLeft + x * width, w, W)}px,${to(canvas.offsetTop + y * height, h, H)}px) scale(${scale})`
}
const open = name => {
  tab = name
  for (const t of ['tour', 'point', 'keys']) {
    $(t).hidden = t != name
    $('t-' + t).setAttribute('aria-selected', t == name)
  }
  target = null
  shown = ''
  if (name == 'tour') showTour()
  if (name == 'point') showPoint()
}
for (const t of ['tour', 'point', 'keys']) $('t-' + t).onclick = () => open(t)
canvas.addEventListener('pointermove', lookup)
canvas.addEventListener('pointerdown', lookup)
$('version').textContent = VERSION
$('play').onclick = () => panel.press(' ')

const panel = Panel({ canvas, onframe: () => {
  const label = panel.running() ? 'stop' : 'run'
  if ($('run').textContent != label) $('run').textContent = label
  // A few times a second is enough
  if (still++ % 4) return
  if (tab == 'tour') watch()
  place()
} })
panel.ready.then(() => {
  for (const [what, ...f] of panel.tell(0)) {
    if (what == 'key') table.push(f)
    else controls[f[0]] ??= { machine: f[1], section: f[2], name: f[3], text: f[4], values: f[5] }
  }
  showKeys()
  open(location.hash == '#keys' ? 'keys' : location.hash == '#point' ? 'point' : 'tour')
}).catch(e => {
  canvas.hidden = true
  $('problem').hidden = false
  $('problem').textContent = 'The program could not start in this browser: ' + e.message
})
}
