// js/year-pop.js — the year planner's day pop-up (routes/more.rs `planner`): the whole titles and times of everything on a
// day, beside it. A mouse shows it by pointing at the day, a finger by tapping it. window.practical.yearPop(root) wires the
// calendar page once and returns { tap(cell), hide() } (calendar.js)
(function () {
  const { $, $$, esc, parseYmd } = practical;
  const COLS = 3, GAP = 6, EDGE = 8, DELAY = 180; // columns a full day may take; px beside the day; px to the window's edge; ms before the first one, so that a pointer passing over draws none
  practical.yearPop = root => {
    let pop = null, on = null, quiet = null, timer = 0, finger = false; // on: its day; quiet: a pressed day, silent until the pointer has left it; finger: the last press was none of a mouse (a device may have both)
    const cellOf = t => t && t.closest && t.closest('.planner .c[data-e]');
    const hide = () => { clearTimeout(timer); if (pop) pop.remove(); pop = on = null; };
    function show(c) {
      hide(); const lines = $$('.yl > li', root), ns = c.dataset.e.split(' ').map(n => lines[n]).filter(Boolean); if (!ns.length || !c.isConnected) return;
      const d = parseYmd(c.dataset.date), kw = practical.isoWeek(d);
      pop = document.createElement('div'); pop.className = 'ypop'; pop.setAttribute('role', 'tooltip'); on = c;
      pop.innerHTML = `<b>${esc(dfmt(d, { weekday: 'long', day: 'numeric', month: 'long' }))} <small>${esc(tr('js-week-short', { w: kw }))}</small></b><ul></ul>`;
      const ul = $('ul', pop); ns.forEach(n => ul.append(n.cloneNode(true))); document.body.append(pop);
      // a day too full for the window's height takes more columns; what even they cannot hold is counted
      const tall = () => pop.offsetHeight > innerHeight - 2 * EDGE;
      for (let n = 2; n <= COLS && tall(); n++) { pop.style.setProperty('--n', n); ul.style.gridTemplateRows = `repeat(${Math.ceil(ns.length / n)}, auto)`; }
      for (let n = ns.length - 1, li = null; n > 0 && tall(); n--) { // the last line says how many more there are
        if (!li) { li = document.createElement('li'); li.className = 'more'; ul.append(li); } li.previousElementSibling.remove(); li.textContent = tr('js-color-more', { n: ns.length - n });
        const cols = +pop.style.getPropertyValue('--n') || 1; if (cols > 1) ul.style.gridTemplateRows = `repeat(${Math.ceil((n + 1) / cols)}, auto)`;
      }
      const r = c.getBoundingClientRect(), w = pop.offsetWidth, h = pop.offsetHeight, right = r.right + GAP;
      const x = right + w <= innerWidth - EDGE ? right : r.left - GAP - w; // right of the day, at the window's right edge left of it
      if (x >= EDGE) { pop.style.left = x + 'px'; pop.style.top = Math.max(EDGE, Math.min(r.top - 10, innerHeight - h - EDGE)) + 'px'; return; }
      // no room on either side (a phone): below the day, else above it
      pop.style.left = Math.max(EDGE, Math.min(r.left, innerWidth - w - EDGE)) + 'px'; const low = r.bottom + GAP;
      pop.style.top = (low + h <= innerHeight - EDGE ? low : Math.max(EDGE, r.top - GAP - h)) + 'px';
    }
    root.addEventListener('pointerover', e => {
      if (e.pointerType !== 'mouse') return; const c = cellOf(e.target); if (c && (c === on || c === quiet)) return;
      const had = !!pop; hide(); quiet = null; if (!c || e.buttons) return;
      if (had) show(c); else timer = setTimeout(() => show(c), DELAY);
    });
    root.addEventListener('pointerleave', e => { if (e.pointerType === 'mouse') { quiet = null; hide(); } }); // a finger leaves as it is lifted
    // a press picks the day, sweeps over days or opens the editor: the pop-up goes and stays away from that day
    addEventListener('pointerdown', e => { const c = cellOf(e.target); finger = e.pointerType !== 'mouse'; if (e.pointerType === 'mouse') { quiet = c; hide(); } else if (c !== on) hide(); }, true);
    addEventListener('scroll', hide, true); addEventListener('wheel', hide, { capture: true, passive: true }); addEventListener('blur', hide); addEventListener('resize', hide);
    addEventListener('keydown', e => { if (!['Shift', 'Control', 'Alt', 'Meta'].includes(e.key)) hide(); }, true);
    return { hide, tap: c => { if (!finger) return; if (c === on) hide(); else if (c.dataset.e) show(c); else hide(); } };
  };
})();
