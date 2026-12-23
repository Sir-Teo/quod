// Fills demo-graphics.html from the scenes in demo-graphics.json.
'use strict';
(async () => {
  const box = document.getElementById('plots');
  try {
    const list = await (await fetch('demo-graphics.json')).json();
    for (const d of list) {
      const s = document.createElement('section'), h = document.createElement('h2'), c = document.createElement('code');
      h.textContent = d.head;
      c.textContent = d.source;
      s.append(h, c);
      box.append(s);
      QuodPlot.mount(s, d.scene, d.frames ? { control: v => d.frames[`${v.a},${v.b}`] } : {});
    }
  } catch (e) {
    box.textContent = `The pictures could not be loaded. Serve this folder over HTTP and check that demo-graphics.json is next to this page. (${e.message})`;
  }
})();
