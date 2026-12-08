//! Day timelines: the week view's compact column under each day and the day view's axis beside its document.
//!
//! Positions are CSS variables in hours, never pixels: views.css turns them into lengths (`--ppm` px per hour,
//! `--seam` px per free hour the week view folds away), so the phone and the desktop scale share one markup.
//! js/timelines.js draws the now line from `data-a` / `data-u` and the day view's metro lines from `data-m`.

use super::*;
use chrono::{NaiveDateTime, NaiveTime};

/// The shortest stretch an entry takes in the layout (hours): a 15-minute entry still needs a line of text, and two
/// entries closer than this would draw one block over the other in the same column.
const MIN_H: f64 = 0.5;

/// A timed entry on one day: hours from the day's midnight, clamped to it; `col` / `cols` / `span` place it among
/// the entries it overlaps.
pub(super) struct Slot<'a> {
    pub ev: &'a Instance,
    pub s: f64,
    pub e: f64,
    pub col: usize,
    pub cols: usize,
    pub span: usize,
}
impl Slot<'_> {
    /// the end the layout uses ([`MIN_H`])
    fn ve(&self) -> f64 {
        self.e.max(self.s + MIN_H).min(24.0)
    }
}

fn hours(t: NaiveDateTime, d: NaiveDate) -> f64 {
    ((t - d.and_time(NaiveTime::MIN)).num_minutes() as f64 / 60.0).clamp(0.0, 24.0)
}

/// A number for a CSS variable: at most 4 decimals, no trailing zeros.
pub(super) fn num(x: f64) -> String {
    let s = format!("{x:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-0" { "0".into() } else { s.to_string() }
}

/// The timed entries of `evs` on day `d` (all-day ones left out), laid out in columns: a cluster of transitively
/// overlapping entries shares its column count; an entry spans the columns to its right that stay free while it runs,
/// so a short entry inside a long one does not halve the long one.
pub(super) fn slots<'a>(evs: &[&'a Instance], d: NaiveDate) -> Vec<Slot<'a>> {
    let mut v: Vec<Slot> = evs.iter().filter(|i| !i.all_day).map(|i| Slot { ev: i, s: hours(i.start, d), e: hours(i.end, d), col: 0, cols: 1, span: 1 }).collect();
    v.sort_by(|a, b| a.s.total_cmp(&b.s).then(b.e.total_cmp(&a.e)));
    let mut i = 0;
    while i < v.len() {
        // the cluster [i, j): everything starting before the latest layout end so far
        let (mut j, mut end) = (i, f64::MIN);
        while j < v.len() && (j == i || v[j].s < end) {
            end = end.max(v[j].ve());
            j += 1;
        }
        let mut cols: Vec<f64> = vec![];
        for k in i..j {
            let c = match cols.iter().position(|&c| c <= v[k].s) {
                Some(c) => c,
                None => {
                    cols.push(0.0);
                    cols.len() - 1
                }
            };
            cols[c] = v[k].ve();
            v[k].col = c;
        }
        let n = cols.len();
        for k in i..j {
            let (s, e, col) = (v[k].s, v[k].ve(), v[k].col);
            let mut c = col + 1;
            while c < n && !(i..j).any(|o| v[o].col == c && v[o].s < e && s < v[o].ve()) {
                c += 1;
            }
            v[k].cols = n;
            v[k].span = c - col;
        }
        i = j;
    }
    v
}

/// The axis of one day. `fold`: hours without an entry shrink to a seam that names the free stretch (the week view);
/// otherwise every hour keeps its height and one free hour pads either end (the day view). `times`: a block also
/// names its time. `keys`: the blocks are the entries themselves (the week view: `data-key`, focusable through calendar.js
/// `wireItems`); otherwise the axis only mirrors a list beside it (the day view): hidden from assistive technology, a
/// block's `data-k` sends its click to the list's entry (js/timelines.js). Empty when the day has no timed entry.
pub(super) fn day_axis(sl: &[Slot], d: NaiveDate, fold: bool, times: bool, keys: bool, cls: &str, l: &L) -> String {
    if sl.is_empty() {
        return String::new();
    }
    let lo = sl.iter().map(|x| x.s).fold(f64::MAX, f64::min).floor() as usize;
    let hi = sl.iter().map(|x| x.ve()).fold(0.0, f64::max).ceil() as usize;
    let (a, b) = if fold { (lo, hi.max(lo + 1)) } else { (lo.saturating_sub(1), (hi + 1).min(24)) };
    // used[x]: hour x (a ≤ x < b) holds an entry; y / z: hours / seams above hour x
    let used: Vec<bool> = (a..b).map(|x| !fold || sl.iter().any(|s| s.s < (x + 1) as f64 && s.ve() > x as f64)).collect();
    let (mut y, mut z) = (vec![0usize; b - a + 1], vec![0usize; b - a + 1]);
    for k in 0..b - a {
        y[k + 1] = y[k] + usize::from(used[k]);
        z[k + 1] = z[k] + usize::from(!used[k]);
    }
    let u: String = used.iter().map(|&x| if x { '1' } else { '0' }).collect();
    let mut out = format!("<div class=\"dtl{cls}\" data-date=\"{d}\" data-a=\"{a}\" data-u=\"{u}\" style=\"--ty:{};--tz:{}\"{}>", y[b - a], z[b - a], if keys { "" } else { " aria-hidden=\"true\"" });
    let mut k = 0;
    while k <= b - a {
        if k < b - a && !used[k] {
            let g = (k..b - a).take_while(|&x| !used[x]).count();
            let _ = write!(out, "<span class=\"seam\" aria-hidden=\"true\" style=\"--y:{};--z:{};--g:{g}\">{}</span>", y[k], z[k], e(&l.ta("v-free-hours", &[("from", format!("{:02}:00", a + k).into()), ("to", format!("{:02}:00", a + k + g).into())])));
            k += g;
            continue;
        }
        let _ = write!(out, "<i class=\"hl\" style=\"--y:{};--z:{}\"></i><span class=\"hh\" aria-hidden=\"true\" style=\"--y:{};--z:{}\">{:02}:00</span>", y[k], z[k], y[k], z[k], a + k);
        k += 1;
    }
    out.push_str("<div class=\"blks\">");
    for x in sl {
        let h = x.s.floor() as usize - a;
        let i = x.ev;
        let tm = if i.end > i.start { format!("{}–{}", i.start.format("%H:%M"), i.end.format("%H:%M")) } else { i.start.format("%H:%M").to_string() };
        let _ = write!(out, "<span class=\"ev blk{}{}\" style=\"--c:{};--y:{};--z:{};--d:{};--l:{};--w:{}\" title=\"{}\" data-{}=\"{}\"", if i.cancelled { " cancelled" } else { "" }, if x.e - x.s >= 1.0 { " long" } else { "" }, E(&i.color), num(y[h] as f64 + x.s.fract()), z[h], num(x.e - x.s), num(x.col as f64 / x.cols as f64), num(x.span as f64 / x.cols as f64), E(&i.summary), if keys { "key" } else { "k" }, EKey(i));
        if keys && i.start_date() != d {
            let _ = write!(out, " data-date=\"{}\"", i.start_date());
        }
        if keys {
            drag_attrs(&mut out, i);
        }
        let _ = write!(out, "><b>{}</b>", E(&i.summary));
        if times {
            let _ = write!(out, " <small>{}</small>", if x.e - x.s >= 1.0 { tm } else { i.start.format("%H:%M").to_string() });
        }
        out.push_str("</span>");
    }
    out.push_str("<i class=\"now\" hidden></i></div></div>");
    out
}
