/* Starts the machines from module.js and plays them. All pages use this. */
const Sound = () => {
const BLOCK = 2048, AHEAD = .12
let wasm, audio, out, wet, next = 0, first = 0, sent = 0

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
/* A big bare room around everything, without the lowest tones, which would only turn to mud */
const room = on => {
  if (!wet) {
    if (!on) return
    const length = audio.sampleRate * 2.2 | 0, echo = audio.createBuffer(2, length, audio.sampleRate)
    for (let c = 0; c < 2; c++) {
      const data = echo.getChannelData(c)
      let dull = 0
      for (let i = 0; i < length; i++) {
        const t = i / audio.sampleRate
        // Far walls take the high tones first
        dull += ((Math.random() * 2 - 1) - dull) * (.12 + .5 * Math.exp(-t * 5))
        data[i] = t < .012 ? 0 : dull * Math.exp(-t * 3.4)
      }
    }
    const walls = new ConvolverNode(audio, { buffer: echo }), cut = new BiquadFilterNode(audio, { type: 'highpass', frequency: 220 })
    wet = new GainNode(audio, { gain: 0 })
    out.connect(cut).connect(walls).connect(wet).connect(audio.destination)
  }
  wet.gain.setTargetAtTime(on ? .5 : 0, audio.currentTime, .05)
}
const level = v => out.gain.setTargetAtTime(v, audio.currentTime, .03)
return { begin, room, level, wake, feed, heard, tell, load, analyser, rate: () => audio.sampleRate }
}
