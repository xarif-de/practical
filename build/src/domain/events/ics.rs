//! Raw access to the stored object — whatever the editor does not model survives a save: component split,
//! VTIMEZONE blocks, unfolding, and building the VEVENT/VCALENDAR text.

use super::*;

/// The master VEVENT's lines outside its VALARMs (unfolded, in order) and its VALARM blocks.
#[derive(Debug, Default)]
pub struct RawMaster {
    pub props: Vec<String>,
    pub alarms: Vec<Vec<String>>,
}

/// Properties `build_vevent` writes itself; every other master line is carried over verbatim.
const MANAGED: &[&str] = &["UID", "DTSTAMP", "SEQUENCE", "LAST-MODIFIED", "SUMMARY", "DTSTART", "DTEND", "DURATION", "LOCATION", "DESCRIPTION", "CATEGORIES", "RRULE", "EXDATE", "RDATE", "ORGANIZER", "ATTENDEE", "STATUS", "TRANSP", "CLASS", "PRIORITY", "URL", "COLOR", "GEO", "ATTACH", "CONFERENCE", "RELATED-TO"];

/// A line `build_vevent` rewrites; binary ATTACHs are the exception and stay verbatim.
pub(super) fn is_managed(line: &str) -> bool {
    let name = prop_name(line);
    if name == "ATTACH" {
        let (_, params, _) = ical::split_line(line);
        return !is_binary_attach(&params);
    }
    MANAGED.contains(&name.as_str())
}

/// A SUMMARY or LOCATION line of the text `value` (trimmed). The stored line as it is while its text is unchanged — its
/// parameters (Outlook's LANGUAGE, Exchange's ALTREP, X-…) stay; a changed text keeps the stored parameters but ALTREP
/// (RFC 5545 §3.2.1: an alternate representation of the old text, a link to the old room); LANGUAGE stays, the user
/// writes in the language they wrote in. Tests `it::interop::summary_and_location_keep_their_parameters`.
pub(crate) fn text_line(name: &str, value: &str, stored: Option<&[String]>) -> String {
    let value = value.trim();
    let Some(old) = stored.and_then(|p| p.iter().find(|l| prop_name(l) == name)) else { return format!("{name}:{}", ical::escape(value)) };
    let (_, params, v) = ical::split_line(old);
    if ical::unescape(&v).trim() == value {
        return old.clone();
    }
    let kept: String = params.iter().filter(|(k, _)| k != "ALTREP").map(|(k, v)| ical::param(k, v)).collect();
    format!("{name}{kept}:{}", ical::escape(value))
}

/// The CATEGORIES line of `categories`; the stored lines as they are while they name the same categories in the same
/// order (Thunderbird and Apple may write several CATEGORIES lines, one per group; `ical::list` reads them as one list).
pub(crate) fn category_lines(categories: &[String], stored: Option<&[String]>) -> Vec<String> {
    let cats: Vec<&str> = categories.iter().map(|c| c.trim()).filter(|c| !c.is_empty()).collect();
    let old: Vec<&String> = stored.unwrap_or_default().iter().filter(|l| prop_name(l) == "CATEGORIES").collect();
    if !old.is_empty() && old.iter().flat_map(|l| ical::split_list(&ical::split_line(l).2)).eq(cats.iter().map(|c| c.to_string())) {
        return old.into_iter().cloned().collect();
    }
    if cats.is_empty() {
        return vec![];
    }
    vec![format!("CATEGORIES:{}", cats.iter().map(|c| ical::escape(c)).collect::<Vec<_>>().join(","))]
}

pub(super) const ALARM_MANAGED: &[&str] = &["ACTION", "TRIGGER", "DESCRIPTION", "SUMMARY", "DURATION", "REPEAT", "PROXIMITY", "ACKNOWLEDGED"];

pub fn prop_name(line: &str) -> String {
    line.split([';', ':']).next().unwrap_or("").to_ascii_uppercase()
}

/// Splits a stored object into its master VEVENT and the RECURRENCE-ID override blocks
/// (verbatim, folded again) — those come from other clients and are never rewritten here.
pub fn split_ics(ics: &str) -> (RawMaster, Vec<String>) {
    split_component(ics, "VEVENT")
}

/// The VTIMEZONE blocks of a stored object, verbatim — a carried-over property may still
/// reference one by TZID, and a dangling TZID is an invalid object.
pub fn vtimezone_blocks(ics: &str) -> Vec<String> {
    let mut out = vec![];
    let mut block: Vec<String> = vec![];
    let mut depth = 0;
    for line in unfold(&ics.replace("\r\n", "\n")) {
        if line.starts_with("BEGIN:VTIMEZONE") {
            depth = 1;
            block = vec![line];
            continue;
        }
        if depth == 0 {
            continue;
        }
        if line.starts_with("BEGIN:") {
            depth += 1;
        } else if line.starts_with("END:") {
            depth -= 1;
        }
        block.push(line);
        if depth == 0 {
            out.push(block.iter().map(|l| ical::fold(l)).collect::<Vec<_>>().join("\r\n"));
        }
    }
    out
}

/// Same for any calendar component — `VTODO` uses it to keep whatever the task editor does not model.
pub fn split_component(ics: &str, comp: &str) -> (RawMaster, Vec<String>) {
    let begin = format!("BEGIN:{comp}");
    let end = format!("END:{comp}");
    let unfolded = unfold(&ics.replace("\r\n", "\n"));
    let mut master = RawMaster::default();
    let mut overrides = vec![];
    let mut block: Vec<String> = vec![];
    let mut depth = 0;
    for line in &unfolded {
        if line.starts_with(&begin) && depth == 0 {
            depth = 1;
            block.clear();
            continue;
        }
        if depth == 0 {
            continue;
        }
        if line.starts_with("BEGIN:") {
            depth += 1;
        } else if line.starts_with("END:") {
            depth -= 1;
            if depth == 0 {
                if block.iter().any(|l| l.starts_with("RECURRENCE-ID")) {
                    let folded: Vec<String> = std::iter::once(begin.clone()).chain(block.iter().cloned()).chain(std::iter::once(end.clone())).map(|l| ical::fold(&l)).collect();
                    overrides.push(folded.join("\r\n"));
                } else if master.props.is_empty() && master.alarms.is_empty() {
                    let mut alarm: Option<Vec<String>> = None;
                    for l in &block {
                        if l.starts_with("BEGIN:VALARM") {
                            alarm = Some(vec![]);
                        } else if l.starts_with("END:VALARM") {
                            master.alarms.push(alarm.take().unwrap_or_default());
                        } else if let Some(a) = alarm.as_mut() {
                            a.push(l.clone());
                        } else {
                            master.props.push(l.clone());
                        }
                    }
                }
                continue;
            }
        }
        block.push(line.clone());
    }
    (master, overrides)
}

/// How a stored DTSTART writes its date-times (RFC 5545 §3.3.5). The editor's times are in the writer's zone; an
/// update writes them in the stored form again (`write`), so a series kept in another zone or in UTC keeps its wall
/// clock and with it the days its RRULE's BYDAY names (it/api_events.rs `a_save_keeps_the_stored_zone`). A new event, a
/// stored DATE and a TZID no zone matches take the writer's zone (TZID); a proprietary one caldata maps (Outlook's
/// `W. Europe Standard Time`, `ical::tzid_zone`) is written under its Olson name. Tasks write DTSTART/DUE the same way
/// (tasks/write.rs `stamp_line`, it/api_more.rs `a_task_save_keeps_its_stored_zone`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TimeForm {
    Zone(chrono_tz::Tz),
    Utc,
    Floating,
}

impl TimeForm {
    /// The form of the DTSTART among `props` (a stored master or override); none or a DATE: `Zone(tz)`.
    pub(crate) fn of(props: &[String], tz: chrono_tz::Tz) -> TimeForm {
        props.iter().find(|l| prop_name(l) == "DTSTART").and_then(|l| TimeForm::of_line(l, tz)).unwrap_or(TimeForm::Zone(tz))
    }

    /// The form of one date-time line (DTSTART, DUE, …); None for a DATE or a value that is no date-time.
    pub(crate) fn of_line(l: &str, tz: chrono_tz::Tz) -> Option<TimeForm> {
        match When::parse(head_value(l).1)? {
            When::Utc(_) => Some(TimeForm::Utc),
            When::Local(_) if !ical::split_line(l).1.iter().any(|(k, _)| k == "TZID") => Some(TimeForm::Floating),
            When::Local(_) => Some(TimeForm::Zone(tzid_of(l).unwrap_or(tz))),
            When::Date(_) => None,
        }
    }

    /// `t`, a wall clock in `tz` (the writer's zone), as the tail of a property in this form: `;TZID=…:value`,
    /// `:valueZ`, or `:value` (floating: views read it as the viewer's wall clock, `ical::local`, so it stays as given).
    pub(crate) fn write(self, t: NaiveDateTime, tz: chrono_tz::Tz) -> String {
        match self {
            TimeForm::Zone(z) if z == tz => format!(";TZID={}:{}", z.name(), ical::fmt_dt(t)),
            TimeForm::Zone(z) => format!(";TZID={}:{}", z.name(), ical::fmt_dt(ical::to_utc(t, tz).with_timezone(&z).naive_local())),
            TimeForm::Utc => format!(":{}Z", ical::fmt_dt(ical::to_utc(t, tz).naive_utc())),
            TimeForm::Floating => format!(":{}", ical::fmt_dt(t)),
        }
    }
}

/// The VTIMEZONE blocks an object of the master `lines` and the verbatim blocks `extra` (overrides) needs: one per TZID
/// they name — the Olson one (`ical::vtimezone`) where there is one, else the stored object's own block for it. caldata
/// refuses a TZID without its VTIMEZONE (caldata 0.19.1 types/datetime.rs `InvalidTZID`, without the rfc7809 option),
/// and an override may name another zone than the master.
pub(crate) fn vtimezones_for(lines: &[String], extra: &[String], stored: Option<&str>) -> Option<String> {
    let mut ids: Vec<String> = vec![];
    let unfolded: Vec<String> = extra.iter().flat_map(|b| unfold(&b.replace("\r\n", "\n"))).collect();
    // parameter names are case-insensitive (RFC 5545 §3.2: `;tzid=` from another client), as `split_line`'s keys
    for l in lines.iter().chain(&unfolded).filter(|l| l.as_bytes().windows(5).any(|w| w.eq_ignore_ascii_case(b"TZID="))) {
        for (k, v) in ical::split_line(l).1 {
            if k == "TZID" && !ids.contains(&v) {
                ids.push(v);
            }
        }
    }
    let have = stored.map(vtimezone_blocks).unwrap_or_default();
    let own = |id: &str| have.iter().find(|b| unfold(&b.replace("\r\n", "\n")).iter().any(|l| prop_name(l) == "TZID" && head_value(l).1.trim() == id)).cloned();
    let blocks: Vec<String> = ids.iter().filter_map(|id| ical::vtimezone(id).or_else(|| own(id))).collect();
    (!blocks.is_empty()).then(|| blocks.join("\r\n"))
}

/// Builds the VEVENT lines (without BEGIN/END) for the master event. With `raw` (an update)
/// every stored line the editor does not model is carried over verbatim — properties like
/// ATTENDEE, STATUS, ATTACH, COLOR, EXDATE, X-… and the unmodelled parts of each VALARM.
pub(super) fn build_vevent(uid: &str, sequence: i64, input: &EventInput, tz: chrono_tz::Tz, raw: Option<&RawMaster>) -> AppResult<Vec<String>> {
    if input.summary.trim().is_empty() {
        return Err(AppError::bad("err-summary-required"));
    }
    if input.end < input.start {
        return Err(AppError::bad("err-end-before-start"));
    }
    if !ical::write_date_ok(input.start.date()) || !ical::write_date_ok(input.end.date()) {
        return Err(AppError::bad("err-date-range"));
    }
    validate_common(&input.summary, &input.location, &input.description, &input.categories, &input.alarms, &input.links, &input.related)?;
    if input.attendees.len() > MAX_LIST || input.exdates.len() > MAX_LIST || input.rdates.len() > MAX_LIST {
        return Err(AppError::bad("err-too-long"));
    }
    // the times in the stored form (`TimeForm`); a new event in the writer's zone
    let form = TimeForm::of(raw.map(|r| r.props.as_slice()).unwrap_or_default(), tz);
    let mut l = vec![
        format!("UID:{uid}"),
        format!("DTSTAMP:{}", ical::fmt_utc_now()),
        format!("SEQUENCE:{sequence}"),
        text_line("SUMMARY", &input.summary, raw.map(|r| r.props.as_slice())),
    ];
    if input.all_day {
        let s = input.start.date();
        let mut e = input.end.date();
        if e <= s {
            e = s.succ_opt().unwrap_or(s);
        }
        l.push(format!("DTSTART;VALUE=DATE:{}", ical::fmt_date(s)));
        l.push(format!("DTEND;VALUE=DATE:{}", ical::fmt_date(e)));
    } else {
        l.push(format!("DTSTART{}", form.write(input.start, tz)));
        // end == start: no DTEND, a zero-length event (RFC 5545 §3.6.1); the editor fills a new event's empty end itself
        if input.end > input.start {
            l.push(format!("DTEND{}", form.write(input.end, tz)));
        }
    }
    if !input.location.trim().is_empty() {
        l.push(text_line("LOCATION", &input.location, raw.map(|r| r.props.as_slice())));
    }
    // the note: plain DESCRIPTION, with its formatted copies (richtext); `keep_rich`: untouched, they stay as stored
    let (note, keep_rich) = crate::domain::richtext::save(raw.map(|r| r.props.as_slice()), uid, &input.description, input.description_html.as_deref());
    l.extend(note);
    l.extend(category_lines(&input.categories, raw.map(|r| r.props.as_slice())));
    // a series of RDATEs alone has no RRULE (RFC 5545 §3.8.5.2); EXDATEs only where there is a set beyond DTSTART
    let rrule = input.rrule.as_deref().filter(|r| !r.trim().is_empty());
    if let Some(r) = rrule {
        l.push(format!("RRULE:{}", validate_rrule(&normalize_until(r, input.all_day, tz, form))?));
    }
    let rdates = date_lines("RDATE", &input.rdates, input.all_day, tz, form);
    if rrule.is_some() || !rdates.is_empty() {
        l.extend(date_lines("EXDATE", &snap_exdates(&input.exdates, input.start, rrule, &input.rdates, input.all_day, tz, form), input.all_day, tz, form));
    }
    l.extend(rdates);
    if let Some(o) = &input.organizer
        && let Some(line) = person_line("ORGANIZER", o)
    {
        l.push(line);
    }
    l.extend(input.attendees.iter().filter_map(|a| person_line("ATTENDEE", a)));
    if let Some(v) = one_of(&input.status, &["CONFIRMED", "TENTATIVE", "CANCELLED"]) {
        l.push(format!("STATUS:{v}"));
    }
    if let Some(v) = one_of(&input.transp, &["OPAQUE", "TRANSPARENT"]) {
        l.push(format!("TRANSP:{v}"));
    }
    if let Some(v) = class_value(&input.class) {
        l.push(format!("CLASS:{v}"));
    }
    if let Some(p) = input.priority.filter(|p| (0..=9).contains(p)) {
        l.push(format!("PRIORITY:{p}"));
    }
    let color = input.color.trim();
    if valid_color(color) {
        l.push(format!("COLOR:{color}"));
    }
    if let Some((lat, lon)) = input.geo.filter(|(a, b)| (-90.0..=90.0).contains(a) && (-180.0..=180.0).contains(b)) {
        l.push(format!("GEO:{lat:.6};{lon:.6}"));
    }
    l.extend(link_lines(&input.links));
    l.extend(embedded_lines(&input.links)?);
    l.extend(related_lines(&input.related));
    l.push(format!("LAST-MODIFIED:{}", ical::fmt_utc_now()));
    if let Some(r) = raw {
        // binary ATTACHs are kept only when the client sent them back with `keep` (else: removed)
        let keep: HashSet<usize> = input.links.iter().filter(|x| x.embedded && x.keep && x.data.is_none()).filter_map(|x| x.bin_index).collect();
        let mut bin = 0usize;
        for x in r.props.iter().filter(|x| !is_managed(x)) {
            let name = prop_name(x);
            // a written note wrote its copies anew (or none: then the stored ones are stale)
            if !keep_rich && crate::domain::richtext::COPIES.contains(&name.as_str()) {
                continue;
            }
            if name == "ATTACH" && is_binary_attach(&ical::split_line(x).1) {
                let i = bin;
                bin += 1;
                if !keep.contains(&i) {
                    continue;
                }
            }
            l.push(x.clone());
        }
        // what the editor left as it was stays as written, in the stored order (`ical::stabilize`)
        l = ical::stabilize(l, &r.props, ical::canon_line, prop_name);
    }
    l.extend(valarm_lines(&input.alarms, input.summary.trim(), raw, tz));
    Ok(l)
}


/// Unfolded content lines, each in its canonical case: property names — and the component name of a
/// BEGIN/END line — are case-insensitive (RFC 5545 §2, RFC 6350 §3.3) and come out upper-case, so every
/// `starts_with("BEGIN:VEVENT")` / `prop_name(l) == …` downstream holds for `begin:vevent` too. Values
/// and parameters stay as written.
pub fn unfold(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for l in raw.split('\n') {
        let l = l.trim_end_matches('\r');
        if (l.starts_with(' ') || l.starts_with('\t')) && !out.is_empty() {
            out.last_mut().unwrap().push_str(&l[1..]);
        } else {
            out.push(l.to_string());
        }
    }
    for l in &mut out {
        canon_name(l);
    }
    out
}

/// Upper-cases the name of one unfolded content line (and the value of BEGIN/END) in place.
fn canon_name(l: &mut String) {
    if l.starts_with([' ', '\t']) {
        return;
    }
    let end = l.find([';', ':']).unwrap_or(l.len());
    if l[..end].bytes().any(|b| b.is_ascii_lowercase()) {
        let up = l[..end].to_ascii_uppercase();
        l.replace_range(..end, &up);
    }
    if (l.starts_with("BEGIN:") || l.starts_with("END:")) && l.bytes().any(|b| b.is_ascii_lowercase()) {
        l.make_ascii_uppercase();
    }
}
