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
