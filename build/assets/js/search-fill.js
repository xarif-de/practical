// js/search-fill.js — app.js part (classic script, before search.js): practical.searchFill, the search field's filter
// button and the completion of a filter's value; used by the top bar and the "all results" dialog
/* searchFill(input, o) puts a button at the field's right end that inserts the words the search understands
   (domain::search::query: `termin:` / `kontakt:` / `aufgabe:`, `category:`, `source:`, `title:`, `color:`) and, while the
   caret stands in the value of a category, source or colour, lists the values there are (GET /api/search/values, kept 60 s), narrowed by what is typed.
   o.change(): the text changed by a pick; o.shown(on): the list opened or closed (the caller hides its own drop-down).
   ↑/↓ walk the list, Enter or Tab takes the marked row, Escape closes it. The keydown listener must see a key before the
   caller's: call this first. Returns { open(), close() }.
   practical.searchText({ kind, name, hex, keys }) → a promise of the search that finds exactly the entries `keys` of that title
   and own colour (a colours-page row): its text says all of it. practical.fold: the server's fold (domain::search::fold). */
(function () {
  const P = window.practical, { esc, ico } = P;
  const FOLD = { 'ß': 'ss', 'æ': 'ae', 'œ': 'oe', 'ø': 'o', 'ł': 'l' };
  const foldc = P.foldc = c => FOLD[c] ?? c.normalize('NFD').replace(/[\u0300-\u036f]/g, '');
  const fold = P.fold = s => [...String(s).toLowerCase()].map(foldc).join('');
  const CAT = /^(categor(y|ies|ie|ia|ias)|kategorien?)$/, SRC = /^(sources?|quellen?|origen(es)?)$/, COL = /^(colou?rs?|farben?|couleurs?|colores)$/;
  const KINDS = ['event', 'contact', 'task'];
  // the kind words of every UI language (query.rs split_scope)
  const SCOPES = { event: ['termin', 'termine', 'event', 'events', 'evenement', 'evenements', 'evento', 'eventos'], contact: ['kontakt', 'kontakte', 'contact', 'contacts', 'contacto', 'contactos', 'person', 'personen'], task: ['aufgabe', 'aufgaben', 'task', 'tasks', 'todo', 'tache', 'taches', 'tarea', 'tareas'] };
  const HEAD = /^\s*([^\s:"]+)\s*:\s*/;
  const scopeOf = v => { const m = HEAD.exec(v), w = m && fold(m[1]); return m ? KINDS.find(k => SCOPES[k].includes(w)) || null : null; };
  let got = null, at = 0;
  const load = () => { if (!got || Date.now() - at > 60000) { at = Date.now(); const p = got = P.req('/api/search/values').then(r => { if (r.ok) return r.data; if (got === p) got = null; return null; }); } return got; };
  P.searchValuesStale = () => { got = null; };
  // a filter's value: quoted where it has a space; a quote ends it, so none stays inside
  const quoted = v => /\s/.test(v) ? `"${v.replace(/"/g, '')}"` : v;
  P.searchText = async ({ kind, name, hex, keys }) => {
    const homes = new Set(keys.map(k => k.split('/', 2).join('/'))), d = await load();
    const src = [...homes].map(h => ((d && d.sources.find(s => s.key === h)) || {}).full).filter(Boolean);
    return [`${tr('js-search-w-' + kind)}:`, `title:"${(name || '').replace(/"/g, '').replace(/\s+/g, ' ').trim()}"`, ...src.map(s => 'source:' + quoted(s)), 'color:' + hex].join(' ');
  };
  let n = 0;
  P.searchFill = (inp, o) => {
    const box = inp.parentElement, id = `sfill-${++n}`;
    const b = document.createElement('button'); b.type = 'button'; b.className = 'kwb'; b.title = tr('js-search-ins'); b.setAttribute('aria-label', b.title); b.setAttribute('aria-expanded', 'false'); b.setAttribute('aria-controls', id); b.innerHTML = ico('plus');
    const pop = document.createElement('div'); pop.className = 'sres kwpop'; pop.id = id; pop.hidden = true; pop.setAttribute('role', 'listbox'); pop.setAttribute('aria-label', b.title);
    box.append(b, pop);
    const list0 = inp.getAttribute('aria-controls');
    let its = [], s = -1, mode = '', seq = 0;
    const close = () => { seq++; if (pop.hidden) return; pop.hidden = true; mode = ''; b.setAttribute('aria-expanded', 'false'); inp.setAttribute('aria-controls', list0); inp.removeAttribute('aria-activedescendant'); inp.setAttribute('aria-expanded', 'false'); if (o.shown) o.shown(false); };
    const mark = (i, scroll = true) => { s = i; pop.querySelectorAll('.r').forEach((r, k) => { r.classList.toggle('on', k === i); r.setAttribute('aria-selected', String(k === i)); if (k === i) { inp.setAttribute('aria-activedescendant', r.id); if (scroll) r.scrollIntoView({ block: 'nearest' }); } }); };
    const show = (h, m) => { pop.innerHTML = h; const was = pop.hidden; pop.hidden = false; mode = m; b.setAttribute('aria-expanded', String(m === 'kw')); inp.setAttribute('aria-controls', id); inp.setAttribute('aria-expanded', 'true'); inp.removeAttribute('aria-activedescendant'); if (its.length) mark(0); if (was && o.shown) o.shown(true); };
    const row = (it, inner, cls = '') => { its.push(it); return `<div class="r${cls}" role="option" aria-selected="false" id="${id}-${its.length - 1}" data-i="${its.length - 1}">${inner}</div>`; };
    const group = (k, head, rows) => rows && `<div role="group" aria-labelledby="${id}-g${k}"><h5 role="presentation" id="${id}-g${k}">${esc(head)}</h5>${rows}</div>`;
    function menu() {
      seq++; its = [];
      const word = (w, icon, label, sub, v) => row({ w, v }, `<span class="ic">${ico(icon)}</span><b>${esc(label)}</b>${sub ? `<small>${esc(sub)}</small>` : ''}<code>${esc(w)}:</code>`, sub ? '' : ' one');
      show(group('kw', tr('js-search-ins'), KINDS.map(k => word(tr('js-search-w-' + k), { event: 'calendar', contact: 'contacts', task: 'tasks' }[k], tr('js-search-ins-' + k))).join('')
        + word('category', 'tag', tr('js-search-ins-cat'), '', true) + word('source', 'layers', tr('js-search-ins-src'), tr('js-search-ins-src-sub'), true)
        + word('title', 'pencil', tr('js-search-ins-title'), tr('js-search-ins-title-sub'), true) + word('color', 'palette', tr('js-search-ins-color'), tr('js-search-ins-color-sub'), true)), 'kw');
    }
    // the filter whose value the caret stands in: { what 'cat' | 'src' | 'col', part (typed so far, folded), from, at }
    function ctx() {
      const c = inp.selectionStart ?? inp.value.length, m = /(^|\s)([^\s:"]+):(?:"([^"]*)|([^\s"]*))$/.exec(inp.value.slice(0, c)); if (!m) return null;
      const w = fold(m[2]), what = CAT.test(w) ? 'cat' : SRC.test(w) ? 'src' : COL.test(w) ? 'col' : null; if (!what) return null;
      const typed = m[3] != null ? m[3] : m[4]; return { what, part: fold(typed), from: c - typed.length - (m[3] != null ? 1 : 0), at: c };
    }
    async function values() {
      const mine = ++seq; if (!ctx()) { if (mode === 'val') close(); return; }
      const d = await load(), c = ctx(); if (mine !== seq) return;
      if (!d || !c || document.activeElement !== inp) { close(); return; }
      const kind = scopeOf(inp.value), starts = v => { const f = fold(v); return f.startsWith(c.part) || f.split(/[^\p{L}\p{N}]+/u).some(w => w.startsWith(c.part)); };
      const num = x => kind ? x[kind] : x.event + x.task + x.contact;
      its = []; let h = '';
      if (c.what === 'col') h = group('col', tr('js-search-v-col'), d.colors.map(x => ({ ...x, contact: 0 })).filter(x => num(x) && x.hex.includes(c.part)).slice(0, 100).map(x => row({ val: x.hex, c }, `<span class="sw" style="--c:${esc(x.hex)}"></span><b>${esc(x.hex)}</b><span class="cnt">${num(x)}</span>`, ' one')).join(''));
      else if (c.what === 'cat') h = group('cat', tr('js-search-v-cat'), d.categories.filter(x => num(x) && starts(x.name)).slice(0, 100).map(x => row({ val: x.name, c }, `<span class="ic">${ico('tag')}</span><b>${esc(x.name)}</b><span class="cnt">${num(x)}</span>`, ' one')).join(''));
      else for (const book of [false, true]) {
        if (kind && (kind === 'contact') !== book) continue;
        h += group(book ? 'ab' : 'cal', tr(book ? 'js-search-v-ab' : 'js-search-v-cal'), d.sources.filter(x => x.book === book && starts(x.full)).map(x => { const sub = [x.label, x.read_only ? tr('js-search-v-ro') : ''].filter(Boolean).join(', '); return row({ val: x.full, c }, `<span class="sw" style="--c:${esc(x.color)}"></span><b>${esc(x.name)}${sub ? ` <small>${esc(sub)}</small>` : ''}</b><span class="cnt">${num(x)}</span>`, ' one'); }).join(''));
      }
      show(h || `<div class="none">${esc(tr('js-search-v-none'))}</div>`, 'val');
    }
    const put = (v, caret) => { inp.value = v; inp.focus(); inp.setSelectionRange(caret, caret); };
    function take(i) {
      const it = its[i], v = inp.value; if (!it) return;
      if (it.w) {
        if (it.v) { const quote = it.w === 'title', t = v.trimEnd() + (v.trim() ? ' ' : '') + it.w + (quote ? ':""' : ':'); put(t, t.length - (quote ? 1 : 0)); close(); values(); return; }
        const t = it.w + ': ' + (scopeOf(v) ? v.replace(HEAD, '') : v).trimStart(); put(t, t.length); close(); o.change(); return; // one kind at a time, in front (split_scope)
      }
      // the value whole, quoted where it has a space; what is left of the old value behind the caret goes
      const q = quoted(it.val), rest = v.slice(it.c.at).replace(v[it.c.from] === '"' ? /^[^"]*"?/ : /^[^\s]*/, '').trimStart(), t = v.slice(0, it.c.from) + q + ' ';
      put(t + rest, t.length); close(); o.change();
    }
    b.addEventListener('mousedown', e => e.preventDefault());
    b.addEventListener('click', () => { if (mode === 'kw') { close(); return; } if (document.activeElement !== inp) inp.focus(); menu(); });
    pop.addEventListener('mousedown', e => e.preventDefault());
    pop.addEventListener('click', e => { const r = e.target.closest('[data-i]'); if (r) take(+r.dataset.i); });
    pop.addEventListener('mousemove', e => { const r = e.target.closest('[data-i]'); if (r && +r.dataset.i !== s) mark(+r.dataset.i, false); });
    inp.addEventListener('input', () => { if (mode === 'kw') close(); values(); });
    inp.addEventListener('click', values);
    inp.addEventListener('blur', () => setTimeout(() => { if (document.activeElement !== inp && document.activeElement !== b) close(); }, 120));
    inp.addEventListener('keydown', e => {
      if (pop.hidden) return;
      const k = its.length;
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { if (k) mark((s + (e.key === 'ArrowDown' ? 1 : k - 1)) % k); }
      else if ((e.key === 'Enter' || (e.key === 'Tab' && !e.shiftKey)) && k) take(s);
      else if (e.key === 'Escape') close();
      else return;
      e.preventDefault(); e.stopImmediatePropagation();
    });
    return { get open() { return !pop.hidden; }, close };
  };
})();
