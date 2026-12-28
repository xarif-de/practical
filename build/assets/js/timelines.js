// js/timelines.js — the day axes of render/timeline.rs: the now line on today's axis, the day view's metro lines beside its
// entries (article[data-m]), the axis toggle and new entries from the axis; window.practical.timelines.mount(scope) (calendar.js `wire`, `wireItems`)
(function () {
  const { $, $$, ymd } = practical;
  const SVG = 'http://www.w3.org/2000/svg', LANE = 14;
  const hoursNow = () => { const t = new Date(); return { day: ymd(t), h: t.getHours() + t.getMinutes() / 60 }; };
  // now on an axis as hours (--y) and folded hours (--z) from its first hour, or null when the axis is not today's or now
  // lies outside it
  function nowAt(el) {
    const { day, h } = hoursNow(), a = +el.dataset.a, u = el.dataset.u || '';
    if (el.dataset.date !== day || h < a || h > a + u.length) return null;
    let y = 0, z = 0;
    for (let x = 0; x < u.length; x++) { const f = Math.min(1, Math.max(0, h - a - x)); if (u[x] === '1') y += f; else z += f; }
    return { y, z };
  }
  function axisNow(el) {
    const n = $('.now', el); if (!n) return; const p = nowAt(el);
    n.hidden = !p; if (p) { n.style.setProperty('--y', p.y.toFixed(4)); n.style.setProperty('--z', p.z.toFixed(4)); }
  }
  /* metro lines: an entry's line runs from its start to its end, a circle sits at its time label. The time between two
     rows runs evenly from one row's label to the next one's ("anchors"); the latest end sits at the list's last row. A row
     taller than its head (notes, place, links) does not stretch time: time runs over its head only (label … label + core),
     the rest is a flat stretch the running lines pass without time passing; an end at that moment sits at its top */
  function anchors(rows) {
    const pts = [], T1 = Math.max(...rows.map(r => r.e));
    rows.forEach((r, i) => {
      const tn = i + 1 < rows.length ? rows[i + 1].s : T1;
      pts.push([r.s, r.label]);
      if (r.h - r.core > 8 && tn > r.s) pts.push([tn, r.label + r.core]);
    });
    const last = rows[rows.length - 1];
    if (T1 > pts[pts.length - 1][0]) pts.push([T1, last.label + Math.min(last.core, last.h - 15)]);
    return t => {
      if (t <= pts[0][0]) return pts[0][1];
      for (let k = 1; k < pts.length; k++) { const [t0, y0] = pts[k - 1], [t1, y1] = pts[k]; if (t0 <= t && t <= t1 && t1 > t0) return y0 + (t - t0) / (t1 - t0) * (y1 - y0); }
      return pts[pts.length - 1][1];
    };
  }
  const node = (tag, attrs, cls) => { const n = document.createElementNS(SVG, tag); for (const k in attrs) n.setAttribute(k, attrs[k]); if (cls) n.setAttribute('class', cls); return n; };
  function metro(box) {
    const svg = $(':scope > .metro', box); if (!svg || !box.isConnected) return;
    const B = box.getBoundingClientRect().top;
    const rows = $$(':scope > article[data-m]', box).map(el => {
      const [s, e, col, cx] = el.dataset.m.split(' ').map(Number), a = el.getBoundingClientRect(), t = $('time', el).getBoundingClientRect(), h3 = $('h3', el).getBoundingClientRect();
      return { s, e, col, cx: cx === 1, c: el.style.getPropertyValue('--c'), top: a.top - B, h: a.height, label: t.top - B + 11, core: Math.max(t.bottom, h3.bottom) + 14 - t.top };
    });
    svg.replaceChildren(); svg.setAttribute('height', box.offsetHeight); if (!rows.length || !rows[0].h) return; // hidden (display: none): nothing to measure
    const f = anchors(rows), n = +getComputedStyle(box).getPropertyValue('--mc') || 1;
    for (const r of rows) {
      const x = r.col * LANE + 7, y0 = rows.find(o => o.s === r.s).label, y1 = f(r.e), dot = Math.min(Math.max(r.label, y0), y1);
      const ln = node('line', { x1: x, y1: y0, x2: x, y2: Math.max(y0, y1 - 2) }, r.cx ? 'cx' : ''), ci = node('circle', { cx: x, cy: dot, r: 5.5 }, r.cx ? 'cx' : '');
      ln.style.stroke = r.c; ci.style.stroke = r.c; svg.append(ln, ci);
    }
    const { day, h } = hoursNow(), T0 = Math.min(...rows.map(r => r.s)), T1 = Math.max(...rows.map(r => r.e)), doc = box.closest('[data-date]');
    if (doc && doc.dataset.date === day && h >= T0 && h <= T1) { const y = f(h); svg.append(node('line', { x1: -4, y1: y, x2: (n - 1) * LANE + 12, y2: y }, 'nowl')); }
  }
  const seen = new WeakSet(), ro = 'ResizeObserver' in window ? new ResizeObserver(es => es.forEach(e => metro(e.target))) : null;
  /* the axis and its toggle fill the window below where they start (--vis, views.css): seen whole without scrolling; once
     the page scrolls they stick higher up, and the room below stays free */
  const fit = body => {
    const m = body.closest('main'); if (!m) return; // the page scrolls in <main> (frame.css), below the top bar
    const top = body.getBoundingClientRect().top - m.getBoundingClientRect().top + m.scrollTop;
    body.style.setProperty('--vis', Math.max(240, m.clientHeight - top - 28) + 'px');
  };
  addEventListener('resize', () => { $$('.dbody').forEach(fit); $$('.axbox').forEach(place); });
  /* the day view's axis holds the whole day and scrolls in its box: to an hour before the first entry, else to now (today)
     or the morning; a redraw of the same day (a save, a change elsewhere) leaves it where the user had it */
  let at = { date: '', h: 0 }; // h: the axis' first hour in sight (not pixels: an hour is lower on a phone)
  const wired = new WeakSet();
  function place(box) {
    const ax = $('.dtl', box); if (!ax || !box.clientHeight) return; // folded away or hidden (a phone): placed when it is shown
    // an entry that runs on from the day before says nothing about this one
    const date = ax.dataset.date, first = Math.min(...$$('article[data-m]', box.parentNode).filter(a => a.dataset.date === date).map(a => parseFloat(a.dataset.m))), { day, h } = hoursNow();
    if (at.date !== date) at = { date, h: Math.max(0, (isFinite(first) ? first : date === day ? h : 8) - 1) };
    box.scrollTop = at.h * hourPx(ax);
  }
  const hourPx = ax => { const l = $$('.hl', ax); return (l[l.length - 1].getBoundingClientRect().top - l[0].getBoundingClientRect().top) / (l.length - 1); }; // between its hour lines: the axis itself is a little taller
  /* a new entry from the axis: a click on a free half hour takes an hour from there, a press drawn over the axis its
     quarters; what it would be shows under the pointer. A finger taps (a drag scrolls) */
  const hm = x => `${String(Math.floor(x)).padStart(2, '0')}:${String(Math.round(x % 1 * 60)).padStart(2, '0')}`, DRAG_MIN = 6;
  function axisNew(box) {
    const ax = $('.dtl', box), blks = $('.blks', ax); let ghost = null, press = null, free = false; // free: the press began on no entry
    const hour = e => Math.max(0, Math.min(23.75, Math.floor((e.clientY - blks.getBoundingClientRect().top) / hourPx(ax) * 4) / 4));
    const hide = () => { if (ghost) ghost.remove(); ghost = null; };
    const show = (a, b, text) => { if (!ghost) { ghost = document.createElement('span'); ghost.className = 'ghost'; blks.append(ghost); } ghost.style.setProperty('--y', a); ghost.style.setProperty('--d', b - a); ghost.textContent = text; };
    const slot = e => { const a = Math.min(23, Math.floor(hour(e) * 2) / 2); return [a, a + 1]; };
    const open = (a, b) => { hide(); if (window.rusticalEd) window.rusticalEd.open(null, { day: ax.dataset.date, start: hm(a), end: hm(b) }); };
    const end = () => { const p = press; press = null; removeEventListener('keydown', key, true); return p; }, drop = () => { end(); hide(); };
    // Escape drops a drawn time; the release and the click that still follow create nothing
    const key = e => { if (!ax.isConnected) { end(); return; } if (e.key !== 'Escape' || !press || !press.on) return; e.preventDefault(); e.stopPropagation(); free = false; drop(); };
    blks.addEventListener('pointermove', e => {
      if (e.pointerType === 'touch') return;
      if (press && !(e.buttons & 1)) end(); // released outside the window
      if (press) {
        if (!press.on && Math.abs(e.clientY - press.y) < DRAG_MIN) return;
        const x = hour(e); press.on = true; press.a = Math.min(press.h, x); press.b = Math.max(press.h, x) + .25; show(press.a, press.b, `${hm(press.a)}–${hm(press.b)}`); return;
      }
      if (e.target.closest('.blk')) { hide(); return; }
      const [a, b] = slot(e); show(a, b, '+ ' + hm(a));
    });
    blks.addEventListener('pointerleave', () => { if (!press) hide(); });
    blks.addEventListener('pointerdown', e => { free = !e.button && !e.target.closest('.blk'); if (!free || e.pointerType === 'touch') return; e.preventDefault(); end(); press = { h: hour(e), y: e.clientY, on: false }; addEventListener('keydown', key, true); blks.setPointerCapture(e.pointerId); });
    blks.addEventListener('pointerup', () => { const p = end(); if (!p || !p.on) return; free = false; open(p.a, p.b); }); // the click that follows is none
    blks.addEventListener('pointercancel', drop);
    blks.addEventListener('click', e => { if (!free || e.target.closest('.blk')) return; free = false; open(...slot(e)); });
    blks.addEventListener('mousedown', e => e.preventDefault()); // the focus stays where it was, the editor hands it back there
    box.addEventListener('scroll', () => { if (box.clientHeight) at = { date: ax.dataset.date, h: box.scrollTop / hourPx(ax) }; if (!press) hide(); }, { passive: true });
  }
  function toggle(body) {
    fit(body);
    const bar = $(':scope > .dl-bar', body); if (!bar) return;
    const set = on => { body.classList.toggle('no-tl', !on); bar.setAttribute('aria-expanded', on ? 'true' : 'false'); };
    set(localStorage.daytl !== '0');
    const box = $(':scope > .axbox', body);
    bar.onclick = () => { const on = body.classList.contains('no-tl'); localStorage.daytl = on ? '1' : '0'; set(on); if (on && box) place(box); };
    if (box && !wired.has(box)) { wired.add(box); place(box); axisNew(box); }
  }
  function mount(scope) {
    $$('.dbody', scope).forEach(toggle);
    $$('.dtl', scope).forEach(axisNow);
    $$('.dtl [data-k]', scope).forEach(b => b.onclick = () => { const a = $(`.doc article[data-key="${CSS.escape(b.dataset.k)}"]`); if (a) { a.scrollIntoView({ block: 'nearest' }); a.click(); } });
    $$('.mbox', scope).forEach(box => { metro(box); if (ro && !seen.has(box)) { seen.add(box); ro.observe(box); } });
  }
  // the now line moves on by itself while the page stays open
  setInterval(() => { $$('.dtl').forEach(axisNow); $$('.mbox').forEach(metro); }, 60000);
  practical.timelines = { mount };
})();
