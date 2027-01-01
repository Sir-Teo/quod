// Keeps the last copy of every page, of the core of the engine and of the parts and tables that were used, so that Quod opens
// without a connection after the first visit. The parts that no question needed yet are brought by the page (engine.js).
// With a connection the server's copy always wins, so nobody is left with an old engine.
'use strict';
const KEEP = 'quod', PATIENCE = 4000;
const FILES = ['./', 'theme.js', 'style.css', 'cards.css', 'app.js', 'engine.js', 'cards.js', 'worker.js', 'join.js', 'plot.js', 'plot3d.js', 'unpack.js', 'unpack.wasm', 'core.qz', 'credits.html', 'quod.webmanifest', 'icon-192.png',
  'notebook.html', 'notebook.css', 'notebook.js', 'notebook.qz', 'help.js', 'docs.css', 'docs.js', 'docs/index.html', 'docs/learn.html', 'docs/examples.html', 'docs/names.html', 'docs/search.js'];
addEventListener('install', e => e.waitUntil((async () => {
  const c = await caches.open(KEEP);
  // A server without the notebook still gets its other pages kept.
  await Promise.allSettled(FILES.map(f => c.add(f)));
  // The tables that proofs in every subject need: an answer that worked with a connection works without one
  await fetch('packs/kept.txt').then(async r => r.ok && Promise.all((await r.text()).trim().split('\n').map(f => pack(new Request(`packs/${f}`))))).catch(() => {});
  await skipWaiting();
})()));
addEventListener('activate', e => e.waitUntil(clients.claim()));
/** A part of the engine or a pack is called by its content, so the copy that is here is right, and nobody waits for the server.
    Of each pack only the newest is kept; the parts that no longer belong to the engine are taken away by engine.js. */
async function pack(r) {
  const c = await caches.open(KEEP), old = await c.match(r);
  if (old) return old;
  const a = await fetch(r);
  if (a.ok) {
    const what = u => u.replace(/-[0-9a-f]{16}\.pack$/, '');
    if (r.url.endsWith('.pack')) for (const k of await c.keys()) if (k.url.endsWith('.pack') && what(k.url) === what(r.url)) await c.delete(k);
    await c.put(r, a.clone());
  }
  return a;
}
addEventListener('fetch', e => {
  const r = e.request;
  if (r.method !== 'GET' || !r.url.startsWith(registration.scope)) return;
  if (/\.(pack|part)$/.test(r.url)) { e.respondWith(pack(r)); return; }
  const got = fetch(r, { cache: 'no-cache' });
  e.waitUntil(got.then(async a => { const copy = a.ok && a.clone(); if (copy) await (await caches.open(KEEP)).put(r, copy); }).catch(() => {}));
  e.respondWith((async () => {
    const old = await caches.match(r, { ignoreSearch: true });
    if (!old) return got;
    const late = new Promise(ok => setTimeout(ok, PATIENCE, old));
    return Promise.race([got.catch(() => old), late]);
  })());
});
