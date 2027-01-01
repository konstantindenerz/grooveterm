import { test, expect } from '@playwright/test'
import { open, keys, shot } from './panel.mjs'

test.describe('guide', () => {
  test('tour', async ({ page }) => {
    await open(page, { path: 'guide.html' })
    await shot(page, 'guide-tour')
  })
  test('second step', async ({ page }) => {
    await open(page, { path: 'guide.html' })
    await page.click('#next')
    await shot(page, 'guide-tour-2')
  })
  test('what is this', async ({ page }) => {
    await open(page, { path: 'guide.html' })
    await page.click('#t-point')
    await shot(page, 'guide-point')
  })
  test('all keys', async ({ page }) => {
    await open(page, { path: 'guide.html' })
    await page.click('#t-keys')
    await shot(page, 'guide-keys')
  })
})

test.describe('tutorial', () => {
  // The room behind the panel is drawn by the graphics card and not the same on every run
  const calm = page => ({ mask: [page.locator('#version'), page.locator('#stage'), page.locator('#lines')], maskColor: '#000' })
  const start = async page => {
    await open(page, { path: 'acid.html' })
    await page.click('#go')
    await expect(page.locator('#chapters')).toBeVisible()
    // It starts playing. Stopped, the picture stands still
    if (await page.locator('#run').textContent() == 'stop') await keys(page, 'Space')
    await expect(page.locator('#run')).toHaveText('run')
  }
  test('intro', async ({ page }) => {
    await open(page, { path: 'acid.html' })
    await expect(page).toHaveScreenshot('tutorial-intro.png', calm(page))
  })
  for (const chapter of [1, 4, 10, 11]) {
    test(`chapter ${chapter}`, async ({ page }) => {
      await start(page)
      await page.click(`#chapters [data-go="${chapter - 1}"]`)
      await page.waitForTimeout(1500)
      await expect(page).toHaveScreenshot(`tutorial-${chapter}.png`, calm(page))
    })
  }
})

test.describe('on a phone', () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true })
  // The room behind the panel is not the same on every run. The open list covers it, and a mask would cover the list
  const calm = page => ({ mask: [page.locator('#stage'), page.locator('#lines')], maskColor: '#000' })
  // The release in the menu changes like the one in the line
  const still = page => ({ mask: [page.locator('#menu [href$="/releases"]')], maskColor: '#000' })
  const sheet = async (page, opener) => {
    await page.tap(opener)
    await expect(page.locator('#menu')).toBeVisible()
  }
  test('menu of the full panel', async ({ page }) => {
    await open(page)
    await sheet(page, '.bar .menu')
    await expect(page).toHaveScreenshot('phone-menu.png', still(page))
  })
  test('menu of the guide', async ({ page }) => {
    await open(page, { path: 'guide.html' })
    await sheet(page, '.bar .menu')
    await expect(page).toHaveScreenshot('phone-guide-menu.png', still(page))
  })
  test('tutorial intro', async ({ page }) => {
    await open(page, { path: 'acid.html' })
    await expect(page).toHaveScreenshot('phone-tutorial-intro.png', calm(page))
  })
  test('tutorial chapter', async ({ page }) => {
    await open(page, { path: 'acid.html' })
    await page.tap('#go')
    await expect(page.locator('#where')).toBeVisible()
    if (await page.locator('#run').textContent() == 'stop') await page.tap('#play')
    await expect(page.locator('#run')).toHaveText('run')
    await page.waitForTimeout(1500)
    await expect(page).toHaveScreenshot('phone-tutorial-1.png', calm(page))
  })
  test('chapters of the tutorial', async ({ page }) => {
    await open(page, { path: 'acid.html' })
    await page.tap('#go')
    await expect(page.locator('#where')).toBeVisible()
    if (await page.locator('#run').textContent() == 'stop') await page.tap('#play')
    await expect(page.locator('#run')).toHaveText('run')
    await sheet(page, '#where')
    await expect(page).toHaveScreenshot('phone-tutorial-chapters.png', still(page))
  })
})
