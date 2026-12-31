// Pictures of the browser pages, compared with the ones in shots/. The panel is drawn by the same code
// as in the terminal, so they also guard the look of the terminal program.
//
//   npm install && npx playwright install chromium
//   npm test          builds the page and compares
//   npm run update    builds the page and takes new pictures, after a change that is meant to be seen
import { defineConfig } from '@playwright/test'

const PORT = 8777
export default defineConfig({
  testDir: '.',
  // Text is drawn differently on each system, so each has its own pictures
  snapshotPathTemplate: '{testDir}/shots/{platform}/{arg}{ext}',
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  reporter: [['list']],
  expect: { toHaveScreenshot: { maxDiffPixels: 0, animations: 'disabled', caret: 'hide' } },
  use: {
    baseURL: `http://127.0.0.1:${PORT}/`,
    browserName: 'chromium',
    viewport: { width: 1280, height: 720 },
    deviceScaleFactor: 1,
    colorScheme: 'dark',
    reducedMotion: 'reduce',
  },
  webServer: {
    command: `python3 -m http.server ${PORT} --bind 127.0.0.1 -d ../../target/web`,
    url: `http://127.0.0.1:${PORT}/index.html`,
    reuseExistingServer: !process.env.CI,
  },
})
