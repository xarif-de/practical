// Event/rule editor end to end (inventory §2.3, §3): create, edit, move, delete, series and exceptions,
// every card, rule mode, templates, the unsaved-changes guard. Own data only ("F2 …" in November 2026);
// seeded events are read, never written; the alarm presets are restored.
import { api, expect, settle, test } from '../lib/test.mjs';
import { CAL, addCard, answer, createApi, detail, fillWhen, keyOf, next, one, openEdit, openNew, save, instances } from './_editor.mjs';

test.afterEach(async ({ page }) => {
  expect(page.__dialogs, 'no alert() from the app').toEqual([]);
});

test('create a timed event through the editor', async ({ page }) => {
  await openNew(page, '2026-11-02');
  await expect(page.locator('#edform input[name="date"]')).toHaveValue('2026-11-02');
  await fillWhen(page, { title: 'F2 Termin', from: '14:00', to: '15:30', cal: CAL.privat });
  await save(page);
  const e = await one(page, '2026-11-02', 'F2 Termin');
  expect(e.cal_id).toBe(CAL.privat.split('/')[1]);
  const d = await detail(page, keyOf(e));
  expect([d.start, d.end, d.all_day]).toEqual(['2026-11-02T14:00:00', '2026-11-02T15:30:00', false]);
  await page.reload();
  await expect(page.locator('.v-month .day[data-date="2026-11-02"] .ev', { hasText: 'F2 Termin' })).toContainText('14:00');
});

test('create an all-day event over two days', async ({ page }) => {
  await openNew(page, '2026-11-03');
  await fillWhen(page, { title: 'F2 Ganztag', allDay: true, cal: CAL.privat });
  await page.locator('#edform input[name="end_date"]').fill('2026-11-04');
  await expect(page.locator('#ed-times')).toBeHidden();
  await save(page);
  const e = await one(page, '2026-11-04', 'F2 Ganztag');
  const d = await detail(page, keyOf(e));
  expect(d.all_day).toBe(true);
  expect(d.start.slice(0, 10)).toBe('2026-11-03');
  await page.goto('/calendar?view=month&date=2026-11-03');
  await expect(page.locator('.ev.allday', { hasText: 'F2 Ganztag' }).first()).toBeVisible();
});

test('edit title and end time (resize), then move to another calendar', async ({ page }) => {
  await page.goto('/calendar?view=month&date=2026-11-05');
  const key = await createApi(page, { summary: 'F2 Bearbeiten', start: '2026-11-05T09:00:00', end: '2026-11-05T10:00:00', cal: CAL.privat });
  await openEdit(page, key, '2026-11-05');
  await fillWhen(page, { title: 'F2 Bearbeitet', to: '11:15' });
  await save(page);
  let d = await detail(page, key);
  expect([d.summary, d.start, d.end]).toEqual(['F2 Bearbeitet', '2026-11-05T09:00:00', '2026-11-05T11:15:00']);
  // move: another calendar = a new key, the old one is gone
  await openEdit(page, key, '2026-11-05');
  await page.locator('#ed-cal').selectOption(CAL.work);
  await save(page);
  const moved = await one(page, '2026-11-05', 'F2 Bearbeitet');
  expect(`${moved.principal}/${moved.cal_id}`).toBe(CAL.work);
  const old = await page.request.get(`/api/events/${key}`);
  expect(old.status()).toBe(404);
  d = await detail(page, keyOf(moved));
  expect(d.end).toBe('2026-11-05T11:15:00');
});

test('delete asks first; "no" keeps, "yes" removes', async ({ page }) => {
  await page.goto('/calendar?view=month&date=2026-11-06');
  const key = await createApi(page, { summary: 'F2 Löschen', start: '2026-11-06T09:00:00', end: '2026-11-06T10:00:00' });
  await openEdit(page, key, '2026-11-06', { edit: false });
  await expect(page.locator('#ed-delete')).toBeEnabled(); // in view mode too
  await page.locator('#ed-delete').click();
  await answer(page, false);
  await expect(page.locator('#ed')).toBeVisible();
  expect((await page.request.get(`/api/events/${key}`)).status()).toBe(200);
  await page.locator('#ed-delete').click();
  await answer(page, true);
  await expect(page.locator('#ed')).toBeHidden();
  expect((await page.request.get(`/api/events/${key}`)).status()).toBe(404);
  await page.reload();
  await expect(page.locator(`article.lnk[data-key="${key}"]`)).toHaveCount(0);
});

test('weekly series: edit the whole series vs strike one occurrence and add one date', async ({ page }) => {
  await openNew(page, '2026-11-09');
  await fillWhen(page, { title: 'F2 Serie', from: '08:00', to: '08:30', cal: CAL.privat });
  await addCard(page, 'repeat');
  await page.locator('#ed-rr [data-w="freq"] button[data-v="WEEKLY"]').click();
  // end after 4 occurrences
  await page.locator('#ed-rr .pillbtn[data-s="e"]').click();
  await page.locator('.rrpop button[data-v="count"]').click();
  const q = page.locator('.rrpop input, .ask input').first();
  await q.fill('4');
  await q.press('Enter');
  await expect(page.locator('#ed-rr .pillbtn[data-s="e"]')).toContainText('4');
  await save(page);
  const first = await one(page, '2026-11-09', 'F2 Serie');
  const key = keyOf(first);
  let d = await detail(page, key);
  expect(d.rrule).toMatch(/FREQ=WEEKLY/);
  expect(d.rrule).toMatch(/COUNT=4/);
  for (const day of ['2026-11-16', '2026-11-23', '2026-11-30']) expect(await instances(page, day, 'F2 Serie')).toHaveLength(1);
  expect(await instances(page, '2026-12-07', 'F2 Serie')).toHaveLength(0);
  // the whole series: a new title reaches every occurrence
  await openEdit(page, key, '2026-11-16', { scope: 'all' });
  await fillWhen(page, { title: 'F2 Serie neu' });
  await save(page);
  for (const day of ['2026-11-09', '2026-11-16', '2026-11-23', '2026-11-30']) expect(await instances(page, day, 'F2 Serie neu')).toHaveLength(1);
  // one occurrence: struck on the strip (exception mode), and an extra date
  await openEdit(page, key, '2026-11-09', { scope: 'all' });
  await page.locator('#ed-rr [data-w="mode"] button[data-v="ex"]').click();
  await page.locator('#ed-rr b[data-d="2026-11-16"]').click();
  await page.locator('#ed-rr b[data-d="2026-11-19"]').click();
  await save(page);
  d = await detail(page, key);
  expect(d.exdates.map(x => x.slice(0, 10))).toEqual(['2026-11-16']);
  expect(d.rdates.map(x => x.slice(0, 10))).toEqual(['2026-11-19']);
  expect(await instances(page, '2026-11-16', 'F2 Serie neu')).toHaveLength(0);
  expect(await instances(page, '2026-11-19', 'F2 Serie neu')).toHaveLength(1);
  expect(await instances(page, '2026-11-23', 'F2 Serie neu')).toHaveLength(1);
  await page.goto('/calendar?view=day&date=2026-11-09');
  await page.locator(`article.lnk[data-key="${key}"] h3`).click();
  await expect(page.locator('#ed-rrule-text')).not.toBeEmpty();
  await expect(page.locator('#ed-exdates .row')).toHaveCount(1);
});

test('series: one occurrence alone — edited and deleted on its own; a series edit keeps what it changed', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-11-09');
  const key = await createApi(page, { summary: 'F2 Einzel', start: '2026-11-09T08:00:00', end: '2026-11-09T08:30:00', rrule: 'FREQ=WEEKLY;COUNT=4' });
  // edit: this one alone — its own hint, no rule of its own, its calendar fixed
  await openEdit(page, key, '2026-11-16', { scope: 'one' });
  await expect(page.locator('#ed-hint')).toHaveText(await page.evaluate(() => tr('js-ed-occ-hint')));
  await expect(page.locator('#ed-cal')).toBeDisabled();
  await expect(page.locator('[data-card-add="repeat"]')).toBeHidden(); // no rule of its own
  await fillWhen(page, { title: 'F2 Einzel geändert', from: '09:00', to: '09:30' });
  await save(page);
  // opened again from the view: the date as it is now, not the series' values
  await openEdit(page, key, '2026-11-16', { edit: false });
  await expect(page.locator('#edh')).toHaveValue('F2 Einzel geändert');
  await expect(page.locator('#edform input[name="from"]')).toHaveValue('09:00');
  await expect(page.locator('#edform input[name="date"]')).toHaveValue('2026-11-16');
  await page.locator('#ed-close').click();
  expect(await instances(page, '2026-11-16', 'F2 Einzel geändert')).toHaveLength(1);
  for (const day of ['2026-11-09', '2026-11-23', '2026-11-30']) expect(await instances(page, day, 'F2 Einzel')).toHaveLength(1);
  // delete: the question names both, this one goes
  await openEdit(page, key, '2026-11-23', { edit: false });
  await page.locator('#ed-delete').click();
  await page.locator('.ask [data-a="one"]').click();
  await expect(page.locator('#ed')).toBeHidden();
  expect(await instances(page, '2026-11-23', 'F2 Einzel')).toHaveLength(0);
  expect(await instances(page, '2026-11-30', 'F2 Einzel')).toHaveLength(1);
  // the whole series gets a new title: the changed one keeps its own
  await openEdit(page, key, '2026-11-09', { scope: 'all' });
  await fillWhen(page, { title: 'F2 Einzel neu' });
  await save(page);
  for (const day of ['2026-11-09', '2026-11-30']) expect(await instances(page, day, 'F2 Einzel neu')).toHaveLength(1);
  expect(await instances(page, '2026-11-16', 'F2 Einzel geändert')).toHaveLength(1);
  // Cancel on the question changes nothing; the whole series deleted
  await openEdit(page, key, '2026-11-09', { edit: false });
  await page.locator('#ed-lock').click();
  await page.locator('.ask [data-a=""]').click();
  await expect(page.locator('#edform')).toHaveClass(/mode-view/);
  await page.locator('#ed-delete').click();
  await page.locator('.ask [data-a="all"]').click();
  await expect(page.locator('#ed')).toBeHidden();
  for (const day of ['2026-11-09', '2026-11-16', '2026-11-30']) expect(await instances(page, day, 'F2 Einzel')).toHaveLength(0);
  expect(await instances(page, '2026-11-16', 'F2 Einzel geändert')).toHaveLength(0);
});

test('series: this and all following — the series splits there, earlier dates stay; deleting from a date on ends it', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-11-09');
  const key = await createApi(page, { summary: 'F2 Folge', start: '2026-11-09T08:00:00', end: '2026-11-09T08:30:00', rrule: 'FREQ=WEEKLY;COUNT=4' });
  // the first date offers no "following": that is the whole series
  await openEdit(page, key, '2026-11-09', { edit: false });
  await page.locator('#ed-lock').click();
  await expect(page.locator('.ask [data-a="following"]')).toHaveCount(0);
  await page.locator('.ask [data-a=""]').click();
  // from the 23rd on: another title; the repeat card stays, its count is what is left
  await openEdit(page, key, '2026-11-23', { scope: 'following' });
  await expect(page.locator('#ed-hint')).toHaveText(await page.evaluate(() => tr('js-ed-following-hint')));
  await fillWhen(page, { title: 'F2 Folge neu' });
  await save(page);
  for (const day of ['2026-11-09', '2026-11-16']) expect(await instances(page, day, 'F2 Folge')).toHaveLength(1);
  for (const day of ['2026-11-23', '2026-11-30']) expect(await instances(page, day, 'F2 Folge neu')).toHaveLength(1);
  expect(await instances(page, '2026-12-07', 'F2 Folge neu')).toHaveLength(0);
  // delete from the 16th on: only the 9th is left of the old series
  await openEdit(page, key, '2026-11-16', { edit: false });
  await page.locator('#ed-delete').click();
  await page.locator('.ask [data-a="following"]').click();
  await expect(page.locator('#ed')).toBeHidden();
  expect(await instances(page, '2026-11-09', 'F2 Folge')).toHaveLength(1);
  expect(await instances(page, '2026-11-16', 'F2 Folge')).toHaveLength(0);
  const rest = (await instances(page, '2026-11-23', 'F2 Folge neu'))[0];
  await api(page, 'DELETE', `/api/events/${key}`);
  await api(page, 'DELETE', `/api/events/${rest.principal}/${rest.cal_id}/${rest.object_id}`);
});

test('alarms: add, remove, preset star (restored)', async ({ page }) => {
  await page.goto('/calendar?view=month&date=2026-11-10');
  const before = await api(page, 'GET', '/api/alarm-presets');
  const key = await createApi(page, { summary: 'F2 Erinnerung', start: '2026-11-10T09:00:00', end: '2026-11-10T10:00:00' });
  try {
    await openEdit(page, key, '2026-11-10');
    await addCard(page, 'alarm'); // adds one alarm row
    await expect(page.locator('#ed-alarm-card .row.al')).toHaveCount(1);
    await save(page);
    let d = await detail(page, key);
    expect(d.alarms).toHaveLength(1);
    // the star in an alarm's details makes it a preset (PUT /api/alarm-presets) and back
    await openEdit(page, key, '2026-11-10');
    await page.locator('#ed-alarm-card .row.al button[data-al-open]').first().click();
    const star = page.locator('#ed-alarm-card .aldet [data-w="pset"]');
    const sig = p => JSON.stringify([p.action, p.minutes, !!p.related_end]);
    const a = d.alarms[0];
    const had = (before || []).some(p => sig(p) === sig(a));
    let put = page.waitForResponse(r => r.url().endsWith('/api/alarm-presets') && r.request().method() === 'PUT');
    await star.click();
    expect((await put).ok()).toBe(true);
    const after = await api(page, 'GET', '/api/alarm-presets');
    expect(after.some(p => sig(p) === sig(a))).toBe(!had);
    put = page.waitForResponse(r => r.url().endsWith('/api/alarm-presets') && r.request().method() === 'PUT');
    await star.click();
    await put;
    expect((await api(page, 'GET', '/api/alarm-presets')).some(p => sig(p) === sig(a))).toBe(had);
    // remove the alarm
    await page.locator('#ed-alarm-card .row.al [data-rm]').first().click();
    await save(page);
    d = await detail(page, key);
    expect(d.alarms).toHaveLength(0);
  } finally {
    await api(page, 'PUT', '/api/alarm-presets', before);
  }
  expect(await api(page, 'GET', '/api/alarm-presets')).toEqual(before);
});

test('links, related event, categories typeahead, location, note mention, status', async ({ page }) => {
  await page.goto('/calendar?view=month&date=2026-11-11');
  const key = await createApi(page, { summary: 'F2 Karten', start: '2026-11-11T09:00:00', end: '2026-11-11T10:00:00' });
  await openEdit(page, key, '2026-11-11');
  // links: an internet link and a related event found by the search
  await addCard(page, 'links');
  await page.locator('#ed-lk-url').fill('example.org/f2-plan');
  await page.locator('#ed-lk-addbtn').click();
  await expect(page.locator('#ed-lk-list')).toContainText('example.org');
  await page.locator('#ed-lk-search').pressSequentially('Projekt-Review');
  await page.locator('.rrpop .lk-hit', { hasText: 'Projekt-Review' }).first().click();
  // categories: typeahead suggestion of an existing one
  await page.locator('#ed-ct-in').pressSequentially('Spo');
  await page.locator('.rrpop .ct-hit:not(.new)', { hasText: 'Sport' }).click();
  await expect(page.locator('#ed-ct-rows .chip')).toHaveText(['Sport']);
  // location typed (committed on leaving the field)
  await addCard(page, 'where');
  await page.locator('#ed-locin').fill('Altmarkt 1, 01067 Dresden');
  await page.locator('#edh').focus();
  // note (below the title, in the same field): an @ mention picked from the suggestions
  const note = page.locator('#ed-note');
  await note.click();
  await note.pressSequentially('Mit @Ann');
  await page.locator('.rrpop .lk-hit', { hasText: 'Anna Albrecht' }).click();
  await expect(note).toContainText('@Anna Albrecht');
  await expect(page.locator('#ed-note-found [data-nt]').first()).toBeVisible();
  // status: a tile's popover sets "tentative"
  await addCard(page, 'status');
  await page.locator('#ed-status-tiles .stile[data-sel="status"]').click();
  await page.locator('.rrpop button[data-v="TENTATIVE"]').click();
  await save(page);
  const d = await detail(page, key);
  expect(d.links.map(l => l.uri)).toContain('https://example.org/f2-plan');
  expect(d.related.map(r => r.uid)).toContain('review@seed');
  expect(d.categories).toEqual(['Sport']);
  expect(d.location).toBe('Altmarkt 1, 01067 Dresden');
  expect(d.description).toContain('@Anna Albrecht');
  expect(d.status).toBe('TENTATIVE');
  // the view mode shows them after a reload
  await page.reload();
  await openEdit(page, key, '2026-11-11', { edit: false });
  await expect(page.locator('#ed-addr-lines')).toContainText('Altmarkt 1');
  await expect(page.locator('#ed-status-text')).not.toBeEmpty();
});

test('colour picker sets the event colour; the bin takes it away again', async ({ page }) => {
  await page.goto('/calendar?view=month&date=2026-11-12');
  const key = await createApi(page, { summary: 'F2 Farbe', start: '2026-11-12T09:00:00', end: '2026-11-12T10:00:00' });
  await openEdit(page, key, '2026-11-12');
  await page.locator('#ed-color-btn').click();
  const sw = page.locator('.cpk .cpk-sw:not(.cpk-add)').first(); // Arbeit's
  await expect(page.locator('.cpk .cpk-del'), 'inherited: nothing to delete').toBeHidden();
  await expect(page.locator('.cpk .cpk-name')).toContainText('Privat');
  const hex = await sw.getAttribute('data-v');
  await sw.click();
  await page.keyboard.press('Escape');
  await expect(page.locator('.cpk')).toHaveCount(0);
  await save(page);
  expect((await detail(page, key)).color.toLowerCase()).toBe(hex.toLowerCase());
  await page.goto('/calendar?view=month&date=2026-11-12');
  const chip = page.locator(`.v-month .ev[data-key="${key}"]`);
  await expect(chip).toBeVisible();
  // the bin: the calendar's colour again (no own colour); from one own colour to another counts as a change, too
  await openEdit(page, key, '2026-11-12');
  await page.locator('#ed-color-btn').click();
  await page.locator('.cpk .cpk-sw[aria-checked="false"]:not(.cpk-add)').last().click();
  await expect(page.locator('#ed-save')).toBeEnabled();
  await page.locator('.cpk .cpk-del').click();
  await expect(page.locator('.cpk .cpk-del')).toBeHidden();
  await page.keyboard.press('Escape');
  await save(page);
  expect((await detail(page, key)).color).toBe('');
});

test('an event shows its category rule\'s colour without storing it; a lock closes the picker', async ({ page }) => {
  await page.goto('/calendar');
  const url = '/api/category-rules/F2-Erbe?scope=event', rgb = 'rgb(0, 105, 92)';
  try {
    const key = await createApi(page, { summary: 'F2 Erbe', start: '2026-11-13T09:00:00', end: '2026-11-13T10:00:00', categories: ['F2-Erbe'] });
    await api(page, 'PUT', url, { when: { color: { mode: 'default', value: '#00695c' } } });
    await openEdit(page, key, '2026-11-13');
    await expect(page.locator('#ed-dot')).toHaveCSS('background-color', rgb);
    await expect(page.locator('#ed-color-btn')).toContainText('F2-Erbe');
    await expect(page.locator('#ed-save'), 'inheriting is no change').toBeDisabled();
    await page.locator('#ed-color-btn').click();
    await expect(page.locator('.cpk .cpk-name')).toContainText('F2-Erbe');
    await expect(page.locator('.cpk .cpk-del')).toBeHidden();
    // the calendar's own colour is a colour of its own here; the bin goes back to the category's
    await page.locator('.cpk .cpk-sw[data-v]:not([data-v="#00695c"])').first().click();
    await page.locator('.cpk .cpk-del').hover();
    await expect(page.locator('.cpk .cpk-name')).toContainText('F2-Erbe');
    await page.locator('.cpk .cpk-del').click();
    await page.keyboard.press('Escape');
    await expect(page.locator('#ed-dot')).toHaveCSS('background-color', rgb);
    await expect(page.locator('#ed-save')).toBeDisabled();
    expect((await detail(page, key)).color).toBe('');
    await api(page, 'PUT', url, { when: { color: { mode: 'lock', value: '#00695c' } } });
    await openEdit(page, key, '2026-11-13');
    await expect(page.locator('#ed-color-btn')).toBeDisabled();
    await expect(page.locator('#ed-save')).toBeDisabled();
  } finally {
    await api(page, 'DELETE', url);
  }
});

test('location map dialog opens and cancels', async ({ page }) => {
  await page.goto('/calendar?view=month&date=2026-11-13');
  const key = await createApi(page, { summary: 'F2 Karte', start: '2026-11-13T09:00:00', end: '2026-11-13T10:00:00', location: 'Altmarkt, Dresden' });
  await openEdit(page, key, '2026-11-13');
  await page.locator('#ed-locp [data-geo="map"]').click();
  await expect(page.locator('#geomap')).toBeVisible();
  await expect(page.locator('#gm-map .leaflet-container, #gm-map.leaflet-container')).toHaveCount(1);
  // its tiles load under the Content-Security-Policy (img-src names the tile host; lib/test.mjs serves a gray PNG)
  await expect.poll(() => page.locator('#gm-map img.leaflet-tile').evaluateAll(t => t.filter(i => i.complete && i.naturalWidth === 256).length)).toBeGreaterThan(0);
  // zooming unloads tiles: Leaflet gives each its data: GIF (img-src allows data:)
  await page.locator('#gm-map .leaflet-control-zoom-in').click();
  await expect.poll(() => page.locator('#gm-map img.leaflet-tile').evaluateAll(t => t.filter(i => i.complete && i.naturalWidth === 256).length)).toBeGreaterThan(0);
  await page.keyboard.press('Escape'); // the map closes first, the editor stays
  await expect(page.locator('#geomap')).toBeHidden();
  await expect(page.locator('#ed')).toBeVisible();
});

test('rule mode: save and delete a rule for a new category', async ({ page }) => {
  await page.goto('/calendar?rule=F2-Kat&back=%2Fsettings%23categories');
  await page.locator('#ed.rulemode:not([hidden])').waitFor();
  await expect(page.locator('#ed-delete')).toBeDisabled(); // no rule yet
  await addCard(page, 'where');
  await page.locator('#ed-locin').fill('F2 Ort, Dresden');
  await page.locator('#edh').focus();
  await page.locator('#ed-save').click();
  await page.waitForURL(/\/settings#categories/);
  let rules = await api(page, 'GET', '/api/category-rules?scope=event');
  expect(rules['F2-Kat'].where.location).toBe('F2 Ort, Dresden');
  await page.goto('/calendar?rule=F2-Kat&back=%2Fsettings%23categories');
  await page.locator('#ed.rulemode:not([hidden])').waitFor();
  await expect(page.locator('#ed-locin')).toHaveValue('F2 Ort, Dresden');
  await page.locator('#ed-delete').click();
  await answer(page, true);
  await page.waitForURL(/\/settings#categories/);
  rules = await api(page, 'GET', '/api/category-rules?scope=event');
  expect(rules['F2-Kat']).toBeUndefined();
  expect(Object.keys(rules)).toEqual(expect.arrayContaining(['Urlaub', 'Arbeit']));
});

// each resolves to the path "//evil.example…" on this origin, which a navigation reads as another host: the URL parser
// drops the tab, collapses dot segments (percent-encoded ones too) and reads "\" as "/"
for (const [back, how] of [['/\t/evil.example', 'close'], ['//evil.example/x', 'close'], ['/.//evil.example/x', 'close'], ['/a/..//evil.example/x', 'close'], ['/%2e//evil.example/x', 'close'], ['/./\\evil.example/x', 'close'], ['/.//evil.example/x', 'save']]) {
  test(`rule mode: a back link off this site is ignored (${JSON.stringify(back)}, ${how})`, async ({ page }) => {
    const away = []; // answered here: no request leaves the machine
    await page.route(u => u.hostname === 'evil.example', r => { away.push(r.request().url()); return r.fulfill({ status: 200, contentType: 'text/html', body: 'stub' }); });
    await page.goto('/calendar?rule=F3-Kat&back=' + encodeURIComponent(back));
    await page.locator('#ed.rulemode:not([hidden])').waitFor();
    if (how === 'close') await page.locator('#ed-close').click();
    else { await addCard(page, 'where'); await page.locator('#ed-locin').fill('F3 Ort'); await page.locator('#edh').focus(); await page.locator('#ed-save').click(); }
    await expect(page.locator('#ed')).toBeHidden();
    if (how === 'save') await api(page, 'DELETE', '/api/category-rules/F3-Kat?scope=event');
    expect(away).toEqual([]);
    expect(new URL(page.url()).pathname).toBe('/calendar');
  });
}

test('rule mode from an event: stacks over it and returns to it, on the calendar and on the tasks page', async ({ page }) => {
  const errors = []; page.on('pageerror', e => errors.push(String(e)));
  await page.goto('/calendar?view=day&date=2026-11-16');
  const key = await createApi(page, { summary: 'F2 Stapel', start: '2026-11-16T09:00:00', end: '2026-11-16T10:00:00', categories: ['Arbeit'], cal: CAL.work });
  try {
    await openEdit(page, key, '2026-11-16');
    const url = page.url();
    await page.locator('#edh').fill('F2 Stapel geändert'); // unsaved work in the event survives the detour
    await page.locator('#edh').press('Tab'); // the title's suggestions close (a click while they are open only closes them)
    await page.locator('#ed-ct-rows [data-ct-rule="Arbeit"]').click();
    await page.locator('#ed.rulemode:not([hidden])').waitFor();
    await expect(page.locator('#ed-sub')).toContainText('Arbeit');
    await expect(page.locator('#ed-locin')).toHaveValue('Büro, Hauptstraße 10, Dresden'); // the stored rule
    await page.locator('#ed-close').click();
    await expect(page.locator('#ed')).toBeVisible();
    await expect(page.locator('#ed')).not.toHaveClass(/rulemode/);
    await expect(page.locator('#edh')).toHaveValue('F2 Stapel geändert');
    await expect(page.locator('#ed-ct-rows .chip')).toHaveText(['Arbeit']);
    expect(page.url()).toBe(url);
    expect(await page.evaluate(() => document.querySelectorAll('#ed-host').length)).toBe(0); // the page's own dialog
    await page.locator('#ed-close').click(); // the event's unsaved title: discarded, back to its view
    await page.locator('#ed-discard').click();
    await expect(page.locator('#edform')).toHaveClass(/\bmode-view\b/);
    await expect(page.locator('#edh')).toHaveValue('F2 Stapel');
    await page.locator('#ed-close').click();
    await expect(page.locator('#ed')).toBeHidden();
    // the tasks page: the same detour, the editor as a dialog (board) and docked beside the list (groups: closing the
    // rule must not reach tasks.js rusticalHost.closed, which turns the pane to the new-task form)
    await page.goto('/tasks?view=board');
    await page.locator('#tkmain .tkkc').filter({ hasText: 'Keller aufräumen' }).click(); // Haushalt
    await expect(page.locator('#edh')).toHaveValue('Keller aufräumen');
    await page.locator('#ed-lock').click();
    await page.locator('#ed-ct-rows [data-ct-rule="Haushalt"]').click();
    await page.locator('#ed.rulemode:not([hidden])').waitFor();
    await expect(page.locator('#ed-sub')).toContainText('Haushalt');
    await page.keyboard.press('Escape');
    await expect(page.locator('#ed')).not.toHaveClass(/rulemode/);
    await expect(page.locator('#edh')).toHaveValue('Keller aufräumen');
    await page.goto('/tasks?view=groups');
    await page.locator('#tkmain .tkcard').filter({ hasText: 'Keller aufräumen' }).click();
    await expect(page.locator('#edh')).toHaveValue('Keller aufräumen');
    await page.locator('#ed-lock').click();
    await page.locator('#ed-ct-rows [data-ct-rule="Haushalt"]').click();
    await page.locator('#ed.rulemode:not([hidden])').waitFor();
    await page.locator('#ed-close').click();
    await expect(page.locator('#ed')).not.toHaveClass(/rulemode/);
    await expect(page.locator('#edh')).toHaveValue('Keller aufräumen'); // the task, not the new-task form
    await expect(page.locator('#edform')).not.toHaveClass(/\bnew\b/);
  } finally { await api(page, 'DELETE', `/api/events/${key}`).catch(() => {}); }
  expect(errors).toEqual([]);
});

test('template suggestion fills a new event from a past one', async ({ page }) => {
  await openNew(page, '2026-11-17');
  const sug = page.waitForResponse(r => r.url().includes('/api/events/suggest'));
  await page.locator('#edh').pressSequentially('Team');
  await sug;
  await page.locator('.tplpop .lk-hit', { hasText: 'Team-Standup' }).first().click();
  await expect(page.locator('#edh')).toHaveValue('Team-Standup');
  await expect(page.locator('#edform input[name="date"]')).toHaveValue('2026-11-17'); // the day stays the dialog's
  await expect(page.locator('#ed-cal')).toHaveValue(CAL.work);
  await fillWhen(page, { title: 'F2 Vorlage' });
  // a template brings its series along; a one-off copy here
  await page.locator('#ed-rr [data-w="freq"] button[data-v=""]').click();
  await save(page);
  const e = await one(page, '2026-11-17', 'F2 Vorlage');
  const d = await detail(page, keyOf(e));
  expect([d.start.slice(11, 16), d.end.slice(11, 16)]).toEqual(['09:00', '09:15']);
  expect(d.categories).toContain('Arbeit');
  expect(d.alarms.length).toBeGreaterThan(0);
  expect(d.rrule).toBeNull();
});

test('unsaved changes: No/Esc keep editing, Yes drops them and goes back to the view; Esc closes a clean dialog', async ({ page }) => {
  await page.goto('/calendar?view=month&date=2026-11-18');
  const key = await createApi(page, { summary: 'F2 Ungesichert', start: '2026-11-18T09:00:00', end: '2026-11-18T10:00:00' });
  await openEdit(page, key, '2026-11-18', { edit: false });
  await page.keyboard.press('Escape'); // view mode, nothing changed: closes
  await expect(page.locator('#ed')).toBeHidden();
  await openEdit(page, key, '2026-11-18');
  await page.locator('#edh').fill('F2 Geändert');
  await page.keyboard.press('Escape');
  await expect(page.locator('#ed-confirm')).toBeVisible();
  await page.locator('#ed-back').click();
  await expect(page.locator('#ed-confirm')).toBeHidden();
  await expect(page.locator('#edh')).toHaveValue('F2 Geändert');
  await page.locator('#ed-close').click();
  await expect(page.locator('#ed-confirm')).toBeVisible();
  await page.keyboard.press('Escape'); // Esc = No
  await expect(page.locator('#ed-confirm')).toBeHidden();
  await expect(page.locator('#edform')).toHaveClass(/\bmode-edit\b/);
  await page.locator('#ed-close').click();
  await page.keyboard.press('ControlOrMeta+Enter'); // = Yes: back to the stored values, in view mode
  await expect(page.locator('#edform')).toHaveClass(/\bmode-view\b/);
  await expect(page.locator('#edh')).toHaveValue('F2 Ungesichert');
  await page.locator('#ed-close').click();
  await expect(page.locator('#ed')).toBeHidden();
  expect((await detail(page, key)).summary).toBe('F2 Ungesichert');
});

test('view mode of seeded events: day line, people, attachment download, copy', async ({ page }) => {
  await openEdit(page, `${CAL.work}/review@seed`, '2026-10-14', { edit: false });
  // the day line lists the day's timed events (GET /api/events) as a metro map: a title with its start time per event
  await expect(page.locator('#ed-dayline .blk.me')).toHaveText('10:00 Projekt-Review');
  // (other spec files may add events on this day: the seeded ones must be there)
  for (const t of ['Team-Standup', 'Kundentermin', 'Mittagessen mit Bob', 'Zahnarzt Dr. Weiß']) await expect(page.locator('#ed-dayline .blk', { hasText: t })).toHaveCount(1);
  // overlapping events (review 10:00-11:30, Kundentermin 10:30-12:15) run on their own tracks; the lines carry the
  // event's colour (Zahnarzt: COLOR:tomato), the event at hand its own (the title's dot: Arbeit's blue); no title covers another
  const lines = page.locator('#ed-dayline .ln');
  const lefts = await lines.evaluateAll(l => l.map(i => [i.classList.contains('me'), i.style.top, i.style.left]));
  const me = lefts.find(x => x[0]), kunde = lefts.find(x => !x[0] && Math.abs(parseFloat(x[1]) - 10.5 * 36) < 0.5); // 36 px an hour from 0:00
  expect(me && kunde && me[2] !== kunde[2], JSON.stringify(lefts)).toBe(true);
  await expect(page.locator('#ed-dayline .ln[style*="--c:tomato"]')).toHaveCount(1);
  await expect(page.locator('#ed-dayline .ln.me')).toHaveAttribute('style', /--c:rgb\(10, 132, 255\)/);
  // the whole day (0-24 h) scrolls inside the box, the event at hand (10:00-11:30) in its middle
  const dl = await page.locator('#ed-dayline').evaluate(b => { const r = b.getBoundingClientRect(), m = b.querySelector('.ln.me').getBoundingClientRect(); return { sh: b.scrollHeight, ch: b.clientHeight, off: (m.top + m.bottom) / 2 - (r.top + r.bottom) / 2 }; });
  expect(dl.sh).toBeGreaterThanOrEqual(24 * 36); // more only for titles pushed past 24:00
  expect(dl.sh).toBeLessThanOrEqual(24 * 36 + 14 * await page.locator('#ed-dayline .blk').count());
  expect(dl.ch).toBeLessThan(dl.sh);
  expect(Math.abs(dl.off), JSON.stringify(dl)).toBeLessThan(2);
  const boxes = await page.locator('#ed-dayline .blk').evaluateAll(l => l.map(b => b.getBoundingClientRect()).map(r => [r.top, r.bottom]).sort((a, b) => a[0] - b[0]));
  for (let i = 1; i < boxes.length; i++) expect(boxes[i][0], 'titles do not overlap').toBeGreaterThanOrEqual(boxes[i - 1][1] - 0.5);
  await expect(page.locator('#ed-people .pchip')).toHaveCount(4);
  await page.locator('#ed-people .pchip', { hasText: 'Dora Dahl' }).click();
  await expect(page.locator('#ed-people-detail .pdetail')).toContainText('dora@example.org');
  // the day line toggle sticks (localStorage)
  await page.locator('#ed-tl').click();
  await expect(page.locator('#ed')).toHaveClass(/no-tl/);
  await page.reload();
  await page.locator(`article.lnk[data-key="${CAL.work}/review@seed"] h3`).click();
  await expect(page.locator('#ed')).toHaveClass(/no-tl/);
  await settle(page);
  // the demo event's embedded attachment downloads its bytes
  await openEdit(page, `${CAL.privat}/demo-event-full@xarif.de`, '2026-10-13', { edit: false });
  // (window.open is recorded by lib/test.mjs; the URL it opens is fetched here)
  await page.locator('#ed-lk-list [data-lact="download"]').first().click();
  const [url] = await page.evaluate(() => window.__opened);
  expect(url).toMatch(/^\/api\/events\/alice\/5eed0000-0000-4000-8000-000000000002\/demo-event-full@xarif\.de\/attach\/\d+$/);
  expect(await (await page.request.get(url)).text()).toBe('Hallo Demo!');
  await page.locator('#ed-lk-list [data-lact="open"]').first().click();
  expect((await page.evaluate(() => window.__opened))[1]).toMatch(/^https:\/\//);
  // the day document's copy button
  await page.goto('/calendar?view=day&date=2026-10-14');
  await page.locator(`article.lnk[data-key="${CAL.work}/review@seed"] [data-copytext]`).first().click();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe('Rathaus, Dr.-Külz-Ring 19, 01067 Dresden');
  // the day document's map buttons open OSM / Google Maps (recorded, nothing leaves)
  await page.locator(`article.lnk[data-key="${CAL.work}/review@seed"] [data-map="osm"]`).click();
  expect(await page.evaluate(() => window.__opened)).toEqual(['https://www.openstreetmap.org/search?query=51.049259%2C13.738144']);
  await expect(page.locator('#ed')).toBeHidden();
});

test("the day line keeps the open event's own calendar when the filter hides it, and centres it once shown again", async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-10-14');
  await page.evaluate(c => { localStorage.calHidden = JSON.stringify([c]); localStorage.edtl = '0'; }, CAL.work);
  await page.reload();
  await page.evaluate(k => rusticalEd.open(k, '2026-10-14'), `${CAL.work}/review@seed`);
  await expect(page.locator('#ed')).toHaveClass(/no-tl/);
  await page.locator('#ed-tl').click(); // shown: drawn now, with the event in the middle
  await expect(page.locator('#ed-dayline .blk.me')).toContainText('Projekt-Review');
  await expect(page.locator('#ed-dayline .blk', { hasText: 'Zahnarzt' })).toHaveCount(1); // the shown calendars as well
  const off = await page.locator('#ed-dayline').evaluate(b => { const r = b.getBoundingClientRect(), m = b.querySelector('.ln.me').getBoundingClientRect(); return (m.top + m.bottom) / 2 - (r.top + r.bottom) / 2; });
  expect(Math.abs(off)).toBeLessThan(2);
});

test("the day line leaves out the events of a calendar the page's filter hides", async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-10-14');
  await page.evaluate(c => { localStorage.calHidden = JSON.stringify([c]); }, CAL.privat);
  await openEdit(page, `${CAL.work}/review@seed`, '2026-10-14', { edit: false });
  await expect(page.locator('#ed-dayline .blk.me')).toContainText('Projekt-Review');
  await expect(page.locator('#ed-dayline .blk', { hasText: 'Kundentermin' })).toHaveCount(1);
  await expect(page.locator('#ed-dayline .blk', { hasText: 'Zahnarzt' })).toHaveCount(0);
});

test('note text → HTML: a URL holding an e-mail address or #tag stays one link; every piece escaped once', async ({ page }) => {
  await page.goto('/calendar');
  const A = u => `<a href="${u}" target="_blank" rel="noopener">${u}</a>`, M = v => `<span class="nt-m" data-k="#" data-v="${v}">${v}</span>`;
  const cases = [
    ['https://x.example/q@b.de/#tag', A('https://x.example/q@b.de/#tag')], // was a second <a>/<span> inside the href
    ['https://a.de/12345678901 x', A('https://a.de/12345678901') + ' x'], // was a tel: link inside the href
    ['<https://a.de>', '&lt;' + A('https://a.de') + '&gt;'], // the URL ended in "&gt;"
    ['x@y.de #tag https://z.de', '<a href="mailto:x@y.de">x@y.de</a> ' + M('tag') + ' ' + A('https://z.de')],
    ['Tel. +49 351 1234567, #Kunde!', 'Tel. <a href="tel:+493511234567">+49 351 1234567</a>, ' + M('Kunde') + '!'],
    ['@Anna Albrecht kommt', '<span class="nt-m" data-k="@" data-v="Anna Albrecht">Anna Albrecht</span> kommt'],
    ['https://a.de/?a=1&b=2', A('https://a.de/?a=1&amp;b=2')],
    ['<img src=x onerror=alert(1)> & "q"', '&lt;img src=x onerror=alert(1)&gt; &amp; &quot;q&quot;'],
    ['https://a.de/"><img src=x onerror=alert(1)>', A('https://a.de/') + '&quot;&gt;&lt;img src=x onerror=alert(1)&gt;'],
    ['- eins\n- zwei', '• eins\n• zwei'],
  ];
  const got = await page.evaluate(c => c.map(([t]) => practical.noteHtml(t)), cases);
  expect(got).toEqual(cases.map(([, h]) => h));
});

test('note view: links and mentions render once, never nested', async ({ page }) => {
  await page.goto('/calendar');
  const [principal, cal_id] = CAL.privat.split('/');
  const { id } = await api(page, 'POST', '/api/events', { principal, cal_id, summary: 'F2 Notizlinks', start: '2026-11-09T09:00:00', end: '2026-11-09T10:00:00', all_day: false,
    description: 'Siehe https://x.example/q@b.de/#tag und #Arbeit, Mail anna@example.org' });
  await openEdit(page, `${principal}/${cal_id}/${id}`, '2026-11-09', { edit: false });
  const view = page.locator('#ed-note');
  await expect(view.locator('a')).toHaveCount(2);
  expect(await view.locator('a').evaluateAll(as => as.map(a => a.getAttribute('href')))).toEqual(['https://x.example/q@b.de/#tag', 'mailto:anna@example.org']);
  await expect(view.locator('.nt-m')).toHaveText(['Arbeit']);
  await expect(view.locator('a a, a .nt-m')).toHaveCount(0);
});

test('formatted note: typed, saved as every app reads it, shown again; untouched it stays, a plain edit drops the copies', async ({ page }) => {
  await openNew(page, '2026-11-10');
  await fillWhen(page, { title: 'F2 Formatiert', from: '09:00', to: '10:00', cal: CAL.privat });
  await page.locator('#edh').press('Enter'); // the title's Enter goes down into the note
  await expect(page.locator('#ed-note')).toBeFocused();
  await page.keyboard.type('Vorher ');
  await page.locator('#ed-tnbar [data-fmt=bold]').click();
  await page.keyboard.type('wichtig');
  await page.locator('#ed-tnbar [data-fmt=bold]').click();
  await page.keyboard.press('Enter');
  await page.locator('#ed-tnbar [data-fmt=ul]').click();
  await page.keyboard.type('Punkt');
  await save(page);
  const e = await one(page, '2026-11-10', 'F2 Formatiert'), key = keyOf(e);
  let d = await detail(page, key);
  expect(d.description).toBe('Vorher wichtig\n- Punkt');
  expect(d.description_rich.map(r => r.kind)).toEqual(['altrep', 'x-alt-desc', 'styled']);
  expect(d.description_rich[0].html).toBe('Vorher <b>wichtig</b><ul><li>Punkt</li></ul>');
  await openEdit(page, key, '2026-11-10', { edit: false });
  await expect(page.locator('#ed-note b')).toHaveText('wichtig');
  await expect(page.locator('#ed-note li')).toHaveText(['Punkt']);
  // another field changed, the note untouched: its copies stay as they were
  await page.locator('#ed-lock').click();
  await page.locator('#edh').fill('F2 Formatiert 2');
  await save(page);
  d = await detail(page, key);
  expect(d.description_rich.map(r => r.kind)).toEqual(['altrep', 'x-alt-desc', 'styled']);
  // an app without formatting changes the text (API without description_html): the copies are stale and go
  await api(page, 'PUT', `/api/events/${key}`, { ...d, description: 'Anderer Text', description_html: undefined });
  d = await detail(page, key);
  expect([d.description, d.description_rich]).toEqual(['Anderer Text', []]);
});

test('a plain note stays plain after view mode: its links and phone numbers are shown, never stored as formatting', async ({ page }) => {
  await openNew(page, '2026-11-12');
  await fillWhen(page, { title: 'F2 Schlicht', from: '09:00', to: '10:00', cal: CAL.privat });
  await page.locator('#edh').press('Enter');
  await page.keyboard.type('- Anruf 0351 123456 https://example.org');
  await save(page);
  const key = keyOf(await one(page, '2026-11-12', 'F2 Schlicht'));
  await openEdit(page, key, '2026-11-12', { edit: false });
  await expect(page.locator('#ed-note a[href^="tel:"]')).toHaveCount(1); // the view decorates
  await page.locator('#ed-lock').click();
  await expect(page.locator('#ed-note a')).toHaveCount(0); // edit mode is the note itself again
  await page.locator('#ed-note').click();
  await page.keyboard.press('ControlOrMeta+End');
  await page.keyboard.type('!');
  await save(page);
  const d = await detail(page, key);
  expect([d.description, d.description_rich]).toEqual(['- Anruf 0351 123456 https://example.org!', []]);
});

/* A series saved back unchanged in its rule keeps every part the strip does not set (WKST, a stored UNTIL instant),
   its exceptions keep naming their occurrences (a series kept in UTC or New York across the DST change: the stored
   values go back as read, moved only with the start time) and an extra date its own time; a struck day takes the
   occurrence of that day away. (Berlin page; the UTC series' occurrences are 10:00 before 25 October, 09:00 after.) */
const make = (page, body) => api(page, 'POST', '/api/events', { principal: 'alice', cal_id: CAL.privat.split('/')[1], end: body.start, ...body }).then(r => `${CAL.privat}/${r.id}`);
const starts = async (page, key, from, to) => (await api(page, 'GET', `/api/events?start=${from}&end=${to}`)).filter(e => keyOf(e) === key).map(e => e.start);

test('series round trip: WKST and a stored UNTIL stay, the strip paints WKST weeks', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-11-03');
  // WKST=SU, every other week, Tuesday and Sunday: 3, 15, 17, 29 November (with Monday weeks it were 3, 8, 17, 22)
  const wk = await make(page, { summary: 'F2 WKST', start: '2026-11-03T09:00:00', end: '2026-11-03T10:00:00', rrule: 'FREQ=WEEKLY;INTERVAL=2;BYDAY=TU,SU;WKST=SU;COUNT=4' });
  // UNTIL 06:00 UTC on the 12th: the 12th's 09:00 occurrence is not part of it
  const keys = [];
  const un = await make(page, { summary: 'F2 UNTIL', start: '2026-11-09T09:00:00', end: '2026-11-09T09:30:00', rrule: 'FREQ=DAILY;UNTIL=20261112T060000Z' });
  try {
    const before = await starts(page, wk, '2026-11-01', '2026-12-31');
    expect(before).toEqual(['2026-11-03T09:00:00', '2026-11-15T09:00:00', '2026-11-17T09:00:00', '2026-11-29T09:00:00']);
    await openEdit(page, wk, '2026-11-03', { scope: 'all' });
    await expect(page.locator('#ed-rr b[data-d="2026-11-15"]')).toHaveClass(/\bocc\b/);
    await expect(page.locator('#ed-rr b[data-d="2026-11-08"]')).not.toHaveClass(/\bocc\b/);
    await fillWhen(page, { title: 'F2 WKST neu' });
    await save(page);
    expect((await detail(page, wk)).rrule).toMatch(/WKST=SU/);
    expect(await starts(page, wk, '2026-11-01', '2026-12-31')).toEqual(before);
    expect(await starts(page, un, '2026-11-09', '2026-11-14')).toEqual(['2026-11-09T09:00:00', '2026-11-10T09:00:00', '2026-11-11T09:00:00']);
    await openEdit(page, un, '2026-11-09', { scope: 'all' });
    await fillWhen(page, { title: 'F2 UNTIL neu' });
    await save(page);
    expect((await detail(page, un)).rrule).toMatch(/UNTIL=20261112T060000Z/);
    expect(await starts(page, un, '2026-11-09', '2026-11-14')).toEqual(['2026-11-09T09:00:00', '2026-11-10T09:00:00', '2026-11-11T09:00:00']);
    // UNTIL on the last occurrence (11th, 09:00 = 08:00Z): the start an hour later moves it along, the 11th stays
    const last = await make(page, { summary: 'F2 UNTIL letzte', start: '2026-11-09T09:00:00', end: '2026-11-09T09:30:00', rrule: 'FREQ=DAILY;UNTIL=20261111T080000Z' });
    keys.push(last);
    await openEdit(page, last, '2026-11-09', { scope: 'all' });
    await fillWhen(page, { from: '10:00', to: '10:30' });
    await save(page);
    expect(await starts(page, last, '2026-11-09', '2026-11-14')).toEqual(['2026-11-09T10:00:00', '2026-11-10T10:00:00', '2026-11-11T10:00:00']);
    expect((await detail(page, last)).rrule).toMatch(/UNTIL=20261111T090000Z/);
  } finally { for (const k of [wk, un, ...keys]) await api(page, 'DELETE', `/api/events/${k}`).catch(() => {}); }
});

test('series: monthly made yearly stays in its month (day of month and nth weekday)', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-11-15');
  const md = await make(page, { summary: 'F2 Jahrestag', start: '2026-11-15T09:00:00', end: '2026-11-15T10:00:00', rrule: 'FREQ=MONTHLY;BYMONTHDAY=15;COUNT=3' });
  const nth = await make(page, { summary: 'F2 Zweiter Dienstag', start: '2026-11-10T09:00:00', end: '2026-11-10T10:00:00', rrule: 'FREQ=MONTHLY;BYDAY=2TU;COUNT=3' });
  try {
    for (const [key, date, month] of [[md, '2026-11-15', 'BYMONTH=11'], [nth, '2026-11-10', 'BYMONTH=11']]) {
      await openEdit(page, key, date, { scope: 'all' });
      await page.locator('#ed-rr [data-w="freq"] button[data-v="YEARLY"]').click();
      await save(page);
      expect((await detail(page, key)).rrule).toContain(month);
      // once a year: nothing in December or January
      expect(await starts(page, key, '2026-11-16', '2027-02-01')).toEqual([]);
    }
    expect(await starts(page, md, '2027-11-15', '2027-11-16')).toEqual(['2027-11-15T09:00:00']);
    expect(await starts(page, nth, '2027-11-09', '2027-11-10')).toEqual(['2027-11-09T09:00:00']);
    // a stored YEARLY day of month without BYMONTH is a monthly rule in fact: shown as the raw rule, kept as it is
    const raw = await make(page, { summary: 'F2 Roh', start: '2026-11-15T12:00:00', end: '2026-11-15T13:00:00', rrule: 'FREQ=YEARLY;BYMONTHDAY=15;COUNT=2' });
    try {
      const rule = (await detail(page, raw)).rrule;
      await openEdit(page, raw, '2026-11-15', { scope: 'all' });
      await expect(page.locator('#ed-rr [data-w="freq"] button[data-v="RAW"]')).toHaveAttribute('aria-pressed', 'true');
      await fillWhen(page, { title: 'F2 Roh neu' });
      await save(page);
      expect((await detail(page, raw)).rrule).toBe(rule);
      expect(await starts(page, raw, '2026-12-15', '2026-12-16')).toEqual(['2026-12-15T12:00:00']); // as before: every month
    } finally { await api(page, 'DELETE', `/api/events/${raw}`).catch(() => {}); }
  } finally { for (const k of [md, nth]) await api(page, 'DELETE', `/api/events/${k}`).catch(() => {}); }
});

test('series in UTC / New York across DST: exceptions and extra dates keep their occurrence through saves', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-10-19');
  // UTC 08:00 daily from 19 October (10:00 CEST, 09:00 CET from the 26th); 2 November excluded
  const utc = await make(page, { summary: 'F2 UTC', start: '2026-10-19T08:00:00', end: '2026-10-19T09:00:00', rrule: 'FREQ=DAILY;COUNT=21', exdates: ['2026-11-02T08:00:00'], timezone: 'UTC' });
  // New York Monday 20:00 (Tuesday 02:00 here; 01:00 on 27 October, the US still on summer time); 26 October excluded
  const ny = await make(page, { summary: 'F2 NY', start: '2026-10-19T20:00:00', end: '2026-10-19T21:00:00', rrule: 'FREQ=WEEKLY;BYDAY=MO;COUNT=4', exdates: ['2026-10-26T20:00:00'], timezone: 'America/New_York' });
  // Berlin Monday 09:00 with an extra date at 15:00
  const rd = await make(page, { summary: 'F2 RDATE', start: '2026-11-09T09:00:00', end: '2026-11-09T10:00:00', rrule: 'FREQ=WEEKLY;COUNT=2', rdates: ['2026-11-11T15:00:00'] });
  try {
    expect(await starts(page, utc, '2026-11-02', '2026-11-03')).toEqual([]);
    expect(await starts(page, ny, '2026-10-27', '2026-10-28')).toEqual([]);
    // a new title only
    for (const [key, date, t] of [[utc, '2026-10-19', 'F2 UTC neu'], [ny, '2026-10-20', 'F2 NY neu'], [rd, '2026-11-09', 'F2 RDATE neu']]) {
      await openEdit(page, key, date, { scope: 'all' });
      await fillWhen(page, { title: t });
      await save(page);
    }
    expect(await starts(page, utc, '2026-11-02', '2026-11-03')).toEqual([]);
    expect(await starts(page, ny, '2026-10-27', '2026-10-28')).toEqual([]);
    expect(await starts(page, ny, '2026-11-03', '2026-11-04')).toEqual(['2026-11-03T02:00:00']);
    expect(await starts(page, rd, '2026-11-11', '2026-11-12')).toEqual(['2026-11-11T15:00:00']);
    // a day struck on the strip after the DST change (date + the form's 10:00): its 09:00 occurrence goes
    await openEdit(page, utc, '2026-10-19', { scope: 'all' });
    await page.locator('#ed-rr [data-w="mode"] button[data-v="ex"]').click();
    await page.locator('#ed-rr b[data-d="2026-11-04"]').click();
    await save(page);
    expect(await starts(page, utc, '2026-11-03', '2026-11-06')).toEqual(['2026-11-03T09:00:00', '2026-11-05T09:00:00']);
    // the start half an hour later: the exceptions move with it
    await openEdit(page, utc, '2026-10-19', { scope: 'all' });
    await fillWhen(page, { from: '10:30', to: '11:30' });
    await save(page);
    expect(await starts(page, utc, '2026-11-01', '2026-11-06')).toEqual(['2026-11-01T09:30:00', '2026-11-03T09:30:00', '2026-11-05T09:30:00']);
    // the start moved a week, to 26 October (CET), at the time it shows, 10:30: the series is at 09:30Z now; 2 and 4
    // November are still days of the daily series, so they stay skipped (strip.js `rrFollowDate`) and name the 09:30Z
    // occurrences of their days
    await openEdit(page, utc, '2026-10-19', { scope: 'all' });
    await fillWhen(page, { date: '2026-10-26' });
    await page.locator('#edform input[name="end_date"]').fill('2026-10-26');
    await save(page);
    expect(await starts(page, utc, '2026-11-01', '2026-11-06')).toEqual(['2026-11-01T10:30:00', '2026-11-03T10:30:00', '2026-11-05T10:30:00']);
  } finally { for (const k of [utc, ny, rd]) await api(page, 'DELETE', `/api/events/${k}`).catch(() => {}); }
});

test('delete names the version shown: a change made elsewhere since is not deleted', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-11-20');
  const key = await make(page, { summary: 'F2 Löschen alt', start: '2026-11-20T09:00:00', end: '2026-11-20T10:00:00' });
  try {
    await openEdit(page, key, '2026-11-20', { edit: false });
    // changed in another tab meanwhile
    const d = await detail(page, key);
    await api(page, 'PUT', `/api/events/${key}`, { ...d, summary: 'F2 Löschen neu' });
    const gone = page.waitForResponse(r => r.request().method() === 'DELETE' && r.url().includes(key.split('/')[2]));
    await page.locator('#ed-delete').click();
    await answer(page, true);
    const r = await gone;
    expect([r.status(), new URL(r.url()).searchParams.get('etag')]).toEqual([409, d.etag]);
    await expect(page.locator('#ed-error')).not.toBeEmpty(); // told, not asked as a save's conflict
    await expect(page.locator('.ask')).toHaveCount(0);
    expect((await detail(page, key)).summary).toBe('F2 Löschen neu');
  } finally { await api(page, 'DELETE', `/api/events/${key}`).catch(() => {}); }
});

test('series: a category rule locking the repeat keeps the exceptions; WKST alone is no difference', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-11-03');
  await api(page, 'PUT', '/api/category-rules/F2-Takt?scope=event', { repeat: { mode: 'lock', rrule: 'FREQ=WEEKLY;INTERVAL=2;BYDAY=TU' } });
  let key = null;
  try {
    key = await make(page, { summary: 'F2 Takt', start: '2026-11-03T09:00:00', end: '2026-11-03T10:00:00', rrule: 'FREQ=WEEKLY;INTERVAL=2;BYDAY=TU;WKST=SU', exdates: ['2026-11-17T09:00:00'], categories: ['F2-Takt'] });
    await page.reload();
    await openEdit(page, key, '2026-11-03', { scope: 'all' });
    await expect(page.locator('#ed-save')).toBeDisabled(); // the lock holds already: nothing adjusted
    await fillWhen(page, { title: 'F2 Takt neu' });
    await save(page);
    const d = await detail(page, key);
    expect([d.rrule.split(';').sort(), d.exdates]).toEqual([['BYDAY=TU', 'FREQ=WEEKLY', 'INTERVAL=2', 'WKST=SU'], ['2026-11-17T09:00:00']]);
    // a lock that does differ: the rule is applied, the exceptions stay
    await api(page, 'PUT', '/api/category-rules/F2-Takt?scope=event', { repeat: { mode: 'lock', rrule: 'FREQ=WEEKLY;BYDAY=TU' } });
    await page.reload();
    await openEdit(page, key, '2026-11-03', { scope: 'all' });
    await save(page);
    const d2 = await detail(page, key);
    expect([d2.rrule, d2.exdates]).toEqual(['FREQ=WEEKLY;BYDAY=TU', ['2026-11-17T09:00:00']]);
    await page.goto('/calendar?view=day&date=2026-11-03');
    await page.locator(`article.lnk[data-key="${key}"] h3`).click();
    await expect(page.locator('#ed-exdates .row')).toHaveCount(1);
  } finally {
    if (key) await api(page, 'DELETE', `/api/events/${key}`).catch(() => {});
    await api(page, 'DELETE', '/api/category-rules/F2-Takt?scope=event').catch(() => {});
  }
});

test('series: this and following opened on a moved occurrence moves the exceptions with the series time', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-11-02');
  const key = await make(page, { summary: 'F2 Verschoben', start: '2026-11-02T09:00:00', end: '2026-11-02T10:00:00', rrule: 'FREQ=WEEKLY;COUNT=5', exdates: ['2026-11-23T09:00:00'] });
  let rest = null;
  try {
    const o = await api(page, 'GET', `/api/events/${key}?at=2026-11-16T09:00:00`);
    await api(page, 'PUT', `/api/events/${key}`, { ...o, start: '2026-11-16T11:00:00', end: '2026-11-16T12:00:00' }); // that one alone at 11:00
    await openEdit(page, key, '2026-11-16', { scope: 'following' });
    await expect(page.locator('#edform input[name="from"]')).toHaveValue('09:00'); // the series' time, not the moved one's
    await fillWhen(page, { from: '12:00', to: '13:00' });
    await save(page);
    rest = (await api(page, 'GET', '/api/events?start=2026-11-16&end=2026-11-17')).find(e => e.summary === 'F2 Verschoben' && keyOf(e) !== key);
    const d = await detail(page, keyOf(rest));
    expect([d.start, d.exdates]).toEqual(['2026-11-16T12:00:00', ['2026-11-23T12:00:00']]);
    expect(await starts(page, keyOf(rest), '2026-11-23', '2026-12-10')).toEqual(['2026-11-30T12:00:00']); // the 23rd stays excluded
  } finally { for (const k of [key, rest && keyOf(rest)].filter(Boolean)) await api(page, 'DELETE', `/api/events/${k}`).catch(() => {}); }
});

/* "This and all following" from a date a THISANDFUTURE override moved (09:00 → 11:00 from 9 November): the series'
   exception (23 November, stored at its rule date 09:00) moves with the new series' time; it came back at 12:00 before
   (events/occurrence.rs `following_detail`). */
test('series: this and following after a this-and-future change keeps the exceptions', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-11-16');
  const csrf = await page.locator('meta[name=csrf]').getAttribute('content');
  const vtz = 'BEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\nBEGIN:DAYLIGHT\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0200\r\nTZNAME:CEST\r\nDTSTART:19700329T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU\r\nEND:DAYLIGHT\r\nBEGIN:STANDARD\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\nTZNAME:CET\r\nDTSTART:19701025T030000\r\nRRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n';
  const ev = 'BEGIN:VEVENT\r\nUID:f2-tf@e2e\r\nDTSTAMP:20261012T000000Z\r\nSUMMARY:F2 Ab hier\r\nDTSTART;TZID=Europe/Berlin:20261102T090000\r\nDTEND;TZID=Europe/Berlin:20261102T100000\r\nRRULE:FREQ=WEEKLY;COUNT=5\r\nEXDATE;TZID=Europe/Berlin:20261123T090000\r\nEND:VEVENT\r\n'
    + 'BEGIN:VEVENT\r\nUID:f2-tf@e2e\r\nDTSTAMP:20261012T000000Z\r\nSUMMARY:F2 Ab hier\r\nRECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:20261109T090000\r\nDTSTART;TZID=Europe/Berlin:20261109T110000\r\nDTEND;TZID=Europe/Berlin:20261109T120000\r\nEND:VEVENT\r\n';
  const r = await page.request.post(`/settings/import/calendars/${CAL.privat}`, { data: `BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//e2e//EN\r\n${vtz}${ev}END:VCALENDAR\r\n`, headers: { 'Content-Type': 'text/plain', 'X-CSRF-Token': csrf, Origin: new URL(page.url()).origin } });
  expect(r.ok(), await r.text()).toBe(true);
  const key = keyOf(await one(page, '2026-11-16', 'F2 Ab hier'));
  let rest = null;
  try {
    expect(await starts(page, key, '2026-11-01', '2026-12-05')).toEqual(['2026-11-02T09:00:00', '2026-11-09T11:00:00', '2026-11-16T11:00:00', '2026-11-30T11:00:00']);
    await openEdit(page, key, '2026-11-16', { scope: 'following' });
    await expect(page.locator('#edform input[name="from"]')).toHaveValue('11:00'); // the time the views show there
    await fillWhen(page, { from: '12:00', to: '13:00' });
    await save(page);
    rest = (await api(page, 'GET', '/api/events?start=2026-11-16&end=2026-11-17')).find(e => e.summary === 'F2 Ab hier' && keyOf(e) !== key);
    expect(await starts(page, keyOf(rest), '2026-11-01', '2026-12-05')).toEqual(['2026-11-16T12:00:00', '2026-11-30T12:00:00']); // the 23rd stays excluded
    expect(await starts(page, key, '2026-11-01', '2026-12-05')).toEqual(['2026-11-02T09:00:00', '2026-11-09T11:00:00']);
  } finally { for (const k of [key, rest && keyOf(rest)].filter(Boolean)) await api(page, 'DELETE', `/api/events/${k}`).catch(() => {}); }
});

/* The same from a date a THISANDFUTURE override moved a day (Monday 9 November → Tuesday 10th) on a Mondays rule
   (BYDAY=MO), saved with a new title only: the new series keeps the Tuesdays the views showed and the excluded one (24
   November, stored at its rule date Monday 23rd). Before, the rule stayed on Mondays beside the moved exception. */
test('series: this and following after a this-and-future day move keeps its weekdays and exceptions', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-11-17');
  const csrf = await page.locator('meta[name=csrf]').getAttribute('content');
  const vtz = 'BEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\nBEGIN:DAYLIGHT\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0200\r\nTZNAME:CEST\r\nDTSTART:19700329T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU\r\nEND:DAYLIGHT\r\nBEGIN:STANDARD\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\nTZNAME:CET\r\nDTSTART:19701025T030000\r\nRRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n';
  const ev = 'BEGIN:VEVENT\r\nUID:f2-tfd@e2e\r\nDTSTAMP:20261012T000000Z\r\nSUMMARY:F2 Ab Dienstag\r\nDTSTART;TZID=Europe/Berlin:20261102T090000\r\nDTEND;TZID=Europe/Berlin:20261102T100000\r\nRRULE:FREQ=WEEKLY;BYDAY=MO;COUNT=6\r\nEXDATE;TZID=Europe/Berlin:20261123T090000\r\nEND:VEVENT\r\n'
    + 'BEGIN:VEVENT\r\nUID:f2-tfd@e2e\r\nDTSTAMP:20261012T000000Z\r\nSUMMARY:F2 Ab Dienstag\r\nRECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:20261109T090000\r\nDTSTART;TZID=Europe/Berlin:20261110T090000\r\nDTEND;TZID=Europe/Berlin:20261110T100000\r\nEND:VEVENT\r\n';
  const r = await page.request.post(`/settings/import/calendars/${CAL.privat}`, { data: `BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//e2e//EN\r\n${vtz}${ev}END:VCALENDAR\r\n`, headers: { 'Content-Type': 'text/plain', 'X-CSRF-Token': csrf, Origin: new URL(page.url()).origin } });
  expect(r.ok(), await r.text()).toBe(true);
  const key = keyOf(await one(page, '2026-11-17', 'F2 Ab Dienstag'));
  let rest = null;
  try {
    expect(await starts(page, key, '2026-11-01', '2026-12-15')).toEqual(['2026-11-02T09:00:00', '2026-11-10T09:00:00', '2026-11-17T09:00:00', '2026-12-01T09:00:00', '2026-12-08T09:00:00']);
    await openEdit(page, key, '2026-11-17', { scope: 'following' });
    await fillWhen(page, { title: 'F2 Ab Dienstag neu' });
    await save(page);
    const split = (await api(page, 'GET', '/api/events?start=2026-11-01&end=2026-12-15')).filter(e => e.summary === 'F2 Ab Dienstag neu');
    rest = split[0] || null;
    expect(split.map(e => e.start)).toEqual(['2026-11-17T09:00:00', '2026-12-01T09:00:00', '2026-12-08T09:00:00']); // Tuesdays; the 24th stays excluded
    expect(await starts(page, key, '2026-11-01', '2026-12-15')).toEqual(['2026-11-02T09:00:00', '2026-11-10T09:00:00']);
  } finally { for (const k of [key, rest && keyOf(rest)].filter(Boolean)) await api(page, 'DELETE', `/api/events/${k}`).catch(() => {}); }
});

/** Imports one VEVENT block (and its overrides) into the private calendar; returns the key of the instance `summary`
 *  shows on `date`. A Berlin VTIMEZONE goes along for TZID values. */
async function importSeries(page, blocks, date, summary) {
  await page.goto(`/calendar?view=day&date=${date}`);
  const csrf = await page.locator('meta[name=csrf]').getAttribute('content');
  const vtz = 'BEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\nBEGIN:DAYLIGHT\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0200\r\nTZNAME:CEST\r\nDTSTART:19700329T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU\r\nEND:DAYLIGHT\r\nBEGIN:STANDARD\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\nTZNAME:CET\r\nDTSTART:19701025T030000\r\nRRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n';
  const r = await page.request.post(`/settings/import/calendars/${CAL.privat}`, { data: `BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//e2e//EN\r\n${blocks.includes('TZID=') ? vtz : ''}${blocks.replace(/\r?\n/g, '\r\n')}END:VCALENDAR\r\n`, headers: { 'Content-Type': 'text/plain', 'X-CSRF-Token': csrf, Origin: new URL(page.url()).origin } });
  expect(r.ok(), await r.text()).toBe(true);
  return keyOf(await one(page, date, summary));
}
const strip = (page, day) => page.locator(`#ed-rr b[data-d="${day}"]`);

/* A whole series whose start date moves keeps its skipped dates skipped (USER decision): an exception whose day is no
   longer a date of the series moves to the moved day where that is one (a weekly series Monday → Tuesday), an extra
   date with it where the series' dates follow its start; an exception whose day the series still has stays (a daily
   series, BYDAY, a move by whole weeks: `rrFollowDate`). The strip shows it before the save; a day freed or struck on
   it afterwards is what is saved. Before, every exception stayed on its calendar day. */
test('series: moving the start date moves the exceptions and extra dates with their occurrences', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-11-02');
  // Monday 09:00 weekly, 16 November skipped, an extra Wednesday 4 November 15:00
  const wk = await make(page, { summary: 'F2 Wandert', start: '2026-11-02T09:00:00', end: '2026-11-02T10:00:00', rrule: 'FREQ=WEEKLY;COUNT=5', exdates: ['2026-11-16T09:00:00'], rdates: ['2026-11-04T15:00:00'] });
  // the same on Mondays by name
  const by = await make(page, { summary: 'F2 Montags', start: '2026-11-02T09:00:00', end: '2026-11-02T10:00:00', rrule: 'FREQ=WEEKLY;BYDAY=MO;COUNT=5', exdates: ['2026-11-16T09:00:00'] });
  // whole days, daily, 5 November skipped
  const ad = await make(page, { summary: 'F2 Ganztags', start: '2026-11-02T00:00:00', end: '2026-11-03T00:00:00', all_day: true, rrule: 'FREQ=DAILY;COUNT=7', exdates: ['2026-11-05'] });
  // Berlin daily 09:00 from 19 October (CEST) with 2 November (CET) skipped
  const dst = await make(page, { summary: 'F2 Herbst', start: '2026-10-19T09:00:00', end: '2026-10-19T10:00:00', rrule: 'FREQ=DAILY;COUNT=20', exdates: ['2026-11-02T09:00:00'] });
  try {
    // a day later and an hour later: the strip moves the exception (16 → 17) and the extra date (4 → 5) before the save
    await openEdit(page, wk, '2026-11-02', { scope: 'all' });
    await expect(strip(page, '2026-11-16')).toHaveClass(/\bex\b/);
    await fillWhen(page, { date: '2026-11-03', from: '10:00', to: '11:00' });
    await expect(strip(page, '2026-11-17')).toHaveClass(/\bex\b/);
    await expect(strip(page, '2026-11-16')).not.toHaveClass(/\bex\b/);
    await expect(strip(page, '2026-11-05')).toHaveClass(/\brd\b/);
    await save(page);
    expect(await starts(page, wk, '2026-11-01', '2026-12-05')).toEqual(['2026-11-03T10:00:00', '2026-11-05T16:00:00', '2026-11-10T10:00:00', '2026-11-24T10:00:00', '2026-12-01T10:00:00']);
    // a day back again, then the moved exception freed and another day struck on the strip: those choices are saved
    await openEdit(page, wk, '2026-11-03', { scope: 'all' });
    await fillWhen(page, { date: '2026-11-02' });
    await expect(strip(page, '2026-11-16')).toHaveClass(/\bex\b/);
    await page.locator('#ed-rr [data-w="mode"] button[data-v="ex"]').click();
    await strip(page, '2026-11-16').click();
    await strip(page, '2026-11-23').click();
    await save(page);
    expect(await starts(page, wk, '2026-11-01', '2026-12-05')).toEqual(['2026-11-02T10:00:00', '2026-11-04T16:00:00', '2026-11-09T10:00:00', '2026-11-16T10:00:00', '2026-11-30T10:00:00']);
    // BYDAY=MO: the Mondays stay, and so does the skipped one
    await openEdit(page, by, '2026-11-02', { scope: 'all' });
    await fillWhen(page, { date: '2026-11-03' });
    await expect(strip(page, '2026-11-16')).toHaveClass(/\bex\b/);
    await save(page);
    expect((await detail(page, by)).exdates).toEqual(['2026-11-16T09:00:00']);
    expect(await starts(page, by, '2026-11-16', '2026-11-17')).toEqual([]);
    // whole days, daily, two days later: 5 November is still one of its days and stays skipped
    await openEdit(page, ad, '2026-11-02', { scope: 'all' });
    await fillWhen(page, { date: '2026-11-04' });
    await page.locator('#edform input[name="end_date"]').fill('2026-11-04');
    await save(page);
    expect((await detail(page, ad)).exdates).toEqual(['2026-11-05']);
    expect((await starts(page, ad, '2026-11-01', '2026-11-12')).map(s => s.slice(0, 10))).toEqual(['2026-11-04', '2026-11-06', '2026-11-07', '2026-11-08', '2026-11-09', '2026-11-10']);
    // Berlin daily across the DST change, a week later: 2 November (CET) stays skipped
    await openEdit(page, dst, '2026-10-19', { scope: 'all' });
    await fillWhen(page, { date: '2026-10-26' });
    await save(page);
    expect(await starts(page, dst, '2026-11-01', '2026-11-04')).toEqual(['2026-11-01T09:00:00', '2026-11-03T09:00:00']);
  } finally { for (const k of [wk, by, ad, dst]) await api(page, 'DELETE', `/api/events/${k}`).catch(() => {}); }
});

/* Named days and moves within the series' own days leave a skipped date where it is, so it stays skipped and no date
   shown before goes: BYDAY=MO,WE started on its Wednesday instead (16 November is still a Monday of it), BYDAY=MO a week
   later, weekly a week later (its extra date stays too). */
test('series: a moved start date leaves a skipped date where the series still has it', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-11-02');
  const mw = await make(page, { summary: 'F2 MoMi', start: '2026-11-02T09:00:00', end: '2026-11-02T10:00:00', rrule: 'FREQ=WEEKLY;BYDAY=MO,WE;COUNT=8', exdates: ['2026-11-16T09:00:00'] });
  const mo = await make(page, { summary: 'F2 Mo', start: '2026-11-02T09:00:00', end: '2026-11-02T10:00:00', rrule: 'FREQ=WEEKLY;BYDAY=MO;COUNT=6', exdates: ['2026-11-16T09:00:00'] });
  const wk = await make(page, { summary: 'F2 Woche', start: '2026-11-02T09:00:00', end: '2026-11-02T10:00:00', rrule: 'FREQ=WEEKLY;COUNT=5', exdates: ['2026-11-16T09:00:00'], rdates: ['2026-11-04T15:00:00'] });
  try {
    for (const [key, date] of [[mw, '2026-11-04'], [mo, '2026-11-09'], [wk, '2026-11-09']]) {
      await openEdit(page, key, '2026-11-02', { scope: 'all' });
      await fillWhen(page, { date });
      await expect(strip(page, '2026-11-16')).toHaveClass(/\bex\b/);
      await save(page);
      expect((await detail(page, key)).exdates, key).toEqual(['2026-11-16T09:00:00']);
      expect(await starts(page, key, '2026-11-16', '2026-11-17'), key).toEqual([]);
    }
    expect(await starts(page, mw, '2026-11-17', '2026-11-19')).toEqual(['2026-11-18T09:00:00']);
    expect(await starts(page, mo, '2026-11-23', '2026-11-24')).toEqual(['2026-11-23T09:00:00']);
    expect((await detail(page, wk)).rdates).toEqual(['2026-11-04T15:00:00']);
  } finally { for (const k of [mw, mo, wk]) await api(page, 'DELETE', `/api/events/${k}`).catch(() => {}); }
});

/* A date cleared before the new one is typed still moves a weekly series' skipped Monday to its Tuesday: the last valid
   date is the base (`rrFollowDate`); before, the cleared value became the base and nothing moved. */
test('series: a start date cleared before the new one is typed still moves the skipped date', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-11-02');
  const cl = await make(page, { summary: 'F2 Leer', start: '2026-11-02T09:00:00', end: '2026-11-02T10:00:00', rrule: 'FREQ=WEEKLY;COUNT=5', exdates: ['2026-11-16T09:00:00'] });
  try {
    // cleared, then the Tuesday typed: Monday 16 → Tuesday 17
    await openEdit(page, cl, '2026-11-02', { scope: 'all' });
    await page.locator('#edform input[name="date"]').fill('');
    await page.locator('#edform input[name="date"]').fill('2026-11-03');
    await expect(strip(page, '2026-11-17')).toHaveClass(/\bex\b/);
    await save(page);
    expect((await detail(page, cl)).exdates).toEqual(['2026-11-17T09:00:00']);
  } finally { await api(page, 'DELETE', `/api/events/${cl}`).catch(() => {}); }
});

/* The same for a floating series (its wall clock in any zone) and for one with a THISANDFUTURE change (09:00 → 11:00
   from 9 November): moved a day later, the change's own start stays (it is its own value, `merge_overrides`), so the
   dates after it keep showing at 11:00 on Mondays, and the skipped 23 November (stored at its rule date 09:00) stays
   skipped. */
test('series: moving the start date of a floating series or one with a this-and-future change keeps the skipped dates', async ({ page }) => {
  const fl = await importSeries(page, 'BEGIN:VEVENT\nUID:f2-float@e2e\nDTSTAMP:20261012T000000Z\nSUMMARY:F2 Schwebend\nDTSTART:20261102T090000\nDTEND:20261102T100000\nRRULE:FREQ=WEEKLY;COUNT=4\nEXDATE:20261116T090000\nEND:VEVENT\n', '2026-11-02', 'F2 Schwebend');
  const tf = await importSeries(page, 'BEGIN:VEVENT\nUID:f2-tfmove@e2e\nDTSTAMP:20261012T000000Z\nSUMMARY:F2 Ab hier verschoben\nDTSTART;TZID=Europe/Berlin:20261102T090000\nDTEND;TZID=Europe/Berlin:20261102T100000\nRRULE:FREQ=WEEKLY;COUNT=5\nEXDATE;TZID=Europe/Berlin:20261123T090000\nEND:VEVENT\n'
    + 'BEGIN:VEVENT\nUID:f2-tfmove@e2e\nDTSTAMP:20261012T000000Z\nSUMMARY:F2 Ab hier verschoben\nRECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:20261109T090000\nDTSTART;TZID=Europe/Berlin:20261109T110000\nDTEND;TZID=Europe/Berlin:20261109T120000\nEND:VEVENT\n', '2026-11-02', 'F2 Ab hier verschoben');
  try {
    await openEdit(page, fl, '2026-11-02', { scope: 'all' });
    await fillWhen(page, { date: '2026-11-03' });
    await save(page);
    expect(await starts(page, fl, '2026-11-01', '2026-12-01')).toEqual(['2026-11-03T09:00:00', '2026-11-10T09:00:00', '2026-11-24T09:00:00']);
    expect(await starts(page, tf, '2026-11-01', '2026-12-05')).toEqual(['2026-11-02T09:00:00', '2026-11-09T11:00:00', '2026-11-16T11:00:00', '2026-11-30T11:00:00']);
    await openEdit(page, tf, '2026-11-02', { scope: 'all' });
    await fillWhen(page, { date: '2026-11-03' });
    await save(page);
    expect(await starts(page, tf, '2026-11-01', '2026-12-05')).toEqual(['2026-11-03T09:00:00', '2026-11-09T11:00:00', '2026-11-16T11:00:00', '2026-11-30T11:00:00']);
  } finally { for (const k of [fl, tf]) await api(page, 'DELETE', `/api/events/${k}`).catch(() => {}); }
});

test('series: a rule lock differing only by a WKST that moves dates is applied', async ({ page }) => {
  await page.goto('/calendar?view=day&date=2026-11-03');
  // every other week on Tuesday and Sunday: with WKST=SU the Sunday after the start is another week than with Monday weeks
  await api(page, 'PUT', '/api/category-rules/F2-Woche?scope=event', { repeat: { mode: 'lock', rrule: 'FREQ=WEEKLY;INTERVAL=2;BYDAY=TU,SU' } });
  let key = null;
  try {
    key = await make(page, { summary: 'F2 Woche', start: '2026-11-03T09:00:00', end: '2026-11-03T10:00:00', rrule: 'FREQ=WEEKLY;INTERVAL=2;BYDAY=TU,SU;WKST=SU', categories: ['F2-Woche'] });
    await page.reload();
    await openEdit(page, key, '2026-11-03', { scope: 'all' });
    await save(page); // the lock adjusted the rule on opening: there is something to save
    expect((await detail(page, key)).rrule).not.toMatch(/WKST=SU/);
    expect(await starts(page, key, '2026-11-01', '2026-11-30')).toContain('2026-11-08T09:00:00'); // Monday weeks now
  } finally {
    if (key) await api(page, 'DELETE', `/api/events/${key}`).catch(() => {});
    await api(page, 'DELETE', '/api/category-rules/F2-Woche?scope=event').catch(() => {});
  }
});
