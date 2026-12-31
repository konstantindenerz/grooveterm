import { test, expect } from '@playwright/test'
import { open, FILM } from './panel.mjs'

/* Plays what the film in the README plays (docs/demo/record.mjs), on a clock that only moves when told to,
   and compares the panel at moments of it. So the machines are compared while they run. */
const FPS = 30, RATE = 48000, BAR = 4 * 60 / 128, START = 1

const script = []
const at = (bar, ...keys) => script.push({ time: START + bar * BAR, keys })
const sweep = (from, bars, n, key) => { for (let i = 0; i < n; i++) at(from + bars * i / n, key) }
at(0, ' ')
sweep(2, 1.2, 26, 'ArrowUp')
sweep(3.2, .8, 26, 'ArrowDown')
sweep(4, 1, 36, '[')
sweep(5, .9, 40, ']')
at(6, '0')
at(7, 'F1')
at(8, 'F1')
at(9, '0', 'i')
sweep(9, .5, 4, '+ArrowUp')
sweep(9.5, .5, 5, '+ArrowDown')
at(10, 'Escape')
at(12, 'T')
sweep(12.5, 2.5, 4, 'ArrowDown')
sweep(15.25, 1.75, 4, 'ArrowRight')
at(17.25, 'Escape')
at(18, ' ')
script.sort((a, b) => a.time - b.time)

/* Runs in the page before its own scripts and takes over time and sound, as the recording does */
const takeOver = rate => {
  let now = 0
  const frames = [], timers = []
  performance.now = () => now * 1000
  Date.now = () => 1
  window.requestAnimationFrame = f => frames.push(f)
  window.setInterval = f => timers.push(f)
  window.AudioContext = class {
    sampleRate = rate
    state = 'suspended'
    get currentTime() { return now }
    async resume() { this.state = 'running' }
    async suspend() { this.state = 'suspended' }
    async close() {}
    createGain() { return { connect() {} } }
    createBuffer(_, length) { return { duration: length / rate, copyToChannel() {} } }
    createBufferSource() { return { connect() {}, start() {} } }
  }
  window.film = {
    frame: time => {
      now = time
      timers.forEach(f => f())
      frames.splice(0).forEach(f => f(now * 1000))
    },
    key: name => {
      const shiftKey = name.length > 1 && name[0] == '+'
      const key = shiftKey ? name.slice(1) : name
      document.getElementById('screen').dispatchEvent(new KeyboardEvent('keydown', { key, shiftKey, cancelable: true, bubbles: true }))
    },
  }
}

/* Bars of the film at which the panel is compared, each a little after the keys of that moment */
const STILLS = { 'running': 1.5, 'cutoff-up': 3.1, 'reso-up': 4.95, 'drums-front': 6.5, 'bass-drum-muted': 7.5,
  'writing-locks': 9.95, 'locks-play': 11.2, 'themes': 12.2, 'themes-case': 14, 'themes-look': 16.2, 'stopped': 18.4 }

test('the film of the README', async ({ page }) => {
  test.setTimeout(120000)
  await page.setViewportSize({ width: 1640, height: 1200 })
  await page.addInitScript(`(${takeOver})(${RATE})`)
  await open(page, { session: FILM })
  const stills = Object.entries(STILLS).map(([name, bar]) => ({ name, time: START + bar * BAR }))
  let frame = 0
  for (const { name, time } of stills) {
    // All frames up to this moment in one go, with the keys at their frames
    frame = await page.evaluate(([from, to, fps, keys]) => {
      let n = from
      for (; n / fps <= to; n++) {
        while (keys[0]?.time <= n / fps) keys.shift().keys.forEach(film.key)
        film.frame(n / fps)
      }
      return n
    }, [frame, time, FPS, script])
    while (script[0]?.time <= (frame - 1) / FPS) script.shift()
    await expect.soft(page.locator("#screen")).toHaveScreenshot(`film-${name}.png`)
  }
})
