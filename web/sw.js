// Keeps the last copy of every page, of the engine and of the tables that were used, so that Quod opens without a connection
// after the first visit.
// With a connection the server's copy always wins, so nobody is left with an old engine.
'use strict';
const KEEP = 'quod', PATIENCE = 4000;
const FILES = ['./', 'theme.js', 'style.css', 'cards.css', 'app.js', 'cards.js', 'worker.js', 'plot.js', 'plot3d.js', 'core.wasm', 'rest.wasm', 'credits.html',
  'notebook.html', 'notebook.css', 'notebook.js', 'notebook.wasm', 'help.js', 'docs.css', 'docs.js', 'docs/index.html', 'docs/learn.html', 'docs/examples.html', 'docs/names.html', 'docs/search.js'];
addEventListener('install', e => e.waitUntil((async () => {
  const c = await caches.open(KEEP);
  // A server without the notebook still gets its other pages kept.
  await Promise.allSettled(FILES.map(f => c.add(f)));
  // The tables that proofs in every subject need: an answer that worked with a connection works without one
  await fetch('packs/kept.txt').then(async r => r.ok && Promise.all((await r.text()).trim().split('\n').map(f => pack(new Request(`packs/${f}`))))).catch(() => {});
  await skipWaiting();
})()));
addEventListener('activate', e => e.waitUntil(clients.claim()));
/** A pack is called by its content, so the copy that is here is right, and nobody waits for the server. Of each only the
    newest is kept. */
async function pack(r) {
  const c = await caches.open(KEEP), old = await c.match(r);
  if (old) return old;
  const a = await fetch(r);
  if (a.ok) {
    const what = u => u.replace(/-[0-9a-f]{16}\.pack$/, '');
    for (const k of await c.keys()) if (k.url.endsWith('.pack') && what(k.url) === what(r.url)) await c.delete(k);
    await c.put(r, a.clone());
  }
  return a;
}
addEventListener('fetch', e => {
  const r = e.request;
  if (r.method !== 'GET' || !r.url.startsWith(registration.scope)) return;
  if (r.url.endsWith('.pack')) { e.respondWith(pack(r)); return; }
  const got = fetch(r, { cache: 'no-cache' });
  e.waitUntil(got.then(async a => { const copy = a.ok && a.clone(); if (copy) await (await caches.open(KEEP)).put(r, copy); }).catch(() => {}));
  e.respondWith((async () => {
    const old = await caches.match(r, { ignoreSearch: true });
    if (!old) return got;
    const late = new Promise(ok => setTimeout(ok, PATIENCE, old));
    return Promise.race([got.catch(() => old), late]);
  })());
});
