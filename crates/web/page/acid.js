/* The acid tutorial: the real panel, a picture of the sound and one thing to do. Texts: acid-text.js */
{
const $ = id => document.getElementById(id), canvas = $('screen')
const html = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
const keys = s => html(s).replace(/`([^`]+)`/g, '<kbd>$1</kbd>')
const clamp = (v, a, b) => Math.max(a, Math.min(b, v))
const page = COPY.page

/* ---- The track. Notes in semitones above E flat */
const ROOT = 3, raised = notes => notes.replace(/\d+/g, n => +n + ROOT > 12 ? +n + ROOT - 12 + '^' : +n + ROOT)
/* The finished track of the first page: how it builds up, bar by bar */
const FINAL = '0a - 0 0^ 0s 3 0 0^a 0 - 0 0^s 0a 0 1 0^a'
const ENTER = { BD: 4, CH: 8, OH: 12, CP: 16, AC: 16, SD: 20 }, BARS = 40
// The roll before the kick is back
const ROLL = ['x...x...x...x...', 'x.x.x.x.x.x.x.x.', 'xxxxxxxxxxxxxxxx']
const HELD = '0 ~ ~ ~ ~ ~ - - 0 ~ ~ ~ ~ ~ - -', LINE = '0 0 0^ 0 3 0 0^ 0 0 0^ 0 3 0 0^ 0 0^'
/* The drums as they are filled in for those who ask */
const DRUMS = { BD: 'x...x...x...x...', OH: '..x...x...x...x.', CH: 'xx.xxx.xxx.xxx.x', CP: '....x.......x...', SD: '.......x.x.....x', AC: '..x...x...x...x.' }
const ROWS = ['BD', 'SD', 'CP', 'OH', 'CH'], VOICES = ['AC', 'BD', 'SD', 'LT', 'HT', 'CY', 'CP', 'OH', 'CH']
const BASE = { tempo: 136, shuffle: 0, tune: 0, waveform: 0, cutoff: 99, reso: 0, envelope: 0, decay: 90, accent: 90, soft_attack: 0,
  normal_decay: 50, accent_decay: 42, tracking: 0, drive: 50, slide: 10, volume: 70, bass_drum: 92, bd_tune: 37, bd_decay: 36, hi_hat: 48, snare: 66, cymbal_clap: 76, hat_decay: 44, snappy: 55, drum_accent: 45,
  drum_volume: 84, muffler: 0, distortion: 0, dist_drive: 42, dist_tone: 74, dist_level: 64 }

/* ---- Chapters: what each starts from, where on the panel its tasks are, and when they are done */
const PEDAL = 3
const hits = voice => (now.rows[voice]?.match(/x/g) ?? []).length
const missing = (voice, steps) => steps.filter(i => now.rows[voice]?.[i - 1] != 'x')
const knob = (...names) => names.map(n => ['control', index[n]])
const row16 = voice => [['voice', VOICES.indexOf(voice)]]
const count = what => now.notes.filter(n => n[what]).length
const others = () => now.notes.filter((n, i) => n.note != first.notes[i]?.note).length
const ACID = { cutoff: 24, reso: 93, envelope: 72, normal_decay: 46 }
const CHAPTERS = {
  note: { view: 'wave', held: true, set: { decay: 99 }, tasks: [
    { at: () => knob('WAVEFORM'), done: (s, m) => (m.square ||= s.waveform == 1) && s.waveform == 0 }] },
  cutoff: { view: 'tones', set: { decay: 99 }, tasks: [
    { at: () => knob('CUTOFF'), done: s => s.cutoff < 8 }, { at: () => knob('CUTOFF'), done: s => s.cutoff > 45 }] },
  reso: { view: 'tones', set: { decay: 99, cutoff: 38 }, tasks: [
    { at: () => knob('RESO'), done: s => s.reso >= 90 },
    { at: () => knob('CUTOFF'), done: (s, m) => Math.abs(s.cutoff - (m.from ??= s.cutoff)) > 9 }] },
  envelope: { view: 'tones', set: { cutoff: 24, reso: 92 }, tasks: [
    { at: () => knob('ENVELOPE'), done: s => s.envelope > 60 },
    { at: () => knob('NORM DEC'), done: (s, m) => (m.low ||= s.normal_decay < 36) & (m.high ||= s.normal_decay > 64) }] },
  pattern: { view: 'steps', set: ACID, tasks: [
    { at: () => [['accent']], low: true, done: () => count('accent') > 1 }, { at: () => [['slide']], low: true, done: () => count('slide') > 0 }] },
  drive: { view: 'wave', set: { cutoff: 34, reso: 88, envelope: 62, normal_decay: 50 }, tasks: [
    { at: () => knob('DRIVE'), done: s => s.drive > 75 }, { at: () => knob('DRIVE'), done: s => s.drive < 65 }, { at: () => knob('MUFFLER'), done: s => s.muffler == PEDAL }] },
  kick: { view: 'drums', part: 1, solo: true, rows: ['BD'], set: { bd_decay: 12 }, tasks: [
    { at: () => [['other']], done: s => s.machine == 'Drums' },
    { at: () => row16('BD'), ask: { BD: [1, 5, 9, 13] }, done: () => !missing('BD', [1, 5, 9, 13]).length },
    { at: () => knob('BD DECAY'), done: s => s.bd_decay > 25 }] },
  hats: { view: 'drums', part: 1, solo: true, drums: true, rows: ['OH', 'CH'], set: {}, tasks: [
    { at: () => row16('OH'), ask: { OH: [3, 7, 11, 15] }, done: () => !missing('OH', [3, 7, 11, 15]).length },
    { at: () => row16('CH'), done: () => hits('CH') > 3 }] },
  snare: { view: 'drums', part: 1, solo: true, drums: true, rows: ['CP', 'SD'], set: {}, tasks: [
    { at: () => row16('CP'), ask: { CP: [5, 13] }, done: () => !missing('CP', [5, 13]).length },
    { at: () => row16('SD'), done: () => hits('SD') > 0 }] },
  grit: { view: 'drums', part: 1, solo: true, drums: true, rows: ['AC'], set: { dist_drive: 20, distortion: 0 }, tasks: [
    { at: () => knob('DISTORTION'), done: s => s.distortion == 1 },
    { at: () => knob('drum DRIVE'), done: s => s.dist_drive > 55 },
    { at: () => knob('LEVEL'), done: s => s.dist_level < 58 }, { at: () => row16('AC'), done: () => hits('AC') > 0 }] },
  line: { view: 'steps', part: 2, set: { cutoff: 20, reso: 88, envelope: 66, normal_decay: 48, drive: 56, muffler: PEDAL }, tasks: [
    { at: () => [['step']], low: true, done: () => others() > 2 },
    { at: () => [['step']], low: true, done: () => now.notes.filter(n => n.note == null).length > 1 }, { at: () => [['step']], low: true, done: () => others() > 7 }] },
  ride: { view: 'tones', part: 2, set: { cutoff: 16, reso: 86, envelope: 66, normal_decay: 48, drive: 58, muffler: PEDAL }, drops: true, tasks: [
    // Not in one jerk: it takes at least four bars
    { at: () => knob('CUTOFF'), done: (s, m) => { m.from ??= s.cutoff; if (s.cutoff != m.from) m.since ??= performance.now(); return s.cutoff > 42 && performance.now() - m.since > 7000 } },
    { at: () => now.s.machine == 'Drums' ? row16('BD') : [['other']], done: s => silent(s) },
    { at: () => row16('BD'), done: s => !silent(s) }] },
}
const silent = s => String(s.muted).split(',')[1]?.includes('true')
const DRUM_KNOBS = ['bd_decay', 'bd_tune', 'hat_decay', 'snappy', 'distortion', 'dist_drive', 'dist_tone', 'dist_level', 'drum_volume', 'bass_drum', 'snare', 'cymbal_clap', 'hi_hat', 'drum_accent']
const order = COPY.chapters.map(c => c.id), been = new Set(), index = {}
/* What goes on from one chapter to the next */
const mine = { line: raised(LINE), rows: {}, drums: {} }

let sound, stage, spectrum, wave, at = -1, task = 0, memo = {}, first = { notes: [] }, startText = '', mineText = '', before = false
const now = { step: -1, drum: -1, running: false, notes: [], rows: {}, s: {} }
let struck = 0, bar = 0, pick = false, arrow = 0
const chapter = () => CHAPTERS[order[at]]

/* ---- Session */
// Either machine can be switched off to hear the other alone
const heard = { bass: true, drums: true, room: true }
const write = (values, notes, rows, muted = false) => `curves = 2
muted = [${muted ? '"bassline"' : ''}]
pinned = "reso"
[knobs]
${Object.entries(values).map(([n, v]) => `${n} = ${v}`).join('\n')}
[bassline]
pattern = 1
patterns = ["${notes}"]
[drums]
pattern = 1
patterns = [{${rows.map(([n, r]) => `${n} = "${r}"`).join(', ')}}]
`
const demo = bar => {
  // One long turn, a short dip when the kick goes, then up through the roll. It is open before the kick is back
  const b = bar % BARS, up = b < 24 ? b / 24 * .7 : b < 25 ? .7 - (b - 24) * .4 : b < 28 ? .3 + (b - 25) / 3 * .7 : b < 36 ? 1 : 1 - (b - 36) / 4 * .5
  const gone = b >= 24 && b < 28, roll = gone && b >= 25 ? ROLL[Math.floor(b) - 25] : null
  const drums = Object.entries(DRUMS).filter(([d]) => b >= ENTER[d] && !(gone && (d == 'BD' || d == 'CP' || d == 'SD')))
  if (roll) drums.push(['SD', roll])
  const values = { ...BASE, ...CHAPTERS.ride.set, distortion: 1, reso: 91, volume: Math.round(74 + 14 * up), cutoff: Math.round(4 + 40 * up), drive: Math.round(50 + 8 * up) }
  if (!heard.bass) values.volume = 0
  if (!heard.drums) values.drum_volume = 0
  return write(values, raised(FINAL), drums)
}

const parse = word => {
  const m = /^(\d+)([_^]*)([as]*)$/.exec(word)
  return m ? { note: +m[1] - ROOT + (m[2] == '^' ? 12 : m[2] == '_' ? -12 : 0), accent: m[3].includes('a'), slide: m[3].includes('s') } : { note: null }
}
/* The patterns as the program would save them */
const read = () => {
  const text = panel.save()
  now.line = /\[bassline\][^]*?patterns = \["([^"]*)"/.exec(text)?.[1] ?? ''
  now.notes = now.line.split(' ').map(parse)
  now.rows = Object.fromEntries([...(text.split('[[drums.patterns]]')[1] ?? '').matchAll(/^(\w\w) = "(.*)"$/gm)].map(m => [m[1], m[2]]))
  now.s = Object.fromEntries(panel.tell(2).map(([k, v]) => [k, v !== '' && !isNaN(v) ? +v : v]))
}

/* ---- Card */
const toggle = (attrs, text) => `<button class="switch" role="switch" ${attrs}><span>${html(text)}</span><i></i></button>`
const room = toggle('data-part="room"', page.room)
const parts = `<div class="switches">${toggle('data-part="bass"', 'Bassline')}${toggle('data-part="drums"', 'Drums')}${room}</div>`
const showParts = () => {
  for (const b of document.querySelectorAll('[data-part]')) b.setAttribute('aria-checked', heard[b.dataset.part])
  sound.room(heard.room && (at < 0 || chapter().part == 2))
}
const showTasks = () => {
  const c = chapter(), all = task >= c.tasks.length
  document.querySelectorAll('.tasks li').forEach((li, i) => { li.className = i < task ? 'ok' : i == task ? 'on' : '' })
  $('done').textContent = all ? COPY.chapters[at].done : ''
  $('next')?.classList.toggle('go', all)
  if ($('fill')) $('fill').hidden = all
  if (all && at == order.length - 1) $('end').hidden = false
}
const compare = on => {
  if (on) mineText = panel.save()
  before = on
  sound.load(on ? startText : mineText)
  front()
  $('compare').textContent = on ? page.mine : page.start_sound
}
/* The machine the chapter is about comes to the front */
const front = () => {
  read()
  const c = chapter()
  if ((now.s.machine == 'Drums') != !!(c.drums || c.solo && task)) panel.press('0')
}
const show = to => {
  if (at >= 0) {
    if (before) compare(false)
    read()
    if (!chapter().held) mine.line = now.line
    for (const v of chapter().rows ?? []) mine.rows[v] = now.rows[v] ?? '.'.repeat(16)
    if (chapter().part) for (const k of DRUM_KNOBS) mine.drums[k] = now.s[k]
  }
  at = clamp(to, 0, order.length - 1)
  const c = chapter(), t = COPY.chapters[at], last = at == order.length - 1
  been.add(at)
  // Whoever jumped here still gets the drums of the chapters before
  order.slice(0, at).forEach((id, i) => { if (!been.has(i)) for (const v of CHAPTERS[id].rows ?? []) mine.rows[v] ??= DRUMS[v] })
  const values = { ...BASE, ...mine.drums, ...c.set }
  if (c.part == 2 && !been.has(order.indexOf('grit'))) values.distortion = 1
  startText = write(values, c.held ? raised(HELD) : mine.line, c.part ? Object.entries(mine.rows).filter(([v]) => !c.rows?.includes(v) || been.has(order[at])) : [], c.solo)
  been.add(order[at])
  if (!sound.load(startText)) console.error('session refused', startText)
  task = 0
  memo = {}
  before = false
  pick = true
  bar = half = 0
  row.fill(0)
  front()
  read()
  first = { notes: now.notes }
  $('card').innerHTML = `<p class="which">${html(page.parts[c.part ?? 0])}</p><h2 tabindex="-1">${html(t.title)}</h2><p>${keys(t.lead)}</p>
<ol class="tasks">${t.tasks.map(x => `<li>${keys(x)}</li>`).join('')}</ol>
${c.rows ? `<p><button id="fill">${html(page.fill)}</button></p>` : ''}${c.part == 2 ? `<div class="switches">${room}</div>` : ''}${last ? `<div class="bars" id="bars" aria-hidden="true">${'<i></i>'.repeat(8)}</div>` : ''}
<p class="done" id="done" role="status"></p>
<div class="nav">${at ? `<button id="back">${html(page.back)}</button>` : ''}${last ? '' : `<button id="next">${html(page.next)}</button>`}</div>
<p><button id="compare" class="quiet" hidden>${html(page.start_sound)}</button></p>
<div id="end" hidden><h2>${html(page.end_title)}</h2><p>${html(page.end_text)}</p><p><a href="./">${html(page.link_panel)}</a> &nbsp; <a href="https://github.com/konstantindenerz/grooveterm">${html(page.link_terminal)}</a></p></div>
<details><summary>${html(page.more)}</summary>${t.more.map(m => `<h3>${html(m.q)}</h3><p>${keys(m.a)}</p>`).join('')}</details>
<details><summary>${html(page.glossary_title)}</summary><dl>${COPY.glossary.map(g => `<dt>${html(g.term)}</dt><dd>${html(g.text)}</dd>`).join('')}</dl></details>
<p class="dim small">${keys(page.keys)}</p>`
  $('card').scrollTop = 0
  $('look').textContent = t.look
  $('chapters').innerHTML = COPY.chapters.map((x, i) => `<li><button data-go="${i}" class="${been.has(i) ? 'been' : ''}" aria-label="${i + 1}: ${html(x.title)}" title="${html(x.title)}" ${i == at ? 'aria-current="step"' : ''}>${i + 1}</button></li>`).join('')
  stage.clear(c.view == 'wave' ? .5 : 0)
  stage.camera({ tones: { turn: -.42, tilt: .5, far: 8.3, y: .7 }, wave: { turn: -.5, tilt: .42, far: 7.8, y: -.1 }, steps: { turn: -.3, tilt: .62, far: 7, y: .2 }, drums: { turn: -.3, tilt: .8, far: 7.2, y: 0 } }[c.view])
  showParts()
  showTasks()
  // The spots of the new chapter are there after the next frame
  setTimeout(aim, 60)
  canvas.focus({ preventScroll: true })
}
document.addEventListener('click', e => {
  const b = e.target.closest('button'), d = b?.dataset
  if (!b) return
  if (b.id == 'go') return begin()
  if (b.id == 'listen') return listen()
  if (d.go) return show(+d.go)
  if (d.half) { half = +d.half; return aim() }
  if (d.part) { heard[d.part] = !heard[d.part]; sent = ''; showParts() }
  else if (b.id == 'compare') compare(!before)
  else if (b.id == 'fill') {
    read()
    const rows = { ...now.rows }, values = Object.fromEntries(Object.keys(BASE).map(k => [k, now.s[k]]))
    for (const v of chapter().rows) rows[v] = DRUMS[v]
    sound.load(write(values, now.line, Object.entries(rows), true))
    task = Math.max(task, order[at] == 'kick' ? 1 : 0)
    front()
  }
  else if (b.id == 'back') show(at - 1)
  else if (b.id == 'next') show(at + 1)
  else if (b.id == 'play') panel.press(' ')
})
document.addEventListener('keydown', e => {
  if (e.metaKey || e.ctrlKey || e.altKey) return
  if (e.key.startsWith('Arrow')) arrow = performance.now()
  const go = { PageDown: 1, PageUp: -1 }[e.key]
  if (at < 0 && e.key == ' ' && !e.target.closest?.('button,a')) { e.preventDefault(); listen() }
  if (at >= 0 && go) { e.preventDefault(); show(at + go) }
})

/* ---- The panel floats below the picture. The camera flies to what the task is about, the rest is a blur */
let half = 0
const aim = () => {
  const deck = $('deck'), W = deck.clientWidth, H = deck.clientHeight, c = chapter()
  // After the last task it stays where it was
  const t = at < 0 ? null : c.tasks[Math.min(task, c.tasks.length - 1)]
  const { width, height } = panel.cell(), all = panel.tell(1).map(([kind, n, x, y, w, h]) => ({ kind, n: +n, x: +x, y: +y, w: +w, h: +h }))
  const wanted = t ? t.at() : knob('CUTOFF', 'RESO'), spots = all.filter(s => wanted.some(([kind, n]) => s.kind == kind && (n == null || s.n == n)) && (!t?.low || s.y > 24))
  // The filter chapters start on CUTOFF, so the arrows work at once and lead to its neighbours
  if (pick && t && c.view == 'tones') {
    const s = all.find(s => s.kind == 'control' && s.n == index.CUTOFF)
    if (s) panel.select(s.x + (s.w >> 1), s.y + (s.h >> 1))
    pick = false
  }
  // A task about one drum starts with that drum selected, so the keys mean the right row. An arrow
  // still held from the last task would move on from there
  const about = wanted.length == 1 && wanted[0][0] == 'voice' && now.s.machine == 'Drums' ? order[at] + task : ''
  if (about && about != aim.about && performance.now() - arrow > 450) {
    const s = all.find(s => s.kind == 'voice' && s.n == wanted[0][1] && s.w > 10 && s.h == 1)
    // A second click on the same name mutes the drum, so that is taken back
    if (s) {
      const muted = () => String(panel.tell(2).find(([k]) => k == 'muted'))
      const was = muted()
      panel.select(s.x + 2, s.y)
      if (muted() != was) panel.select(s.x + 2, s.y)
      aim.about = about
    }
  }
  if (!about) aim.about = ''
  // Outlines on the steps that are still missing
  const cells = Object.entries(task < (c?.tasks.length ?? 0) && t?.ask || {}).flatMap(([v, steps]) => missing(v, steps).map(i => all.filter(s => s.kind == 'voice' && s.n == VOICES.indexOf(v) && s.w < 10 && s.h == 1)[i - 1])).filter(Boolean)
  const key = cells.map(s => s.x + ',' + s.y).join()
  if (key != aim.key) {
    aim.key = key
    $('asks').innerHTML = cells.map(s => `<i style="left:${s.x * width}px;top:${s.y * height}px;width:${s.w * width - 4}px;height:${s.h * height}px"></i>`).join('')
    if (cells.length) half = +(cells[0].x > 80)
  }
  // Whoever went somewhere else sees the whole panel, to find the way back
  let left = 0, top = 0, w = 1250, h = 652, scale = Math.min(W / 1300, H / 680), cut = false, wide = false
  // The selected knob stays in view, so the way to the other one can be seen
  if (task < (c?.tasks.length ?? 0) && spots[0]?.kind == 'control' && now.s.control !== '') spots.push(...all.filter(s => s.kind == 'control' && s.n == now.s.control))
  if (spots.length) {
    left = Math.min(...spots.map(s => s.x)) * width; top = Math.min(...spots.map(s => s.y)) * height
    w = Math.max(...spots.map(s => s.x + s.w)) * width - left; h = Math.max(...spots.map(s => s.y + s.h)) * height - top
    // Rows show their names and the step numbers too
    wide = w > 500 && spots[0].kind != 'control'
    if (wide) { const up = Math.min(top, 70); left -= 60; w += 80; top -= up; h += up + 14 }
    scale = Math.min(1.9, W * .92 / w, H * .62 / h)
    // A row of 16 steps is too small for a finger on a phone, so it is shown in halves
    cut = scale < .7
    if (cut) { scale = Math.min(1, W * .92 / (w * .56), H * .62 / h); w *= .56; left += half * w * .78 }
  }
  $('halves').hidden = !cut
  for (const b of document.querySelectorAll('[data-half]')) b.setAttribute('aria-pressed', b.dataset.half == half)
  const x = left + w / 2, y = top + h / 2, tilt = !spots.length ? [0, 0] : wide ? [10, 0] : [15, -9]
  $('zoom').style.transform = `translate(${W / 2}px,${H * .54}px) perspective(1500px) rotateX(${tilt[0]}deg) rotateY(${tilt[1]}deg) scale(${scale}) translate(${-x}px,${-y}px)`
  const blur = $('blur'), soft = 46 / scale
  blur.style.opacity = +!!spots.length
  const fade = (way, from, size) => `linear-gradient(${way},#000 ${from - soft}px,transparent ${from}px,transparent ${from + size}px,#000 ${from + size + soft}px)`
  if (spots.length) blur.style.maskImage = blur.style.webkitMaskImage = fade('90deg', left + 700, w) + ',' + fade('180deg', top + 500, h)
}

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
  const note = chapter().held ? 0 : now.notes[now.step]?.note ?? 0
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
const height = s => s.note == null ? .06 : .28 + Math.max(-3, s.note) / 22 * 1.9
const blocks = () => {
  const w = W / 16, steps = now.notes
  steps.forEach((s, i) => {
    const x = (i + .5) * w - W / 2, on = now.running && now.step == i, next = steps[(i + 1) % 16]
    const h = height(s), to = s.slide && next.note != null && i < 15 ? height(next) : h
    stage.box(x, 0, s.slide ? w : w * .8, 1.1, -.9, h - .9 + (on ? .1 : 0), s.accent ? [1, .3, .26, on ? 1 : .55] : [...(on ? [.95, .55, .45] : [.42, .3, .33]), on ? .5 : 0], to - .9 + (on ? .1 : 0))
    stage.box(x, 1.2, w * .8, .3, -.95, -.9, [...(i % 4 ? DIM : COLD).slice(0, 3), on ? 1 : 0])
  })
}
const grid = () => {
  const w = W / 16
  ROWS.forEach((voice, r) => {
    for (let i = 0; i < 16; i++) {
      const hit = now.rows[voice]?.[i] == 'x', on = now.running && now.drum == i, x = (i + .5) * w - W / 2, z = 2 - r, loud = now.rows.AC?.[i] == 'x'
      const ink = hit ? on ? [1, .6, .5, .6] : loud ? [1, .3, .26, .55] : RED : i % 4 ? DIM : [.3, .19, .21, 0]
      stage.box(x, z, w * .8, .76, -.6, hit ? (on ? .55 : .1) + (loud ? .25 : 0) : -.52, ink)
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
    ;[['Kick', 2, 'BD'], ['Snare', 1, 'SD'], ['Clap', 0, 'CP'], ['Hats', -1.5, 'OH']].forEach(([t, z, v], i) => mark(i, t, -W / 2 - .12, -.35, z, hits(v), 1))
  }
}

let still = 0
const watch = () => {
  const s = Object.fromEntries(panel.tell(2)), step = s.step === '' ? -1 : +s.step
  now.running = s.running == 'true'
  now.drum = s.drum_step === '' ? -1 : +s.drum_step
  if (step != now.step) {
    if (step == 0) bar = (bar + 1) % 8
    // A slide does not strike the filter again
    if (!chapter().held && step >= 0 && now.notes[step]?.note != null && !now.notes[(step + 15) % 16]?.slide) struck = performance.now()
    now.step = step
    if ($('bars')) [...$('bars').children].forEach((b, i) => b.classList.toggle('on', now.running && i <= bar))
  }
  const label = now.running ? 'stop' : 'run'
  if ($('run').textContent != label) $('run').textContent = label
  if (still++ % 3) return
  read()
  // High DRIVE is also much louder. Here that is taken back, so only the colour changes
  sound.level(order[at] == 'drive' ? 10 ** (-Math.max(0, now.s.drive - 50) * .0132) : 1)
  const c = chapter()
  if (!before) {
    const from = task
    while (c.tasks[task]?.done(now.s, memo)) { task++; memo = {} }
    if (from != task) showTasks()
    if (panel.save() != startText && task) $('compare').hidden = false
  }
  aim()
}
let shown = 0, failed = false, playing = false, began = 0, sent = ''
const frame = time => {
  requestAnimationFrame(frame)
  if (time - shown < 15) return
  const tick = time - shown > 30 || (frame.odd = !frame.odd)
  shown = time
  if (at < 0) {
    if (playing) {
      const text = demo((performance.now() - began) / 60000 * BASE.tempo / 4)
      if (text != sent) { sent = text; sound.load(text) }
      tones()
      if (still++ % 10 == 0) aim()
    }
    face(time / 1000)
    stage.draw({ kind: 'blocks', drops: true, time: time / 1000 })
    return
  }
  if (tick) watch()
  const c = chapter()
  if (c.view == 'tones' || c.view == 'wave') {
    if (tick && now.running) { c.view == 'tones' ? tones() : ribbon(); stage.push(row, c.view == 'tones') }
    stage.draw({ kind: 'surface', mid: c.view == 'wave' ? .5 : 0, drops: c.drops, time: time / 1000, heat: c.drops ? now.s.cutoff / 99 : 0 })
  } else {
    c.view == 'steps' ? blocks() : grid()
    stage.draw({ kind: 'blocks' })
  }
  curve(now.s)
}

/* ---- Start */
const problem = e => { failed = true; $('card').insertAdjacentHTML('beforeend', `<p id="problem">This page could not start in your browser: ${html(e.message)}</p>`) }
const panel = Panel({ canvas, listens: () => at >= 0, travel: 190 })
const ready = async () => {
  await panel.ready
  sound = panel.sound
  sound.wake()
  spectrum ??= sound.analyser(2048)
  wave ??= sound.analyser(4096)
}
const play = on => { sound.wake(); if (on != panel.running()) panel.press(' ') }
let busy = false
const once = async work => {
  if (busy || failed) return
  busy = true
  try { await work() } catch (e) { problem(e) }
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
  document.body.classList.toggle('playing', playing)
  showParts()
})
const begin = () => once(async () => {
  await ready()
  if (playing) play(false)
  playing = false
  document.body.classList.remove('intro', 'playing')
  $('play').hidden = $('chapters').hidden = false
  show(0)
  play(true)
})
$('version').textContent = VERSION
$('l-guide').textContent = page.link_guide
$('l-panel').textContent = page.link_panel
$('card').innerHTML = `<h1>${html(page.title)}</h1><p>${html(page.intro)}</p><p><button id="go" class="go">${html(page.start)}</button> <button id="listen">${html(page.listen)}</button></p>
<div id="parts" hidden>${parts}</div>
<p class="dim">${html(page.sound_hint)} ${html(page.speaker_hint)}</p><p class="dim">${html(page.inspiration)}</p><p class="dim small">${html(page.notice)}</p>`
panel.ready.then(() => {
  for (const [what, n, machine, , name] of panel.tell(0)) if (what == 'control') index[machine == 'Drums' && name in index ? 'drum ' + name : name] ??= +n
  aim()
  new ResizeObserver(aim).observe($('deck'))
}).catch(problem)
try {
  stage = Stage($('stage'))
  stage.camera({ turn: -.35, tilt: 1.12, far: 9.3, y: 0 })
  requestAnimationFrame(frame)
} catch (e) { problem(e) }
}
