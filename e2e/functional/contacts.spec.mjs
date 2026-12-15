// Contacts page, end to end (inventory §2.6, §3 contacts rows). Every write targets contacts this file
// creates (prefix "F3 "); picker choices are restored. Outcomes are read back after a reload and via the API.
import { test, expect, api, settle } from '../lib/test.mjs';

const AB = 'alice/5eed0000-0000-4000-8000-000000000011'; // "Freunde" (fixture)
const ANNA = `${AB}/c-anna@seed`;

const li = (page, name) => page.locator(`.list li[data-name="${name}"]`);
const waitFor = (page, method, re) => page.waitForResponse(r => r.request().method() === method && re.test(new URL(r.url()).pathname));

async function list(page) {
  await page.goto('/contacts');
  await expect(page.locator('.list li[data-key]').first()).toBeVisible();
}
async function table(page) {
  await page.goto('/contacts?view=table');
  await expect(page.locator('#contacts.view-table')).toBeVisible();
}
/** A contact through the API (setup for tests that exercise something else); returns its key. */
async function seedContact(page, given, family, extra = {}) {
  if (!page.url().includes('/contacts')) await list(page);
  const { id } = await api(page, 'POST', '/api/contacts', { principal: 'alice', ab_id: AB.split('/')[1], given, family, full_name: `${given} ${family}`, ...extra });
  return `${AB}/${id}`;
}
async function openContact(page, name) {
  await li(page, name).click();
  await expect(page.locator('#ctform input[name=full_name]')).toHaveValue(name);
}
async function yes(page) {
  await expect(page.locator('.ask')).toBeVisible();
  await page.click('.ask [data-a="1"]');
}

test('create a contact in the editor: name, phone, e-mail, birthday', async ({ page }) => {
  await list(page);
  await expect(page.locator('#ctform.new')).toBeVisible(); // ≥1100: the new-contact form sits beside the list
  await page.fill('#ctform input[name=given]', 'F3 Clara');
  await page.fill('#ctform input[name=family]', 'Neumann');
  await expect(page.locator('#ctform input[name=full_name]')).toHaveValue('F3 Clara Neumann');
  await page.fill('#ctform [data-list=phones] .row input[type=tel]', '+49 170 5550001');
  await page.click('#ctform .addmenu > button');
  await page.click('#ctform [data-card-add=email]');
  await page.fill('#ctform [data-list=emails] .row input[type=email]', 'clara@example.org');
  await page.click('#ctform .addmenu > button');
  await page.click('#ctform [data-card-add=dates]');
  const bd = page.locator('#ctform [data-date=birthday]');
  await bd.locator('[data-p=d]').fill('03');
  await bd.locator('[data-p=m]').fill('11');
  await bd.locator('[data-p=y]').fill('1990');
  const saved = waitFor(page, 'POST', /^\/api\/contacts$/);
  await page.click('#ct-save');
  expect((await saved).ok()).toBe(true);
  // the page reloads onto the new contact (#key)
  await expect(li(page, 'F3 Clara Neumann')).toBeVisible();
  const key = await li(page, 'F3 Clara Neumann').getAttribute('data-key');
  await expect(page.locator('#ctform input[name=full_name]')).toHaveValue('F3 Clara Neumann');
  const c = await api(page, 'GET', `/api/contacts/${key}`);
  expect(c.given).toBe('F3 Clara');
  expect(c.family).toBe('Neumann');
  expect(c.phones.map(p => p.value)).toEqual(['+49 170 5550001']);
  expect(c.emails.map(p => p.value)).toEqual(['clara@example.org']);
  expect(c.birthday).toBe('1990-11-03');
  await expect(li(page, 'F3 Clara Neumann').locator('.bday')).toContainText('03.11.1990');
});

test('create a contact from the table view (+ dialog)', async ({ page }) => {
  await table(page);
  await page.click('#ct-fab');
  await expect(page.locator('#contacts.dlg #ctform.new')).toBeVisible();
  await page.fill('#ctform input[name=given]', 'F3 Tabea');
  await page.fill('#ctform input[name=family]', 'Tisch');
  const saved = waitFor(page, 'POST', /^\/api\/contacts$/);
  await page.click('#ct-save');
  expect((await saved).ok()).toBe(true);
  // back in the table (?view=table): the new row is there, picked (the list is not in this page)
  const row = page.locator('.sheet tr[data-name="F3 Tabea Tisch"]');
  await expect(row).toHaveClass(/\bon\b/);
  const key = await row.getAttribute('data-key');
  expect((await api(page, 'GET', `/api/contacts/${key}`)).full_name).toBe('F3 Tabea Tisch');
});

test('edit a contact: unlock, change, save; reset discards', async ({ page }) => {
  const key = await seedContact(page, 'F3 Emil', 'Edit');
  await list(page);
  await openContact(page, 'F3 Emil Edit');
  await expect(page.locator('#ctform.mode-view')).toBeVisible();
  await page.click('#ct-lock');
  await expect(page.locator('#ctform.mode-edit')).toBeVisible();
  // cancel asks, then brings the stored values back (view mode)
  await page.fill('#ctform input[name=nickname]', 'verworfen');
  await expect(page.locator('#ct-save')).toBeEnabled();
  await page.click('#ct-cancel');
  await page.click('.ask [data-a="1"]');
  await expect(page.locator('#ctform.mode-view')).toBeVisible();
  await expect(page.locator('#ctform input[name=nickname]')).toHaveValue('');
  await page.click('#ct-lock');
  await page.fill('#ctform input[name=family]', 'Bearbeitet');
  await expect(page.locator('#ctform input[name=full_name]')).toHaveValue('F3 Emil Bearbeitet'); // follows given + family
  await page.click('#ctform .addmenu > button');
  await page.click('#ctform [data-card-add=work]');
  await page.fill('#ctform input[name=org]', 'Firma F3');
  const saved = waitFor(page, 'PUT', /^\/api\/contacts\//);
  await page.click('#ct-save');
  expect((await saved).ok()).toBe(true);
  await expect(li(page, 'F3 Emil Bearbeitet')).toBeVisible();
  const c = await api(page, 'GET', `/api/contacts/${key}`);
  expect([c.family, c.full_name, c.org]).toEqual(['Bearbeitet', 'F3 Emil Bearbeitet', 'Firma F3']);
});

test('delete a contact (asks first; "no" keeps it)', async ({ page }) => {
  const key = await seedContact(page, 'F3 Dieter', 'Delete');
  await list(page);
  await openContact(page, 'F3 Dieter Delete');
  await expect(page.locator('#ct-delete')).toBeEnabled(); // in view mode too
  await page.click('#ct-delete');
  await expect(page.locator('.ask')).toBeVisible();
  await page.click('.ask [data-a="0"]');
  await expect(page.locator('.ask')).toHaveCount(0);
  expect((await api(page, 'GET', `/api/contacts/${key}`)).full_name).toBe('F3 Dieter Delete');
  const gone = waitFor(page, 'DELETE', /^\/api\/contacts\//);
  await page.click('#ct-delete');
  await yes(page);
  expect((await gone).ok()).toBe(true);
  await expect(li(page, 'F3 Dieter Delete')).toHaveCount(0);
  const r = await page.request.get(`/api/contacts/${key}`);
  expect(r.status()).toBe(404);
});

test('delete names the version shown: a contact changed elsewhere since stays', async ({ page }) => {
  const key = await seedContact(page, 'F3 Vera', 'Veraltet');
  await list(page);
  await openContact(page, 'F3 Vera Veraltet');
  const c = await api(page, 'GET', `/api/contacts/${key}`);
  await api(page, 'PUT', `/api/contacts/${key}`, { ...c, nickname: 'Vee' }); // another tab
  const gone = waitFor(page, 'DELETE', /^\/api\/contacts\//);
  await page.click('#ct-delete');
  await yes(page);
  const r = await gone;
  expect([r.status(), new URL(r.url()).searchParams.get('etag')]).toEqual([409, c.etag]);
  await expect(page.locator('#ct-error')).not.toBeEmpty();
  expect((await api(page, 'GET', `/api/contacts/${key}`)).nickname).toBe('Vee');
  await api(page, 'DELETE', `/api/contacts/${key}`);
});

test('table: inline edit of phone and e-mail cells persists', async ({ page }) => {
  const key = await seedContact(page, 'F3 Ines', 'Inline', { phones: [{ kind: 'cell', value: '+49 1' }], emails: [{ kind: 'home', value: 'alt@example.org' }] });
  await table(page);
  const row = page.locator(`.sheet tr[data-key="${key}"]`);
  for (const [f, v] of [['phone', '+49 170 5550002'], ['email', 'ines@example.org']]) {
    const cell = row.locator(`td[data-f="${f}"]`);
    await cell.click();
    await cell.fill(v);
    const put = waitFor(page, 'PUT', /^\/api\/contacts\//);
    await cell.press('Enter');
    expect((await put).ok()).toBe(true);
  }
  await page.reload();
  await expect(row.locator('td[data-f="phone"]')).toHaveText('+49 170 5550002');
  await expect(row.locator('td[data-f="email"]')).toHaveText('ines@example.org');
  const c = await api(page, 'GET', `/api/contacts/${key}`);
  expect(c.phones[0].value).toBe('+49 170 5550002');
  expect(c.emails[0].value).toBe('ines@example.org');
});

test('table: inline birthday takes d.m.yy and d.m.; an impossible date is refused, not deleted', async ({ page }) => {
  const key = await seedContact(page, 'F3 Bea', 'Birthday', { birthday: '1970-01-01' });
  await table(page);
  const cell = page.locator(`.sheet tr[data-key="${key}"] td[data-f="birthday"]`);
  const edit = async v => { await cell.click(); await cell.fill(v); const put = waitFor(page, 'PUT', /^\/api\/contacts\//); await cell.press('Enter'); return put; };
  expect((await edit('2.4.85')).ok()).toBe(true);
  expect((await api(page, 'GET', `/api/contacts/${key}`)).birthday).toBe('1985-04-02');
  expect((await edit('24.12.')).ok()).toBe(true);
  expect((await api(page, 'GET', `/api/contacts/${key}`)).birthday).toBe('--12-24');
  expect((await edit('31.2.1990')).status()).toBe(400);
  await expect(page.locator('.toast')).toContainText('1990-02-31');
  await expect(cell).toHaveText('24.12.');
  expect((await api(page, 'GET', `/api/contacts/${key}`)).birthday).toBe('--12-24');
});

test('table: a card cell opens that card alone and saves the contact', async ({ page }) => {
  const key = await seedContact(page, 'F3 Sol', 'Solo');
  await table(page);
  await page.locator(`.sheet tr[data-key="${key}"] td[data-c="category"]`).click();
  await expect(page.locator('#contacts.dlg.solo')).toBeVisible();
  await page.locator('#ctform .card[data-card=cats] .tags input').fill('F3-Kategorie');
  await page.locator('#ctform .card[data-card=cats] .tags input').press('Enter');
  const put = waitFor(page, 'PUT', /^\/api\/contacts\//);
  await page.click('#ct-save');
  expect((await put).ok()).toBe(true);
  await expect.poll(async () => (await api(page, 'GET', `/api/contacts/${key}`)).categories).toEqual(['F3-Kategorie']);
});

test('table column picker persists (POST /settings/columns) and is restored', async ({ page }) => {
  await table(page);
  await page.click('#colpick > button');
  const org = page.locator('#colpop input[data-col=org]');
  const before = await org.isChecked();
  const post = waitFor(page, 'POST', /^\/settings\/columns$/);
  await org.click();
  expect((await post).ok()).toBe(true);
  await page.reload();
  await expect(page.locator('#colpop input[data-col=org]')).toBeChecked({ checked: !before });
  expect(await page.locator('.sheet th[data-c=org]').evaluate(e => e.classList.contains('off'))).toBe(before);
  // restore
  await page.click('#colpick > button');
  const back = waitFor(page, 'POST', /^\/settings\/columns$/);
  await page.locator('#colpop input[data-col=org]').click();
  expect((await back).ok()).toBe(true);
  await page.reload();
  await expect(page.locator('#colpop input[data-col=org]')).toBeChecked({ checked: before });
});

test('list fields picker persists (POST /settings/list-fields) and is restored', async ({ page }) => {
  await list(page);
  await page.click('#colpick > button');
  const note = page.locator('#colpop input[data-lf=note]');
  const before = await note.isChecked();
  const annaNote = li(page, 'Anna Albrecht').locator('[data-lf=note]');
  const post = waitFor(page, 'POST', /^\/settings\/list-fields$/);
  await note.click();
  expect((await post).ok()).toBe(true);
  await page.reload();
  await expect(page.locator('#colpop input[data-lf=note]')).toBeChecked({ checked: !before });
  await (before ? expect(annaNote).toBeHidden() : expect(annaNote).toBeVisible());
  await page.click('#colpick > button');
  const back = waitFor(page, 'POST', /^\/settings\/list-fields$/);
  await page.locator('#colpop input[data-lf=note]').click();
  expect((await back).ok()).toBe(true);
  await page.reload();
  await expect(page.locator('#colpop input[data-lf=note]')).toBeChecked({ checked: before });
  await (before ? expect(annaNote).toBeVisible() : expect(annaNote).toBeHidden());
});

test('sort field/direction and the view switch are kept (localStorage)', async ({ page }) => {
  await list(page);
  const letters = () => page.locator('.panels .lpanel:not(.hide)').evaluateAll(ps => ps.map(p => p.dataset.letter));
  expect((await letters())[0]).toBe('A'); // by given name: Anna
  await page.selectOption('#ct-sort', 'family');
  await page.click('#ct-dir'); // descending
  await page.reload();
  await expect(page.locator('#ct-sort')).toHaveValue('family');
  await expect(page.locator('#ct-dir use')).toHaveAttribute('href', /#i-sort-desc$/); // the sprite file's URL + the symbol
  const desc = await letters();
  expect(desc.indexOf('Z')).toBeLessThan(desc.indexOf('A')); // Zimmermann before Albrecht
  await page.click('[data-ctview=table]');
  await page.goto('/contacts');
  await expect(page.locator('#contacts.view-table')).toBeVisible();
  expect(await page.evaluate(() => localStorage.ctview)).toBe('table');
});

test('filter by address book and by category', async ({ page }) => {
  await list(page);
  await page.click('.topbar .filter:has(#abfilter) > button');
  await page.locator(`#abfilter input[data-ab="${AB}"]`).uncheck();
  await expect(li(page, 'Anna Albrecht')).toBeHidden();
  await expect(li(page, 'Opa Otto')).toBeVisible(); // group address book
  await page.click('#abfilter [data-filter=all]');
  await expect(li(page, 'Anna Albrecht')).toBeVisible();
  await page.locator('#abfilter input[data-cat="Arbeit"]').uncheck(); // Özlem's (first) category
  await expect(li(page, 'Özlem Öztürk')).toBeHidden();
  await expect(li(page, 'Dora Dahl')).toBeVisible();
  await page.click('#abfilter [data-filter=none]');
  await expect(page.locator('.list li[data-key]:visible')).toHaveCount(0);
});

test('vCard download', async ({ page }) => {
  await list(page);
  await openContact(page, 'Anna Albrecht');
  const dl = page.waitForEvent('download');
  await page.click('#ct-vcf');
  const d = await dl;
  const body = await (await d.createReadStream()).toArray().then(b => Buffer.concat(b).toString('utf8'));
  expect(body).toMatch(/^BEGIN:VCARD/);
  expect(body).toContain('UID:c-anna@seed');
  expect(body).toContain('FN:Anna Albrecht');
});

test('deep link /contacts#key opens the contact', async ({ page }) => {
  await page.goto(`/contacts#${AB}/c-dora@seed`);
  await expect(page.locator('#ctform input[name=full_name]')).toHaveValue('Dora Dahl');
  await expect(li(page, 'Dora Dahl')).toHaveClass(/\bon\b/);
});

test('view-mode row actions: chat/WhatsApp open, copy, related goto', async ({ page }) => {
  await list(page);
  await openContact(page, 'Anna Albrecht');
  await page.locator('#ctform [data-list=impp] .row [data-act=im]').click();
  await page.locator('#ctform [data-list=phones] .row').first().locator('[data-act=wa]').click();
  const opened = await page.evaluate(() => window.__opened);
  expect(opened).toEqual(['https://signal.me/#p/+491511234567', 'https://wa.me/491511234567']);
  await page.locator('#ctform [data-list=emails] .row [data-act=copy]').click();
  await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe('anna@example.org');
  await page.locator('#ctform [data-list=related] .row [data-act=goto]').click();
  await expect(page.locator('#ctform input[name=full_name]')).toHaveValue('Ben Albrecht');
  expect(page.__dialogs).toEqual([]);
  expect(await page.locator(`.list li[data-key="${ANNA}"].on`).count()).toBe(0);
});

test('the display name is the editor\'s title: 20 px semibold like the event title, in view and edit mode', async ({ page }) => {
  await list(page);
  await openContact(page, 'Anna Albrecht');
  const name = page.locator('#ctform input[name=full_name]');
  const font = () => name.evaluate(el => { const s = getComputedStyle(el); return [s.fontSize, s.fontWeight, s.paddingTop]; });
  expect(await font()).toEqual(['20px', '600', '0px']);
  await page.locator('#ct-lock').click();
  await expect(page.locator('#ctform')).toHaveClass(/mode-edit/);
  expect(await font()).toEqual(['20px', '600', '0px']);
  expect(await name.evaluate(el => getComputedStyle(el).borderBottomStyle)).toBe('solid'); // the edit underline stays
  await expect(page.locator('#ct-error')).toHaveAttribute('role', 'alert'); // a failed save is announced
});

test('one view per page: the other arrives on the first switch, sorted and filtered as the first; the server remembers the pick', async ({ page }) => {
  const parts = []; page.on('request', r => { if (new URL(r.url()).pathname === '/contacts/part') parts.push(new URL(r.url()).search); });
  await list(page);
  await expect(page.locator('.sheet tbody tr')).toHaveCount(0); // the table is not in the list's page
  await page.selectOption('#ct-sort', 'family');
  await page.click('#ct-dir'); // descending
  await page.click('.topbar .filter:has(#abfilter) > button');
  await page.locator('#abfilter input[data-cat="Arbeit"]').uncheck();
  await page.click('.toolbar h1');
  // the intent fetches it, the click shows it
  await page.hover('[data-ctview=table]');
  await expect.poll(() => parts).toEqual(['?view=table']);
  await page.click('[data-ctview=table]');
  await expect(page.locator('#contacts.view-table .sheet tbody tr').first()).toBeVisible();
  const order = sel => page.locator(sel).evaluateAll(els => els.map(e => [e.dataset.key, e.classList.contains('hide'), e.dataset.letter || e.closest('.lpanel').dataset.letter]));
  expect(await order('.sheet tbody tr')).toEqual(await order('.panels li[data-key]'));
  expect(await page.locator('.sheet tbody tr.hide').count()).toBeGreaterThan(0);
  // the column picker's choice holds for the rows that came (a column that is off is off in every row)
  const offCols = await page.locator('.sheet thead th.off').evaluateAll(ths => ths.map(t => t.dataset.c));
  for (const c of offCols) expect(await page.locator(`.sheet tbody td[data-c="${c}"]:not(.off)`).count()).toBe(0);
  // the rows work: a card cell opens its card as a dialog
  await page.locator(`.sheet tr[data-key="${ANNA}"] td[data-c="category"]`).click();
  await expect(page.locator('#contacts.dlg.solo')).toBeVisible();
  await page.keyboard.press('Escape');
  expect(parts).toEqual(['?view=table']); // once
  // the next visit opens in the table, the list comes on its switch
  await page.goto('/contacts');
  await expect(page.locator('#contacts.view-table')).toBeVisible();
  await expect(page.locator('.panels li[data-key]')).toHaveCount(0);
  await page.locator(`.sheet tr[data-key="${ANNA}"] [data-open]`).click(); // ↗: the contact in the list
  await expect(page.locator('#contacts:not(.view-table)')).toBeVisible();
  await expect(page.locator(`.list li[data-key="${ANNA}"]`)).toHaveClass(/\bon\b/);
  await expect(page.locator('#ctform input[name=full_name]')).toHaveValue('Anna Albrecht');
  // a link to one contact opens the list, the remembered table stays remembered
  await page.click('[data-ctview=table]');
  await page.goto('/tasks'); // from another page: a new document (a hash alone would not load one)
  await page.goto(`/contacts#${AB}/c-dora@seed`);
  await expect(page.locator('#contacts:not(.view-table)')).toBeVisible();
  await expect(page.locator('#ctform input[name=full_name]')).toHaveValue('Dora Dahl');
  await expect(li(page, 'Dora Dahl')).toHaveClass(/\bon\b/);
  expect((await page.context().cookies()).find(c => c.name === 'ctview').value).toBe('table');
  // back to the list for the other tests of this file (their pages open in the list)
  await page.click('[data-ctview=list]');
  expect((await page.context().cookies()).find(c => c.name === 'ctview').value).toBe('list');
});

test('a click while the hover\'s fetch of the other view is on its way: one request, the click shows its answer', async ({ page }) => {
  const parts = []; page.on('request', r => { if (new URL(r.url()).pathname === '/contacts/part') parts.push(new URL(r.url()).search); });
  let release; const held = new Promise(r => { release = r; });
  await page.route(u => u.pathname === '/contacts/part', async route => { await held; await route.fallback(); }); // a slow server
  await list(page);
  await page.hover('[data-ctview=table]');
  await expect.poll(() => parts).toEqual(['?view=table']);
  await page.click('[data-ctview=table]');
  release();
  await expect(page.locator('#contacts.view-table .sheet tbody tr').first()).toBeVisible();
  await settle(page);
  expect(parts).toEqual(['?view=table']);
  await page.click('[data-ctview=list]'); // back to the list, as the test before
});
