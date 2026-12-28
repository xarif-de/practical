// js/cat-pick.js — app.js part (classic script, before the editor and bulk.js): the category input both editors share, the
// single entry's (js/editor/categories.js) and the one for many (js/bulk.js): the same names, the same suggestions, the same keys
/* practical.catIndex(scope 'event' | 'task') → a promise of every category there is [{ name, count, rule }], also those no entry
   carries yet (GET /api/categories); one request however often it is asked for, a failed one is asked again next time;
   catIndexStale(): the next call asks again.
   practical.catTags(index, has) → the tags of the 24 most used ones not chosen yet ([data-cat-add]).
   practical.catPick(input, { index() → the list or a promise of it, has(name), add(name), blur }) wires the text field: a list
   under it while typing (an existing one, or a new name), Enter takes the first existing one that fits, else the name typed;
   a comma takes the name; `blur`: leaving the field takes it too. Returns { open, close() }. */
(function () {
  const P = window.practical, { esc, ico } = P, cache = {};
  P.catIndex = scope => cache[scope] || (() => { const p = cache[scope] = P.req('/api/categories?scope=' + scope).then(r => { if (r.ok) return r.data; if (cache[scope] === p) delete cache[scope]; return []; }); return p; })();
  P.catIndexStale = () => { for (const k in cache) delete cache[k]; };
  document.addEventListener('rustical:change', P.catIndexStale);
  P.catTags = (index, has) => index.filter(c => !has(c.name)).slice(0, 24).map(c => `<button class="ct-tag" type="button" data-cat-add="${esc(c.name)}">${esc(c.name)}${c.count ? ` <small>${c.count}</small>` : ''}${c.rule ? ` ${ico('tag')}` : ''}</button>`).join('');
  P.catPick = (input, o) => {
    let pop = null;
    const clean = () => input.value.replace(/,/g, '').trim(), same = (a, b) => a.toLowerCase() === b.toLowerCase();
    const close = () => { if (pop) { pop.remove(); pop = null; } };
    const take = v => { close(); input.value = ''; if (v) o.add(v); };
    input.addEventListener('input', async () => {
      const q = clean(); close(); if (!q) return;
      const all = await o.index(); if (clean() !== q || !input.isConnected) return;
      close(); // an older answer's
      const low = q.toLowerCase(), hits = all.filter(c => c.name.toLowerCase().includes(low) && !o.has(c.name)).sort((a, b) => same(b.name, q) - same(a.name, q)).slice(0, 5);
      const h = hits.map(c => `<button type="button" class="ct-hit" data-v="${esc(c.name)}">${esc(c.name)}<small>${esc(tr('js-cat-existing'))}${c.count ? ' · ' + c.count : ''}</small></button>`).join('') + (all.some(c => same(c.name, q)) || o.has(q) ? '' : `<button type="button" class="ct-hit new" data-v="${esc(q)}">${esc(tr('js-cat-create', { name: q }))}</button>`);
      if (!h) return;
      pop = document.createElement('div'); pop.className = 'rrpop'; pop.innerHTML = h; document.body.appendChild(pop); P.placeUnder(pop, input);
      pop.addEventListener('mousedown', e => e.preventDefault());
      pop.addEventListener('click', e => { const b = e.target.closest('[data-v]'); if (b) take(b.dataset.v); });
    });
    input.addEventListener('keydown', e => {
      if (e.key === 'Escape') { close(); return; }
      if (e.key !== 'Enter' && e.key !== ',') return;
      if (e.ctrlKey || e.metaKey) { if (o.blur && clean()) take(clean()); return; } // the dialog's Save: the name goes along
      e.preventDefault(); const first = e.key === 'Enter' && pop && pop.querySelector('.ct-hit:not(.new)'); take(first ? first.dataset.v : clean());
    });
    input.addEventListener('blur', () => { setTimeout(close, 150); if (o.blur && clean()) take(clean()); });
    return { get open() { return !!pop; }, close };
  };
})();
