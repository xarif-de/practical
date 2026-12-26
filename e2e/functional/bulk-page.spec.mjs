// The page under the "all results" dialog shows what the form for many entries wrote, and its undo, without a reload:
// the settings' colours and categories, the tasks page, the contacts page. Own data only ("F3 …").
import { BASE } from '../lib/env.mjs';
import { api, expect, settle, test } from '../lib/test.mjs';
import { CAL, createApi } from './_editor.mjs';

const TASKS = '5eed0000-0000-4000-8000-000000000003', AB = '5eed0000-0000-4000-8000-000000000011';

let thrown;
test.beforeEach(async ({ page }) => {
  // the live stream would redraw some of it seconds later: here the form alone has to
  await page.route('**/api/changes*', r => r.abort());
  thrown = []; page.on('pageerror', e => thrown.push(String(e)));
});
test.afterEach(async ({ page }) => {
  expect(thrown, 'no script of the page failed').toEqual([]);
  expect(page.__dialogs, 'no alert(), no leave-page question').toEqual([]);
});

const form = page => page.locator('.ed.bulk');
/** every hit ticked → the form → `fill` → saved */
async function bulk(page, kind, fill) {
  await page.locator(`.sdlg [data-all=${kind}]`).click();
  await page.locator(`.sdlg [data-edit=${kind}]`).click();
  await fill(form(page));
  await form(page).locator('[data-save]').click();
  await page.locator('.ask:not(.sdlg-wrap) [data-a="1"]').click();
  await expect(form(page)).toHaveCount(0);
  await expect(page.locator('.toast')).toContainText('geändert');
}
const undo = async page => { await page.locator('.toast-act').click(); await expect(page.locator('.toast')).toContainText('Rückgängig gemacht'); };
async function find(page, q) {
  await page.locator('#q').fill(q);
  await page.locator('#q').press('Enter');
  await page.locator('.sdlg .sd-list .r').first().waitFor();
}
// a mark a reload would take away
const stamp = page => page.evaluate(() => { window.__same = true; });
const stamped = page => page.evaluate(() => window.__same === true);
/** what the live stream says when another device changed something */
const elsewhere = page => page.evaluate(() => document.dispatchEvent(new CustomEvent('rustical:change', { detail: { kind: 'calendar' } })));

const colour = (page, name, n) => page.locator('#colors-list .cell.own').filter({ hasText: new RegExp(`${name}(?! )`) }).filter({ has: page.locator('[data-act="search"]', { hasText: new RegExp(`^${n}$`) }) });

test('colours: an entry renamed from its row joins the row of its new name; undone, it is back', async ({ page }) => {
  await page.goto('/calendar');
  for (const [summary, day] of [['F3 Ferien', '02'], ['F3 Ferien', '03'], ['F3 Ferien Heimweg', '04']]) await createApi(page, { summary, start: `2026-11-${day}T09:00:00`, end: `2026-11-${day}T10:00:00`, color: '#6d4c41' });
  await page.goto('/settings#colors');
  await expect(colour(page, 'F3 Ferien', 2)).toHaveCount(1);
  await stamp(page);
  await colour(page, 'F3 Ferien Heimweg', 1).locator('[data-act="search"]').click();
  await page.locator('.sdlg .sd-list .r').first().waitFor();
  await bulk(page, 'event', f => f.locator('[name=title]').fill('F3 Ferien'));
  await expect(colour(page, 'F3 Ferien', 3)).toHaveCount(1); // under the open dialog already
  await expect(page.locator('#colors-list')).not.toContainText('Heimweg');
  await undo(page);
  await expect(colour(page, 'F3 Ferien', 2)).toHaveCount(1);
  await expect(colour(page, 'F3 Ferien Heimweg', 1)).toHaveCount(1);
  await page.keyboard.press('Escape');
  await expect(colour(page, 'F3 Ferien Heimweg', 1).locator('[data-act="search"]'), 'the focus is back on the row, drawn anew').toBeFocused();
  expect(await stamped(page)).toBe(true);
});

test('colours: a change made elsewhere shows on the open page, the focus stays on its row', async ({ page }) => {
  await page.goto('/calendar');
  const mk = day => createApi(page, { summary: 'F3 Fern', start: `2026-11-${day}T09:00:00`, end: `2026-11-${day}T10:00:00`, color: '#5d4037' });
  await mk('09');
  await page.goto('/settings#colors');
  await colour(page, 'F3 Fern', 1).locator('[data-act="edit"]').focus();
  await mk('10');
  await elsewhere(page);
  await expect(colour(page, 'F3 Fern', 2)).toHaveCount(1);
  await expect(colour(page, 'F3 Fern', 2).locator('[data-act="edit"]')).toBeFocused();
});

test('categories: the counts follow the form; a change made elsewhere shows once the page is opened', async ({ page }) => {
  await page.goto('/calendar');
  const mk = day => createApi(page, { summary: 'F3 Zaehler', start: `2026-11-${day}T09:00:00`, end: `2026-11-${day}T10:00:00`, categories: ['F3 Alt'] });
  await mk('05'); await mk('06');
  await page.goto('/settings#categories');
  const n = name => page.locator(`#cat-list [data-name="${name}"] [data-act="search"]`);
  await expect(n('F3 Alt')).toHaveText('2');
  const total = +await page.locator('#cat-total').textContent();
  await n('F3 Alt').click();
  await page.locator('.sdlg .sd-list .r').first().waitFor();
  await bulk(page, 'event', async f => { await f.locator('.cat-in').fill('F3 Neu'); await f.locator('.cat-in').press('Enter'); });
  await expect(n('F3 Neu')).toHaveText('2');
  await expect(page.locator('#cat-total')).toHaveText(String(total + 1));
  await page.keyboard.press('Escape');
  await expect(n('F3 Alt')).toBeFocused();
  // while it lists the tasks' categories, the count on the start page is still the events' one
  await page.locator('#cat-scope [data-scope=task]').click();
  await expect(n('F3 Alt')).toHaveCount(0);
  await find(page, 'termin: "F3 Zaehler"');
  await bulk(page, 'event', f => f.locator('[data-ctd="F3 Neu"]').click());
  await expect(page.locator('#cat-total')).toHaveText(String(total));
  await page.keyboard.press('Escape');
  await page.locator('#cat-scope [data-scope=event]').click();
  await expect(n('F3 Alt')).toHaveText('2');
  await expect(n('F3 Neu')).toHaveCount(0);
  // from another settings page
  await page.evaluate(() => { location.hash = '#colors'; });
  await mk('07');
  await elsewhere(page);
  await settle(page);
  await expect(n('F3 Alt')).toHaveText('2');
  await page.evaluate(() => { location.hash = '#categories'; });
  await expect(n('F3 Alt')).toHaveText('3');
});

const task = (page, summary) => api(page, 'POST', '/api/tasks', { principal: 'alice', cal_id: TASKS, summary, due: '2026-10-29' });
const title = page => page.locator('#edform [name=summary]');

for (const view of ['groups', 'table']) test(`tasks (${view}): new titles show, undone the old ones`, async ({ page }) => {
  await page.goto('/tasks');
  const old = `F3 ${view} vorher`, now = `F3 ${view} nachher`;
  await task(page, old); await task(page, old);
  await page.goto(`/tasks?view=${view}`);
  const main = page.locator('#tkmain');
  await expect(main.getByText(old, { exact: true })).toHaveCount(2);
  await stamp(page);
  await find(page, `aufgabe: "${old}"`);
  await bulk(page, 'task', f => f.locator('[name=title]').fill(now));
  await expect(main.getByText(now, { exact: true })).toHaveCount(2);
  await expect(main.getByText(old, { exact: true })).toHaveCount(0);
  await undo(page);
  await expect(main.getByText(old, { exact: true })).toHaveCount(2);
  expect(await stamped(page)).toBe(true);
});

test('tasks: the open task shows its new values, also from its new calendar; deleted, the form is empty', async ({ page }) => {
  await page.goto('/tasks');
  const { id } = await task(page, 'F3 offen');
  await page.goto('/tasks?view=groups#' + encodeURIComponent(`alice/${TASKS}/${id}`));
  await expect(title(page)).toHaveValue('F3 offen');
  await find(page, 'aufgabe: "F3 offen"');
  await bulk(page, 'task', f => f.locator('[name=title]').fill('F3 offen neu'));
  await expect(title(page)).toHaveValue('F3 offen neu');
  await page.keyboard.press('Escape');
  await find(page, 'aufgabe: "F3 offen neu"');
  await bulk(page, 'task', f => f.locator('[name=source]').selectOption(CAL.work));
  await expect(page.locator(`#tkmain .sel[data-key^="${CAL.work}/"]`)).toHaveCount(1);
  await expect(page.locator('#edform [name=calendar]')).toHaveValue(CAL.work);
  await expect(title(page)).toHaveValue('F3 offen neu');
  await page.keyboard.press('Escape');
  await find(page, 'aufgabe: "F3 offen neu"');
  await page.locator('.sdlg [data-all=task]').click();
  await page.locator('.sdlg [data-edit=task]').click();
  await form(page).locator('footer [data-del]').click();
  await page.locator('.ask .btn-primary.danger').click();
  await expect(page.locator('#edform')).toHaveClass(/\bnew\b/);
  await expect(title(page)).toHaveValue('');
});

test('tasks: work in the editor stays, on the very task that changed', async ({ page }) => {
  await page.goto('/tasks');
  const { id } = await task(page, 'F3 bearbeitet');
  await page.goto('/tasks?view=groups#' + encodeURIComponent(`alice/${TASKS}/${id}`));
  await expect(title(page)).toHaveValue('F3 bearbeitet');
  await page.locator('#ed-lock').click();
  await title(page).fill('F3 halb getippt');
  await find(page, 'aufgabe: "F3 bearbeitet"');
  await bulk(page, 'task', f => f.locator('[name=title]').fill('F3 von aussen'));
  await expect(page.locator('#tkmain').getByText('F3 von aussen', { exact: true })).toHaveCount(1);
  await settle(page);
  await expect(title(page)).toHaveValue('F3 halb getippt');
  await expect(page.locator('#edform')).toHaveClass(/mode-edit/);
});

test('tasks: a new task being written stays', async ({ page }) => {
  await page.goto('/tasks');
  await task(page, 'F3 daneben');
  await page.goto('/tasks?view=groups');
  await title(page).fill('F3 angefangen');
  await find(page, 'aufgabe: "F3 daneben"');
  await bulk(page, 'task', f => f.locator('[name=title]').fill('F3 daneben neu'));
  await expect(page.locator('#tkmain').getByText('F3 daneben neu', { exact: true })).toHaveCount(1);
  await settle(page);
  await expect(title(page)).toHaveValue('F3 angefangen');
});

test('tasks (cards): the deck under the dialog does not take the keys', async ({ page }) => {
  await page.goto('/tasks');
  await task(page, 'F3 Karte');
  await page.goto('/tasks?view=deck');
  await page.locator('.tkdeck').waitFor();
  await page.locator('.tkdeck').evaluate(x => { x.dataset.before = '1'; });
  await find(page, 'aufgabe: "F3 Karte"');
  await bulk(page, 'task', f => f.locator('[name=title]').fill('F3 Karte neu'));
  await expect(page.locator('.tkdeck:not([data-before])'), 'drawn again').toHaveCount(1);
  await settle(page);
  await expect(page.locator('.tkdeck')).not.toBeFocused();
});

for (const view of ['list', 'table']) test(`contacts (${view}): new values show in the same order, columns and filter; deleted ones go and come back`, async ({ page }) => {
  await page.goto('/contacts');
  const V = view === 'list' ? 'Liste' : 'Tafel', tag = `F3 ${V}n`, keys = [];
  for (const given of ['Ada', 'Bea']) keys.push(`alice/${AB}/` + (await api(page, 'POST', '/api/contacts', { principal: 'alice', ab_id: AB, given: `F3${V}${given}`, family: 'Probe', full_name: `F3${V}${given} Probe`, org: 'F3 Alt' })).id);
  await page.goto(`/contacts?view=${view}` + (view === 'list' ? '#' + encodeURIComponent(keys[0]) : ''));
  const [all, other] = view === 'list' ? ['.panels li', '.sheet tr'] : ['.sheet tr', '.panels li'], entry = k => page.locator(`${all}[data-key="${k}"]`);
  await expect(entry(keys[0])).toHaveCount(1);
  // a sort and a filter of one's own: descending, one address book hidden
  await page.locator('#ct-dir').click();
  await page.evaluate(own => { const i = [...document.querySelectorAll('#abfilter input[data-ab]')].find(x => x.dataset.ab !== own); i.checked = false; i.dispatchEvent(new Event('change', { bubbles: true })); }, `alice/${AB}`);
  await settle(page);
  // the entries as one sees them: order, and what is left out
  const seen = () => page.evaluate(sel => [...document.querySelectorAll(sel)].map(x => x.dataset.key + (x.classList.contains('hide') ? ' hidden' : '')), `${all}[data-key]`);
  const before = await seen(), count = before.length, total = page.locator('#ct-count');
  expect(before.some(x => x.endsWith(' hidden')), 'the filter hides some').toBe(true);
  await expect(total).toHaveText(String(count));
  const cells = sel => page.evaluate(s => [...document.querySelector(s).children].filter(x => x.offsetParent).length, sel);
  await stamp(page);
  await find(page, `kontakt: F3${V}`);
  await bulk(page, 'contact', async f => { await f.locator('[name=org]').fill('F3 Neu'); await f.locator('.cat-in').fill(tag); await f.locator('.cat-in').press('Enter'); });
  for (const k of keys) await expect(entry(k).getByText(tag, { exact: true })).toBeVisible();
  expect(await seen()).toEqual(before);
  if (view === 'list') { await expect(page.locator('#ctform [name=org]')).toHaveValue('F3 Neu'); await expect(entry(keys[0])).toHaveClass(/\bon\b/); }
  else expect(await cells(`.sheet tr[data-key="${keys[0]}"]`), 'a cell per column shown').toBe(await cells('.sheet thead tr'));
  await page.locator('.sdlg [data-edit=contact]').click(); // still ticked
  await form(page).locator('footer [data-del]').click();
  await page.locator('.ask .btn-primary.danger').click();
  await expect(entry(keys[0])).toHaveCount(0);
  await expect(total).toHaveText(String(count - 2));
  if (view === 'list') await expect(page.locator('#ctform')).toHaveClass(/\bnew\b/);
  await undo(page);
  await expect(entry(keys[0])).toHaveCount(1);
  await expect(total).toHaveText(String(count));
  expect(await seen()).toEqual(before);
  await page.keyboard.press('Escape');
  // sorted again: every contact once; the other view has the new values too
  await page.locator('#ct-dir').click();
  await expect(page.locator(`${all}[data-key]`)).toHaveCount(count);
  await page.locator(`[data-ctview=${view === 'list' ? 'table' : 'list'}]`).click();
  await expect(page.locator(`${other}[data-key="${keys[1]}"]`).getByText(tag, { exact: true })).toBeVisible();
  expect(await stamped(page)).toBe(true);
});

test('contacts: both views in the page follow; work in the editor stays', async ({ page }) => {
  await page.goto('/contacts');
  const { id } = await api(page, 'POST', '/api/contacts', { principal: 'alice', ab_id: AB, given: 'F3Beide', family: 'Probe', full_name: 'F3Beide Probe' }), key = `alice/${AB}/${id}`;
  const name = page.locator('#ctform [name=full_name]');
  await page.goto('/contacts?view=table');
  await page.locator('[data-ctview=list]').click();
  await page.locator(`.panels li[data-key="${key}"]`).click();
  await expect(name).toHaveValue('F3Beide Probe');
  await page.locator('#ct-lock').click();
  await name.fill('F3Beide halb getippt');
  await find(page, 'kontakt: F3Beide');
  await bulk(page, 'contact', async f => { await f.locator('.cat-in').fill('F3 Zwei'); await f.locator('.cat-in').press('Enter'); });
  await expect(page.locator(`.panels li[data-key="${key}"]`).getByText('F3 Zwei', { exact: true })).toBeVisible();
  await settle(page);
  await expect(name).toHaveValue('F3Beide halb getippt');
  await page.keyboard.press('Escape');
  await page.locator('[data-ctview=table]').click();
  await expect(page.locator(`.sheet tr[data-key="${key}"]`).getByText('F3 Zwei', { exact: true })).toBeVisible();
});

// last: its two address books stay
test('contacts: the open one is followed to another book and back; deleted, it gives way to the empty form, not to its twin', async ({ page }) => {
  await page.goto('/contacts');
  const card = (uid, given) => `BEGIN:VCARD\r\nVERSION:4.0\r\nUID:${uid}\r\nFN:${given} Probe\r\nN:Probe;${given};;;\r\nEND:VCARD\r\n`;
  const post = async (path, data) => {
    const csrf = await page.locator('meta[name=csrf]').getAttribute('content');
    const r = await page.request.post('/settings/import/addressbooks' + path, { data, headers: { 'X-CSRF-Token': csrf, Origin: BASE, 'Content-Type': 'text/vcard', Accept: 'application/json' } });
    expect(r.ok(), await r.text()).toBe(true);
    return r.json();
  };
  const book = name => '?' + new URLSearchParams({ owner: 'alice', name, color: '#0a84ff', description: '' });
  const one = 'alice/' + (await post(book('F3 Eins'), card('f3-zwilling', 'F3Zwilling'))).id, two = 'alice/' + (await post(book('F3 Zwei'), card('f3-anderer', 'F3Anderer'))).id;
  await page.goto('/contacts?view=list');
  const entry = page.locator('.panels li', { hasText: 'F3Zwilling Probe' }), name = page.locator('#ctform [name=full_name]'), ab = page.locator('#ctform [name=ab]');
  await entry.click();
  await expect(name).toHaveValue('F3Zwilling Probe');
  await expect(ab).toHaveValue(one);
  await find(page, 'kontakt: F3Zwilling');
  await bulk(page, 'contact', f => f.locator('[name=source]').selectOption(two));
  await expect(ab).toHaveValue(two);
  await expect(name).toHaveValue('F3Zwilling Probe');
  await undo(page);
  await expect(ab).toHaveValue(one);
  await expect(entry).toHaveClass(/\bon\b/);
  // the same object, under another name, in the other book
  const id = (await entry.getAttribute('data-key')).slice(one.length + 1);
  await post(`/${two}`, card('f3-zwilling', 'F3Doppel'));
  expect((await api(page, 'GET', `/api/contacts/${two}/${id}`)).given).toBe('F3Doppel');
  await page.keyboard.press('Escape');
  await find(page, 'kontakt: F3Zwilling');
  await page.locator('.sdlg [data-all=contact]').click();
  await page.locator('.sdlg [data-edit=contact]').click();
  await form(page).locator('footer [data-del]').click();
  await page.locator('.ask .btn-primary.danger').click();
  await expect(page.locator('.panels li', { hasText: 'F3Doppel Probe' })).toHaveCount(1);
  await expect(page.locator('#ctform')).toHaveClass(/\bnew\b/);
  await settle(page);
  await expect(name).toHaveValue('');
});
