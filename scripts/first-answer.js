// How long does a visitor wait, from the click on a link to the answer? Opens the Ask page in Chromium over a slow line and on a
// slow processor, without anything kept and then as a second visit, and says where the time goes.
//   node scripts/first-answer.js [rounds]
// The line is made here, in the server: RATE bytes in a second for everything together (1e6, which is 8 Mbit/s), DELAY seconds from
// a request to its first byte (0.1), twice more before the very first one, as a connection needs. SLOW is how many times slower
// the processor is, for the page and for its workers (4). WEB is another folder of pages to measure, QUESTIONS the questions; the
// last four of them are not among those that the core is cut for (hot.js), as most questions of a real visitor are not,
// with | between them. Needs playwright with its Chromium.
'use strict';
const { chromium } = require('playwright');
const fs = require('fs'), http = require('http'), path = require('path'), zlib = require('zlib'), crypto = require('crypto');
const WEB = process.env.WEB || path.join(__dirname, '..', 'web'), ROUNDS = +process.argv[2] || 3;
const RATE = +process.env.RATE || 1e6, DELAY = +(process.env.DELAY ?? 0.1), SLOW = +process.env.SLOW || 4;
const QUESTIONS = (process.env.QUESTIONS || '2+2|solve x^2 - 5x + 6 = 0|what is 15% of 80|60 mph to m/s|derivative of x^2 sin x|capital of Peru|area of a circle with radius 5|plot sin x|days until 2027-06-01|integrate x^2 from 0 to 1|eigenvalues of [[2,1],[1,2]]|solve for x: 5x - 7 = 3x + 9|compare france and germany|legendre P_3(x)|split $126.50 between 4 people').split('|');
const TYPE = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.css': 'text/css', '.wasm': 'application/wasm', '.txt': 'text/plain' };
const sleep = s => new Promise(ok => setTimeout(ok, 1000 * s));

/** The files as a server of plain files gives them: packed with gzip what it knows, with a mark that says whether they changed. */
const ready = new Map();
function file(name) {
  const f = path.join(WEB, name.endsWith('/') ? `${name}index.html` : name);
  if (!ready.has(f)) {
    if (!fs.existsSync(f)) return null;
    const type = TYPE[path.extname(f)], b = fs.readFileSync(f), body = type ? zlib.gzipSync(b, { level: 9 }) : b;
    ready.set(f, { body, head: { 'Content-Type': type || 'application/octet-stream', ...(type && { 'Content-Encoding': 'gzip' }), ETag: `"${crypto.createHash('sha1').update(b).digest('hex')}"`, 'Cache-Control': 'max-age=600' } });
  }
  return ready.get(f);
}
// All answers share the line, each gets its turn
const waiting = [];
let free = 0, pumping = false, fetched = [];
async function pump() {
  if (pumping) return;
  pumping = true;
  while (waiting.length) {
    const w = waiting.shift();
    if (w.r.destroyed) continue; // the page was closed
    const n = Math.min(8192, w.body.length - w.at);
    free = Math.max(free, performance.now() - 250) + 1000 * n / RATE;
    w.r.write(w.body.subarray(w.at, w.at += n));
    if (w.at < w.body.length) waiting.push(w); else { w.r.end(); w.over(); }
    if (free > performance.now() + 4) await sleep((free - performance.now()) / 1000);
  }
  pumping = false;
}
let first = true;
const server = http.createServer(async (q, r) => {
  const asked = performance.now(), name = decodeURIComponent(new URL(q.url, 'http://x').pathname), f = file(name);
  const more = first ? 2 : 0; first = false;
  await sleep(DELAY * (1 + more));
  const note = n => fetched.push([name.slice(1) || 'index.html', asked, performance.now(), n]);
  if (!f) { r.writeHead(404).end(); return; }
  if (q.headers['if-none-match'] === f.head.ETag) { r.writeHead(304, f.head).end(); note(0); return; }
  if (q.headers.range === 'bytes=0-0') { r.writeHead(206, { 'Content-Type': f.head['Content-Type'], 'Content-Range': `bytes 0-0/${f.body.length}`, 'Content-Length': 1 }).end('0'); return; }
  r.writeHead(200, { ...f.head, 'Content-Length': f.body.length });
  waiting.push({ r, body: f.body, at: 0, over: () => note(f.body.length) });
  pump();
});

const middle = v => v.toSorted((a, b) => a - b)[v.length >> 1];
(async () => {
  await new Promise(ok => server.listen(0, '127.0.0.1', ok));
  const home = `http://127.0.0.1:${server.address().port}/`, browser = await chromium.launch();
  const sums = { cold: {}, warm: {} };
  const visit = async (c, q, kind) => {
    const p = await c.newPage(), s = await c.newCDPSession(p);
    if (SLOW > 1) {
      await s.send('Emulation.setCPUThrottlingRate', { rate: SLOW });
      // Workers as well, as soon as they begin
      s.on('Target.attachedToTarget', async ({ sessionId, targetInfo }) => {
        const tell = (method, params = {}) => s.send('Target.sendMessageToTarget', { sessionId, message: JSON.stringify({ id: 1, method, params }) }).catch(() => {});
        if (/worker/.test(targetInfo.type)) await tell('Emulation.setCPUThrottlingRate', { rate: SLOW });
        await tell('Runtime.runIfWaitingForDebugger');
      });
      await s.send('Target.setAutoAttach', { autoAttach: true, waitForDebuggerOnStart: true, flatten: false });
    }
    await p.addInitScript(() => {
      const t = window.__t = {}, set = k => { t[k] ??= performance.now(); };
      new PerformanceObserver(l => l.getEntries().forEach(e => { if (e.name === 'first-contentful-paint') t.paint = e.startTime; })).observe({ type: 'paint', buffered: true });
      const look = () => {
        if (document.documentElement?.dataset.ready) set('ready');
        if (document.querySelector('#page .result, #page .part canvas, #page .part svg')) set('answer');
      };
      new MutationObserver(look).observe(document, { subtree: true, childList: true, attributes: true });
    });
    first = true; fetched = [];
    const t0 = performance.now();
    await p.goto(`${home}#q=${encodeURIComponent(q)}`);
    await p.waitForFunction(() => window.__t.answer, null, { timeout: 120000, polling: 100 });
    const t = await p.evaluate(() => window.__t);
    for (const [n, , end, size] of fetched) if (/core|first/.test(n)) { t.engine = end - t0; t.size = size / 1e6; }
    for (const k in t) (sums[kind][k] ??= []).push(t[k]);
    (sums[kind][`: ${q}`] ??= []).push(t.answer);
    return p;
  };
  for (let n = 0; n < ROUNDS; n++) for (const q of QUESTIONS) {
    const c = await browser.newContext();
    const p = await visit(c, q, 'cold');
    if (process.env.FILES && !n) for (const [f, a, b, size] of fetched) console.log(`   ${f.padEnd(28)} ${(a - fetched[0][1]).toFixed(0).padStart(6)} ${(b - fetched[0][1]).toFixed(0).padStart(6)} ms ${size}`);
    // The second visit comes when everything is kept
    await p.waitForFunction(async () => (await navigator.serviceWorker.ready).active?.state === 'activated', null, { timeout: 120000 }).catch(() => {});
    await p.close();
    await (await visit(c, q, 'warm')).close();
    await c.close();
  }
  for (const kind of ['cold', 'warm']) {
    const s = sums[kind], sec = k => s[k] ? (middle(s[k]) / 1000).toFixed(2) : '-';
    console.log(`${kind}: first paint ${sec('paint')} s, engine fetched ${sec('engine')}, engine ready ${sec('ready')}, answer ${sec('answer')} s (the middle of ${s.answer.length})`);
    console.log(`  ${Object.keys(s).filter(k => k[0] === ':').map(k => `${k.slice(2)} ${sec(k)}`).join(' | ')}`);
  }
  await browser.close();
  server.close();
  process.exit(0);
})();
