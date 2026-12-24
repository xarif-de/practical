// The search field's filter button and value list, the "all results" dialog's ticks, the form for many entries and its undo.
import { test, expect } from '../lib/test.mjs';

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
  await expect(pop.locator('.r')).toHaveCount(5);
  await expect(pop.locator('code')).toHaveText(['termin:', 'kontakt:', 'aufgabe:', 'category:', 'source:']);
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
