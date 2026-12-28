// The search field's filter button and value list, the "all results" dialog's ticks, the form for many entries and its undo.
import { api, test, expect } from '../lib/test.mjs';
import { createApi, detail } from './_editor.mjs';

async function dialog(page, v) {
  await page.goto('/settings');
  await page.locator('#q').fill(v);
  await page.locator('#q').press('Enter');
  const dlg = page.locator('.sdlg');
  await expect(dlg.locator('.sd-list .r').first()).toBeVisible();
  return dlg;
}

test('the button inserts a filter; its values are offered, narrowed and quoted', async ({ page }) => {
  await page.goto('/settings');
  const q = page.locator('#q'), pop = page.locator('.usearch .kwpop');
  await page.locator('.usearch .kwb').click();
  await expect(pop.locator('.r')).toHaveCount(7);
  await expect(pop.locator('code')).toHaveText(['termin:', 'kontakt:', 'aufgabe:', 'category:', 'source:', 'title:', 'color:']);
  await q.press('ArrowDown');
  await q.press('Enter');
  await expect(q).toHaveValue('kontakt: ');
  // another kind takes its place
  await page.locator('.usearch .kwb').click();
  await pop.locator('.r', { hasText: 'termin:' }).click();
  await expect(q).toHaveValue('termin: ');
  await page.locator('.usearch .kwb').click();
  await pop.locator('.r', { hasText: 'source:' }).click();
  await expect(q).toHaveValue('termin: source:');
  await expect(pop.locator('h5')).toHaveText([/Kalender/]); // events: no address books
  const name = (await pop.locator('.r b').first().evaluate(b => b.firstChild.textContent)).trim();
  await q.pressSequentially(name.slice(0, 3));
  await expect(pop.locator('.r.on')).toContainText(name.slice(0, 3));
  await q.press('Tab');
  await expect(q).toHaveValue(/^termin: source:("[^"]+"|\S+) $/);
  await expect(page.locator('#sres')).toBeVisible();
  await expect(pop).toBeHidden();
  // Escape closes the list only
  await page.locator('.usearch .kwb').click();
  await q.press('Escape');
  await expect(pop).toBeHidden();
  await expect(q).toBeFocused();
});

test('ticks, a form with shared and differing values, one save, one undo', async ({ page }) => {
  const dlg = await dialog(page, 'termin: Radtour');
  const rows = dlg.locator('.pk');
  await expect(dlg.locator('[data-edit=event]')).toBeDisabled();
  await dlg.locator('[data-all=event]').click();
  await expect(dlg.locator('[data-edit=event]')).toBeEnabled();
  await dlg.locator('[data-none=event]').click();
  await expect(dlg.locator('[data-pick]:checked')).toHaveCount(0);
  await dlg.locator('[data-all=event]').click();
  const n = await dlg.locator('[data-pick]:checked').count();
  expect(n).toBeGreaterThan(0);
  expect(n).toBeLessThanOrEqual(await rows.count());
  await dlg.locator('[data-edit=event]').click();
  const form = page.locator('.ed.bulk');
  await expect(form.locator('h2').first()).toContainText('bearbeiten');
  await expect(form.locator('[data-save]')).toBeDisabled();
  await form.locator('[name=location]').fill('Bastei');
  await expect(form.locator('[data-save]')).toBeEnabled(); // while the field still has the focus
  await form.locator('.cat-in').fill('Bulkprobe');
  await form.locator('.cat-in').press('Enter');
  await expect(form.locator('.tg.add')).toContainText('Bulkprobe');
  await expect(form.locator('footer')).toContainText('2 Änderungen');
  // Escape asks, "no" keeps the form
  await page.keyboard.press('Escape');
  await page.locator('.ask [data-a="0"]').click();
  await expect(form).toBeVisible();
  await form.locator('[data-save]').click();
  const ask = page.locator('.ask:not(.sdlg-wrap)');
  await expect(ask.locator('.bk-list li')).toHaveCount(2);
  await ask.locator('[data-a="1"]').click();
  await expect(form).toHaveCount(0);
  await expect(page.locator('.toast')).toContainText('geändert');
  await expect.poll(async () => (await (await page.request.get('/api/search?q=category:Bulkprobe&all=1')).json()).totals.events).toBe(n);
  await page.locator('.toast-act').click();
  await expect(page.locator('.toast')).toContainText('Rückgängig gemacht');
  expect((await (await page.request.get('/api/search?q=category:Bulkprobe&all=1')).json()).totals.events).toBe(0);
  await expect(dlg).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(dlg).toHaveCount(0);
});

test('contacts: the address book is a choice, two contacts are deleted and brought back', async ({ page }) => {
  const dlg = await dialog(page, 'kontakt: albrecht');
  await expect(dlg.locator('[data-pick]')).toHaveCount(2);
  await dlg.locator('[data-pick]').first().click();
  await dlg.locator('[data-pick]').nth(1).click({ modifiers: ['Shift'] });
  await expect(dlg.locator('[data-pick]:checked')).toHaveCount(2);
  await dlg.locator('[data-edit=contact]').click();
  const form = page.locator('.ed.bulk');
  await expect(form.locator('[name=source] option:not([data-mix])').first()).toBeAttached();
  await expect(form.locator('[name=org]')).toBeVisible();
  await expect(form.locator('[name=title]')).toHaveCount(0);
  await form.locator('footer [data-del]').click();
  await page.locator('.ask .btn-primary.danger').click();
  await expect(page.locator('.toast')).toContainText('2 Kontakte gelöscht');
  await expect(dlg.locator('[data-pick]')).toHaveCount(0);
  await page.locator('.toast-act').click();
  await expect(dlg.locator('[data-pick]')).toHaveCount(2);
});

test('Save takes along what is typed: the field with the focus, a category not entered yet', async ({ page }) => {
  const dlg = await dialog(page, 'kontakt: albrecht');
  await dlg.locator('[data-all=contact]').click();
  await dlg.locator('[data-edit=contact]').click();
  const form = page.locator('.ed.bulk'), ask = page.locator('.ask:not(.sdlg-wrap)');
  await form.locator('[name=job]').fill('Leitung');
  await form.locator('[data-save]').click();
  await expect(ask.locator('.bk-list li')).toHaveText([/Position\s*Leitung/]);
  await ask.locator('[data-a="0"]').click();
  await form.locator('[data-undo=job]').click();
  await expect(form.locator('[data-save]')).toBeDisabled();
  await form.locator('.cat-in').fill('Getippt');
  await form.locator('[data-save]').click();
  await expect(ask.locator('.bk-list li')).toHaveText([/Getippt/]);
  await ask.locator('[data-a="0"]').click();
});

test('a category nobody carries yet is offered; its locks show, hold and go again; all day', async ({ page }) => {
  await page.goto('/calendar');
  await api(page, 'PUT', '/api/category-rules/B7Dienst?scope=event', { title: { mode: 'lock', value: 'B7 Bereit' }, when: { all_day: { mode: 'lock', value: true }, color: { mode: 'lock', value: '#00c7be' } } });
  const keys = []; for (const d of ['02', '03']) keys.push(await createApi(page, { summary: 'B7 Nacht', start: `2026-11-${d}T20:00:00`, end: `2026-11-${d}T21:00:00` }));
  const dlg = await dialog(page, 'title:"B7 Nacht"');
  await dlg.locator('[data-all=event]').click();
  await dlg.locator('[data-edit=event]').click();
  const form = page.locator('.ed.bulk'), f = k => form.locator(`[data-f=${k}]`), ask = page.locator('.ask:not(.sdlg-wrap)');
  await expect(form.locator('.ct-tag', { hasText: 'B7Dienst' })).toBeVisible();
  // the times go with all day and come back with it
  await form.locator('[name=allday]').selectOption('1');
  await expect(form.locator('[name=from]')).toBeDisabled();
  await f('allday').locator('[data-undo]').click();
  await expect(form.locator('[name=from]')).toBeEnabled();
  // typed: the suggestion under the field, Enter takes it
  await form.locator('.cat-in').pressSequentially('b7d');
  await expect(page.locator('.rrpop .ct-hit').first()).toContainText('B7Dienst');
  await page.keyboard.press('Escape');
  await expect(page.locator('.rrpop')).toHaveCount(0);
  await expect(form).toBeVisible();
  await form.locator('.cat-in').pressSequentially('i');
  await expect(page.locator('.rrpop .ct-hit').first()).toContainText('B7Dienst');
  await form.locator('.cat-in').press('Enter');
  await expect(form.locator('.tg.add')).toContainText('B7Dienst');
  await expect(form.locator('[name=title]')).toHaveValue('B7 Bereit');
  await expect(form.locator('[name=title]')).toBeDisabled();
  await expect(f('allday')).toContainText('Vorgabe · B7Dienst');
  await expect(form.locator('footer')).toContainText('3 Änderungen');
  await form.locator('[data-ctu]').click();
  await expect(form.locator('[name=title]')).toHaveValue('B7 Nacht');
  await expect(form.locator('[name=title]')).toBeEnabled();
  await expect(form.locator('[data-save]')).toBeDisabled();
  await form.locator('.ct-tag', { hasText: 'B7Dienst' }).click();
  await form.locator('[data-save]').click();
  await expect(ask.locator('.bk-list li')).toHaveText([/Ganztägig.*Vorgabe · B7Dienst\s*ja/, /Titel.*Vorgabe · B7Dienst\s*B7 Bereit/, /Kategorie hinzufügen\s*B7Dienst/]);
  await ask.locator('[data-a="1"]').click();
  await expect(form).toHaveCount(0);
  for (const k of keys) expect(await detail(page, k)).toMatchObject({ summary: 'B7 Bereit', all_day: true, categories: ['B7Dienst'] });
  await page.locator('.toast-act').click();
  await expect(page.locator('.toast')).toContainText('Rückgängig gemacht');
  await api(page, 'DELETE', '/api/category-rules/B7Dienst?scope=event');
});

test('a time for entries of which some are all day says so, and back to times needs a beginning', async ({ page }) => {
  await page.goto('/calendar');
  await createApi(page, { summary: 'B8 Mix', start: '2026-11-05T20:00:00', end: '2026-11-05T21:00:00' });
  await createApi(page, { summary: 'B8 Mix', start: '2026-11-06T00:00:00', end: '2026-11-07T00:00:00', all_day: true });
  const dlg = await dialog(page, 'title:"B8 Mix"');
  await dlg.locator('[data-all=event]').click();
  await dlg.locator('[data-edit=event]').click();
  const form = page.locator('.ed.bulk');
  await expect(form.locator('[data-f=allday] select')).toHaveClass(/mix/);
  await form.locator('[name=from]').fill('09:00');
  await form.locator('[name=from]').press('Enter');
  await expect(form.locator('[name=allday]')).toHaveValue('0');
  await form.locator('[data-undo=from]').click();
  await expect(form.locator('[data-f=allday] select')).toHaveClass(/mix/);
  await form.locator('[name=allday]').selectOption('0');
  await expect(form.locator('footer')).toContainText('Von');
  await expect(form.locator('[data-save]')).toBeDisabled();
  await form.locator('[name=from]').fill('09:00');
  await form.locator('[name=from]').press('Enter');
  await expect(form.locator('[data-save]')).toBeEnabled();
  // whole days keep the time given aside; back to "various" the time says "timed" by itself again, and cleared it says nothing
  await form.locator('[name=allday]').selectOption('1');
  await expect(form.locator('[name=from]')).toBeDisabled();
  await expect(form.locator('footer')).toContainText('1 Änderung');
  await form.locator('[data-undo=allday]').click();
  await expect(form.locator('[name=from]')).toHaveValue('09:00');
  await expect(form.locator('[name=allday]')).toHaveValue('0');
  await expect(form.locator('footer')).toContainText('2 Änderungen');
  await form.locator('[name=from]').fill('');
  await form.locator('[name=from]').press('Enter');
  await expect(form.locator('[data-f=allday] select')).toHaveClass(/mix/);
  await expect(form.locator('[data-save]')).toBeDisabled();
  // typed digit by digit, over a time that is there and into an empty field: the input stays while it is typed into
  await form.locator('[name=from]').fill('09:00');
  for (const k of ['from', 'to']) {
    await form.locator(`[name=${k}]`).press('Tab'); // whatever part it stands at, it begins at the first again
    await form.locator(`[name=${k}]`).blur();
    await form.locator(`[name=${k}]`).focus();
    await page.keyboard.type(k === 'from' ? '1730' : '1845');
    await expect(form.locator(`[name=${k}]`)).toHaveValue(k === 'from' ? '17:30' : '18:45');
  }
  await expect(form.locator('footer')).toContainText('3 Änderungen');
  // emptied and left: what was there before
  await form.locator('[name=to]').fill('');
  await form.locator('[name=location]').focus();
  await expect(form.locator('[data-f=to] .mixl')).toBeVisible();
  await expect(form.locator('footer')).toContainText('2 Änderungen');
});

test('the locks follow the calendar the entries go to; Ctrl+Enter saves from the category field', async ({ page }) => {
  await page.goto('/calendar');
  await api(page, 'PUT', '/api/category-rules/B9Dienst?scope=event', { title: { mode: 'lock', value: 'B9 Fest' } });
  const key = await createApi(page, { summary: 'B9 Eins', start: '2026-11-09T20:00:00', end: '2026-11-09T21:00:00' });
  // one of the calendars offered is someone else's
  await page.route('**/api/search/values', async r => { const x = await r.fetch(), v = await x.json(); const s = v.sources.find(s => !s.book && !s.read_only && s.components.includes('VEVENT') && !key.startsWith(s.key + '/')); s.share = true; await r.fulfill({ response: x, json: v }); });
  const dlg = await dialog(page, 'title:"B9 Eins"');
  await dlg.locator('[data-all=event]').click();
  await dlg.locator('[data-edit=event]').click();
  const form = page.locator('.ed.bulk'), title = form.locator('[name=title]');
  const share = (await page.evaluate(() => practical.req('/api/search/values').then(r => r.data.sources.find(s => s.share)))).key;
  await form.locator('.ct-tag', { hasText: 'B9Dienst' }).click();
  await expect(title).toBeDisabled();
  // a category typed but not entered stays while the calendar changes
  await form.locator('.cat-in').fill('B9 getippt');
  await form.locator('[name=source]').selectOption(share);
  await expect(form.locator('.cat-in')).toHaveValue('B9 getippt');
  await form.locator('.cat-in').fill('');
  await expect(title).toBeEnabled();
  await expect(title).toHaveValue('B9 Eins');
  await form.locator('[data-undo=source]').click();
  await expect(title).toBeDisabled();
  await form.locator('.cat-in').focus();
  await page.keyboard.press('Control+Enter');
  await expect(page.locator('.ask:not(.sdlg-wrap) .bk-list li')).toHaveCount(2);
  await page.locator('.ask:not(.sdlg-wrap) [data-a="0"]').click();
  await api(page, 'DELETE', '/api/category-rules/B9Dienst?scope=event');
});
