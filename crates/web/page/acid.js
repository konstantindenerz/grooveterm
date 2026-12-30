/* The acid tutorial. The sound is the real program, steered through its session. Texts: acid-text.js */
{
const $ = id => document.getElementById(id)
const html = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
const clamp = (v, a, b) => Math.max(a, Math.min(b, v))
const page = COPY.page

/* ---- The track. Notes in semitones above its root */
const line = text => text.split(' ').map(w => ({
  note: w == '-' ? null : parseInt(w) + (w.includes('^') ? 12 : 0), accent: w.includes('a'), slide: w.includes('s') }))
/* The finished track of the first page: how it builds up, bar by bar */
const FINAL = '0a 0 0^ 0 3s 0 0^a 0 0 0^s 0a 3 0 0^a 0s 0^'
const ENTER = { Kick: 4, Hats: 8, Clap: 16, Snare: 16 }, BARS = 40
const HELD = '0 ~ ~ ~ ~ ~ - - 0 ~ ~ ~ ~ ~ - -'
const LINE = line('0 0 0^ 0 3 0 0^ 0 0 0^ 0 3 0 0^ 0 0^')
// Everything sounds in E flat minor
const ROOT = 3, raised = notes => notes.replace(/\d+/g, n => +n + ROOT)
const DRUMS = {
  Kick: { BD: 'x...x...x...x...' }, Hats: { CH: 'xx.xxx.xxx.xxx.x', OH: '..x...x...x...x.' },
  Clap: { CP: '....x.......x...' }, Snare: { SD: '.......x.x.....x' } }
const ROWS = [['Kick', 'BD'], ['Snare', 'SD'], ['Clap', 'CP'], ['Hats', 'OH'], ['Hats', 'CH']]
const BASE = { tempo: 136, shuffle: 0, tune: 0, waveform: 0, cutoff: 99, reso: 0, envelope: 0, decay: 90, accent: 80, soft_attack: 0,
  normal_decay: 50, accent_decay: 42, tracking: 0, drive: 50, slide: 10, volume: 70, bd_tune: 36, bd_decay: 24, hi_hat: 52, snare: 56,
  drum_volume: 72, muffler: 0, distortion: 1, dist_drive: 22, dist_tone: 72, dist_level: 58 }
const PEDAL = 3
const mine = { steps: LINE.map(s => ({ ...s })), drums: {}, waveform: 0 }

/* What each chapter starts from, shows, and waits for */
const KNOB = { cutoff: 'CUTOFF', reso: 'RESO', envelope: 'ENVELOPE', normal_decay: 'NORM DEC', drive: 'DRIVE' }
const CHAPTERS = {
  note: { view: 'wave', held: true, knobs: [], set: { decay: 99 }, done: () => mine.waveform != start.waveform },
  cutoff: { view: 'tones', knobs: ['cutoff'], set: { decay: 99 }, filter: true,
    done: s => (s.low ||= knobs.cutoff < 12) && knobs.cutoff > 30 },
  reso: { view: 'tones', knobs: ['reso', 'cutoff'], set: { decay: 99, cutoff: 38 }, filter: true,
    done: s => { if (knobs.reso < 88) s.from = null; else s.from ??= knobs.cutoff; return s.from != null && Math.abs(knobs.cutoff - s.from) > 9 } },
  envelope: { view: 'tones', knobs: ['envelope', 'normal_decay'], set: { cutoff: 24, reso: 92 }, filter: true,
    done: s => knobs.envelope > 45 && Math.abs(knobs.normal_decay - start.normal_decay) > 14 },
  pattern: { view: 'steps', knobs: [], set: { cutoff: 24, reso: 93, envelope: 72, normal_decay: 46 }, done: s => s.accents && s.slides },
  drive: { view: 'wave', knobs: ['drive'], set: { cutoff: 34, reso: 88, envelope: 62, normal_decay: 50 }, done: () => knobs.drive > 72 && knobs.muffler == PEDAL },
  drums: { view: 'drums', knobs: [], drums: true, set: { cutoff: 24, reso: 93, envelope: 66, normal_decay: 46, drive: 58, muffler: PEDAL },
    done: () => Object.keys(DRUMS).every(d => mine.drums[d]) },
  ride: { view: 'tones', knobs: ['cutoff', 'reso'], drums: true, set: { cutoff: 16, reso: 86, envelope: 66, normal_decay: 48, drive: 58, muffler: PEDAL }, filter: true, drops: true,
    done: s => (s.top ||= knobs.cutoff > 62) && knobs.cutoff < 34 },
}
const order = COPY.chapters.map(c => c.id), kept = {}, been = new Set()

let sound, wasm, stage, spectrum, wave, at = -1, knobs = { ...BASE }, start = {}, seen = {}, active = 0, before = false, touched = false, finished = false
let dirty = false, now = { step: 0, drum: 0, running: false }, struck = 0, bar = 0
const chapter = () => CHAPTERS[order[at]]

/* ---- Session */
// High DRIVE is also much louder. Here that is taken back, so only the colour changes
const even = v => ({ ...v, volume: Math.round(v.volume * 10 ** (-Math.max(0, v.drive - 50) * .0066)) })
// Either machine can be switched off to hear the other alone, wherever both play
const heard = { bass: true, drums: true }
const alone = v => at >= 0 && !chapter().drums ? v : { ...v, ...!heard.bass && { volume: 0 }, ...!heard.drums && { drum_volume: 0 } }
const parts = `<div class="pair" role="group" aria-label="What you hear"><button data-part="bass">Bassline</button><button data-part="drums">Drums</button></div>`
const showParts = () => { for (const b of document.querySelectorAll('[data-part]')) b.setAttribute('aria-pressed', heard[b.dataset.part]) }
const write = (values, notes, rows) => `curves = 2
[knobs]
${Object.entries(alone(even(values))).map(([n, v]) => `${n} = ${v}`).join('\n')}
[bassline]
pattern = 1
patterns = ["${raised(notes)}"]
[drums]
pattern = 1
patterns = [{${rows.map(([n, r]) => `${n} = "${r}"`).join(', ')}}]
`
const rowsOf = names => names.flatMap(d => Object.entries(DRUMS[d]))
const demo = bar => {
  // Opens for a long time, falls back while the kick is away, and comes back wide open
  const b = bar % BARS, up = b < 24 ? b / 24 * .8 : b < 28 ? .8 - (b - 24) / 4 * .5 : .75 + (b - 28) / 12 * .25
  // Without the kick just before the end, so its return is felt
  const drums = Object.keys(DRUMS).filter(d => b >= ENTER[d] && !(d == 'Kick' && b >= 24 && b < 28))
  return write({ ...BASE, ...CHAPTERS.ride.set, reso: 88, volume: 82, drum_volume: 62, cutoff: Math.round(4 + 44 * up), drive: Math.round(52 + 14 * up) }, FINAL, rowsOf(drums))
}
const session = () => {
  const c = chapter(), k = before ? { ...knobs, ...start.knobs } : knobs
  const steps = before && order[at] == 'pattern' ? LINE : mine.steps
  const word = s => s.note == null ? '-' : (s.note > 12 || s.note == 12 ? s.note - 12 + '^' : s.note) + (s.accent ? 'a' : '') + (s.slide ? 's' : '')
  const drums = before && order[at] == 'drums' ? {} : mine.drums
  const rows = c.drums ? rowsOf(Object.keys(DRUMS).filter(d => drums[d])) : []
  return write({ ...k, waveform: before && !at ? start.waveform : mine.waveform }, c.held ? HELD : steps.map(word).join(' '), rows)
}
const running = () => wasm.is_running()
const play = on => { sound.wake(); if (on != running()) wasm.key(32); sound.feed() }

/* ---- Card */
const TURN = 270, arc = (from, to) => {
  const p = d => { const a = (d - 225) * Math.PI / 180; return [50 + 42 * Math.cos(a), 50 + 42 * Math.sin(a)].map(v => v.toFixed(2)).join(' ') }
  return to - from < .5 ? '' : `M${p(from)}A42 42 0 ${to - from > 180 ? 1 : 0} 1 ${p(to)}`
}
const showKnobs = () => chapter().knobs.forEach((k, i) => {
  const box = $('k-' + k), v = before ? start.knobs[k] : knobs[k], turn = v / 99 * TURN
  box.classList.toggle('active', i == active)
  box.setAttribute('aria-valuenow', v)
  box.querySelector('.value').textContent = v
  box.querySelector('.arc').setAttribute('d', arc(0, turn))
  box.querySelector('.hand').setAttribute('transform', `rotate(${turn - 135} 50 50)`)
})
const turnTo = (k, v) => {
  before = false
  touched = true
  knobs[k] = clamp(Math.round(v), 0, 99)
  dirty = true
  refresh()
}
const pick = i => { active = i; showKnobs() }
const refresh = () => {
  showKnobs()
  $('compare').hidden = !touched
  $('compare').textContent = before ? page.mine : page.start_sound
  $('compare').setAttribute('aria-pressed', before)
  showParts()
  $('pedal')?.setAttribute('aria-pressed', (before ? start.knobs : knobs).muffler == PEDAL)
  for (const b of document.querySelectorAll('[data-wave]')) b.setAttribute('aria-pressed', b.dataset.wave == (before ? start.waveform : mine.waveform))
  for (const b of document.querySelectorAll('[data-drum]')) b.setAttribute('aria-pressed', !!mine.drums[b.dataset.drum] && !before)
  for (const b of document.querySelectorAll('[data-mark]')) b.setAttribute('aria-pressed', !before && mine.steps[b.dataset.i][b.dataset.mark])
}
const edit = change => { before = false; touched = true; change(); dirty = true; refresh() }

const controls = c => ({
  note: `<div class="pair" role="group" aria-label="Wave"><button data-wave="0">Saw</button><button data-wave="1">Square</button></div>`,
  drums: `<div class="pair" role="group" aria-label="Drums">${Object.keys(DRUMS).map(d => `<button data-drum="${d}">${d}</button>`).join('')}</div>`,
  drive: `<div class="pair"><button id="pedal">Pedal</button></div>`,
  pattern: `<div class="steps">${[['accent', 'Accent'], ['slide', 'Slide']].map(([m, t]) => `<p>${t}</p>${mine.steps.map((_, i) =>
    `<button data-mark="${m}" data-i="${i}" aria-label="${t} on step ${i + 1}"></button>`).join('')}`).join('')}</div>`,
  ride: `<div class="pair" role="group" aria-label="Drums">${Object.keys(DRUMS).map(d => `<button data-drum="${d}">${d}</button>`).join('')}</div><div class="bars" id="bars" aria-hidden="true">${'<i></i>'.repeat(8)}</div>`,
})[order[at]] ?? ''

const show = to => {
  if (at >= 0) kept[order[at]] = knobs
  at = clamp(to, 0, order.length - 1)
  const c = chapter(), t = COPY.chapters[at], last = at == order.length - 1
  been.add(at)
  start = { knobs: { ...BASE, ...c.set }, waveform: mine.waveform, ...BASE.normal_decay && { normal_decay: (c.set.normal_decay ?? BASE.normal_decay) } }
  knobs = kept[order[at]] ?? { ...start.knobs }
  seen = {}
  row.fill(0)
  // Whoever jumped here still gets the whole track
  if (order[at] == 'ride' && !Object.values(mine.drums).some(Boolean)) for (const d in DRUMS) mine.drums[d] = true
  active = 0
  before = touched = finished = false
  bar = 0
  $('card').innerHTML = `<h2 tabindex="-1">${html(t.title)}</h2><p>${html(t.lead)}</p><p class="task">${html(t.task)}</p>
${controls(c)}${c.drums ? `<p class="part">Hear one alone</p>${parts}` : ''}${c.knobs.length ? `<div class="knobs">${c.knobs.map(k => `<div class="knob" id="k-${k}" role="slider" tabindex="0" aria-label="${KNOB[k]}" aria-valuemin="0" aria-valuemax="99">
<svg viewBox="0 0 100 92" aria-hidden="true"><path class="track" d="${arc(0, TURN)}"/><path class="arc"/><circle class="cap" cx="50" cy="50" r="31"/><path class="hand" d="M50 36V23"/></svg>
<div class="name">${KNOB[k]}</div><div class="value"></div></div>`).join('')}</div>` : ''}
<p class="done" id="done" role="status"></p>
<p><button id="compare" hidden></button></p>
<div class="nav">${at ? `<button id="back">${html(page.back)}</button>` : ''}${last ? '' : `<button id="next" class="go">${html(page.next)}</button>`}</div>
<div id="end" hidden><h2>${html(page.end_title)}</h2><p>${html(page.end_text)}</p><p><a href="./">${html(page.link_panel)}</a> &nbsp; <a href="https://github.com/konstantindenerz/grooveterm">${html(page.link_terminal)}</a></p></div>
<details><summary>${html(page.more)}</summary>${t.more.map(m => `<h3>${html(m.q)}</h3><p>${html(m.a)}</p>`).join('')}</details>
<details><summary>${html(page.glossary_title)}</summary><dl>${COPY.glossary.map(g => `<dt>${html(g.term)}</dt><dd>${html(g.text)}</dd>`).join('')}</dl></details>`
  $('card').scrollTop = 0
  $('look').textContent = t.look
  $('chapters').innerHTML = COPY.chapters.map((x, i) => `<li><button data-go="${i}" class="${been.has(i) ? 'been' : ''}" aria-label="${i + 1}: ${html(x.title)}" title="${html(x.title)}" ${i == at ? 'aria-current="step"' : ''}>${i + 1}</button></li>`).join('')
  c.knobs.forEach((k, i) => bindKnob($('k-' + k), k, i))
  stage.clear(c.view == 'wave' ? .5 : 0)
  stage.camera({ tones: { turn: -.42, tilt: .5, far: 11, y: .8 }, wave: { turn: -.5, tilt: .42, far: 10.4, y: -.1 }, steps: { turn: -.3, tilt: .62, far: 9.4, y: .3 }, drums: { turn: -.3, tilt: .8, far: 9.6, y: 0 } }[c.view])
  dirty = true
  refresh()
}

const bindKnob = (box, k, i) => {
  let from = null
  box.onfocus = () => pick(i)
  box.onpointerdown = e => { from = [e.clientX, e.clientY, knobs[k]]; box.setPointerCapture(e.pointerId); pick(i) }
  box.onpointermove = e => { if (from) turnTo(k, from[2] + (from[1] - e.clientY + (e.clientX - from[0]) * .6) * .55) }
  box.onpointerup = box.onpointercancel = () => { from = null }
  box.addEventListener('wheel', e => { e.preventDefault(); pick(i); turnTo(k, knobs[k] - Math.sign(e.deltaY) * 2) }, { passive: false })
}
document.addEventListener('click', e => {
  const b = e.target.closest('button'), d = b?.dataset
  if (!b) return
  if (b.id == 'go') return begin()
  if (b.id == 'listen') return listen()
  if (d.go) show(+d.go)
  else if (b.id == 'compare') { before = !before; dirty = true; refresh() }
  else if (d.part) { heard[d.part] = !heard[d.part]; dirty = true; showParts() }
  else if (b.id == 'pedal') edit(() => { knobs.muffler = knobs.muffler == PEDAL ? 0 : PEDAL })
  else if (d.wave) edit(() => { mine.waveform = +d.wave })
  else if (d.drum) edit(() => { mine.drums[d.drum] = !mine.drums[d.drum] })
  else if (d.mark) edit(() => { const s = mine.steps[d.i]; s[d.mark] = !s[d.mark]; if (s[d.mark]) seen[d.mark + 's'] = true })
  else if (b.id == 'back') show(at - 1)
  else if (b.id == 'next') show(at + 1)
  else if (b.id == 'play') play(!running())
})
document.addEventListener('keydown', e => {
  if (at < 0 && e.key == ' ' && !e.target.closest?.('button,a')) { e.preventDefault(); listen() }
  if (at < 0 || e.metaKey || e.ctrlKey || e.altKey) return
  const onButton = e.target.closest?.('button,a,summary'), list = chapter().knobs
  const by = { ArrowUp: 1, ArrowDown: -1 }[e.key], side = { ArrowRight: 1, ArrowLeft: -1 }[e.key], go = { PageDown: 1, PageUp: -1 }[e.key]
  if (e.key == ' ' && !onButton) play(!running())
  else if (go) show(at + go)
  else if (by && list.length) turnTo(list[active], knobs[list[active]] + by * (e.shiftKey ? 10 : 2))
  else if (side && list.length > 1) { pick((active + side + list.length) % list.length); $('k-' + list[active]).focus() }
  else return
  e.preventDefault()
})

/* ---- Pictures */
const LOW = 45, HIGH = 11000, OCT = Math.log2(HIGH / LOW), W = 7.6, D = 6.5
const row = new Float32Array(160), last = new Float32Array(160), bins = new Float32Array(1024), samples = new Float32Array(4096)
const tones = () => {
  spectrum.getFloatFrequencyData(bins)
  const width = sound.rate() / 2048
  for (let i = 0; i < 160; i++) {
    const f = LOW * 2 ** (i / 159 * OCT), a = f / width, b = a * 2 ** (OCT / 159)
    let db = bins[a | 0] + (bins[(a | 0) + 1] - bins[a | 0]) * (a % 1)
    for (let j = Math.ceil(a); j < b; j++) db = Math.max(db, bins[j])
    // Quiet high tones are lifted, as the ear does it
    const h = clamp((db + 78 + 3 * Math.log2(f / 200)) / 62, 0, 1) || 0 // no number at all in complete silence
    row[i] = Math.max(h * h * (3 - 2 * h), row[i] * .8)
  }
}
let peak = .1
const ribbon = () => {
  wave.getFloatTimeDomainData(samples)
  // Two waves of the note that plays, so high and low ones look alike
  const note = chapter().held ? 0 : mine.steps[now.step]?.note ?? 0
  const period = sound.rate() / (65.4 * 2 ** (note / 12)), span = period * 2.1, step = span / 160
  // The start that fits the row before best, so the wave stands still
  let best = 0, least = Infinity
  for (let o = 0; o < Math.min(period * 1.05, 4096 - span - 2); o += 3) {
    let off = 0
    for (let i = 0; i < 160; i += 4) off += Math.abs(samples[o + i * step | 0] - last[i])
    if (off < least) { least = off; best = o }
  }
  let top = 0
  for (let i = 0; i < 160; i++) { last[i] = samples[best + i * step | 0]; top = Math.max(top, Math.abs(last[i])) }
  peak = Math.max(.02, top, peak * .96)
  if (top < .03) return row.fill(.5)
  for (let i = 0; i < 160; i++) row[i] = .5 + .46 * last[i] / peak
}
const RED = [.74, .09, .18, 0], DIM = [.2, .12, .14, 0], COLD = [.45, .5, .6, 0]
const height = s => s.note == null ? .06 : .28 + s.note / 22 * 1.9
const blocks = () => {
  const w = W / 16, steps = before ? LINE : mine.steps
  steps.forEach((s, i) => {
    const x = (i + .5) * w - W / 2, on = now.running && now.step == i, next = steps[(i + 1) % 16]
    const h = height(s), to = s.slide && next.note != null && i < 15 ? height(next) : h
    stage.box(x, 0, s.slide ? w : w * .8, 1.1, -.9, h - .9 + (on ? .1 : 0), s.accent ? [1, .3, .26, on ? 1 : .55] : [...(on ? [.95, .55, .45] : [.42, .3, .33]), on ? .5 : 0], to - .9 + (on ? .1 : 0))
    stage.box(x, 1.2, w * .8, .3, -.95, -.9, [...(i % 4 ? DIM : COLD).slice(0, 3), on ? 1 : 0])
  })
}
const grid = () => {
  const w = W / 16
  ROWS.forEach(([group, voice], r) => {
    const hits = DRUMS[group][voice], active = mine.drums[group] && !before
    for (let i = 0; i < 16; i++) {
      const hit = hits[i] == 'x', on = now.running && now.drum == i, x = (i + .5) * w - W / 2, z = 2 - r
      const ink = hit && active ? on ? [1, .6, .5, .6] : RED : i % 4 ? DIM : [.3, .19, .21, 0]
      stage.box(x, z, w * .8, .76, -.6, hit ? active ? on ? .55 : .1 : -.38 : -.52, ink)
    }
  })
}
/* The face on the first picture, made of cubes */
const FACE = ['......########......', '....############....', '...##############...', '..################..', '.##..########..####.', '.###...####...#####.',
  '#####...##...#######', '######..##..########', '####################', '.##.############.##.', '.##..............##.', '..##..#..##..#..##..', '...##...####...##...', '....############....', '......########......']
FACE[4] = '.###..########..###.'; FACE[5] = '.####...####...####.'; FACE[6] = '######...##...######'; FACE[7] = '#######..##..#######'
const face = time => FACE.forEach((r, y) => [...r].forEach((c, x) => {
  const inside = x > r.indexOf('#') && x < r.lastIndexOf('#')
  if (c != '#' && !inside) return
  // While the track plays, each column stands for a range of tones, from low to high
  const lift = playing ? row[x * 7] * .9 : stage.calm ? 0 : Math.sin(time * 1.6 + x * .35 + y * .2) * .09
  stage.box((x - 9.5) * .27, (y - 7) * .36, .25, .34, -.5, c == '#' ? .12 + lift : -.38, c == '#' ? [.86, .11, .2, 0] : [.13, .05, .07, 0])
}))

/* A simple curve of the filter on the front edge. It follows each note, as the filter does */
const pen = $('lines').getContext('2d')
const mark = (n, text, x, y, z, hot, shift = 0) => {
  const m = $('m' + n), p = stage.project(x, y, z), wide = $('stage').clientWidth
  m.textContent = text
  m.className = hot ? 'hot' : ''
  m.style.transform = `translate(${clamp(p[0] - m.offsetWidth * shift, 6, wide - m.offsetWidth - 6)}px,${p[1]}px)`
}
const curve = k => {
  const c = $('lines'), d = Math.min(2, devicePixelRatio || 1), w = c.clientWidth, h = c.clientHeight
  if (c.width != Math.round(w * d) || c.height != Math.round(h * d)) { c.width = Math.round(w * d); c.height = Math.round(h * d) }
  pen.setTransform(d, 0, 0, d, 0, 0)
  pen.clearRect(0, 0, w, h)
  for (let i = 0; i < 4; i++) $('m' + i).textContent = ''
  if (at < 0) return
  const view = chapter().view
  if (view == 'tones') {
    const oct = k.envelope / 99 * 5.5, since = (performance.now() - struck) / 1000
    const open = now.running && !chapter().held ? Math.exp(-since / (.015 * 200 ** (k.normal_decay / 99))) : chapter().held ? 0 : 0
    const edge = clamp(6.64 + 5.6 * k.cutoff / 99 + oct * (open - .294) - Math.log2(LOW), -.5, OCT), q = 1.25 - k.reso / 99 * 1.08
    const y = o => { const f = 2 ** (o - edge); return clamp(1.75 - .42 * Math.log2(Math.hypot(1 - f * f, f * q)), 0, 3.3) }
    pen.beginPath()
    for (let i = 0; i <= 160; i++) {
      const o = i / 160 * OCT, p = stage.project((i / 160 - .5) * W, y(o), D / 2 + .05)
      i ? pen.lineTo(p[0], p[1]) : pen.moveTo(p[0], p[1])
    }
    pen.lineWidth = 3
    pen.strokeStyle = '#fff'
    pen.lineJoin = 'round'
    pen.stroke()
    const x = (clamp(edge / OCT, 0, 1) - .5) * W, top = stage.project(x, y(clamp(edge, 0, OCT)), D / 2 + .05)
    pen.fillStyle = '#d2203a'
    pen.beginPath()
    pen.arc(top[0], top[1], 7, 0, 7)
    pen.fill()
    pen.lineWidth = 2
    pen.stroke()
    mark(0, 'low tones', -W / 2, -.18, D / 2 + .3)
    mark(1, 'high tones', W / 2, -.18, D / 2 + .3, false, 1)
    mark(2, 'filter', x, y(clamp(edge, 0, OCT)) + .55, D / 2 + .05, true, .5)
    mark(3, 'a moment ago', -W / 2 - .15, 1.6, -D / 2, false, 1)
  } else if (view == 'wave') {
    mark(0, 'now', -W / 2, -1.4, D / 2, true)
    mark(3, 'a moment ago', -W / 2 - .15, .2, -D / 2, false, 1)
  } else if (view == 'steps') {
    mark(0, 'step 1', -W / 2, -1.1, 1.5)
    mark(1, 'step 16', W / 2, -1.1, 1.5, false, 1)
  } else {
    ;[['Kick', 2], ['Snare', 1], ['Clap', 0], ['Hats', -1.5]].forEach(([t, z], i) => mark(i, t, -W / 2 - .12, -.35, z, mine.drums[t], 1))
  }
}

const watch = time => {
  wasm.draw(80, 24, time, sound.heard())
  const s = Object.fromEntries(sound.tell(2)), step = s.step === '' ? -1 : +s.step
  now.running = s.running == 'true'
  if (step != now.step) {
    if (step == 0) bar = (bar + 1) % 8
    // A slide does not strike the filter again
    if (!chapter().held && step >= 0 && mine.steps[step].note != null && !mine.steps[(step + 15) % 16].slide) struck = performance.now()
    now.step = step
    for (const b of document.querySelectorAll('[data-mark]')) b.classList.toggle('now', +b.dataset.i == step)
    if ($('bars')) [...$('bars').children].forEach((b, i) => b.classList.toggle('on', now.running && i <= bar))
  }
  now.drum = s.drum_step === '' ? -1 : +s.drum_step
  const label = now.running ? 'stop' : 'run'
  if ($('run').textContent != label) $('run').textContent = label
  if (finished || !chapter().done(seen)) return
  finished = true
  $('done').textContent = COPY.chapters[at].done
  if (at == order.length - 1) $('end').hidden = false
}
let shown = 0, failed = false, playing = false, began = 0, sent = ''
const frame = time => {
  requestAnimationFrame(frame)
  if (time - shown < 15) return
  const tick = time - shown > 30 || (frame.odd = !frame.odd)
  shown = time
  if (at < 0) {
    if (playing) {
      wasm.draw(80, 24, time, sound.heard())
      const text = demo((performance.now() - began) / 60000 * BASE.tempo / 4)
      if (text != sent) { sent = text; sound.load(text) }
      tones()
    }
    face(time / 1000)
    stage.draw({ kind: 'blocks', drops: true, time: time / 1000 })
    return
  }
  if (dirty) { dirty = false; if (!sound.load(session())) console.error('session refused', session()) }
  if (tick) watch(time)
  const c = chapter()
  if (c.view == 'tones' || c.view == 'wave') {
    if (tick && now.running) { c.view == 'tones' ? tones() : ribbon(); stage.push(row, c.view == 'tones') }
    stage.draw({ kind: 'surface', mid: c.view == 'wave' ? .5 : 0, drops: c.drops, time: time / 1000, heat: c.drops ? knobs.cutoff / 99 : 0 })
  } else {
    c.view == 'steps' ? blocks() : grid()
    stage.draw({ kind: 'blocks' })
  }
  curve(before ? start.knobs : knobs)
}

/* ---- Start */
const problem = e => { $('card').insertAdjacentHTML('beforeend', `<p id="problem">This page could not start in your browser: ${html(e.message)}</p>`) }
const ready = async () => {
  if (wasm) return
  sound = Sound()
  wasm = await sound.begin()
  spectrum = sound.analyser(2048)
  wave = sound.analyser(4096)
}
let busy = false
const once = async work => {
  if (busy || failed) return
  busy = true
  try { await work() } catch (e) { failed = true; problem(e) }
  busy = false
}
const listen = () => once(async () => {
  await ready()
  playing = !playing
  if (playing) {
    began = performance.now()
    sound.load(sent = demo(0))
    row.fill(0)
  }
  play(playing)
  $('listen').textContent = playing ? page.listen_stop : page.listen
  $('parts').hidden = !playing
  showParts()
})
const begin = () => once(async () => {
  await ready()
  if (playing) play(false)
  playing = false
  document.body.classList.remove('intro')
  heard.bass = heard.drums = true
  $('play').hidden = $('chapters').hidden = false
  show(0)
  sound.load(session())
  dirty = false
  play(true)
  $('card').querySelector('h2').focus({ preventScroll: true })
})
$('version').textContent = VERSION
$('l-guide').textContent = page.link_guide
$('l-panel').textContent = page.link_panel
$('card').innerHTML = `<h1>${html(page.title)}</h1><p>${html(page.intro)}</p><p><button id="go" class="go">${html(page.start)}</button> <button id="listen">${html(page.listen)}</button></p>
<div id="parts" hidden>${parts}</div>
<p class="dim">${html(page.sound_hint)} ${html(page.speaker_hint)}</p><p class="dim">${html(page.inspiration)}</p><p class="dim small">${html(page.notice)}</p>`
try {
  stage = Stage($('stage'))
  stage.camera({ turn: -.35, tilt: 1.12, far: 9.3, y: 0 })
  requestAnimationFrame(frame)
} catch (e) { failed = true; problem(e) }
}
