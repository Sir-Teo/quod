// Interactive 2D pictures for scenes made by quod-graphics (Scene::json).
//
//   const p = QuodPlot.mount(element, scene, {
//     resample: ({ x, y, width, height }) => scene,   // new scene for a panned or zoomed view; may return a promise
//     control:  values => scene,                      // new scene after a slider moved: { a: 1.5, ... }
//   });
//   p.update(scene); p.destroy();
//
// Solid scenes (dim 3) are handed to plot3d.js. Damaged scenes and failed callbacks give a
// plain message, never an exception. No libraries.
'use strict';
(() => {
const el = (tag, props = {}, ...kids) => { const n = Object.assign(document.createElement(tag), props); n.append(...kids.filter(k => k != null)); return n; };
const CSS = `
.qp{--q0:var(--s1,#257de0);--q1:var(--s2,#f47230);--q2:var(--s3,#00b894);--q3:var(--s4,#f2a600);--q4:var(--s5,#ee7fac);--q5:var(--s6,#008a17);--q6:var(--s7,#6a4ce2);--q7:var(--s8,#ec4647);
--qbg:var(--page,#fff);--qink:var(--ink,#191919);--qdim:var(--dim,#5f5f5f);--qgrid:var(--rule,#e7e7e7);--qaxis:var(--axis,#a8a8a8);
margin:0;background:var(--qbg);color:var(--qink);font:14px/1.45 var(--ui,system-ui,-apple-system,"Segoe UI",Roboto,sans-serif);position:relative}
.qp *{box-sizing:border-box}
.qp-title{font-weight:600;font-size:15px;margin:0 0 4px}
.qp-legend{display:flex;flex-wrap:wrap;gap:2px 16px;margin:0 0 6px}
.qp-legend button{display:inline-flex;align-items:center;gap:7px;font:inherit;color:inherit;background:none;border:0;padding:5px 0;cursor:pointer;min-height:28px;text-align:left}
.qp-legend i{flex:none;width:16px;height:3px;border-radius:2px;background:var(--c)}
.qp-legend i,.qp-tip i,.qp-points i{forced-color-adjust:none}
.qp-legend i.d1{background:repeating-linear-gradient(90deg,var(--c) 0 5px,transparent 5px 8px);width:21px}
.qp-legend i.d2{background:repeating-linear-gradient(90deg,var(--c) 0 3px,transparent 3px 6px);width:21px}
.qp-legend i.d3{background:repeating-linear-gradient(90deg,var(--c) 0 7px,transparent 7px 9px,var(--c) 9px 12px,transparent 12px 14px);width:26px}
.qp-legend button[aria-pressed=false]{color:var(--qdim);text-decoration:line-through}
.qp-legend button[aria-pressed=false] i{opacity:.3}
.qp-stage{position:relative;touch-action:pan-y}
.qp-stage canvas{display:block;width:100%;border-radius:2px;cursor:crosshair;outline-offset:2px}
.qp-stage canvas.drag{cursor:grabbing}
.qp-stage.busy canvas{opacity:.85}
.qp-tip{position:absolute;left:0;top:0;pointer-events:none;background:var(--qbg);border:1px solid var(--qaxis);border-radius:4px;padding:5px 9px;font-size:13px;line-height:1.4;max-width:min(280px,80%);font-variant-numeric:tabular-nums;box-shadow:0 1px 6px rgba(0,0,0,.12)}
.qp-tip div{display:flex;align-items:center;gap:7px}
.qp-tip i{flex:none;width:12px;height:3px;border-radius:2px;background:var(--c)}
.qp-tip b{font-weight:600}
.qp-tip span{color:var(--qdim)}
.qp-bar{display:flex;flex-wrap:wrap;gap:2px;align-items:center;margin:6px 0 0 -8px}
.qp-bar button,.qp-bar summary{font:inherit;font-size:14px;color:var(--qdim);background:none;border:0;border-radius:6px;min-width:36px;height:34px;padding:0 10px;cursor:pointer}
.qp-bar button:hover{color:var(--qink);background:color-mix(in srgb,var(--qink) 7%,transparent)}
.qp-bar button:disabled{visibility:hidden}
.qp-bar .zoom{font-size:20px;line-height:1}
.qp-bar .last{order:1}
.qp-controls{display:grid;gap:8px;margin:10px 0 0;max-width:460px}
.qp-controls label{display:grid;grid-template-columns:minmax(2.5em,auto) 1fr 4.5em;gap:12px;align-items:center}
.qp-controls input[type=range]{width:100%;min-height:24px;margin:0;accent-color:var(--q0)}
.qp-controls select{font:inherit;color:inherit;background:var(--qbg);border:1px solid var(--qaxis);border-radius:4px;padding:5px 8px;justify-self:start}
.qp-controls output{font-variant-numeric:tabular-nums}
.qp-oops{margin:8px 0 0;font-size:13px;max-width:68ch;border-left:3px solid var(--q7);padding:2px 0 2px 10px}
.qp-oops[hidden]{display:none}
.qp-status{margin:10px 0 0;color:var(--qdim);max-width:68ch;font-size:13px}
.qp-status strong{color:var(--qink);font-weight:600}
.qp-status ul{margin:4px 0 0;padding:0 0 0 1.2em}
.qp-status p{margin:0}
.qp details{font-size:14px;border-top:1px solid var(--qgrid)}
.qp-status+details,.qp-bar+details{margin-top:12px}
.qp details[open]{padding-bottom:10px}
.qp summary{display:flex;align-items:center;justify-content:space-between;min-height:36px;cursor:pointer;color:var(--qdim);list-style:none}
.qp summary::-webkit-details-marker{display:none}
.qp summary::after{content:"";width:7px;height:7px;margin-right:4px;border:solid;border-width:0 1.5px 1.5px 0;transform:translateY(-2px) rotate(45deg)}
.qp details[open]>summary::after{transform:translateY(2px) rotate(225deg)}
.qp summary:hover{color:var(--qink)}
.qp-points{list-style:none;margin:4px 0 0;padding:0}
.qp-points button{font:inherit;color:inherit;background:none;border:0;padding:4px 0;text-align:left;cursor:pointer;display:flex;gap:8px;align-items:baseline}
.qp-points button:hover{text-decoration:underline;text-underline-offset:3px}
.qp-points i{flex:none;width:8px;height:8px;border-radius:50%;background:var(--c);align-self:center}
.qp-points span{color:var(--qdim)}
.qp-scroll{overflow-x:auto}
.qp table{border-collapse:collapse;margin:6px 0 0;font-variant-numeric:tabular-nums}
.qp th,.qp td{text-align:right;padding:3px 14px 3px 0;border-bottom:1px solid var(--qgrid);font-weight:400}
.qp th{color:var(--qdim)}
.qp-sr{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}
.qp :focus-visible{outline:2px solid var(--q0);outline-offset:2px;border-radius:2px}
@media(prefers-color-scheme:dark){:root:not([data-theme=light]) .qp{--q0:var(--s1,#338ced);--q1:var(--s2,#e76624);--q2:var(--s3,#00a888);--q3:var(--s4,#d28e05);--q4:var(--s5,#e24d8b);--q5:var(--s6,#0aac23);--q6:var(--s7,#9887ef);--q7:var(--s8,#eb6263);--qbg:var(--page,#191919);--qink:var(--ink,#efefef);--qdim:var(--dim,#a3a3a3);--qgrid:var(--rule,#303030);--qaxis:var(--axis,#6a6a6a)}}
:root[data-theme=dark] .qp{--q0:var(--s1,#338ced);--q1:var(--s2,#e76624);--q2:var(--s3,#00a888);--q3:var(--s4,#d28e05);--q4:var(--s5,#e24d8b);--q5:var(--s6,#0aac23);--q6:var(--s7,#9887ef);--q7:var(--s8,#eb6263);--qbg:var(--page,#191919);--qink:var(--ink,#efefef);--qdim:var(--dim,#a3a3a3);--qgrid:var(--rule,#303030);--qaxis:var(--axis,#6a6a6a)}
@media(max-height:479px) and (min-width:560px){.qp:has(>.qp-controls){display:grid;grid-template-columns:minmax(0,1fr) 240px;column-gap:20px}.qp>*{grid-column:1/-1;min-width:0}.qp>.qp-stage:has(+.qp-controls){grid-column:1}.qp>.qp-controls{grid-column:2;align-self:center;margin:0}}
@media(pointer:coarse){.qp-bar button{min-width:44px;height:44px}.qp-legend button,.qp-points button,.qp summary{min-height:44px}.qp-controls input[type=range]{min-height:44px}}`;
// A swipe that begins on a slider and turns out to scroll the page has moved the slider a little: that is taken back. This is
// for every slider of a page, here, in the drawings and in the notebook.
let grip = null;
addEventListener('pointerdown', e => { grip = e.target.type === 'range' ? [e.target, e.target.value] : null; }, true);
addEventListener('pointercancel', () => {
  if (grip && grip[0].value !== grip[1]) { [grip[0].value] = [grip[1]]; for (const n of ['input', 'change']) grip[0].dispatchEvent(new Event(n, { bubbles: true })); }
  grip = null;
}, true);
/** On a phone held sideways a picture leaves room for what belongs to it; 0 where there is enough. */
const low = () => innerHeight < 480 ? Math.max(160, Math.round(innerHeight * 0.6)) : 0;
let styled = false;
// A sheet made by a script needs no exception in the page's security policy, as a style element would.
const style = () => { if (!styled) { styled = true; const s = new CSSStyleSheet(); s.replaceSync(CSS); document.adoptedStyleSheets = [...document.adoptedStyleSheets, s]; } };

// ---------- numbers and ticks: the same rules as ticks.rs ----------
const SUP = '⁰¹²³⁴⁵⁶⁷⁸⁹';
const sup = n => String(n).replace('-', '⁻').replace(/\d/g, d => SUP[d]);
function num(v, digits = 6) {
  if (v === 0) return '0';
  if (!isFinite(v)) return isNaN(v) ? 'undefined' : v > 0 ? '∞' : '−∞';
  const [m, e] = Math.abs(v).toExponential(Math.min(Math.max(digits, 1), 16) - 1).split('e');
  const x = +e, trim = s => s.includes('.') ? s.replace(/\.?0+$/, '') : s;
  let s;
  if (x >= -4 && x < 7) {
    s = trim((+`${m}e${e}`).toFixed(Math.min(Math.max(digits - 1 - x, 0), 20)));
    const [w, f] = s.split('.');
    if (w.length > 4) s = w.replace(/\B(?=(\d{3})+$)/g, ',') + (f ? `.${f}` : '');
  } else { const t = trim(m); s = (t === '1' ? '' : `${t}×`) + `10${sup(x)}`; }
  return (v < 0 ? '−' : '') + s;
}
const step = (w, n) => { const raw = w / Math.max(n, 1), p = 10 ** Math.floor(Math.log10(raw)); return [1, 2, 2.5, 5, 10].find(k => k * p >= raw * 0.999) * p; };
function linear(lo, hi, n) {
  const st = step(hi - lo, n);
  if (!(st > 0 && isFinite(st)) || (hi - lo) / st > 1000) return [];
  const big = Math.max(Math.abs(lo), Math.abs(hi)), out = [];
  const lead = st / 10 ** Math.floor(Math.log10(st));
  const d = Math.min(Math.max(Math.floor(Math.log10(big / st)) + (Math.abs(lead - 2.5) < 0.01 ? 2 : 1), 1), 15) + 1;
  for (let k = Math.ceil(lo / st - 1e-9); k <= hi / st + 1e-9; k++) { const v = Math.abs(k) < 1e-9 ? 0 : k * st; out.push([v, num(v, d)]); }
  return out;
}
const gcd = (a, b) => b ? gcd(b, a % b) : a;
function piTicks(lo, hi, n) {
  const raw = (hi - lo) / Math.PI / Math.max(n, 1);
  const s = [[1, 12], [1, 6], [1, 4], [1, 3], [1, 2], [1, 1], [2, 1], [5, 1], [10, 1], [20, 1], [50, 1]].find(([p, q]) => p / q >= raw * 0.999);
  if (!s || raw < 1 / 40) return linear(lo, hi, n);
  const [p, q] = s, st = Math.PI * p / q, out = [];
  for (let k = Math.ceil(lo / st - 1e-9); k <= hi / st + 1e-9; k++) {
    const g = gcd(Math.abs(k * p), q) || 1, a = k * p / g, b = q / g;
    out.push([k * st, a === 0 ? '0' : `${a < 0 ? '−' : ''}${Math.abs(a) === 1 ? '' : Math.abs(a)}π${b === 1 ? '' : `/${b}`}`]);
  }
  return out;
}
function logTicks(lo, hi, n) {
  const a = Math.log10(lo), b = Math.log10(hi), out = [];
  if (b - a < 0.7) return linear(lo, hi, n);
  const every = Math.max(1, Math.ceil((b - a) / n));
  for (let k = Math.floor(a); k <= Math.ceil(b); k++) for (let m = 1; m < 10; m++) {
    const v = m * 10 ** k;
    if (v < lo * (1 - 1e-9) || v > hi * (1 + 1e-9)) continue;
    const show = (m === 1 && ((k % every) + every) % every === 0) || (every === 1 && b - a < 2.5 && (m === 2 || m === 5));
    if (m === 1 || every === 1) out.push([v, show ? num(v, 1) : '']);
  }
  return out;
}

// Days since the beginning of 1970, and what people read
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const clock = v => { const m = Math.round(v * 1440), d = new Date(m * 6e4), min = ((m % 1440) + 1440) % 1440; return { y: d.getUTCFullYear(), m: d.getUTCMonth(), d: d.getUTCDate(), n: (m - min) / 1440, min, time: `${String(Math.floor(min / 60)).padStart(2, '0')}:${String(min % 60).padStart(2, '0')}` }; };
const moment = v => { const c = clock(v); return `${c.d} ${MONTHS[c.m]} ${c.y}${c.min ? ` ${c.time}` : ''}`; };
function dateTicks(lo, hi, n) {
  const raw = (hi - lo) / Math.max(n, 1), mod = (a, b) => ((a % b) + b) % b;
  if (!(raw > 0 && lo > -1e8 && hi < 1e8)) return linear(lo, hi, n);
  const at = [], month = k => { const d = new Date(0); d.setUTCFullYear(1970 + Math.floor(k / 12), mod(k, 12), 1); return d.getTime() / 864e5; };
  const min = [1, 2, 5, 10, 15, 30, 60, 120, 180, 360, 720].find(m => m / 1440 >= raw * 0.999), days = [1, 2, 7, 14].find(d => d >= raw * 0.999);
  if (min) for (let st = min / 1440, k = Math.ceil(lo / st - 1e-9); k <= hi / st + 1e-9; k++) at.push(k * st);
  else if (days) { const off = days >= 7 ? 4 : 0; for (let k = Math.ceil((lo - off) / days - 1e-9); k <= (hi - off) / days + 1e-9; k++) at.push(k * days + off); }
  else {
    const y = Math.max(raw / 365.25, 1), p = 10 ** Math.floor(Math.log10(y));
    const every = [1, 2, 3, 6].find(m => m * 30.5 >= raw * 0.999) || 12 * ([1, 2, 5, 10].map(k => k * p).find(k => k >= y * 0.999) || 10 * p);
    const from = v => { const c = clock(Math.floor(v)); return 12 * (c.y - 1970) + c.m; }, off = every > 12 ? -mod(1970 * 12, every) : 0;
    for (let k = Math.floor(from(lo) / every); k <= Math.floor(from(hi) / every) + 2; k++) { const v = month(k * every + off); if (v >= lo - 1e-9 && v <= hi + 1e-9) at.push(v); }
  }
  const long = raw > 14.1, years = long && raw > 6 * 30.6;
  let last = null;
  return at.map(v => {
    const c = clock(v), name = MONTHS[c.m], fresh = !last || last.y !== c.y, other = !last || last.n !== c.n;
    last = c;
    return [v, years ? String(c.y) : long ? (fresh ? `${name} ${c.y}` : name) : c.min && !other ? c.time : `${c.d} ${name}${fresh ? ` ${c.y}` : ''}${c.min ? ` ${c.time}` : ''}`];
  });
}

// A picture on a ground of its own has these colours in every theme, the same as in svg.rs
const GROUND = { bg: '', ink: ['#191919', '#efefef'], dim: ['#5f5f5f', '#a3a3a3'], grid: ['#e7e7e7', '#303030'], axis: ['#a8a8a8', '#6a6a6a'], s: [['#257de0', '#338ced'], ['#f47230', '#e76624'], ['#00b894', '#00a888'], ['#f2a600', '#d28e05'], ['#ee7fac', '#e24d8b'], ['#008a17', '#0aac23'], ['#6a4ce2', '#9887ef'], ['#ec4647', '#eb6263']] };
const DASHES = [[], [6, 5], [0.1, 5], [8, 4, 2, 4]];

// ---------- colour scales: the same stops as color.rs ----------
const hex = h => [h >> 16 & 255, h >> 8 & 255, h & 255];
const BLUES = [0xcce3fd, 0xb6d5f8, 0x9dc8f7, 0x84b9f3, 0x6aabf1, 0x519ced, 0x338ced, 0x257de0, 0x2370cd, 0x1b64be, 0x1757ac, 0x0f4a96, 0x0e3d7e].map(hex);
const COOL = [0x9dc8f7, 0x6aabf1, 0x338ced, 0x2370cd, 0x1757ac].map(hex), WARM = [0xf6c3c3, 0xf19c9c, 0xec7172, 0xdc3c3d, 0xa82526].map(hex);
const along = (s, t) => { t = Math.min(Math.max(t, 0), 1) * (s.length - 1); const i = Math.min(Math.floor(t), s.length - 2), f = t - i; return s[i].map((c, k) => Math.round(c * (1 - f) + s[i + 1][k] * f)); };
const sequential = (t, dark) => along(BLUES, dark ? 1 - t : t);
const diverging = (t, dark) => { const arm = t < 0 ? COOL : WARM; return along([hex(dark ? 0x383838 : 0xefefef), ...(dark ? [...arm].reverse() : arm)], Math.abs(t)); };
const rgb = c => `rgb(${c.join()})`;
const light = c => c.map(v => (v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4).reduce((a, v, k) => a + v * [0.2126, 0.7152, 0.0722][k], 0);
/** `c` as far towards `ink`, or else black or white, as words need to be read on `bg`: 4.5 to 1. */
const legible = (c, ink, bg) => {
  const g = document.createElement('canvas').getContext('2d'), of = c => { g.fillStyle = c; return g.fillStyle[0] === '#' ? hex(parseInt(g.fillStyle.slice(1), 16)) : null; };
  const w = light(of(bg) || [255, 255, 255]), [a, b] = [of(c), of(ink || (w > 0.18 ? '#000' : '#fff'))];
  if (!a || !b) return c;
  for (let t = 0; ; t += 0.1) { const m = along([a, b], t), [x, y] = [light(m), w].sort((p, q) => q - p); if (t >= 1 || (x + 0.05) / (y + 0.05) >= 4.5) return rgb(m); }
};

const bytes = b64 => { const s = atob(b64), a = new Uint8Array(s.length); for (let i = 0; i < s.length; i++) a[i] = s.charCodeAt(i); return a; };
const isDark = node => { const m = getComputedStyle(node).getPropertyValue('--qbg').trim(); const c = document.createElement('canvas').getContext('2d'); c.fillStyle = m || '#fff'; const h = c.fillStyle; if (h[0] !== '#') return false; return parseInt(h.slice(1, 3), 16) + parseInt(h.slice(3, 5), 16) + parseInt(h.slice(5, 7), 16) < 384; };
/** `f` is called when the colours change, `print` just before printing, when a repaint cannot wait for the next frame. */
const watchTheme = (f, print) => {
  const m = matchMedia('(prefers-color-scheme: dark)');
  m.addEventListener('change', f);
  const o = new MutationObserver(f);
  o.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'class', 'style'] });
  addEventListener('beforeprint', print);
  return () => { m.removeEventListener('change', f); removeEventListener('beforeprint', print); o.disconnect(); };
};
const still = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
const GRADE = { exact: 'Exact.', rigorous: 'Proven bounds.', estimate: 'Estimate.', draft: 'Draft.', none: '' };

/** Sliders and choices, shared by the flat and solid viewers. */
function controls(scene, onChange) {
  if (!scene.controls || !scene.controls.length) return null;
  const values = {}, box = el('div', { className: 'qp-controls' });
  let queued = false;
  const fire = () => { if (!queued) { queued = true; requestAnimationFrame(() => { queued = false; onChange({ ...values }); }); } };
  for (const c of scene.controls) {
    const out = el('output');
    let input;
    if (c.k === 'slider') {
      input = el('input', { type: 'range', min: c.lo, max: c.hi, step: c.step, value: c.init });
      values[c.name] = c.init;
      out.textContent = num(c.init, 4);
      input.addEventListener('input', () => { values[c.name] = +input.value; out.textContent = num(+input.value, 4); fire(); });
    } else {
      input = el('select', {}, ...c.options.map((o, i) => el('option', { value: i, textContent: o, selected: i === c.init })));
      values[c.name] = c.init;
      input.addEventListener('change', () => { values[c.name] = +input.value; fire(); });
    }
    box.append(el('label', {}, el('span', { textContent: c.label }), input, out));
  }
  return box;
}
function status(scene) {
  const box = el('div', { className: 'qp-status' });
  if (scene.reason) box.append(el('p', {}, el('strong', { textContent: GRADE[scene.grade] }), ` ${scene.reason}.`));
  if (scene.notes.length) box.append(el('ul', {}, ...scene.notes.map(n => el('li', { textContent: n }))));
  return box;
}

// ---------- scenes that can't be trusted ----------
const isNum = v => typeof v === 'number' && isFinite(v), isText = v => typeof v === 'string', isList = (v, f) => Array.isArray(v) && v.every(f);
const three = v => isList(v, isNum) && v.length === 3, flat = v => isList(v, p => isList(p, isNum));
const PARTS = {
  line: i => flat(i.p), area: i => flat(i.p), arrow: i => isList(i.p, isNum) && i.p.length >= 4, dots: i => isList(i.p, isNum),
  dense: i => flat(i.b), unresolved: i => flat(i.b), rule: i => isNum(i.at), text: i => isList(i.at, isNum) && isText(i.t), arrows: i => flat(i.p) && isNum(i.cell),
  bars: i => isList(i.b, b => Array.isArray(b) && b.slice(0, 5).every(isNum)), pie: i => isNum(i.hole) && isList(i.p, p => Array.isArray(p) && isNum(p[0]) && isNum(p[1]) && isText(p[2]) && isText(p[3])),
  raster: i => isList(i.rect, isNum) && i.rect.length === 4 && [i.nx, i.ny, i.lo, i.hi].every(isNum) && isText(i.f32) && isList(i.levels, isNum),
};
/** What is wrong with a scene, or '' when nothing is. */
function fault(s) {
  if (!s || typeof s !== 'object') return 'there is no scene';
  if (s.dim !== 2 && s.dim !== 3) return 'it does not say whether it is flat or solid';
  if (!Object.hasOwn(GRADE, s.grade) || !isText(s.reason)) return 'it does not say how far it can be trusted';
  if (!isList(s.notes, isText) || !isList(s.legend, l => Array.isArray(l) && isNum(l[0]) && isText(l[1]))) return 'its notes or legend are damaged';
  if (!isList(s.controls || [], c => c && isText(c.name) && (c.k === 'slider' ? [c.lo, c.hi, c.step, c.init].every(isNum) : isList(c.options, isText)))) return 'its controls are damaged';
  if (s.dim === 3) {
    if (!three(s.lo) || !three(s.hi) || !three(s.ratio) || !s.lo.every((v, k) => v < s.hi[k]) || !isList(s.labels, isText) || s.labels.length !== 3) return 'its box is damaged';
    return isList(s.surfaces, q => q && [q.pos, q.nor, q.uv, q.idx].every(isText) && isList(q.lines, isNum)) && isList(s.curves, q => q && flat(q.p)) && isList(s.points, q => q && isList(q.p, isNum)) ? '' : 'its shapes are damaged';
  }
  for (const a of [s.x, s.y]) if (!a || !isNum(a.lo) || !isNum(a.hi) || !(a.lo < a.hi) || (a.log && !(a.lo > 0)) || ![a.names, a.ticks || []].every(l => isList(l, n => Array.isArray(n) && isNum(n[0]) && isText(n[1]))) || !isList(a.grid || [], isNum)) return 'its axes are damaged';
  if (!isList(s.features, f => f && isText(f.text) && isText(f.k) && GRADE[f.grade])) return 'its list of notable points is damaged';
  if (s.dress != null && typeof s.dress !== 'object') return 'the choices for its looks are damaged';
  const bad = Array.isArray(s.items) ? s.items.find(i => !i || !Object.hasOwn(PARTS, i.k) || !PARTS[i.k](i)) : {};
  return bad === undefined ? '' : `it has a part that is damaged or unknown${bad && isText(bad.k) ? ` (${bad.k})` : ''}`;
}
function mount(host, first, opts = {}) {
  style();
  let inner, kind;
  const sorry = why => { const fig = el('figure', { className: 'qp' }, el('div', { className: 'qp-oops', textContent: `This picture can't be shown: ${why}.` })); fig.firstChild.setAttribute('role', 'alert'); host.append(fig); return { destroy() { fig.remove(); } }; };
  const open = s => {
    const why = fault(s) || (s.dim === 3 && !window.QuodPlot3D ? 'plot3d.js is not loaded' : ''), before = host.childNodes.length;
    kind = why ? 0 : s.dim;
    try { inner = why ? sorry(why) : (kind === 3 ? window.QuodPlot3D.solid : plane)(host, s, opts); }
    catch (e) { kind = 0; while (host.childNodes.length > before) host.lastChild.remove(); inner = sorry(`its data is damaged (${e.message})`); }
  };
  open(first);
  return {
    update(s) { const why = kind && fault(s); if (why) inner.complain(`The new picture can't be shown: ${why}. This is the one before it.`); else if (kind && s.dim === kind) inner.update(s); else { inner.destroy(); open(s); } },
    get view() { return inner.view; },
    destroy() { inner.destroy(); },
  };
}
/** Where the pictures say what went wrong. */
const oops = () => { const n = el('div', { className: 'qp-oops', hidden: true }); n.setAttribute('role', 'status'); return { n, say: t => { if (n.textContent !== t) n.textContent = t; n.hidden = !t; } }; };
const failed = e => `The picture could not be redrawn${e && e.message ? `: ${String(e.message).replace(/\.$/, '')}` : ''}. This is the last one that worked.`;

function plane(host, first, opts) {
  let scene = first, home, view, hidden = new Set(), W = 0, H = 0, box = {}, cache = new Map(), dark = false, ink = {};
  let trace = null, focusPoint = null, timer = 0, ticket = 0, frame = 0, tween = 0, drag = null;
  const fig = el('figure', { className: 'qp' });
  const canvas = el('canvas', { tabIndex: 0 });
  canvas.setAttribute('role', 'application');
  const tip = el('div', { className: 'qp-tip', hidden: true });
  const live = el('div', { className: 'qp-sr' });
  live.setAttribute('aria-live', 'polite');
  const stage = el('div', { className: 'qp-stage' }, canvas, tip);
  const title = el('div', { className: 'qp-title' }), legend = el('div', { className: 'qp-legend' });
  const btn = (text, label, f) => { const b = el('button', { type: 'button', textContent: text, title: label }); b.setAttribute('aria-label', label); b.addEventListener('click', f); if (text.length === 1) b.className = 'zoom'; return b; };
  const back = btn('Reset', 'Reset the view', () => go(home));
  back.className = 'last'; // it comes and goes, and nothing else moves for it
  const moves = [btn('+', 'Zoom in', () => zoom(0.6)), btn('−', 'Zoom out', () => zoom(1 / 0.6)), back];
  const bar = el('div', { className: 'qp-bar' }, ...moves, btn('Save image', 'Save as a PNG image', save));
  let stat = el('div'), points = el('details'), ctl = null, tabled = false;
  const warn = oops();
  fig.append(title, legend, stage, warn.n, bar, live);
  host.append(fig);
  const g = canvas.getContext('2d');

  /** What somebody chose about the looks. */
  const look = () => scene.dress || {};
  const font = (px = em()) => { const w = look().words || {}; return `${w.italic ? 'italic ' : ''}${w.bold ? 'bold ' : ''}${px}px ${ink.font}`; };
  const em = () => (look().words || {}).size || 12;
  const wordInk = c => { const w = (look().words || {}).c; return w == null ? c : paint(w); };
  const pie = () => scene.items.find(i => i.k === 'pie');

  // ---------- axes ----------
  /** Whether a place lies in the part of the plane this scene was computed for. */
  const known = (a, v) => { const [p, q, u] = [fwd(a, a.lo), fwd(a, a.hi), fwd(a, v)], e = 1e-9 * (q - p); return u >= p - e && u <= q + e; };
  const fwd = (a, v) => a.log ? (v > 0 ? Math.log10(v) : NaN) : v;
  const inv = (a, u) => a.log ? 10 ** u : u;
  const X = v => box.l + (fwd(scene.x, v) - view.x[0]) / (view.x[1] - view.x[0]) * box.w;
  const Y = v => box.t + box.h - (fwd(scene.y, v) - view.y[0]) / (view.y[1] - view.y[0]) * box.h;
  const unX = p => inv(scene.x, view.x[0] + (p - box.l) / box.w * (view.x[1] - view.x[0]));
  const unY = p => inv(scene.y, view.y[0] + (box.t + box.h - p) / box.h * (view.y[1] - view.y[0]));
  const ticks = (a, r, n) => a.ticks ? a.ticks : a.names.length ? a.names : a.log ? logTicks(10 ** r[0], 10 ** r[1], n) : a.date ? dateTicks(r[0], r[1], n) : a.pi ? piTicks(r[0], r[1], n) : linear(r[0], r[1], n);
  const start = s => ({ x: [fwd(s.x, s.x.lo), fwd(s.x, s.x.hi)], y: [fwd(s.y, s.y.lo), fwd(s.y, s.y.hi)] });
  /** Round to what a pixel can resolve; more digits would be made up. */
  const say = (a, r, px, v) => { if (a.date) return moment(v); if (a.log) return num(v, 4); const q = 10 ** Math.floor(Math.log10((r[1] - r[0]) / px * 0.8)); return num(Math.round(v / q) * q, Math.min(Math.max(Math.ceil(Math.log10(Math.abs(v) / q + 1)), 1), 12)); };
  // A place that has a name is called by it
  const named = (a, v) => ([...a.names, ...(a.ticks || [])].find(n => n[0] === v) || [])[1];
  const sayX = v => named(scene.x, v) ?? say(scene.x, view.x, box.w, v);
  const sayY = v => named(scene.y, v) ?? say(scene.y, view.y, box.h, v);

  function layout() {
    const D = look(), z = D.size;
    stage.style.maxWidth = z ? `${z[0]}px` : '';
    W = Math.max(z ? 60 : 200, stage.clientWidth || host.clientWidth || 640);
    const ratio = scene.equal ? (scene.y.hi - scene.y.lo) / (scene.x.hi - scene.x.lo) : 0;
    H = Math.round(opts.height || Math.min(460, Math.max(240, W * (W < 480 ? 0.8 : 0.62))));
    if (ratio) H = Math.round(Math.min(Math.max(ratio * W, 200), Math.min(560, W * 1.15)));
    if (pie()) H = Math.round(Math.min(W * 0.8, 380));
    if (D.aspect && !scene.equal) H = Math.round(Math.min(Math.max(D.aspect * (W - 60) + 60, 80), 900));
    if (low() && !z) H = Math.min(H, low());
    if (z) H = Math.round(z[1] ? z[1] * W / z[0] : ratio ? Math.min(ratio * W, W * 1.6) : D.aspect ? H : W * 0.64);
    const dpr = Math.min(window.devicePixelRatio || 1, 3);
    canvas.width = Math.round(W * dpr);
    canvas.height = Math.round(H * dpr);
    canvas.style.height = `${H}px`;
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    palette();
  }
  function palette() {
    const D = look(), set = (n, c) => c ? fig.style.setProperty(n, c) : fig.style.removeProperty(n), of = c => D.ground ? c[+D.dark] : '';
    for (const n of ['ink', 'dim', 'grid', 'axis']) set(`--q${n}`, of(GROUND[n]));
    GROUND.s.forEach((c, k) => set(`--q${k}`, of(c)));
    set('--qbg', D.ground);
    fig.style.padding = D.ground ? '8px' : '';
    const s = getComputedStyle(fig), v = n => s.getPropertyValue(n).trim(), tones = [...Array(8).keys()].map(i => v(`--q${i}`));
    ink = { bg: v('--qbg'), ink: v('--qink'), dim: v('--qdim'), grid: v('--qgrid'), axis: v('--qaxis'), s: tones, tones, font: s.fontFamily };
    dark = D.ground ? D.dark : isDark(fig);
    if (D.pens) { ink.s = tones.map((c, k) => D.pens[k] == null ? c : paint(D.pens[k])); ink.s.forEach((c, k) => set(`--q${k}`, c)); }
    for (const n of [title, legend]) { const w = D.words || {}; Object.assign(n.style, { color: w.c == null ? '' : paint(w.c), fontSize: w.size ? `${w.size + (n === title ? 2 : 0)}px` : '', fontWeight: w.bold ? 'bold' : '', fontStyle: w.italic ? 'italic' : '' }); }
    cache.clear();
  }
  /** The colour of the filled shape that the words of `i` stand on: they have to be read there and not on the page. */
  const under = (i, x, y) => {
    const holds = p => { let r = false; for (let k = 0, j = p.length - 2; k < p.length; j = k, k += 2) { const a = X(p[k]), b = Y(p[k + 1]), c = X(p[j]), d = Y(p[j + 1]); if (b > y !== d > y && x < (c - a) * (y - b) / (d - b) + a) r = !r; } return r; };
    const a = scene.items.slice(0, scene.items.indexOf(i)).findLast(a => a.k === 'area' && (a.a ?? 1) > 0.9 && a.p.filter(holds).length % 2);
    return a && paint(a.c);
  };
  const paint = c => typeof c === 'number' ? ink.s[c % 8] : c === 'ink' ? ink.ink : c === 'dim' ? ink.dim : c === 'surface' ? ink.bg : typeof c === 'string' ? (c[0] === 's' ? ink.tones[+c[1]] : c) : rgb(sequential(dark ? 0.25 + 0.75 * c.t : 0.2 + 0.8 * c.t, dark));

  function frameBox() {
    const raster = scene.items.find(i => i.k === 'raster');
    g.font = font();
    const e = em();
    let l = 10, b = 10, t = 8, r = 12;
    if (scene.axes) {
      const h = H - 34;
      l = Math.min(W * 0.35, Math.max(...ticks(scene.y, view.y, h / (32 + e)).map(t => g.measureText(t[1]).width), 0)) + 14;
      b = scene.x.label ? 16 + 2 * e : 14 + e;
      if (scene.y.label) t = 12 + e;
    }
    if (raster && look().scale !== false) r = 64;
    box = { l, t, w: W - l - r, h: H - t - b };
    if (look().aspect && !scene.equal) { const k = look().aspect, w = Math.min(box.w, box.h / k); box = { l: l + (box.w - w) / 2, t: t + (box.h - k * w) / 2, w, h: k * w }; }
    if (scene.equal) {
      // the scene's window may not match the frame: grow the view so circles stay round
      const ux = (view.x[1] - view.x[0]) / box.w, uy = (view.y[1] - view.y[0]) / box.h, u = Math.max(ux, uy);
      const grow = (v, k) => { const c = (v[0] + v[1]) / 2, d = (v[1] - v[0]) / 2 * k; return [c - d, c + d]; };
      if (u > ux * 1.0001) view.x = grow(view.x, u / ux);
      if (u > uy * 1.0001) view.y = grow(view.y, u / uy);
    }
    return raster;
  }
  /** The pen for lines behind and around the picture, which somebody may have chosen. */
  function pen(k, usual) {
    const s = (look().lines || [])[k];
    g.strokeStyle = s ? paint(s.c) : ink[usual];
    g.lineWidth = s ? s.w ?? 2 : 1;
    g.globalAlpha = s ? s.a ?? 1 : 1;
    dashed(s && s.dash);
  }
  const dashed = (d, w = 1) => { g.setLineDash(DASHES[+d || 0].map(v => v * w)); g.lineCap = !d || d === 2 ? 'round' : 'butt'; };
  const draw = () => { if (!frame) frame = requestAnimationFrame(() => { frame = 0; paintAll(); }); };

  function path(p, close) {
    g.beginPath();
    for (const q of p) {
      for (let i = 0; i < q.length; i += 2) { const x = Math.max(-1e4, Math.min(2e4, X(q[i]))), y = Math.max(-1e4, Math.min(2e4, Y(q[i + 1]))); i ? g.lineTo(x, y) : g.moveTo(x, y); }
      if (close) g.closePath();
    }
  }
  const snap = v => Math.round(v) + 0.5;
  const ticksNow = () => [ticks(scene.x, view.x, box.w / ((scene.x.pi ? 50 : scene.x.date ? 78 : 62) + em())), ticks(scene.y, view.y, box.h / (32 + em()))];
  function frameLines(sides) {
    const { l, t, w, h } = box, [tx, ty] = ticksNow(), line = (a, b, c, d) => { g.moveTo(snap(a), snap(b)); g.lineTo(snap(c), snap(d)); };
    g.save();
    pen(1, 'axis');
    g.beginPath();
    if (sides[0]) { line(l, t + h, l + w, t + h); if (!scene.x.names.length) for (const [v, s] of tx) if (X(v) > l && X(v) < l + w) line(X(v), t + h, X(v), t + h - (s ? 5 : 3)); }
    if (sides[1]) { line(l, t, l, t + h); if (!scene.y.names.length) for (const [v, s] of ty) if (Y(v) > t && Y(v) < t + h) line(l, Y(v), l + (s ? 5 : 3), Y(v)); }
    if (sides[2]) line(l, t, l + w, t);
    if (sides[3]) line(l + w, t, l + w, t + h);
    g.stroke();
    g.restore();
  }
  // Names that would touch are cut, so that none is missing; many of them in a small room are left out as numbers are. As in svg.rs
  function shortened(t) {
    const wide = s => g.measureText(s).width, room = Math.min(...t.slice(1).map((q, k) => X(q[0]) - X(t[k][0]))) - 6;
    if (room < 3.5 * em() || !t.some(([v, s], k) => k && X(v) - wide(s) / 2 < X(t[k - 1][0]) + wide(t[k - 1][1]) / 2 + 6)) return t;
    return t.map(([v, s]) => { let c = s; while (c.length > 1 && wide(c) > room) c = c.replace(/.…$|.$/u, '') + '…'; return [v, c]; });
  }
  function paintAll() {
    if (!W) return;
    const raster = frameBox(), { l, t, w, h } = box;
    g.clearRect(0, 0, W, H);
    g.fillStyle = ink.bg;
    g.fillRect(0, 0, W, H);
    g.lineCap = 'round';
    g.lineJoin = 'round';
    if (scene.axes) {
      const [tx, ty] = ticksNow();
      if (!raster) {
        // Grid lines stand at the ticks if nobody said where
        const places = (a, v) => a.grid || (a.names.length ? [] : v.filter(q => q[1]).map(q => q[0]));
        g.save();
        pen(2, 'grid');
        g.beginPath();
        for (const v of places(scene.x, tx)) { const x = X(v); if (x >= l && x <= l + w) { g.moveTo(snap(x), t); g.lineTo(snap(x), t + h); } }
        for (const v of places(scene.y, ty)) { const y = Y(v); if (y >= t && y <= t + h) { g.moveTo(l, snap(y)); g.lineTo(l + w, snap(y)); } }
        g.stroke();
        pen(0, 'axis');
        g.beginPath();
        const [at, on] = look().cross || [0, 0];
        if (at != null && !scene.y.log && !scene.y.names.length && Y(at) >= t && Y(at) <= t + h) { g.moveTo(l, snap(Y(at))); g.lineTo(l + w, snap(Y(at))); }
        if (on != null && !scene.x.log && !scene.x.names.length && X(on) >= l && X(on) <= l + w) { g.moveTo(snap(X(on)), t); g.lineTo(snap(X(on)), t + h); }
        g.stroke();
        g.restore();
      }
      g.fillStyle = wordInk(ink.dim);
      g.font = font();
      g.textAlign = 'center';
      let end = -1e9;
      for (const [v, s] of scene.x.names.length ? shortened(tx) : tx) {
        const x = X(v), m = g.measureText(s).width;
        if (!s || x < l - 1 || x > l + w + 1 || x - m / 2 < end + 6) continue;
        end = x + m / 2;
        g.fillText(s, Math.min(Math.max(x, m / 2 + 1), W - m / 2 - 1), t + h + 5 + em());
      }
      g.textAlign = 'right';
      for (const [v, s] of ty) { const y = Y(v); if (s && y >= t - 1 && y <= t + h + 1) g.fillText(s, l - 7, y + 4); }
      if (scene.x.label) g.fillText(scene.x.label, l + w, t + h + 9 + 2 * em());
      g.textAlign = 'left';
      if (scene.y.label) g.fillText(scene.y.label, look().aspect ? Math.max(4, l - 40) : 4, 2 + em());
    }
    g.save();
    g.beginPath();
    g.rect(l, t, w, h);
    g.clip();
    for (const i of scene.items) { if (typeof i.c === 'number' && hidden.has(i.c)) continue; g.save(); DRAW[i.k](i); g.restore(); }
    g.restore();
    if (look().frame && scene.axes) frameLines(look().frame);
    marks();
    cross();
    if (raster && look().scale !== false) scaleBar(raster);
  }
  const DRAW = {
    line(i) { g.strokeStyle = paint(i.c); g.lineWidth = i.w || 2; g.globalAlpha = i.a ?? 1; dashed(i.dash, Math.max(1, (i.w || 2) / 2)); path(i.p); g.stroke(); },
    area(i) { g.fillStyle = paint(i.c); g.globalAlpha = i.a ?? 1; path(i.p, true); g.fill('evenodd'); },
    dots(i) {
      g.globalAlpha = i.a ?? 1;
      for (let k = 0; k < i.p.length; k += 2) {
        g.beginPath();
        g.arc(X(i.p[k]), Y(i.p[k + 1]), i.r, 0, 7);
        g.fillStyle = i.open ? ink.bg : paint(i.c);
        g.strokeStyle = i.open ? paint(i.c) : ink.bg;
        g.lineWidth = i.open ? 2 : 1.5;
        g.fill();
        if (i.open || i.r >= 3) g.stroke();
      }
    },
    dense(i) { g.fillStyle = paint(i.c); g.globalAlpha = 0.38; for (const b of i.b) { const x = X(b[0]), y = Y(b[3]); g.fillRect(x, y, Math.max(X(b[1]) - x, 0.4), Math.max(Y(b[2]) - y, 0.6)); } },
    unresolved(i) {
      g.beginPath();
      for (const b of i.b) { const x = X(b[0]), y = Y(b[3]); g.rect(x, y, Math.max(X(b[1]) - x, 0.6), Math.max(Y(b[2]) - y, 0.6)); }
      g.strokeStyle = ink.dim;
      g.lineWidth = 0.5;
      g.stroke();
      g.clip();
      g.lineWidth = 1.5;
      g.beginPath();
      for (let k = -H; k < W; k += 7) { g.moveTo(k, H); g.lineTo(k + H, 0); }
      g.stroke();
    },
    rule(i) { g.strokeStyle = ink.dim; g.lineWidth = 1.25; g.setLineDash([6, 4]); g.lineCap = 'butt'; g.beginPath(); if (i.v) { g.moveTo(X(i.at), box.t); g.lineTo(X(i.at), box.t + box.h); } else { g.moveTo(box.l, Y(i.at)); g.lineTo(box.l + box.w, Y(i.at)); } g.stroke(); },
    raster(i) {
      let c = cache.get(i);
      if (!c) { c = image(i); cache.set(i, c); }
      g.imageSmoothingEnabled = !i.levels.length && !i.cells;
      const x = X(i.rect[0]), y = Y(i.rect[3]);
      g.drawImage(c, x, y, X(i.rect[1]) - x, Y(i.rect[2]) - y);
    },
    arrows(i) {
      g.lineWidth = 1.75;
      for (const [x0, y0, u, v, m] of i.p) {
        const x = X(x0), y = Y(y0);
        if (!i.cell) {
          const dx = u, dy = -v;
          g.fillStyle = ink.s[0];
          g.beginPath(); g.moveTo(x + 6 * dx, y + 6 * dy); g.lineTo(x - 4 * dx - 4 * dy, y - 4 * dy + 4 * dx); g.lineTo(x - 4 * dx + 4 * dy, y - 4 * dy - 4 * dx); g.fill();
          continue;
        }
        const cell = i.cell * box.w / 640, dx = u * cell * 0.46, dy = -v * cell * 0.46, n = Math.hypot(dx, dy) || 1, ux = dx / n, uy = dy / n, k = Math.min(Math.max(0.42 * n, 3), 7), hx = x + dx, hy = y + dy;
        g.strokeStyle = paint({ t: m });
        g.beginPath(); g.moveTo(x - dx, y - dy); g.lineTo(hx, hy);
        g.moveTo(hx - k * (ux + 0.55 * uy), hy - k * (uy - 0.55 * ux)); g.lineTo(hx, hy); g.lineTo(hx - k * (ux - 0.55 * uy), hy - k * (uy + 0.55 * ux)); g.stroke();
      }
    },
    bars(i) {
      i.b.forEach((b, k) => {
        if (hidden.has(b[4])) return;
        const r = barRect(i, b);
        g.fillStyle = paint(b[4]);
        g.globalAlpha = trace && trace.bar && trace.bar[1] !== k ? 0.55 : 1;
        const q = Math.min(4, r.w / 2, r.h), up = b[3] >= b[2];
        g.beginPath();
        g.roundRect(r.x, r.y, r.w, r.h, i.h ? (up ? [0, q, q, 0] : [q, 0, 0, q]) : up ? [q, q, 0, 0] : [0, 0, q, q]);
        g.fill();
        if (!i.tell) return;
        g.globalAlpha = 1;
        g.fillStyle = wordInk(ink.ink);
        g.font = font();
        g.textAlign = i.h ? (up ? 'left' : 'right') : 'center';
        const s = num(b[3] - b[2]);
        if (i.h) g.fillText(s, up ? r.x + r.w + 5 : r.x - 5, r.y + r.h / 2 + 0.35 * em()); else g.fillText(s, r.x + r.w / 2, up ? r.y - 5 : r.y + r.h + 2 + em());
      });
    },
    // From the top and clockwise, with the names beside the parts; the same places as in svg.rs
    pie(i) {
      const { cx, cy, r, names } = slices(i), e = em();
      let from = 0;
      i.p.forEach(([share, c], k) => {
        const [a, b] = [from, from + share].map(t => (t - 0.25) * 2 * Math.PI);
        from += share;
        g.globalAlpha = hidden.has(c) ? 0.15 : trace && trace.part != null && trace.part !== k ? 0.55 : 1;
        g.beginPath();
        if (share > 0.999999) { g.arc(cx, cy, r, 0, 7); if (i.hole) g.arc(cx, cy, r * i.hole, 7, 0, true); }
        else { g.arc(cx, cy, r, a, b); if (i.hole) g.arc(cx, cy, r * i.hole, b, a, true); else g.lineTo(cx, cy); g.closePath(); }
        g.fillStyle = paint(c);
        g.fill();
        g.strokeStyle = ink.bg;
        g.lineWidth = 2;
        if (share <= 0.999999) g.stroke();
      });
      g.globalAlpha = 1;
      g.font = font();
      for (const { side, x, y, lines } of names) lines.forEach((t, k) => {
        g.textAlign = side ? 'left' : 'right';
        g.fillStyle = wordInk(k ? ink.dim : ink.ink);
        g.fillText(t, x, y + 0.35 * e + (k - (lines.length - 1) / 2) * (e + 2));
      });
    },
    // Words may have a size of their own, grow with the picture (`tall`, in its units) and stand beside their place by some pixels
    text(i) {
      const size = i.tall ? Math.abs(Y(0) - Y(i.tall)) : i.s || 14, x = X(i.at[0]) + (i.dx || 0), y = Y(i.at[1]) + (i.dy || 0);
      g.font = `${size}px ${ink.font}`;
      const u = under(i, x + i.anchor * g.measureText(i.t).width / 2, y);
      g.fillStyle = legible(paint(i.c), u ? null : ink.ink, u || ink.bg);
      g.textAlign = ['right', 'center', 'left'][i.anchor + 1];
      g.fillText(i.t, x, y + 0.36 * size);
    },
    arrow(i) {
      DRAW.line({ ...i, p: [i.p] });
      const n = i.p.length, x = X(i.p[n - 2]), y = Y(i.p[n - 1]), dx = x - X(i.p[n - 4]), dy = y - Y(i.p[n - 3]), m = Math.hypot(dx, dy) || 1, ux = dx / m, uy = dy / m, k = 7 + 2 * (i.w || 2);
      g.setLineDash([]);
      g.fillStyle = paint(i.c);
      g.beginPath(); g.moveTo(x + ux, y + uy); g.lineTo(x - k * (ux + 0.42 * uy), y - k * (uy - 0.42 * ux)); g.lineTo(x - k * (ux - 0.42 * uy), y - k * (uy + 0.42 * ux)); g.fill();
    },
  };
  function slices(i) {
    const e = em(), lines = p => [p[2], p[3]].filter(Boolean);
    g.font = font();
    const room = Math.min(Math.max(...i.p.flatMap(p => lines(p).map(t => g.measureText(t).width)), 0), 0.32 * box.w) + 18;
    const high = p => lines(p).length * (e + 2) + 2;
    const r = Math.max(Math.min(box.w / 2 - room, box.h / 2 - 8 - Math.max(...i.p.map(high), 0)), 20), cx = box.l + box.w / 2, cy = box.t + box.h / 2;
    let from = 0;
    const all = i.p.map(p => {
      const mid = i.p.length === 1 ? 0.25 : from + p[0] / 2, a = mid * 2 * Math.PI;
      from += p[0];
      return { side: mid <= 0.5, x: cx + (r + 8) * Math.sin(a), y: cy - (r + 8 + high(p) / 2) * Math.cos(a), lines: lines(p) };
    });
    // From top to bottom, moved apart where they would touch, and back up if the last one falls out
    for (const side of [true, false]) {
      const v = all.filter(n => n.side === side).sort((a, b) => a.y - b.y), tall = n => n.lines.length * (e + 2) + 2;
      for (let k = 1; k < v.length; k++) v[k].y = Math.max(v[k].y, v[k - 1].y + (tall(v[k - 1]) + tall(v[k])) / 2);
      let low = box.t + box.h;
      for (const n of v.reverse()) { n.y = Math.min(n.y, low - tall(n) / 2); low = n.y - tall(n) / 2; const out = Math.sqrt(Math.max((r + 8) ** 2 - Math.max(Math.abs(n.y - cy) - tall(n) / 2, 0) ** 2, 0)); n.x = side ? Math.max(n.x, cx + out) : Math.min(n.x, cx - out); }
    }
    return { cx, cy, r, names: all };
  }
  /** The reading for a part of a circle, in its middle. */
  function part(i, k) {
    const { cx, cy, r } = slices(i), p = i.p[k], a = (i.p.slice(0, k).reduce((s, q) => s + q[0], 0) + p[0] / 2) * 2 * Math.PI, m = p[0] > 0.999999 ? 0 : 0.62 * r;
    return { part: k, px: cx + m * Math.sin(a), py: cy - m * Math.cos(a), dots: [], rows: [[p[1], p[3], p[2]]] };
  }
  function barRect(i, b) {
    const [a, z, u, v] = i.h ? [Y(b[1]), Y(b[0]), X(b[2]), X(b[3])] : [X(b[0]), X(b[1]), Y(b[2]), Y(b[3])];
    const gap = z - a > 4 ? 1 : 0;
    return i.h ? { x: Math.min(u, v), y: a + gap, w: Math.abs(v - u), h: z - a - 2 * gap } : { x: a + gap, y: Math.min(u, v), w: z - a - 2 * gap, h: Math.abs(v - u) };
  }
  const color = (i, x) => i.tint ? along(i.stops ??= i.tint.map(c => hex(parseInt(c.slice(1), 16))), (x - i.lo) / (i.hi - i.lo)) : i.div ? diverging(x / Math.max(Math.abs(i.lo), Math.abs(i.hi)), dark) : sequential((x - i.lo) / (i.hi - i.lo), dark);
  const values = i => i.data || (i.data = new Float32Array(bytes(i.f32).buffer));
  const band = (i, x) => { const e = [i.lo, ...i.levels, i.hi]; let k = 0; while (k < i.levels.length && i.levels[k] < x) k++; return color(i, (e[k] + e[k + 1]) / 2); };
  function image(i) {
    const v = values(i), up = i.levels.length ? 4 : 1, w = i.nx * up, h = i.ny * up;
    const c = el('canvas', { width: w, height: h }), q = c.getContext('2d'), d = q.createImageData(w, h);
    const at = (a, b) => v[b * i.nx + a];
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const s = Math.min(Math.max((x + 0.5) / up - 0.5, 0), i.nx - 1), t = Math.min(Math.max((y + 0.5) / up - 0.5, 0), i.ny - 1);
      const a = Math.floor(s), b = Math.min(a + 1, i.nx - 1), e = Math.floor(t), f = Math.min(e + 1, i.ny - 1), p = s - a, r = t - e;
      let z = up === 1 ? at(x, y) : (at(a, e) * (1 - p) + at(b, e) * p) * (1 - r) + (at(a, f) * (1 - p) + at(b, f) * p) * r;
      if (z !== z) z = at(Math.floor(x / up), Math.floor(y / up));
      if (z !== z) continue;
      const k = ((h - 1 - y) * w + x) * 4, col = i.levels.length ? band(i, z) : color(i, z);
      d.data.set(col, k);
      d.data[k + 3] = 255;
    }
    q.putImageData(d, 0, 0);
    return c;
  }
  function scaleBar(i) {
    const x = box.l + box.w + 12, y = v => box.t + box.h * (1 - (v - i.lo) / (i.hi - i.lo));
    const e = i.levels.length ? [i.lo, ...i.levels, i.hi] : [...Array(65).keys()].map(k => i.lo + (i.hi - i.lo) * k / 64);
    for (let k = 0; k + 1 < e.length; k++) { g.fillStyle = rgb(color(i, (e[k] + e[k + 1]) / 2)); g.fillRect(x, y(e[k + 1]), 11, y(e[k]) - y(e[k + 1]) + 0.5); }
    g.fillStyle = wordInk(ink.dim);
    g.font = font();
    g.textAlign = 'left';
    for (const [v, s] of linear(i.lo, i.hi, box.h / 44)) g.fillText(s, x + 16, Math.min(Math.max(y(v) + 4, box.t + 10), box.t + box.h));
  }
  const marked = () => scene.features.filter(f => f.x != null && f.y != null && !hidden.has(f.s) && !['jump', 'hole', 'edge of domain', 'vertical asymptote'].includes(f.k));
  function marks() {
    const seen = [];
    const fs = marked();
    if (fs.length > 40) return;
    const used = [];
    for (const f of fs) {
      const x = X(f.x), y = Y(f.y);
      if (seen.some(s => Math.hypot(s.x - x, s.y - y) < 3) || x < box.l - 1 || x > box.l + box.w + 1 || y < box.t - 1 || y > box.t + box.h + 1) continue;
      g.beginPath();
      g.arc(x, y, f === focusPoint ? 6 : 4, 0, 7);
      g.fillStyle = f.k === 'intersection' || f.k === 'singular point' ? ink.ink : ink.s[f.s % 8];
      g.strokeStyle = ink.bg;
      g.lineWidth = 2;
      g.fill();
      g.stroke();
      seen.push({ x, y, f });
      used.push([x - 5, y - 5, x + 5, y + 5]);
    }
    if (seen.length > (W < 480 ? 6 : 12) || trace) return;
    g.font = font();
    g.textAlign = 'left';
    const lines = scene.items.filter(i => i.k === 'line' && !hidden.has(i.c));
    const rules = scene.items.filter(i => i.k === 'rule').map(i => i.v ? [X(i.at), null] : [null, Y(i.at)]);
    const hits = r => rules.some(([a, b]) => a == null ? b > r[1] && b < r[3] : a > r[0] && a < r[2]) || lines.some(i => i.p.some(p => { for (let k = 0; k + 3 < p.length; k += 2) { const x0 = X(p[k]), y0 = Y(p[k + 1]), x1 = X(p[k + 2]), y1 = Y(p[k + 3]); if (Math.max(x0, x1) < r[0] || Math.min(x0, x1) > r[2] || Math.max(y0, y1) < r[1] || Math.min(y0, y1) > r[3]) continue; const n = Math.ceil(Math.hypot(x1 - x0, y1 - y0) / 5); for (let j = 0; j <= Math.min(n, 400); j++) { const s = j / (n || 1), a = x0 + (x1 - x0) * s, b = y0 + (y1 - y0) * s; if (a > r[0] && a < r[2] && b > r[1] && b < r[3]) return true; } } return false; }));
    for (const { x, y, f } of seen) {
      const s = `(${num(f.x, 3)}, ${num(f.y, 3)})`, m = g.measureText(s).width;
      // first try to keep clear of the axis lines as well
      const spots = [[x - m / 2, y - 24], [x - m / 2, y + 9], [x + 9, y - 7], [x - 9 - m, y - 7], [x + 7, y - 21], [x - 7 - m, y - 21], [x + 7, y + 7], [x - 7 - m, y + 7]], ox = scene.x.log ? -9 : X(0), oy = scene.y.log ? -9 : Y(0);
      for (const [strict, [a, b]] of [true, false].flatMap(k => spots.map(q => [k, q]))) {
        const r = [a - 2, b, a + m + 2, b + 14];
        if (strict && ((ox > r[0] && ox < r[2]) || (oy > r[1] && oy < r[3]))) continue;
        if (r[0] < box.l || r[2] > box.l + box.w || r[1] < box.t || r[3] > box.t + box.h || used.some(u => r[0] < u[2] && u[0] < r[2] && r[1] < u[3] && u[1] < r[3]) || hits(r)) continue;
        used.push(r);
        g.lineWidth = 3;
        g.strokeStyle = ink.bg;
        g.strokeText(s, a, b + 11);
        g.fillStyle = ink.ink;
        g.fillText(s, a, b + 11);
        break;
      }
    }
  }

  // ---------- reading values ----------
  /** Curves that are graphs over x can be read at any x; others by their nearest point. */
  const graphs = () => scene.items.filter(i => i.k === 'line' && typeof i.c === 'number' && !hidden.has(i.c) && (!i.dash || scene.live) && (i.graph ??= i.p.every(p => { for (let k = 2; k < p.length; k += 2) if (p[k] < p[k - 2]) return false; return true; })));
  function valueAt(i, x) {
    for (const p of i.p) {
      const n = p.length / 2;
      if (x < p[0] || x > p[2 * n - 2]) continue;
      let a = 0, b = n - 1;
      while (b - a > 1) { const m = (a + b) >> 1; p[2 * m] <= x ? a = m : b = m; }
      const s = p[2 * b] - p[2 * a];
      return s > 0 ? p[2 * a + 1] + (p[2 * b + 1] - p[2 * a + 1]) * (x - p[2 * a]) / s : p[2 * a + 1];
    }
    const d = scene.items.find(q => q.k === 'dense' && q.c === i.c && q.b.some(b => x >= b[0] && x <= b[1]));
    if (d) { const b = d.b.find(b => x >= b[0] && x <= b[1]); return [b[2], b[3]]; }
    return null;
  }
  // Which row of its table a mark stands for
  const inRow = n => n ? [[null, `row ${n}`]] : [];
  const label = c => (scene.legend.find(l => l[0] === c) || [])[1];
  function readAt(px, py, keyboard) {
    trace = null;
    if (!keyboard && (px < box.l || px > box.l + box.w || py < box.t || py > box.t + box.h)) return;
    const circle = pie();
    if (circle) {
      const { cx, cy, r } = slices(circle), d = Math.hypot(px - cx, py - cy), t = (Math.atan2(px - cx, cy - py) / (2 * Math.PI) + 1) % 1;
      let from = 0;
      const k = circle.p.findIndex(p => (from += p[0]) > t);
      if (d <= r && d >= r * circle.hole) trace = part(circle, k < 0 ? circle.p.length - 1 : k);
      return;
    }
    const x = unX(px), y = unY(py);
    // a notable point close by wins
    const f = marked().map(f => [Math.hypot(X(f.x) - px, Y(f.y) - py), f]).filter(q => q[0] < 13).sort((a, b) => a[0] - b[0])[0];
    if (f && !keyboard) { trace = { x: f[1].x, y: f[1].y, dots: [[f[1].x, f[1].y, f[1].s]], rows: [[null, f[1].text]] }; return; }
    const bars = scene.items.find(i => i.k === 'bars');
    if (bars) {
      let best = null;
      bars.b.forEach((b, k) => { if (hidden.has(b[4])) return; const r = barRect(bars, b); const d = bars.h ? (py >= r.y - 1 && py <= r.y + r.h + 1) : (px >= r.x - 1 && px <= r.x + r.w + 1); if (d) best = k; });
      if (best != null) { const b = bars.b[best]; trace = { bar: [bars, best], x: bars.h ? b[3] : (b[0] + b[1]) / 2, y: bars.h ? (b[0] + b[1]) / 2 : b[3], dots: [], rows: [[b[4], b[5]], ...inRow(bars.rows?.[best])] }; }
      return;
    }
    const gs = graphs(), whole = gs.length && gs.every(i => i.graph) && scene.live;
    if (whole) {
      const rows = [], dots = [];
      for (const i of gs) {
        const v = valueAt(i, x), n = label(i.c);
        if (!known(scene.x, x)) rows.push([i.c, 'not computed here', n]);
        else if (Array.isArray(v)) rows.push([i.c, `between ${sayY(v[0])} and ${sayY(v[1])}`, n]);
        else if (v == null) rows.push([i.c, 'undefined', n]);
        else { const inside = Y(v) >= box.t && Y(v) <= box.t + box.h; const past = v > unY(box.t + box.h / 2) ? 'above' : 'below'; rows.push([i.c, !inside ? `${past} this view` : known(scene.y, v) ? sayY(v) : `${past} what was computed`, n]); if (inside && known(scene.y, v)) dots.push([x, v, i.c]); }
      }
      trace = { x, y: dots.length ? dots[0][1] : null, line: true, dots, rows, head: `${scene.x.label || 'x'} = ${sayX(x)}` };
      return;
    }
    const raster = scene.items.find(i => i.k === 'raster');
    if (raster) {
      const r = raster.rect, i = Math.floor((x - r[0]) / (r[1] - r[0]) * raster.nx), j = Math.floor((y - r[2]) / (r[3] - r[2]) * raster.ny);
      const v = i >= 0 && j >= 0 && i < raster.nx && j < raster.ny ? values(raster)[j * raster.nx + i] : NaN;
      if (raster.cells) { if (!isNaN(v)) trace = { x: i + 1, y: j + 1, dots: [], rows: [[null, num(v)]], head: `row ${raster.ny - j}, column ${i + 1}` }; return; }
      trace = { x, y, dots: [], rows: [[null, isNaN(v) ? 'undefined' : `≈ ${num(v, 3)}`]], head: `(${sayX(x)}, ${sayY(y)})` };
      return;
    }
    // nearest point on any curve or dot
    let best = [22, null];
    for (const i of scene.items) {
      if (typeof i.c === 'number' && hidden.has(i.c)) continue;
      const ps = i.k === 'line' ? i.p : i.k === 'dots' ? [i.p] : [];
      for (const p of ps) for (let k = 0; k < p.length; k += 2) {
        let a = X(p[k]), b = Y(p[k + 1]), q = [p[k], p[k + 1]];
        if (i.k === 'line' && k + 3 < p.length) { const c = X(p[k + 2]) - a, d = Y(p[k + 3]) - b, m = c * c + d * d, s = m ? Math.min(Math.max(((px - a) * c + (py - b) * d) / m, 0), 1) : 0; a += c * s; b += d * s; q = [p[k] + (p[k + 2] - p[k]) * s, p[k + 1] + (p[k + 3] - p[k + 1]) * s]; }
        const d = Math.hypot(a - px, b - py);
        if (d < best[0]) best = [d, q, i.c, i.k === 'dots' && i.rows?.[k / 2], i.k === 'dots' && i.labels?.[k / 2]];
      }
    }
    if (best[1]) trace = { x: best[1][0], y: best[1][1], dots: [[...best[1], best[2]]], rows: [[typeof best[2] === 'number' ? best[2] : null, `(${sayX(best[1][0])}, ${sayY(best[1][1])})`, label(best[2])], ...(best[4] ? [[null, best[4]]] : []), ...inRow(best[3])] };
  }
  function cross() {
    if (!trace) return;
    if (trace.line) { g.strokeStyle = ink.dim; g.lineWidth = 1; g.beginPath(); g.moveTo(X(trace.x), box.t); g.lineTo(X(trace.x), box.t + box.h); g.stroke(); }
    for (const [x, y, c] of trace.dots) { g.beginPath(); g.arc(X(x), Y(y), 5, 0, 7); g.fillStyle = typeof c === 'number' ? ink.s[c % 8] : ink.ink; g.strokeStyle = ink.bg; g.lineWidth = 2; g.fill(); g.stroke(); }
  }
  function showTip(say) {
    tip.hidden = !trace;
    if (!trace) return;
    tip.replaceChildren(...(trace.head ? [el('div', {}, el('span', { textContent: trace.head }))] : []), ...trace.rows.map(([c, v, n]) => {
      const key = c == null || (trace.rows.length === 1 && !n) ? null : el('i');
      if (key) key.style.setProperty('--c', ink.s[c % 8]);
      return el('div', {}, key, el('b', { textContent: v }), n ? el('span', { textContent: n }) : null);
    }));
    const x = trace.px ?? X(trace.x), y = trace.py ?? (trace.y == null ? box.t + 20 : Y(trace.y)), w = tip.offsetWidth, h = tip.offsetHeight;
    const left = x + 14 + w < W ? x + 14 : Math.max(2, x - 14 - w);
    tip.style.transform = `translate(${Math.min(left, W - w - 2)}px,${Math.min(Math.max(y - h - 12 < 2 ? y + 14 : y - h - 12, 2), H - h - 2)}px)`;
    if (say) live.textContent = [trace.head, ...trace.rows.map(r => `${r[2] ? `${r[2]}: ` : ''}${r[1]}`)].filter(Boolean).join(', ');
  }
  const point = (px, py, keyboard) => { readAt(px, py, keyboard); showTip(keyboard); draw(); };
  const leave = () => { trace = null; focusPoint = null; showTip(); draw(); };

  // ---------- moving the view ----------
  const same = (a, b) => ['x', 'y'].every(k => a[k].every((v, i) => Math.abs(v - b[k][i]) < 1e-9 * (Math.abs(b[k][1] - b[k][0]) || 1)));
  const legal = v => ['x', 'y'].every(k => { const w = v[k][1] - v[k][0], m = Math.max(Math.abs(v[k][0]), Math.abs(v[k][1])); const h = home[k][1] - home[k][0]; return isFinite(m) && w > 1e-9 * m && w > 1e-12 * h && w < 1e6 * h && (!scene[k].log || m < 300); });
  /** The button is only there while there is something to go back from. Who pressed it goes on at the picture. */
  const reset = off => { if (off && document.activeElement === back) canvas.focus({ preventScroll: true }); back.disabled = off; };
  function set(v) {
    if (!legal(v) || pie()) return;
    view = v;
    reset(same(view, home));
    draw();
    clearTimeout(timer);
    if (!scene.live) return;
    if (opts.resample) timer = setTimeout(refresh, 140);
    else warn.say(same(view, home) || ['x', 'y'].every(k => known(scene[k], inv(scene[k], view[k][0])) && known(scene[k], inv(scene[k], view[k][1]))) ? '' : `Only x from ${num(scene.x.lo, 3)} to ${num(scene.x.hi, 3)} and y from ${num(scene.y.lo, 3)} to ${num(scene.y.hi, 3)} was computed; there may be more outside it.`);
  }
  async function refresh() {
    const n = ++ticket, a = s => [inv(scene.x, s[0]), inv(scene.x, s[1])], b = s => [inv(scene.y, s[0]), inv(scene.y, s[1])];
    stage.classList.add('busy');
    try {
      const s = await opts.resample({ x: a(view.x), y: b(view.y), width: Math.round(box.w), height: Math.round(box.h) });
      if (n === ticket) take(s);
    } catch (e) { if (n === ticket) warn.say(failed(e)); }
    if (n === ticket) stage.classList.remove('busy');
  }
  function go(to) {
    cancelAnimationFrame(tween);
    const from = view, t0 = performance.now(), dur = still() ? 0 : 180;
    const run = t => {
      const s = dur ? Math.min((t - t0) / dur, 1) : 1, e = 1 - (1 - s) ** 3, mix = (p, q) => [p[0] + (q[0] - p[0]) * e, p[1] + (q[1] - p[1]) * e];
      set({ x: mix(from.x, to.x), y: mix(from.y, to.y) });
      if (s < 1) tween = requestAnimationFrame(run);
    };
    if (dur) tween = requestAnimationFrame(run); else run(t0);
  }
  const about = (r, c, k) => [c + (r[0] - c) * k, c + (r[1] - c) * k];
  const scaled = (k, px = box.l + box.w / 2, py = box.t + box.h / 2) => ({ x: about(view.x, fwd(scene.x, unX(px)), k), y: about(view.y, fwd(scene.y, unY(py)), k) });
  const zoom = k => go(scaled(k));
  const shifted = (dx, dy, from = view) => { const u = dx / box.w * (from.x[1] - from.x[0]), v = dy / box.h * (from.y[1] - from.y[0]); return { x: from.x.map(a => a - u), y: from.y.map(a => a + v) }; };

  const pos = e => { const r = canvas.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
  const fingers = new Map();
  /** Two fingers: how far they are apart, and the place between them. */
  const pair = () => { const [a, b] = [...fingers.values()]; return { pinch: Math.max(1, Math.hypot(a[0] - b[0], a[1] - b[1])), mid: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2] }; };
  canvas.addEventListener('pointerdown', e => {
    fingers.set(e.pointerId, pos(e));
    if (fingers.size === 1) drag = { at: pos(e), moved: false }; else if (fingers.size === 2) drag = pair();
    canvas.setPointerCapture(e.pointerId);
  });
  canvas.addEventListener('pointermove', e => {
    const p = pos(e);
    if (!fingers.has(e.pointerId)) { point(...p); return; }
    fingers.set(e.pointerId, p);
    if (drag && drag.pinch && fingers.size === 2) {
      // What lay between the fingers stays between them
      const next = pair();
      set(shifted(next.mid[0] - drag.mid[0], next.mid[1] - drag.mid[1], scaled(drag.pinch / next.pinch, ...drag.mid)));
      drag = next;
    } else if (drag && drag.at) {
      const dx = p[0] - drag.at[0], dy = p[1] - drag.at[1];
      if (!drag.moved && Math.hypot(dx, dy) < 4) return;
      // on a touch screen a single finger reads values along the curve; two fingers move the view
      if (e.pointerType === 'touch') { point(...p); return; }
      drag.moved = true;
      canvas.classList.add('drag');
      trace = null;
      showTip();
      set(shifted(dx, dy));
      drag.at = p;
    }
  });
  const up = e => { const p = pos(e); fingers.delete(e.pointerId); if (e.type === 'pointercancel') leave(); else if (drag && drag.at && !drag.moved) point(...p); if (!fingers.size) { drag = null; canvas.classList.remove('drag'); } };
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', up);
  canvas.addEventListener('pointerleave', e => { if (e.pointerType !== 'touch' && !fingers.size && document.activeElement !== canvas) leave(); });
  canvas.addEventListener('wheel', e => {
    // Plain scrolling belongs to the page
    if (!e.ctrlKey && !e.metaKey) return;
    e.preventDefault();
    set(scaled(Math.exp(Math.max(-60, Math.min(60, e.deltaY)) * 0.004), ...pos(e)));
  }, { passive: false });
  canvas.addEventListener('dblclick', e => go(scaled(0.5, ...pos(e))));
  let cursor = 0.5, at = 0;
  /** Places to step through with the arrow keys when the picture isn't a graph over x. */
  function stops() {
    if (pie()) return pie().p.map((_, k) => part(pie(), k));
    const bars = scene.items.find(i => i.k === 'bars');
    if (bars) return bars.b.map((b, k) => ({ bar: [bars, k], x: bars.h ? b[3] : (b[0] + b[1]) / 2, y: bars.h ? (b[0] + b[1]) / 2 : b[3], dots: [], rows: [[b[4], b[5]]] })).filter(t => !hidden.has(t.rows[0][0]));
    const spot = (x, y, c, text) => ({ x, y, dots: [[x, y, c]], rows: [[c, text || `(${sayX(x)}, ${sayY(y)})`, text ? '' : label(c)]] });
    let out = marked().map(f => spot(f.x, f.y, f.s, f.text));
    const seen = i => typeof i.c === 'number' && !hidden.has(i.c);
    if (!out.length) for (const i of scene.items) if (i.k === 'dots' && seen(i)) for (let k = 0; k < i.p.length; k += 2) out.push(spot(i.p[k], i.p[k + 1], i.c));
    if (!out.length) for (const i of scene.items) if (i.k === 'line' && seen(i)) for (const p of i.p) { const n = Math.max(2, 2 * Math.floor(p.length / 32)); for (let k = 0; k + 1 < p.length; k += n) out.push(spot(p[k], p[k + 1], i.c)); }
    out = out.filter(t => X(t.x) >= box.l - 1 && X(t.x) <= box.l + box.w + 1 && Y(t.y) >= box.t - 1 && Y(t.y) <= box.t + box.h + 1);
    return out.sort((a, b) => a.x - b.x || a.y - b.y);
  }
  /** Move the reading by keyboard. */
  function read(d) {
    const gs = graphs();
    if (scene.items.some(i => i.k === 'raster') || (scene.live && gs.length && gs.every(i => i.graph))) {
      cursor = Math.min(Math.max((trace ? (X(trace.x) - box.l) / box.w : cursor) + d * 0.01, 0), 1);
      point(box.l + cursor * box.w, box.t + box.h / 2, true);
      return;
    }
    const s = stops();
    if (!s.length) return;
    at = Math.min(Math.max(at + d, 0), s.length - 1);
    trace = s[at];
    showTip(true);
    draw();
  }
  canvas.addEventListener('keydown', e => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const s = e.shiftKey, dir = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
    if (dir && (s || dir[1])) { set(shifted(-dir[0] * box.w * 0.08, -dir[1] * box.h * 0.08)); }
    else if (dir) read(dir[0]);
    else if (e.key === '+' || e.key === '=') zoom(0.6);
    else if (e.key === '-') zoom(1 / 0.6);
    else if (e.key === '0' || e.key === 'Home') go(home);
    else if (e.key === 'Escape') leave();
    else return;
    e.preventDefault();
  });
  canvas.addEventListener('focus', () => { if (canvas.matches(':focus-visible')) read(0); });
  canvas.addEventListener('blur', leave);

  // ---------- the parts around the picture ----------
  function around() {
    title.textContent = scene.title;
    title.hidden = !scene.title;
    legend.hidden = !scene.legend.length;
    for (const b of moves) b.hidden = !!pie();
    legend.replaceChildren(...scene.legend.map(([c, n]) => {
      const line = scene.items.find(q => q.k === 'line' && q.c === c), i = el('i', { className: line && line.dash ? `d${+line.dash}` : '' });
      i.style.setProperty('--c', `var(--q${c % 8})`);
      const b = el('button', { type: 'button', title: 'Show or hide' }, i, n);
      b.setAttribute('aria-pressed', !hidden.has(c));
      b.addEventListener('click', () => { hidden.has(c) ? hidden.delete(c) : hidden.add(c); b.setAttribute('aria-pressed', !hidden.has(c)); draw(); });
      return b;
    }));
    const st = status(scene);
    const pts = el('details', { open: points.open });
    const rows = scene.features.slice(0, 80), gs = scene.live ? graphs().filter(i => i.graph) : [];
    if (rows.length) pts.append(el('summary', { textContent: `Notable points (${scene.features.length})` }), el('ul', { className: 'qp-points' }, ...rows.map(f => {
      const i = el('i');
      i.style.setProperty('--c', `var(--q${f.s % 8})`);
      const b = el('button', { type: 'button' }, i, el('span', { textContent: '' }), f.text, el('span', { textContent: GRADE[f.grade].replace('.', '').toLowerCase() }));
      b.addEventListener('click', () => { focusPoint = f; if (f.x != null && f.y != null) { trace = { x: f.x, y: f.y, dots: [[f.x, f.y, f.s]], rows: [[null, f.text]] }; showTip(); } draw(); });
      return el('li', {}, b);
    })));
    pts.hidden = !rows.length;
    const table = el('details');
    table.append(el('summary', { textContent: 'Table of values' }));
    table.hidden = !gs.length && !scene.items.some(i => ['bars', 'dots', 'pie'].includes(i.k));
    table.addEventListener('toggle', () => { if (!table.isConnected) return; tabled = table.open; if (tabled && table.childElementCount === 1) table.append(tabulate(gs)); });
    table.open = tabled && !table.hidden;
    stat.replaceWith(st);
    points.replaceWith(pts);
    stat = st;
    points = pts;
    fig.querySelectorAll('.qp-table').forEach(n => n.remove());
    table.className = 'qp-table';
    fig.append(st, pts, table);
    canvas.setAttribute('aria-label', `${scene.title || scene.source.length < 300 && scene.source || 'Graph'}. ${scene.reason}. ${scene.features.slice(0, 12).map(f => f.text).join('. ')}. Use the left and right arrow keys to read values, plus and minus to zoom.`);
  }
  function tabulate(gs) {
    const head = [scene.x.label || 'x'], rows = [];
    if (gs.length) {
      gs.forEach(i => head.push(label(i.c) || 'value'));
      const n = scene.x.pi ? null : 10;
      const xs = n ? [...Array(n + 1).keys()].map(k => inv(scene.x, view.x[0] + (view.x[1] - view.x[0]) * k / n)) : ticks(scene.x, view.x, 9).map(t => t[0]);
      for (const x of xs) rows.push([sayX(x), ...gs.map(i => { const v = valueAt(i, x); return !known(scene.x, x) ? 'not computed' : v == null ? 'undefined' : Array.isArray(v) ? `${num(v[0], 3)} to ${num(v[1], 3)}` : Y(v) < box.t || Y(v) > box.t + box.h || !known(scene.y, v) ? 'out of view' : sayY(v); })]);
    } else {
      const b = scene.items.find(i => i.k === 'bars'), d = scene.items.filter(i => i.k === 'dots');
      if (pie()) { head.splice(0, 1, 'part', 'value'); for (const p of pie().p) rows.push([p[2] || String(rows.length + 1), p[3]]); }
      else if (b) { head.splice(0, 1, 'bar'); for (const r of b.b.slice(0, 200)) rows.push([r[5]]); }
      else { head.push('y'); for (const i of d) for (let k = 0; k < i.p.length && rows.length < 200; k += 2) rows.push([named(scene.x, i.p[k]) ?? (scene.x.date ? moment(i.p[k]) : num(i.p[k])), num(i.p[k + 1])]); }
    }
    return el('div', { className: 'qp-scroll' }, el('table', {}, el('thead', {}, el('tr', {}, ...head.map(h => { const c = el('th', { textContent: h }); c.scope = 'col'; return c; }))), el('tbody', {}, ...rows.map(r => el('tr', {}, ...r.map(c => el('td', { textContent: c })))))));
  }
  function save() {
    const t = trace;
    trace = null;
    paintAll();
    canvas.toBlob(b => { const a = el('a', { href: URL.createObjectURL(b), download: 'quod-plot.png' }); a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1000); });
    trace = t;
  }
  function take(s) {
    const why = fault(s) || (s.dim === 2 ? '' : 'it is a solid picture');
    if (why) throw Error(why);
    warn.say('');
    stage.classList.remove('busy');
    scene = s;
    palette();
    if (trace && !trace.line) { trace = null; showTip(); }
    around();
    draw();
  }
  function build() {
    if (ctl) ctl.remove();
    ctl = controls(scene, async v => {
      if (!opts.control) return;
      const n = ++ticket;
      try { const s = await opts.control(v, same(view, home) ? null : { x: view.x.map(u => inv(scene.x, u)), y: view.y.map(u => inv(scene.y, u)) }); if (n === ticket) { const moved = !same(view, home); take(s); if (!moved) rehome(); } } catch (e) { if (n === ticket) { stage.classList.remove('busy'); warn.say(failed(e)); } }
    });
    if (ctl) stage.after(ctl);
  }
  /** Back to the window the scene asks for, grown where circles need it to stay round. */
  function rehome() {
    view = start(scene);
    frameBox();
    home = { x: [...view.x], y: [...view.y] };
    reset(true);
  }
  build();
  layout();
  rehome();
  around();
  paintAll();
  const ro = new ResizeObserver(() => { const w = stage.clientWidth; if (w && Math.abs(w - W) > 0.5) { layout(); paintAll(); } });
  ro.observe(stage);
  const unwatch = watchTheme(() => { palette(); draw(); }, () => { palette(); paintAll(); });
  return {
    complain: warn.say,
    update(s) { ticket++; clearTimeout(timer); cancelAnimationFrame(tween); hidden.clear(); trace = null; focusPoint = null; at = 0; cursor = 0.5; take(s); build(); layout(); rehome(); showTip(); draw(); },
    get view() { return { x: view.x.map(u => inv(scene.x, u)), y: view.y.map(u => inv(scene.y, u)) }; },
    destroy() { ticket++; ro.disconnect(); unwatch(); cancelAnimationFrame(frame); cancelAnimationFrame(tween); clearTimeout(timer); fig.remove(); },
  };
}
window.QuodPlot = { mount, num, linear, bytes, el, controls, status, watchTheme, isDark, still, sequential, fault, oops, failed, low };
})();
