/* Starts the machines from module.js and plays them. All pages use this. */
const Sound = () => {
// Samples of a block, and how many seconds are queued ahead of the clock: as few as go well, at most MOST
const BLOCK = 512, LEAST = .04, MOST = .12
let wasm, audio, out, ahead = LEAST, next = 0, first = 0, sent = 0, idle = true, excused = true

/* Blocks of samples are queued a little ahead of the clock. next, first and sent count samples */
const wake = () => audio.resume()
const heard = () => Math.max(0, Math.round(audio.currentTime * audio.sampleRate) - first)
const feed = () => {
  // Stopped and died away: nothing is sent until a key, a click or a session changes that
  if (audio.state != 'running' || wasm.quiet()) { idle = excused = true; return }
  const rate = audio.sampleRate, now = audio.currentTime * rate
  if (next < now) {
    // The clock was faster than this page, so the sound had a gap. From here on there is more room.
    // A page in the background is slowed down by the browser, that says nothing about the machine
    if (!excused && !document.hidden) ahead = Math.min(MOST, ahead + .02)
    // Late or just started: the count of heard samples starts from here, on a whole sample
    next = Math.ceil(now + ahead / 2 * rate)
    first = next - sent
  }
  idle = excused = false
  while (next < now + ahead * rate) {
    const block = audio.createBuffer(1, BLOCK, rate), source = audio.createBufferSource()
    // The call can move the memory, so the view comes after it
    const at = wasm.render(BLOCK)
    block.copyToChannel(new Float32Array(wasm.memory.buffer, at, BLOCK), 0)
    source.buffer = block
    source.connect(out)
    source.start(next / rate)
    next += BLOCK
    sent += BLOCK
  }
}

const begin = async () => {
  const bytes = Uint8Array.from(atob(MODULE), c => c.charCodeAt(0))
  wasm = (await WebAssembly.instantiate(bytes, {})).instance.exports
  // Otherwise the silent switch of an iPhone mutes the page
  if (navigator.audioSession) navigator.audioSession.type = 'playback'
  audio = new AudioContext({ latencyHint: 'interactive' })
  out = audio.createGain()
  out.connect(audio.destination)
  // A device that takes its samples in large pieces needs that much more room
  ahead = Math.min(MOST, LEAST + (audio.baseLatency || 0))
  document.addEventListener('visibilitychange', () => { excused = true })
  wasm.start(audio.sampleRate, Date.now() >>> 0 || 1)
  setInterval(feed, 10)
  return wasm
}

/* Names, keys, areas and state, as lines of fields. See guide.rs */
const tell = what => {
  const length = wasm.tell(what), at = wasm.saved()
  const text = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, at, length))
  return text.split('\n').filter(Boolean).map(l => l.split('\t'))
}

/* Loads a session, also while it plays */
const load = session => {
  const text = new TextEncoder().encode(session), at = wasm.text(text.length)
  new Uint8Array(wasm.memory.buffer, at, text.length).set(text)
  return !!wasm.restore()
}

/* For pictures of what is heard */
const analyser = size => {
  const node = new AnalyserNode(audio, { fftSize: size, smoothingTimeConstant: 0, minDecibels: -100, maxDecibels: 0 })
  out.connect(node)
  return node
}
return { begin, wake, feed, heard, tell, load, analyser, rate: () => audio.sampleRate, idle: () => idle }
}
