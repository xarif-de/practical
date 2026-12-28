// The visual check's own check: a fault of each kind, planted in a small page, is named by compare(look, look); what
// nobody sees and what lies within the tolerance is not.
import { expect, test } from '../lib/test.mjs';
import { compare, look, read, write } from '../lib/look.mjs';

const HTML = `<style>
  body { margin: 0; font: 16px sans-serif; } .row { display: flex; gap: 8px; padding: 10px; } .btn { padding: 4px 10px; border: 1px solid #888; border-radius: 6px; background: #eef; }
  .badge::before { content: ""; display: inline-block; width: 8px; height: 8px; background: green; } .wrap { display: contents; }
  .over { position: fixed; left: 0; top: 200px; width: 300px; height: 60px; background: #fff; } .under { position: absolute; left: 20px; top: 215px; }
  .veil { position: fixed; left: 0; top: 300px; width: 300px; height: 60px; background: rgba(0, 0, 0, .3); } .dim { position: absolute; left: 20px; top: 315px; } .pinned { position: fixed; left: 20px; top: 400px; } .bar { position: absolute; left: 0; top: 450px; width: 200px; height: 20px; background: #ccc; } .lid { position: absolute; top: 445px; width: 21px; height: 30px; background: #fff; }
  .cut { width: 60px; overflow: hidden; white-space: nowrap; }
</style>
<svg width="0" height="0"><symbol id="i-a" viewBox="0 0 10 10"><path d="M0 0h10v10z"/></symbol><symbol id="i-b" viewBox="0 0 10 10"><path d="M0 0h5v5z"/></symbol></svg>
<div class="row"><button class="btn" id="save">Speichern</button><button class="btn" id="stop">Abbrechen</button><span class="badge">neu</span></div>
<div class="wrap"><p id="in">im Rahmen</p></div>
<svg id="pic" width="100" height="20"><use href="#i-a" width="10" height="10"/><line x1="0" y1="15" x2="90" y2="15" stroke="#333" stroke-width="2"/></svg>
<div class="cut" id="cut">abgeschnitten</div><input id="box" type="checkbox"><input id="field" value="Text">
<p class="under">verdeckt</p><div class="over"></div><p class="dim">hinter dem Schleier</p><div class="veil"></div>
<a class="link"><b>zwei</b> <em>Teile</em></a><img id="img" alt="" width="20" height="20" src="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='20' height='20'%3E%3Cpath d='M0 0h20v20z'/%3E%3C/svg%3E"><textarea id="area">alt</textarea>
<div style="width: 20px; height: 20px; overflow: hidden"><p class="pinned">angeheftet</p></div>
<div class="bar"></div><i class="lid" style="left: 0"></i><i class="lid" style="left: 90px"></i><i class="lid" style="left: 180px"></i>`;

const FAULTS = {
  colour: [p => p.evaluate(() => { save.style.color = 'rgb(200, 0, 0)'; }), /button#save\.btn "Speichern": color .* → rgb\(200, 0, 0\)/],
  gap: [p => p.evaluate(() => { document.querySelector('.row').style.gap = '10px'; }), /button#stop\.btn "Abbrechen": 2 px right/],
  'padding, text moved in its box': [p => p.evaluate(() => { save.style.padding = '4px 8px 4px 12px'; }), /"Speichern": text 2 px right/],
  corner: [p => p.evaluate(() => { document.getElementById('stop').style.borderRadius = '2px'; }), /border-top-left-radius 6px → 2px/],
  text: [p => p.evaluate(() => { save.textContent = 'Sichern'; }), /button#save\.btn: text "Speichern" → "Sichern"/],
  'lost element': [p => p.evaluate(() => save.remove()), /gone: button#save\.btn "Speichern"/],
  'other icon': [p => p.evaluate(() => document.querySelector('use').setAttribute('href', '#i-b')), /use: drawing i-a:\w+ → i-b:\w+/],
  'changed drawing': [p => p.evaluate(() => document.querySelector('#i-a path').setAttribute('d', 'M0 0h9v9z')), /use: drawing i-a:(\w+) → i-a:(?!\1)\w+/],
  'line without a height': [p => p.evaluate(() => document.querySelector('line').remove()), /gone: line/],
  'inside display: contents': [p => p.evaluate(() => { document.getElementById('in').style.fontWeight = '700'; }), /p#in "im Rahmen": font-weight 400 → 700/],
  'pseudo-element': [p => p.addStyleTag({ content: '.badge::before { background: red }' }), /span\.badge "neu"::before: background-color/],
  'behind a veil': [p => p.evaluate(() => { document.querySelector('.dim').textContent = 'anders'; }), /p\.dim: text "hinter dem Schleier" → "anders"/],
  'newly covered': [p => p.evaluate(() => { document.querySelector('.over').style.cssText = 'top: 0; height: 40px; width: 800px'; }), /"Speichern": covered by div\.over/],
  'cut off less': [p => p.evaluate(() => { cut.style.width = '70px'; }), /div#cut\.cut "abgeschnitten": 10 px wider/],
  'thicker by half a pixel': [p => p.evaluate(() => document.querySelector('line').setAttribute('stroke-width', '2.4')), /line: stroke-width 2px → 2\.4px/],
  'letters larger by less than half a pixel': [p => p.evaluate(() => { save.style.fontSize = '13.6px'; }), /"Speichern": font-size .* → 13\.6px/],
  'underline of a link in parts': [p => p.addStyleTag({ content: '.link { text-decoration: underline }' }), /a\.link: text-decoration-line – → underline/],
  'other image of the same size': [p => p.evaluate(() => { img.src = img.src.replace('h20v20z', 'h20v9z'); return img.decode(); }), /img#img: drawing/],
  'textarea value': [p => p.evaluate(() => { area.value = 'neu'; }), /textarea#area: text "alt" → "neu"/],
  'fixed inside a clipping box': [p => p.evaluate(() => { document.querySelector('.pinned').textContent = 'anders'; }), /p\.pinned: text "angeheftet" → "anders"/],
  'covered in places only': [p => p.addStyleTag({ content: '.bar { background: red }' }), /div\.bar: background-color/],
  checked: [p => p.evaluate(() => { box.checked = true; }), /input#box: text "\[ \]" → "\[x\]"/],
  'field value': [p => p.evaluate(() => { field.value = 'Test'; }), /input#field: text "Text" → "Test"/],
};
const UNSEEN = {
  nothing: () => {},
  'an invisible wrapper': p => p.evaluate(() => { const w = document.createElement('div'), r = document.querySelector('.row'); r.before(w); w.append(r); }),
  'a renamed class': p => p.evaluate(() => { cut.className = 'cut other'; }),
  'under an opaque box': p => p.evaluate(() => { document.querySelector('.under').textContent = 'anders'; }),
  'transparent': p => p.evaluate(() => { const s = document.createElement('p'); s.textContent = 'x'; s.style.cssText = 'position: absolute; opacity: 0'; document.body.append(s); }),
  'less than half a pixel': p => p.evaluate(() => { document.querySelector('.row').style.gap = '8.2px'; }),
};

test('the look names a planted fault of every kind and nothing else', async ({ page }) => {
  const fresh = async () => { await page.setContent(HTML); return look(page); };
  for (const [kind, [plant, said]] of Object.entries(FAULTS)) {
    const before = await fresh();
    await plant(page);
    expect.soft(compare(before, await look(page)).join('\n'), kind).toMatch(said);
  }
  for (const [kind, plant] of Object.entries(UNSEEN)) {
    const before = await fresh();
    await plant(page);
    expect.soft(compare(before, await look(page)), kind).toEqual([]);
  }
  const l = await fresh();
  expect(read(write(l)), 'written and read back').toEqual(l);
});
