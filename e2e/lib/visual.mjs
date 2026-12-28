// `shot(title, body)`: one visual test; `body(page, snap)` drives the UI and calls `snap(name)` per state: the look of
// the page (lib/look.mjs), settled and the pointer parked, against its reference (visual/__looks__/<project>/<name>.json;
// `--update-snapshots` writes the references that differ). A state that differs leaves a screenshot in the test's output.
import fs from 'node:fs';
import path from 'node:path';
import { BASE, E2E } from './env.mjs';
import { compare, look, read, write } from './look.mjs';
import { expect, settle, test } from './test.mjs';

const MAX_LINES = 40;

export function shot(title, body) {
  test(title, async ({ page }, testInfo) => {
    // read-only: the visual projects share one DB across parallel workers, so nothing may be written —
    // a write is aborted here (the app then shows its error, the test fails on the dialog/assert)
    const writes = [];
    await page.route(u => u.href.startsWith(BASE), async route => {
      const r = route.request();
      if (r.method() === 'GET' || r.method() === 'HEAD') return route.fallback();
      // signing another user in (loginAs: empty states of carol) only changes this context's session
      if (r.method() === 'POST' && new URL(r.url()).pathname === '/login') return route.fallback();
      writes.push(`${r.method()} ${r.url()}`);
      return route.abort('blockedbyclient');
    });
    const names = new Set(), update = testInfo.config.updateSnapshots;
    // skip: locators of what changes on its own (e.g. the version): neither it nor its parts are compared
    const snap = async (name, { skip = [] } = {}) => {
      if (names.has(name)) throw new Error(`duplicate state name ${name}`);
      names.add(name);
      await page.mouse.move(1, 1); // no hover state
      await settle(page);
      for (const l of skip) await l.evaluateAll(els => els.forEach(e => e.setAttribute('data-look-skip', '')));
      const now = await look(page), file = path.join(E2E, 'visual/__looks__', testInfo.project.name, `${name}.json`);
      const had = fs.existsSync(file), diff = had ? compare(read(fs.readFileSync(file, 'utf8')), now) : [];
      if (had && !diff.length && update !== 'all') return;
      if (update === 'all' || update === 'changed') { fs.mkdirSync(path.dirname(file), { recursive: true }); fs.writeFileSync(file, write(now)); return; }
      await page.screenshot({ path: testInfo.outputPath(`${name}.png`), animations: 'disabled' });
      const why = had ? [`${name} looks different (${diff.length}):`, ...diff.slice(0, MAX_LINES).map(d => `  ${d}`), ...(diff.length > MAX_LINES ? [`  … ${diff.length - MAX_LINES} more`] : [])] : [`${name}: no reference ${path.relative(E2E, file)}`];
      expect.soft(false, `${why.join('\n')}\n  as it looks now: ${testInfo.outputPath(`${name}.png`)}\n  intended? mise run visual -- --update-snapshots`).toBe(true); // soft: the other states report too
    };
    await body(page, snap, testInfo);
    if (page.__dialogs.length) throw new Error(`unexpected dialogs: ${page.__dialogs.join(' | ')}`);
    if (writes.length) throw new Error(`visual tests must not write: ${writes.join(', ')}`);
  });
}
export const isPhone = testInfo => testInfo.project.name.includes('phone');
