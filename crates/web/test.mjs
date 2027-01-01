// Checks the pages in a headless Chrome: keys, focus, wheel, the sound that is sent and what is kept.
// It needs no package, only Node and Chrome.
//
//   crates/web/build.sh && node crates/web/test.mjs [part of a name ...]
//
// CHROME sets the path of the browser, WEB the folder with the built pages.
import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { inflateSync } from 'node:zlib'
import { icons } from './icons.mjs'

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

test('sound comes soon after a key and stops when nothing sounds', async () => {
  await open('index.html')
  await key(' ')
  await sleep(1500)
  await run('__t.blocks.length = __t.keys.length = 0')
  // Keys that change nothing that is heard
  for (let i = 0; i < 40; i++) { await key(i % 2 ? 'ArrowLeft' : 'ArrowRight'); await sleep(40 + Math.random() * 60) }
  const { blocks, pressed, rate } = await run('({ blocks: __t.blocks, pressed: __t.keys, rate: __t.audio.sampleRate })')
  const lead = blocks.map(([when, sent]) => when - sent), seconds = blocks.at(-1)[1] - blocks[0][1]
  const gaps = blocks.filter(([when, , length], i) => i && Math.abs(when - blocks[i - 1][0] - length / rate) > 1e-4).length
  // A key changes the first sample that is not sent yet
  const wait = pressed.filter(([, n]) => blocks[n]).map(([time, n]) => blocks[n][0] - time)
  console.log(`    running: ${blocks[0][2]} samples a block, ${(blocks.length / seconds).toFixed(1)} blocks a second, ${gaps} gaps`)
  console.log(`    a block starts ${ms(Math.min(...lead))} to ${ms(Math.max(...lead))} ms after it is sent, median ${ms(median(lead))}`)
  console.log(`    a key is heard ${ms(Math.min(...wait))} to ${ms(Math.max(...wait))} ms later, median ${ms(median(wait))}`)
  assert.equal(gaps, 0, 'blocks follow each other without a gap')
  assert.ok(median(wait) < .065, `a key is heard after ${ms(median(wait))} ms`)

  // After the stop the last notes die away, a cymbal takes seconds
  await key(' ')
  await until(`__t.wasm.quiet?.() ?? true`, 15000)
  await sleep(200)
  const busy = async () => (await send('Performance.getMetrics')).metrics.find(m => m.name == 'TaskDuration').value
  const [from, drawn, worked] = [...await run('[__t.blocks.length, __t.draws]'), await busy()]
  await sleep(3000)
  const [to, drawnLater, workedLater] = [...await run('[__t.blocks.length, __t.draws]'), await busy()]
  console.log(`    stopped: ${((to - from) / 3).toFixed(1)} blocks a second, ${((drawnLater - drawn) / 3).toFixed(1)} frames a second, the page works ${ms((workedLater - worked) / 3)} ms of each second`)
  assert.equal(to - from, 0, 'no blocks while stopped')
  assert.ok(drawnLater - drawn < 3 * 8, 'a still panel is drawn a few times a second')
})

test('a still panel shows a key or a new session at once', async () => {
  const picture = () => run(`document.getElementById('screen').toDataURL()`)
  await open('index.html')
  await sleep(1000)
  const before = await picture()
  await key('ArrowDown')
  await sleep(70)
  assert.notEqual(await picture(), before, 'the key')

  await open('acid.html')
  await click('#go')
  await until(`document.getElementById('reset')`)
  await key(' ')
  await until(`__t.wasm.quiet()`, 15000)
  await sleep(500)
  await keys(']', ']', ']')
  await sleep(500)
  const turned = await picture()
  await run(`document.getElementById('reset').click()`)
  await sleep(70)
  const soon = await picture()
  assert.notEqual(soon, turned, 'the session of the chapter is back')
  await sleep(500)
  assert.equal(await picture(), soon, 'and that was all of it')
})

test('a slow page gets more room for the sound, up to what it had before', async () => {
  await open('index.html')
  await key(' ')
  await sleep(600)
  // The page is busy for longer than the sound that is queued
  for (let i = 0; i < 8; i++) { await run('for (const end = performance.now() + 90; performance.now() < end;);'); await sleep(200) }
  await run('__t.blocks.length = 0')
  await sleep(1500)
  const { blocks, rate } = await run('({ blocks: __t.blocks, rate: __t.audio.sampleRate })')
  const lead = blocks.map(([when, sent]) => when - sent)
  const gaps = blocks.filter(([when, , length], i) => i && Math.abs(when - blocks[i - 1][0] - length / rate) > 1e-4).length
  console.log(`    after eight stalls a block starts ${ms(Math.min(...lead))} to ${ms(Math.max(...lead))} ms after it is sent, ${gaps} gaps since`)
  assert.ok(median(lead) > .09, `more room: ${ms(median(lead))} ms`)
  assert.ok(Math.max(...lead) < .125, `but no more than before: ${ms(Math.max(...lead))} ms`)
  assert.equal(gaps, 0)
})

test('the first note after silence is heard at once and in full', async () => {
  await open('index.html')
  await keys(' ', ' ')
  await sleep(2000)
  await run('__t.blocks.length = __t.keys.length = 0')
  // A note on the piano of write mode, while stopped
  await keys('i', 'a')
  await sleep(300)
  const { blocks, pressed } = await run('({ blocks: __t.blocks, pressed: __t.keys })')
  const [when, sent, , peak] = blocks[pressed[1][1]]
  console.log(`    the note is heard ${ms(when - pressed[1][0])} ms after its key`)
  assert.ok(when > sent, 'the block is not in the past')
  assert.ok(when - pressed[1][0] < .065, `heard after ${ms(when - pressed[1][0])} ms`)
  assert.ok(peak > .01, 'the first block holds the start of the note')
})

test('the lamps follow what is heard, also after silence', async () => {
  await open('index.html')
  await keys(' ', ' ')
  await sleep(1500)
  await run('__t.blocks.length = __t.keys.length = 0')
  await key(' ')
  await sleep(700)
  const tempo = +(await state()).tempo, long = 60 / tempo / 4
  for (let i = 0; i < 12; i++) {
    await sleep(90)
    // Asked right after a frame, so the picture and the clock belong together
    const [step, at] = await run(`new Promise(done => { const n = __t.draws, look = () => __t.draws > n ? done([+__t.state().step, (__t.audio.currentTime - __t.blocks[__t.keys[0][1]][0]) / ${long}]) : requestAnimationFrame(look); look() })`)
    // Near the edge of a step either side is right
    const fits = [-.25, 0, .25].some(off => Math.floor(at + off) % 16 == step)
    assert.ok(fits, `step ${step} is lit ${at.toFixed(2)} steps after the start`)
  }
})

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

test('AltGr on Windows, which comes as Ctrl and Alt, types its character', async () => {
  await open('index.html')
  const before = +(await state()).reso
  await key(']', 'ca')
  assert.equal(+(await state()).reso, before + 1)
  // Shortcuts of the browser stay its own, undo stays ours
  await key('r', 'c')
  await key(']', 'c')
  assert.equal(+(await state()).reso, before + 1)
  await key('z', 'c')
  assert.equal(+(await state()).reso, before)
})

for (const [file, beyond] of [['index.html', ''], ['guide.html', 't-tour'], ['acid.html', 'reset']]) test(`Escape twice lets the keyboard out of the panel in ${file}`, async () => {
  await open(file)
  if (file == 'acid.html') await click('#go')
  // The guide leaves the focus where the page starts, the keys go to the panel all the same
  const home = file == 'guide.html' ? 'body' : 'screen'
  await until(`document.activeElement?.id == 'screen' || ${home == 'body'}`)
  assert.match(await run(`document.getElementById('screen').ariaLabel`), /Escape twice/)
  const section = (await state()).section
  await key('Tab')
  assert.equal(await focus(), home)
  assert.notEqual((await state()).section, section, 'Tab is a key of the program')

  // The first Escape closes what is open, so it does not count
  await keys('?', 'Escape', 'Escape')
  assert.equal(await focus(), home)
  await sleep(600)
  await key('Escape')
  await sleep(600)
  await key('Escape')
  assert.equal(await focus(), home, 'two slow ones are not a pair')
  await sleep(600)
  await keys('Escape', 'Escape')
  const first = await run(`[...document.querySelectorAll('.bar a, .bar button')].find(e => e.offsetParent).id`)
  assert.equal(await focus(), first)
  const ring = await run(`getComputedStyle(document.activeElement).outlineStyle`)
  assert.equal(ring, 'solid', 'the focus can be seen')

  // From here Tab walks through the page, over the panel and beyond
  const seen = []
  for (let i = 0; i < 24 && seen.at(-1) != 'screen'; i++) { await key('Tab'); seen.push(await focus()) }
  assert.ok(seen.length > 2 && seen.at(-1) == 'screen', 'Tab goes on to the panel: ' + seen)
  assert.equal(await run(`getComputedStyle(document.activeElement).outlineStyle`), 'solid', 'the focus on the panel can be seen')
  if (beyond) {
    await key('Tab')
    assert.equal(await focus(), beyond)
    await key('Tab', 's')
    assert.equal(await focus(), 'screen')
  }
  // Any other key on the panel takes Tab back for the program
  const now = (await state()).section
  await keys('ArrowRight', 'Tab')
  assert.equal(await focus(), 'screen')
  assert.notEqual((await state()).section, now)
  assert.equal(await run(`getComputedStyle(document.activeElement).outlineStyle`), 'none')
})

test('a phone held upright gets a hint to turn it, which can be closed', async () => {
  const hint = () => run(`(e => !!e && !e.hidden && e.offsetHeight > 0)(document.getElementById('turn'))`)
  await open('index.html')
  assert.equal(await hint(), false, 'not on a desk')
  await open('index.html', { width: 844, height: 390, mobile: true })
  assert.equal(await hint(), false, 'not sideways')
  await open('index.html', { width: 390, height: 844, mobile: true })
  assert.equal(await hint(), true)
  assert.match(await run(`document.getElementById('turn').textContent`), /sideways/)
  // Turned and turned back it is there again, until it is closed
  await send('Emulation.setDeviceMetricsOverride', { width: 844, height: 390, deviceScaleFactor: 3, mobile: true })
  await until(`document.getElementById('turn').hidden`)
  await send('Emulation.setDeviceMetricsOverride', { width: 390, height: 844, deviceScaleFactor: 3, mobile: true })
  await until(`!document.getElementById('turn').hidden`)
  await run(`document.querySelector('#turn button').click()`)
  assert.equal(await hint(), false)
  await send('Emulation.setDeviceMetricsOverride', { width: 400, height: 844, deviceScaleFactor: 3, mobile: true })
  await sleep(300)
  assert.equal(await hint(), false, 'closed stays closed')
})

/* The tutorial at its last chapter */
const lastChapter = async options => {
  await open('acid.html', options)
  await click('#go')
  await until(`document.getElementById('next')`)
  await run(`document.querySelector('#chapters li:last-child button').click()`)
  await until(`document.querySelector('a#next')`)
  // The chapter selects its knob a moment later
  await sleep(300)
}
const STORE = 'rack-session'
const leave = async () => {
  const track = await run('__t.session()')
  await click('a#next')
  await until(`!location.pathname.endsWith('acid.html')`)
  return track
}
test('the track of the tutorial goes along into the full panel', async () => {
  await lastChapter()
  assert.equal((await state()).tempo, '136')
  const track = await leave()
  assert.deepEqual(asked, [])
  assert.equal(await run(`localStorage.getItem('${STORE}')`), track)
  // From a file the link leads to the folder, so the full panel is opened by name
  await open('index.html', { keep: true })
  assert.equal((await state()).tempo, '136', 'the full panel starts with it')
})
test('a session of the full panel is only replaced after a yes', async () => {
  await open('index.html')
  const untouched = await run('__t.session()')
  await key(']')
  const own = await run('__t.session()')
  assert.notEqual(own, untouched)

  await lastChapter({ stored: { [STORE]: untouched } })
  let track = await leave()
  assert.deepEqual(asked, [], 'the start song is nothing to ask about')
  assert.equal(await run(`localStorage.getItem('${STORE}')`), track)

  await lastChapter({ stored: { [STORE]: own } })
  answer = false
  await leave()
  assert.deepEqual(asked, ['Replace the session in the full panel with this track?'])
  assert.equal(await run(`localStorage.getItem('${STORE}')`), own, 'no keeps it')

  await lastChapter({ stored: { [STORE]: own } })
  track = await leave()
  assert.equal(asked.length, 1)
  assert.equal(await run(`localStorage.getItem('${STORE}')`), track, 'yes replaces it')
})

test('the last step of the tour starts outside of write mode', async () => {
  await open('guide.html')
  for (let i = 0; i < 9; i++) await key('PageDown')
  assert.equal((await state()).context, 'Piano')
  await key('PageDown')
  assert.match(await run(`document.querySelector('#tour h2').textContent`), /Undo/)
  const before = await state()
  assert.notEqual(before.context, 'Piano')
  await keys('z', 'T')
  const after = await state()
  assert.equal(after.bass, before.bass, 'z and T write no notes')
  assert.equal(after.context, 'Themes')
})

test('the tutorial keeps a chapter that is already open', async () => {
  await lastChapter()
  const kept = () => run(`document.querySelector('#card h2').dataset.kept`)
  await run(`document.querySelector('#card h2').dataset.kept = 'yes'`)
  await key('PageDown')
  assert.equal(await kept(), 'yes', 'PgDn on the last chapter')
  await run(`document.querySelector('#chapters li:last-child button').click()`)
  assert.equal(await kept(), 'yes', 'a click on its own number')
  await key('PageUp')
  assert.equal(await kept(), undefined, 'PgUp still turns back')
  await run(`document.querySelector('#chapters button').click()`)
  await run(`document.querySelector('#card h2').dataset.kept = 'yes'`)
  await key('PageUp')
  assert.equal(await kept(), 'yes', 'PgUp on the first chapter')
})

/* A chapter of the tutorial by its place in the line, with the panel ready */
const chapterAt = async n => {
  await open('acid.html')
  await click('#go')
  await until(`document.getElementById('next')`)
  await run(`document.querySelector('#chapters li:nth-child(${n}) button').click()`)
  await sleep(300)
}
test('a task of the tutorial names the key of the section its control is in', async () => {
  await open('acid.html')
  const tasks = await run(`(() => {
    const controls = __t.controls(), plain = s => s.replace(/[.*+?^$()|[\\]{}\\\\]/g, '\\\\$&')
    return COPY.chapters.flatMap(c => c.tasks).map(t => [t, /Press \`([1-6])\`/.exec(t)?.[1],
      controls.filter(k => new RegExp('(?<![A-Z])' + plain(k[4]) + '(?![A-Z])').test(t)).map(k => k[3][0])])
      .filter(([, digit, sections]) => digit && sections.length) })()`)
  assert.ok(tasks.length > 3, `tasks with a key and a control: ${tasks.length}`)
  assert.ok(tasks.some(([t]) => t.includes('MUFFLER')), 'the switch of the pedal is among them')
  for (const [text, digit, sections] of tasks) assert.ok(sections.includes(digit), `${text} It is in ${sections}`)
})
test('the chapter about distortion can be done with the keys it names', async () => {
  await chapterAt(6)
  assert.equal(await run(`document.querySelector('#card h2').textContent`), 'Make it dirty')
  const ticked = () => run(`[...document.querySelectorAll('.tasks li')].map(li => li.className)`)
  const number = name => run(`+__t.controls().find(c => c[2] == 'Bassline' && c[4] == ${JSON.stringify(name)})[1]`)
  // "go to": the arrows walk through the section until the control is the selected one
  const goTo = async name => {
    const n = String(await number(name))
    for (let i = 0; i < 8 && (await state()).control != n; i++) await key('ArrowRight')
    assert.equal((await state()).control, n, `${name} is in this section`)
  }
  const turn = async (arrow, far, name) => {
    for (let i = 0; i < 120 && !far(+(await state())[name]); i++) await key(arrow)
  }
  await key('2')
  await goTo('DRIVE')
  await turn('ArrowUp', v => v > 75, 'drive')
  await until(`document.querySelector('.tasks li').className == 'ok'`)
  await turn('ArrowDown', v => v <= 50, 'drive')
  await until(`document.querySelector('.tasks li:nth-child(2)').className == 'ok'`)
  assert.equal((await state()).muffler, '0', 'the pedal is still off')
  await key('6')
  assert.equal((await state()).section, '6')
  await goTo('MUFFLER')
  await turn('ArrowUp', v => v == 3, 'muffler')
  await until(`document.getElementById('next').classList.contains('go')`)
  assert.deepEqual(await ticked(), ['ok', 'ok', 'ok'])
  // What the card says about the switch is what the switch has
  const options = await run(`__t.controls().find(c => c[4] == 'MUFFLER')[6]`)
  assert.equal(options, '0 1 2 3')
  const lead = await run(`document.querySelector('#card h2 + p').textContent`)
  for (const o of options.split(' ')) assert.ok(lead.includes(o), `the card names setting ${o}`)
  const glossary = await run(`[...document.querySelectorAll('.foot dt')].map(e => e.textContent)`)
  for (const term of ['Distortion', 'Fuzz']) assert.ok(glossary.includes(term), `${term} is in the glossary`)
})

test('the wheel turns a knob by the way it went, not by the count of its events', async () => {
  await open('index.html')
  const cutoff = async () => +(await state()).cutoff
  const turned = async (events, by, why) => {
    const before = await cutoff()
    await wheel('CUTOFF', events)
    assert.equal(await cutoff() - before, by, why)
    await sleep(300)
  }
  await turned([[-100]], 1, 'a notch of a wheel up')
  await turned([[100]], -1, 'and down')
  await turned([[4]], -1, 'a notch of a wheel on a Mac')
  await turned([[3, 0, 1]], -1, 'a notch counted in lines')
  await turned(Array(5).fill([-100]), 5, 'five notches in a row')
  await turned(Array(60).fill([3]), -5, 'a swipe that runs on')
  await turned([[0, 80], [0, 80], [0, 80]], 0, 'a swipe to the side')
  await turned([[-30], [-30], [30], [30]], 0, 'there and back')
})

/* ---- A phone: the line has room for little, the rest is in a sheet below it */
const shown = selector => run(`(e => !!e && !!e.offsetParent)(document.querySelector(${JSON.stringify(selector)}))`)
const menuOpen = () => run(`document.getElementById('menu').matches(':popover-open')`)
const rows = () => run(`[...document.querySelectorAll('#menu a, #menu button')].map(e => [e.innerText.replace(/\\s+/g, ' ').trim(), e.getAttribute('href'), e.getBoundingClientRect().height])`)
const PAGES = [['index.html', '.bar .menu'], ['guide.html', '.bar .menu'], ['acid.html', '#l-menu'], ['acid.html', '#l-menu', true]]
for (const [file, opener, started] of PAGES) test(`a phone has the links of ${file}${started ? ' with a chapter open' : ''} in a menu`, async () => {
  await open(file)
  if (started) await click('#go')
  assert.equal(await shown(opener), false, 'a desk has the links in the line')
  for (const [width, height] of [[390, 844], [360, 640]]) {
    await open(file, { width, height, mobile: true })
    if (started) { await click('#go'); await until(`document.getElementById('where').offsetParent`) }
    const bar = await run(`(b => ({ over: b.scrollWidth - b.clientWidth, small: [...b.querySelectorAll('a, button')].filter(e => e.offsetParent)
      .map(e => [e.textContent, ...Object.values(e.getBoundingClientRect().toJSON()).slice(2, 4)]).filter(([, w, h]) => w < 40 || h < 40) }))(document.querySelector('.bar'))`)
    assert.equal(bar.over, 0, `the line fits ${width}`)
    assert.deepEqual(bar.small, [], 'a finger hits all of it')
    assert.equal(await shown('.bar > a'), false)

    const links = await run(`[...document.querySelectorAll('.bar > a')].map(a => a.getAttribute('href'))`)
    const context = (await state()).context
    await click(opener)
    await until(`document.getElementById('menu').matches(':popover-open')`)
    const list = await rows()
    assert.deepEqual(list.map(r => r[1]).filter(Boolean).sort(), links.toSorted(), 'every link of the line')
    assert.deepEqual(list.filter(r => !r[0] || r[2] < 44), [], 'each with a name and room for a finger')
    assert.match(list.at(started ? -12 : -1)[0], /^v\d/, 'the release comes last')
    assert.equal(await run(`(r => r.top)(document.getElementById('menu').getBoundingClientRect())`),
      await run(`(r => r.bottom)(document.querySelector('.bar').getBoundingClientRect())`), 'right below the line')

    // Open, the keys are its own
    await keys('?', 'ArrowRight')
    assert.equal((await state()).context, context, 'no key reaches the program')
    await key('Escape')
    await until(`!document.getElementById('menu').matches(':popover-open')`)
    assert.equal((await state()).context, context)
    // Before the tutorial starts there is no panel to go back to
    if (file == 'acid.html' && !started) { await until(`document.activeElement == document.body`); continue }
    await until(`document.activeElement?.id == 'screen'`)
    await key('?')
    assert.equal((await state()).context, 'Help', 'closed, they are for the program again')
  }
})
test('a phone gets the keys and themes of the full panel from the menu', async () => {
  await open('index.html', { width: 390, height: 844, mobile: true })
  await click('.bar .menu')
  await until(`document.getElementById('menu').matches(':popover-open')`)
  assert.deepEqual((await rows()).map(r => r[0]).slice(0, 2), ['themes', 'keys'])
  await click('#menu button')
  await until(`!document.getElementById('menu').matches(':popover-open')`)
  assert.equal((await state()).context, 'Themes')
  assert.equal(await focus(), 'screen')
})
test('a phone gets the chapters of the tutorial as a list', async () => {
  await open('acid.html', { width: 390, height: 844, mobile: true })
  assert.equal(await shown('#where'), false, 'not before it starts')
  await click('#go')
  await until(`document.getElementById('where').offsetParent`)
  assert.equal(await shown('#chapters'), false)
  const where = () => run(`document.getElementById('where').textContent`)
  const title = () => run(`document.querySelector('#card h2').textContent`)
  assert.equal(await where(), '1/11')

  await click('#where')
  await until(`document.getElementById('menu').matches(':popover-open')`)
  const list = await rows(), titles = await run(`COPY.chapters.map(c => c.title)`)
  assert.deepEqual(list.slice(0, 11).map(r => r[0]), titles.map((t, i) => i + 1 + ' ' + t), 'the chapters come first')
  assert.equal(await run(`document.querySelector('#menu [aria-current]').textContent`), '1' + titles[0], 'the open one is marked')
  await click('#menu li:nth-child(4) button')
  await until(`!document.getElementById('menu').matches(':popover-open')`)
  assert.equal(await title(), titles[3])
  assert.equal(await where(), '4/11')
  assert.equal(await focus(), 'screen')

  // From the menu the links come first. A tap beside it closes it and presses nothing
  await click('#l-menu')
  await until(`document.getElementById('menu').matches(':popover-open')`)
  assert.ok((await rows())[0][1], 'a link')
  assert.equal(await run(`document.querySelector('#menu [aria-current]').textContent`), '4' + titles[3])
  await click('#next')
  await until(`!document.getElementById('menu').matches(':popover-open')`)
  await sleep(200)
  assert.equal(await title(), titles[3], 'Next was below the dimmed page')
  await click('#next')
  await until(`document.getElementById('where').textContent == '5/11'`)

  // Turned sideways the links and numbers are in the line again
  await click('#where')
  await until(`document.getElementById('menu').matches(':popover-open')`)
  await send('Emulation.setDeviceMetricsOverride', { width: 844, height: 390, deviceScaleFactor: 3, mobile: true })
  await until(`!document.getElementById('menu').matches(':popover-open')`)
  assert.equal(await shown('#chapters'), true)
  assert.equal(await shown('#where'), false)
})

/* ---- Run */
/* ---- The icon: amber, or in the colours of a light case */
const links = () => run(`['icon', 'apple-touch-icon'].map(rel => document.querySelector('link[rel="' + rel + '"]').getAttribute('href')).join(' ')`)
const files = name => name ? `icon-${name}.svg icon-180-${name}.png` : 'icon.svg icon-180.png'
const wears = async (name, why) => {
  for (const end = Date.now() + 2000; Date.now() < end && await links() != files(name); await sleep(25));
  assert.equal(await links(), files(name), why)
}
/* Both pictures as the page gets them. The width is that of the one for the home screen */
const drawn = () => run(`Promise.all([...document.querySelectorAll('link[rel="icon"], link[rel="apple-touch-icon"]')].map(async l => {
  const i = new Image()
  i.src = l.href
  await i.decode()
  return i.naturalWidth })).then(w => w[1])`)
test('the icon of the tab and of the home screen wears a light case', async () => {
  await open('index.html')
  await wears('', 'the case at the start is dark')
  await key('D')
  await wears('silver', 'D leads to a light case')
  await keys('T', 'ArrowDown')
  await wears('yellow', 'a case shows while it is chosen')
  await key('ArrowRight')
  await sleep(150)
  await wears('yellow', 'the look leaves it alone')
  await key('Escape')
  await wears('silver', 'Escape takes the choice back')

  // Every case the program has: the page gets both pictures of it
  await key('T')
  const seen = new Set()
  for (let i = 0; i < 4; i++) {
    const before = await links()
    await key('ArrowDown')
    for (const end = Date.now() + 2000; Date.now() < end && await links() == before; await sleep(25));
    seen.add(await links())
    assert.equal(await drawn(), 180, await links())
  }
  assert.deepEqual([...seen].sort(), ['', ...icons().map(i => i.name)].map(files).sort())

  // The round ended where it began, on the first case
  await keys('ArrowDown', 'ArrowDown', 'Enter')
  await wears('c64')
  const session = await run('__t.session()')
  await open('index.html', { stored: { [STORE]: session } })
  await wears('c64', 'a session brings its case along')
  await key('D')
  await wears('', 'a dark case has the amber one')
})
test('the icon wears the case in the guide and in the tutorial too', async () => {
  await open('guide.html')
  await wears('')
  await key('D')
  await wears('silver', 'guide')
  await open('acid.html')
  await wears('')
  await click('#go')
  await until(`document.getElementById('next')`)
  await key('D')
  await wears('silver', 'tutorial')
})
/* The lines of a picture as icons.mjs writes them, whatever the packing made of them */
const lines = png => {
  const packed = []
  for (let at = 8; at < png.length; at += 12 + png.readUInt32BE(at)) {
    if (png.toString('latin1', at + 4, at + 8) == 'IDAT') packed.push(png.subarray(at + 8, at + 8 + png.readUInt32BE(at)))
  }
  return inflateSync(Buffer.concat(packed))
}
test('the icons of the light cases are made from the colours of their themes', async () => {
  const made = icons()
  assert.ok(made.length > 1, `light cases: ${made.length}`)
  for (const { name, colours, svg, png } of made) {
    assert.equal(new Set(colours).size, 4, `${name} has four colours: ${colours}`)
    assert.equal(readFileSync(join(WEB, `icon-${name}.svg`), 'utf8'), svg, `icon-${name}.svg, run crates/web/icons.mjs`)
    assert.ok(lines(readFileSync(join(WEB, `icon-180-${name}.png`))).equals(lines(png)), `icon-180-${name}.png, run crates/web/icons.mjs`)
  }
  // And none is left over from a case that is gone or dark now
  const there = readdirSync(WEB).filter(f => /^icon-.+\.(svg|png)$/.test(f) && f != 'icon-180.png').sort()
  assert.deepEqual(there, made.flatMap(i => files(i.name).split(' ')).sort())
})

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
