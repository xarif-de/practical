//! One change to many entries of a kind: the "all results" dialog's selection ("Bearbeiten", `/api/bulk/*`).
//!
//! [`read`] merges the chosen entries into one form: per field the value they share, or none where they differ
//! ([`Form::fields`]), and every category with how many carry it. [`edit`] writes only the fields the user changed into
//! each entry, through the same functions as the editors (`events::patch_event`, `tasks::patch_task`,
//! `contacts::save_contact`), so what the form does not name stays as stored. Categories are added and taken away, never
//! replaced as a list. An entry that already is as asked is not written.
//!
//! - Fields are strings, "" = not set. A field two entries write differently but mean alike (priority 1 and 2: both "high")
//!   counts as shared ([`prio`]).
//! - A series is one entry: the change is for all of it (USER 2026-12-24). A new date moves it like drag and drop.
//! - Entries are independent: one refused (changed meanwhile, end before start) is named with its reason, the others
//!   are written. A write that needs a confirmation ([`events::Confirmed`]) is named apart ([`Done::ask`]) with its
//!   question, so the client can ask once per question and send those again.
//! - "allday": "1" makes an event last whole days (its days stay, its times go), "0" gives it times ("from" is needed then).
//! - A category added brings the locks of its rule along ([`locked`]), as the event editor does: they win over what the
//!   form sets, among several the entry's first category; not in a calendar someone shares ([`Form::shared`]), where the
//!   owner's entries stay theirs. A rule's templates, reminders, links and recurrence are not applied, its colour is
//!   inherited anyway.
//! - The caller holds the history guard: all entries are one change, undone in one step.

use crate::domain::categories::key as cat_key;
use crate::domain::contacts::{self, Address, Contact, ContactInput, Typed};
use crate::domain::events::{self, Alarm, EventDetail, EventInput};
use crate::domain::history_text::Store;
use crate::domain::tasks::{self, TaskDetail, TaskInput};
use crate::domain::{catrules, collections, prefs};
use crate::error::{AppError, AppResult};
use crate::state::AppState;
use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime};
use rustical_store::auth::Principal;
use std::collections::{BTreeMap, HashSet};

/// As many entries as one selection may hold (the dialog lists at most this many per kind).
pub const MAX: usize = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Event,
    Task,
    Contact,
}

impl Kind {
    pub fn store(self) -> Store {
        if self == Kind::Contact { Store::Ab } else { Store::Cal }
    }
    /// what [`edit`] accepts in `set`
    fn fields(self) -> &'static [&'static str] {
        match self {
            Kind::Event => &["title", "date", "allday", "from", "to", "source", "color", "location", "alarm", "status", "transp", "priority", "class", "note"],
            Kind::Task => &["title", "date", "source", "color", "location", "alarm", "status", "priority", "class", "note"],
            Kind::Contact => &["source", "org", "department", "job", "street", "code", "city", "web", "note"],
        }
    }
}

/// An entry as the form read it: its key ("home/collection/object") in that version.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Item {
    pub key: String,
    pub etag: String,
}

#[derive(Debug, serde::Serialize)]
pub struct CatCount {
    pub name: String,
    pub count: usize,
}

/// The chosen entries as one form.
#[derive(Debug, Default, serde::Serialize)]
pub struct Form {
    /// the entries that can be changed
    pub items: Vec<Item>,
    /// chosen, but read-only or gone
    pub skipped: usize,
    /// how many of them are series
    pub series: usize,
    /// field → the value all share; null: they differ
    pub fields: BTreeMap<&'static str, Option<String>>,
    pub categories: Vec<CatCount>,
    /// category (`categories::key`) → what its rule locks: field → value ([`locked`])
    pub locks: BTreeMap<String, BTreeMap<&'static str, String>>,
    /// how many of `items` lie in a calendar someone shares: no lock holds there
    pub shared: usize,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct Patch {
    /// field → new value ("" = take it away)
    #[serde(default)]
    pub set: BTreeMap<String, String>,
    #[serde(default)]
    pub add: Vec<String>,
    #[serde(default)]
    pub remove: Vec<String>,
    #[serde(flatten)]
    pub confirm: events::Confirmed,
}

/// What became of the entries.
#[derive(Default)]
pub struct Done {
    pub changed: usize,
    /// already as asked: not written
    pub same: usize,
    /// refused: the entry's title (its key where it cannot be read) and why
    pub failed: Vec<(String, AppError)>,
    /// needs a confirmation first
    pub ask: Vec<(Item, AppError)>,
    /// the keys written, before and after (a move changes them): the history's
    pub touched: Vec<(String, String, String)>,
    /// old key → new key of every entry that went to another collection
    pub moved: BTreeMap<String, String>,
}

pub fn split(key: &str) -> Option<(&str, &str, &str)> {
    let mut p = key.splitn(3, '/');
    Some((p.next()?, p.next()?, p.next().filter(|s| !s.is_empty())?))
}

/// PRIORITY as the editors' tiles show it (RFC 5545 §3.8.1.9 bands): "" | "1" | "5" | "9"
fn prio(p: Option<i64>) -> String {
    match p {
        Some(1..=4) => "1",
        Some(5) => "5",
        Some(6..=9) => "9",
        _ => "",
    }
    .into()
}

/// The reminders as one value: "" none, the minutes before the entry for a single plain one (its text empty or the
/// entry's `title`, as `events::build_valarm` writes it), else a text naming them
/// exactly ("=…": only compared, never written).
fn alarm(alarms: &[Alarm], title: &str, end: bool) -> String {
    match alarms {
        [] => String::new(),
        [a] if a.at.is_none() && a.related_end == end && a.minutes >= 0 && a.repeat == 0 && a.proximity.is_empty() && matches!(a.action.as_str(), "" | "DISPLAY") && (a.description.is_empty() || a.description.trim() == title.trim()) => a.minutes.to_string(),
        many => format!("={}", serde_json::to_string(&many.iter().map(|a| (&a.action, a.minutes, a.related_end, a.at, a.repeat, a.duration_minutes, &a.proximity, &a.attendees, &a.attach)).collect::<Vec<_>>()).unwrap_or_default()),
    }
}

fn alarms_of(v: &str, end: bool) -> AppResult<Vec<Alarm>> {
    if v.is_empty() {
        return Ok(vec![]);
    }
    let minutes = v.parse().ok().filter(|m| *m >= 0).ok_or(AppError::bad("err-alarm-range"))?;
    Ok(vec![Alarm { action: "DISPLAY".into(), minutes, related_end: end, ..Default::default() }])
}

fn date(v: &str) -> AppResult<NaiveDate> {
    NaiveDate::parse_from_str(v, "%Y-%m-%d").map_err(|_| AppError::bad("err-date-range"))
}

fn time(v: &str) -> AppResult<NaiveTime> {
    NaiveTime::parse_from_str(v, "%H:%M").map_err(|_| AppError::bad("err-date-range"))
}

type Fields = Vec<(&'static str, String)>;
type Rules = BTreeMap<String, catrules::Rule>;

/// The category rules of the kind; contacts have none.
async fn rules(state: &AppState, user: &Principal, kind: Kind) -> AppResult<Rules> {
    match kind {
        Kind::Event => catrules::all(&state.db, &user.id, "event").await,
        Kind::Task => catrules::all(&state.db, &user.id, "task").await,
        Kind::Contact => Ok(Rules::default()),
    }
}

/// What the rules of `cats` lock of the form's fields, the first category first (js/editor/categories.js `effective`).
fn locked(rules: &Rules, cats: &[String], kind: Kind) -> BTreeMap<&'static str, String> {
    let mut out = BTreeMap::new();
    for r in cats.iter().filter_map(|c| catrules::find(rules, c)).map(|(_, r)| r) {
        let text = |s: &Option<catrules::Setting<String>>| s.as_ref().filter(|s| s.mode == "lock").map(|s| s.value.trim().to_string());
        let set = [
            ("title", text(&r.title).filter(|t| !t.is_empty())),
            ("allday", r.when.all_day.as_ref().filter(|s| s.mode == "lock").map(|s| if s.value { "1" } else { "0" }.to_string())),
            ("location", (r.where_.mode == "lock" && !r.where_.v.location.trim().is_empty()).then(|| r.where_.v.location.trim().to_string())),
            ("status", text(&r.status.status)),
            ("transp", text(&r.status.transp)),
            ("class", text(&r.status.class)),
            ("priority", r.status.priority.as_ref().filter(|s| s.mode == "lock").map(|s| prio(Some(s.value)))),
        ];
        for (f, v) in set {
            if let Some(v) = v.filter(|_| kind.fields().contains(&f)) {
                out.entry(f).or_insert(v);
            }
        }
    }
    out
}

/// The coordinates of the first rule of `cats` that locks the place.
fn locked_geo(rules: &Rules, cats: &[String]) -> Option<(f64, f64)> {
    cats.iter().filter_map(|c| catrules::find(rules, c)).find(|(_, r)| r.where_.mode == "lock" && !r.where_.v.location.trim().is_empty()).and_then(|(_, r)| r.where_.v.geo)
}

/// What the added categories' locks make of the asked values, for an entry that carries `now` before.
fn with_locks(rules: &Rules, kind: Kind, now: &[String], p: &Patch, asked: &BTreeMap<&str, &str>) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = asked.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let after = categories(now, p).unwrap_or_else(|| now.to_vec());
    let all = locked(rules, &after, kind);
    for (f, v) in locked(rules, &p.add, kind) {
        out.insert(f.into(), all.get(f).cloned().unwrap_or(v));
    }
    if out.get("allday").is_some_and(|v| v == "1") {
        out.retain(|k, _| k != "from" && k != "to");
    }
    out
}

/// The calendars someone shares with the user ("home/calendar"): no lock holds there.
async fn shares(state: &AppState, user: &Principal) -> AppResult<HashSet<String>> {
    Ok(collections::calendars_for(state, user, false).await?.into_iter().filter(|c| c.view.is_copy()).map(|c| format!("{}/{}", c.principal, c.id)).collect())
}

fn event_fields(d: &EventDetail) -> Fields {
    let t = |x: NaiveDateTime| if d.all_day { String::new() } else { x.format("%H:%M").to_string() };
    vec![
        ("title", d.summary.clone()),
        ("date", d.start.format("%Y-%m-%d").to_string()),
        ("allday", if d.all_day { "1" } else { "0" }.into()),
        ("from", t(d.start)),
        ("to", t(d.end)),
        ("source", format!("{}/{}", d.principal, d.cal_id)),
        ("color", d.color.trim().to_lowercase()),
        ("location", d.location.clone()),
        ("alarm", alarm(&d.alarms, &d.summary, false)),
        ("status", d.status.clone()),
        ("transp", d.transp.clone()),
        ("priority", prio(d.priority)),
        ("class", d.class.clone()),
        ("note", d.description.clone()),
    ]
}

fn task_fields(d: &TaskDetail) -> Fields {
    vec![
        ("title", d.summary.clone()),
        ("date", d.due.map(|x| x.format("%Y-%m-%d").to_string()).unwrap_or_default()),
        ("source", format!("{}/{}", d.principal, d.cal_id)),
        ("color", d.color.trim().to_lowercase()),
        ("location", d.location.clone()),
        ("alarm", alarm(&d.alarms, &d.summary, d.due.is_some())),
        // shown as open (the editor's tile), written only when chosen
        ("status", if d.status.is_empty() { "NEEDS-ACTION".into() } else { d.status.clone() }),
        ("priority", prio(d.priority)),
        ("class", d.class.clone()),
        ("note", d.description.clone()),
    ]
}

/// Of several addresses or web sites the first is the one shown and written.
fn contact_fields(c: &Contact) -> Fields {
    let a = c.addresses.first().cloned().unwrap_or_default();
    vec![
        ("source", format!("{}/{}", c.principal, c.ab_id)),
        ("org", c.org.clone()),
        ("department", c.department.clone()),
        ("job", c.title.clone()),
        ("street", a.street),
        ("code", a.code),
        ("city", a.city),
        ("web", c.urls.first().map(|u| u.value.clone()).unwrap_or_default()),
        ("note", c.note.clone()),
    ]
}

/// The entries as one form (module doc); the kind's fields are all there, also for an empty choice.
pub async fn read(state: &AppState, user: &Principal, kind: Kind, keys: &[String], tz: chrono_tz::Tz) -> AppResult<Form> {
    let mut form = Form::default();
    let mut seen = HashSet::new();
    let mut names: BTreeMap<String, CatCount> = BTreeMap::new();
    let abs = if kind == Kind::Contact { collections::addressbooks_for(state, user, false).await? } else { vec![] };
    let rules = rules(state, user, kind).await?;
    form.locks = rules.keys().map(|c| (cat_key(c), locked(&rules, std::slice::from_ref(c), kind))).filter(|(_, l)| !l.is_empty()).collect();
    let shares = if form.locks.is_empty() { HashSet::new() } else { shares(state, user).await? };
    for k in keys.iter().filter(|k| seen.insert(k.as_str())) {
        let Some((p, c, id)) = split(k) else { form.skipped += 1; continue };
        let got = match kind {
            Kind::Event => events::get_event(state, user, p, c, id, tz, None, None, false).await.map(|d| (event_fields(&d), d.rrule.is_some() || !d.rdates.is_empty(), d.read_only, d.categories, d.etag)),
            Kind::Task => tasks::get_task(state, user, p, c, id, tz).await.map(|d| (task_fields(&d), d.has_rrule, d.read_only, d.categories, d.etag)),
            Kind::Contact => contacts::get_contact(state, user, p, c, id).await.map(|d| {
                let ro = abs.iter().any(|a| a.principal == p && a.id == c && a.read_only);
                (contact_fields(&d), false, ro, d.categories, d.etag)
            }),
        };
        let (fields, series, read_only, cats, etag) = match got {
            Ok(x) => x,
            Err(AppError::NotFound | AppError::Forbidden | AppError::Store(rustical_store::Error::NotFound)) => { form.skipped += 1; continue }
            Err(e) => return Err(e),
        };
        if read_only {
            form.skipped += 1;
            continue;
        }
        let first = form.items.is_empty();
        for (f, v) in fields {
            if first {
                form.fields.insert(f, Some(v));
            } else if form.fields.get(f).is_some_and(|x| x.as_ref().is_some_and(|x| *x != v)) {
                form.fields.insert(f, None);
            }
        }
        let mut own = HashSet::new();
        for c in cats.iter().map(|c| c.trim()).filter(|c| !c.is_empty()) {
            if own.insert(cat_key(c)) {
                names.entry(cat_key(c)).or_insert(CatCount { name: c.to_string(), count: 0 }).count += 1;
            }
        }
        form.series += usize::from(series);
        form.shared += usize::from(shares.contains(&format!("{p}/{c}")));
        form.items.push(Item { key: k.clone(), etag });
    }
    form.categories = names.into_values().collect();
    form.categories.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(form)
}

/// The categories after the patch; None: as before.
fn categories(now: &[String], p: &Patch) -> Option<Vec<String>> {
    let gone: HashSet<String> = p.remove.iter().map(|c| cat_key(c)).collect();
    let mut v: Vec<String> = now.iter().filter(|c| !gone.contains(&cat_key(c))).cloned().collect();
    for c in p.add.iter().map(|c| c.trim()) {
        if !v.iter().any(|x| cat_key(x) == cat_key(c)) {
            v.push(c.to_string());
        }
    }
    (v != now).then_some(v)
}

fn color(v: &str) -> AppResult<String> {
    let v = v.trim().to_lowercase();
    if v.is_empty() || prefs::is_hex_color(&v) { Ok(v) } else { Err(AppError::bad("err-color-or-empty")) }
}

fn number(v: &str) -> Option<i64> {
    v.parse().ok()
}

fn change_event(d: &EventDetail, i: &mut EventInput, p: &Patch, set: &BTreeMap<&str, &str>, tz: chrono_tz::Tz) -> AppResult<bool> {
    for (k, v) in set {
        match *k {
            "title" => i.summary = v.to_string(),
            "color" => i.color = color(v)?,
            // coordinates belong to the old place
            "location" => (i.location, i.geo) = (v.to_string(), None),
            "alarm" => i.alarms = alarms_of(v, false)?,
            "status" => i.status = v.to_string(),
            "transp" => i.transp = v.to_string(),
            "priority" => i.priority = number(v),
            "class" => i.class = v.to_string(),
            "note" => i.description = v.to_string(),
            _ => {}
        }
    }
    let (from, to) = (set.get("from").map(|v| time(v)).transpose()?, set.get("to").map(|v| time(v)).transpose()?);
    let all_day = set.get("allday").copied();
    if all_day == Some("0") && from.is_none() {
        return Err(AppError::bad("err-bulk-allday"));
    }
    if all_day == Some("1") || from.is_some() || to.is_some() {
        // a day-long event becomes one with a time only with a beginning; its last day is the one before DTEND
        let (start, end) = if all_day == Some("1") {
            // the days it touches; one that ends at midnight ended the day before
            let last = if d.end.time() == NaiveTime::MIN && d.end.date() > d.start.date() { d.end.date() - Duration::days(1) } else { d.end.date() };
            (d.start.date().and_time(NaiveTime::MIN), (last + Duration::days(1)).and_time(NaiveTime::MIN))
        } else if d.all_day {
            let from = from.ok_or(AppError::bad("err-bulk-allday"))?;
            let last = if d.end.date() > d.start.date() { d.end.date() - Duration::days(1) } else { d.start.date() };
            let start = d.start.date().and_time(from);
            (start, to.map_or(last.and_time(from) + Duration::hours(1), |t| last.and_time(t)))
        } else {
            let start = from.map_or(d.start, |t| d.start.date().and_time(t));
            let end = match to {
                // the beginning alone moves the event, its length stays
                None => start + (d.end - d.start),
                // days long: its last day stays
                Some(t) if d.end - d.start >= Duration::days(1) => d.end.date().and_time(t),
                // else on the day it begins, over midnight where both times say so or it went over midnight before
                Some(t) => {
                    let same = start.date().and_time(t);
                    if same < start && (from.is_some() || d.end.date() > d.start.date()) { same + Duration::days(1) } else { same }
                }
            };
            (start, end)
        };
        // the end alone changes nothing about a series' days
        if start != d.start || d.all_day || all_day == Some("1") {
            // the exceptions name occurrences by their start: they follow it, as the editor sends them
            let follow = |v: &String| if d.all_day || all_day == Some("1") || v.get(11..16) == Some(d.start.format("%H:%M").to_string().as_str()) { format!("{}T{}", v.get(..10).unwrap_or(v), start.format("%H:%M:%S")) } else { v.clone() };
            i.exdates = d.exdates.iter().map(follow).collect();
            i.rdates = d.rdates.iter().map(follow).collect();
            // a series of another zone whose days would come out wrong: the editor, one at a time
            if !events::rrule_keeps_days(d, start, all_day == Some("1"), tz) {
                return Err(AppError::bad("err-bulk-series-zone"));
            }
            // UNTIL as its day (`normalize_until`: that day's end): a later time would cut the last occurrence off
            if let Some((r, u)) = d.rrule.as_ref().zip(events::rrule_last_day(d, tz)) {
                i.rrule = Some(r.split(';').map(|x| if x.starts_with("UNTIL=") { format!("UNTIL={}", u.format("%Y%m%d")) } else { x.to_string() }).collect::<Vec<_>>().join(";"));
            }
        }
        (i.start, i.end, i.all_day) = (start, end, all_day == Some("1"));
    }
    let cats = categories(&d.categories, p);
    let edited = cats.is_some() || set.keys().any(|k| !matches!(*k, "date" | "source"));
    if let Some(c) = cats {
        i.categories = c;
    }
    Ok(edited)
}

fn change_task(d: &TaskDetail, i: &mut TaskInput, p: &Patch, set: &BTreeMap<&str, &str>) -> AppResult<bool> {
    for (k, v) in set {
        match *k {
            "title" => i.summary = v.to_string(),
            "date" if v.is_empty() => (i.due, i.due_all_day) = (None, true),
            // a due time stays; a task without a due date gets a whole day
            "date" => (i.due, i.due_all_day) = (Some(date(v)?.and_time(d.due.map(|x| x.time()).unwrap_or_default())), d.due.is_none() || d.due_all_day),
            "color" => i.color = color(v)?,
            "location" => (i.location, i.geo) = (v.to_string(), None),
            // open is 0 %: `tasks::normalize` reads progress above that as "in process"
            "status" => (i.status, i.percent) = (v.to_string(), if *v == "NEEDS-ACTION" { Some(0) } else { i.percent }),
            "priority" => i.priority = number(v),
            "class" => i.class = v.to_string(),
            "note" => i.description = v.to_string(),
            _ => {}
        }
    }
    if let Some(v) = set.get("alarm") {
        if !v.is_empty() && i.due.is_none() && i.start.is_none() {
            return Err(AppError::bad("err-bulk-alarm-date"));
        }
        i.alarms = alarms_of(v, i.due.is_some())?;
    }
    let cats = categories(&d.categories, p);
    let edited = cats.is_some() || set.keys().any(|k| *k != "source");
    if let Some(c) = cats {
        i.categories = c;
    }
    Ok(edited)
}

fn contact_input(c: Contact) -> ContactInput {
    ContactInput {
        principal: c.principal, ab_id: c.ab_id, given: c.given, family: c.family, full_name: c.full_name, nickname: c.nickname, prefix: c.prefix, additional: c.additional, suffix: c.suffix,
        org: c.org, department: c.department, title: c.title, emails: c.emails, phones: c.phones, addresses: c.addresses, urls: c.urls, impp: c.impp, related: c.related, dates: c.dates,
        birthday: c.birthday, anniversary: c.anniversary, categories: c.categories, note: c.note,
    }
}

async fn change_contact(state: &AppState, user: &Principal, at: (&str, &str, &str), etag: &str, p: &Patch, asked: &BTreeMap<&str, &str>) -> AppResult<Option<(String, String, String)>> {
    let c = contacts::get_contact(state, user, at.0, at.1, at.2).await?;
    if c.etag != etag {
        return Err(AppError::conflict("err-changed-contact"));
    }
    let set = differing(&contact_fields(&c), asked);
    let cats = categories(&c.categories, p);
    if set.is_empty() && cats.is_none() {
        return Ok(None);
    }
    let mut i = contact_input(c);
    for (k, v) in &set {
        let v = v.to_string();
        match *k {
            "source" => {
                let (h, a) = v.split_once('/').ok_or(AppError::NotFound)?;
                (i.principal, i.ab_id) = (h.to_string(), a.to_string());
            }
            "org" => i.org = v,
            "department" => i.department = v,
            "job" => i.title = v,
            "note" => i.note = v,
            "web" => match i.urls.first_mut() {
                Some(u) => u.value = v,
                None => i.urls.push(Typed { value: v, ..Default::default() }),
            },
            "street" | "code" | "city" => {
                if i.addresses.is_empty() {
                    i.addresses.push(Address { kind: "home".into(), ..Default::default() });
                }
                let a = &mut i.addresses[0];
                *(match *k { "street" => &mut a.street, "code" => &mut a.code, _ => &mut a.city }) = v;
            }
            _ => {}
        }
    }
    if let Some(c) = cats {
        i.categories = c;
    }
    contacts::save_contact(state, user, at, i, etag).await.map(Some)
}

/// The asked values the entry does not have yet.
fn differing<'a>(now: &Fields, asked: &BTreeMap<&'a str, &'a str>) -> BTreeMap<&'a str, &'a str> {
    asked.iter().filter(|(k, v)| !now.iter().any(|(f, x)| f == *k && x == *v)).map(|(k, v)| (*k, *v)).collect()
}

fn refs(m: &BTreeMap<String, String>) -> BTreeMap<&str, &str> {
    m.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

/// Writes the patch into every entry (module doc).
pub async fn edit(state: &AppState, user: &Principal, kind: Kind, items: &[Item], p: &Patch, tz: chrono_tz::Tz) -> AppResult<Done> {
    let asked: BTreeMap<&str, &str> = p.set.iter().map(|(k, v)| (k.as_str(), v.trim())).collect();
    if asked.keys().any(|k| !kind.fields().contains(k)) || p.add.iter().any(|c| !crate::domain::categories::valid_name(c)) {
        return Err(AppError::bad("err-bulk-field"));
    }
    // whole days have no times
    if asked.get("allday").is_some_and(|v| !matches!(*v, "0" | "1") || (*v == "1" && (asked.contains_key("from") || asked.contains_key("to")))) {
        return Err(AppError::bad("err-bulk-field"));
    }
    let rules = if p.add.is_empty() { Rules::default() } else { rules(state, user, kind).await? };
    let shares = if locked(&rules, &p.add, kind).is_empty() { HashSet::new() } else { shares(state, user).await? };
    let none = Rules::default();
    let mut done = Done::default();
    for it in items {
        let Some(at) = split(&it.key) else { continue };
        // where it lies in the end decides
        let home = asked.get("source").map_or_else(|| format!("{}/{}", at.0, at.1), |s| s.to_string());
        let rules = if shares.contains(&home) { &none } else { &rules };
        let r = match kind {
            Kind::Event => edit_event(state, user, at, &it.etag, p, &asked, rules, tz).await,
            Kind::Task => edit_task(state, user, at, &it.etag, p, &asked, rules, tz).await,
            Kind::Contact => change_contact(state, user, at, &it.etag, p, &asked).await,
        };
        match r {
            Ok(None) => done.same += 1,
            Ok(Some(to)) => {
                done.changed += 1;
                done.touched.push((at.0.into(), at.1.into(), at.2.into()));
                let key = format!("{}/{}/{}", to.0, to.1, to.2);
                if key != it.key {
                    done.moved.insert(it.key.clone(), key);
                }
                done.touched.push(to);
            }
            Err(e @ (AppError::ConfirmVisibility(_) | AppError::ConfirmAlarms | AppError::ConfirmSeries(_))) => done.ask.push((it.clone(), e)),
            Err(e) => done.failed.push((title(state, user, kind, at, tz).await, e)),
        }
    }
    Ok(done)
}

#[allow(clippy::too_many_arguments)]
async fn edit_event(state: &AppState, user: &Principal, at: (&str, &str, &str), etag: &str, p: &Patch, asked: &BTreeMap<&str, &str>, rules: &Rules, tz: chrono_tz::Tz) -> AppResult<Option<(String, String, String)>> {
    let day = asked.get("date").map(|v| date(v)).transpose()?;
    let to = asked.get("source").map(|v| v.split_once('/').ok_or(AppError::NotFound)).transpose()?;
    events::patch_event(state, user, at, etag, day, to, p.confirm, tz, |d, i| {
        let asked = with_locks(rules, Kind::Event, &d.categories, p, asked);
        let asked = &refs(&asked);
        let mut set = differing(&event_fields(d), asked);
        // both times are one statement: an entry that has one of them already still gets both
        if set.contains_key("from") || set.contains_key("to") {
            set.extend(asked.iter().filter(|(k, _)| matches!(**k, "from" | "to")));
        }
        let edited = change_event(d, i, p, &set, tz)?;
        if set.contains_key("location") && locked(rules, &p.add, Kind::Event).contains_key("location") {
            i.geo = locked_geo(rules, &i.categories);
        }
        Ok(edited)
    })
    .await
}

#[allow(clippy::too_many_arguments)]
async fn edit_task(state: &AppState, user: &Principal, at: (&str, &str, &str), etag: &str, p: &Patch, asked: &BTreeMap<&str, &str>, rules: &Rules, tz: chrono_tz::Tz) -> AppResult<Option<(String, String, String)>> {
    let to = asked.get("source").map(|v| v.split_once('/').ok_or(AppError::NotFound)).transpose()?;
    tasks::patch_task(state, user, at, etag, to, p.confirm, tz, |d, i| {
        let asked = with_locks(rules, Kind::Task, &d.categories, p, asked);
        let asked = &refs(&asked);
        let mut set = differing(&task_fields(d), asked);
        // a reminder counts from the due date, or from the start without one: a first (or no more) due date moves its anchor,
        // so one that reads the same is written anew
        if let (Some(day), Some(a)) = (set.get("date"), asked.get("alarm"))
            && day.is_empty() == d.due.is_some()
        {
            set.insert("alarm", a);
        }
        let edited = change_task(d, i, p, &set)?;
        if set.contains_key("location") && locked(rules, &p.add, Kind::Task).contains_key("location") {
            i.geo = locked_geo(rules, &i.categories);
        }
        Ok(edited)
    })
    .await
}

/// Deletes every entry in the version the form read (into the trash bin, as the editors do).
pub async fn delete(state: &AppState, user: &Principal, kind: Kind, items: &[Item], tz: chrono_tz::Tz) -> Done {
    let mut done = Done::default();
    for it in items {
        let Some(at) = split(&it.key) else { continue };
        match collections::delete_object(state, user, kind.store(), at.0, at.1, at.2, Some(&it.etag)).await {
            Ok(()) => {
                done.changed += 1;
                done.touched.push((at.0.into(), at.1.into(), at.2.into()));
            }
            Err(e) => done.failed.push((title(state, user, kind, at, tz).await, e)),
        }
    }
    done
}

/// What a refused entry is called in the answer.
async fn title(state: &AppState, user: &Principal, kind: Kind, (p, c, id): (&str, &str, &str), tz: chrono_tz::Tz) -> String {
    let t = match kind {
        Kind::Event => events::get_event(state, user, p, c, id, tz, None, None, false).await.map(|d| d.summary),
        Kind::Task => tasks::get_task(state, user, p, c, id, tz).await.map(|d| d.summary),
        Kind::Contact => contacts::get_contact(state, user, p, c, id).await.map(|d| d.full_name),
    };
    t.ok().filter(|t| !t.is_empty()).unwrap_or_else(|| id.to_string())
}
