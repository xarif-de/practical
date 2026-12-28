// The look of a page as data, for the visual check: every element visible in the viewport with its box, its text and
// the text's box, the style that paints it, its drawing (icon, SVG shape, image) and what hides it. `look(page)` reads
// it, `write`/`read` keep it as a reference (JSON, one element per line: a git diff reads), `compare(before, after)`
// says the difference in words.
// Why not screenshots: a new Chromium rasterises glyphs differently (Playwright 1.65.2 → 1.66.0: all 24 references
// changed); a pixel tolerance that lets that pass lets 9 of 10 faults pass as well. Trial 2026-12-28, random faults in
// styles, texts, icons and elements, truth = the exact screenshot: 433 of 436 visible faults found, the other 3
// at most 6 of 255 colour steps; the same browser change shows in 7 of 24 looks, by real shifts (contact list, 1 px a row). Not seen: what only the rasteriser knows,
// native parts of controls (`::-webkit-*`), anything below the fold.

/** Runs in the page. */
async function capture() {
  const VW = innerWidth, VH = innerHeight, r1 = n => Math.round(n * 10) / 10;
  const NONE = /^(none|normal|auto|0px|rgba\(0, 0, 0, 0\)|visible|static|0s)$/;
  const PAINT = ['background-image', 'box-shadow', 'filter', 'backdrop-filter', 'mix-blend-mode', 'clip-path', 'mask-image', 'transform', 'translate', 'rotate', 'scale', 'z-index'];
  const TEXT = ['color', '-webkit-text-fill-color', 'font-family', 'font-size', 'font-weight', 'font-style', 'font-stretch', 'font-variant-caps', 'font-variant-numeric', 'font-feature-settings', 'letter-spacing', 'word-spacing', 'text-transform', 'text-shadow'];
  const SHAPE = ['fill', 'fill-opacity', 'stroke', 'stroke-width', 'stroke-opacity', 'stroke-dasharray', 'stroke-dashoffset', 'stroke-linecap', 'stroke-linejoin'];
  const style = (cs, text, svg) => {
    const o = {}, put = (k, v = cs.getPropertyValue(k)) => { if (v && !NONE.test(v) && !(v === '1' && k.endsWith('opacity'))) o[k] = v.replaceAll(location.origin, ''); };
    put('background-color'); PAINT.forEach(k => put(k));
    if (cs.objectFit !== 'fill') o['object-fit'] = cs.objectFit;
    if (cs.opacity !== '1') o.opacity = cs.opacity;
    if (o['background-image']) for (const k of ['background-size', 'background-position', 'background-repeat', 'background-clip', 'background-origin']) o[k] = cs.getPropertyValue(k);
    if (o['mask-image']) for (const k of ['mask-size', 'mask-position', 'mask-repeat']) o[k] = cs.getPropertyValue(k);
    for (const s of ['top', 'right', 'bottom', 'left']) if (cs.getPropertyValue(`border-${s}-width`) !== '0px') o[`border-${s}`] = ['width', 'style', 'color'].map(k => cs.getPropertyValue(`border-${s}-${k}`)).join(' ');
    if (o['background-color'] || o['background-image'] || o['box-shadow'] || o['border-top'] || o['border-right'] || o['border-bottom'] || o['border-left'] || cs.overflowX !== 'visible')
      for (const c of ['top-left', 'top-right', 'bottom-right', 'bottom-left']) put(`border-${c}-radius`);
    if (cs.outlineStyle !== 'none' && cs.outlineWidth !== '0px') o.outline = `${cs.outlineWidth} ${cs.outlineStyle} ${cs.outlineColor} ${cs.outlineOffset}`;
    if (text) TEXT.forEach(k => put(k));
    // drawn over the text of the parts as well, yet not inherited: read where they are set
    if (cs.textDecorationLine !== 'none') for (const k of ['line', 'style', 'color', 'thickness']) o[`text-decoration-${k}`] = cs.getPropertyValue(`text-decoration-${k}`);
    if (cs.textDecorationLine !== 'none') put('text-underline-offset');
    if (cs.textOverflow !== 'clip') o['text-overflow'] = cs.textOverflow;
    put('-webkit-line-clamp');
    if (svg) { SHAPE.forEach(k => put(k)); o.color = cs.color; }
    return o;
  };
  // the drawings behind <use href="…#id">: a changed or missing symbol shows as another hash
  const hash = s => { let h = 5381; for (let i = 0; i < s.length; i++) h = (h * 33 ^ s.charCodeAt(i)) >>> 0; return h.toString(36); };
  const sprites = window.__lookSprites ??= {};
  const drawing = async href => {
    const [url, id] = href.split('#');
    if (!url) { const s = document.getElementById(id); return s ? hash(s.outerHTML) : 'MISSING'; }
    const doc = await (sprites[url] ??= fetch(url).then(r => r.ok ? r.text() : '').then(t => new DOMParser().parseFromString(t, 'image/svg+xml')));
    const s = doc.getElementById(id); return s ? hash(s.outerHTML) : 'MISSING';
  };
  const out = [], els = [];
  // clips: what cuts off an element in the flow, an absolute one, a fixed one (each by its containing block)
  const walk = async (el, depth, clips) => {
    if (/^(script|style|template|noscript|head|link|meta|title|defs|symbol)$/i.test(el.tagName)) return;
    const cs = getComputedStyle(el), bare = cs.display === 'contents'; // without a box of its own: checkVisibility() says no, its content shows
    if (!bare && !el.checkVisibility({ opacityProperty: true })) return;
    const own = document.createRange(); if (bare) own.selectNodeContents(el);
    const b = (bare ? own : el).getBoundingClientRect(), svg = el instanceof SVGElement;
    const clip = cs.position === 'fixed' ? clips.fixed : cs.position === 'absolute' ? clips.abs : clips.flow;
    const text = [...el.childNodes].filter(n => n.nodeType === 3 && n.data.trim());
    const x0 = Math.max(b.left, clip[0]), y0 = Math.max(b.top, clip[1]), x1 = Math.min(b.right, clip[2]), y1 = Math.min(b.bottom, clip[3]);
    const seen = (x1 > x0 || (b.width === 0 && x1 === x0)) && (y1 > y0 || (b.height === 0 && y1 === y0)) && b.width + b.height > 0 && cs.visibility === 'visible'; // a line has no width or height, its stroke or ::before shows
    if (seen && !el.closest('[data-look-skip]')) {
      const n = { d: depth, k: el.localName + (el.id ? `#${el.id}` : '') + [...el.classList].map(c => `.${c}`).join('') + (el.getAttribute('name') ? `[${el.getAttribute('name')}]` : ''), b: [b.left, b.top, b.width, b.height].map(r1) };
      if (x0 > b.left || y0 > b.top || x1 < b.right || y1 < b.bottom) n.v = [x0, y0, x1 - x0, y1 - y0].map(r1); // the part not cut off
      const field = /^(input|textarea|select)$/.test(el.localName);
      if (field) {
        n.t = `${el.type === 'checkbox' || el.type === 'radio' ? (el.checked ? '[x]' : '[ ]') : el.localName === 'select' ? el.selectedOptions[0]?.text ?? '' : el.value || `‹${el.placeholder || ''}›`}${el.disabled ? ' (disabled)' : ''}`;
        n.tb = [b.left + parseFloat(cs.paddingLeft), b.top + parseFloat(cs.paddingTop), b.width - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight), b.height - parseFloat(cs.paddingTop) - parseFloat(cs.paddingBottom)].map(r1);
      } else if (text.length) {
        n.t = text.map(t => t.data.replace(/\s+/g, ' ').trim()).join(' ¦ ');
        const g = document.createRange(), a = text.map(t => (g.selectNodeContents(t), g.getBoundingClientRect())).filter(r => r.width);
        g.setStart(text[0], 0); g.setEnd(text.at(-1), text.at(-1).length);
        const m = a.length ? [Math.min(...a.map(r => r.left)), Math.min(...a.map(r => r.top)), Math.max(...a.map(r => r.right)), Math.max(...a.map(r => r.bottom))] : [0, 0, 0, 0];
        n.tb = [m[0], m[1], m[2] - m[0], m[3] - m[1]].map(r1);
      }
      n.s = style(cs, text.length || field, svg);
      if (field) { n.s['text-align'] = cs.textAlign; n.s['accent-color'] = cs.accentColor; n.s.appearance = cs.appearance; if (!el.value && el.placeholder) n.s.placeholder = getComputedStyle(el, '::placeholder').color; }
      if (el.localName === 'li' && cs.display === 'list-item' && cs.listStyleType !== 'none') n.s['list-style'] = `${cs.listStyleType} ${cs.listStylePosition}`;
      if (el.localName === 'use') { const h = el.getAttribute('href') || el.getAttribute('xlink:href') || ''; n.i = `${h.split('#')[1]}:${await drawing(h)}`; }
      else if (svg && el.localName !== 'svg' && el.localName !== 'g') n.i = hash([...el.attributes].filter(a => !/^(class|id|style)$/.test(a.name)).map(a => `${a.name}=${a.value}`).join(' '));
      if (el.localName === 'img') { const u = el.currentSrc || el.src; n.i = `${u.startsWith('data:') ? hash(u) : u.replace(location.origin, '')} ${el.naturalWidth}x${el.naturalHeight}`; } // an asset's ?v= is the hash of its content
      for (const p of ['::before', '::after']) {
        const ps = getComputedStyle(el, p); if (/^(none|normal)$/.test(ps.content) || ps.display === 'none') continue;
        const o = style(ps, ps.content !== '""', false);
        for (const k of ['content', 'display', 'position', 'width', 'height', 'top', 'left', 'margin-top', 'margin-left', 'visibility']) { const v = ps.getPropertyValue(k); if (v && !(k !== 'content' && NONE.test(v))) o[k] = v; }
        n[p] = o;
      }
      out.push(n); els.push([el, n, x0, y0, x1, y1]);
    }
    if (!bare) {
      const inner = cs.overflowX !== 'visible' || cs.overflowY !== 'visible' ? [x0, y0, x1, y1] : clip;
      const holds = ['transform', 'translate', 'rotate', 'scale', 'filter', 'backdropFilter', 'perspective'].some(k => cs[k] && cs[k] !== 'none') || /paint|layout|strict|content/.test(cs.contain) || /transform|filter|perspective/.test(cs.willChange);
      clips = { flow: inner, abs: holds || cs.position !== 'static' ? inner : clips.abs, fixed: holds ? inner : clips.fixed };
    }
    if (Object.values(clips).some(c => c[2] > c[0] && c[3] > c[1])) for (const c of el.children) await walk(c, depth + 1, clips);
  };
  const all = [0, 0, VW, VH];
  await walk(document.body, 0, { flow: all, abs: all, fixed: all });
  // `u`: what hides an element whole: one opaque box above it that holds all of its visible part. A dialog's veil or an
  // invisible control over a badge leaves it to be seen. What takes no pointer is never found this way, neither hidden
  // nor hiding.
  const alpha = c => { const m = c.match(/^(?:rgba|color|oklch|oklab|hsla|lab|lch)\(.*?[,/]\s*([\d.]+)\)$/); return c === 'transparent' ? 0 : c.startsWith('rgba') || c.includes('/') ? Number(m?.[1] ?? 1) : 1; };
  const kin = (a, b) => a.contains(b) || b.contains(a);
  for (const [el, n, x0, y0, x1, y1] of els) {
    if (getComputedStyle(el).pointerEvents === 'none') continue;
    const at = (fx, fy) => document.elementFromPoint(x0 + (x1 - x0) * fx, y0 + (y1 - y0) * fy);
    if ([[.5, .5], [.1, .1], [.9, .1], [.1, .9], [.9, .9]].some(([x, y]) => { const t = at(x, y); return !t || kin(t, el); })) continue;
    let lid = null;
    for (let e = at(.5, .5); e && !e.contains(el); e = e.parentElement) {
      const cs = getComputedStyle(e), b = e.getBoundingClientRect();
      if (cs.opacity !== '1') { lid = null; break; }
      if (!lid && alpha(cs.backgroundColor) === 1 && b.left <= x0 + .5 && b.top <= y0 + .5 && b.right >= x1 - .5 && b.bottom >= y1 - .5) lid = e;
    }
    if (lid) n.u = lid.localName + (lid.id ? `#${lid.id}` : '') + [...lid.classList].map(c => `.${c}`).join('');
  }
  return { w: VW, h: VH, n: out };
}
export const look = page => page.evaluate(capture);

const STYLES = ['s', '::before', '::after'];
/** A look as text: one line per element, its styles named by their hash and listed once, sorted, at the end. */
export function write({ w, h, n }) {
  const styles = new Map(), id = o => {
    const t = JSON.stringify(o); let k = 5381; for (let i = 0; i < t.length; i++) k = (k * 33 ^ t.charCodeAt(i)) >>> 0;
    const key = k.toString(36); if (styles.has(key) && styles.get(key) !== t) throw new Error(`two styles with the hash ${key}`);
    styles.set(key, t); return key;
  };
  const lines = n.map(e => JSON.stringify(Object.fromEntries(Object.entries(e).map(([k, v]) => [k, STYLES.includes(k) ? id(v) : v]))));
  return `{"w":${w},"h":${h},"n":[\n${lines.join(',\n')}\n],"styles":{\n${[...styles].sort(([a], [b]) => (a < b ? -1 : 1)).map(([k, t]) => `"${k}":${t}`).join(',\n')}\n}}\n`;
}
export function read(text) {
  const { styles, ...l } = JSON.parse(text);
  for (const e of l.n) for (const k of STYLES) if (e[k]) e[k] = styles[e[k]];
  return l;
}

/** Pairs of the two element lists (LCS over `id`), unmatched ones with null. */
function align(a, b, id) {
  const A = a.map(id), B = b.map(id), pairs = [];
  let s = 0; while (s < A.length && s < B.length && A[s] === B[s]) s++;
  let e = 0; while (e < A.length - s && e < B.length - s && A[A.length - 1 - e] === B[B.length - 1 - e]) e++;
  for (let i = 0; i < s; i++) pairs.push([a[i], b[i]]);
  const n = A.length - s - e, m = B.length - s - e, L = Array.from({ length: n + 1 }, () => new Uint16Array(m + 1));
  for (let i = n - 1; i >= 0; i--) for (let j = m - 1; j >= 0; j--) L[i][j] = A[s + i] === B[s + j] ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
  for (let i = 0, j = 0; i < n || j < m;) {
    if (i < n && j < m && A[s + i] === B[s + j]) pairs.push([a[s + i++], b[s + j++]]);
    else if (j >= m || (i < n && L[i + 1][j] >= L[i][j + 1])) pairs.push([a[s + i++], null]);
    else pairs.push([null, b[s + j++]]);
  }
  for (let i = e; i > 0; i--) pairs.push([a[A.length - i], b[B.length - i]]);
  return pairs;
}

const blank = n => !n.t && !n.i && !n['::before'] && !n['::after'] && !Object.keys(n.s).length && !/^(canvas|video|iframe|object|embed)\b/.test(n.k);
const name = n => `${n.k}${n.t ? ` "${n.t.slice(0, 40)}"` : ''}`;
/** What differs from look `a` to look `b`, in words; [] = the same. `px`: a box may differ by this much; `textPx`: a
 *  text's width (glyph advances) by this much. */
export function compare(a, b, { px = 0.5, textPx = px } = {}) {
  const out = [], moves = new Map();
  // by place in the tree + name + text; what is left over between two matches again without the place (a new wrapper),
  // without the text (a new text), without the classes (a renamed class): every pair is compared in full
  let pairs = [], gone = [], come = [];
  const flush = () => {
    for (const id of [n => `${n.k} ${n.t ?? ''}`, n => `${n.d} ${n.k}`, n => `${n.k.replace(/\.[^#[]*/, '')} ${n.t ?? ''}`]) {
      if (!gone.length || !come.length) break;
      const l = align(gone, come, id); gone = []; come = [];
      for (const [x, y] of l) if (x && y) pairs.push([x, y]); else if (x) gone.push(x); else come.push(y);
    }
    pairs.push(...gone.map(n => [n, null]), ...come.map(n => [null, n])); gone = []; come = [];
  };
  for (const [x, y] of align(a.n, b.n, n => `${n.d} ${n.k} ${n.t ?? ''}`)) { if (x && y) { flush(); pairs.push([x, y]); } else if (x) gone.push(x); else come.push(y); }
  flush();
  const off = (p, q, tol) => p && q ? p.map((v, i) => Math.round((q[i] - v) * 10) / 10).map((d, i) => Math.abs(d) > (i === 2 ? tol : px) ? d : 0) : (p || q) ? null : [0, 0, 0, 0];
  const styles = (n, p, x = {}, y = {}) => { for (const k of new Set([...Object.keys(x), ...Object.keys(y)])) if (x[k] !== y[k] && !(PLACE.has(k) && near(x[k], y[k], px))) out.push(`${name(n)}${p}: ${k} ${x[k] ?? '–'} → ${y[k] ?? '–'}`); };
  for (const [x, y] of pairs) {
    if ((x ?? y).u && (!x || !y || y.u)) continue; // hidden before and after: nobody sees it
    if ((!x || !y) && blank(x ?? y)) continue; // a box that paints nothing; its parts speak for themselves
    if (!y) { out.push(`gone: ${name(x)}`); continue; }
    if (!x) { out.push(`new: ${name(y)}`); continue; }
    if (x.u !== y.u) { out.push(`${name(x)}: ${y.u ? `covered by ${y.u}` : `no longer covered by ${x.u}`}`); continue; }
    if (x.t !== y.t) out.push(`${x.k}: text "${x.t ?? ''}" → "${y.t ?? ''}"`);
    if (x.i !== y.i) out.push(`${name(x)}: drawing ${x.i} → ${y.i}`);
    styles(x, '', x.s, y.s); styles(x, '::before', x['::before'], y['::before']); styles(x, '::after', x['::after'], y['::after']);
    const m = off(x.b, y.b, px), v = off(x.v ?? x.b, y.v ?? y.b, px), t = off(x.tb, y.tb, textPx);
    const say = m?.some(Boolean) ? ['', m] : v?.some(Boolean) ? ['visible part ', v] : x.t === y.t && t?.some(Boolean) ? ['text ', t] : null;
    if (say) { const g = say[0] + say[1]; if (!moves.has(g)) moves.set(g, []); moves.get(g).push([x, say]); }
  }
  // one shift moves many: the first element with it, then how many more
  for (const l of moves.values()) {
    const [x, [what, d]] = l[0], w = ['right', 'down', 'wider', 'taller'], o = ['left', 'up', 'narrower', 'lower'];
    out.push(`${name(x)}: ${what}${d.map((v, i) => v ? `${Math.abs(v)} px ${v > 0 ? w[i] : o[i]}` : '').filter(Boolean).join(', ')}${l.length > 1 ? ` (and ${l.length - 1} more)` : ''}`);
  }
  return out;
}
// styles that follow from the layout, a pseudo-element's box; every other value counts exactly
const PLACE = new Set(['width', 'height', 'top', 'left', 'margin-top', 'margin-left']);
/** The same style value but for lengths within `px`. */
function near(x, y, px) {
  if (x === undefined || y === undefined) return false;
  const re = /-?[\d.]+(?=px)/g, p = x.match(re), q = y.match(re);
  return !!p && !!q && p.length === q.length && x.replace(re, '#') === y.replace(re, '#') && p.every((v, i) => Math.abs(v - q[i]) <= px);
}
