// js/bulk.js — app.js part (classic script, before search.js): practical.bulkEdit, one form for many entries
// (domain::bulk), opened by the "all results" dialog's selection
/* bulkEdit(kind, keys, done): kind 'event' | 'contact' | 'task'. POST /api/bulk/read merges the entries; a field they
   differ in shows "verschieden" and is only written once the user changes it. Categories are added and taken away, never
   replaced as a list; one that is added brings its rule's locks along (F.locks, domain::bulk `locked`): their fields show
   the locked value and are the form's no more until the category goes again. Save lists the changes and asks, /api/bulk/edit writes them as one change in the history, the
   toast takes them back. done(): something was written or undone (the caller draws its hits again); the page behind hears it
   as `rustical:change` with `bulk` = the kind and `moved` = old key → new key of what went to another collection.
   Its look is the editor's (.ed .cardform); its own parts: css/bulk.css. */
(function () {
  const P = window.practical, { $, $$, esc, ico } = P;
  const OPT = { allday: ['1', '0'], status: ['', 'CONFIRMED', 'TENTATIVE', 'CANCELLED'], tstatus: ['NEEDS-ACTION', 'IN-PROCESS', 'COMPLETED', 'CANCELLED'], transp: ['', 'OPAQUE', 'TRANSPARENT'], priority: ['', '1', '5', '9'], class: ['', 'PUBLIC', 'PRIVATE', 'CONFIDENTIAL'] };
  const ALARMS = ['', 0, 5, 10, 15, 30, 60, 120, 1440, 2880, 10080].map(String);
  const NOCLEAR = new Set(['title', 'source', 'date', 'allday', 'from', 'to']); // an entry always has one
  const amount = m => { const [n, unit] = m % 10080 === 0 ? [m / 10080, 'week'] : m % 1440 === 0 ? [m / 1440, 'day'] : m % 60 === 0 ? [m / 60, 'hour'] : [m, 'minute']; return new Intl.NumberFormat(window.LOC, { style: 'unit', unit, unitDisplay: 'long' }).format(n); };
  const alarmText = v => v === '' ? tr('js-bulk-o-alarm-none') : v === '0' ? tr('js-bulk-o-alarm-0') : v[0] === '=' ? tr('js-bulk-al-own') : tr('js-bulk-al-before', { t: amount(+v) });
  const key = c => c.trim().toLowerCase(); // domain::categories::key

  // every copy of the entries on the page is old now: said at once, not only with the live stream (2 s poll, tasks.rs). The colours,
  // categories, tasks and contacts lists draw themselves again (the last two for this event alone, not for a change made elsewhere)
  const changed = (kind, moved, done) => {
    if (P.searchValuesStale) P.searchValuesStale();
    document.dispatchEvent(new CustomEvent('rustical:change', { detail: { resync: true, bulk: kind, moved } }));
    done();
  };
  // `rs`: the answers of the write, newest first
  P.bulkUndo = async (rs, kind, done) => {
    const back = {};
    for (const { change: id, moved } of rs) {
      const r = await P.send(`/api/history/${id}/undo`, 'POST', { confirm: false });
      if (!r.ok) { if (r.kind === 'conflict') toast(tr('js-bulk-undo-no'), true); else P.tell(r); changed(kind, back, done); return; }
      Object.entries(moved).forEach(([was, now]) => { back[now] = was; });
    }
    toast(tr('js-bulk-undone')); changed(kind, back, done);
  };
  // the answer(s) of a write as one toast: done, what was refused and why, undo
  function told(what, kind, rs, done) {
    const n = rs.reduce((a, r) => a + r.changed, 0), failed = rs.flatMap(r => r.failed), undo = rs.filter(r => r.change != null).reverse();
    const lines = failed.slice(0, 3).map(f => `${tr('js-quoted', { t: f.title })} – ${f.why}`);
    const text = [n || !failed.length ? tr(`js-bulk-${what}-${kind}`, { n }) : '', failed.length ? tr('js-bulk-failed', { n: failed.length }) + ' ' + lines.join(' ') + (failed.length > 3 ? ' …' : '') : ''].filter(Boolean).join(' ');
    toast(text, !!failed.length, undo.length ? { label: tr('js-undo'), run: () => P.bulkUndo(undo, kind, done) } : null);
    changed(kind, Object.assign({}, ...rs.map(r => r.moved)), done);
  }

  let opening = false;
  P.bulkEdit = async (kind, keys, done) => {
    if (opening || $('.ed.bulk')) return; // a double click: one form
    const back = document.activeElement; opening = true;
    const [form, vals, idx] = await Promise.all([P.req('/api/bulk/read', { method: 'POST', json: { kind, keys }, wait: 300 }), P.req('/api/search/values'), kind === 'contact' ? null : (P.catIndexStale(), P.catIndex(kind))]).finally(() => { opening = false; });
    if (!P.tell(form).ok) return;
    const F = form.data, n = F.items.length, ch = {}, ct = new Map(); // ct: key → { name, add }
    if (!n) { toast(tr('js-bulk-skipped', { n: F.skipped }), true); return; }
    const all = vals.ok ? vals.data : { categories: [], sources: [] };
    const w = document.createElement('div'); w.className = 'ed bulk';
    const lab = k => tr('js-bulk-f-' + (k === 'source' ? (kind === 'contact' ? 'ab' : 'cal') : k === 'date' && kind === 'task' ? 'due' : k));
    const index = idx || all.categories.filter(c => c.contact).map(c => ({ name: c.name, count: c.contact }));
    // field → { v, cat }: what the categories being added lock, the first one's value; in shares only, no lock holds
    let lk = {};
    // whole days have no times (what was given is kept meanwhile); a time given while some are day-long makes them all timed
    const timed = () => 'from' in ch || 'to' in ch, implied = () => !('allday' in ch) && !('allday' in lk) && kind === 'event' && F.fields.allday === null && timed();
    const whole = k => (k === 'from' || k === 'to') && cur('allday') === '1';
    const cur = k => k in lk ? lk[k].v : whole(k) ? F.fields[k] : k in ch ? ch[k] : k === 'allday' && implied() ? '0' : F.fields[k]; // null: they differ
    const has = k => k in lk ? F.fields[k] !== lk[k].v : !whole(k) && (k in ch || (k === 'allday' && implied()));
    const off = k => k in lk || whole(k); // not the user's to set now
    const needFrom = () => kind === 'event' && cur('allday') === '0' && F.fields.allday !== '0' && !('from' in ch); // a day-long event gets its time
    const opt = (k, v) => k === 'alarm' ? alarmText(v) : tr(`js-bulk-o-${k === 'status' && kind === 'task' ? 'tstatus' : k}-${v || 'none'}`);
    const acts = k => { const b = (a, i, t) => `<button type="button" class="act" data-${a}="${k}" title="${esc(t)}" aria-label="${esc(lab(k))}: ${esc(t)}">${ico(i)}</button>`;
      if (k in lk) return `<span class="fa"><span class="rbadge lock">${ico('lock')}${esc(tr('js-rx-lock'))} · ${esc(lk[k].cat)}</span></span>`;
      return `<span class="fa">${has(k) && k in ch ? b('undo', 'reset', tr('js-bulk-revert')) : F.fields[k] === null && !NOCLEAR.has(k) || (k === 'date' && kind === 'task' && F.fields[k] !== '') ? b('clear', 'trash', tr('js-bulk-clear')) : ''}</span>`; };
    const wrap = (k, inner) => `<div class="field${has(k) ? ' chg' : ''}${off(k) ? ' off' : ''}" data-f="${k}"><span>${esc(lab(k))}</span>${inner}${acts(k)}</div>`;
    const mixl = k => cur(k) === null ? `<i class="mixl">${esc(tr('js-bulk-mixed'))}</i>` : '';
    const text = (k, type = 'text') => { const v = cur(k), mix = v === null; return wrap(k, (type === 'text' ? '' : mixl(k)) + `<input type="${type}" name="${k}" aria-label="${esc(lab(k))}${mix ? `, ${esc(tr('js-bulk-mixed'))}` : ''}" value="${esc(v ?? '')}"${mix ? ` class="mix" placeholder="${esc(tr('js-bulk-mixed'))}"` : ''}${type === 'time' ? ' step="300"' : ''}${off(k) ? ' disabled' : ''}>`); };
    const note = () => { const v = cur('note'), mix = v === null; return wrap('note', `<textarea name="note" rows="3" aria-label="${esc(lab('note'))}"${mix ? ` class="mix" placeholder="${esc(tr('js-bulk-mixed'))}"` : ''}>${esc(v ?? '')}</textarea>`); };
    const select = (k, opts) => { const v = cur(k), known = v === null || opts.some(x => x[0] === v); if (!known) opts = [[v, k === 'alarm' ? alarmText(v) : v], ...opts]; // another client's value
      return wrap(k, `<select name="${k}" aria-label="${esc(lab(k))}"${v === null ? ' class="mix"' : ''}${off(k) ? ' disabled' : ''}>${v === null ? `<option value="" selected disabled data-mix>${esc(tr('js-bulk-mixed'))}</option>` : ''}${opts.map(([a, t]) => `<option value="${esc(a)}"${a === v ? ' selected' : ''}>${esc(t)}</option>`).join('')}</select>`); };
    const pick = k => select(k, (k === 'alarm' ? ALARMS : OPT[k === 'status' && kind === 'task' ? 'tstatus' : k]).map(v => [v, opt(k, v)]));
    const holds = s => kind === 'contact' ? s.book : !s.book && (s.components || []).includes(kind === 'task' ? 'VTODO' : 'VEVENT');
    const sources = all.sources.filter(s => !s.read_only && holds(s)).map(s => [s.key, s.name + (s.label ? ` (${s.label})` : '')]);
    const srcText = v => (all.sources.find(s => s.key === v) || {}).full || (sources.find(x => x[0] === v) || [])[1] || v;
    const color = () => { const v = cur('color'), hex = v ? window.colorPicker.toHex(v) : ''; return wrap('color', `<span class="inl"><button type="button" class="cpk-btn" data-color aria-label="${esc(lab('color'))}"${hex ? ` style="--c:${hex}"` : ''}><i${hex ? '' : ' hidden'}></i><span>${v === null ? esc(tr('js-bulk-mixed')) : v ? esc(hex) : esc(tr('js-bulk-color-std'))}</span></button></span>`); };
    const TYPE = { date: 'date', from: 'time', to: 'time' };
    const field = k => k === 'source' ? select(k, sources) : k === 'color' ? color() : k === 'note' ? note() : k === 'alarm' || OPT[k] ? pick(k) : text(k, TYPE[k]);
    const some = (...ks) => ks.map(field).join('');
    const card = (icon, name, body) => `<section class="card"><h2>${ico(icon)}<span>${esc(tr('js-bulk-c-' + name))}</span></h2>${body}</section>`;
    const stand = c => ct.get(key(c.name));
    function cats() {
      const b = (a, c, sign, t) => `<button type="button" data-${a}="${esc(c)}" title="${esc(tr(t, { c }))}" aria-label="${esc(tr(t, { c }))}">${sign}</button>`;
      const chip = c => { const s = stand(c), full = c.count === n;
        if (s && !s.add) return `<span class="tg del"><s>${esc(c.name)}</s>${b('ctu', c.name, '↺', 'js-bulk-cat-keep')}</span>`;
        if (s) return `<span class="tg add">${esc(c.name)} <small>${esc(tr('js-bulk-cat-new'))}</small>${b('ctu', c.name, '↺', 'js-bulk-cat-keep')}</span>`;
        return full ? `<span class="tg">${esc(c.name)}${b('ctd', c.name, '×', 'js-bulk-cat-rm')}</span>` : `<span class="tg part">${esc(c.name)} <small>${esc(tr('js-bulk-cat-part', { n: c.count, total: n }))}</small>${b('cta', c.name, '+', 'js-bulk-cat-give')}${b('ctd', c.name, '×', 'js-bulk-cat-rm')}</span>`; };
      const known = new Set(F.categories.map(c => key(c.name))), fresh = [...ct].filter(([k]) => !known.has(k)).map(([, s]) => ({ name: s.name, count: 0 }));
      return card('tag', 'cats', `<div class="tgs">${[...F.categories, ...fresh].map(chip).join('')}</div><div class="ct-in"><input type="text" class="cat-in" maxlength="80" placeholder="${esc(tr('js-bulk-cat-add'))}" aria-label="${esc(tr('js-bulk-cat-add'))}" autocomplete="off"></div><div class="ct-cloud">${P.catTags(index, taken)}</div>${F.categories.some(c => c.count < n) ? `<p class="hint">${esc(tr('js-bulk-cat-hint'))}</p>` : ''}${Object.keys(lk).length && F.shared && !('source' in ch) ? `<p class="hint">${esc(tr('js-bulk-lock-shared', { n: F.shared }))}</p>` : ''}`);
    }
    const taken = c => ct.has(key(c)) || F.categories.some(x => key(x.name) === key(c));
    const fields = () => Object.keys({ ...ch, ...lk, ...(implied() ? { allday: 1 } : {}) }).filter(has); // what Save changes
    const count = () => fields().length + ct.size;
    const cards = () => kind === 'contact'
      ? card('contacts', 'general', some('source')) + card('briefcase', 'work', some('org', 'department', 'job')) + card('pin', 'adr', some('street', 'code', 'city')) + card('globe', 'web', some('web')) + cats() + card('note', 'note', some('note'))
      : card('clock', kind === 'task' ? 'general' : 'when', kind === 'event' ? some('date', 'allday', 'from', 'to', 'source', 'color') : some('date', 'source', 'color')) + card('pin', 'where', some('location')) + card('bell', 'alarm', some('alarm'))
        + card('flag', 'mark', kind === 'event' ? some('status', 'transp', 'priority', 'class') : some('status', 'priority', 'class')) + cats() + card('note', 'note', some('note'));
    const hint = [tr('js-bulk-hint'), F.series ? tr('js-bulk-series', { n: F.series }) : '', F.skipped ? tr('js-bulk-skipped', { n: F.skipped }) : ''].filter(Boolean).join(' ');
    w.innerHTML = `<div class="box" role="dialog" aria-modal="true" aria-labelledby="bulk-h"><form class="cardform mode-edit" autocomplete="off"><div class="body"><h2 class="bk-h" id="bulk-h">${esc(tr('js-bulk-h-' + kind, { n }))}</h2><p class="bk-p">${esc(hint)}</p><div class="bk-in"></div></div><footer class="dlg-acts">${P.dbtn('ghost danger', 'trash', tr('js-ct-delete'), 'data-del')}<span class="grow muted small" role="status"></span><i class="dsep"></i>${P.dbtn('second', 'x', tr('js-ct-cancel'), 'data-x', 'Esc')}${P.dbtn('btn-primary', 'check', tr('js-bulk-save'), 'data-save', P.MOD)}</footer></form></div>`;
    const inn = $('.bk-in', w), save = $('[data-save]', w), info = $('footer .grow', w), box = $('.box', w);
    // a category typed but not entered yet counts: Save takes it along
    const typed = () => { const i = $('.cat-in', inn); return i ? i.value.replace(/,/g, '').trim() : ''; };
    const open = () => !count() && !typed();
    const foot = () => { save.disabled = open() || needFrom(); info.textContent = needFrom() ? tr('js-bulk-need-from') : count() ? tr('js-bulk-changes', { n: count() }) : tr('js-bulk-nochange'); };
    // only the changed part is drawn again: a change comes with the click on the next control, which must still be there
    const redraw = (old, html, focus) => { const had = old.contains(document.activeElement), t = document.createElement('template'); t.innerHTML = html; const now = t.content.firstElementChild; old.replaceWith(now); foot(); if (had || focus) { const f = (focus && $(focus, now)) || $('input, select, textarea, .cpk-btn', now); if (f) f.focus({ preventScroll: true }); } };
    // `typed`: a time or date the user types into keeps its input and only what is around it is drawn. `change` comes there
    // with every digit, a new input would begin at the first part again (the focus says nothing: between two parts it is nowhere)
    function redrawField(k, focus, typed) {
      const old = $(`[data-f="${k}"]`, inn), i = typed && $('input', old); if (!i || off(k)) { redraw(old, field(k), focus); return; }
      const t = document.createElement('template'); t.innerHTML = field(k); const now = t.content.firstElementChild, j = $('input', now);
      old.className = now.className; i.className = j.className; i.setAttribute('aria-label', j.getAttribute('aria-label')); $('.fa', old).replaceWith($('.fa', now));
      const m = $('.mixl', old), x = $('.mixl', now); if (m) m.remove(); if (x) { x.hidden = true; i.before(x); }
      foot();
    }
    const DATED = new Set(['time', 'date']), needs = t => t.type === 'time' || (t.type === 'date' && kind === 'event'); // a field that cannot be empty
    let sugg = null; // the category field's suggestions (cat-pick.js)
    const wireCats = () => { sugg = P.catPick($('.cat-in', inn), { index: () => index, has: c => { const s = ct.get(key(c)), f = F.categories.find(x => key(x.name) === key(c)); return s ? s.add : !!f && f.count === n; }, add: v => { addCat(v); redrawCats(); } }); };
    // no lock holds in a calendar someone shares: where the entries go decides, else where they are (as domain::bulk `edit`)
    const holding = () => 'source' in ch ? !(all.sources.find(s => s.key === ch.source) || {}).share : F.shared < n;
    function relock() {
      const was = lk; lk = {};
      if (holding()) for (const [k, s] of ct) if (s.add) for (const [f, v] of Object.entries(F.locks[k] || {})) if (!(f in lk)) lk[f] = { v, cat: s.name };
      const other = f => (was[f] || {}).v !== (lk[f] || {}).v || (was[f] || {}).cat !== (lk[f] || {}).cat;
      const again = new Set(Object.keys({ ...was, ...lk }).filter(other)); if (again.has('allday')) again.add('from').add('to');
      again.forEach(f => redrawField(f));
    }
    // `keep`: what is typed there but not entered stays
    function redrawCats(keep, focus = '.cat-in') {
      const t = keep ? $('.cat-in', inn).value : '';
      relock(); sugg.close(); redraw($('.cat-in', inn).closest('.card'), cats(), focus); wireCats();
      if (t) { $('.cat-in', inn).value = t; foot(); }
    }
    let busy = false;
    const end = () => { removeEventListener('keydown', onKey, true); sugg.close(); w.remove(); if (back && back.isConnected) back.focus(); };
    const leave = async () => { if (busy) return; if (open() || await askYesNo(tr('js-discard-ask'), tr('js-yes'), tr('js-no'), false, 'check')) end(); };
    const onKey = e => { if (e.key !== 'Escape' || $('.ask:not(.sdlg-wrap)') || $('.cpk')) return; e.preventDefault(); e.stopPropagation(); if (sugg.open) sugg.close(); else leave(); };
    addEventListener('keydown', onKey, true);
    // what hangs together: the times and all day, the calendar and the locks
    const follow = k => {
      if (k === 'allday') ['from', 'to'].forEach(x => redrawField(x));
      else if ((k === 'from' || k === 'to') && kind === 'event') redrawField('allday');
      else if (k === 'source' && kind !== 'contact') redrawCats(true, null);
    };
    const set = (k, v, focus, typed) => { if (F.fields[k] === v) delete ch[k]; else ch[k] = v; redrawField(k, focus, typed); follow(k); };
    const addCat = v => { v = v.replace(/,/g, '').trim(); if (!v) return; const old = F.categories.find(c => key(c.name) === key(v)); if (old && old.count === n) ct.delete(key(v)); else ct.set(key(v), { name: old ? old.name : v, add: true }); };
    // a field the user left empty as it was ("verschieden") stays untouched
    inn.addEventListener('change', e => {
      const t = e.target; if (!t.name) return;
      if (t.classList.contains('mix') && !t.value && t.tagName !== 'SELECT') return;
      if (needs(t) && !t.value) { redrawField(t.name, null, true); follow(t.name); return; } // needs one: the old value is back once it is left (`focusout`)
      set(t.name, t.type === 'text' ? t.value.trim() : t.value, null, DATED.has(t.type));
    });
    // while typing: Save follows at once (a click on it must not find it still off), the field itself is drawn on `change`
    inn.addEventListener('input', e => {
      const t = e.target, k = t.name; if (t.tagName === 'SELECT') return;
      if (k) { const v = t.type === 'text' ? t.value.trim() : t.value; if (v === F.fields[k] || (!v && (t.classList.contains('mix') || needs(t)))) delete ch[k]; else ch[k] = v; t.closest('.field').classList.toggle('chg', has(k)); }
      foot();
    });
    inn.addEventListener('focusin', e => { const m = e.target.classList.contains('mix') && $('.mixl', e.target.parentElement); if (m) m.hidden = true; });
    inn.addEventListener('focusout', e => { const m = e.target.classList.contains('mix') && $('.mixl', e.target.parentElement); if (m && !e.target.value) m.hidden = false; if (DATED.has(e.target.type) && !e.target.value) redrawField(e.target.name); }); // half a date is none: shown as it counts
    inn.addEventListener('keydown', e => { if (e.key !== 'Enter' || e.ctrlKey || e.metaKey || e.target.tagName === 'TEXTAREA' || e.target.tagName === 'BUTTON') return; e.preventDefault(); if (e.target.name) e.target.blur(); });
    inn.addEventListener('click', e => {
      const b = e.target.closest('button'); if (!b) return; const d = b.dataset;
      if (d.undo) { delete ch[d.undo]; redrawField(d.undo, 'input, select, textarea, button'); follow(d.undo); }
      else if (d.clear) set(d.clear, '', `[data-undo="${d.clear}"]`);
      else if (d.cta || d.catAdd) { addCat(d.cta || d.catAdd); redrawCats(!!d.cta); }
      else if (d.ctd) { ct.set(key(d.ctd), { name: d.ctd, add: false }); redrawCats(true); }
      else if (d.ctu) { ct.delete(key(d.ctu)); redrawCats(true); }
      else if ('color' in d) window.colorPicker.open(b, { title: tr('js-bulk-h-' + kind, { n }), value: cur('color') || '', inherit: { hex: '#8e8e93', text: tr('js-bulk-color-std'), mixed: true }, self: { list: [] }, once: true, onDelete: () => set('color', '', '[data-color]'), onPick: v => { set('color', v); } });
    });
    const val = (k, v) => k === 'color' && v ? `<i class="ct-sw" style="background:${esc(v)}"></i>` : esc(v === '' ? (OPT[k] ? opt(k, v) : k === 'color' ? tr('js-bulk-color-std') : k === 'alarm' ? alarmText(v) : tr('js-bulk-empty')) : k === 'source' ? srcText(v) : k === 'date' ? dfmt(P.parseYmd(v), { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' }) : OPT[k] || k === 'alarm' ? opt(k, v) : v.length > 60 ? v.slice(0, 60) + '…' : v);
    const send = (items, flags) => P.send('/api/bulk/edit', 'POST', { ...flags, kind, items, set: Object.fromEntries(fields().filter(k => !(k in lk)).map(k => [k, cur(k)])), add: [...ct.values()].filter(c => c.add).map(c => c.name), remove: [...ct.values()].filter(c => !c.add).map(c => c.name) });
    const working = on => { busy = on; box.toggleAttribute('aria-busy', on); $$('footer button', w).forEach(b => { b.disabled = on || (b === save && (open() || needFrom())); }); };
    async function go() {
      if (busy || open()) return;
      if (typed()) { addCat(typed()); redrawCats(); if (!count()) return; } // all of them have it already
      if (needFrom()) { $('[name=from]', inn).focus(); return; }
      const li = fields().map(k => `<li><span>${esc(lab(k))}${k in lk ? ` <small>${esc(tr('js-rx-lock'))} · ${esc(lk[k].cat)}</small>` : ''}</span><b>${val(k, cur(k))}</b></li>`).concat([...ct.values()].map(c => `<li><span>${esc(tr(c.add ? 'js-bulk-ask-add' : 'js-bulk-ask-rm'))}</span><b>${esc(c.name)}</b></li>`)).join('');
      if (!await askRich(tr('js-bulk-ask-' + kind, { n }), `<ul class="bk-list">${li}</ul>`, tr('js-bulk-yes'), tr('js-bulk-back'))) return;
      working(true); const stop = P.progress(300);
      const rs = [];
      // each question once for all entries it is about; a yes sends those again with its flag, and they may raise the next
      const round = async (items, flags) => {
        const r = await send(items, flags); if (!P.tell(r).ok) return;
        rs.push(r.data);
        for (const q of ['confirm_series', 'confirm_alarms', 'confirm_visibility']) {
          const of = r.data.ask.filter(a => a.q === q); if (!of.length) continue;
          const text = q === 'confirm_series' ? tr('js-req-series-lost', { n: of.reduce((a, x) => a + x.lost, 0) }) : tr(q === 'confirm_alarms' ? 'js-bulk-share-alarm' : 'js-bulk-share', { n: of.length });
          if (await askYesNo(text, tr('js-req-vis-save'), tr('js-req-vis-back'), true)) await round(of.map(({ key, etag }) => ({ key, etag })), { ...flags, [q]: true });
        }
      };
      await round(F.items, {});
      stop(); working(false);
      if (rs.length) { end(); told('done', kind, rs, done); }
    }
    async function del() {
      if (busy || !await askDelete(tr('js-bulk-del-' + kind, { n }))) return;
      working(true); const stop = P.progress(300), r = await P.send('/api/bulk/delete', 'POST', { kind, items: F.items }); stop(); working(false);
      if (P.tell(r).ok) { end(); told('gone', kind, [r.data], done); }
    }
    $('form', w).addEventListener('submit', e => { e.preventDefault(); });
    $('footer', w).addEventListener('click', e => { const b = e.target.closest('button'); if (!b) return; if (b === save) go(); else if (b.hasAttribute('data-x')) leave(); else del(); });
    inn.innerHTML = (kind === 'contact' ? '' : `<section class="card bk-title">${some('title')}</section>`) + `<div class="cards">${cards()}</div>`; wireCats(); foot();
    document.body.appendChild(w); ($('input, select', inn) || save).focus({ preventScroll: true });
  };
})();
