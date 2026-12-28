// js/editor/wiring.js — part of the editor IIFE (src/bundle.rs; shares its scope): form events, save, delete, the day line, work kept over a lost session; window.rusticalEd
  // typing: the save/reset buttons follow at once (Enter must find them right), the derived parts (when line,
  // rule sentence, note height, reminder strip, footers — two of them force a layout) once per frame; whatever
  // reads them (save, close) runs a pending refresh first
  form.addEventListener('input', () => { updateButtons(); if (!refreshQ) refreshQ = requestAnimationFrame(refresh); });
  form.addEventListener('change', e => { const t = e.target; if (t === f.calendar) { syncDot(); visRender(); if (!ruleMode) rulesApply('cal'); /* a lock holds in own calendars only (categories.js `personal`) */ cards(); /* a share's calendar: the reminder card inert, not offered */ } if (t === f.date) { if (f.end_date.value < f.date.value) f.end_date.value = f.date.value; rrFollowDate(); dayline(); } if (t === f.date || t === f.from || t === f.all_day) { rrFocus = null; rrRender(); } if (!ruleMode && CATS.length && !t.dataset.rv) rulesMark(); refresh(); });
  form.addEventListener('click', async e => {
    const b = e.target.closest('button'); if (!b || !form.contains(b)) return;
    if (b.dataset.add) { const l = b.dataset.add; const r = l === 'alarms' ? alarmAdd() : addDate(l, ''); const i = $('input:not([hidden]), select', r); if (i) i.focus(); refresh(); return; }
    if (b.hasAttribute('data-rm')) { b.closest('.row').remove(); refresh(); return; }
    if (b.dataset.cardAdd) { const c = addCard(b.dataset.cardAdd); b.closest('.addmenu').classList.remove('open'); if (ruleMode) { if (b.dataset.cardAdd === 'where') RM.location = 'default'; if (b.dataset.cardAdd === 'repeat') RM.rrule = 'default'; rulesApply('change'); } /* a one-setting rule card starts as template */ if (b.dataset.cardAdd === 'alarm') $('[data-add=alarms]', c).click(); else if (b.dataset.cardAdd === 'links') $('#ed-lk-url').focus(); else if (b.dataset.cardAdd === 'where') { locInit(); locin.focus(); } else if (b.dataset.cardAdd === 'repeat') { rrFocus = null; rrRender(); } else { const i = $('input:not([type=hidden]), select, textarea', c); if (i) i.focus(); } refresh(); return; }
    if (b.hasAttribute('data-card-rm')) { if (!await askDelete(D.tRmcard)) return; const c = b.closest('.card'); $$('input:not([type=hidden]), textarea', c).forEach(i => i.value = ''); $$('select.dat', c).forEach(s => s.value = ''); $$('.rows .row, .tags .chip', c).forEach(x => x.remove()); if (c.dataset.card === 'where') locInit(); if (c.dataset.card === 'alarm') alarmsInit([]); if (c.dataset.card === 'repeat') rrInit(null, null, [], []); if (c.dataset.card === 'status') { if (c.contains(f.class)) f.class.value = ''; stRender(); } if (c.dataset.card === 'links') linksInit([], []); if (c.dataset.card === 'note') { ntRender(); ntFound.innerHTML = ''; } if (c.dataset.card === 'cats') { catsInit([]); rulesApply('change'); } if (ruleMode) { SCALARS.filter(k => CARD_OF(k) === c.dataset.card).forEach(k => { RM[k] = 'off'; }); rulesApply('change'); } /* a removed rule card is off */ delete c.dataset.added; c.hidden = true; cards(); refresh(); return; }
    if (b.dataset.geo === 'swap') { locSwap(); return; }
    if (b.dataset.geo === 'map') { openMap(); return; }
    if (b.dataset.act) { const row = b.closest('.row'); const v = row ? (w(row, 'email') || w(row, 'uri')).value : f.location.value, open_ = u => window.open(u, '_blank', 'noopener'), g = geoOf(); if (b.dataset.act === 'osm') open_(g ? `https://www.openstreetmap.org/?mlat=${g[0]}&mlon=${g[1]}#map=17/${g[0]}/${g[1]}` : 'https://www.openstreetmap.org/search?query=' + encodeURIComponent(v)); else if (b.dataset.act === 'gmaps') open_('https://www.google.com/maps/search/?api=1&query=' + encodeURIComponent(g ? g.join(',') : v)); else if (b.dataset.act === 'mailto') location.href = 'mailto:' + v; else if (b.dataset.act === 'open') open_(/^[a-z]+:/i.test(v) ? v : 'https://' + v); else practical.copy(v).then(ok => { if (!ok) return; b.title = D.tCopied; b.style.color = 'var(--accent)'; setTimeout(() => b.style.color = '', 800); }); }
  });
  form.addEventListener('click', e => { const x = e.target.closest('.chip b'); if (x && form.contains(x)) { x.closest('.chip').remove(); refresh(); } });
  /* a series opened on one occurrence: which one Edit or Delete means (`kind` edit | del) — 'all' (the default), 'one', 'following' (not
     offered on the series' first occurrence: that is the whole series), or null (cancelled); 'plain' when there
     is nothing to ask (no series, or the dialog holds one occurrence or the series from one already) */
  async function askScope(kind) {
    if (!occAt || occOne || occFrom || ruleMode || TASK || !current || !(current.rrule || (current.rdates || []).length)) return 'plain';
    // the whole series is the default (the blue button, Enter); then this one, this and all following
    const choices = [['all', tr('js-cal-move-all')], ['one', tr('js-cal-move-one')], ...(occAt > (occStart || current.start) ? [['following', tr('js-ed-scope-following')]] : [])];
    return askChoice(tr(kind === 'edit' ? 'js-ed-series-edit' : 'js-ed-series-del', { t: f.summary.value.trim() || f.summary.placeholder }), choices, tr('js-cal-move-no'));
  }
  $('#ed-lock').onclick = async () => {
    const s = await askScope('edit'); if (!s) return;
    if (s === 'one' || s === 'following') { const r = await practical.req(API + '/' + f.key.value + '?at=' + encodeURIComponent(occAt) + (s === 'following' ? '&following=true' : '')); if (!r.ok) { practical.tell(r); if (r.kind === 'conflict') load(false); return; } fill(r.data, openDate); }
    if (s === 'all') { if (occStart) { const r = await practical.req(API + '/' + f.key.value); if (!r.ok) { practical.tell(r); return; } fill(r.data, openDate); occStart = null; } $('#ed-hint').textContent = D.tSeries; } // the series itself, not the date it was opened on
    mode('edit'); f.summary.focus(); };
  /* the day line, drawn like a metro map: each timed event of the day is a line in its calendar's colour from its start
     to its end station (.ln); events at the same time take their own track (greedy, at most 5); the titles (.blk, in
     the event's colour) stand at their start station, pushed down so none covers another. The whole day, 0-24 h at
     DL_H px an hour, scrolls inside the box (.dl-in); opening puts the event at hand (else the form's start, an all-day
     one 8:00) in the middle. An event from the night before starts at 0:00. A hidden day line (#ed-tl, form.js) asks for
     nothing; showing it draws it. Only the newest call draws (dlSeq): a date typed digit by digit asks once per digit */
  const DL_H = 36; let dlSeq = 0, dlDay = '', dlEvs = []; // the day's events as fetched (dlDay: for which day)
  const hm = t => +t.slice(0, 2) * 60 + +t.slice(3, 5), py = m => Math.min(24 * DL_H, Math.max(0, m / 60 * DL_H));
  /* the event at hand as the form has it NOW (also a new one, also unsaved times), on the drawn day: [start, end] in
     minutes, or null (all day, not on that day, no valid time). Its stored copy among the fetched ones is left out */
  function dlMe(day) {
    if (TASK || ruleMode || !f.date || !f.from || (f.all_day && f.all_day.checked)) return null;
    const d0 = f.date.value, d1 = f.end_date.value || d0; if (!/^\d\d:\d\d/.test(f.from.value) || day < d0 || day > d1) return null;
    const s = day > d0 ? 0 : hm(f.from.value), e = day < d1 ? 1440 : /^\d\d:\d\d/.test(f.to.value) ? hm(f.to.value) : s;
    return e > s || day === d0 ? [s, Math.max(s, e)] : null;
  }
  /* fetches the day's events (once per day and filter), then draws; `dlDraw` alone redraws from what was fetched,
     on every change of the form (refresh): the event at hand follows its times as they are typed */
  async function dayline() {
    const seq = ++dlSeq, box = $('#ed-dayline'), day = f.date ? f.date.value : ''; if (!box || !day || ed.classList.contains('no-tl')) return; // (counted first: an older call still in flight must not draw either)
    let evs = [];
    try {
      const end = addDays(day, 1);
      // the page's calendar filter (state.cals: '' = all, '-' = none), plus the calendar of the event at hand
      const own = f.key.value.split('/').slice(0, 2).join('/'), cs = state.cals && own && !state.cals.split(',').includes(own) ? (state.cals === '-' ? own : state.cals + ',' + own) : state.cals;
      const r = await practical.req(`/api/events?start=${day}&end=${end}${cs ? '&cals=' + encodeURIComponent(cs) : ''}`); if (seq !== dlSeq) return; evs = r.ok ? r.data : [];
    } catch (_) {}
    dlDay = day; dlEvs = evs; dlDraw(true);
  }
  /* `centre`: put the event at hand (else the form's start, else 8:00) in the middle — on opening and on a new day,
     not while typing (the box would jump). An overlap shows as lines side by side; the event at hand is drawn in its
     own colour, bolder (.me) */
  function dlDraw(centre) {
    const box = $('#ed-dayline'), day = f.date ? f.date.value : ''; if (!box || ed.classList.contains('no-tl')) return;
    if (day !== dlDay) return; // another day: its fetch (dayline, on the date's change) draws
    let h = ''; for (let i = 1; i < 24; i++) h += `<span class="h" style="top:${i * DL_H}px">${i}:00</span>`;
    let mid = !(f.all_day && f.all_day.checked) && /^\d\d:\d\d/.test(f.from ? f.from.value : '') ? hm(f.from.value) : 8 * 60, low = 24 * DL_H;
    const me = dlMe(day), key = f.key.value;
    const L = dlEvs.filter(ev => !ev.all_day && `${ev.principal}/${ev.cal_id}/${ev.object_id}` !== key).map(ev => { const s = ev.start.slice(0, 10) < day ? 0 : hm(ev.start.slice(11)); return { ev, s, e: ev.end.slice(0, 10) > day ? 1440 : Math.max(s, hm(ev.end.slice(11))) }; })
      .filter(x => x.e > x.s || x.ev.start.slice(0, 10) === day); // (one that ended at 0:00 is not on the day)
    if (me) {
      const t = (f.summary.value || '').trim() || f.summary.placeholder || '';
      L.push({ me: true, s: me[0], e: me[1], ev: { start: `${f.date.value}T${f.from.value.slice(0, 5)}`, end: `${f.end_date.value || f.date.value}T${(f.to.value || f.from.value).slice(0, 5)}`, summary: t, color: getComputedStyle($('#ed-dot')).backgroundColor } }); // its colour: the title's dot (syncDot)
    }
    L.sort((a, b) => a.s - b.s || b.e - a.e);
    let run = [], until = -1; // the cluster of events that overlap one another, and where it ends
    for (const x of L) { if (x.s >= until) run = []; const used = run.filter(o => o.e > x.s).map(o => o.col); let c = 0; while (used.includes(c) && c < 4) c++; x.col = c; run.push(x); until = Math.max(until, x.e); }
    const tracks = Math.max(1, ...L.map(x => x.col + 1)), lx = 40 + tracks * 11; let last = -99;
    for (const x of L) {
      const c = x.ev.color && CSS.supports('color', x.ev.color) ? `--c:${esc(x.ev.color)}` : '', y = Math.max(0, py(x.s) - 7, last + 14), tip = `${x.ev.start.slice(11, 16)}–${x.ev.end.slice(11, 16)} ${x.ev.summary}`; last = y;
      const cls = x.me ? ' me' : '';
      if (x.me) mid = (x.s + x.e) / 2; low = Math.max(low, y + 14);
      h += `<i class="ln${cls}" style="top:${py(x.s)}px;height:${py(x.e) - py(x.s)}px;left:${38 + x.col * 11}px;${c}"></i><div class="blk${cls}" style="top:${y}px;left:${lx}px;${c}" title="${esc(tip)}"><time>${x.ev.start.slice(0, 10) < day ? '←' : ''}${x.ev.start.slice(11, 16)}</time> ${esc(x.ev.summary)}</div>`; // ← from the night before, drawn from 0:00
    }
    box.innerHTML = `<div class="dl-in" style="height:${low}px">${h}</div>`; // (titles pushed past 24:00 still inside)
    if (!centre) return;
    // centred once laid out (a dialog that is still hidden has no height yet)
    const go = () => { box.scrollTop = py(mid) - box.clientHeight / 2; };
    if (box.clientHeight) go(); else requestAnimationFrame(go);
  }
  /* the save request of the dialog as it is now (also the conflict's "overwrite", with the ETag it fetched; extra:
     confirm_visibility once the writer asked) */
  async function put(extra) {
    const body = { ...(TASK ? taskBody() : { ...eventBody(), occurrence: occOne, following: occFrom }), ...extra }, key = f.key.value;
    // a new event whose end was left empty lasts an hour; a stored one keeps end == start: zero length (RFC 5545 §3.6.1)
    if (!TASK && !key && !body.all_day && body.end === body.start) body.end = hourLater(body.start);
    const r = await practical.req(key ? API + '/' + key : API, { method: key ? 'PUT' : 'POST', json: body });
    if (!r.ok) return r;
    const res = r.data || {}, saved = key || (res.id && body.principal && body.cal_id ? `${body.principal}/${body.cal_id}/${res.id}` : null);
    ntInvalidate(); practical.catIndexStale(); close(); load(false, saved);
    return r;
  }
  // Enter in a field and a click on Save (or two clicks) are one save: W.run hands the second the first one's answer
  form.addEventListener('submit', e => {
    e.preventDefault();
    flush();
    W.run(ruleMode ? ruleSave : put);
  });
  $('#ed-delete').onclick = async () => { if (W.busy) return; if (ruleMode) { if (await askDelete(T.delRule)) W.run(ruleDelete); return; }
    const s = await askScope('del'); if (!s) return; // a series' question is its confirmation too
    if (s === 'plain' && !await askDelete(TASK ? T.delTask : occOne ? tr('js-ed-del-one') : occFrom ? tr('js-ed-del-following') : T.del)) return;
    // the series from one on is deleted from the occurrence it was opened on (the server finds where its rule put it)
    const following = !!occFrom || s === 'following', at = occOne || (s === 'one' || following ? occAt : null);
    // every delete names the version the dialog shows: one changed elsewhere since is not deleted (409, the server's
    // err-changed-* text). That answer is told, not asked as a save's conflict is: "keep mine" there means save (put)
    const q = new URLSearchParams(at ? { at, ...(following ? { following: 'true' } : {}) } : {}); if (f.etag.value) q.set('etag', f.etag.value); const qs = String(q);
    W.run(async () => { const r = await practical.req(API + '/' + f.key.value + (qs ? '?' + qs : ''), { method: 'DELETE' }); if (r.ok) { close(); load(false); } return r.kind === 'conflict' ? { ...r, kind: 'invalid' } : r; }); };
  /* a session that ended while the dialog held unsaved work (practical.authLost): after the login the page comes back here, and so does
     the work — an event or task, or a rule (as it would be saved, with the event it was opened from and its way back). The page is told
     what the dialog holds (rusticalHost.restored), so its own layout keeps it open (the tasks page closes a dialog it did not open). */
  practical.keep(() => {
    if (ed.hidden || !touched || !dirty()) return;
    practical.stash('ed-' + ED_SCOPE, ruleMode ? { rule: ruleMode, r: ruleOf(), ret: ruleReturn, back: ruleBack } : { date: openDate, isNew: form.classList.contains('new'), d: snapDetail() });
  });
  practical.guard(() => !ed.hidden && touched && dirty());
  setTimeout(() => { // after the page's own start (the tasks page fills its docked new-task form first; a ?rule= link opens its rule)
    const k = practical.unstash('ed-' + ED_SCOPE); if (!k) return;
    soloEnd();
    if (k.rule) { // the rule editor builds itself from RULES: the kept rule stands in for the stored one while it does
      const stored = RULES[k.rule]; RULES[k.rule] = k.r; openRuleEditor(k.rule); if (stored) RULES[k.rule] = stored; else delete RULES[k.rule];
      ruleReturn = k.ret || null; ruleBack = ruleBack || sameSite(k.back); /* kept work of an older version: checked again */
    } else { fill(k.d, k.date, k.isNew); mode('edit'); }
    baseline = ''; touched = true; updateButtons(); ed.hidden = false; if (k.rule) $('#ed-delete').disabled = !RULES[k.rule]; else dayline(); toast(tr('js-req-restored'));
    if (window.rusticalHost && rusticalHost.restored) rusticalHost.restored(k.rule || k.isNew ? null : f.key.value);
  });

  // rule(): a rule over a page that loaded the dialog itself (the settings' categories): no way back but closing, the
  // focus into the dialog and, on closing, back to what had it
  // again(): entry `was`, shown and not being edited (still so once the answer is there), as it is now under `key`: written
  // elsewhere on the page (js/bulk.js). false: it is gone
  const again = async (was, key) => {
    const r = await practical.req(API + '/' + key);
    if (ed.hidden || ruleMode || f.key.value !== was || !form.classList.contains('mode-view')) return true;
    if (r.ok) { fill(r.data); dayline(); }
    return r.kind !== 'notfound';
  };
  window.rusticalEd = { open: openEditor, again, rule: name => { if (ed.hidden) opener = document.activeElement; openRuleEditor(name); $('#ed-close').focus(); } };
  // ?back=: a path of this site only, the link may come from anywhere. As auth.rs `local_path`: a leading "/", no
  // backslash or control character (the URL parser drops tab/newline: "/\t/evil.example" is "//evil.example"); then
  // resolved, and the RESOLVED path checked: dot segments ("/./", "/a/../", "/%2e/") collapse, so "/.//evil.example"
  // resolves to the path "//evil.example", which `location.href` reads as another host. Kept: path, query, fragment of
  // a result on this origin that does not start with "//" and is not /login (e2e editor.spec.mjs "rule mode: a back link off this site")
  const sameSite = b => { if (!b || b[0] !== '/' || /[\\\u0000-\u001f\u007f]/.test(b)) return null; try { const u = new URL(b, location.origin); return u.origin === location.origin && !u.pathname.startsWith('//') && !u.pathname.startsWith('/login') ? u.pathname + u.search + u.hash : null; } catch (_) { return null; } };
  { const sp = new URLSearchParams(location.search), rp = sp.get('rule'); if (rp) { ruleBack = sameSite(sp.get('back')); openRuleEditor(rp); } }
