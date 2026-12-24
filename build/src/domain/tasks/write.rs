//! Writing: `TaskInput` → VTODO lines (`build_vtodo`, unmodelled lines carried over), create / update /
//! complete / delete through the store.

use super::*;

#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct TaskInput {
    pub principal: String,
    pub cal_id: String,
    pub summary: String,
    #[serde(default)]
    pub description: String,
    /// The formatted note ('' = none; None = the note untouched: its stored lines stay, richtext::save)
    #[serde(default)]
    pub description_html: Option<String>,
    #[serde(default)]
    pub location: String,
    #[serde(default, deserialize_with = "date_or_datetime")]
    pub start: Option<NaiveDateTime>,
    #[serde(default)]
    pub start_all_day: bool,
    #[serde(default, deserialize_with = "date_or_datetime")]
    pub due: Option<NaiveDateTime>,
    /// A due date without a time — the common case, and what every older client wrote
    #[serde(default = "yes")]
    pub due_all_day: bool,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub percent: Option<i64>,
    #[serde(default, deserialize_with = "date_or_datetime")]
    pub completed_at: Option<NaiveDateTime>,
    #[serde(default)]
    pub priority: Option<i64>,
    #[serde(default)]
    pub class: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub geo: Option<(f64, f64)>,
    #[serde(default)]
    pub alarms: Vec<Alarm>,
    #[serde(default)]
    pub links: Vec<Link>,
    #[serde(default)]
    pub related: Vec<Related>,
    /// the writer has confirmed that it will see the task only shortened or not at all afterwards (a share)
    #[serde(default)]
    pub confirm_visibility: bool,
    /// the writer has confirmed that its reminders are not kept (a share: `events::confirm_alarms`)
    #[serde(default)]
    pub confirm_alarms: bool,
}
fn yes() -> bool {
    true
}

/// `2026-09-25` or `2026-09-25T17:30` — the date form is what a plain date input sends and what
/// every task without a due *time* carries; accepting both keeps one field for both shapes.
fn date_or_datetime<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<NaiveDateTime>, D::Error> {
    let Some(s): Option<String> = serde::Deserialize::deserialize(d)? else { return Ok(None) };
    let s = s.trim();
    if s.is_empty() {
        return Ok(None);
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S") {
        return Ok(Some(dt));
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M") {
        return Ok(Some(dt));
    }
    NaiveDate::parse_from_str(s, "%Y-%m-%d").map(|d| Some(d.and_hms_opt(0, 0, 0).unwrap())).map_err(serde::de::Error::custom)
}

/// The three progress fields are independent properties in RFC 5545 — nothing in the format ties
/// them together, so the invariant is ours to hold (the editor mirrors it client-side):
/// COMPLETED ⇔ percent 100 ⇔ a completion stamp, and progress above 0 means "in process".
pub fn normalize(i: &mut TaskInput, now: NaiveDateTime) {
    if !STATUSES.contains(&i.status.as_str()) {
        i.status = String::new();
    }
    if i.status == "COMPLETED" {
        i.percent = Some(100);
        i.completed_at.get_or_insert(now);
    } else {
        i.completed_at = None;
        if i.percent == Some(100) {
            i.percent = Some(0);
        }
        if i.percent.is_some_and(|p| p > 0) && (i.status == "NEEDS-ACTION" || i.status.is_empty()) {
            i.status = "IN-PROCESS".into();
        }
        i.percent = i.percent.filter(|p| *p > 0);
    }
    i.percent = i.percent.map(|p| p.clamp(0, 100));
    if i.due.is_none() {
        i.due_all_day = true;
    }
}

/// Properties `build_vtodo` writes itself; every other stored line is carried over verbatim,
/// so a save from this UI never drops what another client wrote (RRULE, ATTENDEE, X-*, …).
/// Mirrors `events::MANAGED`.
pub(super) const MANAGED: &[&str] = &[
    "UID",
    "DTSTAMP",
    "SEQUENCE",
    "LAST-MODIFIED",
    "SUMMARY",
    "DESCRIPTION",
    "LOCATION",
    "DTSTART",
    "DUE",
    "DURATION",
    "STATUS",
    "COMPLETED",
    "PERCENT-COMPLETE",
    "PRIORITY",
    "CLASS",
    "CATEGORIES",
    "COLOR",
    "GEO",
    "URL",
    "CONFERENCE",
    "RELATED-TO",
];

/// A line `build_vtodo` rewrites; binary ATTACHs are the exception and stay verbatim.
pub(super) fn is_managed(line: &str) -> bool {
    let name = events::prop_name(line);
    if name == "ATTACH" {
        return !events::is_binary_attach(&ical::split_line(line).1);
    }
    MANAGED.contains(&name.as_str())
}

/// `dt`: a wall clock in `tz` (the writer's zone, as `stamp_of` reads it), written in `form` (`events::TimeForm`).
pub(super) fn stamp_line(name: &str, dt: NaiveDateTime, all_day: bool, tz: chrono_tz::Tz, form: events::TimeForm) -> String {
    if all_day { format!("{name};VALUE=DATE:{}", ical::fmt_date(dt.date())) } else { format!("{name}{}", form.write(dt, tz)) }
}

/// The forms DTSTART and DUE are written in: each its stored one (a zone, UTC or floating: the wall clock and with it
/// the days a carried-over RRULE's BYDAY names stay, `events::TimeForm`); one not stored as a date-time takes the
/// other's, and a new task, or one with neither, the writer's zone.
fn stamp_forms(raw: Option<&events::RawMaster>, tz: chrono_tz::Tz) -> (events::TimeForm, events::TimeForm) {
    let form = |name: &str| raw.and_then(|r| r.props.iter().find(|l| events::prop_name(l) == name)).and_then(|l| events::TimeForm::of_line(l, tz));
    let (s, d) = (form("DTSTART"), form("DUE"));
    let fallback = events::TimeForm::Zone(tz);
    (s.or(d).unwrap_or(fallback), d.or(s).unwrap_or(fallback))
}

pub(super) fn build_vtodo(uid: &str, sequence: i64, i: &TaskInput, tz: chrono_tz::Tz, raw: Option<&events::RawMaster>) -> AppResult<Vec<String>> {
    if i.summary.trim().is_empty() {
        return Err(AppError::bad("err-summary-required"));
    }
    if let (Some(s), Some(d)) = (i.start, i.due)
        && d < s
    {
        return Err(AppError::bad("err-due-before-start"));
    }
    if [i.start, i.due, i.completed_at].iter().flatten().any(|d| !ical::write_date_ok(d.date())) {
        return Err(AppError::bad("err-date-range"));
    }
    events::validate_common(&i.summary, &i.location, &i.description, &i.categories, &i.alarms, &i.links, &i.related)?;
    let mut l = vec![
        format!("UID:{uid}"),
        format!("DTSTAMP:{}", ical::fmt_utc_now()),
        format!("SEQUENCE:{sequence}"),
        events::text_line("SUMMARY", &i.summary, raw.map(|r| r.props.as_slice())),
    ];
    let (start_form, due_form) = stamp_forms(raw, tz);
    if let Some(s) = i.start {
        l.push(stamp_line("DTSTART", s, i.start_all_day, tz, start_form));
    }
    // a stored end as DTSTART + DURATION (`due_of`) stays so while start and end are as read; a changed one is written
    // as DUE alone (RFC 5545 §3.6.2: never both)
    let kept_duration = raw.and_then(|r| {
        let p = &r.props;
        let dur = p.iter().find(|x| events::prop_name(x) == "DURATION")?;
        let (start, start_all_day) = stamp_of(p, "DTSTART", tz);
        let unchanged = p.iter().all(|x| events::prop_name(x) != "DUE") && due_of(p, tz) == (i.due, i.due_all_day) && i.due.is_some() && (start, start_all_day) == (i.start, i.start_all_day);
        unchanged.then(|| dur.clone())
    });
    match (kept_duration, i.due) {
        (Some(dur), _) => l.push(dur),
        (None, Some(d)) => l.push(stamp_line("DUE", d, i.due_all_day, tz, due_form)),
        (None, None) => {}
    }
    // the note: plain DESCRIPTION, with its formatted copies (richtext); `keep_rich`: untouched, they stay as stored
    let (note, keep_rich) = crate::domain::richtext::save(raw.map(|r| r.props.as_slice()), uid, &i.description, i.description_html.as_deref());
    l.extend(note);
    if !i.location.trim().is_empty() {
        l.push(events::text_line("LOCATION", &i.location, raw.map(|r| r.props.as_slice())));
    }
    l.extend(events::category_lines(&i.categories, raw.map(|r| r.props.as_slice())));
    if let Some(v) = events::one_of(&i.status, STATUSES) {
        l.push(format!("STATUS:{v}"));
    }
    if let Some(p) = i.percent {
        l.push(format!("PERCENT-COMPLETE:{p}"));
    }
    if let Some(c) = i.completed_at {
        l.push(format!("COMPLETED:{}", ical::to_utc(c, tz).format("%Y%m%dT%H%M%SZ")));
    }
    if let Some(v) = events::class_value(&i.class) {
        l.push(format!("CLASS:{v}"));
    }
    if let Some(p) = i.priority.filter(|p| (1..=9).contains(p)) {
        l.push(format!("PRIORITY:{p}"));
    } else if let Some(zero) = raw.and_then(|r| r.props.iter().find(|x| events::prop_name(x) == "PRIORITY" && ical::split_line(x).2.trim() == "0")) {
        l.push(zero.clone()); // "undefined" (RFC 5545 §3.8.1.9) as Apple Reminders writes it: the editor's none, kept as stored
    }
    let color = i.color.trim();
    if events::valid_color(color) {
        l.push(format!("COLOR:{color}"));
    }
    if let Some((lat, lon)) = i.geo.filter(|(a, b)| (-90.0..=90.0).contains(a) && (-180.0..=180.0).contains(b)) {
        l.push(format!("GEO:{lat:.6};{lon:.6}"));
    }
    l.extend(events::link_lines(&i.links));
    l.extend(events::embedded_lines(&i.links)?);
    l.extend(events::related_lines(&i.related));
    l.push(format!("LAST-MODIFIED:{}", ical::fmt_utc_now()));
    if let Some(r) = raw {
        // binary ATTACHs are kept only when the client sent them back with `keep` (else: removed)
        let keep: std::collections::HashSet<usize> = i.links.iter().filter(|x| x.embedded && x.keep && x.data.is_none()).filter_map(|x| x.bin_index).collect();
        let mut bin = 0usize;
        for x in r.props.iter().filter(|x| !is_managed(x)) {
            // a written note wrote its copies anew (or none: then the stored ones are stale)
            if !keep_rich && crate::domain::richtext::COPIES.contains(&events::prop_name(x).as_str()) {
                continue;
            }
            if events::prop_name(x) == "ATTACH" {
                let n = bin;
                bin += 1;
                if !keep.contains(&n) {
                    continue;
                }
            }
            l.push(x.clone());
        }
        // what the editor left as it was stays as written, in the stored order (`ical::stabilize`)
        l = ical::stabilize(l, &r.props, ical::canon_line, events::prop_name);
    }
    l.extend(events::valarm_lines(&i.alarms, i.summary.trim(), raw, tz));
    Ok(l)
}

pub async fn create_task(state: &AppState, user: &Principal, mut i: TaskInput, tz: chrono_tz::Tz) -> AppResult<String> {
    let cal = collections::ensure_calendar(state, user, &i.principal, &i.cal_id, Need::Read).await?;
    collections::ensure_writable(state, &cal).await?;
    events::confirm_alarms(&cal, !i.alarms.is_empty(), i.confirm_alarms)?;
    normalize(&mut i, crate::clock::now().with_timezone(&tz).naive_local());
    let uid = uuid::Uuid::new_v4().to_string();
    let lines = build_vtodo(&uid, 0, &i, tz, None)?;
    let obj = CalendarObject::import(&ical::assemble(events::vtimezones_for(&lines, &[], None), "VTODO", lines, &[]), None)?;
    events::confirm_visibility(&cal, &obj, i.confirm_visibility)?;
    state.collections().put_object(&cal, &uid, obj, false, None).await?;
    Ok(uid)
}

/// The stored task rewritten from the input, its fields made consistent first ([`normalize`]).
fn rewritten(existing: &CalendarObject, i: &mut TaskInput, tz: chrono_tz::Tz) -> AppResult<CalendarObject> {
    let CalendarInnerData::Todo(t, _) = existing.get_inner().get_inner() else {
        return Err(AppError::NotFound);
    };
    normalize(i, crate::clock::now().with_timezone(&tz).naive_local());
    let uid = t.get_uid().to_string();
    let stored = existing.get_ics();
    let sequence = ical::prop(t, "SEQUENCE").and_then(|p| p.value.parse::<i64>().ok()).unwrap_or(0) + 1;
    let (raw, extra) = events::split_component(&stored, "VTODO");
    let lines = build_vtodo(&uid, sequence, i, tz, Some(&raw))?;
    // one VTIMEZONE per TZID the lines and the carried-over components name (`events::vtimezones_for`)
    Ok(CalendarObject::import(&ical::assemble(events::vtimezones_for(&lines, &extra, Some(&stored)), "VTODO", lines, &extra), None)?)
}

/// Rewrites the task from the input. Everything this editor does not model — recurrence,
/// attendees, foreign X-properties — is carried over from the stored object.
pub async fn update_task(state: &AppState, user: &Principal, object_id: &str, mut i: TaskInput, expected_etag: Option<&str>, tz: chrono_tz::Tz) -> AppResult<()> {
    let cal = collections::ensure_calendar(state, user, &i.principal, &i.cal_id, Need::Read).await?;
    collections::ensure_writable(state, &cal).await?;
    let existing = state.collections().object(&cal, object_id).await?;
    cal.ensure_seen_whole(&existing)?;
    if let Some(e) = expected_etag
        && !e.is_empty()
        && e != existing.get_etag()
    {
        return Err(AppError::conflict("err-changed-task"));
    }
    events::confirm_alarms(&cal, !i.alarms.is_empty(), i.confirm_alarms)?;
    let obj = rewritten(&existing, &mut i, tz)?;
    events::confirm_visibility(&cal, &obj, i.confirm_visibility)?;
    state.collections().put_object(&cal, object_id, obj, true, Some(&existing.get_etag())).await?;
    Ok(())
}

/// The task as a save input: what the editor would send for it unchanged (the note untouched: its stored copies stay).
fn input_of(d: TaskDetail) -> TaskInput {
    TaskInput {
        principal: d.principal,
        cal_id: d.cal_id,
        summary: d.summary,
        description: d.description,
        description_html: None,
        location: d.location,
        start: d.start,
        start_all_day: d.start_all_day,
        due: d.due,
        due_all_day: d.due_all_day,
        status: d.status,
        percent: d.percent,
        completed_at: d.completed_at,
        priority: d.priority,
        class: d.class,
        categories: d.categories,
        color: d.color,
        geo: d.geo,
        alarms: d.alarms,
        links: d.links,
        confirm_visibility: false,
        confirm_alarms: false,
        related: d.related,
    }
}

/// One task of a change to many (`bulk::edit`), as `events::patch_event`: `change` alters it, `target` moves it into that
/// calendar. The key it has afterwards; None: it already was as asked, nothing written.
#[allow(clippy::too_many_arguments)]
pub async fn patch_task(state: &AppState, user: &Principal, (p, c, object_id): (&str, &str, &str), etag: &str, target: Option<(&str, &str)>, confirmed: events::Confirmed, tz: chrono_tz::Tz, change: impl FnOnce(&TaskDetail, &mut TaskInput) -> AppResult<bool>) -> AppResult<Option<(String, String, String)>> {
    let cal = collections::ensure_calendar(state, user, p, c, Need::Read).await?;
    collections::ensure_writable(state, &cal).await?;
    let existing = state.collections().object(&cal, object_id).await?;
    cal.ensure_seen_whole(&existing)?;
    if existing.get_etag() != etag {
        return Err(AppError::conflict("err-changed-task"));
    }
    let d = get_task(state, user, p, c, object_id, tz).await?;
    let mut i = TaskInput { confirm_visibility: confirmed.confirm_visibility, confirm_alarms: confirmed.confirm_alarms, ..input_of(d.clone()) };
    let edited = change(&d, &mut i)?;
    let to = match target {
        Some((tp, tc)) => Some(collections::ensure_calendar(state, user, tp, tc, Need::Read).await?).filter(|t| (t.owner(), t.id()) != (cal.owner(), cal.id())),
        None => None,
    };
    if let Some(t) = &to {
        collections::ensure_writable(state, t).await?;
    }
    if !edited && to.is_none() {
        return Ok(None);
    }
    let obj = if edited { rewritten(&existing, &mut i, tz)? } else { CalendarObject::import(&existing.get_ics(), None)? };
    let dest = to.as_ref().unwrap_or(&cal);
    events::confirm_alarms(dest, !i.alarms.is_empty(), confirmed.confirm_alarms)?;
    events::confirm_visibility(dest, &obj, confirmed.confirm_visibility)?;
    let Some(to) = to else {
        state.collections().put_object(&cal, object_id, obj, true, Some(etag)).await?;
        return Ok(Some((p.to_string(), c.to_string(), object_id.to_string())));
    };
    let id = events::transfer(state, (&cal, object_id, &existing), &to, obj, chrono::Duration::zero(), tz).await?;
    Ok(Some((to.home().to_string(), to.name().to_string(), id)))
}

/// Ticking a task off (or on again) without touching anything else.
pub async fn set_completed(state: &AppState, user: &Principal, principal: &str, cal_id: &str, object_id: &str, done: bool, tz: chrono_tz::Tz) -> AppResult<()> {
    let d = get_task(state, user, principal, cal_id, object_id, tz).await?;
    let etag = d.etag.clone();
    let i = TaskInput {
        status: if done { "COMPLETED".into() } else { "NEEDS-ACTION".into() },
        percent: if done { Some(100) } else { Some(0) },
        completed_at: if done { d.completed_at } else { None },
        ..input_of(d)
    };
    update_task(state, user, object_id, i, Some(&etag), tz).await
}
