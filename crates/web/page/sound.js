/* Starts the machines from module.js and plays them. All pages use this. */
const Sound = () => {
const BLOCK = 2048, AHEAD = .12
let wasm, audio, out, next = 0, first = 0, sent = 0

/* Blocks of samples are queued a little ahead of the clock */
const wake = () => audio.resume()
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
    source.connect(out)
    source.start(next)
    next += block.duration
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
  wasm.start(audio.sampleRate, Date.now() >>> 0 || 1)
  setInterval(feed, 20)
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
return { begin, wake, feed, heard, tell, load, analyser, rate: () => audio.sampleRate }
}
