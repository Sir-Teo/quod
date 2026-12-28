// The documentation beside the notebook: the page of the name where the caret is, in a frame, so that its examples run and
// its search finds. Loaded by notebook.js, whose names it uses; a notebook that was saved as one page goes without it.
'use strict';
{
const PAGES = 'docs/', side = $('#about'), button = $('#about-toggle');
const frame = el('iframe', { title: 'Documentation' }), shut = el('button', { className: 'tool', type: 'button', textContent: 'Close', onclick: () => open(false) });
const whole = el('a', { textContent: 'Open the page', target: '_blank', href: `${PAGES}index.html` });
frame.onload = () => { try { whole.href = frame.contentWindow.location.href; frame.contentWindow.addEventListener('keydown', e => { if (e.key === 'Escape' && !e.defaultPrevented) leave(); }); } catch { /* a page from elsewhere keeps its address to itself */ } };
side.append(el('div', {}, whole, shut), frame);
const known = new Map(); // name → is there a page about it
const page = name => `${PAGES}ref/${name.replace(/\$/g, '_')}.html`;
/** Is there a page? Asked once for every name; without the documentation the answer is no. */
const has = name => /^\p{Ll}/u.test(name) ? Promise.resolve(false) /* somebody's own name */ : known.get(name) ?? known.set(name, fetch(page(name)).then(r => r.ok, () => { known.delete(name); return false; })).get(name);
let told = '', back = null;
const leave = () => { open(false); if (document.activeElement === document.body || document.activeElement === frame) button.focus(); };
function open(yes) {
  if (yes && innerWidth < 1500 && !pal.hidden) palette(false); // there is room for one of the two
  side.hidden = !yes;
  document.body.classList.toggle('about', yes);
  button.setAttribute('aria-expanded', yes);
  if (!yes) { told = ''; if (back?.isConnected) back.focus(); }
}
function turn(to) {
  if (new URL(to, location.href).href !== (frame.contentWindow?.location.href || '')) frame.contentWindow ? frame.contentWindow.location.replace(to) : frame.src = to;
}
/** The name under the caret, or the function whose brackets it is in. */
function name() {
  const a = document.activeElement, c = a && a.tagName === 'TEXTAREA' && [...cells.values()].find(c => c.area === a);
  if (!c || c.data.kind !== 'code') return '';
  const t = a.value, at = a.selectionStart, w = /[\p{L}$][\p{L}\p{N}$]*$/u.exec(t.slice(0, at))?.[0] ?? '', rest = /^[\p{L}\p{N}$]*/u.exec(t.slice(at))[0];
  return /^[\p{Lu}$]/u.test(w + rest) ? w + rest : inside(t, at)?.[0] ?? '';
}
async function tell(about) {
  if (!side.hidden && about === told) return true;
  if (about && !await has(about)) return false;
  told = about;
  if (side.hidden) back = document.activeElement;
  open(true);
  turn(about ? page(about) : `${PAGES}index.html`);
  return true;
}
/** Without a page there is still the line that the language has about its own names. */
function line(about) {
  const k = KNOWN.get(about);
  banner(k ? `${k[1]}: ${k[2]}` : `There is no function called ${about}.`, [], 8000);
}
button.hidden = false;
button.onmousedown = e => e.preventDefault(); // the caret stays where it is
button.onclick = async e => {
  if (!side.hidden) { open(false); return; }
  const r = await fetch(`${PAGES}index.html`).catch(() => null);
  if (!r?.ok) { banner(r ? 'The documentation is missing here. Run scripts/build-web.sh.' : 'There is no connection, and the documentation was not kept.', [], 8000); return; }
  if (!await tell(name())) await tell('');
  if (!e.detail) whole.focus(); // whoever came with the keyboard goes on in the panel
};
// The open panel follows the caret, once it rests
let resting = 0;
document.addEventListener('selectionchange', () => {
  if (side.hidden) return;
  clearTimeout(resting);
  resting = setTimeout(() => { const n = name(); if (n && n !== told && !side.hidden) tell(n); }, 400);
});
addEventListener('keydown', e => {
  if (e.key === 'F1') {
    const n = name();
    if (n) { e.preventDefault(); e.stopImmediatePropagation(); tell(n).then(ok => ok || line(n)); }
    return;
  }
  if (e.key === 'Escape' && !side.hidden && (side.contains(document.activeElement) || document.activeElement === button)) { leave(); return; }
  // ?Plot asks about Plot and is no calculation
  const a = e.target, c = e.key === 'Enter' && a.tagName === 'TEXTAREA' && [...cells.values()].find(c => c.area === a);
  const asked = c && c.data.kind === 'code' && /^\s*\?\??\s*([\p{L}$][\p{L}\p{N}$]*)\s*$/u.exec(a.value);
  if (!asked) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  popdown();
  // Without a page the notebook answers with the line it has itself
  tell(asked[1]).then(ok => { if (ok) { a.value = ''; typed(c, a); } else { run([c.data.id]); if (document.activeElement === a) onward(c.data.id, true); } });
}, true);
// A page in the panel hands over an example
addEventListener('message', e => {
  if (e.source !== frame.contentWindow || e.origin !== location.origin || typeof e.data?.quod !== 'string') return;
  const c = active();
  run([insert(c ? index(c.data.id) + 1 : S.order.length, 'code', e.data.quod)]);
});
}
