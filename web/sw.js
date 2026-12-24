// Keeps the last copy of every page and of the engine, so that Quod opens without a connection after the first visit.
// With a connection the server's copy always wins, so nobody is left with an old engine.
'use strict';
const KEEP = 'quod', PATIENCE = 4000;
const FILES = ['./', 'theme.js', 'style.css', 'cards.css', 'app.js', 'cards.js', 'worker.js', 'plot.js', 'plot3d.js', 'core.wasm', 'rest.wasm', 'credits.html',
  'notebook.html', 'notebook.css', 'notebook.js', 'notebook.wasm', 'help.js', 'docs.css', 'docs.js', 'docs/index.html', 'docs/examples.html', 'docs/names.html', 'docs/search.js'];
addEventListener('install', e => e.waitUntil((async () => {
  const c = await caches.open(KEEP);
  // A server without the notebook still gets its other pages kept.
  await Promise.allSettled(FILES.map(f => c.add(f)));
  await skipWaiting();
})()));
addEventListener('activate', e => e.waitUntil(clients.claim()));
addEventListener('fetch', e => {
  const r = e.request;
  if (r.method !== 'GET' || !r.url.startsWith(registration.scope)) return;
  const got = fetch(r, { cache: 'no-cache' });
  e.waitUntil(got.then(async a => { const copy = a.ok && a.clone(); if (copy) await (await caches.open(KEEP)).put(r, copy); }).catch(() => {}));
  e.respondWith((async () => {
    const old = await caches.match(r, { ignoreSearch: true });
    if (!old) return got;
    const late = new Promise(ok => setTimeout(ok, PATIENCE, old));
    return Promise.race([got.catch(() => old), late]);
  })());
});
