/* A small 3D stage: a surface of 160 by 120 points or a heap of blocks, and falling drops.
   Plain WebGL 2, no library. x goes right, y up, z towards the viewer. */
const Stage = canvas => {
const gl = canvas.getContext('webgl2', { antialias: true, alpha: false })
if (!gl) throw Error('it needs WebGL 2 for the pictures')
const COLS = 160, ROWS = 120
const calm = matchMedia('(prefers-reduced-motion:reduce)').matches

const program = (vertex, fragment) => {
  const p = gl.createProgram()
  for (const [type, text] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) {
    const s = gl.createShader(type)
    gl.shaderSource(s, '#version 300 es\nprecision highp float;' + text)
    gl.compileShader(s)
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(s))
    gl.attachShader(p, s)
  }
  gl.linkProgram(p)
  const at = {}
  for (let i = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i--;) {
    const { name } = gl.getActiveUniform(p, i)
    at[name] = gl.getUniformLocation(p, name)
  }
  return { p, at }
}

const surface = program(`
in vec2 grid;in float h;uniform mat4 view;uniform vec3 size;uniform float mid;out vec3 world;out float up;out vec2 g;
void main(){up=h;g=grid;world=vec3((grid.x-.5)*size.x,(h-mid)*size.y,(.5-grid.y)*size.z);gl_Position=view*vec4(world,1);}`, `
in vec3 world;in float up;in vec2 g;uniform float mid,shift,heat;out vec4 c;
void main(){
  vec3 n=normalize(cross(dFdx(world),dFdy(world)));if(n.y<0.)n=-n;
  float a=mid>0.?abs(up-mid)*2.:up;
  vec3 low=vec3(.075,.045,.055),red=vec3(.82,.1,.2),hot=vec3(1.,.86,.72);
  vec3 col=mix(low,red,smoothstep(.02,.55,a));col=mix(col,hot,smoothstep(.55,1.,a));
  col*=.38+.75*max(0.,dot(n,normalize(vec3(-.35,.8,.45))));
  float row=g.y*119.+shift,line=1.-smoothstep(0.,1.3,abs(fract(row/5.)-.5)*5./max(fwidth(row),.001)*.5);
  col+=line*mix(vec3(.1,.05,.06),vec3(.9,.35,.3),a)*.55;
  float front=1.-smoothstep(0.,.006,abs(g.y-.0084));col+=front*mix(red,vec3(1.),a);
  col*=1.+heat*.35;
  float fog=smoothstep(.35,1.,g.y);c=vec4(mix(col,vec3(.035,.02,.026),fog),1);}`)
const solid = program(`
in vec3 at,normal;in vec4 ink;uniform mat4 view;out vec3 n;out vec4 i;out vec3 w;
void main(){n=normal;i=ink;w=at;gl_Position=view*vec4(at,1);}`, `
in vec3 n;in vec4 i;in vec3 w;out vec4 c;
void main(){float l=.42+.7*max(0.,dot(normalize(n),normalize(vec3(-.4,.85,.5))));c=vec4(mix(i.rgb*l,i.rgb*1.35+.12,i.a),1);}`)
const drop = program(`
in vec4 d;uniform mat4 view;uniform float t;out float a;
void main(){float y=6.-mod(d.y+t*d.w,9.);gl_Position=view*vec4(d.x,y-gl_VertexID%2==0?y:y,d.z,1);
  if(gl_VertexID%2==1)gl_Position=view*vec4(d.x,y+.34*d.w*.3,d.z,1);a=float(gl_VertexID%2);}`.replace('y-gl_VertexID%2==0?y:y', 'y'), `
in float a;out vec4 c;void main(){c=vec4(vec3(.85,.07,.16)*(1.-a*.8),1);}`)

const buffer = (p, name, size, data, usage) => {
  const b = gl.createBuffer(), i = gl.getAttribLocation(p.p, name)
  gl.bindBuffer(gl.ARRAY_BUFFER, b)
  if (data) gl.bufferData(gl.ARRAY_BUFFER, data, usage ?? gl.STATIC_DRAW)
  gl.enableVertexAttribArray(i)
  gl.vertexAttribPointer(i, size, gl.FLOAT, false, 0, 0)
  return b
}
const heights = new Float32Array(COLS * ROWS), land = gl.createVertexArray()
gl.bindVertexArray(land)
buffer(surface, 'grid', 2, Float32Array.from({ length: COLS * ROWS * 2 }, (_, i) => i % 2 ? (i / 2 / COLS | 0) / (ROWS - 1) : (i / 2 % COLS) / (COLS - 1)))
const heightBuffer = buffer(surface, 'h', 1, heights, gl.DYNAMIC_DRAW)
const index = []
for (let r = 0; r < ROWS - 1; r++) for (let c = 0; c < COLS - 1; c++) {
  const i = r * COLS + c
  index.push(i, i + 1, i + COLS, i + 1, i + COLS + 1, i + COLS)
}
gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer())
gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(index), gl.STATIC_DRAW)

const heap = gl.createVertexArray()
gl.bindVertexArray(heap)
const parts = [['at', 3], ['normal', 3], ['ink', 4]].map(([name, size]) => buffer(solid, name, size, new Float32Array(size), gl.DYNAMIC_DRAW))
const rain = gl.createVertexArray(), DROPS = 260
gl.bindVertexArray(rain)
const some = Array.from({ length: DROPS }, () => [(Math.random() - .5) * 12, Math.random() * 9, (Math.random() - .5) * 8, 2.5 + Math.random() * 3])
buffer(drop, 'd', 4, new Float32Array(some.flatMap(d => [...d, ...d])))

/* Camera: goes to where a scene wants it, and follows the pointer from there */
const eye = { turn: 0, tilt: .5, far: 9, y: 0 }, goal = { ...eye }, hand = { turn: 0, tilt: 0 }
let view = new Float32Array(16), shift = 0, width = 0, height = 0
const look = () => {
  for (const k in eye) eye[k] += (goal[k] - eye[k]) * (calm ? 1 : .07)
  const a = eye.turn + hand.turn, b = Math.max(.05, Math.min(1.5, eye.tilt + hand.tilt))
  const [sa, ca, sb, cb] = [Math.sin(a), Math.cos(a), Math.sin(b), Math.cos(b)]
  // A narrow window needs more distance for the same width
  const f = 1.9, aspect = width / height, far = eye.far * Math.max(1, 1.12 / aspect)
  const n = .1, z = 60, A = (z + n) / (n - z), B = 2 * z * n / (n - z), y = -eye.y
  const X = [ca, 0, -sa], Y = [-sa * sb, cb, -ca * sb], Z = [sa * cb, sb, ca * cb]
  const m = [0, 1, 2].map(i => [X[i], Y[i], Z[i]]), t = [y * X[1], y * Y[1], y * Z[1] - far]
  view = new Float32Array([...m.flatMap(([x, u, w]) => [x * f / aspect, u * f, w * A, -w]), t[0] * f / aspect, t[1] * f, t[2] * A + B, -t[2]])
}
const project = (x, y, z) => {
  const at = i => view[i] * x + view[i + 4] * y + view[i + 8] * z + view[i + 12], w = at(3)
  return [(at(0) / w + 1) / 2 * width, (1 - at(1) / w) / 2 * height, w]
}

let held = null
canvas.addEventListener('pointerdown', e => { held = [e.clientX, e.clientY, hand.turn, hand.tilt]; canvas.setPointerCapture(e.pointerId) })
canvas.addEventListener('pointermove', e => {
  if (!held) return
  hand.turn = Math.max(-1.2, Math.min(1.2, held[2] - (e.clientX - held[0]) / 260))
  hand.tilt = held[3] + (e.clientY - held[1]) / 260
})
for (const end of ['pointerup', 'pointercancel']) canvas.addEventListener(end, () => { held = null })

/* A new row at the front, the others move back. The very first one is the wall down to the ground */
const push = (row, wall) => {
  heights.copyWithin(COLS * 2, COLS, COLS * (ROWS - 1))
  heights.set(row, COLS)
  if (wall) heights.fill(0, 0, COLS)
  else heights.set(row)
  shift = (shift + 119 - 118) % 5
}
const clear = level => heights.fill(level)

/* Triangles for a frame: boxes, and ramps between two heights */
let tri = [[], [], []]
const quad = (a, b, c, d, n, ink) => { for (const p of [a, b, c, a, c, d]) { tri[0].push(...p); tri[1].push(...n); tri[2].push(...ink) } }
const box = (x, z, w, d, y0, y1, ink, y2 = y1) => {
  const [l, r, f, b] = [x - w / 2, x + w / 2, z + d / 2, z - d / 2]
  quad([l, y1, f], [r, y2, f], [r, y2, b], [l, y1, b], [(y1 - y2) / w, 1, 0], ink)
  quad([l, y0, f], [r, y0, f], [r, y2, f], [l, y1, f], [0, 0, 1], ink)
  quad([r, y0, f], [r, y0, b], [r, y2, b], [r, y2, f], [1, 0, 0], ink)
  quad([l, y0, b], [l, y0, f], [l, y1, f], [l, y1, b], [-1, 0, 0], ink)
  quad([r, y0, b], [l, y0, b], [l, y1, b], [r, y2, b], [0, 0, -1], ink)
}

/* A line of light along one axis: 0 goes right, 1 up, 2 away from the viewer. It is dark where it
   starts and glows towards the tip. Light adds up, so a few layers make the glow */
const GLOW = [[.007, .5], [.022, .13], [.05, .05], [.09, .022]], PIECES = 24
const beam = ([x, y, z], way, long) => {
  const put = (along, a, b) => way == 0 ? [x + along, y + a, z + b] : way == 1 ? [x + a, y + along, z + b] : [x + a, y + b, z - along]
  for (const [t, power] of GLOW) {
    const ring = along => [[-t, -t], [t, -t], [t, t], [-t, t]].map(([a, b]) => put(along, a, b))
    const ink = i => { const v = (.16 + .84 * (i / PIECES) ** 1.6) * power; return [v, v * .2, v * .32, 0] }
    for (let i = 0; i < PIECES; i++) {
      const a = ring(i / PIECES * long), b = ring((i + 1) / PIECES * long)
      for (let k = 0; k < 4; k++) quad(a[k], a[(k + 1) % 4], b[(k + 1) % 4], b[k], UP, ink(i))
    }
    // A slim tip
    const foot = ring(long).map((_, k) => put(long, [-1, 1, 1, -1][k] * (t + .035), [-1, -1, 1, 1][k] * (t + .035))), tip = put(long + .3 + t, 0, 0)
    for (let k = 0; k < 4; k++) quad(foot[k], foot[(k + 1) % 4], tip, tip, UP, ink(PIECES))
  }
}
const UP = [-.4, .85, .5]

const draw = ({ kind, size = [7.6, 2.6, 6.5], mid = 0, heat = 0, drops = false, time = 0 }) => {
  const d = Math.min(2, devicePixelRatio || 1)
  width = canvas.clientWidth, height = canvas.clientHeight
  if (canvas.width != Math.round(width * d) || canvas.height != Math.round(height * d)) {
    canvas.width = Math.round(width * d)
    canvas.height = Math.round(height * d)
  }
  gl.viewport(0, 0, canvas.width, canvas.height)
  look()
  gl.enable(gl.DEPTH_TEST)
  gl.clearColor(.035, .02, .026, 1)
  gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT)
  if (kind == 'surface') {
    gl.useProgram(surface.p)
    gl.bindVertexArray(land)
    gl.bindBuffer(gl.ARRAY_BUFFER, heightBuffer)
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, heights)
    gl.uniformMatrix4fv(surface.at.view, false, view)
    gl.uniform3f(surface.at.size, ...size)
    gl.uniform1f(surface.at.mid, mid)
    gl.uniform1f(surface.at.shift, -shift)
    gl.uniform1f(surface.at.heat, heat)
    gl.drawElements(gl.TRIANGLES, index.length, gl.UNSIGNED_SHORT, 0)
  }
  if (tri[0].length) {
    if (kind == 'surface') { gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE); gl.depthMask(false) }
    gl.useProgram(solid.p)
    gl.bindVertexArray(heap)
    parts.forEach((b, i) => { gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(tri[i]), gl.DYNAMIC_DRAW) })
    gl.uniformMatrix4fv(solid.at.view, false, view)
    gl.drawArrays(gl.TRIANGLES, 0, tri[0].length / 3)
    gl.disable(gl.BLEND)
    gl.depthMask(true)
  }
  tri = [[], [], []]
  if (drops && !calm) {
    gl.useProgram(drop.p)
    gl.bindVertexArray(rain)
    gl.uniformMatrix4fv(drop.at.view, false, view)
    gl.uniform1f(drop.at.t, time)
    gl.drawArrays(gl.LINES, 0, DROPS * 2)
  }
}
return { COLS, ROWS, push, clear, box, beam, draw, project, calm,
  camera: c => { Object.assign(goal, c); hand.turn = hand.tilt = 0 } }
}
