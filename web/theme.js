// The choice of light or dark, kept in this browser and shared with the notebook. Loaded before the page is drawn.
'use strict';
{
  const dark = matchMedia('(prefers-color-scheme: dark)');
  const set = () => {
    let own = '';
    try { own = localStorage.getItem('quod.theme') || ''; } catch { /* storage is off */ }
    const now = document.documentElement.dataset.theme = own || (dark.matches ? 'dark' : 'light');
    document.querySelector('meta[name="theme-color"]')?.setAttribute('content', now === 'dark' ? '#191919' : '#ffffff'); // the bar of the phone
  };
  set();
  try { if ((localStorage.getItem('quod.asked') || '[]') !== '[]') document.documentElement.dataset.again = ''; } catch { /* storage is off */ }
  dark.addEventListener('change', set);
  addEventListener('storage', set);
  addEventListener('quod-theme', set);
  // Paper is white. Pictures repaint themselves when the theme changes.
  addEventListener('beforeprint', () => { document.documentElement.dataset.theme = 'light'; });
  addEventListener('afterprint', set);
}
