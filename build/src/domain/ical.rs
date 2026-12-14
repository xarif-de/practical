//! Small iCalendar/vCard helpers on top of caldata's ContentLine model:
//! text (un)escaping, typed reads of untyped properties, time-zone folding
//! into the user's zone, and line folding for generated objects.
//!
//! Key helpers: [`assemble`] (a VCALENDAR from parts), [`split_line`] (name, parameters, value),
//! [`rrule_canon`] (an RRULE in any case → its canonical upper-case form), fold and unfold.

use caldata::component::GetContentLines;
use caldata::parser::ContentLine;
use std::borrow::Cow;
use caldata::types::{CalDateOrDateTime, Tz};
use chrono::{NaiveDate, NaiveDateTime, TimeZone};

/// RFC 5545 §3.3.11 TEXT unescape.
pub fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            c => out.push(c),
        }
    }
    out
}

/// Split a TEXT list value on unescaped commas.
pub fn split_list(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut esc = false;
    for c in s.chars() {
        if esc {
            cur.push('\\');
            cur.push(c);
            esc = false;
        } else if c == '\\' {
            esc = true;
        } else if c == ',' {
            out.push(unescape(&cur));
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(unescape(&cur));
    }
    out.into_iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

/// The first `name` property of a component (caldata 0.19 keeps typed properties in fields; this reads them as
/// content lines again, owned for those, borrowed for the rest).
pub fn prop<'a, C: GetContentLines>(c: &'a C, name: &str) -> Option<Cow<'a, ContentLine>> {
    c.get_named_content_line(name).into_iter().next()
}

/// Every `name` property of a component, in order.
pub fn props<'a, C: GetContentLines>(c: &'a C, name: &str) -> Vec<Cow<'a, ContentLine>> {
    c.get_named_content_line(name)
}

pub fn text<C: GetContentLines>(c: &C, name: &str) -> Option<String> {
    prop(c, name).map(|p| unescape(&p.value)).filter(|s| !s.is_empty())
}

pub fn list<C: GetContentLines>(c: &C, name: &str) -> Vec<String> {
    props(c, name).iter().flat_map(|p| split_list(&p.value)).collect()
}

/// The VCALENDAR text PractiCal stores: its VTIMEZONE (if any), the master `component` (VEVENT | VTODO) of
/// `lines` (folded here), then the stored objects' other blocks verbatim (overrides, foreign components).
pub fn assemble(vtimezone: Option<String>, component: &str, lines: Vec<String>, extra_blocks: &[String]) -> String {
    let mut out = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//xarif.de//PractiCal//DE\r\nCALSCALE:GREGORIAN\r\n");
    if let Some(v) = vtimezone {
        out.push_str(v.trim_end());
        out.push_str("\r\n");
    }
    out.push_str(&format!("BEGIN:{component}\r\n"));
    for line in lines {
        out.push_str(&fold(&line));
        out.push_str("\r\n");
    }
    out.push_str(&format!("END:{component}\r\n"));
    for b in extra_blocks {
        out.push_str(b.trim_end());
        out.push_str("\r\n");
    }
    out.push_str("END:VCALENDAR\r\n");
    out
}

/// A save's lines `new` made byte-stable against the stored lines `stored` (both unfolded: one component's own
/// properties, one VALARM's, or one vCard's): a written line whose `canon` equals that of a stored line not yet taken
/// becomes that stored line as written — parameter order, case and quoting stay the other client's — and the result
/// follows the stored order: a kept line at its place, a changed line of a property at the place of that property's
/// first stored line not kept, an added one after the property's last line, a property the object did not have at the
/// end (in written order). `name` is a line's property name. So a save that changes one field rewrites that field's
/// lines and the stamps (DTSTAMP, SEQUENCE, LAST-MODIFIED, REV) only (tests `it::interop`).
pub fn stabilize(new: Vec<String>, stored: &[String], canon: impl Fn(&str) -> String, name: impl Fn(&str) -> String) -> Vec<String> {
    let keys: Vec<String> = stored.iter().map(|s| canon(s)).collect();
    let mut used = vec![false; stored.len()];
    // (line, the stored line it is, property name)
    let items: Vec<(String, Option<usize>, String)> = new
        .into_iter()
        .map(|w| {
            let c = canon(&w);
            let hit = (0..stored.len()).find(|&i| !used[i] && keys[i] == c);
            if let Some(i) = hit {
                used[i] = true;
            }
            let n = name(&w);
            (hit.map_or(w, |i| stored[i].clone()), hit, n)
        })
        .collect();
    let mut done = vec![false; items.len()];
    let mut out: Vec<(String, String)> = Vec::with_capacity(items.len());
    for (i, s) in stored.iter().enumerate() {
        if used[i] {
            if let Some(j) = items.iter().position(|it| it.1 == Some(i)) {
                done[j] = true;
                out.push((items[j].2.clone(), items[j].0.clone()));
            }
            continue;
        }
        let n = name(s);
        for (j, it) in items.iter().enumerate() {
            if !done[j] && it.1.is_none() && it.2 == n {
                done[j] = true;
                out.push((it.2.clone(), it.0.clone()));
            }
        }
    }
    for (j, it) in items.into_iter().enumerate() {
        if !done[j] {
            let at = out.iter().rposition(|(n, _)| *n == it.2).map_or(out.len(), |p| p + 1);
            out.insert(at, (it.2, it.0));
        }
    }
    out.into_iter().map(|(_, l)| l).collect()
}

/// What an iCalendar line means for [`stabilize`]: its name, its parameters sorted (`split_line`: names and enumerated
/// values upper-case, quotes gone) and its value, with the spellings PractiCal writes differently from other clients
/// read as one: the `mailto:` scheme of a CAL-ADDRESS in any case, an RRULE as `rrule_meaning` reads it, GEO at the six
/// decimals `build_vevent` writes, a VALUE naming the default type.
pub fn canon_line(l: &str) -> String {
    let (name, mut params, value) = split_line(l);
    // a VALUE parameter that names the property's default type (RFC 5545 §3.8: URL and ATTACH are URIs, the dates
    // DATE-TIME, a TRIGGER a DURATION; Apple writes `URL;VALUE=URI:`, Thunderbird `TRIGGER;VALUE=DURATION:`) says nothing
    let default = match name.as_str() {
        "URL" | "ATTACH" => "URI",
        "DTSTART" | "DTEND" | "DUE" | "EXDATE" | "RDATE" | "RECURRENCE-ID" => "DATE-TIME",
        "TRIGGER" => "DURATION",
        _ => "",
    };
    params.retain(|(k, v)| !(k == "VALUE" && v == default));
    params.sort();
    let value = match name.as_str() {
        "ORGANIZER" | "ATTENDEE" if value.get(..7).is_some_and(|h| h.eq_ignore_ascii_case("mailto:")) => format!("mailto:{}", &value[7..]),
        "RRULE" => rrule_meaning(&value),
        "GEO" => value.split_once(';').and_then(|(a, b)| Some(format!("{:.6};{:.6}", a.trim().parse::<f64>().ok()?, b.trim().parse::<f64>().ok()?))).unwrap_or(value),
        _ => value,
    };
    let params: Vec<String> = params.into_iter().map(|(k, v)| format!("{k}={v}")).collect();
    format!("{name}\u{1}{}\u{1}{value}", params.join("\u{2}"))
}

/// Fold a content line at 75 octets (RFC 5545 §3.1). Every line PractiCal writes (events, tasks, vCards, history
/// restores) passes here, so this is also where control characters end: a content line cannot carry any but
/// HTAB (RFC 5545 §3.1 VALUE-CHAR, RFC 6350 §3.3), and a CR/LF that came in through a parameter or URI field
/// (`x@y.de\r\nRRULE:FREQ=SECONDLY` as an attendee address) would otherwise start a property of its own.
pub fn fold(line: &str) -> String {
    let clean;
    let line = if line.bytes().any(|b| (b < 0x20 && b != b'\t') || b == 0x7f) {
        clean = line.chars().filter(|c| !c.is_ascii_control() || *c == '\t').collect::<String>();
        clean.as_str()
    } else {
        line
    };
    let bytes = line.as_bytes();
    if bytes.len() <= 75 {
        return line.to_string();
    }
    let mut out = String::with_capacity(line.len() + line.len() / 70 * 3);
    let mut start = 0;
    let mut first = true;
    while start < bytes.len() {
        let limit = if first { 75 } else { 74 };
        let mut end = (start + limit).min(bytes.len());
        while end < bytes.len() && !line.is_char_boundary(end) {
            end -= 1;
        }
        if !first {
            out.push_str("\r\n ");
        }
        out.push_str(&line[start..end]);
        start = end;
        first = false;
    }
    out
}

/// Local wall-clock time of a date/date-time in the user's zone.
/// Floating ("Local") times are taken as already being in the user's zone.
pub fn local(dt: &CalDateOrDateTime, tz: chrono_tz::Tz) -> (NaiveDateTime, bool) {
    match dt {
        CalDateOrDateTime::Date(d) => (d.0.and_hms_opt(0, 0, 0).unwrap(), true),
        CalDateOrDateTime::DateTime(d) => {
            if d.timezone().is_local() {
                // caldata models floating time as Tz::Local with a UTC offset
                (d.utc().naive_utc(), false)
            } else {
                (d.utc().with_timezone(&tz).naive_local(), false)
            }
        }
    }
}

/// Format a local wall-clock time for an iCalendar DTSTART/DTEND with TZID.
pub fn fmt_dt(dt: NaiveDateTime) -> String {
    dt.format("%Y%m%dT%H%M%S").to_string()
}

pub fn fmt_utc_now() -> String {
    crate::clock::now().format("%Y%m%dT%H%M%SZ").to_string()
}

pub fn fmt_date(d: NaiveDate) -> String {
    d.format("%Y%m%d").to_string()
}

/// An Olson zone by name; a TZID parameter value is case-insensitive (RFC 5545 §2), so `europe/berlin`
/// is Europe/Berlin too (the exact spelling first: no scan of the zone table for the usual case).
pub fn parse_tz(name: &str) -> Option<chrono_tz::Tz> {
    name.parse().ok().or_else(|| chrono_tz::TZ_VARIANTS.iter().find(|z| z.name().eq_ignore_ascii_case(name.trim())).copied())
}

/// An RRULE value in its canonical form: without a leading `RRULE:`, trimmed and upper-case — every rule
/// part name and value of RFC 5545 §3.3.10 (FREQ, BYDAY codes, WKST, UNTIL's date-time) is case-insensitive,
/// so `freq=weekly;byday=sa` is FREQ=WEEKLY;BYDAY=SA for every reader and writer here.
pub fn rrule_canon(r: &str) -> String {
    strip_scheme(r.trim(), "rrule:").trim().to_ascii_uppercase()
}

/// An RRULE as it means (for "is it the same rule?"): `rrule_canon`, its parts sorted and each BY list sorted, INTERVAL=1
/// as none, and WKST (default MO) only where it can move a date — WEEKLY with INTERVAL > 1 and more than one BYDAY, or a
/// BYWEEKNO (RFC 5545 §3.3.10), as js/editor/recurrence.js `rrCanon`. The editor sends a stored rule back in its own
/// order (`rrBuild`: FREQ, INTERVAL, BY…, WKST, COUNT/UNTIL), the store keeps caldata's (it/interop.rs
/// `a_rule_sent_back_in_the_editors_order_is_unchanged`).
pub fn rrule_meaning(r: &str) -> String {
    let r = rrule_canon(r);
    let parts: Vec<(&str, &str)> = r.split(';').filter(|p| !p.is_empty()).map(|p| p.split_once('=').unwrap_or((p, ""))).collect();
    let get = |k: &str| parts.iter().find(|(n, _)| *n == k).map(|(_, v)| *v);
    let wkst = (get("FREQ") == Some("WEEKLY") && get("INTERVAL").and_then(|i| i.parse::<u32>().ok()).unwrap_or(1) > 1 && get("BYDAY").is_some_and(|d| d.contains(','))) || get("BYWEEKNO").is_some();
    let mut out: Vec<String> = parts
        .iter()
        .filter(|(k, v)| !(*k == "WKST" || (*k == "INTERVAL" && *v == "1")))
        .map(|(k, v)| if k.starts_with("BY") { let mut l: Vec<&str> = v.split(',').collect(); l.sort_unstable(); format!("{k}={}", l.join(",")) } else { format!("{k}={v}") })
        .collect();
    if wkst {
        out.push(format!("WKST={}", get("WKST").unwrap_or("MO")));
    }
    out.sort();
    out.join(";")
}

/// One `;NAME=value` parameter as written: the name must be a token (RFC 5545 §3.1 iana-token/x-name — else the
/// parameter is dropped), the value loses DQUOTE and control characters (a param-value cannot carry them) and is
/// quoted when it holds `:`, `;` or `,` — unquoted, a DAV client's `X-Q="a:b;c"` read back as `a:b;c` ended the
/// parameter list at its colon on the next save and corrupted the property value. The list-valued CAL-ADDRESS
/// parameters (MEMBER, DELEGATED-FROM/-TO; `split_line` joins their quoted values with commas) quote each value.
pub fn param(name: &str, value: &str) -> String {
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return String::new();
    }
    let v: String = value.chars().filter(|c| *c != '"' && !c.is_control()).collect();
    let q = |v: &str| if v.contains([':', ';', ',']) { format!("\"{v}\"") } else { v.to_string() };
    let v = if matches!(name.to_ascii_uppercase().as_str(), "MEMBER" | "DELEGATED-FROM" | "DELEGATED-TO") { v.split(',').map(q).collect::<Vec<_>>().join(",") } else { q(&v) };
    format!(";{name}={v}")
}

/// The longest DURATION read or written: ±400 years. caldata's `parse_duration` unwraps its integer parse and
/// `TimeDelta::minutes/weeks` panics past ±1.5e14 minutes (caldata 0.17.3 src/types/duration.rs:46-60): one stored
/// `TRIGGER:-PT99999999999999999999M` made every view of its calendar drop the connection.
pub const MAX_DURATION_SECS: i64 = 400 * 366 * 86_400;

/// RFC 5545 §3.3.6 DURATION — the grammar caldata's `parse_duration` accepts (`[+-]P` then `nW`, or `nD` and/or
/// `T` with `nH`, `nM`, `nS` in that order; a bare `P`/`PT` is zero), but bounded: ASCII digits only, at most nine
/// per component, the total within `MAX_DURATION_SECS`. Anything else is `None` and the caller skips the value.
pub fn parse_duration(s: &str) -> Option<chrono::Duration> {
    parse_duration_parts(s).map(|(days, secs)| chrono::Duration::seconds(days * 86_400 + secs))
}

/// `parse_duration` split as RFC 5545 §3.3.6 counts it: (days, seconds), both carrying the sign. Days (`nW`, `nD`)
/// are nominal — the same wall-clock time n days on, 23 or 25 h across a DST change — the `T` part is exact.
pub fn parse_duration_parts(s: &str) -> Option<(i64, i64)> {
    fn num(r: &str) -> Option<(i64, &str)> {
        let n = r.bytes().take_while(u8::is_ascii_digit).count();
        if n == 0 || n > 9 {
            return None;
        }
        Some((r[..n].parse().ok()?, &r[n..]))
    }
    let (neg, s) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let mut r = s.strip_prefix('P')?;
    let (mut days, mut secs) = (0i64, 0i64);
    if let Some((n, rest)) = num(r) {
        if let Some(rest) = rest.strip_prefix('W') {
            if !rest.is_empty() {
                return None;
            }
            days = n * 7;
            r = rest;
        } else {
            r = rest.strip_prefix('D')?;
            days = n;
        }
    }
    if !r.is_empty() {
        let mut t = r.strip_prefix('T')?;
        for (unit, mul) in [('H', 3_600), ('M', 60), ('S', 1)] {
            if let Some((n, rest)) = num(t)
                && let Some(rest) = rest.strip_prefix(unit)
            {
                secs += n * mul;
                t = rest;
            }
        }
        if !t.is_empty() {
            return None;
        }
    }
    let sign = if neg { -1 } else { 1 };
    (days * 86_400 + secs <= MAX_DURATION_SECS).then_some((sign * days, sign * secs))
}

/// The years a date PractiCal writes or a view asks for may have: four digits, as an iCalendar DATE carries
/// them (RFC 5545 §3.3.4) — and far enough inside chrono's ±262 143 that every ± day/week/month a view or a
/// default end adds stays representable (`NaiveDate + TimeDelta` panics on overflow).
pub const YEARS: std::ops::RangeInclusive<i32> = 1..=9999;

pub fn year_ok(d: NaiveDate) -> bool {
    use chrono::Datelike;
    YEARS.contains(&d.year())
}

/// A date an editor may write: within `YEARS` with its next day too (an all-day end is exclusive).
pub fn write_date_ok(d: NaiveDate) -> bool {
    year_ok(d) && d.succ_opt().is_some_and(year_ok)
}

/// A CAL-ADDRESS / e-mail URI without its `mailto:` scheme, whatever its case (RFC 3986 §3.1).
pub fn strip_mailto(v: &str) -> &str {
    strip_scheme(v, "mailto:")
}

/// `v` without a leading `scheme` (given lower-case, with its colon), compared case-insensitively.
pub fn strip_scheme<'a>(v: &'a str, scheme: &str) -> &'a str {
    match v.get(..scheme.len()) {
        Some(h) if h.eq_ignore_ascii_case(scheme) => &v[scheme.len()..],
        _ => v,
    }
}

/// VTIMEZONE block for an Olson id, from the vtimezones-rs table RustiCal itself uses.
pub fn vtimezone(tzid: &str) -> Option<String> {
    let raw = vtimezones_rs::VTIMEZONES.get(tzid).copied()?;
    // the table entries are full VCALENDAR documents; take the VTIMEZONE block only
    let start = raw.find("BEGIN:VTIMEZONE")?;
    let end = raw.find("END:VTIMEZONE")? + "END:VTIMEZONE".len();
    Some(raw[start..end].replace("\r\n", "\n").replace('\n', "\r\n"))
}

/// Wall-clock in `tz` → UTC (first mapping on DST gaps/overlaps).
pub fn to_utc(dt: NaiveDateTime, tz: chrono_tz::Tz) -> chrono::DateTime<chrono::Utc> {
    tz.from_local_datetime(&dt).earliest().unwrap_or_else(|| tz.from_utc_datetime(&dt)).with_timezone(&chrono::Utc)
}

/// Wall-clock in `tz` → UTC as RFC 5545 §3.3.5 reads a local time: a time the DST change repeats is its first
/// occurrence, a time it skips takes the UTC offset before the gap (02:30 on Berlin's spring day = 03:30 CEST).
/// `to_utc` reads a skipped time as UTC instead (pinned in ical/pinned.rs); reminders use this one.
pub fn wall_to_utc(dt: NaiveDateTime, tz: chrono_tz::Tz) -> Option<chrono::DateTime<chrono::Utc>> {
    use chrono::Offset;
    if let Some(t) = tz.from_local_datetime(&dt).earliest() {
        return Some(t.with_timezone(&chrono::Utc));
    }
    // no zone changes its offset twice within a day: the offset a day before is the one before the gap
    let before = tz.offset_from_utc_datetime(&dt.checked_sub_signed(chrono::Duration::days(1))?).fix();
    Some(chrono::Utc.from_utc_datetime(&dt.checked_sub_signed(chrono::Duration::seconds(before.local_minus_utc() as i64))?))
}

#[cfg(test)]
mod pinned;

#[cfg(test)]
mod tests;

/// Parameters whose values are enumerations (RFC 5545 §3.2, RFC 7986 §6): case-insensitive like the names,
/// so `split_line` hands them out upper-case (`VALUE=date` is VALUE=DATE, `PARTSTAT=accepted` ACCEPTED).
const ENUM_PARAMS: &[&str] = &["CUTYPE", "DISPLAY", "ENCODING", "FBTYPE", "FEATURE", "PARTSTAT", "RANGE", "RELATED", "RELTYPE", "ROLE", "RSVP", "VALUE"];

/// Splits one unfolded content line into (NAME, [(PARAM, value)…], value); quoted parameter
/// values may contain `;`/`:`/`,`. Parameter names are upper-cased, values kept — except those of
/// the enumerated parameters (`ENUM_PARAMS`), upper-cased as well.
pub fn split_line(line: &str) -> (String, Vec<(String, String)>, String) {
    let mut head_end = line.len();
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ':' if !quoted => {
                head_end = i;
                break;
            }
            _ => {}
        }
    }
    let (head, value) = (&line[..head_end], line.get(head_end + 1..).unwrap_or(""));
    let mut parts = vec![];
    let mut cur = String::new();
    quoted = false;
    for c in head.chars() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => parts.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    parts.push(cur);
    let name = parts[0].rsplit('.').next().unwrap_or("").to_ascii_uppercase();
    let params = parts[1..].iter().filter_map(|p| p.split_once('=').map(|(k, v)| {
        let k = k.to_ascii_uppercase();
        let v = if ENUM_PARAMS.contains(&k.as_str()) { v.to_ascii_uppercase() } else { v.to_string() };
        (k, v)
    })).collect();
    (name, params, value.to_string())
}

/// Whether an event carries a recurrence set: any RRULE, RDATE, EXRULE or EXDATE (caldata 0.18's
/// `has_rruleset`; 0.19 builds a set only for an RRULE or RDATE).
pub fn has_rules(ev: &caldata::IcalEvent) -> bool {
    !ev.rrule.is_empty() || !ev.rdate.is_empty() || !ev.exrule.is_empty() || !ev.exdate.is_empty()
}

/// A series' occurrences in `[start, end]` as caldata 0.18.0's `IcalEvent::expand_recurrence` built them, on
/// caldata 0.19's types. PractiCal's views, shift and tests rest on that behaviour, which 0.19 changed: 0.19 widens
/// the window by a day on both sides, appends every override that matched no occurrence (also those far outside
/// the window), copies the master's VALARMs into each occurrence, gives an occurrence DURATION instead of DTEND and
/// drops THISANDFUTURE. Here, as in 0.18: the window is exact; an override replaces the occurrence of its
/// RECURRENCE-ID and stands nowhere else, a THISANDFUTURE one becomes the template of the occurrences after it;
/// an occurrence has DTEND = RECURRENCE-ID + the template's duration (a date-time, also for a whole-day series),
/// DURATION, no VALARM and no rule properties; RECURRENCE-ID and DTSTART in UTC (or floating, or a DATE); at most
/// 2 048 occurrences. Without a recurrence set: the master and every override (0.18 and 0.19 alike). A set of RDATEs
/// alone starts with DTSTART.
pub fn expand_recurrence(main: &caldata::IcalEvent, start: Option<chrono::DateTime<chrono::Utc>>, end: Option<chrono::DateTime<chrono::Utc>>, overrides: &[caldata::IcalEvent]) -> Vec<caldata::IcalEvent> {
    use caldata::property::{IcalDTENDProperty, IcalDTSTARTProperty, IcalDURATIONProperty, IcalRECURIDProperty, RecurIdRange};
    use caldata::types::{CalDate, CalDateTime, Value};
    let mut overrides: Vec<&caldata::IcalEvent> = overrides.iter().filter(|o| o.recurid.is_some()).collect();
    overrides.sort_by(|a, b| a.recurid.as_ref().map(|r| &r.0).cmp(&b.recurid.as_ref().map(|r| &r.0)));
    let Some(mut set) = main.rruleset.clone() else {
        return std::iter::once(main).chain(overrides).map(|e| e.clone().to_utc_or_local()).collect();
    };
    // DTSTART is always the set's first instance (RFC 5545 §3.8.5.2); caldata's set yields it only through an RRULE
    // (rrule/iter/rruleset_iter.rs: rules from DTSTART, RDATEs as listed), so a set of RDATEs alone lacked it
    if main.rrule.is_empty() {
        let first = main.dtstart.0.clone().as_datetime_floor();
        if !set.get_rdate().contains(&first) {
            set = set.rdate(first);
        }
    }
    if let Some(start) = start {
        set = set.after(start.with_timezone(&Tz::UTC));
    }
    if let Some(end) = end {
        set = set.before(end.with_timezone(&Tz::UTC));
    }
    let whole_day = main.dtstart.0.is_date();
    let mut template = main;
    let mut out = vec![];
    'occurrence: for at in set.all(2048).dates {
        let rid = if whole_day { CalDateOrDateTime::Date(CalDate(at.date_naive())) } else { CalDateOrDateTime::DateTime(CalDateTime::from(at)).utc_or_local() };
        for o in &overrides {
            let Some(IcalRECURIDProperty(orid, _, range)) = o.recurid.as_ref() else { continue };
            if orid != &rid {
                continue;
            }
            out.push((*o).clone().to_utc_or_local());
            if range == &RecurIdRange::ThisAndFuture {
                template = o;
            }
            continue 'occurrence;
        }
        let duration = template.get_effective_duration();
        out.push(caldata::IcalEvent {
            uid: template.uid.clone(),
            dtstamp: template.dtstamp.clone(),
            dtstart: IcalDTSTARTProperty(rid.clone(), Default::default()),
            rdate: vec![],
            rrule: vec![],
            exdate: vec![],
            exrule: vec![],
            duration: duration.map(|d| IcalDURATIONProperty(d, Default::default())),
            dtend: duration.map(|d| IcalDTENDProperty(CalDateOrDateTime::DateTime(CalDateTime::from(rid.clone().as_datetime_floor() + d)), Default::default())),
            recurid: Some(IcalRECURIDProperty(rid, Default::default(), RecurIdRange::This)),
            summary: template.summary.clone(),
            other_properties: template.other_properties.clone(),
            alarms: vec![],
            rruleset: None,
        });
    }
    out
}
