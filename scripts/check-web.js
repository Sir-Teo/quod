// Asks the Ask page some questions in a real browser and fails if anything is wrong with it:
//   node scripts/check-web.js [folder for screenshots]
// Needs playwright with its Chromium, and the engine from scripts/build-web.sh. Nothing is fetched from elsewhere.
'use strict';
const { chromium } = require('playwright');
const fs = require('fs'), http = require('http'), os = require('os'), path = require('path');
const WEB = path.join(__dirname, '..', 'web'), SHOTS = process.argv[2];
const TYPE = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm' };

// A question, and what the result, the page or the kind of card has to contain
const ASK = [
  ['3/4 + 5/6', '19/12'], ['what is 15% of 80', '12'], ['is 97 prime', 'Yes'], ['100!', '9332621544394415'],
  ['solve x^2 - 5x + 6 = 0', 'x = 2'], ['x^2 > 4', 'x < -2'], ['solve {x+y=3, x-y=1}', 'y = 1'],
  ['integrate x^2 sin x', 'Cos[x]'], ['derivative of ln x', '1/x'], ['limit of (1 + 1/n)^n as n -> infinity', 'E'], ['sum of 1/n^2 from n = 1 to infinity', 'Pi^2/6'],
  ["solve y'' + y = 0", 'y[x] = '], ['does the series 1/n converge', 'diverges'],
  ['inverse of [[1,2],[3,4]]', '3/2'], ['eigenvalues of [[2,1],[1,2]]', '3'], ['truth table for p and not q', '1 of 4'],
  ['area of a circle with radius 5', '25*Pi'], ['standard deviation of 2, 4, 4, 6', '1.63'], ['distribution of the sum of 2 dice', '', 'drawing'], ['rectangle 3 by 4', 'perimeter = 14', 'drawing'], ['kinetic energy of a 2 kg ball at 3 m/s', '9 J', 'steps'],
  ['plot sin(x)/x', '', 'plot'], ['plot z = x^2 - y^2', '', 'plot'], ['vector field (-y, x)', '', 'plot'], ['range of x^2 + 1', '', 'number-line'],
  ['balance Fe + O2 -> Fe2O3', '4 Fe'], ['molar mass of glucose', '180.16', 'sources'], ['population of France', 'people', 'sources'], ['distance from Paris to Tokyo', 'km', 'sources'],
  ['72 fahrenheit in celsius', '22.2'], ['monthly payment on a 200000 loan at 6% for 30 years', '1,199.10', 'table'], ['what day of the week is 2000-01-01', 'Saturday'],
  ['y = a x^2 + b x + c', 'b^2/(4*a)', 'drawing'], ['x^2 + y^2 = r^2', 'radius Abs[r]', 'drawing'], ['rent = 900, food = 400, rent + food', '1300', 'table'], ['steps of sqrt(x+3) = x-3', 'x = 6', 'steps'],
  ['0.125 as a fraction', '1/8'], ['60 km / 1.5 h', '40 km/h'], ['factor 2^67 - 1', '193707721'], ['250!/248!', '62250'], ['3^40 mod 1000007', '436843'],
  ['Row[{Style["one", Red], Style["two", Orange], Style["three", Yellow], Style["four", Pink]}]', null, 'layout'],
  ['12/3/2024', ''], ['slove 3x = 12', 'x = 4'], ['2x + 3 = 7\n2x = 4\nx = 3', 'Line 3', 'working'], ['prove: if n is odd then n^2 is odd\nn = 2k + 1\nn^2 = 4k^2 + 1', 'Line 2', 'working'], ['asdfgh qwerty', null],
  ['(a+b)^2 = a^2 + b^2', 'the left side is 4 and the right side is 2'], ['prove that a^2 + b^2 >= 2 a b', '2*', 'files'], ['work to bring 2 kg from rest to 3 m/s is 9 J', '9', 'files'], ['x^2 = 5x', 'x = 5'],
];

// The folder of the site; UNDER=/ serves the pages as their own site
const UNDER = process.env.UNDER || '/quod/';

const wrong = [];
const fault = (where, what) => { wrong.push(`${where}: ${what}`); console.log(`  wrong  ${where}: ${what}`); };

/** The files as they are published: nothing that only works here. */
function files() {
  const names = new Map(), all = fs.readdirSync(WEB, { recursive: true, withFileTypes: true });
  for (const e of all) {
    const f = path.join(e.parentPath, e.name), at = path.relative(WEB, f), low = at.toLowerCase();
    if (names.has(low)) fault(at, `${names.get(low)} differs only in case`);
    names.set(low, at);
    if (e.name.startsWith('.')) fault(at, 'a hidden file is not published');
    if (e.isSymbolicLink()) { fault(at, 'a link to another file'); continue; }
    if (!e.isFile() || !/\.(html|css|js)$/.test(e.name)) continue;
    const text = fs.readFileSync(f, 'utf8'), out = /\b(?:href|src|action)\s*=\s*["']?\/|url\(["']?\/|(?:fetch|Worker|register|open|URL|add)\(\s*["'`]\//.exec(text);
    if (out) fault(at, `an address begins with "/": ${text.slice(out.index, out.index + 60)}`);
  }
}

/** Runs in the page: what a person with a small screen, weak eyes or a screen reader would stumble over. */
function look() {
  const out = [], root = document.documentElement;
  const over = root.scrollWidth - root.clientWidth;
  if (over > 0) out.push(`the page scrolls sideways by ${over} px`);
  const seen = n => { const r = n.getBoundingClientRect(), s = getComputedStyle(n); return r.width > 1 && r.height > 1 && s.visibility !== 'hidden' && n.checkVisibility(); };
  const name = n => (n.getAttribute('aria-label') || (n.getAttribute('aria-labelledby') || '').split(' ').map(i => document.getElementById(i)?.textContent || '').join(' ')
    || [...n.labels || []].map(l => l.textContent).join(' ') || n.textContent || n.title || n.alt || '').trim();
  for (const n of document.querySelectorAll('a, button, input, select, textarea, canvas, img, svg[role=img], [tabindex="0"], [role=group]')) if (seen(n) && !name(n)) out.push(`no label: ${n.outerHTML.slice(0, 90)}`);
  const ids = [...document.querySelectorAll('[id]')].map(n => n.id);
  for (const i of new Set(ids)) if (ids.filter(x => x === i).length > 1) out.push(`the id ${i} is used twice`);
  // What sticks out of its box and cannot be scrolled to is lost
  for (const n of document.querySelectorAll('.wide, .result')) if (seen(n) && getComputedStyle(n).overflowX !== 'visible' && n.scrollWidth > n.clientWidth + 1 && n.tabIndex !== 0) out.push(`cannot be scrolled with the keyboard: ${n.dataset.name}`);
  for (const n of document.querySelectorAll('.wide .result > *')) { const a = n.getBoundingClientRect(), b = n.closest('.wide').getBoundingClientRect(); if (a.top < b.top - 1 || a.bottom > b.bottom + 1) out.push('the result is cut off'); }
  // Contrast of every piece of text against the page: 4.5 to 1, or 3 to 1 for large text
  const canvas = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
  const rgba = c => { canvas.clearRect(0, 0, 1, 1); canvas.fillStyle = c; canvas.fillRect(0, 0, 1, 1); return [...canvas.getImageData(0, 0, 1, 1).data]; };
  const light = c => { const [r, g, b] = c.slice(0, 3).map(v => (v /= 255) <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  const back = n => { for (; n; n = n.parentElement) { const c = rgba(getComputedStyle(n).backgroundColor); if (c[3] > 250) return c; } return [255, 255, 255]; };
  const poor = new Set(), walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) {
    const n = walk.currentNode.parentElement;
    if (!walk.currentNode.data.trim() || !seen(n) || n.closest('.sr, :disabled, script, style')) continue;
    const s = getComputedStyle(n), px = parseFloat(s.fontSize), a = light(rgba(n.closest('svg') ? s.fill : s.color)), b = light(back(n));
    const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
    if (ratio < (px >= 24 || px >= 18.66 && +s.fontWeight >= 700 ? 3 : 4.5)) poor.add(`contrast ${ratio.toFixed(2)}: ${walk.currentNode.data.trim().slice(0, 40)}`);
  }
  return [...out, ...poor];
}

(async () => {
  // The pages stand in a folder of a site, as GitHub Pages serves them, so an address that begins with "/" leads nowhere
  const server = http.createServer((q, r) => {
    const at = decodeURIComponent(q.url.split(/[?#]/)[0]), f = path.join(WEB, path.normalize(`/${at.slice(UNDER.length)}`.replace(/\/$/, '/index.html')));
    if (!at.startsWith(UNDER)) fault('server', `${at} is asked for, outside ${UNDER}`);
    if (!at.startsWith(UNDER) || !fs.existsSync(f) || !fs.statSync(f).isFile()) { r.writeHead(404); r.end(); return; }
    r.writeHead(200, { 'Content-Type': TYPE[path.extname(f)] || 'application/octet-stream', 'Content-Length': fs.statSync(f).size });
    fs.createReadStream(f).pipe(r);
  });
  await new Promise(ok => server.listen(0, '127.0.0.1', ok));
  const home = `http://127.0.0.1:${server.address().port}${UNDER}`;
  const browser = await chromium.launch();
  /** A page that reports every error, every refusal by the content policy, and every request to somewhere else. */
  async function open(width, theme, more = {}, at = '') {
    const c = await browser.newContext({ viewport: { width, height: 800 }, colorScheme: theme, hasTouch: width < 500, isMobile: width < 500, deviceScaleFactor: 2, locale: 'en-GB', ...more });
    const p = await c.newPage(), where = `${width} px ${theme}`;
    p.on('console', m => { if (m.type() === 'error' || /content security policy/i.test(m.text())) fault(where, m.text()); });
    p.on('pageerror', e => fault(where, e.stack || e.message));
    p.on('request', r => { if (!/^(data|blob):/.test(r.url()) && !r.url().startsWith(home)) fault(where, `asks another server for ${r.url()}`); });
    await p.goto(home + at);
    await p.waitForSelector('html[data-ready]', { timeout: 60000 });
    return p;
  }
  const answered = (p, q) => p.waitForFunction(q => now && now.text === q && now.done, q, { timeout: 60000 });
  const check = async (p, where) => { for (const w of await p.evaluate(look)) fault(where, w); };
  // ONLY=proof runs the tests with that word in their names. Some go on from the one before them and need it
  const test = async (name, f) => { if (process.env.ONLY && !name.includes(process.env.ONLY)) return; const n = wrong.length; try { await f(); } catch (e) { fault(name, e.message.split('\n')[0]); } console.log(`${wrong.length === n ? 'ok   ' : 'WRONG'}  ${name}`); };
  const same = (name, a, b) => { if (a !== b) fault(name, `${JSON.stringify(a)} instead of ${JSON.stringify(b)}`); };

  await test('the files as they are published', files);
  for (const [width, theme] of [[360, 'light'], [1280, 'dark']]) {
    const p = await open(width, theme, { reducedMotion: width === 360 ? 'reduce' : 'no-preference' });
    await test(`first page, ${width} px, ${theme}`, () => check(p, 'first page'));
    let k = 0;
    for (const [q, want, kind] of ASK) await test(`${q.replace(/\n/g, ' / ')}, ${width} px, ${theme}`, async () => {
      await p.fill('#q', q);
      await p.press('#q', 'Enter');
      await answered(p, q);
      // A table that is laid out, such as that of truth values, is the result itself and stands in a card
      const got = await p.evaluate(want => ({ text: now.page.answer ? now.page.answer.lines.map(l => l.text).join('\n') : want !== null && now.page.cards[0]?.title === 'Result' ? document.querySelector('main').innerText : null, kinds: [...now.page.cards, ...now.cards].map(c => c.kind), why: now.why, drawn: !document.querySelector('.pending') }), want);
      if (got.why) fault(q, got.why);
      if (want === null ? got.text !== null : !(got.text || '').includes(want) && got.text !== null || got.text === null) fault(q, `the result is ${got.text}`);
      if (kind && !got.kinds.includes(kind)) fault(q, `no card of the kind ${kind} among ${got.kinds}`);
      for (const b of await p.$$('.more-steps button:last-child')) await b.click();
      await check(p, q);
      if (SHOTS) await p.screenshot({ path: path.join(SHOTS, `${width}-${theme}-${String(k++).padStart(2, '0')}.png`), fullPage: true });
    });
    await p.context().close();
  }

  const p = await open(1280, 'light');
  await test('the address holds the question', async () => {
    for (const q of ['2 + 2', '2 + 3']) { await p.fill('#q', q); await p.press('#q', 'Enter'); await answered(p, q); }
    same('address', await p.evaluate(() => location.hash), '#q=2%20%2B%203');
    await p.goBack(); await answered(p, '2 + 2');
    same('back', await p.evaluate(() => document.querySelector('.result').textContent), '4');
    await p.goBack();
    same('back to the first page', await p.isVisible('#start'), true);
    await p.goForward(); await answered(p, '2 + 2');
    await p.reload(); await p.waitForSelector('html[data-ready]'); await answered(p, '2 + 2');
    same('reload', await p.inputValue('#q'), '2 + 2');
  });
  await test('keyboard only', async () => {
    await p.click('h2');
    await p.keyboard.press('/');
    same('focus', await p.evaluate(() => document.activeElement.id), 'q');
    await p.keyboard.type('integrate x^2 sin x');
    await p.waitForFunction(() => /Read as/.test(document.querySelector('#reading').textContent) && document.querySelector('#reading math'));
    same('nothing is computed while typing', await p.evaluate(() => now.text), '2 + 2');
    await p.keyboard.press('Enter');
    await answered(p, 'integrate x^2 sin x');
    const reached = [];
    for (let i = 0; i < 60; i++) { await p.keyboard.press('Tab'); reached.push(await p.evaluate(() => (document.activeElement.getAttribute('aria-label') || document.activeElement.textContent || document.activeElement.tagName).trim())); if (/more to copy and open$/.test(reached.at(-1))) await p.keyboard.press('Enter'); }
    for (const w of ['Compute', 'Copy the result as text', 'Copy the result as LaTeX', 'Show the first step', 'Zoom in']) if (!reached.some(r => r.startsWith(w))) fault('keyboard only', `${w} is not reached with Tab`);
    await p.focus('.more-steps button');
    await p.keyboard.press('Enter');
    same('first step', await p.locator('.steps li:visible').count(), 1);
  });
  await test('steps, pictures and saving', async () => {
    const before = await p.evaluate(() => document.querySelector('.qp canvas').toDataURL());
    await p.focus('.qp canvas');
    await p.keyboard.press('+');
    await p.waitForFunction(b => document.querySelector('.qp canvas').toDataURL() !== b, before);
    const [svg] = await Promise.all([p.waitForEvent('download'), (async () => { await p.click('#part-graph .menu summary, #part-plot .menu summary'); await p.click('button[aria-label^="Save this picture as an SVG"]'); })()]);
    if (!fs.readFileSync(await svg.path(), 'utf8').startsWith('<svg')) fault('SVG', 'the file is not a drawing');
    const [png] = await Promise.all([p.waitForEvent('download'), p.click('.qp-bar button:has-text("Save image")')]);
    if (fs.readFileSync(await png.path()).subarray(1, 4).toString() !== 'PNG') fault('PNG', 'the file is not an image');
  });
  await test('a drawing that can be pulled', async () => {
    const q = 'circle with radius 3 cm';
    await p.fill('#q', q); await p.press('#q', 'Enter'); await answered(p, q);
    const told = t => p.waitForFunction(t => document.querySelector('.drawing + p').textContent.includes(t), t);
    const h = await p.locator('.drawing .handle').boundingBox(), box = await p.locator('.drawing svg').boundingBox(), one = box.width / 416 * 40;
    const [x, y] = [h.x + h.width / 2, h.y + h.height / 2];
    await p.mouse.move(x, y); await p.mouse.down();
    for (const k of [0.3, 0.7, 1]) await p.mouse.move(x + k * one, y + 20);
    await told('radius 4 cm');
    await p.mouse.up();
    await p.focus('.drawing .handle');
    await p.keyboard.press('ArrowLeft'); await told('radius 3.8 cm');
    same('the point keeps the focus', await p.evaluate(() => document.activeElement.dataset.handle), '0');
    await check(p, q);
    await p.click('text=Everything about this');
    await p.waitForFunction(() => now.done && /7\.6 cm/.test(document.querySelector('.result')?.textContent || ''));
  });
  await test('a form', async () => {
    const q = 'tip calculator';
    await p.goto(`${home}#q=${encodeURIComponent(q)}`);
    await answered(p, q);
    const has = t => p.waitForFunction(t => document.querySelector('.layout').textContent.includes(t), t, { timeout: 20000 });
    await has('28.75');
    await p.focus('.knob.field input');
    await p.keyboard.press('Control+A');
    await p.keyboard.type('100');
    await p.keyboard.press('Enter');
    await has('115.00');
    await p.focus('.knob.slider input[type=range]');
    await p.keyboard.press('ArrowRight');
    await has('116.00');
    same('the slider keeps the focus', await p.evaluate(() => document.activeElement.type), 'range');
    await check(p, q);
    for (const [name, says] of [['html', '<!doctype html>'], ['quod', 'quod notebook 1']]) {
      const [d] = await Promise.all([p.waitForEvent('download'), p.click(`#part-report button:text-is("${{ html: 'Web page', quod: 'Notebook' }[name]}")`)]);
      const t = fs.readFileSync(await d.path(), 'utf8');
      if (!d.suggestedFilename().endsWith(name) || !t.startsWith(says)) fault('report', `${d.suggestedFilename()}: ${t.slice(0, 60)}`);
    }
    await p.setViewportSize({ width: 380, height: 800 });
    // The page fits itself to a new width with the next picture, and a busy computer can be asked before that
    await p.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
    const high = await p.evaluate(() => Math.max(...[...document.querySelectorAll('.layout tr')].map(r => r.getBoundingClientRect().height)));
    if (high > 90) fault('a form on a phone', `a line is ${high} px high`);
    await check(p, `${q}, 380 px`);
    await p.setViewportSize({ width: 1280, height: 900 });
    const count = 'click counter';
    await p.goto(`${home}#q=${encodeURIComponent(count)}`);
    await answered(p, count);
    await p.focus('.qb-press');
    for (let k = 0; k < 3; k++) await p.keyboard.press('Enter');
    await p.waitForFunction(() => document.querySelector('.layout').textContent.startsWith('3'), null, { timeout: 20000 });
    same('the button keeps the focus', await p.evaluate(() => document.activeElement.textContent), '+ 1');
    await check(p, count);
  });
  await test('sliders', async () => {
    const q = 'y = a x^2 + b x + c';
    await p.fill('#q', q); await p.press('#q', 'Enter'); await answered(p, q);
    same('one for each letter', await p.locator('.sliders input').count(), 3);
    const shape = () => p.evaluate(() => document.querySelector('.drawing svg').outerHTML), before = await shape();
    await p.focus('.sliders input');
    await p.keyboard.press('ArrowRight');
    await p.waitForFunction(b => document.querySelector('.drawing svg').outerHTML !== b, before);
    same('the slider keeps the focus', await p.evaluate(() => document.activeElement.type), 'range');
    await check(p, q);
  });
  await test('a graph follows its slider, on the page and in a notebook', async () => {
    const q = 'a sin(x) with a slider for a from 1 to 5';
    const picture = p => p.evaluate(() => { const c = [...document.querySelectorAll('canvas')].at(-1), d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data; let dark = 0; for (let k = 0; k < d.length; k += 4) dark += d[k] + d[k + 1] + d[k + 2] < 30; return { all: c.toDataURL(), black: dark > d.length / 16 }; });
    const moves = async (p, at) => {
      await p.waitForSelector(at, { timeout: 60000 });
      await p.waitForTimeout(500);
      const b = await picture(p);
      if (b.black) fault('a graph with a slider', 'it is black');
      await p.focus(at);
      for (let k = 0; k < 5; k++) await p.keyboard.press('ArrowRight');
      for (let k = 0; k < 50 && (await picture(p)).all === b.all; k++) await p.waitForTimeout(100);
      if ((await picture(p)).all === b.all) fault('a graph with a slider', 'it stays as it was');
      same('the slider keeps the focus', await p.evaluate(() => document.activeElement.type), 'range');
    };
    await p.fill('#q', q); await p.press('#q', 'Enter'); await answered(p, q);
    await moves(p, '.qp-controls input');
    const n = await open(1280, 'light', {}, 'notebook.html');
    await n.evaluate(q => run([insert(cells.size, 'ask', q)]), q);
    await moves(n, '.qp-controls input');
    await check(n, 'a graph with a slider in a notebook');
    await n.context().close();
  });
  await test('names for later questions', async () => {
    const ask = async q => { await p.fill('#q', q); await p.press('#q', 'Enter'); await answered(p, q); return p.evaluate(() => document.querySelector('.result')?.textContent); };
    await ask('rent = 900');
    same('with the name of an earlier question', await ask('12 rent'), '10800');
    same('the address holds the value', await p.evaluate(() => decodeURIComponent(location.hash)), '#q=rent = 900\n12 rent');
    await p.click('#unname');
    same('forgotten', await ask('13 rent'), undefined);
  });
  await test('stop', async () => {
    const q = 'FactorInteger[2^389 - 25]'; // takes seconds, so there is time to stop it by hand; 2^389 - 21 is a prime and is known at once
    await p.fill('#q', q); await p.press('#q', 'Enter');
    await p.waitForFunction(() => document.querySelector('#go').textContent === 'Stop', null, { timeout: 10000 });
    await p.click('#go');
    await p.waitForFunction(() => now.done && /Stopped/.test(document.querySelector('#page').textContent));
    await p.fill('#q', '6 * 7'); await p.press('#q', 'Enter'); await answered(p, '6 * 7');
    same('after a stop', await p.evaluate(() => document.querySelector('.result').textContent), '42');
  });
  await test('open in notebook', async () => {
    const lies = () => p.evaluate(() => document.querySelector('#part-result .menu').open);
    await p.click('#part-result .menu summary');
    await p.keyboard.press('Escape');
    same('Escape closes the menu', await lies(), false);
    await p.click('#part-result .menu summary');
    await p.click('main', { position: { x: 5, y: 400 } });
    same('a click elsewhere closes the menu', await lies(), false);
    await p.click('#part-result .menu summary');
    await p.click('#part-result a:has-text("Open in notebook")');
    await p.waitForSelector('html[data-ready]', { timeout: 60000 });
    await p.waitForFunction(() => /42/.test(document.body.textContent));
    await p.click('a.brand');
    await p.waitForSelector('html[data-ready]');
  });
  for (const [width, theme] of [[360, 'dark'], [1280, 'light']]) await test(`questions and areas in the notebook, ${width} px, ${theme}`, async () => {
    const p = await open(width, theme, {}, 'notebook.html');
    const cell = async (kind, text, want) => {
      const id = await p.evaluate(([kind, text]) => { const id = insert(cells.size, kind, text); run([id]); return id; }, [kind, text]);
      await p.waitForFunction(([id, want]) => { const n = [...document.querySelectorAll('#doc [data-id]')].find(n => n.dataset.id === id); return n && want.every(w => n.textContent.includes(w)); }, [id, want], { timeout: 60000 });
      return p.locator(`#doc [data-id="${id}"]`);
    };
    // On a phone the bar is one line, and the title has it for itself while it is written
    if (width < 500) await p.tap('#title');
    if (await p.evaluate(() => document.querySelector('#title').clientWidth) < 250) fault('notebook', 'the title has no room');
    await p.evaluate(() => document.activeElement.blur());
    await cell('ask', 'solve sqrt(x+3) = x-3 step by step', ['This is no solution']);
    await cell('ask', 'days until christmas', ['Read as the time from']);
    await cell('code', 'KineticEnergy[2 kg, 3 m/s]', ['9 J']);
    const n = await cell('code', 'CirclePlot[3]', ['radius 3']);
    await cell('ask', 'm = 2 kg, v = 3 m/s, 1/2 m v^2', ['9 J', 'What the names stand for']);
    if ((await p.evaluate(async () => (await engine.ask({ names: true })).out)).every(f => f[1] !== 'KineticEnergy[m, v]')) fault('notebook', 'the functions of the areas are not suggested');
    await n.locator('.drawing .handle').focus();
    await p.keyboard.press('ArrowRight');
    await p.waitForFunction(() => /radius 3\.2/.test(document.querySelector('.drawing + p').textContent));
    await check(p, 'notebook');
    if (SHOTS) await p.screenshot({ path: path.join(SHOTS, `notebook-${width}-${theme}.png`), fullPage: true });
    await p.context().close();
  });
  await test('the notebook on a phone', async () => {
    const d = await open(360, 'light', {}, 'notebook.html');
    // The first notebook runs as it opens; whoever works in it does so afterwards
    await d.waitForFunction(() => !S.busy && !pumping);
    await d.evaluate(() => { edit({ op: 'remove', ids: [...S.order] }); document.activeElement.blur(); });
    // A cell is added, written with the keys of the row, and run, all by touch
    await d.tap('.tail button:text-is("Code")');
    await d.keyboard.type('Sqrt');
    await d.tap('#keys [aria-label="Square brackets"]');
    await d.keyboard.type('49');
    same('the brackets are written around the caret', await d.evaluate(() => document.activeElement.value), 'Sqrt[49]');
    await check(d, 'a cell is edited on a phone');
    for (const at of await d.evaluate(() => [...document.querySelectorAll('#keys button, #bar button, .cell.active .run')].filter(n => n.checkVisibility()).map(n => [n.ariaLabel || n.textContent, n.getBoundingClientRect()]).filter(([n, r]) => r.width < 43.5 || r.height < 43.5).map(([n]) => n))) fault('the notebook on a phone', `${at} is too small for a finger`);
    await d.tap('.cell.active .run');
    await d.waitForFunction(() => document.querySelector('#doc .result')?.textContent === '7', null, { timeout: 60000 });
    await d.waitForFunction(() => document.querySelector('#run-all').textContent === 'Run all', null, { timeout: 5000 });
    same('the keyboard is gone', await d.evaluate(() => document.activeElement.tagName), 'BODY');
    // Why it holds is told when it is asked for
    const why = d.locator('#doc .grade').first(), told = () => d.evaluate(() => document.querySelector('#doc .reason').checkVisibility());
    same('the reason waits', await told(), false);
    await why.tap();
    same('the reason is there', await told(), true);
    // Another cell by the plus below the cell in use, then both are selected by their brackets
    await d.tap('.tail button:text-is("Text")'); await d.keyboard.type('Words');
    await d.tap('.cell.active .br'); await d.tap('#doc .cell .br >> nth=0');
    same('two cells are selected', await d.evaluate(() => picked.length), 2);
    await d.tap('#keys button:text-is("Delete")');
    same('and gone', await d.evaluate(() => S.order.length), 0);
    await d.tap('#undo');
    same('and back', await d.evaluate(() => S.order.length), 2);
    await d.context().close();
  });
  await test('cells, sections and menus of the notebook by keyboard and mouse', async () => {
    const d = await open(1280, 'light', {}, 'notebook.html');
    await d.waitForFunction(() => !S.busy && !pumping);
    const seen = () => d.evaluate(() => [...document.querySelectorAll('.br')].filter(n => getComputedStyle(n).visibility === 'visible' && n.checkVisibility()).length);
    same('no bracket while nothing is in use', await seen(), 0);
    await d.click('.cell.code textarea >> nth=0');
    same('one bracket for the cell in use', await seen(), 1);
    // What is typed is not lost although the core hears of it later
    await d.keyboard.press('End'); await d.keyboard.type(' + 1');
    same('typed', await d.evaluate(() => core({ do: 'export', format: 'source' }).text.includes('981/100 + 1')), true);
    await d.keyboard.press('Control+z');
    same('taken back', await d.evaluate(() => core({ do: 'export', format: 'source' }).text.includes('981/100 + 1')), false);
    await d.keyboard.press('Escape'); await d.keyboard.press('Control+a');
    same('the section around it, by keyboard', await d.evaluate(() => picked.length === S.order.length), true);
    await d.keyboard.press('Escape');
    await d.hover('.cell.code >> nth=3');
    await d.click('#rails .grp >> nth=1');
    same('a section by its bracket', await d.evaluate(() => picked.map(id => cells.get(id).data.kind).join()), 'heading,code,code');
    await d.hover('.cell.code >> nth=1'); await d.click('.cell.code >> nth=1 >> .dots');
    await d.click('.pop >> text=Kind of cell'); await d.keyboard.press('ArrowLeft'); await d.click('.pop >> text=Kind of cell');
    await d.click('.pop >> text=Question in words');
    same('the kind is changed', await d.evaluate(() => cells.get(here).data.kind), 'ask');
    await d.context().close();
  });
  await test('find and replace, copies and long steps in the notebook', async () => {
    for (const width of [1280, 360]) {
      const d = await open(width, 'light', {}, 'notebook.html');
      await d.waitForFunction(() => !S.busy && !pumping);
      await d.evaluate(() => { edit({ op: 'remove', ids: [...S.order] }); insert(0, 'code', 'rate = 3; rated = rate + 1'); insert(1, 'code', 'rate^2'); insert(2, 'text', 'The rate is high.'); });
      const texts = () => d.evaluate(() => S.order.map(id => cells.get(id).data.source));
      await d.keyboard.press('Control+h');
      await d.fill('#find-text', 'rate');
      same('found', await d.textContent('#find-count'), '5 found');
      await d.check('#find-whole');
      same('found as a name', await d.textContent('#find-count'), '4 found');
      if (width < 400) await check(d, 'find and replace');
      await d.press('#find-text', 'Enter');
      same('the first is marked', await d.evaluate(() => { const a = document.activeElement; return a.value.slice(a.selectionStart, a.selectionEnd) + a.selectionStart; }), 'rate0');
      await d.keyboard.press('F3');
      same('the next one', await d.evaluate(() => document.activeElement.selectionStart), 18);
      await d.fill('#find-by', 'r'); await d.click('#find-one');
      same('one is replaced', (await texts())[0], 'rate = 3; rated = r + 1');
      await d.click('#find-all');
      same('all are replaced', (await texts()).join('|'), 'r = 3; rated = r + 1|r^2|The r is high.');
      same('and it says so', await d.textContent('#find-count'), '3 replaced');
      await d.click('#find-close');
      await d.evaluate(() => rewind('undo'));
      same('one step back', (await texts())[1], 'rate^2');
      // A cell that is copied keeps how it is shown
      same('a copy keeps its marks', await d.evaluate(() => {
        const id = insert(0, 'code', 'x^2'); edit({ op: 'attr', id, name: 'look', value: 'formula' });
        pick([id]); const e = new ClipboardEvent('copy', { clipboardData: new DataTransfer(), cancelable: true }); clipCells(e); paste(e, 1);
        return cells.get(S.order[1]).data.attrs.look;
      }), 'formula');
      // The engine ends a long step itself, so what was defined before it is still there
      await d.evaluate(() => { keep.set('quod.limit', 2); edit({ op: 'remove', ids: [...S.order] }); run([insert(0, 'code', 'kept = 41;')]); });
      await d.waitForFunction(() => !S.busy && !pumping);
      await d.evaluate(() => { globalThis.first = engine.worker; run([insert(1, 'code', 'Do[Sin[1.], {10^9}]')]); });
      await d.waitForSelector('button:has-text("Allow 5 minutes and run again")', { timeout: 60000 });
      same('the engine is still the same', await d.evaluate(() => engine.worker === first), true);
      await d.click('button:has-text("Allow 5 minutes and run again")');
      same('more time', await d.evaluate(() => limit()), 300);
      await d.evaluate(() => { stop(); keep.set('quod.limit', 20); });
      await d.waitForFunction(() => !S.busy && !pumping);
      // Shift+Enter comes from a keyboard, also beside a touch screen
      await d.evaluate(() => { focusCell(insert(S.order.length, 'code', '6 7'), 'end'); });
      await d.keyboard.press('Shift+Enter');
      same('Shift+Enter goes on', await d.evaluate(() => document.activeElement.classList.contains('gap') || !!document.activeElement.closest('.gap')), true);
      await d.context().close();
    }
  });
  await test('a day of work in the notebook: messages, solutions as curves, lines of other languages', async () => {
    const d = await open(1100, 'light', {}, 'notebook.html');
    await d.waitForFunction(() => !S.busy && !pumping);
    await d.evaluate(() => { edit({ op: 'remove', ids: [...S.order] }); focusGap(0); });
    const cell = async t => {
      await d.keyboard.type(t[0]); await d.keyboard.insertText(t.slice(1)); await d.keyboard.press('Shift+Enter');
      await d.waitForTimeout(100);
      await d.waitForFunction(() => !S.busy && !pumping, null, { timeout: 90000 });
      return d.evaluate(() => { const c = cells.get(S.order[S.order.length - 1]).data; return c.answers.map(a => a.error || (a.cards || []).map(x => x.kind).join() || a.result?.text || a.words || '').join('|'); });
    };
    // What is said about a function stands in cells of its own and belongs to it
    await cell('half[x_] := If[EvenQ[x], x/2, Message[half::odd, x]; $Failed]');
    await cell('half::odd = "`1` is odd.";');
    same('a function with messages', await cell('half[8]'), '4');
    await cell('half::usage = "half[x] is half of an even number.";');
    same('no cell waits for another', await d.evaluate(() => S.order.filter(i => cells.get(i).data.status !== 'fresh').length), 0);
    await cell('?half');
    same('the caret goes on after ?name', await d.evaluate(() => !!document.activeElement.closest('.gap')), true);
    await cell('s = NDSolve[{x\'\'[t] + 0.4 x\'[t] + 4 x[t] == 0, x[0] == 1, x\'[0] == 0}, x, {t, 0, 20}];');
    same('a solution as a curve', await cell('Plot[x[t] /. s, {t, 0, 20}]'), 'plot');
    same('the size of a complex function', await cell('Plot[{Abs[Gamma[1/2 + I x]], Abs[1/(1 - x^2 + 0.2 I x)]}, {x, 0, 3}]'), 'plot');
    same('Python', (await cell('import numpy as np')).includes('This line is Python'), true);
    await d.context().close();
  });
  for (const theme of ['light', 'dark']) await test(`marks, sources and credits, ${theme}`, async () => {
    for (const width of [360, 1280]) {
      const c = await browser.newContext({ viewport: { width, height: 800 }, colorScheme: theme }), s = await c.newPage();
      s.on('console', m => { if (m.type() === 'error') fault('credits', m.text()); });
      await s.goto(`${home}credits.html`);
      await check(s, `credits ${width} px ${theme}`);
      await c.close();
    }
  });
  await test('the parts of the engine are late, then missing', async () => {
    const c = await browser.newContext({ serviceWorkers: 'block' }), s = await c.newPage();
    let come, lost = false;
    const late = new Promise(ok => { come = ok; });
    await s.route(/\/parts\//, async r => { if (lost) return r.abort(); await late; return r.continue(); });
    await s.goto(`${home}#q=2%2B2`);
    await answered(s, '2+2');
    same('with the core', await s.evaluate(() => document.querySelector('.result').textContent), '4');
    const hard = 'Reduce[x^2 + a x + 1 == 0, x]';
    await s.fill('#q', hard); await s.press('#q', 'Enter');
    await s.waitForFunction(() => /Loading what this question needs/.test(document.querySelector('#page').textContent));
    come();
    await answered(s, hard);
    same('it came', await s.evaluate(() => !!now.page && !now.why), true);
    lost = true;
    await s.reload(); await answered(s, hard);
    same('without the parts', await s.evaluate(() => now.why), 'This question needs a part of the engine that is not on this device yet. Ask again when there is a connection.');
    lost = false;
    await s.fill('#q', '2+3'); await s.press('#q', 'Enter'); await answered(s, '2+3');
    await s.fill('#q', hard); await s.press('#q', 'Enter'); await answered(s, hard);
    same('there again', await s.evaluate(() => !!now.page && !now.why), true);
    await c.close();
  });
  await test('a file is lent', async () => {
    const csv = Buffer.from('town,people\nAra,12\nBeld,30\n');
    await p.goto(home); await p.waitForSelector('html[data-ready]');
    await p.setInputFiles('#file', { name: 'my towns.csv', mimeType: 'text/csv', buffer: csv });
    await answered(p, 'open my_towns.csv');
    same('the file was read', await p.evaluate(() => /Beld/.test(document.querySelector('#page').textContent)), true);
    same('it says where the file is', await p.evaluate(() => /sent nowhere/.test(document.querySelector('#files').textContent) && !document.querySelector('#files').hidden), true);
    await check(p, 'a file is lent');
    // It is still there after an answer was stopped and the worker is a new one, and for other questions
    await p.evaluate(() => engine.start());
    await p.fill('#q', 'Import["my_towns.csv"]'); await p.press('#q', 'Enter'); await answered(p, 'Import["my_towns.csv"]');
    same('again', await p.evaluate(() => /Beld/.test(document.querySelector('#page').textContent)), true);
    await p.fill('#q', 'Import["other.csv"]'); await p.press('#q', 'Enter'); await answered(p, 'Import["other.csv"]');
    same('no other file', await p.evaluate(() => !!document.querySelector('.trouble')), true);
    await p.click('#files li button');
    same('nothing left', await p.evaluate(() => document.querySelector('#files').hidden), true);
    await p.evaluate(() => route()); await p.waitForFunction(() => now.done);
    await p.fill('#q', 'Import["my_towns.csv"]'); await p.press('#q', 'Enter'); await answered(p, 'Import["my_towns.csv"]');
    same('taken back', await p.evaluate(() => !!document.querySelector('.trouble')), true);
    // Dropped, and pasted
    for (const kind of ['drop', 'paste']) {
      await p.evaluate(kind => {
        const d = new DataTransfer();
        d.items.add(new File(['a,b\n7,8\n'], `${kind}.csv`, { type: 'text/csv' }));
        document.querySelector('#q').dispatchEvent(kind === 'drop' ? new DragEvent('drop', { dataTransfer: d, bubbles: true, cancelable: true }) : new ClipboardEvent('paste', { clipboardData: d, bubbles: true, cancelable: true }));
      }, kind);
      await answered(p, `open ${kind}.csv`);
    }
  });
  await test('a small number in a table', async () => {
    const p = await open(420, 'light'), q = 'Tabular[{"p" -> {1.5*^-6, 2}}]';
    await p.fill('#q', q); await p.press('#q', 'Enter'); await answered(p, q);
    same('ten to the minus six', await p.evaluate(() => [...document.querySelectorAll('td')].some(n => n.innerHTML === '1.5 × 10<sup>−6</sup>')), true);
    await p.fill('#q', 'plot a cardioid'); await p.press('#q', 'Enter'); await answered(p, 'plot a cardioid');
    same('a square times pi', await p.evaluate(() => [...document.querySelectorAll('.qb-page span, #out span, main span')].some(n => n.innerHTML === '3a<sup>2</sup>·π/2')), true);
    await p.context().close();
  });
  await test('a table that is fetched', async () => {
    const c = await browser.newContext({ serviceWorkers: 'block' }), s = await c.newPage(), got = [];
    let lost = true;
    await s.route('**/packs/*', r => { got.push(r.request().url()); return lost ? r.abort() : r.continue(); });
    const ask = async q => { await s.fill('#q', q); await s.press('#q', 'Enter'); await answered(s, q); };
    await s.goto(home); await s.waitForSelector('html[data-ready]');
    await ask('2+2'); await ask('capital of Peru');
    same('no table for these', got.length, 0);
    await ask('calories in 2 eggs');
    same('not there', await s.evaluate(() => now.why), 'This question needs a table that is not on this device yet. Ask again when there is a connection.');
    lost = false;
    await ask('2+3'); await ask('calories in 2 eggs');
    same('there', await s.evaluate(() => !!now.page && !now.why), true);
    await c.close();
  });
  await test('without a connection', async () => {
    await p.goto(home); await p.fill('#q', 'calories in 2 eggs'); await p.press('#q', 'Enter'); await answered(p, 'calories in 2 eggs');
    await p.goto(home);
    same('what the service worker answers for', await p.evaluate(async () => (await navigator.serviceWorker.ready).scope), home);
    await p.waitForFunction(async () => !!await caches.match('notebook.qz') && !!navigator.serviceWorker.controller, null, { timeout: 60000 });
    await p.context().setOffline(true);
    await p.goto(`${home}#q=2%5E10`);
    await p.reload();
    await p.waitForSelector('html[data-ready]', { timeout: 60000 }); await answered(p, '2^10');
    same('offline', await p.evaluate(() => document.querySelector('.result').textContent), '1024');
    await p.fill('#q', 'calories in 3 eggs'); await p.press('#q', 'Enter'); await answered(p, 'calories in 3 eggs');
    same('a table that was used before', await p.evaluate(() => !!now.page && !now.why), true);
    for (const at of ['', 'notebook.html', 'docs/index.html']) { await p.goto(home + at); await p.waitForSelector('html[data-ready]', { timeout: 60000 }); }
  });
  /** Saves the open notebook as one page, opens that file with nothing else at hand, and lets it work something out. */
  const alone = async (p, name, table = []) => {
    await p.evaluate(() => { window.showSaveFilePicker = undefined; });
    const file = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'quod-')), 'saved.html');
    const [got] = await Promise.all([p.waitForEvent('download', { timeout: 60000 }), p.evaluate(() => savePage(false))]);
    await got.saveAs(file);
    const c = await browser.newContext({ offline: true }), s = await c.newPage();
    s.on('pageerror', e => fault(name, e.stack || e.message));
    s.on('console', m => { if (m.type() === 'error') fault(name, m.text()); });
    await s.goto(`file://${file}`);
    await s.waitForSelector('html[data-ready]', { timeout: 60000 });
    // The first is answered by the core, the second needs parts
    for (const [q, want, kind = 'code'] of [['2^64 + 1', '18446744073709551617'], ['Reduce[x^2 + a x + 1 == 0, x]', 'a'], ...table]) {
      const id = await s.evaluate(([kind, q]) => { const id = insert(cells.size, kind, q); run([id]); return id; }, [kind, q]);
      await s.waitForFunction(([id, want]) => { const o = document.querySelector(`#doc [data-id="${id}"] .out`); return o && o.textContent.includes(want) && !/could not|crash/i.test(o.textContent); }, [id, want], { timeout: 60000 });
    }
    // A saved page saves itself as well
    await s.evaluate(() => { window.showSaveFilePicker = undefined; });
    const [again] = await Promise.all([s.waitForEvent('download', { timeout: 60000 }), s.evaluate(() => savePage(false))]);
    if (fs.statSync(await again.path()).size < 0.9 * fs.statSync(file).size) fault(name, 'the page saved by the saved page has lost something');
    await c.close();
    fs.rmSync(path.dirname(file), { recursive: true });
  };
  await test('a notebook is saved as one page without a connection', async () => {
    await p.goto(`${home}notebook.html`);
    await p.waitForSelector('html[data-ready]', { timeout: 60000 });
    await alone(p, 'saved without a connection');
  });
  await test('a notebook is saved as one page after the connection was lost', async () => {
    const c = await browser.newContext({ serviceWorkers: 'block' }), s = await c.newPage();
    await s.goto(`${home}notebook.html`);
    await s.waitForSelector('html[data-ready]', { timeout: 60000 });
    await s.evaluate(async () => { await texts(); await engine.start(); await engine.kept; });
    await c.setOffline(true);
    await alone(s, 'saved after the connection was lost');
    await c.close();
  });
  // The documentation as three visitors use it: a pupil with a phone, somebody who knows Mathematica, and a parent
  await test('documentation: a pupil looks for the area of a triangle, 420 px, light', async () => {
    const d = await open(420, 'light', {}, 'docs/index.html');
    await check(d, 'documentation, first page');
    await d.fill('#find-q', 'area of a triangle');
    await d.waitForSelector('#found [aria-selected=true]');
    await check(d, 'documentation, search');
    same('found first', /triangle/i.test(await d.textContent('#found [aria-selected=true]')), true);
    await d.press('#find-q', 'Enter');
    await d.waitForURL(/docs\/(ref|examples|guide)\//);
    await d.waitForSelector('html[data-ready]');
    await check(d, 'documentation, what the search led to');
    await d.context().close();
  });
  await test('documentation: the words of people and slips of the finger', async () => {
    const d = await open(1100, 'light', {}, 'docs/index.html');
    for (const [q, want] of [['Plot', 'Plot'], ['options of Plot', 'Plot'], ['integrat', 'Integrate'], ['standard deviation', 'StandardDeviation'], ['Fatorial', 'Factorial'], ['sort a list', 'Sort'], ['mean', 'Mean'], ['prime numbers', 'Prime']]) {
      const got = await d.evaluate(q => QuodFind(q), q);
      if (!got.slice(0, 4).some(t => t.startsWith(want))) fault(`search for ${q}`, `finds ${got.slice(0, 4)}`);
    }
    await d.context().close();
  });
  await test('documentation: an option of Plot is tried, 1100 px, dark', async () => {
    const d = await open(1100, 'dark', {}, 'docs/ref/Plot.html');
    await check(d, 'documentation, Plot');
    same('options', await d.locator('#options').count(), 1);
    const x = d.locator('.example').first();
    await x.locator('textarea').fill('Plot[x^2, {x, -1, 1}, PlotStyle -> Red]');
    await x.locator('.run').click();
    await x.locator('.out svg, .out canvas').first().waitFor({ timeout: 60000 });
    await check(d, 'documentation, Plot after a run');
    await x.locator('textarea').fill('2^100');
    await x.locator('textarea').press('Enter');
    await d.waitForFunction(() => document.querySelector('.example .out').textContent.includes('1267650600228229401496703205376'), null, { timeout: 60000 });
    if (SHOTS) await d.screenshot({ path: path.join(SHOTS, 'docs-plot.png'), fullPage: true });
    await d.context().close();
  });
  await test('documentation: a parent taps through the examples, 420 px, light', async () => {
    const d = await open(420, 'light', { reducedMotion: 'reduce' }, 'docs/examples.html');
    const all = [...new Set(await d.$$eval('.entries h3 a', as => as.map(a => a.href)))];
    if (all.length < 20) fault('examples', `${all.length} topics`);
    for (const to of all) {
      await d.goto(to);
      await d.waitForSelector('html[data-ready]');
      await d.evaluate(() => new Promise(done => {
        document.querySelectorAll('details').forEach(n => { n.open = true; });
        document.fonts.ready.then(() => requestAnimationFrame(() => requestAnimationFrame(done))); // the page sees its new sizes with the next picture
      }));
      await check(d, new URL(to).pathname);
      // The smallest screens, and with them the wider letters of other machines
      await d.setViewportSize({ width: 320, height: 800 });
      const over = await d.evaluate(() => document.documentElement.scrollWidth - innerWidth);
      if (over > 0) fault(new URL(to).pathname, `scrolls sideways by ${over} px on a screen of 320 px`);
      await d.setViewportSize({ width: 420, height: 900 });
    }
    await d.context().close();
  });
  // Every kind of page at the widths that people have
  for (const [width, theme] of [[320, 'light'], [768, 'dark'], [1280, 'light']]) await test(`documentation: every kind of page, ${width} px, ${theme}`, async () => {
    const d = await open(width, theme, {}, 'docs/index.html');
    for (const at of ['index', 'learn', 'examples', 'names', 'letters', 'kinds', 'rules', 'ref/Integrate', 'ref/Entity', 'guide/maps', 'tutorial/dates', 'examples/equations', 'rule/PowerRule']) {
      if (!fs.existsSync(path.join(WEB, `docs/${at}.html`))) { fault('documentation', `${at}.html is not there`); continue; }
      await d.goto(`${home}docs/${at}.html`);
      await d.waitForSelector('html[data-ready]');
      await check(d, `docs/${at}.html`);
      same(`${at}: the head and the parts of the documentation stand in one line each`, await d.evaluate(() => ['.top', '.bar nav'].map(s => new Set([...document.querySelectorAll(`${s} a`)].map(a => { const r = a.getBoundingClientRect(); return Math.round((r.top + r.bottom) / 2); })).size)).then(v => v.join()), '1,1');
      await d.$$eval('main details:not(.more)', v => v.slice(0, 4).forEach(n => { n.open = true; }));
      await d.waitForTimeout(100);
      await check(d, `docs/${at}.html, opened`);
    }
    await d.context().close();
  });
  await test('documentation: the search from inside a page, with the keyboard and with a finger', async () => {
    const d = await open(1280, 'light', {}, 'docs/ref/Sort.html');
    await d.keyboard.press('/');
    same('/ goes to the search', await d.evaluate(() => document.activeElement.id), 'find-q');
    await d.keyboard.type('fact');
    await d.waitForSelector('#found [aria-selected=true]');
    await d.keyboard.press('ArrowDown');
    same('an arrow goes to the second', await d.evaluate(() => document.querySelector('#find-q').getAttribute('aria-activedescendant')), 'found-1');
    await d.keyboard.press('Enter');
    await d.waitForURL(u => !u.href.endsWith('Sort.html'));
    await d.context().close();
    const f = await open(360, 'light', {}, 'docs/ref/Sort.html');
    same('waits behind its sign', await f.isVisible('#find-q'), false);
    await f.tap('#seek');
    await f.fill('#find-q', 'derivative');
    await f.waitForSelector('#found [aria-selected=true]');
    await check(f, 'documentation, search inside a page, 360 px');
    await f.tap('#found a');
    await f.waitForURL(u => !u.href.endsWith('Sort.html'));
    await f.context().close();
  });
  await test('documentation: on paper the parts stand below each other', async () => {
    const d = await open(1280, 'light', {}, 'docs/ref/Sort.html');
    await d.emulateMedia({ media: 'print' });
    same('one column', await d.evaluate(() => { const [a, b] = ['.begin', '.text'].map(s => document.querySelector(s).getBoundingClientRect()); return a.left === b.left && b.top >= a.bottom && !document.querySelector('.run, .bar').checkVisibility(); }), true);
    await d.context().close();
  });
  await test('documentation: a link to something that is folded opens it', async () => {
    const d = await open(1280, 'light', {}, 'docs/names.html#calculus');
    same('opened', await d.isVisible('#calculus .list a:text-is("Integrate")'), true);
    await d.context().close();
  });
  await test('documentation: a page says everything without JavaScript', async () => {
    const c = await browser.newContext({ javaScriptEnabled: false }), d = await c.newPage();
    await d.goto(`${home}docs/ref/Integrate.html`);
    same('answers', await d.locator('.example .out .result').count() > 2, true);
    await d.goto(`${home}docs/index.html`);
    await d.click('.ways a[href="names.html"]');
    await d.click('#calculus summary');
    await d.click('#calculus a:text-is("Integrate")');
    await d.waitForURL(/ref\/Integrate/);
    await c.close();
  });
  await test('documentation: a guide, and an example of it that is run', async () => {
    const d = await open(420, 'light', {}, 'docs/guide/calculus.html');
    await check(d, 'documentation, a guide');
    const x = d.locator('.example').first();
    await x.locator('textarea').fill('integrate x^2');
    await x.locator('.run').click();
    await d.waitForFunction(() => /x\^3\/3|x³|x3/.test(document.querySelector('.example .out').textContent), null, { timeout: 60000 });
    await d.context().close();
  });
  await test('documentation: help beside the notebook', async () => {
    const d = await open(1280, 'light', {}, 'notebook.html#open=first-steps');
    same('a tutorial leaves the own notebook alone', await d.evaluate(() => [KEY, localStorage.getItem('quod.notebook')].join()), 'quod.tutorial.first-steps,');
    const area = () => d.locator('.cell.code textarea').last();
    await d.evaluate(() => focusCell(insert(S.order.length, 'code', '?Sort'), 'end'));
    await d.keyboard.press('Shift+Enter');
    const side = d.frameLocator('#about iframe');
    await side.locator('h1:text-is("Sort")').waitFor({ timeout: 20000 });
    await area().fill('Integrate[x, x]');
    await area().evaluate(a => { a.focus(); a.setSelectionRange(3, 3); });
    await side.locator('h1:text-is("Integrate")').waitFor({ timeout: 20000 });
    const before = await d.evaluate(() => S.order.length);
    await side.locator('.go a[href*="notebook.html"]').first().click();
    await d.waitForFunction(n => S.order.length > n, before);
    await check(d, 'help beside the notebook');
    // The first page of it has the ways to its parts; on the others the path at the top leads up
    await d.keyboard.press('Escape');
    await side.locator('.path a').first().click();
    await side.locator('h1:text-is("Functions")').waitFor({ timeout: 20000 });
    await d.locator('#about iframe').evaluate(f => { f.contentWindow.location.href = new URL('docs/index.html', location.href).href; });
    await side.locator('h1:text-is("Documentation")').waitFor({ timeout: 20000 });
    same('the parts of the documentation beside the notebook', await side.locator('.bar nav a').evaluateAll(l => l.filter(n => n.checkVisibility()).map(n => n.textContent).join()), 'Learn,Examples,Functions');
    await side.locator('.bar nav a', { hasText: 'Learn' }).click();
    await side.locator('h1:text-is("Learn")').waitFor({ timeout: 20000 });
    if (SHOTS) await d.screenshot({ path: path.join(SHOTS, 'docs-help.png') });
    await d.context().close();
  });
  await test('a file and a table in a notebook', async () => {
    const c = await browser.newContext({ serviceWorkers: 'block' }), s = await c.newPage();
    await s.goto(`${home}notebook.html`);
    await s.waitForSelector('html[data-ready]', { timeout: 60000 });
    const said = (id, want) => s.waitForFunction(([id, want]) => document.querySelector(`#doc [data-id="${id}"] .out`)?.textContent.includes(want), [id, want], { timeout: 60000 });
    await s.evaluate(() => lend([new File(['town,people\nAra,12\n'], 'towns.csv')]));
    await said(await s.evaluate(() => S.order.at(-1)), 'Ara');
    const id = await s.evaluate(() => { const id = insert(S.order.length, 'ask', 'calories in 2 eggs'); run([id]); return id; });
    await said(id, 'kcal');
    // The table goes along when the notebook is saved as a page
    await alone(s, 'saved with a table', [['calories in 3 eggs', 'kcal', 'ask']]);
    await c.close();
  });
  for (const width of [420, 1100]) await test(`a proof line by line, keyboard only, ${width} px`, async () => {
    const d = await open(width, 'light', { hasTouch: false, isMobile: false }, 'notebook.html');
    const said = want => d.waitForFunction(want => document.querySelector('.cell.ask .out')?.innerText.includes(want), want, { timeout: 60000 }).catch(async () => { throw Error(`no "${want}" in: ${await d.evaluate(() => document.querySelector('#doc').innerText)}`.replace(/\n+/g, ' / ')); });
    const at = () => d.evaluate(() => { const n = document.activeElement; return (n.getAttribute('aria-label') || n.textContent || n.tagName).trim(); });
    const tab = async (want, key = 'Tab') => { for (let k = 0; k < 80 && !(await at()).startsWith(want); k++) await d.keyboard.press(key); if (!(await at()).startsWith(want)) throw Error(`${want} is not reached with ${key}`); };
    const line = async t => { await d.keyboard.type(t); await d.keyboard.press('Enter'); };
    await d.evaluate(() => { edit({ op: 'remove', ids: [...S.order] }); document.activeElement.blur(); document.querySelector('#doc').scrollIntoView(); });
    await tab('Proof'); await d.keyboard.press('Enter');
    same('the caret stands in the proof', (await at()).startsWith('Proof, line by line'), true);
    await line('if n is odd then n^2 is odd');
    await said('Ways to begin');
    await line('n = 2k + 1');
    await said('Follows from the condition n is odd');
    await line('n^2 = 4k^2 + 1');
    await said('Does not follow. For k = 1, n = 3');
    if ((await d.innerText('.cell.ask .out')).includes('is complete')) fault('a proof line by line', 'it is called complete');
    if (SHOTS) await d.screenshot({ path: path.join(SHOTS, `proof-wrong-${width}.png`), fullPage: true });
    // Back into the wrong line, and Ctrl+Enter runs without a new one
    await d.keyboard.press('ArrowUp'); await d.keyboard.press('End');
    for (let k = 0; k < 4; k++) await d.keyboard.press('Backspace');
    await d.keyboard.type(' + 4k + 1'); await d.keyboard.press('Control+Enter');
    await said('No line that holds says yet'); await d.waitForFunction(() => !document.querySelector('.cell.ask .out').innerText.includes('Does not follow'), null, { timeout: 60000 });
    await d.keyboard.press('ArrowDown');
    await tab('Hint'); await d.keyboard.press('Enter');
    await said('Hint. ');
    same('the caret is back in the proof', (await at()).startsWith('Proof, line by line'), true);
    await d.keyboard.press('Enter');
    await line('= 2(2k^2 + 2k) + 1');
    await line('so n^2 is odd');
    await said('The proof is complete'); await said('PROVED');
    if ((await d.innerText('.cell.ask .out')).includes('Hint. ')) fault('a proof line by line', 'a hint that nobody asked for');
    await check(d, `a proof, ${width} px`);
    if (SHOTS) await d.screenshot({ path: path.join(SHOTS, `proof-${width}.png`), fullPage: true });
    // A form that is filled in, and the notebook as it is kept
    await d.evaluate(() => { edit({ op: 'remove', ids: [...S.order] }); document.activeElement.blur(); });
    await tab('Code'); await d.keyboard.press('Enter'); await d.keyboard.press('Alt+Digit6');
    await line('n^2 + n is even for every whole number n');
    await said('Cases'); await tab('Cases'); await d.keyboard.press('Enter');
    await said('Case 2');
    await d.keyboard.type('n = 2k'); await d.keyboard.press('Control+Enter');
    await said('Follows from line 1. k is a new letter');
    if (SHOTS) await d.screenshot({ path: path.join(SHOTS, `proof-cases-${width}.png`), fullPage: true });
    await d.reload(); await d.waitForSelector('html[data-ready]');
    same('it comes back as a proof', await d.evaluate(() => isProof(cells.get(S.order[0]).data)), true);
    await d.context().close();
  });
  await test('the tutorial of proofs line by line', async () => {
    const d = await open(420, 'light', {}, 'notebook.html#open=own-proofs');
    const proofs = await d.evaluate(() => { const l = S.order.filter(id => isProof(cells.get(id).data)); run(l); return l.length; });
    same('proofs in it', proofs > 5, true);
    await d.waitForFunction(n => [...document.querySelectorAll('#doc .out')].filter(o => /Line by line|Write the first line/.test(o.textContent)).length >= n, proofs, { timeout: 60000 });
    await check(d, 'the tutorial of proofs');
    if (SHOTS) await d.screenshot({ path: path.join(SHOTS, 'proof-tutorial.png'), fullPage: true });
    await d.context().close();
  });
  await test('forms in a notebook that somebody sent', async () => {
    const c = await browser.newContext({ serviceWorkers: 'block' }), s = await c.newPage();
    await s.goto(`${home}notebook.html`);
    await s.waitForSelector('html[data-ready]', { timeout: 60000 });
    const text = 'quod notebook 1\ntitle: Sent\n\n--- code\nDynamicModule[{n = 0}, Column[{Button["more", n = n + 1], Dynamic[n^2]}]]\n\n--- code\nManipulate[a^2, {a, 0, 10, 1}]\n';
    await s.setInputFiles('input[accept*=".quod"]', { name: 'sent.quod', mimeType: 'text/plain', buffer: Buffer.from(text) });
    await s.waitForSelector('#banner:not([hidden])');
    await s.waitForTimeout(1500);
    same('nothing runs when a file is opened', await s.evaluate(() => document.querySelectorAll('#doc .out > *').length), 0);
    await s.click('#banner button:text-is("Run all")');
    await s.waitForSelector('.qb-press', { timeout: 60000 });
    await s.waitForSelector('.knob.slider input[type=range]');
    await s.focus('.qb-press');
    for (const want of ['1', '4', '9']) {
      await s.keyboard.press('Enter');
      await s.waitForFunction(want => [...document.querySelectorAll('.layout')].some(n => n.textContent.includes(want)), want, { timeout: 20000 });
    }
    if (await s.evaluate(() => document.body.innerText.includes('is not a function'))) fault('a form in a notebook', 'it speaks of its own parts');
    await s.focus('.knobs input[type=range]');
    for (let k = 0; k < 7; k++) await s.keyboard.press('ArrowRight');
    await s.waitForFunction(() => [...document.querySelectorAll('.out')].some(n => n.textContent.includes('49')), null, { timeout: 20000 });
    await s.click('#menu');
    await s.click('.pop >> text=Options');
    await s.click('text=Page without code');
    await s.waitForTimeout(500);
    if (await s.evaluate(() => /Manipulate\[|DynamicModule\[/.test(document.body.innerText))) fault('a page without code', 'it shows code');
    if (!await s.evaluate(() => document.querySelector('.qb-press').checkVisibility() && document.querySelector('.knobs input').checkVisibility())) fault('a page without code', 'the inputs are gone');
    if (SHOTS) await s.screenshot({ path: path.join(SHOTS, 'without-code.png') });
    await c.close();
  });

  // ---------- how the pages behave under the hand ----------
  const ask = async (p, q) => { await p.fill('#q', q); await p.press('#q', 'Enter'); await answered(p, q); };
  const quiet = p => p.waitForFunction(() => !S.busy && !pumping, null, { timeout: 60000 });
  const focus = p => p.evaluate(() => { const n = document.activeElement; return n.id || n.getAttribute('aria-label') || n.textContent.trim().slice(0, 40) || n.tagName; });
  /** Fingers on the glass: a list of the points at each moment. */
  const fingers = async (p, ...moments) => {
    const c = await p.context().newCDPSession(p), send = (type, at) => c.send('Input.dispatchTouchEvent', { type, touchPoints: at.map(([x, y], id) => ({ x, y, id })) });
    for (const [k, at] of moments.entries()) { await send(k ? 'touchMove' : 'touchStart', at); await p.waitForTimeout(16); }
    await send('touchEnd', []);
    await p.waitForTimeout(300);
  };
  const path10 = f => Array.from({ length: 11 }, (_, k) => f(k / 10));

  for (const at of ['', '#q=integrate%201%2F(x%5E5%2B1)', '#q=truth%20table%20for%20p%20and%20q%20and%20not%20r%20or%20s', '#q=y%20%3D%20a%20x%5E2%20%2B%20b%20x%20%2B%20c', 'notebook.html', 'notebook.html#open=first-steps', 'credits.html', 'docs/index.html', 'docs/learn.html', 'docs/examples.html', 'docs/examples/equations.html', 'docs/names.html', 'docs/kinds.html', 'docs/rules.html', 'docs/ref/Integrate.html'])
    await test(`nothing scrolls sideways at 320 px: ${decodeURIComponent(at) || 'first page'}`, async () => {
      const d = await browser.newContext({ viewport: { width: 320, height: 640 }, hasTouch: true, isMobile: true, serviceWorkers: 'block' }), p = await d.newPage();
      await p.goto(home + at);
      if (at !== 'credits.html') await p.waitForSelector('html[data-ready]', { timeout: 60000 });
      if (at.startsWith('#q')) await p.waitForFunction(() => now && now.done, null, { timeout: 60000 });
      if (at.startsWith('notebook')) await quiet(p);
      await p.waitForTimeout(200);
      // The window of a phone grows with a page that is too wide: the width of the screen counts
      const wide = await p.evaluate(() => Math.max(document.documentElement.scrollWidth, innerWidth));
      if (wide > 320) fault(at, `the page is ${wide} px wide`);
      await d.close();
    });

  await test('nothing jumps when an answer comes in', async () => {
    const p = await open(1280, 'light');
    await p.evaluate(() => { window.shifts = []; new PerformanceObserver(l => { for (const e of l.getEntries()) shifts.push(e.value); }).observe({ type: 'layout-shift' }); });
    for (const q of ['3/4 + 5/6', 'solve x^2 - 5x + 6 = 0', 'integrate x e^x', 'plot sin(x)/x', 'population of France', 'days until Christmas', 'eigenvalues of [[2,1],[1,2]]']) {
      await p.evaluate(() => { shifts.length = 0; });
      await ask(p, q);
      await p.waitForTimeout(300);
      const sum = await p.evaluate(() => shifts.reduce((a, b) => a + b, 0));
      if (sum > 0.05) fault(q, `the page jumps by ${sum.toFixed(3)}`);
    }
    await p.context().close();
  });
  await test('menus: they open where there is room, and the keyboard finds in and out', async () => {
    const p = await open(360, 'light'), q = 'solve x^2 - 5x + 6 = 0', lies = () => p.evaluate(() => !!document.querySelector('.menu[open]'));
    await ask(p, q);
    const last = p.locator('.menu summary').last();
    for (const edge of ['bottom', 'top']) {
      await last.evaluate((n, edge) => { const r = n.getBoundingClientRect(); scrollBy(0, edge === 'bottom' ? r.bottom - innerHeight + 4 : r.top - 80); }, edge);
      await last.tap();
      await p.waitForTimeout(100); // the menu turns with the event that says it is open
      const [top, bottom, high] = await p.evaluate(() => { const r = document.querySelector('.menu[open] > div').getBoundingClientRect(); return [r.top, r.bottom, innerHeight]; });
      if (top < 0 || bottom > high) fault('menus', `at the ${edge} it lies from ${top} to ${bottom} of ${high}`);
      await p.keyboard.press('Escape');
    }
    await p.focus('#part-result .menu summary');
    const at = await focus(p);
    await p.keyboard.press('Enter'); await p.keyboard.press('ArrowDown');
    same('an arrow goes into the menu', await p.evaluate(() => !!document.activeElement.closest('.menu > div')), true);
    await p.keyboard.press('Escape');
    same('Escape leads back to the three dots', await focus(p), at);
    await p.keyboard.press('Enter');
    for (let k = 0; k < 9; k++) await p.keyboard.press('Tab');
    same('Tab past the menu closes it', await lies(), false);
    await p.context().close();
  });
  await test('an old answer looks old, and an example hands the focus on', async () => {
    const p = await open(1280, 'light'), pale = () => p.evaluate(() => +getComputedStyle(document.querySelector('#page')).opacity < 0.6);
    await p.focus('.examples section.on a'); await p.keyboard.press('Enter');
    await p.waitForFunction(() => now && now.done);
    same('the focus is on the answer', await focus(p), 'asked');
    same('a new answer is not pale', await pale(), false);
    await p.focus('#q'); await p.keyboard.type('1');
    await p.waitForFunction(() => +getComputedStyle(document.querySelector('#page')).opacity < 0.6, null, { timeout: 5000 });
    await p.context().close();
  });
  await test('fingers: a new line, a picture that is pushed, a slider that is passed', async () => {
    const p = await open(360, 'light');
    await p.tap('#q'); await p.keyboard.type('2x = 4');
    await p.tap('#line'); await p.keyboard.type('x = 2');
    same('a new line without Shift', await p.inputValue('#q'), '2x = 4\nx = 2');
    await ask(p, 'plot sin(x)/x');
    const picture = () => p.evaluate(() => document.querySelector('.qp canvas').toDataURL()), before = await picture(), c = await p.locator('.qp canvas').boundingBox();
    await fingers(p, ...path10(k => [[c.x + 80 + 90 * k, c.y + 90], [c.x + 140 + 90 * k, c.y + 90]]));
    if (await picture() === before) fault('two fingers', 'the picture stays');
    await ask(p, 'y = a x^2 + b x + c');
    const s = p.locator('.sliders input').nth(1), v = await s.inputValue();
    await s.scrollIntoViewIfNeeded();
    let b = await s.boundingBox();
    await fingers(p, ...path10(k => [[b.x + b.width * 0.8, b.y + b.height / 2 - 200 * k]]));
    same('a slider that the finger only passes', await s.inputValue(), v);
    b = await s.boundingBox();
    await fingers(p, ...path10(k => [[b.x + b.width * 0.3 + 90 * k, b.y + b.height / 2]]));
    if (await s.inputValue() === v) fault('a slider', 'a finger does not move it');
    await p.context().close();
  });
  await test('a phone: keys for mathematics, a long question, and who comes back', async () => {
    const p = await open(360, 'light'), shown = s => p.evaluate(s => document.querySelector(s).checkVisibility(), s);
    same('no row of keys before one types', await shown('#pad'), false);
    await p.tap('#q'); await p.tap('#pad button[aria-label="solve"]'); await p.keyboard.type('x');
    await p.tap('#pad button[aria-label="Power"]'); await p.keyboard.type('2 = ');
    await p.tap('#pad button[aria-label="Square root"]'); await p.keyboard.type('16');
    same('the keys write at the caret', await p.inputValue('#q'), 'solve x^2 = √(16)');
    const small = await p.evaluate(() => [...document.querySelectorAll('#pad button')].filter(b => b.offsetWidth < 44 || b.offsetHeight < 44).length);
    same('keys that are too small for a finger', small, 0);
    const long = 'A cinema ticket costs 9 dollars. Mr Hill buys 4 tickets and pays with a 50 dollar note. How much change does he get?', high = () => p.evaluate(() => document.querySelector('.box').offsetHeight);
    await ask(p, long);
    await p.evaluate(() => document.activeElement.blur());
    if (await high() > 84) fault('a long question', `it keeps ${await high()} px of the screen`);
    await p.tap('#q');
    if (await high() < 110) fault('a long question', 'it stays folded while one types');
    await p.evaluate(() => { document.activeElement.blur(); document.querySelector('.brand').click(); });
    await p.waitForFunction(() => document.querySelector('#earlier.again a'));
    await p.addInitScript(() => { window.shifts = 0; new PerformanceObserver(l => { for (const e of l.getEntries()) shifts += e.value; }).observe({ type: 'layout-shift', buffered: true }); });
    await p.reload(); await p.waitForFunction(() => document.documentElement.dataset.ready);
    const moved = await p.evaluate(() => shifts);
    if (moved > 0.05) fault('the last questions', `the first page jumps by ${moved.toFixed(3)}`);
    await p.tap('#earlier.again a');
    await p.waitForFunction(() => now && now.done);
    same('an earlier question is asked again', await p.inputValue('#q'), long);
    await p.context().close();
  });
  await test('what the first page weighs without the engine', async () => {
    const page = fs.readFileSync(path.join(WEB, 'index.html'), 'utf8'), names = ['index.html', ...[...page.matchAll(/<(?:script src|link rel="stylesheet" href)="([^"]+)"/g)].map(m => m[1])];
    const sum = names.reduce((n, f) => n + require('zlib').gzipSync(fs.readFileSync(path.join(WEB, f)), { level: 9 }).length, 0);
    if (sum > 88000) fault('the first page', `${sum} bytes compressed, and 88,000 is the limit: take something out, or load it when it is needed`);
  });
  await test('the wheel moves the page and not the picture', async () => {
    const p = await open(1280, 'light');
    await ask(p, 'plot sin(x)/x');
    const b = await p.locator('.qp canvas').boundingBox();
    await p.mouse.move(b.x + 300, b.y + 150); await p.mouse.down(); await p.mouse.move(b.x + 330, b.y + 150, { steps: 4 }); await p.mouse.up();
    await p.mouse.wheel(0, 200);
    await p.waitForFunction(() => scrollY > 100, null, { timeout: 5000 });
    await p.context().close();
  });
  await test('the notebook: panels, focus, printing and a stopped run', async () => {
    const p = await open(1280, 'dark', {}, 'notebook.html');
    await quiet(p);
    for (const [button, panel] of [['palette-toggle', 'palette'], ['about-toggle', 'about']]) {
      await p.focus(`#${button}`); await p.keyboard.press('Enter');
      await p.waitForFunction(id => document.getElementById(id).contains(document.activeElement), panel, { timeout: 10000 }).catch(() => fault(panel, 'it opens without the focus'));
      await p.keyboard.press('Escape');
      same(`Escape closes ${panel}`, await p.evaluate(id => document.getElementById(id).hidden, panel), true);
      same('the focus is back on its button', await focus(p), button);
    }
    await p.focus('.brand'); await p.keyboard.press('Shift+Tab'); await p.keyboard.press('Enter');
    same('the first stop leads to the cells', await p.evaluate(() => document.activeElement.classList.contains('cell')), true);
    let lost = 0;
    for (let k = 0; k < 50; k++) { await p.keyboard.press('Tab'); lost += await p.evaluate(() => document.activeElement === document.body); }
    if (lost > 1) fault('the notebook', `Tab leads nowhere ${lost} times`); // once around, it leaves the page
    const theme = () => p.evaluate(() => document.documentElement.dataset.theme || '');
    const was = await theme();
    await p.evaluate(() => dispatchEvent(new Event('beforeprint'))); same('it is printed on white', await theme(), 'light');
    await p.evaluate(() => dispatchEvent(new Event('afterprint'))); same('and dark again', await theme(), was);
    await p.evaluate(() => run([insert(cells.size, 'code', 'FactorInteger[2^389 - 25]'), insert(cells.size, 'code', '1 + 1')]));
    await p.waitForFunction(() => document.querySelector('#run-all').textContent === 'Stop');
    await p.click('#run-all'); // at once
    await p.waitForFunction(() => /1 cell not run/.test(document.querySelector('#state').textContent), null, { timeout: 5000 });
    await p.click('#state button:text-is("Run the rest")');
    await p.waitForFunction(() => [...document.querySelectorAll('#doc .result')].at(-1).textContent === '2', null, { timeout: 60000 });
    await p.context().close();
  });
  await test('the notebook can be read before its engine is there', async () => {
    const c = await browser.newContext({ serviceWorkers: 'block' }), p = await c.newPage();
    let come; const late = new Promise(ok => { come = ok; });
    await p.route(/\/parts\//, async r => { await late; await r.continue(); });
    await p.goto(`${home}notebook.html`);
    await p.waitForSelector('html[data-ready]', { timeout: 60000 });
    if (await p.locator('.cell').count() < 5) fault('the notebook', 'its cells are not shown');
    // The core works out this notebook alone, and no line says that something is missing
    const has = t => p.waitForFunction(t => [...document.querySelectorAll('#doc .result')].some(n => n.textContent.includes(t)), t, { timeout: 60000 });
    await has('2.006');
    same('nothing is missing', await p.textContent('#loading'), '');
    // A cell that needs a part waits for it, and what was defined before it is still known afterwards
    await p.evaluate(() => { insert(S.order.length, 'code', 'half = 21'); run([S.order.at(-1)]); });
    await has('21');
    await p.evaluate(() => { insert(S.order.length, 'code', '{2 half, Series[Gamma[x], {x, 0, 1}], PartitionsP[50], AiryAi[1.0]}'); run([S.order.at(-1)]); });
    await p.waitForFunction(() => /Loading what this needs/.test(document.querySelector('#loading').textContent), null, { timeout: 20000 });
    come();
    await has('204226');
    await has('42');
    same('the line is gone', await p.textContent('#loading'), '');
    await c.close();
  });
  await browser.close();
  server.close();
  console.log(wrong.length ? `\n${wrong.length} faults` : '\nEverything is in order.');
  process.exitCode = wrong.length ? 1 : 0;
})();
