//! Import/export — export serialises RustiCal's objects with caldata's
//! generator, import parses with caldata and stores via the store crate
//! (`put_objects`), so nothing but RustiCal's own code touches the data.
//!
//! - [`complete_ics`] adds what caldata needs and many files lack: PRODID, VERSION, UID, DTSTAMP.
//! - Limits: [`IMPORT_MAX_BYTES`] (8 MiB), [`IMPORT_MAX_OBJECTS`] (10 000), [`IMPORT_MAX_OBJECT_BYTES`]; the
//!   import routes accept a 32 MiB body ([`crate::routes::settings`]); a UTF-8 BOM in front of a file is ignored.
//! - Imports into an existing collection merge by UID (a known UID is overwritten under its stored name).
//! - An object's id is its UID; a UID that cannot be one (a `/`: URL UIDs of web feeds, CMS exports) or whose id an
//!   object of another UID holds gets a digest id (`uploader::free_id`), the UID stays as it is ([`import_ids`]).
//! - An object RustiCal could not read back is skipped and counted: the answer names the number (`skipped`).
//! - A new collection is prefilled from X-WR-CALNAME, X-WR-CALDESC, X-WR-CALCOLOR, X-WR-TIMEZONE (and
//!   X-APPLE-CALENDAR-COLOR); the X-WR-* lines are dropped from the stored objects.
//! - A `.vcf` contact without UID gets one.

use crate::domain::collections;
use crate::error::{AppError, AppResult};
use crate::state::{AppState, Need};
use caldata::IcalCalendar;
use caldata::generator::Emitter;
use caldata::parser::ParserOptions;
use caldata::{IcalParser, VcardParser};
use rustical_ical::{AddressObject, CalendarObject, CalendarObjectType};
use rustical_store::auth::Principal;
use rustical_store::{Addressbook, Calendar, CalendarMetadata};

pub async fn export_calendar(state: &AppState, user: &Principal, principal: &str, cal_id: &str) -> AppResult<(String, String)> {
    let (auth, cal) = state.collections().ensure_calendar(user, principal, cal_id, Need::Read, false).await?;
    // a share exports the sharee's views
    let objects = state.collections().objects(&auth).await?;
    let ical = IcalCalendar::from_objects(PRODID.to_string(), objects.into_iter().map(|(_, o)| o.into()).collect(), vec![]);
    let name = cal.meta.displayname.clone().unwrap_or_else(|| cal_id.to_string());
    Ok((name, ical.generate_string()))
}

pub async fn export_addressbook(state: &AppState, user: &Principal, principal: &str, ab_id: &str) -> AppResult<(String, String)> {
    let (auth, ab) = state.collections().ensure_addressbook(user, principal, ab_id, Need::Read, false).await?;
    // every card as stored, those the store cannot parse too (`contacts::ab_cards`)
    let mut out = String::new();
    for (_, vcf) in crate::domain::contacts::ab_cards(state, &auth).await? {
        out.push_str(vcf.trim_end());
        out.push_str("\r\n");
    }
    Ok((ab.displayname.unwrap_or_else(|| ab_id.to_string()), out))
}

/// PRODID of what PractiCal writes, and of an imported calendar that names no producer.
pub const PRODID: &str = "-//xarif.de//PractiCal//DE";

/// How an imported .ics is parsed. `rfc7809` lets a `TZID` stand without its `VTIMEZONE` block,
/// which RFC 7809 allows for IANA zones and which real exports rely on: measured, a nextcloud
/// `multiget` hands out an event with `DTSTART;TZID=Europe/Berlin` and no `VTIMEZONE` beside it,
/// and the strict parser refuses the whole file (`TZID Europe/Berlin does not refer to a valid
/// timezone`). RustiCal's own CalDAV endpoint accepts it too
/// (`rustical/crates/caldav/src/lib.rs`, `rfc7809: true`), so an import that refused it would be
/// stricter than the server a phone writes to.
pub fn options() -> ParserOptions<caldata::property::IcalVersion> {
    ParserOptions { rfc7809: true, version: None }
}

/// The required properties a sloppy .ics leaves out (RFC 5545 §3.6, §3.8.4.7, §3.8.7.2), supplied before it is
/// parsed: PRODID and VERSION of each VCALENDAR, UID and DTSTAMP of each VEVENT/VTODO/VJOURNAL in it. Without
/// PRODID, VERSION, UID or DTSTAMP caldata 0.19 rejects the file (0.18 parsed one without PRODID, and RustiCal's
/// own reader then rejected each stored object: MissingProperty("PRODID"), hidden by skip_broken). A complete file comes back unchanged (borrowed).
pub fn complete_ics(ics: &str) -> std::borrow::Cow<'_, str> {
    let lines = crate::domain::events::unfold(&ics.replace("\r\n", "\n"));
    // open components: (name, index of its BEGIN line in `out`, properties seen directly in it)
    let mut stack: Vec<(String, usize, Vec<String>)> = vec![];
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut added = false;
    for l in lines {
        if let Some(name) = l.strip_prefix("BEGIN:") {
            stack.push((name.trim().to_string(), out.len(), vec![]));
        } else if l.starts_with("END:") {
            if let Some((name, begin, seen)) = stack.pop() {
                let parent = stack.last().map(|f| f.0.as_str());
                let need: &[(&str, String)] = &match (name.as_str(), parent) {
                    ("VCALENDAR", None) => vec![("PRODID", PRODID.to_string()), ("VERSION", "2.0".into())],
                    ("VEVENT" | "VTODO" | "VJOURNAL", Some("VCALENDAR")) => vec![("UID", uuid::Uuid::new_v4().to_string()), ("DTSTAMP", crate::domain::ical::fmt_utc_now())],
                    _ => vec![],
                };
                let missing: Vec<String> = need.iter().filter(|(p, _)| !seen.iter().any(|s| s == p)).map(|(p, v)| format!("{p}:{v}")).collect();
                added |= !missing.is_empty();
                out.splice(begin + 1..begin + 1, missing);
            }
        } else if let Some(top) = stack.last_mut() {
            top.2.push(crate::domain::events::prop_name(&l));
        }
        out.push(l);
    }
    if added { std::borrow::Cow::Owned(out.join("\r\n") + "\r\n") } else { std::borrow::Cow::Borrowed(ics) }
}

/// The objects RustiCal will read back (`CalendarObject::from_ics` of the text stored): an object it would
/// hide is left out (logged, and counted in `skipped`: the answer names the number), so an import counts what really got stored.
fn readable(objects: Vec<CalendarObject>, skipped: &mut usize) -> Vec<CalendarObject> {
    objects.into_iter().filter(|o| match CalendarObject::from_ics(o.get_ics().to_string()) {
        Ok(_) => true,
        Err(e) => {
            tracing::warn!("import: object {} skipped, RustiCal could not read it back: {e}", o.get_uid());
            *skipped += 1;
            false
        }
    }).collect()
}

/// The object id an imported object of `uid` is stored under: the id the collection holds it by (`known`: live and
/// trashed, by UID — RustiCal holds a UID once per collection, `claim_uid`), else the UID itself where it can be an id
/// (no `/`: a path segment, `extract::Path`) that no other object holds, else a digest of it (`uploader::free_id`) —
/// before, an object whose UID had a `/` was left out without a word (test
/// `it::interop::an_import_keeps_objects_whose_uid_has_a_slash`), and one whose UID was another object's id overwrote
/// it. `taken`: every id of the collection and those this import gave.
pub(crate) fn import_ids<'a>(uids: impl Iterator<Item = &'a str>, known: &std::collections::HashMap<String, String>, taken: &mut std::collections::HashSet<String>) -> Vec<String> {
    uids.map(|uid| {
        if let Some(id) = known.get(uid) {
            return id.clone();
        }
        let id = if !uid.is_empty() && !uid.contains('/') && !taken.contains(uid) { uid.to_string() } else { crate::domain::uploader::free_id(uid, taken) };
        taken.insert(id.clone());
        id
    }).collect()
}

/// Import limits (the pod has 192 MiB). A file is read in chunks of `IMPORT_CHUNK` objects and written in chunks of
/// as many, so the parse costs one chunk plus the file's object texts (25.8 MiB / 60 000 events peaked at 904 MiB
/// parsed whole). What stays proportional is the history's record of the import
/// (`history::ingest` holds every object's text twice): 35 000 objects (15 MiB) still peaked at +198 MiB RSS in a
/// release build, hence the object cap.
pub const IMPORT_MAX_BYTES: usize = 8 * 1024 * 1024;
pub const IMPORT_MAX_OBJECTS: usize = 10_000;
/// One object (an event with its overrides and embedded files): the editor's own request limit.
pub const IMPORT_MAX_OBJECT_BYTES: usize = 8 * 1024 * 1024;
pub(crate) const IMPORT_CHUNK: usize = 500;

pub(crate) fn too_large(size: usize, limit: usize) -> AppError {
    AppError::BadRequest(crate::error::Msg { key: "err-import-too-large", args: vec![("size", size.to_string()), ("limit", limit.to_string())] })
}

/// The text without a leading UTF-8 byte order mark (Windows editors write one; caldata reads it as part of
/// the first line and answers "missing header": `it::settings::a_bom_is_ignored_on_import`).
fn without_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// One VCALENDAR of a file as slices of its text: its own lines (BEGIN line, properties with their
/// continuation lines), its VTIMEZONE blocks, and every other component block grouped by UID — a master and
/// its RECURRENCE-ID overrides are one object (caldata `into_objects`) wherever they stand in the file.
#[derive(Default)]
struct CalText<'a> {
    head: Vec<&'a str>,
    zones: Vec<&'a str>,
    /// (UID, blocks) in the order of first appearance; a component without UID is a group of its own
    groups: Vec<(Option<String>, Vec<&'a str>)>,
}

/// The VCALENDARs of an .ics text, without parsing it (names compared case-insensitively, as `unfold` canonicalises them).
fn split_calendars(text: &str) -> Vec<CalText<'_>> {
    let mut out = vec![];
    let mut cur: Option<CalText> = None;
    let mut index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let (mut depth, mut comp_start, mut comp_zone, mut uid, mut in_uid) = (0usize, 0usize, false, None::<String>, false);
    let mut pos = 0;
    while pos < text.len() {
        let end = text[pos..].find('\n').map_or(text.len(), |i| pos + i + 1);
        let raw = &text[pos..end];
        let line = raw.trim_end_matches(['\r', '\n']);
        let start = pos;
        pos = end;
        let word = |w: &str| line.get(..w.len()).is_some_and(|h| h.eq_ignore_ascii_case(w));
        if line.starts_with([' ', '\t']) {
            if depth == 1 && let Some(c) = cur.as_mut() {
                c.head.push(raw);
            } else if in_uid && let Some(u) = uid.as_mut() {
                u.push_str(&line[1..]);
            }
            continue;
        }
        in_uid = false;
        match depth {
            0 if word("BEGIN:VCALENDAR") => {
                depth = 1;
                index.clear();
                cur = Some(CalText { head: vec![raw], ..Default::default() });
            }
            0 => {}
            1 if word("END:VCALENDAR") => {
                depth = 0;
                out.extend(cur.take());
            }
            1 if word("BEGIN:") => {
                depth = 2;
                (comp_start, comp_zone, uid) = (start, word("BEGIN:VTIMEZONE"), None);
            }
            1 => cur.iter_mut().for_each(|c| c.head.push(raw)),
            _ if word("BEGIN:") => depth += 1,
            _ if word("END:") => {
                depth -= 1;
                if depth == 1 && let Some(c) = cur.as_mut() {
                    let block = &text[comp_start..end];
                    if comp_zone {
                        c.zones.push(block);
                    } else if let Some(u) = uid.take().filter(|u| !u.is_empty()) {
                        match index.get(&u) {
                            Some(&i) => c.groups[i].1.push(block),
                            None => {
                                index.insert(u.clone(), c.groups.len());
                                c.groups.push((Some(u), vec![block]));
                            }
                        }
                    } else {
                        c.groups.push((None, vec![block]));
                    }
                }
            }
            2 if word("UID:") || word("UID;") => {
                uid = Some(line.split_once(':').map(|(_, v)| v.trim().to_string()).unwrap_or_default());
                in_uid = true;
            }
            _ => {}
        }
    }
    out
}

/// One parse unit: the calendar's own lines and zones around `groups`.
fn chunk_text(cal: &CalText, groups: &[(Option<String>, Vec<&str>)]) -> String {
    let mut s = String::new();
    for part in cal.head.iter().chain(&cal.zones).chain(groups.iter().flat_map(|g| &g.1)) {
        s.push_str(part);
        if !part.ends_with('\n') {
            s.push_str("\r\n");
        }
    }
    s.push_str("END:VCALENDAR\r\n");
    s
}

/// Parses one chunk into the objects RustiCal will read back. `new_calendar`: the calendar-level X-WR-* lines
/// (name, description, colour, zone — the page reads them from the file) are dropped before the objects are split,
/// as RustiCal's own IMPORT does, so they do not land in every object; `found` collects the component types.
/// A panic in caldata's parser (`DURATION:P99999999999W` unwraps an overflow, caldata 0.17.3 src/types/duration.rs:56)
/// fails the import like any unreadable file instead of dropping the connection.
fn parse_chunk(text: &str, new_calendar: bool, found: &mut Vec<CalendarObjectType>, skipped: &mut usize) -> AppResult<Vec<CalendarObject>> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| parse_chunk_inner(text, new_calendar, found, skipped))).unwrap_or_else(|_| Err(AppError::bad1("err-ics", "detail", "a value is out of range")))
}

fn parse_chunk_inner(text: &str, new_calendar: bool, found: &mut Vec<CalendarObjectType>, skipped: &mut usize) -> AppResult<Vec<CalendarObject>> {
    let bad = |e: &dyn std::fmt::Display| AppError::bad1("err-ics", "detail", e);
    let mut objects = vec![];
    for cal in IcalParser::from_slice(complete_ics(text).as_bytes()).with_options(options()) {
        let mut cal = cal.map_err(|e| bad(&e))?;
        if new_calendar {
            cal.other_properties.retain(|p| !["X-WR-CALNAME", "X-WR-CALDESC", "X-WR-CALCOLOR", "X-WR-TIMEZONE", "X-APPLE-CALENDAR-COLOR"].contains(&p.name.as_str()));
        }
        for (has, t) in [(!cal.event.is_empty(), CalendarObjectType::Event), (!cal.todo.is_empty(), CalendarObjectType::Todo), (!cal.journal.is_empty(), CalendarObjectType::Journal)] {
            if has && !found.contains(&t) {
                found.push(t);
            }
        }
        // every object, a UID with a `/` too: it is stored under an id of its own (`import_ids`); `complete_ics` gave
        // one without a UID its own
        objects.extend(cal.into_objects().map_err(|e| bad(&e))?.into_iter().map(CalendarObject::from));
    }
    Ok(readable(objects, skipped))
}

/// Every object of an .ics file as (UID, text RustiCal reads back), in file order, a later object with the same
/// UID replacing an earlier one; the component types found; the objects skipped (`readable`). The whole file is checked
/// before anything is written (a broken last object fails the import, nothing is stored); the parsed form lives one chunk long.
async fn file_objects(ics: &[u8], new_calendar: bool) -> AppResult<(Vec<(String, String)>, Vec<CalendarObjectType>, usize)> {
    if ics.len() > IMPORT_MAX_BYTES {
        return Err(too_large(ics.len(), IMPORT_MAX_BYTES));
    }
    let text = String::from_utf8_lossy(ics);
    let text = without_bom(&text);
    let cals = split_calendars(text);
    if cals.is_empty() {
        // no complete VCALENDAR: caldata names what is wrong with the text (or finds nothing in it)
        parse_chunk(text, new_calendar, &mut vec![], &mut 0)?;
    }
    let n: usize = cals.iter().map(|c| c.groups.len()).sum();
    if n > IMPORT_MAX_OBJECTS {
        return Err(AppError::BadRequest(crate::error::Msg { key: "err-import-too-many", args: vec![("count", n.to_string()), ("limit", IMPORT_MAX_OBJECTS.to_string())] }));
    }
    if let Some(big) = cals.iter().flat_map(|c| &c.groups).map(|g| g.1.iter().map(|b| b.len()).sum::<usize>()).find(|b| *b > IMPORT_MAX_OBJECT_BYTES) {
        return Err(too_large(big, IMPORT_MAX_OBJECT_BYTES));
    }
    let (mut out, mut found, mut skipped): (Vec<(String, String)>, Vec<CalendarObjectType>, usize) = (vec![], vec![], 0);
    let mut at: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for cal in &cals {
        // an empty VCALENDAR still tells its component types (none) and must parse
        let chunks: Vec<&[(Option<String>, Vec<&str>)]> = if cal.groups.is_empty() { vec![&[]] } else { cal.groups.chunks(IMPORT_CHUNK).collect() };
        for chunk in chunks {
            for o in parse_chunk(&chunk_text(cal, chunk), new_calendar, &mut found, &mut skipped)? {
                let (uid, ics) = (o.get_uid().to_string(), o.get_ics().to_string());
                match at.get(&uid) {
                    Some(&i) => out[i].1 = ics,
                    None => {
                        at.insert(uid.clone(), out.len());
                        out.push((uid, ics));
                    }
                }
            }
            // the parse is CPU-bound: let the runtime's other requests through between chunks
            tokio::task::yield_now().await;
        }
    }
    Ok((out, found, skipped))
}

/// The checked texts again as objects for the store, one chunk at a time.
fn store_chunk(chunk: &[(String, String)]) -> AppResult<Vec<(String, CalendarObject)>> {
    chunk.iter().map(|(uid, ics)| Ok((uid.clone(), CalendarObject::from_ics(ics.clone())?))).collect()
}

/// Imports every VEVENT/VTODO/VJOURNAL object of an .ics file into an EXISTING
/// calendar; objects with a known UID are overwritten (merge) under the name the calendar has them by: RustiCal holds a
/// UID once per calendar and refuses it under another name (`Collections::id_of_uid`;
/// `it::settings::an_import_keeps_the_name_of_a_known_uid`). In an own calendar that includes its trash bin: a trashed
/// object with a UID of the file comes back under its name with the file's content, as a live one is overwritten
/// (it::sync_uid). Written in chunks of `IMPORT_CHUNK` objects (one
/// transaction each, so other users' saves get the write lock in between) after the whole file was checked.
/// Returns (stored, refused, without reminders, skipped): through a share an object its rules refuse is skipped, the
/// rest is written (`Collections::put_copy_objects_skipping`), and the reminders the file carries are dropped (a share
/// keeps only its owner's: `events::confirm_alarms`), counted per object; in an own calendar nothing is refused or
/// dropped. `skipped`: objects RustiCal could not read back (`readable`). Ids: [`import_ids`].
pub async fn import_calendar(state: &AppState, user: &Principal, principal: &str, cal_id: &str, ics: &[u8]) -> AppResult<(usize, usize, usize, usize)> {
    let cal = collections::ensure_calendar(state, user, principal, cal_id, Need::Read).await?;
    collections::ensure_writable(state, &cal).await?;
    let (objects, _, skipped) = file_objects(ics, false).await?;
    if objects.is_empty() {
        return Err(AppError::bad("err-no-calendar-objects"));
    }
    // a known UID is replaced under the name it has (through a share a new name with it would be refused)
    let live = state.collections().objects(&cal).await?;
    let mut taken: std::collections::HashSet<String> = live.iter().map(|(id, _)| id.clone()).collect();
    let mut known: std::collections::HashMap<String, String> = live.into_iter().map(|(id, o)| (o.get_uid().to_string(), id)).collect();
    let trashed = state.collections().trashed_ids_by_uid(&cal).await?;
    taken.extend(trashed.values().cloned());
    known.extend(trashed);
    let ids = import_ids(objects.iter().map(|(uid, _)| uid.as_str()), &known, &mut taken);
    let named = |at: usize, chunk: &[(String, String)]| -> AppResult<Vec<(String, CalendarObject)>> { Ok(store_chunk(chunk)?.into_iter().zip(&ids[at..]).map(|((_, o), id)| (id.clone(), o)).collect()) };
    if cal.is_own() {
        for (n, chunk) in objects.chunks(IMPORT_CHUNK).enumerate() {
            state.collections().put_objects(&cal, named(n * IMPORT_CHUNK, chunk)?, true).await?;
        }
        return Ok((objects.len(), 0, 0, skipped));
    }
    let alarms = objects.iter().filter(|(_, t)| t.to_ascii_uppercase().contains("BEGIN:VALARM")).count();
    // one the share refuses (an object seen shortened, the UID of a hidden one) is skipped, as the store writes one by one
    let mut refused = 0;
    for (n, chunk) in objects.chunks(IMPORT_CHUNK).enumerate() {
        refused += state.collections().put_copy_objects_skipping(&cal, named(n * IMPORT_CHUNK, chunk)?).await?;
    }
    Ok((objects.len() - refused, refused, alarms, skipped))
}

/// Creates a calendar from an .ics file (RustiCal's `import_calendar` with the first chunk, `put_objects` for the
/// rest — the whole file is checked first): the metadata as given, the component types given plus those the
/// file holds. Returns (id, objects, skipped: `readable`). RustiCal's import stores an object under its UID, so one whose
/// UID can be no id (`import_ids`) follows through `put_objects` under its own.
pub async fn import_new_calendar(state: &AppState, user: &Principal, n: collections::NewCalendar, ics: &[u8]) -> AppResult<(String, usize, usize)> {
    collections::ensure_owner(user, &n.owner)?;
    if n.name.trim().is_empty() {
        return Err(AppError::bad("err-name-required"));
    }
    let (objects, found, skipped) = file_objects(ics, true).await?;
    if objects.is_empty() {
        return Err(AppError::bad("err-no-calendar-objects"));
    }
    let mut components = n.components;
    for t in found {
        if !components.contains(&t) {
            components.push(t);
        }
    }
    let count = objects.len();
    let id = uuid::Uuid::new_v4().to_string();
    let cal = Calendar {
        meta: CalendarMetadata {
            displayname: Some(n.name.trim().to_string()),
            order: 0,
            description: Some(n.description.trim().to_string()).filter(|d| !d.is_empty()),
            color: Some(n.color.trim().to_string()).filter(|c| !c.is_empty()),
        },
        principal: n.owner.clone(),
        id: id.clone(),
        // an unknown zone is left out: RustiCal's own IMPORT asserts on it
        timezone_id: Some(n.timezone.trim().to_string()).filter(|t| t.parse::<chrono_tz::Tz>().is_ok()),
        deleted_at: None,
        synctoken: 0,
        subscription_url: None,
        push_topic: uuid::Uuid::new_v4().to_string(),
        components,
    };
    let ids = import_ids(objects.iter().map(|(uid, _)| uid.as_str()), &Default::default(), &mut Default::default());
    let (plain, own): (Vec<_>, Vec<_>) = objects.into_iter().zip(ids).partition(|((uid, _), id)| uid == id);
    let plain: Vec<(String, String)> = plain.into_iter().map(|(o, _)| o).collect();
    let own: Vec<(String, String)> = own.into_iter().map(|((_, ics), id)| (id, ics)).collect();
    let mut chunks = plain.chunks(IMPORT_CHUNK);
    let first = chunks.next().map(store_chunk).transpose()?.unwrap_or_default();
    state.collections().import_calendar(user, cal, first.into_iter().map(|(_, o)| o).collect(), false).await?;
    let (auth, _) = state.collections().ensure_calendar(user, &n.owner, &id, Need::Write, false).await?;
    // `store_chunk` hands each text back with its first field: the UID here, the id given for the others
    for chunk in chunks.chain(own.chunks(IMPORT_CHUNK)) {
        state.collections().put_objects(&auth, store_chunk(chunk)?, false).await?;
    }
    Ok((id, count, skipped))
}

/// Every card of a .vcf file as (UID, object), all parsed before the caller writes any (a broken third card
/// used to answer 400 with the first two already stored). A card without UID gets one, as
/// RustiCal's own IMPORT does; a later card with the same UID replaces an earlier one (as `file_objects`: a new address book's one-transaction insert failed on the second, an
/// existing one counted both). Same size limits as an .ics import.
fn file_cards(vcf: &[u8]) -> AppResult<Vec<(String, AddressObject)>> {
    if vcf.len() > IMPORT_MAX_BYTES {
        return Err(too_large(vcf.len(), IMPORT_MAX_BYTES));
    }
    let mut objects: Vec<(String, AddressObject)> = vec![];
    let mut at: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let text = String::from_utf8_lossy(vcf);
    for card in VcardParser::from_slice(crate::domain::contacts::readable_card(without_bom(&text)).as_bytes()) {
        let mut card = card.map_err(|e| AppError::bad1("err-vcf", "detail", e))?;
        if card.get_uid().is_none() {
            card.set_uid(Some(uuid::Uuid::new_v4().to_string()));
        }
        // a UID with a `/` too: the importers give it an id of its own (`import_ids`)
        let id = card.get_uid().unwrap_or_default().to_string();
        match at.get(&id) {
            Some(&i) => objects[i].1 = card_object(card)?,
            None => {
                at.insert(id.clone(), objects.len());
                objects.push((id, card_object(card)?));
            }
        }
        if objects.len() > IMPORT_MAX_OBJECTS {
            return Err(AppError::BadRequest(crate::error::Msg { key: "err-import-too-many", args: vec![("count", format!("> {IMPORT_MAX_OBJECTS}")), ("limit", IMPORT_MAX_OBJECTS.to_string())] }));
        }
    }
    Ok(objects)
}

/// The object an imported card is stored as (`contacts::with_apple_years`).
fn card_object(card: caldata::component::vcard::VcardContact) -> AppResult<AddressObject> {
    let o = AddressObject::from(card);
    Ok(match crate::domain::contacts::with_apple_years(o.get_vcf()) {
        std::borrow::Cow::Borrowed(_) => o,
        std::borrow::Cow::Owned(text) => AddressObject::from_vcf(text)?,
    })
}

/// Creates an address book from a .vcf file in one transaction (RustiCal's `import_addressbook`); a card
/// without UID gets one, as RustiCal's own IMPORT does. The colour (ours, not RustiCal's) is written
/// after the import succeeded. Returns (id, cards).
pub async fn import_new_addressbook(state: &AppState, user: &Principal, owner: &str, name: &str, color: &str, description: &str, vcf: &[u8]) -> AppResult<(String, usize)> {
    collections::ensure_owner(user, owner)?;
    if name.trim().is_empty() {
        return Err(AppError::bad("err-name-required"));
    }
    if !collections::valid_color(color) {
        return Err(AppError::bad("err-color"));
    }
    let objects = file_cards(vcf)?;
    if objects.is_empty() {
        return Err(AppError::bad("err-no-vcards"));
    }
    let count = objects.len();
    let ids = import_ids(objects.iter().map(|(uid, _)| uid.as_str()), &Default::default(), &mut Default::default());
    let objects: Vec<(String, AddressObject)> = objects.into_iter().zip(ids).map(|((_, o), id)| (id, o)).collect();
    let id = uuid::Uuid::new_v4().to_string();
    let ab = Addressbook {
        principal: owner.to_string(),
        id: id.clone(),
        displayname: Some(name.trim().to_string()),
        description: Some(description.trim().to_string()).filter(|d| !d.is_empty()),
        deleted_at: None,
        synctoken: 0,
        push_topic: uuid::Uuid::new_v4().to_string(),
    };
    state.collections().import_addressbook(user, ab, objects).await?;
    collections::set_addressbook_color_checked(state, user, owner, &id, color).await?;
    Ok((id, count))
}

/// Merges a .vcf file into an existing address book: a known UID is overwritten under the name the book has it
/// by (a card stored by a DAV client under another name would otherwise be there twice). Every card is parsed
/// first; the store has no batch write for cards, so they are then written one by one.
pub async fn import_addressbook(state: &AppState, user: &Principal, principal: &str, ab_id: &str, vcf: &[u8]) -> AppResult<usize> {
    let ab = collections::ensure_addressbook(state, user, principal, ab_id, Need::Read).await?;
    collections::ensure_ab_writable(&ab)?;
    let cards = file_cards(vcf)?;
    if cards.is_empty() {
        return Err(AppError::bad("err-no-vcards"));
    }
    let n = cards.len();
    // every stored card, also one caldata rejects (`contacts::ab_cards`), by its UID line
    let stored = crate::domain::contacts::ab_cards(state, &ab).await?;
    let mut taken: std::collections::HashSet<String> = stored.iter().map(|(id, _)| id.clone()).collect();
    let uid_of = |vcf: &str| crate::domain::contacts::raw_lines(vcf).into_iter().find(|l| l.name == "UID").map(|l| l.value);
    let mut known: std::collections::HashMap<String, String> = stored.into_iter().filter_map(|(id, vcf)| uid_of(&vcf).map(|u| (u, id))).collect();
    // the trash bin's names are taken too, as in `import_calendar` and the contact move (`contacts::move_name`): a card
    // under the name of a trashed one of another UID would overwrite it. A trashed card of the same UID comes back as
    // the imported one in an own book (a live one of it wins); through a share the owner's trash is not the sharee's
    // to write (test `it::sharing::a_contact_import_spares_a_trashed_card`)
    for (id, vcf) in crate::domain::contacts::trashed_cards(state, &ab).await? {
        if ab.is_own()
            && let Some(u) = uid_of(&vcf)
        {
            known.entry(u).or_insert_with(|| id.clone());
        }
        taken.insert(id);
    }
    let ids = import_ids(cards.iter().map(|(uid, _)| uid.as_str()), &known, &mut taken);
    for ((_, obj), id) in cards.into_iter().zip(ids) {
        state.collections().put_address_object(&ab, &id, obj, true, None).await?;
    }
    Ok(n)
}

#[cfg(test)]
mod pinned;
