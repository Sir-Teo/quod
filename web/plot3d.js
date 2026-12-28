// Interactive pictures in space for scenes made by quod-graphics (Scene::json with dim 3).
//
//   const p = QuodPlot3D.mount(element, scene, { control: values => scene });
//   p.update(scene); p.destroy();
//
// Needs plot.js for its style and controls. WebGL 2 is used directly. All pictures on a page
// share one drawing context, because browsers only allow about sixteen.
'use strict';
(() => {
const FAR = 3.4, HOME = { az: Math.atan2(-2.4, 1.3), el: Math.asin(1.7 / Math.hypot(1.3, 2.4, 1.7)), zoom: 1 };
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const unit = a => { const l = Math.hypot(...a) || 1; return a.map(x => x / l); };

// ---------- the shared drawing context ----------
const FACE_V = `#version 300 es
layout(location=0) in vec3 pos; layout(location=1) in vec3 nor; layout(location=2) in vec2 uv;
uniform vec3 lo, size, ratio; uniform mat3 cam; uniform vec4 fit; uniform vec2 lines;
out vec3 n, e; out vec2 g; out float h;
void main() {
  vec3 t = (pos - lo) / size;
  vec3 q = (t - 0.5) * ratio, s = cam * q;
  float w = (${FAR} - s.z) / ${FAR};
  gl_Position = vec4(s.xy * fit.xy + fit.zw * w, 1.4286 * w - 0.7286, w);
  n = nor / ratio; e = transpose(cam) * vec3(0, 0, ${FAR}) - q; g = uv * lines; h = t.z;
}`;
const FACE_F = `#version 300 es
precision highp float;
in vec3 n, e; in vec2 g; in float h;
uniform vec3 light, flat_, ramp[13]; uniform float byHeight, alpha, wide; uniform vec2 lines;
out vec4 o;
void main() {
  vec3 c = flat_;
  if (byHeight > 0.5) { float s = clamp(0.08 + 0.8 * (1.0 - h), 0.0, 1.0) * 12.0; int i = min(int(s), 11); c = mix(ramp[i], ramp[i + 1], s - float(i)); }
  float l = length(n), lit = l > 0.0 ? dot(n, light) / l * sign(dot(n, e)) : 0.4;
  lit = 0.18 + 0.82 * max(lit, 0.0);
  // the same shading as color.rs
  c = SHADE;
  vec2 r = fwidth(g), d = clamp(wide * 0.5 + 0.5 - abs(g - round(g)) / max(r, vec2(1e-9)), 0.0, 1.0) * step(0.5, lines) * step(r, vec2(0.7));
  c *= 1.0 - 0.32 * max(d.x, d.y);
  o = vec4(c, 1.0) * alpha;
}`;
const LINE_V = `#version 300 es
layout(location=0) in vec3 a; layout(location=1) in vec3 b; layout(location=2) in vec2 k;
uniform vec3 lo, size, ratio; uniform mat3 cam; uniform vec4 fit; uniform vec2 px; uniform float r;
out vec2 at; out float len;
vec4 see(vec3 p) { vec3 s = cam * (((p - lo) / size - 0.5) * ratio); s.z += 0.012; float w = (${FAR} - s.z) / ${FAR}; return vec4(s.xy * fit.xy + fit.zw * w, 1.4286 * w - 0.7286, w); }
void main() {
  vec4 p = see(a), q = see(b);
  vec2 u = p.xy / p.w * px, v = q.xy / q.w * px, d = v - u;
  len = length(d); d = len > 0.0 ? d / len : vec2(1, 0);
  float s = r + 1.0;
  at = vec2(mix(-s, len + s, k.x), (k.y * 2.0 - 1.0) * s);
  vec4 m = k.x < 0.5 ? p : q;
  gl_Position = vec4((u + d * at.x + vec2(-d.y, d.x) * at.y) / px * m.w, m.zw);
}`;
const LINE_F = `#version 300 es
precision highp float;
in vec2 at; in float len; uniform float r; uniform vec3 flat_, ring; uniform float inner, core; out vec4 o;
void main() {
  float d = length(vec2(at.x - clamp(at.x, 0.0, len), at.y)), a = clamp(r + 0.5 - d, 0.0, 1.0);
  // solid pixels first with depth, then soft edges on top without it
  if (core > 0.5 ? a < 1.0 : a <= 0.0) discard;
  o = vec4(mix(flat_, ring, clamp(d - inner + 0.5, 0.0, 1.0)), 1.0) * a;
}`;
let shared = null;
function context() {
  if (shared && !shared.gl.isContextLost()) return shared;
  const canvas = document.createElement('canvas');
  const gl = canvas.getContext('webgl2', { alpha: true, antialias: true, premultipliedAlpha: true });
  if (!gl) return null;
  const link = (v, f) => {
    const p = gl.createProgram();
    for (const [t, s] of [[gl.VERTEX_SHADER, v], [gl.FRAGMENT_SHADER, f]]) { const h = gl.createShader(t); gl.shaderSource(h, s); gl.compileShader(h); if (!gl.getShaderParameter(h, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(h)); gl.attachShader(p, h); }
    gl.linkProgram(p);
    const at = {};
    for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) { const n = gl.getActiveUniform(p, i).name; at[n.replace('[0]', '')] = gl.getUniformLocation(p, n); }
    return { p, at };
  };
  const shade = 'mix(c * (0.38 + 0.62 * lit), vec3(1.0), max(lit - 0.86, 0.0) * 0.9)';
  shared = { gl, canvas, face: link(FACE_V, FACE_F.replace('SHADE', shade)), line: link(LINE_V, LINE_F), quad: gl.createBuffer(), id: Math.random() };
  gl.bindBuffer(gl.ARRAY_BUFFER, shared.quad);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
  canvas.addEventListener('webglcontextlost', e => { e.preventDefault(); shared = null; });
  return shared;
}

function solid(host, first, opts) {
  const { el, num, linear, bytes, controls, status, watchTheme, isDark, still, sequential, fault, oops, failed, low } = window.QuodPlot;
  let scene = first, cam = { ...HOME }, W = 0, H = 0, ink = {}, dark = false, frame = 0, tween = 0, ticket = 0, hidden = new Set();
  let data = null, made = 0, seen = null, hit = null, unitScale = 1;
  const fig = el('figure', { className: 'qp' }), canvas = el('canvas', { tabIndex: 0 });
  canvas.setAttribute('role', 'application');
  canvas.style.cursor = 'grab';
  const tip = el('div', { className: 'qp-tip', hidden: true }), stage = el('div', { className: 'qp-stage' }, canvas, tip);
  const title = el('div', { className: 'qp-title' }), legend = el('div', { className: 'qp-legend' });
  const btn = (t, label, f) => { const b = el('button', { type: 'button', textContent: t, title: label }); b.setAttribute('aria-label', label); b.addEventListener('click', f); return b; };
  const back = btn('Reset', 'Reset the view', () => go(HOME));
  back.className = 'last';
  const bar = el('div', { className: 'qp-bar' }, btn('+', 'Zoom in', () => go({ ...cam, zoom: cam.zoom * 1.35 })), btn('−', 'Zoom out', () => go({ ...cam, zoom: cam.zoom / 1.35 })), btn('From above', 'Look straight down', () => go({ ...cam, az: -Math.PI / 2, el: Math.PI / 2 })), back, btn('Save image', 'Save as a PNG image', save));
  let stat = el('div'), ctl = null;
  const warn = oops();
  fig.append(title, legend, stage, warn.n, bar);
  host.append(fig);
  const g = canvas.getContext('2d');

  // ---------- geometry ----------
  function unpack() {
    data = {
      surfaces: scene.surfaces.map(s => ({ ...s, pos: new Float32Array(bytes(s.pos).buffer), nor: new Int8Array(bytes(s.nor).buffer), uv: new Uint16Array(bytes(s.uv).buffer), idx: s.wide ? new Uint32Array(bytes(s.idx).buffer) : new Uint16Array(bytes(s.idx).buffer) })),
    };
    seen = null;
  }
  const free = d => { const c = shared; if (c && made === c.id) for (const o of d.gpu) { c.gl.deleteVertexArray(o.vao); o.bufs.forEach(b => c.gl.deleteBuffer(b)); } made = 0; };
  function upload(c) {
    const { gl } = c;
    data.gpu = [];
    const buf = (d, t = gl.ARRAY_BUFFER) => { const b = gl.createBuffer(); gl.bindBuffer(t, b); gl.bufferData(t, d, gl.STATIC_DRAW); return b; };
    for (const s of data.surfaces) {
      const vao = gl.createVertexArray();
      gl.bindVertexArray(vao);
      const bufs = [buf(s.pos)];
      gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 0, 0);
      bufs.push(buf(s.nor));
      gl.vertexAttribPointer(1, 3, gl.BYTE, true, 0, 0);
      bufs.push(buf(s.uv));
      gl.vertexAttribPointer(2, 2, gl.UNSIGNED_SHORT, true, 0, 0);
      for (let i = 0; i < 3; i++) gl.enableVertexAttribArray(i);
      bufs.push(buf(s.idx, gl.ELEMENT_ARRAY_BUFFER));
      data.gpu.push({ vao, bufs, n: s.idx.length, kind: s.wide ? gl.UNSIGNED_INT : gl.UNSIGNED_SHORT, s });
    }
    const strokes = (segs, c, r) => {
      const vao = gl.createVertexArray();
      gl.bindVertexArray(vao);
      const b = buf(new Float32Array(segs));
      for (const i of [0, 1]) { gl.vertexAttribPointer(i, 3, gl.FLOAT, false, 24, 12 * i); gl.enableVertexAttribArray(i); gl.vertexAttribDivisor(i, 1); }
      gl.bindBuffer(gl.ARRAY_BUFFER, shared.quad);
      gl.vertexAttribPointer(2, 2, gl.FLOAT, false, 0, 0);
      gl.enableVertexAttribArray(2);
      data.gpu.push({ vao, bufs: [b], n: segs.length / 6, line: true, c, r });
    };
    for (const q of scene.curves) { const s = []; for (const p of q.p) for (let i = 0; i + 5 < p.length; i += 3) s.push(p[i], p[i + 1], p[i + 2], p[i + 3], p[i + 4], p[i + 5]); if (s.length) strokes(s, q.c, 0); }
    for (const q of scene.points) { const s = []; for (let i = 0; i < q.p.length; i += 3) s.push(q.p[i], q.p[i + 1], q.p[i + 2], q.p[i], q.p[i + 1], q.p[i + 2]); if (s.length) strokes(s, q.c, 1); }
    gl.bindVertexArray(null);
    made = c.id;
  }
  const size = () => scene.hi.map((v, k) => v - scene.lo[k]);
  function axesOf(c) {
    const d = [Math.cos(c.el) * Math.cos(c.az), Math.cos(c.el) * Math.sin(c.az), Math.sin(c.el)], r = [-Math.sin(c.az), Math.cos(c.az), 0];
    return { d, r, u: [d[1] * r[2] - d[2] * r[1], d[2] * r[0] - d[0] * r[2], d[0] * r[1] - d[1] * r[0]] };
  }
  const inBox = p => p.map((v, k) => ((v - scene.lo[k]) / (scene.hi[k] - scene.lo[k]) - 0.5) * scene.ratio[k]);
  const see = (q, a) => { const z = dot(q, a.d), k = FAR / (FAR - z); return [dot(q, a.r) * k, dot(q, a.u) * k, z]; };
  const corners = [...Array(8).keys()].map(i => [0, 1, 2].map(k => (i >> k & 1) - 0.5));
  /** One scale that keeps the box in view while it turns, and the middle of the picture. */
  function measure() {
    const bound = c => { const a = axesOf(c); let b = [9, -9, 9, -9]; for (const q of corners) { const s = see(q.map((v, k) => v * scene.ratio[k]), a); b = [Math.min(b[0], s[0]), Math.max(b[1], s[0]), Math.min(b[2], s[1]), Math.max(b[3], s[1])]; } return b; };
    const mx = scene.axes ? 46 : 14, my = scene.axes ? 30 : 14;
    let k = Infinity;
    for (let i = 0; i < 16; i++) { const b = bound({ az: HOME.az + i * Math.PI / 8, el: HOME.el }); k = Math.min(k, (W - 2 * mx) / (b[1] - b[0]), (H - 2 * my) / (b[3] - b[2])); }
    const b = bound(HOME);
    unitScale = Math.min(k * 1.08, (W - 2 * mx) / (b[1] - b[0]), (H - 2 * my) / (b[3] - b[2]));
    unitScale = Math.max(unitScale, 20);
  }
  function view() {
    const a = axesOf(cam), k = unitScale * cam.zoom;
    let b = [9, -9];
    for (const q of corners) { const s = see(q.map((v, j) => v * scene.ratio[j]), a); b = [Math.min(b[0], s[1]), Math.max(b[1], s[1])]; }
    const cy = H / 2 + k * (b[0] + b[1]) / 2;
    return { a, k, cx: W / 2, cy, to: p => { const s = see(inBox(p), a); return [W / 2 + k * s[0], cy - k * s[1], s[2]]; } };
  }

  // ---------- painting ----------
  const rgb = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16) / 255);
  const paint = c => typeof c === 'number' ? ink.s[c % 8] : typeof c === 'string' && c[0] === '#' ? c : ink.ink;
  function palette() {
    const s = getComputedStyle(fig), q = document.createElement('canvas').getContext('2d');
    const v = n => { q.fillStyle = '#888'; q.fillStyle = s.getPropertyValue(n).trim(); return q.fillStyle; };
    ink = { bg: v('--qbg'), ink: v('--qink'), dim: v('--qdim'), grid: v('--qgrid'), axis: v('--qaxis'), s: [...Array(8).keys()].map(i => v(`--q${i}`)), font: s.fontFamily };
    dark = isDark(fig);
  }
  function layout() {
    W = Math.max(200, stage.clientWidth || host.clientWidth || 640);
    H = Math.round(opts.height || Math.min(520, Math.max(260, W * (W < 480 ? 0.9 : 0.68))));
    if (low()) H = Math.min(H, low());
    const dpr = Math.min(window.devicePixelRatio || 1, 2.5);
    canvas.width = Math.round(W * dpr);
    canvas.height = Math.round(H * dpr);
    canvas.style.height = `${H}px`;
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    measure();
    seen = null;
  }
  const draw = () => { if (!frame) frame = requestAnimationFrame(() => { frame = 0; render(); }); };
  function render() {
    if (!W) return;
    const v = view();
    g.clearRect(0, 0, W, H);
    g.fillStyle = ink.bg;
    g.fillRect(0, 0, W, H);
    if (scene.axes) walls(v);
    solids(v);
    if (scene.axes) names(v);
    if (hit) { const [x, y] = v.to(hit); g.beginPath(); g.arc(x, y, 4.5, 0, 7); g.fillStyle = ink.ink; g.strokeStyle = ink.bg; g.lineWidth = 2; g.fill(); g.stroke(); }
    const off = ['az', 'el', 'zoom'].every(k => Math.abs(cam[k] - HOME[k]) < 1e-6);
    if (off && document.activeElement === back) canvas.focus({ preventScroll: true }); // it is about to go
    back.disabled = off;
  }
  const ticksOf = a => linear(scene.lo[a], scene.hi[a], (a === 2 ? 4 : 5) * (W < 420 ? 0.7 : 1));
  function walls({ a, to }) {
    const { lo, hi } = scene, edges = new Path2D(), grid = new Path2D();
    const seg = (path, p, q) => { p = to(p); q = to(q); path.moveTo(p[0], p[1]); path.lineTo(q[0], q[1]); };
    for (let k = 0; k < 3; k++) {
      const p = (k + 1) % 3, q = (k + 2) % 3, at = a.d[k] < 0 ? hi[k] : lo[k];
      const mk = (x, y) => { const r = []; r[k] = at; r[p] = x; r[q] = y; return r; };
      for (const [x] of ticksOf(p)) if (x >= lo[p] && x <= hi[p]) seg(grid, mk(x, lo[q]), mk(x, hi[q]));
      for (const [y] of ticksOf(q)) if (y >= lo[q] && y <= hi[q]) seg(grid, mk(lo[p], y), mk(hi[p], y));
      const c = [mk(lo[p], lo[q]), mk(hi[p], lo[q]), mk(hi[p], hi[q]), mk(lo[p], hi[q])];
      c.forEach((r, i) => seg(edges, r, c[(i + 1) % 4]));
    }
    g.lineWidth = 1;
    g.strokeStyle = ink.grid;
    g.stroke(grid);
    g.strokeStyle = ink.axis;
    g.stroke(edges);
  }
  function names({ to, a }) {
    const { lo, hi } = scene, mid = to(lo.map((v, k) => (v + hi[k]) / 2));
    g.textBaseline = 'middle';
    const taken = [];
    const clash = b => taken.some(t => b[0] < t[2] && t[0] < b[2] && b[1] < t[3] && t[1] < b[3]);
    for (let k = 0; k < 3; k++) {
      // an axis seen end on has no room for numbers
      if (Math.abs(a.d[k]) > 0.985) continue;
      const p = (k + 1) % 3, q = (k + 2) % 3;
      let edge = null;
      const pick = side => { let best = -Infinity; for (let i = 0; i < 4; i++) { const v = []; v[p] = i & 1 ? hi[p] : lo[p]; v[q] = i & 2 ? hi[q] : lo[q]; v[k] = (lo[k] + hi[k]) / 2; const s = to(v), r = k === 2 ? -s[0] * side : s[1]; if (r > best) { best = r; edge = v; } } };
      pick(1);
      // upright numbers move to the other side when another axis is in the way
      if (k === 2 && ticksOf(2).some(([x]) => { const r = [...edge]; r[2] = x; const c = to(r); return clash([c[0] - 40, c[1] - 7, c[0] - 2, c[1] + 7]); })) pick(-1);
      const m = to(edge), e0 = [...edge], e1 = [...edge];
      e0[k] = lo[k];
      e1[k] = hi[k];
      const u = to(e0), v = to(e1), l = Math.hypot(v[0] - u[0], v[1] - u[1]) || 1;
      let nx = -(v[1] - u[1]) / l, ny = (v[0] - u[0]) / l;
      if (nx * (m[0] - mid[0]) + ny * (m[1] - mid[1]) < 0) { nx = -nx; ny = -ny; }
      g.textAlign = nx < -0.35 ? 'right' : nx > 0.35 ? 'left' : 'center';
      g.font = `12px ${ink.font}`;
      g.strokeStyle = ink.axis;
      let far = 0, last = null;
      for (const [x, s] of ticksOf(k)) {
        if (x < lo[k] || x > hi[k]) continue;
        const r = [...edge];
        r[k] = x;
        const c = to(r), w = g.measureText(s).width;
        g.lineWidth = 1;
        g.beginPath(); g.moveTo(c[0], c[1]); g.lineTo(c[0] + 4 * nx, c[1] + 4 * ny); g.stroke();
        const at = [c[0] + 9 * nx, c[1] + 10 * ny];
        const x0 = at[0] - (g.textAlign === 'right' ? w : g.textAlign === 'center' ? w / 2 : 0), rect = [x0 - 2, at[1] - 7, x0 + w + 2, at[1] + 7];
        if (clash(rect)) continue;
        if (last && Math.abs(at[0] - last[0]) < (w + last[2]) / 2 + 5 && Math.abs(at[1] - last[1]) < 13) continue;
        last = [...at, w];
        taken.push(rect);
        far = Math.max(far, w);
        g.lineWidth = 3;
        g.strokeStyle = ink.bg;
        g.strokeText(s, ...at);
        g.strokeStyle = ink.axis;
        g.fillStyle = ink.dim;
        g.fillText(s, ...at);
      }
      const z = 16 + far * Math.abs(nx) + 10 * Math.abs(ny), s = scene.labels[k];
      if (s) {
        g.font = `600 13px ${ink.font}`;
        const w = g.measureText(s).width, x = m[0] + z * nx, lx = g.textAlign === 'left' ? [2, W - w - 2] : g.textAlign === 'right' ? [w + 2, W - 2] : [w / 2 + 2, W - w / 2 - 2];
        g.fillStyle = ink.ink;
        g.lineWidth = 3;
        g.strokeStyle = ink.bg;
        const at = [Math.min(Math.max(x, lx[0]), lx[1]), Math.min(m[1] + z * ny, H - 8)];
        g.strokeText(s, ...at);
        g.fillText(s, ...at);
      }
    }
    g.textBaseline = 'alphabetic';
  }
  function solids({ a, k, cy }) {
    const c = context();
    if (!c) { g.fillStyle = ink.dim; g.font = `13px ${ink.font}`; g.textAlign = 'center'; g.fillText('This browser can’t draw 3D pictures (WebGL 2 is off).', W / 2, H / 2, W - 20); return; }
    if (made !== c.id) upload(c);
    const { gl } = c, w = canvas.width, h = canvas.height, dpr = w / W;
    if (c.canvas.width < w) c.canvas.width = w;
    if (c.canvas.height < h) c.canvas.height = h;
    gl.viewport(0, 0, w, h);
    gl.enable(gl.SCISSOR_TEST);
    gl.scissor(0, 0, w, h);
    gl.clearColor(0, 0, 0, 0);
    gl.depthMask(true);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.enable(gl.DEPTH_TEST);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    const light = unit([0, 1, 2].map(i => 0.62 * a.d[i] + 0.62 * a.u[i] - 0.45 * a.r[i]));
    const m = [0, 1, 2].flatMap(i => [a.r[i], a.u[i], a.d[i]]);
    const use = p => {
      gl.useProgram(p.p);
      gl.uniform3fv(p.at.lo, scene.lo);
      gl.uniform3fv(p.at.size, size());
      gl.uniform3fv(p.at.ratio, scene.ratio);
      gl.uniformMatrix3fv(p.at.cam, false, m);
      gl.uniform4f(p.at.fit, 2 * k / W, 2 * k / H, 0, 1 - 2 * cy / H);
      return p.at;
    };
    const face = o => {
      const u = use(c.face), s = o.s, tall = s.c === 'height';
      gl.uniform3fv(u.light, light);
      gl.uniform1f(u.byHeight, tall ? 1 : 0);
      gl.uniform3fv(u.flat_, tall ? [1, 1, 1] : rgb(paint(s.c)));
      gl.uniform3fv(u.ramp, [...Array(13).keys()].flatMap(i => sequential(i / 12, false).map(x => x / 255)));
      gl.uniform2fv(u.lines, s.lines);
      gl.uniform1f(u.alpha, s.a);
      gl.uniform1f(u.wide, 0.7 * dpr);
      gl.bindVertexArray(o.vao);
      gl.drawElements(gl.TRIANGLES, o.n, o.kind, 0);
    };
    const shown = data.gpu.filter(o => !(typeof (o.s ? o.s.c : o.c) === 'number' && hidden.has(o.s ? o.s.c : o.c)));
    shown.filter(o => o.s && o.s.a >= 1).forEach(face);
    for (const o of shown.filter(o => o.line)) {
      const u = use(c.line), r = (o.r ? 4.5 : 1.25) * dpr;
      gl.uniform2f(u.px, w / 2, h / 2);
      gl.uniform1f(u.r, r);
      gl.uniform1f(u.inner, o.r ? 3.4 * dpr : 1e3);
      gl.uniform3fv(u.flat_, rgb(paint(o.c)));
      gl.uniform3fv(u.ring, rgb(ink.bg));
      gl.bindVertexArray(o.vao);
      gl.uniform1f(u.core, 1);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, o.n);
      gl.uniform1f(u.core, 0);
      gl.depthMask(false);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, o.n);
      gl.depthMask(true);
    }
    gl.depthMask(false);
    shown.filter(o => o.s && o.s.a < 1).forEach(face);
    gl.bindVertexArray(null);
    g.drawImage(c.canvas, 0, c.canvas.height - h, w, h, 0, 0, W, H);
  }

  // ---------- reading a place on the surface ----------
  function pick(px, py) {
    const v = view();
    if (!seen) seen = data.surfaces.map(s => { const n = s.pos.length / 3, q = new Float32Array(n * 3); for (let i = 0; i < n; i++) { const t = v.to([s.pos[3 * i], s.pos[3 * i + 1], s.pos[3 * i + 2]]); q[3 * i] = t[0]; q[3 * i + 1] = t[1]; q[3 * i + 2] = t[2]; } return q; });
    let best = -Infinity, out = null;
    data.surfaces.forEach((s, j) => {
      if (typeof s.c === 'number' && hidden.has(s.c)) return;
      const q = seen[j], d = s.idx;
      for (let i = 0; i < d.length; i += 3) {
        const a = 3 * d[i], b = 3 * d[i + 1], c = 3 * d[i + 2];
        const ax = q[a] - px, ay = q[a + 1] - py, bx = q[b] - px, by = q[b + 1] - py, cx = q[c] - px, cy = q[c + 1] - py;
        const u = bx * cy - by * cx, w = cx * ay - cy * ax, t = ax * by - ay * bx;
        if (!((u >= 0 && w >= 0 && t >= 0) || (u <= 0 && w <= 0 && t <= 0))) continue;
        const m = u + w + t;
        if (!m) continue;
        const z = (u * q[a + 2] + w * q[b + 2] + t * q[c + 2]) / m;
        if (z > best) { best = z; out = [0, 1, 2].map(k => (u * s.pos[a + k] + w * s.pos[b + k] + t * s.pos[c + k]) / m); }
      }
    });
    for (const o of scene.points) for (let i = 0; i < o.p.length; i += 3) { const p = [o.p[i], o.p[i + 1], o.p[i + 2]], s = v.to(p); if (Math.hypot(s[0] - px, s[1] - py) < 10 && s[2] > best - 0.03) { best = s[2]; out = p; out.exact = true; } }
    return out;
  }
  function point(px, py) {
    hit = pick(px, py);
    tip.hidden = !hit;
    if (hit) {
      const d = hit.exact ? 6 : 3;
      tip.replaceChildren(...['x', 'y', 'z'].map((n, k) => el('div', {}, el('span', { textContent: scene.labels[k] || n }), el('b', { textContent: num(hit[k], d) }))));
      const w = tip.offsetWidth, h = tip.offsetHeight;
      tip.style.transform = `translate(${px + 16 + w < W ? px + 16 : px - 16 - w}px,${Math.min(Math.max(py - h - 10, 2), H - h - 2)}px)`;
    }
    draw();
  }
  const leave = () => { if (hit) { hit = null; tip.hidden = true; draw(); } };

  // ---------- turning ----------
  function set(c) {
    cam = { az: c.az, el: Math.min(Math.max(c.el, -Math.PI / 2), Math.PI / 2), zoom: Math.min(Math.max(c.zoom, 0.4), 12) };
    seen = null;
    hit = null;
    tip.hidden = true;
    draw();
  }
  function go(to) {
    cancelAnimationFrame(tween);
    const from = cam, t0 = performance.now(), dur = still() ? 0 : 260;
    const turn = ((to.az - from.az) % (2 * Math.PI) + 3 * Math.PI) % (2 * Math.PI) - Math.PI;
    const run = t => {
      const s = dur ? Math.min((t - t0) / dur, 1) : 1, e = 1 - (1 - s) ** 3;
      set(s < 1 ? { az: from.az + turn * e, el: from.el + (to.el - from.el) * e, zoom: from.zoom * (to.zoom / from.zoom) ** e } : { ...to });
      if (s < 1) tween = requestAnimationFrame(run);
    };
    if (dur) tween = requestAnimationFrame(run); else run(t0);
  }
  const pos = e => { const r = canvas.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
  const fingers = new Map();
  let grip = null, moved = false;
  canvas.addEventListener('pointerdown', e => { cancelAnimationFrame(tween); fingers.set(e.pointerId, pos(e)); moved = false; canvas.setPointerCapture(e.pointerId); if (fingers.size === 2) { const [a, b] = [...fingers.values()]; grip = Math.hypot(a[0] - b[0], a[1] - b[1]); } });
  canvas.addEventListener('pointermove', e => {
    const p = pos(e), q = fingers.get(e.pointerId);
    if (!q) { point(...p); return; }
    if (!moved && Math.hypot(p[0] - q[0], p[1] - q[1]) < 4) return;
    moved = true;
    canvas.style.cursor = 'grabbing';
    const f = fingers.size === 2 ? 0.5 : 1, s = f * Math.PI / Math.min(W, 500);
    let { zoom } = cam;
    fingers.set(e.pointerId, p);
    if (fingers.size === 2 && grip) { const [a, b] = [...fingers.values()], d = Math.hypot(a[0] - b[0], a[1] - b[1]); zoom *= d / grip; grip = d; }
    set({ az: cam.az - (p[0] - q[0]) * s, el: cam.el + (p[1] - q[1]) * s, zoom });
  });
  const up = e => { fingers.delete(e.pointerId); grip = null; canvas.style.cursor = 'grab'; if (e.type === 'pointercancel') leave(); else if (!moved) point(...pos(e)); };
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', up);
  canvas.addEventListener('pointerleave', e => { if (e.pointerType !== 'touch' && !fingers.size) leave(); });
  canvas.addEventListener('dblclick', () => go(HOME));
  canvas.addEventListener('wheel', e => {
    if (!e.ctrlKey && !e.metaKey) return;
    e.preventDefault();
    set({ ...cam, zoom: cam.zoom * Math.exp(-Math.max(-60, Math.min(60, e.deltaY)) * 0.004) });
  }, { passive: false });
  canvas.addEventListener('keydown', e => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const s = Math.PI / 24, d = { ArrowLeft: [-s, 0], ArrowRight: [s, 0], ArrowUp: [0, s], ArrowDown: [0, -s] }[e.key];
    if (d) set({ ...cam, az: cam.az + d[0], el: cam.el + d[1] });
    else if (e.key === '+' || e.key === '=') go({ ...cam, zoom: cam.zoom * 1.35 });
    else if (e.key === '-') go({ ...cam, zoom: cam.zoom / 1.35 });
    else if (e.key === '0' || e.key === 'Home') go(HOME);
    else if (e.key === 'Escape') leave();
    else return;
    e.preventDefault();
  });

  function around() {
    title.textContent = scene.title;
    title.hidden = !scene.title;
    legend.hidden = scene.legend.length < 2;
    legend.replaceChildren(...scene.legend.map(([c, n]) => {
      const i = el('i');
      i.style.setProperty('--c', `var(--q${c % 8})`);
      const b = el('button', { type: 'button', title: 'Show or hide' }, i, n);
      b.setAttribute('aria-pressed', !hidden.has(c));
      b.addEventListener('click', () => { hidden.has(c) ? hidden.delete(c) : hidden.add(c); b.setAttribute('aria-pressed', !hidden.has(c)); leave(); draw(); });
      return b;
    }));
    const st = status(scene);
    stat.replaceWith(st);
    stat = st;
    fig.append(st);
    const r = scene.labels.map((n, k) => `${n || 'xyz'[k]} from ${num(scene.lo[k], 3)} to ${num(scene.hi[k], 3)}`).join(', ');
    canvas.setAttribute('aria-label', `${scene.title || scene.source || '3D picture'}. ${r}. ${scene.reason}. Use the arrow keys to turn it, plus and minus to zoom.`);
  }
  function build() {
    if (ctl) ctl.remove();
    ctl = controls(scene, async v => {
      if (!opts.control) return;
      const n = ++ticket;
      try { const s = await opts.control(v); if (n === ticket) take(s); } catch (e) { if (n === ticket) warn.say(failed(e)); }
    });
    if (ctl) stage.after(ctl);
  }
  function take(s) {
    const why = fault(s) || (s.dim === 3 ? '' : 'it is a flat picture');
    if (why) throw Error(why);
    const old = scene, was = data;
    scene = s;
    try { unpack(); } catch (e) { scene = old; data = was; throw Error('its data is damaged'); }
    free(was);
    warn.say('');
    hit = null;
    tip.hidden = true;
    measure();
    around();
    draw();
  }
  function save() {
    leave();
    render();
    canvas.toBlob(b => { const a = el('a', { href: URL.createObjectURL(b), download: 'quod-plot.png' }); a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1000); });
  }
  unpack();
  build();
  palette();
  layout();
  around();
  render();
  const ro = new ResizeObserver(() => { const w = stage.clientWidth; if (w && Math.abs(w - W) > 0.5) { layout(); render(); } });
  ro.observe(stage);
  const unwatch = watchTheme(() => { palette(); draw(); }, () => { palette(); render(); });
  return {
    complain: warn.say,
    update(s) { ticket++; cancelAnimationFrame(tween); try { take(s); hidden.clear(); cam = { ...HOME }; build(); around(); } catch (e) { warn.say(failed(e)); } },
    destroy() { ticket++; ro.disconnect(); unwatch(); cancelAnimationFrame(frame); cancelAnimationFrame(tween); free(data); fig.remove(); },
  };
}
window.QuodPlot3D = { solid, mount: window.QuodPlot.mount };
})();
