// The year planner's days (every rule that marks one, the pop-up with all of its entries) and new events from the day view
// (the rows around the list, a free spot, the axis).
import { test, expect, api } from '../lib/test.mjs';
import { createApi } from './_editor.mjs';

const year = '/calendar?view=planner&date=2026-10-14', day = d => `/calendar?view=day&date=${d}`;
const cell = (page, d) => page.locator(`.planner .c[data-date="${d}"]`);
const form = async page => { await expect(page.locator('#ed')).toBeVisible(); const v = await page.evaluate(() => { const f = document.getElementById('edform'); return [f.date.value, f.end_date.value, f.all_day.checked ? 'all day' : `${f.from.value}-${f.to.value}`]; });
  await page.keyboard.press('Escape'); await expect(page.locator('#ed')).toBeHidden(); return v; };

test('a day shows every rule that marks it, side by side; pointing at it names all of its entries', async ({ page }) => {
  await page.goto(year);
  const before = (await api(page, 'GET', '/api/views')).config, rule = (id, cat, color, icon) => ({ id, name: '', categories: [cat], cals: null, color, icon });
  const add = (summary, categories, a, b) => createApi(page, { summary, categories, start: a, end: b, all_day: a.endsWith('T00:00:00') });
  try {
    await api(page, 'PUT', '/api/views', { ...before, year: { ...before.year, rules: [rule('yd000001', 'YdFrei', '#32ade6', 'palm'), rule('yd000002', 'YdDienst', '#30b46c', 'flag')] } });
    await add('Yd Reise', ['YdFrei'], '2026-01-19T00:00:00', '2026-01-23T00:00:00');
    await add('Yd Bereitschaft mit einem langen Namen', ['YdDienst'], '2026-01-20T00:00:00', '2026-01-21T00:00:00');
    await add('Yd Elternabend', [], '2026-01-20T19:00:00', '2026-01-20T20:30:00');
    await add('Yd Jahresende', ['YdDienst'], '2026-12-30T10:00:00', '2026-12-30T11:00:00');
    await page.goto(year);
    const both = cell(page, '2026-01-20').locator('.us > .u');
    await expect(both).toHaveCount(2);
    const [a, b] = [await both.nth(0).boundingBox(), await both.nth(1).boundingBox()];
    expect(Math.abs(a.width - b.width), 'the same width').toBeLessThan(1); expect(a.x + a.width).toBeLessThanOrEqual(b.x);
    await expect(cell(page, '2026-01-21').locator('.us')).toHaveCount(0);
    // January: right of the day, whole in the window
    await cell(page, '2026-01-20').hover();
    const pop = page.locator('.ypop');
    await expect(pop.locator('li')).toHaveText(['Yd ReiseYdFrei · 19.1. – 22.1.', 'Yd Bereitschaft mit einem langen NamenYdDienst · ganztags', 'Yd Elternabend19:00–20:30']);
    await expect(pop.locator('b')).toContainText('Dienstag, 20. Januar');
    const inside = async (d, side) => { const p = await pop.boundingBox(), c = await cell(page, d).boundingBox(), w = page.viewportSize(); expect(p.x >= 0 && p.y >= 0 && p.x + p.width <= w.width && p.y + p.height <= w.height, 'inside the window').toBe(true); if (side === 'right') expect(p.x).toBeGreaterThan(c.x + c.width); else expect(p.x + p.width).toBeLessThan(c.x); };
    await inside('2026-01-20', 'right');
    await cell(page, '2026-12-30').hover();
    await expect(pop.locator('li').first()).toHaveText('Yd JahresendeYdDienst · 10:00–11:00');
    await inside('2026-12-30', 'left');
    // a full day in a low window: more columns, then the count of what does not fit; always whole in the window
    for (let i = 10; i < 34; i++) await add(`Yd Voll ${i}`, [], '2026-06-10T08:00:00', '2026-06-10T09:00:00');
    await page.goto(year);
    for (const h of [900, 420]) {
      await page.setViewportSize({ width: 1440, height: h }); await cell(page, '2026-06-10').scrollIntoViewIfNeeded(); await page.mouse.move(0, 0); await cell(page, '2026-06-10').hover(); await expect(pop).toBeVisible();
      const p = await pop.boundingBox(); expect(p.y >= 0 && p.y + p.height <= h && p.x >= 0 && p.x + p.width <= 1440, `inside at ${h}`).toBe(true);
      const n = await pop.locator('li:not(.more)').count(); if (h === 900) expect(n).toBe(24); else expect(await pop.locator('li.more').count() ? +(await pop.locator('li.more').textContent()).match(/\d+/)[0] + n : n).toBe(24);
    }
    await page.setViewportSize({ width: 1440, height: 900 }); await page.goto(year); await cell(page, '2026-12-30').hover(); await expect(pop).toBeVisible();
    // a press picks the day and takes the pop-up away; an empty day has none
    await cell(page, '2026-12-30').click();
    await expect(pop).toHaveCount(0);
    await expect(cell(page, '2026-12-30')).toHaveClass(/\bsel\b/);
  } finally { await api(page, 'PUT', '/api/views', before); }
});

test('the day view creates before and after the list, on a free spot, and at a time on the axis', async ({ page }) => {
  await page.goto(day('2026-11-08'));
  await createApi(page, { summary: 'Yd Runde', start: '2026-11-10T09:00:00', end: '2026-11-10T10:30:00' });
  await page.goto(day('2026-11-10'));
  await expect(page.locator('.doc h2 .add')).toHaveCount(0);
  const rows = page.locator('.newrow'); await expect(rows).toHaveCount(2);
  const art = await page.locator('.doc article').first().boundingBox();
  expect((await rows.first().boundingBox()).y).toBeLessThan(art.y); expect((await rows.last().boundingBox()).y).toBeGreaterThan(art.y);
  await rows.first().click(); expect(await form(page)).toEqual(['2026-11-10', '2026-11-10', '09:00-10:00']);
  // the axis: the whole day, opened an hour before the first entry
  const box = page.locator('.axbox'), blks = box.locator('.blks'), P = 44, at = async h => { const r = await blks.boundingBox(); return [r.x + r.width / 2, r.y + h * P + 3]; };
  expect(await box.evaluate(b => b.scrollTop)).toBeCloseTo(8 * P, -1);
  await page.mouse.move(...await at(14.5)); await expect(box.locator('.ghost')).toHaveText('+ 14:30');
  await page.mouse.click(...await at(14.5)); expect(await form(page)).toEqual(['2026-11-10', '2026-11-10', '14:30-15:30']);
  await page.mouse.move(...await at(12)); await page.mouse.down(); await page.mouse.move(...await at(13)); await page.mouse.move(...await at(13.75)); await expect(box.locator('.ghost')).toHaveText('12:00–14:00');
  await page.mouse.up(); expect(await form(page)).toEqual(['2026-11-10', '2026-11-10', '12:00-14:00']);
  // Escape drops a drawn time, a click on an entry opens it
  await page.mouse.move(...await at(12)); await page.mouse.down(); await page.mouse.move(...await at(13)); await page.keyboard.press('Escape'); await page.mouse.up(); await expect(page.locator('#ed')).toBeHidden();
  await page.mouse.click(...await at(9.5)); await expect(page.locator('#edh')).toHaveValue('Yd Runde'); await page.keyboard.press('Escape'); await expect(page.locator('#ed')).toBeHidden();
  // pressed on an entry and let go on a free hour: nothing
  await page.mouse.move(...await at(9.5)); await page.mouse.down(); await page.mouse.move(...await at(12), { steps: 4 }); await page.mouse.up(); await page.waitForTimeout(100); await expect(page.locator('#ed')).toBeHidden();
  // the last hour ends at midnight, on the next day
  await box.evaluate(b => { b.scrollTop = b.scrollHeight; }); await page.mouse.click(...await at(23)); expect(await form(page)).toEqual(['2026-11-10', '2026-11-11', '23:00-00:00']);
  // a free spot of the document: double click
  const d = await page.locator('.doc').boundingBox(), low = await rows.last().boundingBox();
  await page.mouse.dblclick(d.x + 200, low.y + low.height + 60); expect(await form(page)).toEqual(['2026-11-10', '2026-11-10', '09:00-10:00']);
  // a day without entries: one row, and the axis is there
  await page.goto(day('2026-11-08')); await expect(page.locator('.doc article')).toHaveCount(0);
  await expect(page.locator('.newrow')).toHaveCount(1); await expect(page.locator('.axbox .dtl')).toBeVisible();
});

test.describe('on a phone', () => {
  test.use({ hasTouch: true, isMobile: true, viewport: { width: 390, height: 844 } });
  test('a tap on a day of the year shows its entries', async ({ page }) => {
    await page.goto(year);
    const c = page.locator('.planner .c[data-e]:not(.x)').first(); await c.tap();
    const pop = page.locator('.ypop'); await expect(pop).toBeVisible();
    const p = await pop.boundingBox(); expect(p.x >= 0 && p.x + p.width <= 390).toBe(true);
    await c.tap(); await expect(pop).toHaveCount(0);
  });
});
