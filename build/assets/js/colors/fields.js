// js/colors/fields.js — part of the colour IIFE (src/bundle.rs; shares its scope): colour fields in forms, the settings page "Farben"
  /* ---- a colour field in a form: <input type=hidden name=…> + <button class="cpk-btn" data-cpk-…>.
     A pick writes the field and fires `change` (the settings' autosave). data-cpk-kind/-key name the
     element (its own colour then counts as its; a share's falls back to its owner's), data-cpk-std a fallback
     ("standard"; the field's "" ) ---- */
  const paintBtn = (b, v) => { const x = toHex(v) || toHex(b.dataset.cpkStd || ''); b.style.setProperty('--c', x); b.querySelector('span').textContent = v ? '' : tr('js-color-std'); };
  $$('button.cpk-btn[data-cpk-for]').forEach(b => {
    const field = b.form ? b.form.elements[b.dataset.cpkFor] : document.getElementsByName(b.dataset.cpkFor)[0];
    if (!field) return;
    paintBtn(b, field.value);
    b.addEventListener('click', e => {
      e.preventDefault();
      const std = b.dataset.cpkStd ? { hex: toHex(b.dataset.cpkStd), text: tr('js-color-std') } : b.dataset.cpkKind ? undefined : null;
      open(b, { title: b.dataset.cpkTitle || '', sub: b.dataset.cpkSub || '', what: b.dataset.cpkWhat, value: field.value, inherit: std, self: b.dataset.cpkKind ? { kind: b.dataset.cpkKind, key: b.dataset.cpkKey || '' } : null,
        onPick: (v, inh) => { if (!v && !b.dataset.cpkStd && inh) v = inh.hex; /* a share follows its owner again once it has the owner's colour (state.rs view_value) */ field.value = v; paintBtn(b, v); themeVar(b.dataset.cpkVar, v); field.dispatchEvent(new Event('change', { bubbles: true })); } });
    });
  });
  // holiday colours show at once: --hol/--fer on <html>; "" drops the user's value, also from the page's own
  // <style> (render.rs holiday_css), so the theme's colour shows again
  function themeVar(prop, v) {
    if (!prop) return; const root = document.documentElement;
    if (v) root.style.setProperty(prop, v); else { root.style.removeProperty(prop); $$('style').forEach(s => { s.textContent = s.textContent.replace(new RegExp(prop + ':#[0-9a-f]{6};', 'g'), ''); }); }
  }

  // a category's new colour: existing events/tasks with the category that still carry the old one may follow, in the
  // calendars chosen (askCals: own and group ones ticked, write shares not, read-only ones never)
  const recolor = async (scope, name, from, to) => {
    const post = (apply, cals) => practical.send('/api/colors/category', 'POST', { scope, name, from, to, apply, cals }).then(r => r.ok ? r.data : null);
    const c = await post(false); if (!c || !c.count) return;
    close(); // the question needs the page, not the popover over it
    const w = await practical.req('/api/categories/where?scope=' + scope + '&name=' + encodeURIComponent(name));
    const got = await askCals({ text: tr('js-color-recolor-' + scope, { n: c.count, cat: name }), rows: w.ok ? w.data : [], yes: tr('js-color-recolor-yes'), no: tr('js-color-recolor-no') }); if (!got) return;
    const d = await post(true, got.cals); if (d) toast(tr('js-color-recolored', { n: d.count })); else toast(tr('js-set-err'), true);
  };
  practical.recolor = recolor; // the rule editor asks the same (js/editor/rule-editor.js)

  /* ---- settings page "Farben" (#colors): every element with a colour, grouped; a row opens the picker and
     saves at once (PUT /api/colors/…); holiday colours go through their prefs fields, a category's into its rule
     (GET + PUT /api/category-rules, the setting keeps its mode). At the end what the picker offers. ---- */
  const page = $('#colors'), list = page && $('#colors-list', page);
  if (!page) return;
  const putRule = async (scope, name, color) => {
    const q = '?scope=' + scope, got = await practical.req('/api/category-rules' + q); if (!got.ok) return got;
    const rule = got.data[name];
    if (!rule || !rule.when || !rule.when.color) return { ok: false, kind: 'notfound', status: 404, msg: tr('js-req-notfound') };
    rule.when.color.value = color;
    return practical.send('/api/category-rules/' + encodeURIComponent(name) + q, 'PUT', rule);
  };
  const put = (kind, key, color) => practical.send('/api/colors/' + kind + '/' + key.split('/').map(encodeURIComponent).join('/'), 'PUT', { color });
  const ICON = { calendar: 'i-calendar', addressbook: 'i-contacts', holiday: 'i-party', school: 'i-grad', category: 'i-tag', 'category-task': 'i-tag', event: 'i-calendar', task: 'i-tasks' };
  // two blocks whose colours are seen together (calendar view, task list), each with "Farben optimieren"; address books apart
  const BLOCKS = [['event', ['calendar', 'holiday', 'category', 'event']], ['task', ['category-task', 'task']], ['', ['addressbook']]];
  const VAR = { holiday: ['holiday_color', '--hol'], school: ['school_color', '--fer'] };
  const field = n => $(`#prefs-form input[type=hidden][name="${n}"]`);
  let rows = [];
  // the same colour elsewhere on the settings page: the collection lists and the collection's own page
  const syncPage = (kind, key, v) => {
    const b = $(`button.cpk-btn[data-cpk-kind="${kind}"][data-cpk-key="${CSS.escape(key)}"]`);
    if (b) { const f = b.form.elements[b.dataset.cpkFor]; f.value = v; paintBtn(b, v); }
    $$(`[data-cpk-swatch="${CSS.escape(kind + ':' + key)}"]`).forEach(s => { s.style.background = v; });
  };
  const isEntry = s => s.kind === 'event' || s.kind === 'task';
  // identical rows (kind, colour, name in any case and origin alike: 26 × "Urlaub" in one calendar) are one row with a count
  const merge = src => { const m = new Map(); for (const s of src) { const hex = hexOf(s), k = [s.kind, hex, isEntry(s) ? practical.fold(s.name).trim() : s.name, s.cal || '', s.editable].join('\u0001'); if (!m.has(k)) m.set(k, { ...s, hex, keys: [], parents: new Map() }); const r = m.get(k), p = parentOf(s); r.keys.push(s.key); r.seen ||= s.seen; if (p) r.parents.set(p.hex + p.text, p); } return [...m.values()]; };
  // what a row falls back to; its entries may inherit from different categories: then nothing in particular
  const parentRow = s => VAR[s.kind] ? { hex: toHex(THEME[s.kind]), text: tr('js-color-std') } : s.parents.size === 1 ? [...s.parents.values()][0] : s.parents.size ? { hex: [...s.parents.values()][0].hex, text: tr('js-color-parents'), mixed: true } : null;
  // colour order: hue round the circle (OKLCH), lighter first; greys after the colours
  const hueKey = hex => { const [L, c, h] = C.lch(hex); return c < 0.03 ? [1, 0, -L] : [0, h, -L]; };
  const coll = new Intl.Collator(window.LOC, { sensitivity: 'base', numeric: true });
  const byHue = (a, b) => { const x = hueKey(a), y = hueKey(b); for (let i = 0; i < 3; i++) if (Math.abs(x[i] - y[i]) > 1e-9) return x[i] - y[i]; return 0; };
  // rows of a group: origin, name, count (most first), colour
  const order = (a, b) => coll.compare(a.cal || '', b.cal || '') || coll.compare(a.name || '', b.name || '') || b.keys.length - a.keys.length || byHue(a.hex, b.hex);
  // a button of the list as something that outlives a redraw (its entries, its block, its colour), and the button that stands for it now
  const spotOf = b => { const i = (b.closest('[data-row]') || b).dataset; return i.row || i.i ? { s: rows[+(i.row || i.i)], act: b.dataset.act } : i.opt ? { opt: i.opt } : { hex: (offers[+i.o] || {}).hex }; };
  const spotNow = w => {
    if (w.opt) return $(`[data-opt="${w.opt}"]`, list);
    if (!w.s) return $(`[data-o="${offers.findIndex(p => p.hex === w.hex)}"]`, list);
    const n = rows.findIndex(x => x.kind === w.s.kind && x.keys.some(k => w.s.keys.includes(k)));
    return $(`[data-row="${n}"] [data-act="${w.act}"]`, list) || $(`[data-row="${n}"] [data-act], [data-i="${n}"]`, list);
  };
  let drawn = '';
  const draw = async force => {
    const src = await load(force), pal = palette(src);
    const a = document.activeElement, was = a && a !== list && list.contains(a) ? spotOf(a) : null;
    rows = merge(src.filter(s => !isEntry(s) || hasOwn(s))); // an entry that shows its category's or calendar's colour has none of its own
    // what the picker offers: most used first, then name, colour; a row recolours everything of its colour
    offers = pal.map(p => { const own = p.src.filter(s => !isEntry(s) || hasOwn(s)); return { ...p, text: srcText(own.length ? own : p.src) }; }).sort((a, b) => b.src.length - a.src.length || coll.compare(a.text, b.text) || byHue(a.hex, b.hex));
    const row = (s, i) => {
      const sw = `<span class="swatch" style="background:${s.hex}"><svg class="ico" aria-hidden="true"><use href="${practical.sprite}#${ICON[s.kind]}"/></svg></span>`;
      const name = VAR[s.kind] ? kindText(s.kind) : s.name || '–';
      const sub = VAR[s.kind] ? (s.color ? tr('js-color-own') : tr('js-color-std')) : s.cal ? tr('js-color-src', { kind: kindText('calendar'), name: s.cal }) + (s.editable ? '' : ' · ' + tr('js-color-ro')) : s.kind.startsWith('category') ? tr('js-color-in-rule') : '';
      const n = s.keys.length > 1 ? `<span class="badge" title="${esc(tr('js-color-count', { n: s.keys.length }))}">${s.keys.length}×</span>` : '';
      if (isEntry(s)) {
        // an entry's row: its hits, its colour, and the bin that takes the colour away; a read-only one shows its hits
        const b = (act, icon, text) => `<button type="button" class="btn icon-btn" data-act="${act}" title="${esc(text)}" aria-label="${esc(text)}: ${esc(name)}">${ico(icon)}</button>`;
        return `<div class="cell own" data-row="${i}">${sw}<span>${esc(name)}<span class="sub">${esc(sub)}</span></span><span class="val cat-acts">`
          + `<button type="button" class="btn cat-n" data-act="search" title="${esc(tr('js-cat-search'))}" aria-label="${esc(tr('js-cat-search'))}: ${esc(name)}, ${esc(tr('js-color-count', { n: s.keys.length }))}">${ico('search')}<span>${s.keys.length}</span></button>`
          + (s.editable ? b('edit', 'pencil', tr('js-color-edit')) + b('delete', 'trash', tr('js-color-del')) : '') + `<code>${s.hex}</code><span class="chev" aria-hidden="true">›</span></span></div>`;
      }
      const body = `${sw}<span>${esc(name)}<span class="sub">${esc(sub)}</span></span><span class="val">${n}<code>${s.hex}</code><span class="chev">›</span></span>`;
      if (!s.editable) return `<div class="cell">${body.replace('<span class="chev">›</span>', '')}</div>`;
      return `<button type="button" class="cell link" data-i="${i}">${body}</button>`;
    };
    const group = k => { const idx = rows.map((s, i) => [s, i]).filter(([s]) => s.kind === k || (k === 'holiday' && s.kind === 'school'));
      if (k !== 'holiday') idx.sort((x, y) => order(x[0], y[0]));
      return idx.length ? `<div class="label">${esc(tr('js-color-g-' + k))}</div><div class="group">${idx.map(([s, i]) => row(s, i)).join('')}</div>` : ''; };
    const html = BLOCKS.map(([view, kinds]) => { const inner = kinds.map(group).join('');
        return inner && view ? `<div class="cfo-block"><h2>${esc(tr('js-cfo-block-' + view))}</h2><button type="button" class="cfo-opt" data-opt="${view}">✦ ${esc(tr('js-cfo-btn'))}</button></div>${inner}` : inner; }).join('')
      + `<div class="label">${esc(tr('js-color-g-offer', { n: pal.length }))}</div><div class="group">${offers.map((p, i) => { const body = `<span class="swatch" style="background:${p.hex}"></span><span>${esc(p.text)}</span><span class="val"><code>${p.hex}</code>`;
        return p.src.some(x => x.editable) ? `<button type="button" class="cell link" data-o="${i}">${body}<span class="chev">›</span></span></button>` : `<div class="cell">${body}</span></div>`; }).join('')}</div>`;
    if (html === drawn) return; // the same list: the focus, an open question's way back to it and the scroll stay
    list.innerHTML = drawn = html;
    const v = $('#v-colors'); if (v) v.textContent = pal.length;
    if (was) { const b = spotNow(was); if (b) b.focus({ preventScroll: true }); }
  };
  let offers = [], looking = false;
  // one element's colour: collections, events and tasks through /api/colors, a category into its rule
  // (the setting keeps its mode), a holiday colour into its prefs field (autosave)
  const setOne = async (kind, key, v) => {
    const vr = VAR[kind];
    if (vr) { const f = field(vr[0]); f.value = v; themeVar(vr[1], v); f.dispatchEvent(new Event('change', { bubbles: true })); return true; }
    if (!v && (kind === 'calendar' || kind === 'addressbook')) { const s = rows.find(x => x.kind === kind && x.key === key); if (!s || !parentOf(s)) return false; v = parentOf(s).hex; } // a share: the owner's again
    const r = practical.tell(await (kind.startsWith('category') ? putRule(kind === 'category' ? 'event' : 'task', key, v) : put(kind, key, v)));
    if (!r.ok) return false;
    if (kind.startsWith('category')) return r.data; // the rule
    if (kind === 'calendar' || kind === 'addressbook') syncPage(kind, key, v);
    return true;
  };
  // the entries of a row get colour `v` ('': they inherit again), as one change in the history
  const setRow = async (s, v) => {
    if (s.keys.length === 1) { const r = practical.tell(await put(s.kind, s.key, v)); if (r.ok) toast(settingsSaved()); return r.ok; }
    const r = practical.tell(await practical.send('/api/colors/batch', 'POST', { name: s.name, changes: s.keys.map(key => ({ kind: s.kind, key, color: v })) })); if (!r.ok) return false;
    toast([tr('js-cat-done-' + s.kind, { n: r.data.count }), r.data.failed ? tr('js-cfo-failed', { n: r.data.failed }) : ''].filter(Boolean).join(' '), !!r.data.failed);
    return true;
  };
  // the bin asks, then the focus goes to the next row (or the one before)
  const dropRow = async s => {
    const p = parentRow(s), n = s.keys.length;
    const q = [tr('js-color-del-q-' + s.kind, { n, name: s.name || '–' }), tr('js-color-del-then', { src: p.text }), s.seen ? tr('js-color-del-seen') : ''].filter(Boolean).join(' ');
    if (!await askYesNo(q, tr('js-color-del-yes'), tr('js-cat-cancel'), false, 'trash')) return;
    const all = $$('.cell.own', list), at = all.findIndex(x => rows[+x.dataset.row].keys.includes(s.key)); // redrawn since, maybe: found by its entry
    if (!await setRow(s, '')) { await draw(true); return; }
    await draw(true);
    const now = $$('.cell.own', list), next = now[Math.min(Math.max(at, 0), now.length - 1)]; (next ? $('[data-act="delete"]', next) || $('[data-act]', next) : $('.back', page)).focus();
  };
  list.addEventListener('click', e => {
    const act = e.target.closest('[data-act]');
    if (act) {
      const s = rows[+act.closest('[data-row]').dataset.row];
      if (act.dataset.act === 'search') { if (practical.searchAll) { const at = spotOf(act); if (!looking) { looking = true; practical.searchText(s).finally(() => { looking = false; }).then(v => practical.searchAll(v, () => spotNow(at) || $('.back', page))); } } }
      else if (act.dataset.act === 'delete') dropRow(s);
      else open(act, { title: s.name || '–', sub: kindText(s.kind) + (s.keys.length > 1 ? ' · ' + tr('js-color-count', { n: s.keys.length }) : ''), what: label(s), value: s.color, inherit: parentRow(s), self: { kind: s.kind, keys: s.keys }, onDelete: () => dropRow(s), onPick: async v => { if (await setRow(s, v)) s.color = v; draw(true); } });
      return;
    }
    const v = e.target.closest('button[data-opt]'); if (v) return optimise(v.dataset.opt);
    const o = e.target.closest('button[data-o]');
    if (o) {
      // a colour of the offer: every element that carries it gets the new one (read-only ones stay)
      const p = offers[+o.dataset.o], els = p.src.filter(x => x.editable);
      open(o, { title: p.text, sub: tr('js-color-count', { n: els.length }), what: p.text, value: p.hex, inherit: null, self: { list: p.src }, onPick: async v => {
        let n = 0; for (const x of els) { if (!await setOne(x.kind, x.key, v)) break; n++; }
        if (n === els.length) toast(tr('js-color-changed', { n })); draw(true);
      } });
      return;
    }
    const b = e.target.closest('button[data-i]'); if (!b) return;
    const s = rows[+b.dataset.i], vr = VAR[s.kind];
    const inherit = parentRow(s);
    const title = vr ? kindText(s.kind) : s.name || '–';
    open(b, { title, sub: kindText(s.kind) + (s.keys.length > 1 ? ' · ' + tr('js-color-count', { n: s.keys.length }) : ''), what: vr ? title : label(s), value: s.color, inherit, self: { kind: s.kind, keys: s.keys }, onPick: async v => {
      if (vr) await setOne(s.kind, s.key, v);
      else {
        // a merged row changes all its elements
        let done; for (const key of s.keys) if (!(done = await setOne(s.kind, key, v))) { draw(true); return; }
        toast(settingsSaved());
        // entries inherit the rule's colour; asked only for those that carry the old one written into them (a lock covers them)
        if (s.kind.startsWith('category') && s.color && s.color !== v && done.when.color.mode !== 'lock') await recolor(s.kind === 'category' ? 'event' : 'task', s.key, s.color, v);
      }
      s.color = v; draw(true);
    } });
  });
