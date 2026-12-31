import { test } from '@playwright/test'
import { open, keys, shot } from './panel.mjs'

const CASES = ['silver', 'yellow', 'c64', 'modded'], LOOKS = ['blocks', 'line', 'halftone', 'night']

test.describe('sizes', () => {
  // Both machines with room, both, and one machine as in a terminal of 80x24
  for (const [name, width, height] of [['wide', 1640, 1200], ['both', 1280, 720], ['compact', 560, 420]]) {
    test(name, async ({ page }) => {
      await page.setViewportSize({ width, height })
      await open(page)
      await shot(page, `size-${name}`)
    })
    test(`${name}, drums`, async ({ page }) => {
      await page.setViewportSize({ width, height })
      await open(page)
      await keys(page, '0')
      await shot(page, `size-${name}-drums`)
    })
  }
})

test.describe('themes', () => {
  for (const c of CASES) for (const look of LOOKS) {
    test(`${c}, ${look}`, async ({ page }) => {
      await open(page, { session: `curves = 2\ncase = "${c}"\nlook = "${look}"\n` })
      await shot(page, `theme-${c}-${look}`)
    })
  }
})

test.describe('states', () => {
  const states = {
    'steps': ['7'],
    'steps-moved': ['7', 'ArrowRight', 'ArrowRight', 'ArrowRight'],
    'write': ['i'],
    'pattern-row': ['8'],
    'track': ['9'],
    'drums-steps': ['0', '7'],
    'drums-muted': ['0', 'F1'],
    'mute-keys': ['0', ','],
    'help': ['?'],
    'help-steps': ['7', '?'],
    'help-drums': ['0', '7', '?'],
    'all-keys': ['?', '?'],
    'all-keys-2': ['?', '?', 'ArrowDown'],
    'themes': ['T'],
    'themes-second': ['T', 'ArrowDown', 'ArrowRight'],
    'jump': ['f'],
    'knob-turned': ['ArrowUp', 'ArrowUp', 'ArrowUp'],
    'second-section': ['2'],
  }
  for (const [name, press] of Object.entries(states)) {
    test(name, async ({ page }) => {
      await open(page)
      await keys(page, ...press)
      await shot(page, `state-${name}`)
    })
  }
  for (const [name, press] of Object.entries({ 'help': ['?'], 'all-keys': ['?', '?'], 'steps': ['7'], 'themes': ['T'] })) {
    test(`compact, ${name}`, async ({ page }) => {
      await page.setViewportSize({ width: 560, height: 420 })
      await open(page)
      await keys(page, ...press)
      await shot(page, `compact-${name}`)
    })
  }
})

test.describe('ways in and out', () => {
  test('a phone held upright', async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 })
    await open(page)
    await shot(page, 'phone-upright')
  })
  test('a phone held sideways', async ({ page }) => {
    await page.setViewportSize({ width: 844, height: 390 })
    await open(page)
    await shot(page, 'phone-sideways')
  })
  test('Escape twice leaves the panel', async ({ page }) => {
    await open(page)
    await keys(page, 'Escape', 'Escape')
    await shot(page, 'left-the-panel')
  })
})
