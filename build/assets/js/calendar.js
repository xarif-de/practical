// js/calendar.js — the calendar page (#viewroot): filter, fragment navigation, timeline, week stream, day ledger, orbit picker;
// window.rusticalCal, rusticalHost
(function () {
  const root = document.getElementById('viewroot');
  if (!root) return;
  const { $, $$, esc, pad, ymd, parseYmd: parse } = practical;
  const MON = MONTHS;
  const DOW = WEEKDAYS;
  const T = trs('js-ed-', ['copied']);
  // `at`: a series occurrence's local start (data-at on its start day): the editor asks there whether this one alone or the series changes
  const edOpen = (key, date, at) => window.rusticalEd && window.rusticalEd.open(key, date, false, null, at);
  // date = the picked day, which every view shows as selected; month (YYYY-MM) / week (its Monday) = what the
  // month / week view has on screen once scrolling left the picked day's — scrolling never changes the picked day
  const q0 = new URL(location.href).searchParams;
  const yearPop = practical.yearPop(root);
  let state = { view: root.dataset.view, date: root.dataset.date, cals: root.dataset.cals || '', month: q0.get('month'), week: q0.get('week') };
  const shown = (s = state) => s.view === 'month' && s.month ? s.month + '-01' : s.view === 'week' && s.week ? s.week : s.date; // the date whose month or week is on screen
  root.dataset.date = shown();
  let loading = null; // before the filter setup below: a filter kept in localStorage calls load() right away
  // the fragment on screen as fetched ({ href, html }) while nothing was added to it since (week blocks,
  // ledger rows, a carried ledger): a redraw-only load that gets the same text back leaves the view alone —
  // the live echo of the own save, a change elsewhere that this view does not show
  let onScreen = null;
  const today = root.dataset.today;

  // ---- filter (localStorage-persisted set of hidden calendars) ----
  const filterBox = $('#calfilter');
  const hidden = new Set(JSON.parse(localStorage.calHidden || '[]'));
  function calsParam() { const all = $$('input[data-cal]', filterBox).map(i => i.dataset.cal); const on = all.filter(c => !hidden.has(c)); return on.length === all.length ? '' : on.join(',') || '-'; } // '-' matches no calendar: an empty list means all of them
  if (filterBox) {
    $$('input[data-cal]', filterBox).forEach(i => { i.checked = !hidden.has(i.dataset.cal); i.addEventListener('change', () => { if (i.checked) hidden.delete(i.dataset.cal); else hidden.add(i.dataset.cal); persistFilter(); load(); }); });
    $$('[data-filter]', filterBox).forEach(a => a.addEventListener('click', e => { e.preventDefault(); const all = $$('input[data-cal]', filterBox); all.forEach(i => { const mine = !i.parentElement.querySelector('small'); i.checked = a.dataset.filter === 'all' || (a.dataset.filter === 'mine' && mine); if (i.checked) hidden.delete(i.dataset.cal); else hidden.add(i.dataset.cal); }); persistFilter(); load(); }));
    state.cals = calsParam(); practical.keepCals('calendar', state.cals);
    if (state.cals !== (root.dataset.cals || '')) load(false);
  }
  function persistFilter() { localStorage.calHidden = JSON.stringify([...hidden]); state.cals = calsParam(); practical.keepCals('calendar', state.cals); dropCarried(); }
  // holidays: a setting of the user (not of this browser), saved at once, then the view redraws
  $$('input[data-hol]', filterBox || document.createElement('div')).forEach(i => i.addEventListener('change', async () => {
    const body = {}; $$('input[data-hol]', filterBox).forEach(x => { body[x.dataset.hol] = x.checked; }); // no school switch → the setting stays
    practical.tell(await practical.send('/settings/holiday-display', 'POST', body));
    dropCarried(); load(false);
  }));

  // ---- navigation / fragment loading ----
  function url(fragment, s = state) { const u = new URL('/calendar', location.origin); u.searchParams.set('view', s.view); u.searchParams.set('date', s.date); if (s.view === 'month' && s.month && s.month !== s.date.slice(0, 7)) u.searchParams.set('month', s.month); if (s.view === 'week' && s.week && s.week !== localIso(weekStart(parse(s.date)))) u.searchParams.set('week', s.week); if (s.cals) u.searchParams.set('cals', s.cals); if (fragment) u.searchParams.set('fragment', '1'); return u; }
  async function load(push = true, prev = null) { // prev: the state before a page turn / view switch, back in place when its fetch fails
    const u = url(true);
    loading = u;
    // a month-to-month change glides (wheel, rail, orbit picker, today alike); the months in between are fetched alongside the target
    const turnOf = from => root.dataset.view === 'month' && state.view === 'month' && from.slice(0, 7) !== shown().slice(0, 7) ? (shown() > from ? 1 : -1) : 0;
    const from0 = root.dataset.date, between0 = turnOf(from0) ? monthsBetween(from0, shown()) : [];
    const midsP = between0.length && between0.length <= FLIP_FETCH && !reducedMotion() ? fetchMonths(between0) : Promise.resolve(null);
    const done = practical.progress(300); // also while a prefetch of it is still on its way
    try {
      let html = await practical.prefetched(u);
      // a failed fetch is told and leaves the view as it is; a session that ended goes to the login (practical.req), never into the view
      if (html === null) { const r = await practical.req(u, { headers: { Accept: 'text/html' }, as: 'text' }); if (loading !== u) return; if (!r.ok) { if (prev) state = prev; practical.tell(r); return; } html = r.data; }
      if (loading !== u) return;
      if (!push && onScreen && onScreen.href === u.href && onScreen.html === html) return;
      const mids = await midsP, s = state, dir = Math.sign(SLIDE.indexOf(s.view) - SLIDE.indexOf(root.dataset.view)); // another of the four views: it slides in
      await practical.slide(SLIDE.includes(s.view) && SLIDE.includes(root.dataset.view) ? dir : 0, () => {
      if (loading !== u) return; // a later load took over while the slide took its snapshot
      tlScroll = $('.tl', root) ? $('.tl', root).scrollTop : null;
      ledScroll = ledNode ? ledNode.scrollTop : null; // the ledger is carried over, and a detached node forgets where it stood
      if (flip) flip.end(); const from = root.dataset.date, turn = turnOf(from), oldMonth = $('.month', root);
      const between = !turn ? [] : from === from0 ? between0 : monthsBetween(from, shown()); // another load swapped meanwhile: the prefetched months no longer fit
      yearPop.hide(); root.innerHTML = html;
      root.dataset.view = s.view; root.dataset.date = shown();
      const h1 = root.querySelector('#title'); if (h1) document.title = h1.textContent.trim() + ' · ' + document.title.split(' · ').slice(1).join(' · ');
      if (push) history.pushState(s, '', url(false).pathname + url(false).search);
      onScreen = { href: u.href, html };
      wire(); if (turn) monthFlip(oldMonth, turn, between, from === from0 ? mids : null); });
    } catch (e) { console.error(e); } finally { done(); }
  }
  addEventListener('popstate', e => { if (e.state) { state = e.state; load(false); } });
  // the state shift() / go() lead to, without going there (also what a prefetch asks for)
  function shifted(dir) {
    const s = { ...state }, d = parse(s.date);
    if (s.view === 'day') d.setDate(d.getDate() + dir);
    else if (s.view === 'week') d.setDate(d.getDate() + 7 * dir);
    else if (s.view === 'month') { const m = parse(shown(s)); m.setDate(1); m.setMonth(m.getMonth() + dir); s.month = localIso(m).slice(0, 7); return s; }
    else d.setFullYear(d.getFullYear() + dir);
    s.date = ymd(d); return s;
  }
  function gone(view, date) { const s = { ...state }; if (date || (view && view !== s.view)) s.month = s.week = null; if (view) s.view = view; if (date) s.date = date; return s; } // a picked day or another view shows the picked day's month again
  function shift(dir) { const prev = state; state = shifted(dir); load(true, prev); }
  function go(view, date) { const prev = state; state = gone(view, date); load(true, prev); }
  // the fragments a navigation to `s` fetches: the target and the months a page turn glides past (load())
  function fetches(s) {
    const out = [url(true, s)].filter(u => !onScreen || u.href !== onScreen.href), from = root.dataset.date, to = shown(s); // not the view on screen
    if (root.dataset.view === 'month' && s.view === 'month' && from.slice(0, 7) !== to.slice(0, 7) && !reducedMotion()) { const b = monthsBetween(from, to); if (b.length <= FLIP_FETCH) out.push(...b.map(m => monthUrl(m, s))); }
    return out;
  }
  function pickDay(date) { // a click picks the day; the month or week on screen stays
    if (state.view === 'month') { state.month = shown().slice(0, 7); state.date = date; load(false); } // the agenda beside the grid shows it
    else { state.date = date; markPicked(); }
    history.replaceState(state, '', url(false).pathname + url(false).search); }
  function markPicked() { $$('.stream .dayblock, .planner .c[data-date]', root).forEach(b => b.classList.toggle('sel', b.dataset.date === state.date)); } // hoisted: wireItems calls it
  // the month grid and the year planner own the wheel: one touch of the trackpad (or one spin of a wheel) turns
  // exactly one page, however far it goes and however long its momentum runs (practical.wheelPages). The planner
  // leaves the wheel to .main where that scrolls (a narrow or short window: its lower days); a sideways touch belongs to the view switch below
  const SLIDE = ['day', 'week', 'month', 'planner']; // the views of the switch, in its order: a change between them slides (load)
  const monthWheel = practical.wheelPages(shift, e => { const d = e.target.closest && e.target.closest('.day.open'); return !!d && d.scrollHeight > d.clientHeight + 1; }); // an unfolded tile that scrolls keeps the wheel
  const yearWheel = practical.wheelPages(shift, () => { const m = $('.main'); return m.scrollHeight > m.clientHeight + 1; }); // .main scrolls, never the document (frame.css)
  // a sideways swipe steps through day | week | month | year (practical.swipeViews), not into or out of the "more" views
  practical.swipeViews($('.main'), () => $$('.toolbar .seg > button[data-view]', root), bs => bs.findIndex(b => b.dataset.view === state.view));
  // page turn: the leaving grid, every month in between and the arriving grid form one column that
  // glides past, eased in and out — the same glide whatever changed the month, and a far jump passes
  // every month on the way. The months in between are fetched with the target (up to FLIP_FETCH of
  // them); beyond that they are drawn as bare day grids, at that speed only the shape is visible.
  // A turn that starts mid-glide ends the running one first (load()).
  const FLIP_MS = 480, FLIP_STEP = 90, FLIP_MAX = 1500, FLIP_EASE = 'cubic-bezier(.65,0,.35,1)', FLIP_GAP = 24, FLIP_FETCH = 12; // ms for one page, ms per further page, cap; px between pages
  let flip = null;
  const reducedMotion = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
  const touch = () => matchMedia('(hover: none)').matches; // a second tap on the picked day creates there (the + it shows, chrome.css), not a double click
  const localIso = ymd;
  function monthsBetween(a, b) { const out = [], d = parse(a.slice(0, 7) + '-01'), dir = b > a ? 1 : -1; for (;;) { d.setMonth(d.getMonth() + dir); const m = localIso(d); if (m.slice(0, 7) === b.slice(0, 7)) return out; out.push(m); } } // first days of the months strictly between, in travel order
  const monthUrl = (m, s) => { const u = url(true, s); u.searchParams.set('month', m.slice(0, 7)); return u; };
  const fetchMonths = list => Promise.all(list.map(async m => { try { const u = monthUrl(m); let html = await practical.prefetched(u); if (html === null) { const r = await fetch(u, { headers: { Accept: 'text/html' } }); html = r.ok ? await r.text() : null; } return html === null ? null : new DOMParser().parseFromString(html, 'text/html').querySelector('.month'); } catch { return null; } }));
  function skeleton(m, dows) { const d = parse(m), y = d.getFullYear(), mo = d.getMonth(), first = new Date(y, mo, 1), c = new Date(y, mo, 1 - ((first.getDay() + 6) % 7)); let h = dows.map(x => `<div class="dow">${esc(x)}</div>`).join('');
    for (let i = 0; ; i++, c.setDate(c.getDate() + 1)) { if (i && i % 7 === 0 && (c.getMonth() !== mo || c.getFullYear() !== y)) break; h += `<div class="day${c.getMonth() !== mo ? ' other' : ''}"><span class="n">${c.getDate()}</span></div>`; }
    const el = document.createElement('div'); el.className = 'month'; el.innerHTML = h; return el; } // same week rule as render.rs month_weeks
  function monthFlip(old, dir, between, mids) {
    const cur = $('.month', root); if (!old || !cur || reducedMotion()) return;
    const dows = $$('.dow', cur).map(x => x.textContent), pages = between.map((m, i) => (mids && mids[i]) || skeleton(m, dows));
    const H = cur.getBoundingClientRect().height, step = H + FLIP_GAP, n = pages.length + 1;
    const wrap = document.createElement('div'); wrap.className = 'mflip'; wrap.style.height = `${H}px`; cur.replaceWith(wrap);
    const col = document.createElement('div'); col.className = 'mcol'; col.style.gridAutoRows = `${H}px`; col.style.gap = `${FLIP_GAP}px`;
    col.append(...(dir > 0 ? [old, ...pages, cur] : [cur, ...pages.reverse(), old])); wrap.append(col); // top to bottom = earlier to later
    wrap.addEventListener('wheel', monthWheel, { passive: false }); // the wheel keeps working over the moving column
    const a = col.animate([{ transform: `translateY(${dir > 0 ? 0 : -n * step}px)` }, { transform: `translateY(${dir > 0 ? -n * step : 0}px)` }], { duration: Math.min(FLIP_MAX, FLIP_MS + FLIP_STEP * (n - 1)), easing: FLIP_EASE, fill: 'forwards' });
    const end = () => { if (!flip) return; flip = null; a.cancel(); if (wrap.parentNode) wrap.replaceWith(cur); dragAgain(); };
    flip = { end }; a.onfinish = end;
  }

  // ---- timeline (right rail): client-rendered, endless in both directions; the SVG node and the
  // scroll position survive fragment swaps of the same kind, so selecting never re-centres ----
  const tip = document.createElement('div'); tip.className = 'tip'; tip.hidden = true; document.body.appendChild(tip);
  // `per` = items a year takes (weeks: 52-53 dots + 12 month lines; months: 12 dots + 1 year line).
  // The step sits halfway between the loose `step` and the one at which a whole year would fit the
  // rail — dense enough to show a good stretch, loose enough to read. A year marker is always on
  // screen regardless, because the top one sticks (`tlYearSync`). The chunk follows the density, or
  // a short rail would never fill its own height.
  const TLK = { weeks: { step: 30, y0: 16, r: 3.5, chunk: 26, per: 65 }, months: { step: 24, y0: 14, r: 3.5, chunk: 24, per: 13 } };
  const TL_LABEL = 16, TL_MID = 8; // height of the sticky year label and the height its line sits at
  let tlStep = 0, tlR = 0, tlRing = 0, tlChunk = 0;
  function tlMetrics(box, kind) { const k = TLK[kind], h = Math.max(200, box.clientHeight);
    const step = Math.max(6, Math.min(k.step, Math.round((k.step + h / k.per) / 2)));
    return { step, r: Math.min(k.r, step * 0.3), ring: Math.max(4.5, Math.min(7.5, step * 0.62)), chunk: Math.max(k.chunk, Math.ceil(h / step)) }; }
  const fmt = ymd;
  const dm = d => dfmt(d, { day: 'numeric', month: 'numeric' });
  const { isoWeek } = practical;
  const weekStart = d => { const w = new Date(d); w.setDate(w.getDate() - ((w.getDay() + 6) % 7)); return w; };
  const stepDate = (kind, d, n) => { const x = new Date(d); if (kind === 'weeks') x.setDate(x.getDate() + 7 * n); else x.setMonth(x.getMonth() + n); return x; };
  const periodOf = (kind, d) => kind === 'weeks' ? weekStart(d) : new Date(d.getFullYear(), d.getMonth(), 1);
  let tlSvg = null, tlKind = null, tlFirst = null, tlLast = null, tlItems = [], tlScroll = null, tlNearest = null; // tlNearest: the rail item nearest a pointer event (drag and drop jumps by it)
  // items: one per period, optional line before it (month start in weeks, January in months)
  function tlBuild(kind) {
    const k = { ...TLK[kind], step: tlStep, r: tlR }, todayD = parse(today), nowP = fmt(periodOf(kind, todayD));
    let y = k.y0, out = '', items = [];
    for (let d = new Date(tlFirst); d <= tlLast; d = stepDate(kind, d, 1)) {
      if (kind === 'weeks') {
        const first = [0, 1, 2, 3, 4, 5, 6].map(i => { const x = new Date(d); x.setDate(x.getDate() + i); return x; }).find(x => x.getDate() === 1);
        if (first) { const lbl = dfmt(first, { day: 'numeric', month: 'long', year: 'numeric' }), isY = first.getMonth() === 0; out += `<g class="mline${isY ? ' y' : ''}" data-y="${y}" data-date="${fmt(first)}" data-label="${lbl}"><line x1="18" x2="46" y1="${y}" y2="${y}"/><text x="50" y="${y + 4}">${isY ? first.getFullYear() : MON[first.getMonth()].slice(0, 3)}</text></g>`; items.push({ y, date: fmt(first), label: lbl, year: isY ? first.getFullYear() : 0 }); y += k.step; }
        const e = new Date(d); e.setDate(e.getDate() + 6);
        const lbl = `${tr('js-week-short', { w: isoWeek(d) })} · ${dm(d)} – ${dm(e)}`, ds = fmt(d);
        out += `<g class="wdot${ds === nowP ? ' now' : ''}" data-y="${y}" data-date="${ds}" data-label="${lbl}"><circle cx="32" cy="${y}" r="${k.r}"/></g>`;
        items.push({ y, date: ds, label: lbl, period: ds }); y += k.step;
      } else {
        if (d.getMonth() === 0) { out += `<g class="mline y" data-y="${y}" data-date="${fmt(d)}" data-label="${d.getFullYear()}"><line x1="18" x2="46" y1="${y}" y2="${y}"/><text x="50" y="${y + 4}">${d.getFullYear()}</text></g>`; items.push({ y, date: fmt(d), label: String(d.getFullYear()), year: d.getFullYear() }); y += k.step; }
        const lbl = `${MON[d.getMonth()]} ${d.getFullYear()}`, ds = fmt(d);
        out += `<g class="wdot${ds === nowP ? ' now' : ''}" data-y="${y}" data-date="${ds}" data-label="${lbl}"><circle cx="32" cy="${y}" r="${k.r}"/></g>`;
        items.push({ y, date: ds, label: lbl, period: ds }); y += k.step;
      }
    }
    tlSvg.setAttribute('height', y); tlSvg.setAttribute('viewBox', `0 0 88 ${y}`);
    tlSvg.innerHTML = out + `<circle class="sel" cx="32" r="${tlRing}" hidden/><circle class="pre" cx="32" r="${tlRing}" hidden/>`;
    tlItems = items; tlMark();
    return y;
  }
  function tlYearSync(box) { // the top year marker stays put until the next one pushes it out
    const el = $('.tly', box); if (!el || !tlItems.length) return;
    // The label draws its line at its own middle, so it stands for a marker at TL_MID. Handover
    // happens exactly when the arriving marker reaches that height: the old label is pushed out by
    // then and the new one takes its place with both lines at the same height. The year comes from
    // the last marker crossed, never from the item at the top — in the week rail the dot after the
    // January line carries its Monday, which usually still lies in December.
    const top = box.scrollTop + TL_MID;
    let cur = 0; for (let i = tlItems.length - 1; i >= 0; i--) if (tlItems[i].year && tlItems[i].y <= top) { cur = tlItems[i].year; break; }
    const next = tlItems.find(i => i.year && i.y > top);
    if (!cur) cur = next ? next.year - 1 : parse(tlItems[0].date).getFullYear();
    el.firstElementChild.textContent = cur;
    el.style.transform = next && next.y - top < TL_LABEL ? `translateY(${next.y - top - TL_LABEL}px)` : '';
  }
  const svgShow = (el, on) => on ? el.removeAttribute('hidden') : el.setAttribute('hidden', ''); // SVG elements have no .hidden property
  function tlMark() { // selection ring on the viewed period
    if (!tlSvg) return; const sel = tlSvg.querySelector('.sel'); const p = fmt(periodOf(tlKind, parse(shown())));
    const it = tlItems.find(i => i.period === p); if (it) sel.setAttribute('cy', it.y); svgShow(sel, !!it);
  }
  const TL_EDGE = 14; // px the ring keeps from the rail's edge — its own radius plus a little air
  function tlFollow() { // one rule for every rail (weeks in day/week, months elsewhere): it only moves when the
    const rail = $('.tl', root); if (!rail || !tlSvg) return; // ring would leave it, and then just far enough to let the ring hang at that edge
    const it = tlItems.find(i => i.period === fmt(periodOf(tlKind, parse(shown())))); if (!it) return;
    const y = it.y - rail.scrollTop, h = rail.clientHeight, edge = TL_EDGE + TL_LABEL; // the sticky year label sits on the top edge
    if (y < edge) rail.scrollTop = Math.max(0, it.y - edge);
    else if (y > h - TL_EDGE) rail.scrollTop = it.y - (h - TL_EDGE);
  }
  const tlSelect = () => { tlMark(); tlFollow(); }; // the viewed period changed: mark it and keep it in sight
  let tlHome = false; // the today button is the one jump that centres the rail instead of letting the ring hang at an edge
  const tlCentre = box => { tlMark(); const it = tlItems.find(i => i.period === fmt(periodOf(tlKind, parse(shown())))); box.scrollTop = it ? Math.max(0, it.y - box.clientHeight / 2) : 0; };
  function tlExtend(box) { // keep two chunks of slack above and below the viewport
    let changed = false;
    if (box.scrollTop < 300) { tlFirst = stepDate(tlKind, tlFirst, -tlChunk); const before = tlSvg.getBoundingClientRect().height; const h = tlBuild(tlKind); box.scrollTop += h - before; changed = true; }
    if (box.scrollTop + box.clientHeight > box.scrollHeight - 300) { tlLast = stepDate(tlKind, tlLast, tlChunk); tlBuild(tlKind); changed = true; }
    return changed;
  }
  function mountTimeline(box) {
    if (!box) return;
    const kind = box.dataset.kind, center = periodOf(kind, parse(box.dataset.center)), m = tlMetrics(box, kind);
    // a rail of the same kind is carried over with its scroll position — but only while it reaches
    // the period we are moving to; a jump past its ends (today from another year, the orbit picker)
    // gets a fresh rail around the target instead of one whose ring is nowhere
    if (tlSvg && tlKind === kind && tlStep === m.step && tlItems.some(i => i.period === fmt(center))) { box.appendChild(tlSvg); if (tlScroll != null) box.scrollTop = tlScroll; if (tlHome) tlCentre(box); else tlSelect(); }
    else { // a resized window changes the step, and a rail built at the old one has to go
      tlKind = kind; tlStep = m.step; tlR = m.r; tlRing = m.ring; tlChunk = m.chunk;
      tlFirst = stepDate(kind, center, -tlChunk); tlLast = stepDate(kind, center, tlChunk);
      tlSvg = document.createElementNS('http://www.w3.org/2000/svg', 'svg'); tlSvg.setAttribute('width', 88); box.appendChild(tlSvg); tlBuild(kind);
      const it = tlItems.find(i => i.period === fmt(center)); box.scrollTop = it ? Math.max(0, it.y - box.clientHeight / 2) : 0;
    }
    if (!$('.tly', box)) { const y = document.createElement('div'); y.className = 'tly'; y.innerHTML = '<b></b>'; box.insertBefore(y, box.firstChild); }
    tlYearSync(box);
    tlHome = false;
    const nearest = tlNearest = e => { const top = tlSvg.getBoundingClientRect().top; const y = e.clientY - top; let best = null; for (const i of tlItems) if (!best || Math.abs(i.y - y) < Math.abs(best.y - y)) best = i; return best; };
    box.onmousemove = e => { const it = nearest(e); if (!it) return; const pre = tlSvg.querySelector('.pre'); pre.setAttribute('cy', it.y); svgShow(pre, true); tip.textContent = it.label; tip.hidden = false; tip.style.left = e.clientX + 'px'; tip.style.top = e.clientY + 'px'; };
    box.onmouseleave = () => { tip.hidden = true; const pre = tlSvg.querySelector('.pre'); if (pre) svgShow(pre, false); };
    box.onclick = e => { const it = nearest(e); if (it) { tip.hidden = true; if (state.view === 'week') goWeek(it.date); else if (state.view === 'month') { state.month = it.date.slice(0, 7); load(); } else go(null, it.date); } };
    box.onscroll = () => { tlYearSync(box); if (!box._busy) { box._busy = true; requestAnimationFrame(() => { tlExtend(box); tlYearSync(box); box._busy = false; }); } };
    tlExtend(box);
  }
  // ---- week stream: endless in both directions, the week in focus drives outline, title and rail ----
  // No prev/next buttons: the week changes by scrolling alone. Focus = the week covering the middle
  // of the free viewport, which is also the one taking up most of it. It is tracked per frame, so
  // the title, the rail's ring, the heat panel and the URL follow the scroll without reloading.
  const WK_CHUNK = 8, WK_MAX = 80, WK_SLACK = 1200; // weeks per fetch, weeks kept in the DOM, px of slack before the next fetch
  let wkOff = null;
  const isoYear = d => { const t = new Date(d.getFullYear(), d.getMonth(), d.getDate()); t.setDate(t.getDate() + 3 - ((t.getDay() + 6) % 7)); return t.getFullYear(); }; // the Thursday's year
  const scrollerOf = el => { for (let p = el.parentElement; p; p = p.parentElement) { const o = getComputedStyle(p).overflowY; if ((o === 'auto' || o === 'scroll') && p.scrollHeight > p.clientHeight + 1) return p; } return document.scrollingElement; };
  const centreY = () => { const t = $('.toolbar', root); return ((t ? t.getBoundingClientRect().bottom : 0) + innerHeight) / 2; };
  function goWeek(date) { // a rail or heat click scrolls there when the week is loaded, and reloads around it when it is not
    const stream = $('.stream', root), mon = localIso(weekStart(parse(date))), b = stream && $(`.week[data-week="${mon}"]`, stream);
    if (!b) return go(null, date);
    const box = scrollerOf(stream), r = b.getBoundingClientRect();
    box.scrollTo({ top: box.scrollTop + r.top - (centreY() - r.height / 2), behavior: reducedMotion() ? 'auto' : 'smooth' });
  }
  function mountWeeks(stream) {
    if (wkOff) { wkOff(); wkOff = null; } // the listeners sit on .main, which survives the fragment swap
    if (!stream || state.view !== 'week') return;
    const box = scrollerOf(stream), target = box === document.scrollingElement ? window : box;
    let focus = null, tick = 0, busy = false;
    const blocks = () => $$('.week', stream);
    const pick = () => { const y = centreY(); let best = null, bestD = Infinity;
      for (const w of blocks()) { const r = w.getBoundingClientRect(); if (r.top <= y && r.bottom >= y) return w; const d = Math.min(Math.abs(r.top - y), Math.abs(r.bottom - y)); if (d < bestD) { bestD = d; best = w; } }
      return best; };
    function setFocus(w) {
      if (!w || w === focus) return;
      if (focus) focus.classList.remove('focus');
      focus = w; w.classList.add('focus');
      const d = parse(w.dataset.week);
      state.week = w.dataset.week; // the week on screen; the picked day stays
      const h1 = $('#title', root); if (h1) { h1.textContent = tr('js-week', { w: isoWeek(d), y: isoYear(d) }); document.title = h1.textContent + ' · ' + document.title.split(' · ').slice(1).join(' · '); }
      history.replaceState(state, '', url(false).pathname + url(false).search);
      tlSelect(); heatSync(d);
    }
    function heatSync(d) { // the panel names its month, so it must not keep showing the one we scrolled away from
      const heat = $('.heat', root); if (!heat) return;
      const y = d.getFullYear(), m = d.getMonth(), key = `${y}-${pad(m + 1)}`;
      if (heat.dataset.month !== key) {
        const cells = []; const c = weekStart(new Date(y, m, 1));
        for (let i = 0; ; i++, c.setDate(c.getDate() + 1)) { if (i && i % 7 === 0 && (c.getMonth() !== m || c.getFullYear() !== y)) break; cells.push(new Date(c)); } // same week rule as render.rs month_weeks
        const dayOf = x => $(`.dayblock[data-date="${x}"]`, stream);
        const miss = cells.find(x => !dayOf(fmt(x)));
        if (miss) { extend(fmt(miss) < $('.week', stream).dataset.week ? -1 : 1); return; } // a day of that month is not loaded: fetch it (extend redraws the panel then) rather than show a wrong count; tall weeks (a day's axis, render/timeline.rs) leave the stream's edge out of the scroll slack
        heat.dataset.month = key; const hm = $('.hm', heat); if (hm) hm.textContent = `${MON[m]} ${y}`;
        $('.grid', heat).innerHTML = Array.from({ length: cells.length / 7 }, (_, r) => { const w = cells.slice(r * 7, r * 7 + 7);
          return `<div class="hw" data-week="${fmt(w[0])}"><b>${isoWeek(w[0])}</b>` + w.map(x => { const n = Math.min(4, $$('li:not(.none, .hols), .dtl .blk', dayOf(fmt(x))).length); // a timed entry is a block on the day's axis
            return `<i class="${x.getMonth() !== m ? 'o' : ''}${fmt(x) === today ? ' t' : ''}" style="--n:${n}" data-date="${fmt(x)}" title="${esc(dm(x))}"></i>`; }).join('') + '</div>'; }).join('');
        wireItems(heat);
      }
      $$('.hw', heat).forEach(r => r.classList.toggle('focus', r.dataset.week === state.week)); }
    async function extend(dir) {
      if (busy) return; const bs = blocks(); if (!bs.length) return;
      const edge = dir > 0 ? bs[bs.length - 1] : bs[0];
      const from = localIso(stepDate('weeks', parse(edge.dataset.week), dir > 0 ? 1 : -WK_CHUNK));
      busy = true;
      try {
        const u = new URL('/api/weeks', location.origin); u.searchParams.set('start', from); u.searchParams.set('count', WK_CHUNK); if (state.cals) u.searchParams.set('cals', state.cals);
        const r = await practical.req(u, { headers: { Accept: 'text/html' }, as: 'text' }); if (!r.ok) return; // offline: the notice says so; the next scroll asks again
        const tmp = document.createElement('div'); tmp.innerHTML = r.data;
        const fresh = [...tmp.children].filter(w => !$(`.week[data-week="${w.dataset.week}"]`, stream));
        if (!fresh.length) return;
        // put a block that stays back where it was: measuring the displacement afterwards also absorbs
        // the browser's own scroll anchoring, which a scrollHeight delta would have added a second time
        const anchor = focus && focus.isConnected ? focus : bs[0], y0 = anchor.getBoundingClientRect().top;
        if (dir > 0) stream.append(...fresh); else stream.prepend(...fresh);
        onScreen = null;
        fresh.forEach(wireItems); markPicked();
        const over = blocks().length - WK_MAX;
        if (over > 0) (dir > 0 ? blocks().slice(0, over) : blocks().slice(-over)).forEach(b => b.remove());
        box.scrollTop += anchor.getBoundingClientRect().top - y0;
        if (focus) heatSync(parse(focus.dataset.week)); // the month it waited for may be complete now
      } catch (e) { console.error(e); } finally { busy = false; }
    }
    const onScroll = () => { if (tick) return; tick = requestAnimationFrame(() => { tick = 0;
      setFocus(pick()); const bs = blocks(); if (!bs.length) return;
      if (bs[0].getBoundingClientRect().top > -WK_SLACK) extend(-1);
      if (bs[bs.length - 1].getBoundingClientRect().bottom < innerHeight + WK_SLACK) extend(1); }); };
    target.addEventListener('scroll', onScroll, { passive: true }); addEventListener('resize', onScroll);
    wkOff = () => { target.removeEventListener('scroll', onScroll); removeEventListener('resize', onScroll); };
    const cal = $('.cal', root), first = (cal && $(`.week[data-week="${cal.dataset.focus}"]`, stream)) || blocks()[0];
    if (first) { const r = first.getBoundingClientRect(); box.scrollTop += r.top - (centreY() - r.height / 2); } // land with the week in focus centred
    markPicked(); setFocus(pick());
  }
  // ---- day ledger: endless in both directions. Picking a day in it must not move it — only a day
  // that arrives some other way (the today button, the orbit picker, the rail) is scrolled to the
  // middle. The node itself is carried across fragment swaps, so the loaded days survive a pick. ----
  const LED_CHUNK = 30, LED_MAX = 400, LED_SLACK = 600; // days per fetch, days kept, px of slack before the next fetch
  let ledNode = null, ledScroll = null, ledPin = false, ledOff = null;
  // a filter change (calendars, holidays) makes the carried ledger stale: the next swap takes the server's
  function dropCarried() { ledNode = null; ledScroll = null; onScreen = null; }
  function mountLedger(box) {
    if (ledOff) { ledOff(); ledOff = null; }
    if (!box || state.view !== 'day') { ledNode = null; ledPin = false; return; }
    const keep = ledNode && ledNode !== box && $(`.lrow[data-date="${state.date}"]`, ledNode); // a day outside the loaded days starts from the page's own ledger
    if (keep) { box.replaceWith(ledNode); if (ledScroll != null) ledNode.scrollTop = ledScroll; onScreen = null; } else ledNode = box;
    const led = ledNode, list = $('.lrows', led), head = $('.lhd', led), rows = () => $$('.lrow', led);
    $$('.lrow.sel', led).forEach(r => r.classList.remove('sel'));
    const sel = $(`.lrow[data-date="${state.date}"]`, led); if (sel) sel.classList.add('sel');
    if (sel && !(keep && ledPin)) led.scrollTop += sel.getBoundingClientRect().top - led.getBoundingClientRect().top - (led.clientHeight - sel.offsetHeight) / 2;
    ledPin = false;
    wireItems(led);
    const headSync = () => { if (!head) return; // the heading names the month with the most days in sight (row middle visible); a tie goes to the one covering more pixels
      const top = led.getBoundingClientRect().top + head.offsetHeight, bottom = Math.min(led.getBoundingClientRect().bottom, innerHeight), seen = new Map();
      for (const x of rows()) { const r = x.getBoundingClientRect(); if (r.bottom <= top) continue; if (r.top >= bottom) break;
        const m = x.dataset.date.slice(0, 7), s = seen.get(m) || { n: 0, px: 0 }, mid = (r.top + r.bottom) / 2; if (mid >= top && mid <= bottom) s.n++; s.px += Math.min(r.bottom, bottom) - Math.max(r.top, top); seen.set(m, s); }
      let best = null; for (const [m, s] of seen) if (!best || s.n > best[1].n || (s.n === best[1].n && s.px > best[1].px)) best = [m, s]; if (!best) return;
      const d = parse(best[0] + '-01'); head.textContent = `${MON[d.getMonth()]} ${d.getFullYear()}`; };
    headSync();
    if (led.scrollHeight <= led.clientHeight + 1) return; // narrow layout: the page scrolls, not the ledger, and an endless list would never stop growing
    let busy = false, tick = 0;
    async function extend(dir) {
      if (busy) return; const rs = rows(); if (!rs.length) return;
      const d0 = parse((dir > 0 ? rs[rs.length - 1] : rs[0]).dataset.date); d0.setDate(d0.getDate() + (dir > 0 ? 1 : -LED_CHUNK));
      busy = true;
      try {
        const u = new URL('/api/days', location.origin); u.searchParams.set('start', localIso(d0)); u.searchParams.set('count', LED_CHUNK); if (state.cals) u.searchParams.set('cals', state.cals);
        const r = await practical.req(u, { headers: { Accept: 'text/html' }, as: 'text' }); if (!r.ok) return;
        const tmp = document.createElement('div'); tmp.innerHTML = r.data;
        const fresh = [...tmp.children].filter(x => !$(`.lrow[data-date="${x.dataset.date}"]`, led));
        if (!fresh.length) return;
        const top = led.getBoundingClientRect().top, anchor = rows().find(x => x.getBoundingClientRect().bottom > top) || rs[0], y0 = anchor.getBoundingClientRect().top; // a visible row is never the one that gets trimmed
        if (dir > 0) list.append(...fresh); else list.prepend(...fresh);
        onScreen = null;
        wireItems(list); // the fetched nodes ARE the rows: wiring each one would search inside it and find nothing, and the untouched <a href> would reload the page
        const over = rows().length - LED_MAX;
        if (over > 0) { (dir > 0 ? rows().slice(0, over) : rows().slice(-over)).forEach(x => x.remove()); ledgerStop(); }
        led.scrollTop += anchor.getBoundingClientRect().top - y0;
      } catch (e) { console.error(e); } finally { busy = false; }
    }
    const onScroll = () => { if (tick) return; tick = requestAnimationFrame(() => { tick = 0; headSync();
      const rs = rows(); if (!rs.length) return; const r = led.getBoundingClientRect();
      if (rs[0].getBoundingClientRect().bottom > r.top - LED_SLACK) extend(-1);
      if (rs[rs.length - 1].getBoundingClientRect().top < r.bottom + LED_SLACK) extend(1); }); };
    led.addEventListener('scroll', onScroll, { passive: true });
    ledOff = () => led.removeEventListener('scroll', onScroll);
    onScroll();
  }
  /* the endless day ledger is ONE Tab stop (the picked day, else today, else its top row), ↑/↓ move along it, Enter
     opens the day: Tab through every row never reached the day's entries (the ledger grows while it scrolls) */
  function ledgerStop() { const rows = $$('.ledger .lrow', root); if (!rows.length || rows.some(r => r.tabIndex === 0)) return; (rows.find(r => r.classList.contains('sel')) || rows.find(r => r.classList.contains('today')) || rows[0]).tabIndex = 0; }
  // Enter/Space on an entry (a Tab stop, wireItems) acts as its click; one listener instead of one per entry (the week stream holds hundreds)
  root.addEventListener('keydown', e => { if ((e.key === 'Enter' || e.key === ' ') && e.target.dataset && e.target.dataset.key && e.target.tabIndex === 0) { e.preventDefault(); e.target.click(); } });
  root.addEventListener('keydown', e => { const r = e.target.closest && e.target.closest('.ledger .lrow'); if (!r || (e.key !== 'ArrowDown' && e.key !== 'ArrowUp')) return; const n = e.key === 'ArrowDown' ? r.nextElementSibling : r.previousElementSibling; if (!n || !n.matches('.lrow')) return; e.preventDefault(); r.tabIndex = -1; n.tabIndex = 0; n.focus(); });
  /* how many singles each month tile shows (month.rs renders all, its "+N" is a guess from a fixed count): as many as
     its height holds; when not all fit, as many as leave room below them for the smaller "+N" line, which may reach into
     the bottom padding (so "+1" when only the last one is missing). All tiles go back to bars only
     first (the grid rows then have their own height, not the one the chips gave them), then every tile is measured,
     then written: two layouts per call, not one per tile. The phone grid (dots, no chips) keeps the guess. */
  const SINGLES = ':scope > .ev:not(.span):not(.spacer)', BARS = ':scope > .ev.span, :scope > .ev.spacer'; // a tile's chips and its bar lanes
  function dayFit(scope) {
    const grid = $('.v-month > .month', scope); if (!grid) return;
    const tiles = $$(':scope > .day', grid).filter(d => !d.classList.contains('open')), all = tiles.map(d => $$(SINGLES, d));
    // unrounded heights (offsetHeight's 19 for an 18.9 px chip lost a chip at some heights); the "+N" line from grid.css,
    // not from a "+N" on the page (there may be none yet)
    const sample = $(':scope > .day > .ev:not(.xt)', grid), h = sample ? sample.getBoundingClientRect().height : 0; if (!h) return;
    const mh = parseFloat(getComputedStyle(grid).getPropertyValue('--dmore-h')) || h;
    tiles.forEach((d, i) => { all[i].forEach(x => x.classList.add('xt')); const b = $('.dmore', d); if (b) b.hidden = true; });
    const cs = getComputedStyle(tiles[0] || grid), gap = parseFloat(cs.rowGap) || 0, pb = parseFloat(cs.paddingBottom) || 0, step = h + gap;
    const keep = tiles.map((d, i) => { if (!all[i].length) return -1; const bars = $$(BARS, d);
      const top = (bars.length ? bars[bars.length - 1] : d.firstElementChild).getBoundingClientRect().bottom + gap, bottom = d.getBoundingClientRect().bottom, c = all[i].length;
      if (Math.floor((bottom - pb - top + gap) / step) >= c) return c;
      return Math.max(0, Math.floor((bottom - 2 - top - mh) / step)); }); // as many chips as leave room for the "+N" below them (it may use the padding)
    tiles.forEach((d, i) => { const k = keep[i], c = all[i].length; if (k < 0) return; all[i].forEach((x, j) => x.classList.toggle('xt', j >= k));
      let b = $('.dmore', d); if (k === c) { if (b) b.remove(); return; }
      if (!b) { b = document.createElement('button'); b.className = 'dmore'; b.type = 'button'; b.setAttribute('aria-expanded', 'false'); d.append(b); }
      b.hidden = false; b.textContent = `+${c - k} ${grid.dataset.plus}`; });
  }
  // the phone grid's dots (month.rs, one per event): those past the tile's rows go, a "+x" counts them; measured first, then written
  function dotFit(scope) {
    const boxes = $$('.v-month > .month > .day > .dots', scope); boxes.forEach(b => $$('.xt', b).forEach(i => i.classList.remove('xt')));
    const over = boxes.map(b => { const end = b.offsetTop + b.clientHeight; return b.clientHeight ? [...b.children].filter(i => i.offsetTop + i.offsetHeight > end) : []; });
    boxes.forEach((b, k) => { over[k].forEach(i => i.classList.add('xt')); const d = b.parentNode; let x = $(':scope > .dplus', d);
      if (!over[k].length) { if (x) x.remove(); return; }
      if (!x) { x = document.createElement('span'); x.className = 'dplus'; x.setAttribute('aria-hidden', 'true'); d.append(x); } x.textContent = '+' + over[k].length; });
  }
  let fitQ = 0; addEventListener('resize', () => { if (!fitQ) fitQ = requestAnimationFrame(() => { fitQ = 0; $$('.day.open', root).forEach(dayClose); dayFit(root); dotFit(root); }); }); // an open tile (focus keeps it) would keep its old size
  /* a month tile with more singles than fit (the "+N" .dmore, month.rs) unfolds over its neighbours while hovered, focused
     inside or after a click on the "+N": downwards while the grid and the window have room, else upwards too; then the
     earliest singles move above the multi-day bars (flex order) by whole rows, so each bar keeps its place in its band
     across the week. Negative margins keep the grid row as it was; too many for the whole grid: the tile scrolls. */
  // the "+N" (Enter, a touch: no hover) folds and unfolds; the phone grid (dots, no chips) has none (dotFit's "+x" instead)
  root.addEventListener('click', e => { const b = e.target.closest && e.target.closest('.v-month .dmore'); if (!b) return; const d = b.closest('.day');
    if (d.classList.contains('open')) dayClose(d); else if (shows(d)) dayOpen(d); });
  const shows = d => { const x = $(':scope > .ev:not(.xt)', d); return !!x && x.getClientRects().length > 0; };
  function dayOpen(el) {
    if (!el || el.classList.contains('open') || !shows(el)) return;
    // h0 unrounded: offsetHeight's whole pixels grew a 133.5 px row (and so the whole grid)
    const h0 = el.getBoundingClientRect().height; el.style.height = h0 + 'px'; el.classList.add('open'); $('.dmore', el).setAttribute('aria-expanded', 'true');
    const r = el.getBoundingClientRect(), pb = parseFloat(getComputedStyle(el).paddingBottom) || 0;
    const singles = $$(SINGLES, el), bars = $$(BARS, el);
    const last = singles[singles.length - 1], H = last ? last.getBoundingClientRect().bottom - r.top + pb : h0;
    const days = $$(':scope > .day', el.parentNode), lo = Math.min(days[days.length - 1].getBoundingClientRect().bottom, innerHeight - 8), hi = Math.max(days[0].getBoundingClientRect().top, 8);
    const below = lo - r.top, room = Math.max(0, r.top - hi);
    let up = 0;
    if (H > below) {
      if (bars.length) { const step = singles.length > 1 ? singles[1].getBoundingClientRect().top - singles[0].getBoundingClientRect().top : singles[0].getBoundingClientRect().height + (parseFloat(getComputedStyle(el).rowGap) || 0);
        const k = Math.min(singles.length, Math.ceil((H - below) / step), Math.floor(room / step)); up = k * step;
        singles.forEach((x, i) => x.style.order = i < k ? 1 : 3); bars.forEach(x => x.style.order = 2); $('.dmore', el).style.order = 4; }
      else up = Math.min(H - below, room);
    }
    const h = Math.max(Math.min(H, below + up), h0 + up); if (h < H) el.style.overflowY = 'auto'; // whole rows up can be more than needed: never end above the cell
    el.style.height = h + 'px'; el.style.marginTop = -up + 'px'; el.style.marginBottom = -(h - up - h0) + 'px';
  }
  function dayClose(el) {
    el.classList.remove('open'); $('.dmore', el).setAttribute('aria-expanded', 'false'); el.scrollTop = 0;
    for (const p of ['height', 'marginTop', 'marginBottom', 'overflowY']) el.style[p] = '';
    $$(':scope > *', el).forEach(x => x.style.order = '');
  }
  const unfoldable = t => { const d = t && t.closest && t.closest('.v-month .day'); return d && $('.dmore', d) ? d : null; };
  /* a month chip opens its event from its text only: the empty rest of its row (it looks like the tile) picks the day,
     so a day full of events is still easy to pick. A bar is filled and keeps its whole length; a keyboard "click"
     (detail 0) has no position. A chip that is no longer drawn was judged while it was: the click on an unfolded
     tile's hidden event folds the tile first (below), then reaches the chip */
  const offText = (el, e) => { if (!e.detail || !el.getClientRects().length || !el.matches('.v-month .day > .ev:not(.span)')) return false; const r = document.createRange(); r.selectNodeContents(el); return e.clientX > r.getBoundingClientRect().right + 2; };
  // a click on an event folds the tile and keeps it folded until the mouse moves over it again: the editor hands the
  // focus back to the event on closing, and that focus alone would unfold it at once (data-quiet). The keyboard (Enter,
  // detail 0) stays in the tile: from a chip that only unfolding shows, the focus goes to the "+N" first, so the editor
  // hands it back there (the chip is hidden again by then) and the tile unfolds where the user was
  root.addEventListener('click', e => { const d = e.target.closest && e.target.closest('.v-month .day'), k = d && e.target.closest('[data-key]'); if (!k || offText(k, e)) return;
    if (!e.detail) { if (k.classList.contains('xt')) $('.dmore', d).focus(); return; }
    d.dataset.quiet = '1'; if (d.classList.contains('open')) dayClose(d); }, true);
  root.addEventListener('pointerover', e => { if (e.pointerType !== 'mouse' || (drag && drag.on)) return; const d = unfoldable(e.target); if (d) { delete d.dataset.quiet; dayOpen(d); } });
  root.addEventListener('pointerout', e => { const d = e.pointerType === 'mouse' && e.target.closest('.day.open'); if (d && !d.contains(e.relatedTarget) && !d.contains(document.activeElement)) dayClose(d); });
  root.addEventListener('focusin', e => { const d = unfoldable(e.target); if (d && !d.dataset.quiet) dayOpen(d); });
  root.addEventListener('focusout', e => { const d = e.target.closest('.day.open'); if (d && !d.contains(e.relatedTarget) && !d.matches(':hover')) dayClose(d); });
  document.addEventListener('pointerdown', e => $$('.day.open', root).forEach(d => { if (!d.contains(e.target)) dayClose(d); }));
  function wireItems(scope) { // everything a fetched week block or a rebuilt heat grid brings along; assignments only, so a second call is harmless
    $$('.heat i[data-date], .we[data-date]', scope).forEach(el => el.onclick = () => state.view === 'week' ? goWeek(el.dataset.date) : go('day', el.dataset.date));
    $$('.planner .c[data-date]', scope).forEach(el => el.onclick = () => { if (el.dataset.date !== state.date) pickDay(el.dataset.date); yearPop.tap(el); }); // the year planner picks the day; the view stays
    $$('.lrow[data-date]', scope).forEach(el => { el.onclick = e => { if (e.target.classList.contains('add')) return; e.preventDefault(); if (touch() && el.dataset.date === state.date) { edOpen(null, el.dataset.date); return; } ledPin = true; go('day', el.dataset.date); }; el.tabIndex = -1; const a = $('.add', el); if (a) a.tabIndex = -1; }); // picking in the ledger leaves it exactly where it is
    ledgerStop();
    dayFit(scope); dotFit(scope); practical.timelines.mount(scope);
    $$('.v-month > .month > .day[data-date], .dayblock[data-date]', scope).forEach(el => el.onclick = e => { if (e.defaultPrevented || e.target.closest('a, button, .ev')) return; if (el.dataset.date !== state.date) pickDay(el.dataset.date); else if (touch()) edOpen(null, el.dataset.date); }); // the date label picks too, it no longer opens the day view
    markPicked();
    $$('[data-key]', scope).forEach(el => {
      el.onclick = e => { e.stopPropagation(); if (offText(el, e)) { const d = el.closest('.day'); if (d.dataset.date !== state.date) pickDay(d.dataset.date); return; } edOpen(el.dataset.key, (el.closest('[data-date]') || el).dataset.date, el.dataset.at ? `${startOf(el)}T${el.dataset.at}` : null); }; // a week entry on its start day: the day block's date
      el.tabIndex = 0; if (el.tagName !== 'ARTICLE') el.setAttribute('role', 'button'); // the keyboard opens it too: Enter/Space below (an article holds links: no button role)
    });
    // the day document's details sit inside the clickable entry, so each of them stops the click
    $$('.doc [data-copytext]', scope).forEach(b => b.onclick = e => { e.stopPropagation(); e.preventDefault(); // not data-copy: that one takes a selector (top of this file)
      practical.copy(b.dataset.copytext).then(ok => { if (!ok) return; b.classList.add('ok'); b.title = T.copied; setTimeout(() => b.classList.remove('ok'), 1200); }); });
    $$('.doc [data-map]', scope).forEach(b => b.onclick = e => { e.stopPropagation(); e.preventDefault(); const q = encodeURIComponent(b.dataset.q);
      window.open(b.dataset.map === 'osm' ? 'https://www.openstreetmap.org/search?query=' + q : 'https://www.google.com/maps/search/?api=1&query=' + q, '_blank', 'noopener'); });
    $$('.doc a.lk', scope).forEach(a => a.onclick = e => e.stopPropagation());
    $$('.doc .note a', scope).forEach(a => { a.target = '_blank'; a.rel = 'noopener'; a.onclick = e => e.stopPropagation(); }); // a formatted note's links open, not the entry
    $$('.newrow', scope).forEach(b => b.onclick = () => edOpen(null, b.closest('[data-date]').dataset.date));
    $$('.add', scope).forEach(b => b.onclick = e => { e.stopPropagation(); e.preventDefault(); const d = b.closest('[data-date]'); edOpen(null, d ? d.dataset.date : state.date); });
  }
  function wire() {
    $$('[data-nav]', root).forEach(b => { b.onclick = () => { if (b.dataset.nav === 'today') { tlHome = true; go(null, today); } else shift(b.dataset.nav === 'next' ? 1 : -1); };
      practical.intent(b, () => fetches(b.dataset.nav === 'today' ? gone(null, today) : shifted(b.dataset.nav === 'next' ? 1 : -1))); });
    $$('.toolbar [data-view]', root).forEach(b => { b.onclick = e => { e.preventDefault(); go(b.dataset.view, null); }; practical.intent(b, () => fetches(gone(b.dataset.view, null))); });
    const more = $('.more', root); if (more) { $('[data-more]', more).onclick = e => { e.stopPropagation(); more.classList.toggle('open'); }; }
    mountTimeline($('.tl', root));
    const pager = state.view === 'month' ? $('.month', root) : state.view === 'planner' ? $('.planner', root) : null;
    if (pager) { pager.addEventListener('wheel', state.view === 'month' ? monthWheel : yearWheel, { passive: false });
      // the wheel turns to a neighbour page: the pointer over the grid is the intent (also right after a turn, unmoved)
      practical.intent(pager, () => [...fetches(shifted(1)), ...fetches(shifted(-1))], true); }
    wireItems(root); mountWeeks($('.stream', root)); mountLedger($('.ledger', root)); dragAgain();
    const title = $('#title', root); if (title) { title.onclick = openPicker; practical.keyClick(title); title.setAttribute('aria-haspopup', 'dialog'); } // Enter/Space open the picker too
  }
  document.addEventListener('click', e => { if (!e.target.closest('.more')) $$('.more.open').forEach(m => m.classList.remove('open')); });
  /* ---- drag and drop: an entry of the month grid or the week stream moves to another day, its times kept. The day it is
     held by goes where the pointer is, the rest of a multi-day entry with it (every day it will cover is marked). Near the
     top or bottom edge the week stream scrolls and the month turns (after a pause, again while the pointer stays); resting
     on the rail jumps to its week or month. On the drop a question names both days; for a series it asks for this
     occurrence or all of them (`POST /api/events/…/move`, events::move_event). Mouse and pen only: a finger scrolls. ---- */
  const DRAG_MIN = 5, EDGE = 44, EDGE_M = 24, TURN_MS = 600, TURN_AGAIN = 1000, RAIL_MS = 450, CELLS = '.v-month > .month > .day[data-date], .v-week .dayblock[data-date]';
  let drag = null; // { el, key, at, start, last, grab, x, y, on, ghost, to, ... }
  const plusDays = (iso, n) => { const d = parse(iso); d.setDate(d.getDate() + n); return ymd(d); };
  const daysFrom = (a, b) => Math.round((parse(b) - parse(a)) / 864e5);
  // a day or a stretch of days, with the year when the move crosses into another one (`y`)
  const span = (a, b, y) => { const o = { day: 'numeric', month: 'short', ...(y && { year: 'numeric' }) }; return a === b ? dfmt(parse(a), { weekday: 'short', ...o }) : `${dfmt(parse(a), o)} – ${dfmt(parse(b), o)}`; };
  const startOf = el => el.dataset.date || el.closest('[data-date]').dataset.date; // a week entry on its start day: the day block's date
  function dragMark() { // the days the entry would cover, and the entry's own chips dimmed (again after a page swap)
    $$('.drop-on, .drop-from', root).forEach(x => x.classList.remove('drop-on', 'drop-from')); if (!drag || !drag.on) return;
    $$(`[data-key="${CSS.escape(drag.key)}"]`, root).forEach(x => { if (x.closest(CELLS) && startOf(x) === drag.start) x.classList.add('drop-from'); });
    if (!drag.to) return; const a = plusDays(drag.start, drag.to), b = plusDays(drag.last, drag.to);
    $$(CELLS, root).forEach(c => { if (c.dataset.date >= a && c.dataset.date <= b) c.classList.add('drop-on'); });
  }
  const dragAgain = () => { if (drag && drag.on && !drag.dead) { drag.to = undefined; dragOver(true); } }; // new days under a resting pointer (a swap, the end of a page turn)
  function dragOver(still) { // what lies under the pointer: a day, an edge, the rail (`still`: the page moved, not the pointer)
    const d = drag, x = d.x, y = d.y;
    d.ghost.style.transform = `translate(${x + 12}px, ${y + 10}px)`;
    const t = document.elementFromPoint(x, y), cell = t && t.closest(CELLS), to = cell && root.contains(cell) ? daysFrom(d.grab, cell.dataset.date) : null;
    if (to !== d.to) { d.to = to; dragMark(); $('small', d.ghost).textContent = to ? '→ ' + span(plusDays(d.start, to), plusDays(d.last, to)) : ''; }
    // the rail: resting on a week or month jumps there; a rail its own jump scrolled under the resting pointer is no new rest
    const rail = t && t.closest('.tl'), it = rail && tlNearest ? tlNearest({ clientY: y }) : null;
    if (!still && (it && it.period) !== d.railAt) { clearTimeout(d.railT); d.railAt = it && it.period; if (it && it.period) d.railT = setTimeout(() => railJump(it.period), RAIL_MS); }
    // the edges: above the view's top (its toolbar) or below its bottom, and EDGE px inside them
    const grid = state.view === 'month' && $('.v-month > .month', root), bar = $('.toolbar', root);
    // (the month's lower band lies below its grid where the window leaves room, not on its last row of days)
    const band = grid ? EDGE_M : EDGE, gb = grid ? grid.getBoundingClientRect().bottom : innerHeight, top = (bar ? bar.getBoundingClientRect().bottom : 0) + band, bottom = Math.min(gb + band, innerHeight) - band;
    const edge = rail ? 0 : y < top ? -1 : y > bottom ? 1 : 0;
    if (edge !== d.edge) { d.edge = edge; clearTimeout(d.turnT); root.style.setProperty('--edge-t', `${top - band}px`); root.style.setProperty('--edge-b', `${Math.max(0, innerHeight - gb)}px`);
      if (edge) root.dataset.dragEdge = edge < 0 ? 'top' : 'bottom'; else delete root.dataset.dragEdge; // the edge glows (grid.css)
      if (edge && state.view === 'month') { const turn = () => { if (drag !== d || d.edge !== edge) return; shift(edge); d.turnT = setTimeout(turn, TURN_AGAIN); }; d.turnT = setTimeout(turn, TURN_MS); }
      if (edge && state.view === 'week' && !d.roll) roll(d); }
  }
  function roll(d) { // the week stream scrolls while the pointer is at an edge, the faster the closer to it
    const stream = $('.stream', root); if (drag !== d || !d.edge || !stream) { d.roll = 0; return; }
    const bar = $('.toolbar', root), top = (bar ? bar.getBoundingClientRect().bottom : 0) + EDGE, depth = d.edge < 0 ? top - d.y : d.y - (innerHeight - EDGE);
    scrollerOf(stream).scrollBy(0, d.edge * Math.max(2, Math.min(24, depth / 2)));
    d.roll = requestAnimationFrame(() => { if (drag === d) { dragOver(true); roll(d); } });
  }
  function railJump(period) { // the week or month of a rail item, as its click goes there, but the picked day stays
    if (!drag) return;
    if (state.view === 'month') { state.month = period.slice(0, 7); load(); return; }
    const stream = $('.stream', root), b = stream && $(`.week[data-week="${period}"]`, stream);
    if (b) { const box = scrollerOf(stream); box.scrollTop += b.getBoundingClientRect().top - (centreY() - b.getBoundingClientRect().height / 2); dragOver(true); }
    else { state.week = period; load(false); }
  }
  function dragOff(d) { // the drag's marks, timers and ghost gone; the drag itself ends on the button's release
    clearTimeout(d.turnT); clearTimeout(d.railT); cancelAnimationFrame(d.roll); d.roll = 0; if (d.ghost) d.ghost.remove();
    delete root.dataset.dragEdge; document.body.classList.remove('ev-drag'); $$('.drop-on, .drop-from', root).forEach(x => x.classList.remove('drop-on', 'drop-from'));
  }
  function dragEnd() {
    const d = drag; drag = null; if (!d || !d.on) return null;
    dragOff(d);
    const eat = e => { e.stopPropagation(); e.preventDefault(); }; // the click this release makes is not one on the entry or its day
    addEventListener('click', eat, true); setTimeout(() => removeEventListener('click', eat, true));
    return d.dead ? null : d;
  }
  const dragDrop = () => { const d = drag; drag = null; if (d && d.on) dragOff(d); }; // the release never came (a context menu, another window): nothing moves
  root.addEventListener('pointerdown', e => {
    if (e.button !== 0 || e.ctrlKey || e.pointerType === 'touch' || drag) return; // Ctrl+click: macOS's context menu takes the release
    const el = e.target.closest && e.target.closest('.ev[data-key]'), cell = el && el.closest(CELLS); if (!cell) return;
    // a read-only calendar's entry does not move: their principal/calendar list comes with each view swapped in (its toolbar's data-ro, routes::calendar read_only_cals)
    if (($('.toolbar', root)?.dataset.ro || '').split(',').includes(el.dataset.key.split('/').slice(0, 2).join('/'))) return;
    const start = startOf(el);
    // data-at is the occurrence's start time on its start day (month.rs drag_attrs); the colour (inline, no style recalc) is read
    // now: a live reload may swap the chip before the drag starts; only this pointer drives the drag (a hovering pen does not)
    drag = { el, id: e.pointerId, key: el.dataset.key, at: el.dataset.at ? `${start}T${el.dataset.at}` : null, start, last: el.dataset.last || start, grab: cell.dataset.date, c: el.style.getPropertyValue('--c'), x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, on: false, to: null, edge: 0 };
  });
  addEventListener('pointermove', e => {
    const d = drag; if (!d || e.pointerId !== d.id) return; if (!(e.buttons & 1)) return dragDrop(); if (d.dead) return; d.x = e.clientX; d.y = e.clientY;
    if (!d.on) { if (Math.hypot(d.x - d.x0, d.y - d.y0) < DRAG_MIN) return;
      d.on = true; $$('.day.open', root).forEach(dayClose); getSelection().removeAllRanges(); document.body.classList.add('ev-drag');
      // the press focused the chip, and the question hands the focus back: that would unfold its tile or scroll the stream back to it
      if (d.el.contains(document.activeElement)) document.activeElement.blur();
      const c = d.c, g = d.ghost = document.createElement('div'); g.className = 'ev-ghost'; g.style.setProperty('--c', c); root.style.setProperty('--dc', c);
      g.innerHTML = '<b></b><small></small>'; g.firstChild.textContent = d.el.title || d.el.textContent; document.body.append(g); }
    dragOver();
  });
  addEventListener('pointerup', async e => {
    if (!drag || e.pointerId !== drag.id) return;
    const d = dragEnd(); if (!d || !d.to) return;
    const s2 = plusDays(d.start, d.to), l2 = plusDays(d.last, d.to), y = s2.slice(0, 4) !== d.start.slice(0, 4) || l2.slice(0, 4) !== d.last.slice(0, 4);
    const title = d.el.title || d.el.textContent.trim(), a = span(d.start, d.last, y), b = span(s2, l2, y);
    const scope = d.at ? await askChoice(tr('js-cal-move-series', { t: title, a, b }), [['all', tr('js-cal-move-all')], ['one', tr('js-cal-move-one')]], tr('js-cal-move-no')) // the whole series is the default, as in the editor
      : (await askYesNo(tr('js-cal-move-ask', { t: title, a, b }), tr('js-cal-move-yes'), tr('js-cal-move-no'))) && 'all';
    if (!scope) return;
    const r = await practical.send(`/api/events/${d.key}/move`, 'POST', { days: d.to, at: scope === 'one' ? d.at : null });
    practical.tell(r); if (r.ok || r.kind === 'conflict') load(false); // a conflict: the occurrence changed elsewhere, show it as it is now
  });
  addEventListener('pointercancel', e => { if (drag && e.pointerId === drag.id) dragEnd(); }); addEventListener('blur', dragDrop);
  addEventListener('keydown', e => { const d = drag; if (e.key === 'Escape' && d && d.on && !d.dead) { e.preventDefault(); e.stopPropagation(); d.dead = true; d.to = null; dragOff(d); } }, true); // Escape drops nothing
  document.addEventListener('selectstart', e => { if (drag || sweep) e.preventDefault(); });
  document.addEventListener('rustical:change', () => { clearTimeout(load._t); load._t = setTimeout(() => load(false), 800); });
  /* an entry's data for the editor, on the intent to open it: started before the click, the answer is processed before the
     click instead of after the next frame (Chromium defers network tasks after an input until a frame is drawn: a ~9 vs
     ~23 ms bimodal editor open, 2026-10-07 trace, gone with --disable-features=DeferRendererTasksAfterInput) */
  // a series occurrence (data-at) opens on that date: its own answer is asked for too (editor/fill.js openEditor)
  practical.intentIn(root, '[data-key]', el => { const u = '/api/events/' + el.dataset.key; return el.dataset.at ? [u, u + '?at=' + encodeURIComponent(`${startOf(el)}T${el.dataset.at}`)] : [u]; }, 'application/json');
  $('#fab').onclick = () => edOpen(null, state.date);
  /* ---- new events from the grid: wherever the + button creates one, a double click on a free spot of a day does too, and
     a press on a free spot swept across several days creates an all-day event over them (from the first to the last day
     marked, either direction). Free = not an entry, a link or a button (a ledger row is a link, but a free one). The
     double click is judged where the pointer is at its end: a first click that picked a month day redrew the grid. Mouse
     and pen only, as the drag of an entry: a finger scrolls. The day view's document has its free spots between and below
     the texts; its axis takes a time of its own (js/timelines.js). ---- */
  const NEW_CELLS = '.v-month > .month > .day[data-date], .v-week .dayblock[data-date], .planner .c[data-date], .lrow[data-date]';
  const newCell = t => { const c = t && t.closest && t.closest(NEW_CELLS); return c && root.contains(c) && !t.closest('[data-key], button, input, select, textarea, a:not(.lrow), .dmore') ? c : null; };
  let sweep = null; // { id, a, b, x0, y0, on }
  const sweepMark = () => { $$('.new-on', root).forEach(x => x.classList.remove('new-on')); if (!sweep || !sweep.on) return;
    const [a, b] = sweep.a <= sweep.b ? [sweep.a, sweep.b] : [sweep.b, sweep.a]; $$(NEW_CELLS, root).forEach(c => { if (c.dataset.date >= a && c.dataset.date <= b) c.classList.add('new-on'); }); };
  const sweepEnd = () => { const s = sweep; sweep = null; document.body.classList.remove('new-drag'); $$('.new-on', root).forEach(x => x.classList.remove('new-on')); return s; };
  root.addEventListener('dblclick', e => { if (touch()) return; const t = document.elementFromPoint(e.clientX, e.clientY), c = newCell(t) || (t && t.matches('.doc, .doc .hols, .doc .dbody, .doc .mbox') && t.closest('.doc[data-date]')); if (!c) return; e.preventDefault(); getSelection().removeAllRanges(); edOpen(null, c.dataset.date); });
  root.addEventListener('pointerdown', e => {
    if (e.button !== 0 || e.ctrlKey || e.pointerType === 'touch' || drag || sweep) return;
    const c = newCell(e.target); if (c) sweep = { id: e.pointerId, a: c.dataset.date, b: c.dataset.date, x0: e.clientX, y0: e.clientY, on: false };
  });
  addEventListener('pointermove', e => {
    const s = sweep; if (!s || e.pointerId !== s.id) return; if (!(e.buttons & 1)) { sweepEnd(); return; }
    if (!s.on) { if (Math.hypot(e.clientX - s.x0, e.clientY - s.y0) < DRAG_MIN) return; s.on = true; document.body.classList.add('new-drag'); getSelection().removeAllRanges(); $$('.day.open', root).forEach(dayClose); }
    const t = document.elementFromPoint(e.clientX, e.clientY), c = t && t.closest(NEW_CELLS);
    if (c && root.contains(c) && c.dataset.date !== s.b) { s.b = c.dataset.date; sweepMark(); } else if (!root.querySelector('.new-on')) sweepMark();
  });
  addEventListener('pointerup', e => {
    if (!sweep || e.pointerId !== sweep.id) return; const s = sweepEnd(); if (!s.on) return;
    const eat = ev => { ev.stopPropagation(); ev.preventDefault(); }; addEventListener('click', eat, true); setTimeout(() => removeEventListener('click', eat, true)); // the release is no click on the day
    const [a, b] = s.a <= s.b ? [s.a, s.b] : [s.b, s.a]; edOpen(null, a === b ? a : { from: a, to: b });
  });
  addEventListener('pointercancel', e => { if (sweep && e.pointerId === sweep.id) sweepEnd(); }); addEventListener('blur', () => { if (sweep) sweepEnd(); });
  addEventListener('keydown', e => { if (e.key === 'Escape' && sweep && sweep.on) { e.preventDefault(); e.stopPropagation(); sweepEnd(); } }, true);

  // ---- orbit picker ----
  const pk = $('#picker');
  let pkYear = +pk.dataset.year, pkMonth = +pk.dataset.month, pkBase = +pk.dataset.year, pkFocus = null; // pkFocus: the day the keyboard is on (the grid's one Tab stop)
  pk.setAttribute('role', 'dialog'); pk.setAttribute('aria-modal', 'true'); pk.setAttribute('aria-labelledby', 'pk-title');
  const yn = $$('.ynode', pk);
  function py() { yn.forEach((g, i) => { const y = pkBase + (8 - i); g.dataset.year = y; g.querySelector('text').textContent = y; g.classList.toggle('cur', y === pkYear); }); }
  function pm() { $$('.mnode', pk).forEach(g => g.classList.toggle('cur', +g.dataset.month === pkMonth)); $('#pk-title').textContent = MON[pkMonth - 1] + ' ' + pkYear; grid(); }
  function grid() {
    const g = $('#pk-grid'); let h = DOW.map(d => `<div class="dow">${d}</div>`).join('');
    const first = new Date(pkYear, pkMonth - 1, 1); const start = new Date(first); start.setDate(1 - ((first.getDay() + 6) % 7));
    const stop = pkFocus && pkFocus.slice(0, 7) === `${pkYear}-${pad(pkMonth)}` ? pkFocus : `${pkYear}-${pad(pkMonth)}-01`;
    for (let i = 0; i < 42; i++) { const d = new Date(start); d.setDate(start.getDate() + i); if (i >= 35 && d.getMonth() !== pkMonth - 1) break; const s = `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`; h += `<div class="day${d.getMonth() !== pkMonth - 1 ? ' other' : ''}${s === today ? ' today' : ''}" data-date="${s}" role="button" tabindex="${s === stop ? 0 : -1}" aria-label="${esc(dfmt(d, { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }))}"><span class="n">${d.getDate()}</span></div>`; }
    g.innerHTML = h;
    $$('.day', g).forEach(d => d.onclick = () => { pk.hidden = true; go(state.view === 'week' || state.view === 'day' ? state.view : (['planner','weekends','vacation','countdown','numbers'].includes(state.view) ? state.view : 'month'), d.dataset.date); });
  }
  async function density() { try { const r = await practical.req(`/api/density?year=${pkYear}${state.cals ? '&cals=' + encodeURIComponent(state.cals) : ''}`); if (!r.ok) return; const d = r.data; const mx = Math.max(1, ...d); $$('.mnode', pk).forEach(g => { const m = +g.dataset.month; if (!g.classList.contains('cur')) g.querySelector('circle').setAttribute('r', 14 + 10 * d[m - 1] / mx); }); } catch (_) {} }
  function openPicker() { const d = parse(state.date); pkYear = d.getFullYear(); pkMonth = d.getMonth() + 1; pkBase = pkYear; pkFocus = state.date; py(); pm(); density(); pk.hidden = false; $('#pk-grid [tabindex="0"]').focus({ preventScroll: true }); }
  const pkClose = () => { pk.hidden = true; const t = $('#title', root); if (t) t.focus({ preventScroll: true }); }; // the focus back on the title that opened it
  /* the keyboard: ←/→ a day, ↑/↓ a week, PageUp/PageDown a month (with Shift a year), Enter/Space picks, Escape closes;
     a day of another month turns the grid to it, as the orbit's month and year nodes do */
  pk.addEventListener('keydown', e => {
    if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); pkClose(); return; }
    const day = e.target.closest && e.target.closest('#pk-grid .day'); if (!day) return;
    if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); day.click(); return; }
    const d = parse(day.dataset.date), step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 }[e.key];
    if (step) d.setDate(d.getDate() + step);
    else if (e.key === 'PageUp' || e.key === 'PageDown') { const n = (e.key === 'PageUp' ? -1 : 1) * (e.shiftKey ? 12 : 1), dd = d.getDate(); d.setDate(1); d.setMonth(d.getMonth() + n); d.setDate(Math.min(dd, new Date(d.getFullYear(), d.getMonth() + 1, 0).getDate())); }
    else return;
    e.preventDefault(); pkFocus = ymd(d);
    const y = d.getFullYear(), m = d.getMonth() + 1;
    if (y !== pkYear || m !== pkMonth) { const yc = y !== pkYear; pkYear = y; pkMonth = m; if (Math.abs(pkYear - pkBase) > 8) pkBase = pkYear; py(); pm(); if (yc) density(); }
    else $$('#pk-grid .day', pk).forEach(x => { x.tabIndex = x.dataset.date === pkFocus ? 0 : -1; });
    $(`#pk-grid .day[data-date="${pkFocus}"]`, pk).focus();
  });
  yn.forEach(g => g.onclick = () => { pkYear = +g.dataset.year; py(); pm(); density(); });
  $$('.mnode', pk).forEach(g => g.onclick = () => { pkMonth = +g.dataset.month; pm(); });
  $('.ybtn.prev', pk).onclick = () => { pkBase -= 7; py(); }; $('.ybtn.next', pk).onclick = () => { pkBase += 7; py(); };
  $('.ybtn.reset', pk).onclick = () => { const d = parse(today); pkYear = d.getFullYear(); pkMonth = d.getMonth() + 1; pkBase = pkYear; py(); pm(); density(); };
  $('#pk-close').onclick = pkClose; pk.addEventListener('click', e => { if (e.target === pk) pkClose(); });


  wire();
  window.rusticalCal = { go, view: () => state.view };
  // the editor module asks the page where "now" is and how to redraw after a save
  window.rusticalHost = { date: () => state.date, cals: () => state.cals, reload: (push) => load(push) };
})();
