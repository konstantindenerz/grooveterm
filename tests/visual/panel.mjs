import { expect } from '@playwright/test'

/* The film in the README starts from this session */
export const FILM = 'curves = 2\ncase = "silver"\nlook = "night"\n'

/* Opens a page with a session of its own and waits until the panel is drawn with its font */
export const open = async (page, { path = 'index.html', session = FILM, before } = {}) => {
  await page.addInitScript(s => localStorage.setItem('rack-session', s), session)
  if (before) await page.addInitScript(before)
  await page.goto(path)
  await page.evaluate(() => document.fonts.ready.then(() => 0))
  await page.waitForFunction(() => document.fonts.check('15px "JetBrains Mono"'))
  await page.waitForTimeout(200)
}

export const keys = async (page, ...names) => {
  for (const name of names) await page.keyboard.press(name)
}

/* The release number changes with every release, the picture should not */
export const shot = (page, name) =>
  expect(page).toHaveScreenshot(name + '.png', { mask: [page.locator('#version')], maskColor: '#000' })
