'use strict';
const $ = s => document.querySelector(s);
const el = (tag, props = {}, ...kids) => {
  const n = Object.assign(document.createElement(tag), props);
  n.append(...kids.filter(k => k != null));
  return n;
};
const math = (ml, cls) => { const n = el('span', { className: cls || 'm' }); n.innerHTML = ml; return n; };
// MathML comes from our own engine, which escapes every name and string it prints.
const show = (e, cls) => e.mathml ? math(e.mathml, cls) : el('code', { className: cls || '', textContent: e.text });

// "Solve [equation] for x": a request in words around its mathematics
const reads = r => [r.verb && el('span', { textContent: r.verb }), r.mathml && math(r.mathml), r.tail && el('span', { textContent: r.tail })].filter(Boolean);

// ---------- engine ----------
const LIMIT = 20000;
let worker, seq = 0, busy = null, defs = [];
const waiting = new Map();
function boot() {
  worker = new Worker('worker.js');
  worker.onmessage = ({ data }) => { const f = waiting.get(data.id); waiting.delete(data.id); f && f(data); };
  worker.onerror = e => { for (const f of waiting.values()) f({ crash: e.message }); waiting.clear(); };
}
function send(kind, text) {
  return new Promise(ok => { const id = ++seq; waiting.set(id, ok); worker.postMessage({ id, kind, text }); });
}
async function restart() {
  worker.terminate();
  for (const f of waiting.values()) f({ stopped: true });
  waiting.clear();
  boot();
  for (const d of defs) await send('answer', d); // bring definitions back
}
boot();

// ---------- grades ----------
const GRADES = {
  proved: ['Proved', 'An exact check succeeded'],
  checked: ['Checked', 'Numerical evidence agrees'],
  unverified: ['Unverified', 'No independent check succeeded'],
};
const mark = g => el('span', { className: `mark ${g}`, title: (GRADES[g] || [''])[0] });

// ---------- asking ----------
const q = $('#q'), preview = $('#preview');
const grow = () => { q.style.height = 'auto'; q.style.height = q.scrollHeight + 'px'; };
let pt = 0;
q.addEventListener('input', () => {
  grow();
  clearTimeout(pt);
  pt = setTimeout(async () => {
    const t = q.value;
    if (!t.trim()) { preview.replaceChildren(); return; }
    if (busy) return;
    const r = await send('preview', t);
    if (q.value !== t || busy || !r.out) return;
    preview.replaceChildren(...(r.out.ok ? [el('span', { className: 'dim', textContent: 'Reads as' }), ...(r.out.reading ? reads(r.out.reading) : [r.out.text])] : []));
  }, 90);
});
q.addEventListener('keydown', e => {
  if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); $('#ask').requestSubmit(); }
});
$('#ask').addEventListener('submit', e => { e.preventDefault(); busy ? stop() : ask(q.value); });
function stop() { busy.why = 'Stopped.'; restart(); }
async function ask(text) {
  text = text.trim();
  if (!text || busy) return;
  const box = el('article', { className: 'entry', ariaBusy: 'true' }, el('p', { className: 'dim', textContent: 'Working…' }));
  $('#start').hidden = true;
  $('#reset').hidden = false;
  $('#entries').prepend(box);
  preview.replaceChildren();
  const me = busy = { why: '' };
  $('#go').textContent = 'Stop';
  const timer = setTimeout(() => { me.why = `Stopped after ${LIMIT / 1000} seconds.`; restart(); }, LIMIT);
  const r = await send('answer', text);
  clearTimeout(timer);
  busy = null;
  $('#go').textContent = 'Compute';
  box.removeAttribute('aria-busy');
  if (r.out) {
    if (r.out.defines) defs.push(text);
    render(box, r.out, r.ms);
    history.replaceState(null, '', '#' + encodeURIComponent(text));
  } else {
    if (r.crash) restart();
    render(box, { ok: false, query: text, error: me.why || `The engine ran out of room on this one and was restarted. ${r.crash || ''}` });
  }
  q.focus({ preventScroll: true });
  q.select();
}
const reuse = text => { q.value = text; grow(); scrollTo({ top: 0 }); ask(text); };

// ---------- answers ----------
function render(box, a, ms) {
  const head = el('div', { className: 'asked' },
    el('button', { className: 'query', type: 'button', textContent: a.query, title: 'Edit this question', onclick: () => { q.value = a.query; grow(); q.focus(); scrollTo({ top: 0 }); } }));
  if (!a.ok) {
    box.replaceChildren(head, el('p', { className: 'error', role: 'alert', textContent: a.error }));
    return;
  }
  const kids = [head];
  const plainInput = a.grade === 'none' && a.result && a.input;
  if (a.reading && !plainInput && !/\[|:=/.test(a.query)) kids.push(el('div', { className: 'read' }, ...reads(a.reading)));
  const main = el('div', { className: 'result' });
  if (a.printed.length && a.result) kids.push(el('pre', { textContent: a.printed.join('\n') }));
  if (a.words) main.append(el('p', { className: 'words', textContent: a.words }));
  else if (a.result) {
    if (a.result.lines.length) main.append(el('div', { className: 'lines' }, ...a.result.lines.map(l => math(l))));
    else main.append(show(a.result));
  }
  if (a.decimal) main.append(el('p', { className: 'decimal' }, (a.decimal.text.length < 18 ? '= ' : '≈ ') + a.decimal.text));
  if (main.childNodes.length) kids.push(main);
  if (GRADES[a.grade]) {
    kids.push(el('p', { className: `grade ${a.grade}` }, mark(a.grade), el('strong', { textContent: GRADES[a.grade][0] }), el('span', { textContent: a.reason })));
  }
  if (a.conditions.length) {
    kids.push(el('p', { className: 'when' }, el('span', { className: 'dim', textContent: 'Valid when' }), ...a.conditions.map(c => show(c))));
  }
  if (a.notes.length) kids.push(el('ul', { className: 'notes' }, ...a.notes.map(n => el('li', { textContent: n }))));
  if (a.plot) kids.push(plot(a.plot, a.plot.curves.length === 2 && NAMES[a.title]));
  if (a.grade === 'none' && a.reason) kids.push(el('p', { className: 'dim small', textContent: a.reason }));
  if (a.related.length) {
    kids.push(el('dl', { className: 'related' }, ...a.related.flatMap(r => [
      el('dt', {}, mark(r.grade), el('button', { type: 'button', textContent: r.title, title: 'Open with steps', onclick: () => reuse(r.query) })),
      el('dd', {}, ...(r.result.lines.length ? r.result.lines.map(l => math(l)) : [r.result.text === '{}' ? 'None' : show(r.result)])),
    ])));
  }
  if (a.steps.length) kids.push(el('details', { className: 'steps', open: a.show_steps }, el('summary', { textContent: 'Show the steps' }), el('ol', {}, ...a.steps.map(step))));
  const tools = el('div', { className: 'tools' });
  const copy = (label, text) => {
    const b = el('button', { className: 'plain', type: 'button', textContent: label });
    b.onclick = async () => {
      try { await navigator.clipboard.writeText(text); b.textContent = 'Copied'; } catch { b.textContent = 'Copy blocked'; }
      setTimeout(() => { b.textContent = label; }, 1200);
    };
    return b;
  };
  if (a.result) {
    tools.append(copy('Copy', a.result.text));
    if (a.result.tex) tools.append(copy('Copy TeX', a.result.tex));
  }
  tools.append(copy('Copy link', location.origin + location.pathname + '#' + encodeURIComponent(a.query)));
  if (ms != null) tools.append(el('span', { className: 'dim small', textContent: ms < 1 ? 'under 1 ms' : `${Math.round(ms)} ms` }));
  kids.push(tools);
  box.replaceChildren(...kids);
  fit(main);
}
// Shrink a wide formula before letting it scroll.
function fit(n) {
  n.style.fontSize = '';
  let px = parseFloat(getComputedStyle(n).fontSize);
  while (n.scrollWidth > n.clientWidth + 1 && px > 15) n.style.fontSize = `${--px}px`;
}
addEventListener('resize', () => document.querySelectorAll('.result').forEach(fit));
function step(s) {
  return el('li', {},
    el('p', { className: 'rule' }, ...s.rule.map(p => typeof p === 'string' ? p : math(p.mathml)), s.checked ? el('span', { className: 'mark proved', title: 'This line was checked on its own' }) : null),
    el('div', { className: 'eq' }, math(s.lhs), el('span', { textContent: s.leads ? ' ⇒ ' : ' = ' }), math(s.rhs)),
    s.steps.length ? el('ol', {}, ...s.steps.map(step)) : null);
}

// ---------- plots ----------
const NS = 'http://www.w3.org/2000/svg';
const svg = (tag, at = {}, ...kids) => { const n = document.createElementNS(NS, tag); for (const k in at) n.setAttribute(k, at[k]); n.append(...kids); return n; };
function ticks(a, b, n) {
  const raw = (b - a) / n, p = 10 ** Math.floor(Math.log10(raw));
  const st = [1, 2, 5, 10].map(k => k * p).find(k => k >= raw * 0.99);
  const out = [];
  for (let k = Math.ceil(a / st - 1e-9); k * st <= b + st * 1e-9; k++) out.push(+(k * st).toPrecision(12));
  return out;
}
const fmt = v => v === 0 ? '0' : Math.abs(v) >= 1e5 || Math.abs(v) < 1e-3 ? v.toExponential(1).replace('e+', 'e') : String(+v.toPrecision(4)).replace('-', '−');
function range(p) {
  const v = p.curves.flatMap(c => c.y.filter(y => y != null)).sort((a, b) => a - b);
  let lo = v[0], hi = v[v.length - 1];
  // Poles and steep growth would flatten everything else, so frame the bulk of the values.
  const a = v[Math.floor(v.length * 0.08)], b = v[Math.ceil(v.length * 0.92) - 1], w = Math.max(b - a, 1e-9);
  if (hi > b + 2.5 * w) hi = b + 0.8 * w;
  if (lo < a - 2.5 * w) lo = a - 0.8 * w;
  if (hi - lo < 1e-9) { lo -= 1; hi += 1; }
  if (lo > 0 && lo < (hi - lo) * 0.5) lo = 0;
  if (hi < 0 && -hi < (hi - lo) * 0.5) hi = 0;
  const pad = (hi - lo) * 0.06;
  return [lo - pad, hi + pad];
}
const NAMES = { Integral: ['Integrand', 'Antiderivative'], Derivative: ['Function', 'Derivative'], 'Series expansion': ['Function', 'Series'], 'Tangent line': ['Curve', 'Tangent'], Solutions: ['Left side', 'Right side'] };
function plot(p, names) {
  const W = Math.min(720, Math.max(300, $('#entries').clientWidth)), H = Math.round(Math.min(300, W * 0.62)), L = 48, R = 12, T = 10, B = 26;
  const [lo, hi] = range(p), n = p.curves[0].y.length - 1;
  const X = x => L + (x - p.from) / (p.to - p.from) * (W - L - R);
  const Y = y => T + (hi - y) / (hi - lo) * (H - T - B);
  const s = svg('svg', { viewBox: `0 0 ${W} ${H}`, role: 'img', 'aria-label': `Graph of ${p.curves.map(c => c.label).join(' and ')} for ${p.x} from ${p.from} to ${p.to}` });
  for (const t of ticks(p.from, p.to, W < 480 ? 5 : 8)) {
    s.append(svg('line', { class: t === 0 ? 'axis' : 'grid', x1: X(t), x2: X(t), y1: T, y2: H - B }), svg('text', { x: X(t), y: H - 8, 'text-anchor': 'middle' }, fmt(t)));
  }
  for (const t of ticks(lo, hi, 5)) {
    s.append(svg('line', { class: t === 0 ? 'axis' : 'grid', x1: L, x2: W - R, y1: Y(t), y2: Y(t) }), svg('text', { x: L - 7, y: Y(t) + 4, 'text-anchor': 'end' }, fmt(t)));
  }
  p.curves.forEach((c, j) => {
    let d = '', pen = false, prev = null;
    c.y.forEach((y, k) => {
      const jump = prev != null && y != null && Math.abs(y - prev) > (hi - lo) * 0.9 && y * prev < 0; // a pole, not a line
      if (y == null || jump) pen = false;
      if (y != null) {
        const cy = Math.max(-400, Math.min(700, Y(y)));
        d += `${pen ? 'L' : 'M'}${X(p.from + (p.to - p.from) * k / n).toFixed(1)} ${cy.toFixed(1)}`;
        pen = true;
      }
      prev = y;
    });
    s.append(svg('svg', { x: L, y: T, width: W - L - R, height: H - T - B, viewBox: `${L} ${T} ${W - L - R} ${H - T - B}` }, svg('path', { class: `curve s${j % 8 + 1}`, d })));
  });
  const cross = svg('line', { class: 'cross', y1: T, y2: H - B, visibility: 'hidden' });
  const dots = p.curves.map((_, j) => svg('circle', { class: `dot s${j % 8 + 1}`, r: 4.5, visibility: 'hidden' }));
  s.append(cross, ...dots);
  const cell = p.curves.map(() => el('output'));
  const at = el('output');
  const legend = el('div', { className: 'legend' }, ...p.curves.map((c, j) => el('span', {}, el('i', { className: `key s${j % 8 + 1}` }), names ? names[j] : p.curves.length === 1 ? 'Value' : c.mathml ? math(c.mathml) : c.label, cell[j])), at);
  const move = k => {
    const x = p.from + (p.to - p.from) * k / n;
    cross.setAttribute('x1', X(x)); cross.setAttribute('x2', X(x)); cross.setAttribute('visibility', 'visible');
    at.textContent = `at ${p.x} = ${fmt(x)}`;
    p.curves.forEach((c, j) => {
      const y = c.y[k], on = y != null && y >= lo && y <= hi;
      cell[j].textContent = y == null ? ' undefined' : ` = ${fmt(y)}`;
      dots[j].setAttribute('visibility', on ? 'visible' : 'hidden');
      if (on) { dots[j].setAttribute('cx', X(x)); dots[j].setAttribute('cy', Y(y)); }
    });
  };
  const leave = () => { [cross, ...dots].forEach(d => d.setAttribute('visibility', 'hidden')); cell.forEach(c => { c.textContent = ''; }); at.textContent = ''; };
  let k0 = Math.round(n / 2);
  s.addEventListener('pointermove', e => {
    const r = s.getBoundingClientRect(), x = (e.clientX - r.left) / r.width * W;
    k0 = Math.max(0, Math.min(n, Math.round((x - L) / (W - L - R) * n)));
    move(k0);
  });
  s.addEventListener('pointerleave', leave);
  s.tabIndex = 0;
  s.addEventListener('focus', () => move(k0));
  s.addEventListener('blur', leave);
  s.addEventListener('keydown', e => {
    const d = { ArrowLeft: -8, ArrowRight: 8 }[e.key];
    if (d) { e.preventDefault(); k0 = Math.max(0, Math.min(n, k0 + d)); move(k0); }
  });
  return el('figure', {}, legend, s);
}

// ---------- first screen ----------
const EXAMPLES = [
  ['Calculus', ['integrate 1/(x^4+1)', 'derivative of x^x', 'limit of (1+1/n)^n as n -> infinity', 'integrate e^(-x^2) from -infinity to infinity']],
  ['Equations', ['solve x^4 - 10x^2 + 1 = 0', "solve y'' + y = sin(2x)", 'solve x^2 - x > 6', 'solve x^2 + y^2 = 25, x + y = 7']],
  ['Algebra', ['factor x^10 - 1', '(x^2-1)/(x-1)', 'inverse of {{1,2},{3,4}}', 'sum of k^3 from k = 1 to n']],
  ['Numbers', ['100 digits of pi', 'factor 2^67 - 1', '0.1 + 0.2', '60 mph to m/s']],
  ['Programs', ['fib[n_] := fib[n] = If[n < 2, n, fib[n-1] + fib[n-2]]; fib[200]', 'Select[Range[100], PrimeQ]', 'x^2 + y^3 /. {x -> 3, y -> a}', 'Plot[{Sin[x], x - x^3/6}, {x, -4, 4}]']],
];
$('#start').append(
  el('p', { className: 'lede', textContent: 'Ask in plain words or in Wolfram-style code. Every answer says how far it has been verified.' }),
  el('dl', { className: 'legend-grades' }, ...Object.entries(GRADES).flatMap(([g, [n, d]]) => [el('dt', {}, mark(g), n), el('dd', { textContent: d })])),
  el('div', { className: 'examples' }, ...EXAMPLES.map(([t, xs]) => el('section', {}, el('h2', { textContent: t }), el('ul', {}, ...xs.map(x => el('li', {}, el('button', { type: 'button', textContent: x, onclick: () => reuse(x) }))))))),
);
$('#reset').addEventListener('click', () => {
  defs = [];
  restart();
  $('#entries').replaceChildren();
  $('#start').hidden = false;
  $('#reset').hidden = true;
  q.value = '';
  grow();
  history.replaceState(null, '', location.pathname);
  q.focus();
});
function fromLink() {
  let t = '';
  try { t = decodeURIComponent(location.hash.slice(1)); } catch { return; }
  if (t) { q.value = t; grow(); ask(t); }
}
addEventListener('hashchange', fromLink);
fromLink();
q.focus();
