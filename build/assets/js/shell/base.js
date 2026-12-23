// js/shell/base.js — the shell IIFE starts here (src/bundle.rs: its parts share one function scope): dev reload, sticky header, .seg, ask/askYesNo, toast,
// colour scheme, confirmations, clipboard; window.segPress ask askYesNo askText askRich askCals toast applyScheme
  const { $, $$, ico } = practical;

  // development only (body[data-dev]): reload after a rebuild (new boot id) or an asset edit
  if (document.body.dataset.dev) {
    let boot = sessionStorage.devBoot; const connect = () => {
      const es = new EventSource('/dev/reload');
      es.addEventListener('boot', ev => { if (boot && boot !== ev.data) location.reload(); boot = sessionStorage.devBoot = ev.data; });
      es.addEventListener('reload', () => location.reload());
      es.onerror = () => { es.close(); setTimeout(connect, 700); };
    };
    connect();
  }

  // fixed page header: the toolbar sticks under the topbar, sidebars under both — measured heights
  // (both bars wrap on narrow screens; the calendar toolbar is replaced with every fragment swap)
  const setBars = () => { const st = document.documentElement.style, tb = $('.topbar'), tl = $('.toolbar'); if (tb) st.setProperty('--topbar-h', tb.offsetHeight + 'px'); if (tl) st.setProperty('--toolbar-h', tl.offsetHeight + 'px'); };
  if ('ResizeObserver' in window) {
    const ro = new ResizeObserver(setBars);
    // re-observed only when the toolbar element itself is another one (a fragment swap): its size changes are the ResizeObserver's
    let tl0;
    const watch = () => { tl0 = $('.toolbar'); ro.disconnect(); ['.topbar', '.toolbar'].forEach(s => { const e = $(s); if (e) ro.observe(e); }); setBars(); };
    watch(); const mainEl = $('.main'); if (mainEl) new MutationObserver(() => { if ($('.toolbar') !== tl0) watch(); }).observe(mainEl, { childList: true, subtree: true });
  } else { setBars(); addEventListener('resize', setBars); }

  /* segmented switch (`.seg`): exactly one button pressed. Every page switches through this one
     function — the look keys on aria-pressed="true", so a bare attribute ("") shows nothing */
  /* a minimal yes/no question over the page (the editor dialog's backdrop). Resolves true for "yes", false for
     "no"; Escape and a click on the backdrop resolve null (also a "no"; the conflict question tells it apart:
     back to the editing). "Yes" has the focus, so Enter confirms.
     `modal`: the backdrop does not answer — a question whose "no" still changes something (a stray click
     must not decide it); Escape stays the explicit "no". `danger`: "yes" is red, with that symbol (askDelete: trash). */
  window.askYesNo = (text, yes, no, modal, danger) =>
    askBox(text, practical.dbtn('second', 'x', no, 'data-a="0"', 'Esc') + practical.dbtn('btn-primary' + (danger ? ' danger' : ''), danger || 'check', yes, 'data-a="1"', '↵'), modal).then(v => v === null ? null : v === '1');
  /* the same box with a choice of named answers ([[value, label]…]: the first is the main one, rightmost, with the
     focus; the others rare, on the left) and a cancel: resolves the chosen value, null for cancel, Escape and (unless
     `modal`) the backdrop */
  window.askChoice = (text, choices, cancel, modal) => askBox(text, choices.slice(1).map(([v, t]) => practical.dbtn('ghost', 'forward', t, `data-a="${practical.esc(v)}"`)).join('') + '<span class="grow"></span><i class="dsep"></i>'
    + practical.dbtn('second', 'x', cancel, 'data-a=""', 'Esc') + (choices.length ? practical.dbtn('btn-primary', 'check', choices[0][1], `data-a="${practical.esc(choices[0][0])}"`, '↵') : ''), modal).then(v => v || null);
  /* a question with one text field, prefilled with `value` (a rename): resolves the trimmed text, null for cancel,
     Escape and the backdrop; "yes" stays off while the field is empty or unchanged. Enter confirms. */
  window.askText = (text, value, yes, no) => new Promise(done => {
    const d = document.createElement('div');
    d.className = 'ask'; d.setAttribute('role', 'dialog'); d.setAttribute('aria-modal', 'true');
    d.innerHTML = `<form class="ask-box"><label class="ask-type"><span></span><input type="text" autocomplete="off" maxlength="80"></label><div class="ask-acts dlg-acts">${practical.dbtn('second', 'x', no, 'data-a="0"', 'Esc')}${practical.dbtn('btn-primary', 'check', yes, 'data-a="1"', '↵')}</div></form>`;
    d.querySelector('span').textContent = text; d.setAttribute('aria-label', text);
    const inp = d.querySelector('input'), ok = d.querySelector('.btn-primary'), prev = document.activeElement;
    inp.value = value; const sync = () => { ok.disabled = !inp.value.trim() || inp.value.trim() === value.trim(); }; sync(); inp.oninput = sync;
    const end = v => { removeEventListener('keydown', key, true); d.remove(); if (prev && prev.focus) prev.focus(); done(v); };
    const key = e => { if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); end(null); } };
    addEventListener('keydown', key, true);
    // Enter in the one field submits the form (implicit submission)
    d.querySelector('form').onsubmit = e => { e.preventDefault(); if (!ok.disabled) end(inp.value.trim()); };
    d.addEventListener('click', e => { if (e.target.closest('[data-a="1"]')) { if (!ok.disabled) end(inp.value.trim()); } else if (e.target.closest('[data-a="0"]') || e.target === d) end(null); });
    document.body.appendChild(d); inp.focus(); inp.select();
  });
  /* the yes/no box with markup under the question (`html`, escaped by the caller): a comparison to confirm */
  window.askRich = (text, html, yes, no) =>
    askBox(text, practical.dbtn('second', 'x', no, 'data-a="0"', 'Esc') + practical.dbtn('btn-primary', 'check', yes, 'data-a="1"', '↵'), true, html).then(v => v === '1');
  // a view rule as the category dialogs name it: "Year view: Holiday"
  practical.viewRule = v => tr('js-cp-view-' + v.view, { rule: v.label });
  /* a choice of calendars (settings "Kategorien": rename, delete; a category colour's recolour): `rows` [{key, name,
     by, color, section, count, affects, affects_hidden}] (GET /api/categories/where) as checkboxes — own ones (groups'
     included) ticked, write shares not, read-only ones shown dimmed and never ticked; `field` (a rename) adds the name field
     above; `note(rows ticked)` is the line under the list, followed by the warning that a ticked write share's change
     cannot be undone. `views` (a delete) [{id, view, label, color, others, at}] (GET /api/categories/views) is a second
     list: the view rules to take the category `cat` out of, ticked while no calendar the rule covers (`at`) keeps the
     category, until the user ticks one by hand. Resolves { cals, views, value } or null (cancel, Escape). "Yes"
     stays off while no calendar is ticked (unless there are only view rules to choose) or the field is empty or unchanged. */
  window.askCals = ({ text, rows, field, yes, no, danger, note, views = [], cat }) => new Promise(done => {
    const h = practical.esc, d = document.createElement('div');
    d.className = 'ask'; d.setAttribute('role', 'dialog'); d.setAttribute('aria-modal', 'true'); d.setAttribute('aria-label', text);
    const row = r => { const ro = r.section === 'read'; return `<label class="cp-row${ro ? ' ro' : ''}"><input type="checkbox" value="${h(r.key)}"${!ro && r.section === 'own' ? ' checked' : ''}${ro ? ' disabled' : ''}><i class="cp-dot" style="background:${h(r.color)}"></i><span class="cp-name">${h(r.name)}<small>${h(r.section === 'own' && r.by ? tr('js-cp-group', { by: r.by }) : tr('js-cp-' + r.section, { by: r.by || '' }))}</small></span><span class="cp-n">${r.count}</span></label>`; };
    const vrow = v => `<label class="cp-row"><input type="checkbox" value="${h(v.id)}"><i class="cp-dot"${v.color ? ` style="background:${h(v.color)}"` : ''}></i><span class="cp-name">${h(practical.viewRule(v))}<small></small></span></label>`;
    const vhint = (v, on) => !on ? tr('js-cp-view-stay') : v.others.length ? tr('js-cp-view-keep', { cat, others: v.others.join(', ') }) : tr('js-cp-view-drop');
    d.innerHTML = `<form class="ask-box cp"><p class="cp-q"></p>${field ? `<label class="ask-type"><span>${h(field.label)}</span><input type="text" autocomplete="off" maxlength="80"></label>` : ''}<div class="cp-list" role="group" aria-label="${h(tr('js-cp-cals'))}">${rows.map(row).join('')}</div>${views.length ? `<p class="cp-h">${h(tr('js-cp-views'))}</p><div class="cp-list cp-views" role="group" aria-label="${h(tr('js-cp-views'))}">${views.map(vrow).join('')}</div>` : ''}<div class="cp-note" aria-live="polite"></div><div class="ask-acts dlg-acts">${practical.dbtn('second', 'x', no, 'data-a="0"', 'Esc')}${practical.dbtn('btn-primary' + (danger ? ' danger' : ''), danger || 'check', yes, 'data-a="1"', '↵')}</div></form>`;
    d.querySelector('.cp-q').textContent = text;
    const inp = d.querySelector('.ask-type input'), ok = d.querySelector('.btn-primary'), prev = document.activeElement;
    const vlist = d.querySelector('.cp-views'), byHand = new Set();
    const ticked = () => [...d.querySelector('.cp-list').querySelectorAll('input:checked')].map(i => rows.find(r => r.key === i.value));
    // a write share's change is its owner's: the user's history cannot undo it (history::undo acts on own and group collections)
    const noUndo = t => { const by = [...new Set(t.filter(r => r.section === 'write').map(r => r.by || ''))]; return by.length ? tr('js-cp-noundo', { names: by.join(', ') }) : ''; };
    const sync = () => { const t = ticked(); let gone = false;
      if (vlist) vlist.querySelectorAll('input').forEach((i, n) => { if (!byHand.has(i)) i.checked = views[n].at.every(k => t.some(r => r.key === k)); gone ||= i.checked; i.closest('label').querySelector('small').textContent = vhint(views[n], i.checked); });
      // the user's history takes view rules back with the events of their own collections only
      const viewsNoUndo = gone && !t.some(r => r.section === 'own') ? tr('js-cp-views-noundo') : '';
      ok.disabled = (!t.length && !(views.length && !rows.length)) || (inp && (!inp.value.trim() || inp.value.trim() === field.value.trim())); d.querySelector('.cp-note').textContent = [note ? note(t) : '', noUndo(t), viewsNoUndo].filter(Boolean).join(' '); };
    if (vlist) vlist.onchange = e => { byHand.add(e.target); sync(); };
    if (inp) { inp.value = field.value; inp.oninput = sync; }
    d.querySelector('.cp-list').onchange = sync; sync();
    const end = v => { removeEventListener('keydown', key, true); d.remove(); if (prev && prev.focus) prev.focus(); done(v); };
    const key = e => { if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); end(null); } };
    const go = () => { if (!ok.disabled) end({ cals: ticked().map(r => r.key), views: vlist ? [...vlist.querySelectorAll('input:checked')].map(i => i.value) : [], value: inp ? inp.value.trim() : null }); };
    addEventListener('keydown', key, true);
    d.querySelector('form').onsubmit = e => { e.preventDefault(); go(); };
    d.addEventListener('click', e => { if (e.target.closest('[data-a="1"]')) go(); else if (e.target.closest('[data-a="0"]') || e.target === d) end(null); });
    document.body.appendChild(d); if (inp) { inp.focus(); inp.select(); } else (ok.disabled ? d.querySelector('.cp-row input:not(:disabled)') || ok : ok).focus();
  });
  const askBox = (text, acts, modal, html) => new Promise(done => {
    const d = document.createElement('div');
    d.className = 'ask'; d.setAttribute('role', 'alertdialog'); d.setAttribute('aria-modal', 'true');
    d.innerHTML = `<div class="ask-box"><p></p>${html || ''}<div class="ask-acts dlg-acts">${acts}</div></div>`;
    d.querySelector('p').textContent = text; d.setAttribute('aria-label', text); // the question names the dialog
    const prev = document.activeElement;
    const end = v => { removeEventListener('keydown', key, true); d.remove(); if (prev && prev.focus) prev.focus(); done(v); };
    const key = e => { if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); end(null); } };
    addEventListener('keydown', key, true);
    d.addEventListener('click', e => { const b = e.target.closest('[data-a]'); if (b) end(b.dataset.a); else if (e.target === d && !modal) end(null); });
    document.body.appendChild(d);
    d.querySelector('.btn-primary').focus();
  });

  /* Ctrl/⌘ Enter = the main button of the dialog on top (the rightmost one of the last visible .dlg-acts: a question
     is appended after the dialog it asks over), as its key hint says; the hint names the Mac's key or Ctrl elsewhere */
  const shown = sel => [...document.querySelectorAll(sel)].filter(x => !x.disabled && x.getClientRects().length).pop();
  addEventListener('keydown', e => {
    if (!(e.metaKey || e.ctrlKey) || e.altKey || e.defaultPrevented) return;
    if (e.key === 'Enter') { const b = shown('.dlg-acts[data-over] .dbtn.btn-primary') || shown('.dlg-acts .dbtn.btn-primary'); if (b) { e.preventDefault(); b.click(); } }
    /* Ctrl/⌘ Backspace (or Delete) = the dialog's delete button, which asks first; in a text field the keys keep deleting text */
    else if ((e.key === 'Backspace' || e.key === 'Delete') && !e.target.closest('input, textarea, select, [contenteditable=""], [contenteditable=true]') && !document.querySelector('.ask')) {
      const b = shown('.dlg-acts .dbtn[data-del]'); if (b) { e.preventDefault(); b.click(); }
    }
  });
  document.documentElement.classList.toggle('mac', /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent)); // css/dialog-buttons.css: ⌘ or Ctrl in a key hint

  // the app's own question instead of confirm(): same look everywhere, and a browser that
  // suppresses native dialogs (automation, some embedded views) cannot swallow a delete
  window.ask = text => askYesNo(text, tr('js-yes'), tr('js-no'));
  /* a delete question: its "yes" is the red button that names the act ("Delete"), its "no" is "Cancel" */
  window.askDelete = text => askYesNo(text, tr('js-ct-delete'), tr('js-ct-cancel'), false, 'trash');

  // the bottom toast (layout.html renders the server's one the same way): a success fades, an error stays until closed
  // `act` { label, run }: a button in the toast (an undo), which then stays 8 s
  window.toast = (text, err, act) => {
    $$('.toast:not(.net)').forEach(t => t.remove()); // the offline notice stays (practical.online)
    const t = document.createElement('div'); t.className = 'toast' + (err ? ' error' : ''); t.setAttribute('role', err ? 'alert' : 'status');
    t.innerHTML = '<span></span><button type="button" class="toast-x">×</button>'; t.firstChild.textContent = text; t.lastChild.setAttribute('aria-label', tr('js-close'));
    const bye = () => { t.classList.add('gone'); setTimeout(() => t.remove(), 400); };
    if (act) { const b = document.createElement('button'); b.type = 'button'; b.className = 'toast-act'; b.textContent = act.label; b.onclick = () => { bye(); act.run(); }; t.insertBefore(b, t.lastChild); }
    t.lastChild.onclick = bye; if (!err) setTimeout(bye, act ? 8000 : 3000);
    document.body.appendChild(t);
  };

  /* the keyboard stays inside the topmost open modal dialog (aria-modal="true" and rendered; dialogs are appended in
     opening order): Tab on its last control wraps to its first, Shift+Tab on its first to its last, and a Tab from
     outside it enters it — the page behind it is out of reach, as it is for the pointer */
  const tabbable = 'a[href], button, input, select, textarea, [tabindex]';
  addEventListener('keydown', e => {
    if (e.key !== 'Tab' || e.altKey || e.ctrlKey || e.metaKey) return;
    const m = $$('[aria-modal="true"]').filter(d => d.getClientRects().length).pop(); if (!m) return;
    const f = $$(tabbable, m).filter(x => x.tabIndex >= 0 && !x.disabled && x.getClientRects().length && getComputedStyle(x).visibility === 'visible');
    if (!f.length) return;
    const a = document.activeElement, i = f.indexOf(a);
    if (!m.contains(a) || (e.shiftKey ? i === 0 : i === f.length - 1)) { e.preventDefault(); f[e.shiftKey ? f.length - 1 : 0].focus(); }
  });

  window.segPress = btn => { const seg = btn.closest('.seg'); if (seg) seg.querySelectorAll('button').forEach(x => x.setAttribute('aria-pressed', x === btn ? 'true' : 'false')); };

  // colour scheme: the user's setting (auto | light | dark, stored on the server, rendered into <html>);
  // the button in the bar steps through the three and saves, the settings' segment follows
  const h = document.documentElement;
  const sb = $('#scheme');
  window.applyScheme = v => {
    h.dataset.prefScheme = v; h.dataset.scheme = v === 'auto' ? (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light') : v;
    if (sb) sb.title = sb.dataset['t' + v[0].toUpperCase() + v.slice(1)];
  };
  if (sb) sb.addEventListener('click', async () => {
    const v = { auto: 'light', light: 'dark' }[h.dataset.prefScheme] || 'auto';
    applyScheme(v);
    const seg = $('.seg[data-field=scheme]');
    if (seg) { segPress($(`button[data-v="${v}"]`, seg)); seg.closest('.val').querySelector('input[name=scheme]').value = v; }
    if (!document.body.dataset.user) return; // the login page: for this visit only
    practical.tell(await practical.send('/settings/scheme', 'POST', { scheme: v }));
  });

  // confirmations on destructive forms
  $$('[data-confirm]').forEach(b => b.addEventListener('click', async e => { if (b.dataset.asked) { delete b.dataset.asked; return; } e.preventDefault(); if (await ask(b.dataset.confirm)) { b.dataset.asked = '1'; b.click(); } })); // the repeated click submits with this button

  /* a logout ends the session of every tab of this browser: the others hear it at once (practical.authLost: their unsaved
     work kept, to the login) instead of at their next request — the live stream stays open over it. Told as this page goes,
     i.e. once the server answered the logout: a tab that went to the login before would still find the session. */
  const tabs = document.body.dataset.user && 'BroadcastChannel' in window ? new BroadcastChannel('practical.session') : null;
  let loggingOut = false;
  if (tabs) { tabs.onmessage = e => { if (e.data === 'logout') practical.authLost(); }; addEventListener('pagehide', () => { if (loggingOut) tabs.postMessage('logout'); }); addEventListener('pageshow', e => { if (e.persisted) loggingOut = false; }); }
  // logout ends this browser's push subscription too: a shared device must not keep showing the user's reminders (at most 1.5 s)
  $$('form[action="/logout"]').forEach(f => f.addEventListener('submit', e => {
    loggingOut = true;
    if (f.dataset.done || !('serviceWorker' in navigator)) return;
    e.preventDefault(); f.dataset.done = '1';
    const off = navigator.serviceWorker.getRegistration('/').then(reg => reg && reg.pushManager.getSubscription()).then(sub => sub && Promise.all([practical.send('/api/push/subscriptions', 'DELETE', { endpoint: sub.endpoint }), sub.unsubscribe()]));
    Promise.race([off, new Promise(r => setTimeout(r, 1500))]).catch(() => {}).finally(() => f.submit());
  }));

  // copy-to-clipboard
  $$('[data-copy]').forEach(b => b.addEventListener('click', async () => {
    const el = $(b.dataset.copy); if (!el) return;
    try { await navigator.clipboard.writeText(el.textContent.trim()); toast(tr('js-copied')); } catch (_) { const r = document.createRange(); r.selectNodeContents(el); getSelection().removeAllRanges(); getSelection().addRange(r); }
  }));

  // toast: a success fades by itself, an error stays until closed
  $$('.toast').forEach(t => { const bye = () => { t.classList.add('gone'); setTimeout(() => t.remove(), 400); }; $('.toast-x', t).onclick = bye; if (!t.classList.contains('error')) setTimeout(bye, 3000); });
