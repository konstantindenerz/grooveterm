// Makes the icons the page wears with a light case, from icon.svg and the colours of the themes.
// A dark case keeps the amber icon: its own colours would be lost on a dark line of tabs.
//
//   node crates/web/icons.mjs
//
// It writes icon-<case>.svg for the tab and icon-180-<case>.png for the home screen of a phone into
// the page, and test.mjs checks that they are what this makes.
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { crc32, deflateSync } from 'node:zlib'

const HERE = dirname(fileURLToPath(import.meta.url)), THEMES = join(HERE, '../rack/themes'), PAGE = join(HERE, 'page')
// Light, face, shade and ink of icon.svg
const AMBER = ['#ffd07a', '#f59a23', '#b3620c', '#1e1204']
// The face is 16 cells wide. On the home screen a cell is 8 pixels, with the ink around it
const SIZE = 180, CELL = 8, EDGE = (SIZE - 16 * CELL) / 2

const rgb = colour => [1, 3, 5].map(i => parseInt(colour.slice(i, i + 2), 16))
const mix = (a, b, by) => '#' + rgb(a).map((v, i) => Math.round(v + (rgb(b)[i] - v) * by).toString(16).padStart(2, '0')).join('')
/* The keys of a theme file. A list of colours becomes an array */
const theme = text => Object.fromEntries([...text.matchAll(/^(\w+) = (.+)$/gm)].map(([, key, value]) =>
  [key, value.startsWith('[') ? value.match(/#\w{6}/g) : value.replace(/"/g, '')]))
/* The lit cap of a knob, the face or the panel, the low end of the panel towards the ink, the ink */
const colours = t => [t.cap[0], t.face ?? t.panel[0], mix(t.panel[1], t.ink, .3), t.ink]

const chunk = (name, data) => {
  const body = Buffer.concat([Buffer.from(name, 'latin1'), data]), out = Buffer.alloc(body.length + 8)
  out.writeUInt32BE(data.length)
  body.copy(out, 4)
  out.writeUInt32BE(crc32(body), body.length + 4)
  return out
}
/* A picture without alpha. Every line starts with a zero: it is stored as it is */
const png = at => {
  const lines = Buffer.alloc(SIZE * (SIZE * 3 + 1)), head = Buffer.alloc(13)
  for (let y = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++) lines.set(rgb(at(x, y)), y * (SIZE * 3 + 1) + 1 + x * 3)
  head.writeUInt32BE(SIZE)
  head.writeUInt32BE(SIZE, 4)
  head.set([8, 2], 8)
  return Buffer.concat([Buffer.from('\x89PNG\r\n\x1a\n', 'latin1'), chunk('IHDR', head), chunk('IDAT', deflateSync(lines, { level: 9 })), chunk('IEND', Buffer.alloc(0))])
}

/* Every light case with its four colours and its two files */
export const icons = () => {
  const amber = readFileSync(join(PAGE, 'icon.svg'), 'utf8')
  const cells = [...amber.matchAll(/<rect x="(\d+)" y="(\d+)" width="(\d+)" height="1" fill="(#\w{6})"/g)]
  const light = readdirSync(THEMES).sort().map(file => theme(readFileSync(join(THEMES, file), 'utf8'))).filter(t => t.dark != 'true')
  return light.map(t => {
    const worn = colours(t), wear = colour => worn[AMBER.indexOf(colour)]
    const grid = Array.from({ length: 16 }, () => Array(16).fill(worn[3]))
    for (const [, x, y, width, colour] of cells) grid[y].fill(wear(colour), +x, +x + +width)
    const inside = v => v >= EDGE && v < SIZE - EDGE
    return {
      name: t.name,
      colours: worn,
      svg: amber.replace(/#\w{6}/g, wear),
      png: png((x, y) => inside(x) && inside(y) ? grid[(y - EDGE) / CELL | 0][(x - EDGE) / CELL | 0] : worn[3]),
    }
  })
}

if (process.argv[1] == fileURLToPath(import.meta.url)) for (const { name, colours, svg, png } of icons()) {
  writeFileSync(join(PAGE, `icon-${name}.svg`), svg)
  writeFileSync(join(PAGE, `icon-180-${name}.png`), png)
  console.log(name, ...colours)
}
