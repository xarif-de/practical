//! Create / update / delete through RustiCal's store, and the input limits every event and task save checks.

use super::*;

/// Text and list limits of what the editors write (characters / entries) — far above what a person types or a
/// client stores, low enough that one object cannot hold hundreds of MiB of views.
pub const MAX_TITLE: usize = 1_000;

pub const MAX_NOTE: usize = 100_000;

pub const MAX_LIST: usize = 1_000;

/// One alarm as the editor may send it: offsets within `ical::MAX_DURATION_SECS` (what the read path accepts,
/// so a stored alarm survives a save), absolute times within `ical::YEARS`.
fn validate_alarm(a: &Alarm) -> AppResult<()> {
    let max = ical::MAX_DURATION_SECS / 60;
    let date_ok = |d: Option<NaiveDateTime>| d.is_none_or(|d| ical::year_ok(d.date()));
    if a.minutes.checked_abs().is_none_or(|m| m > max) || !(0..=max).contains(&a.duration_minutes) || !(0..=1_000_000).contains(&a.repeat) || !date_ok(a.at) || !date_ok(a.acknowledged) {
        return Err(AppError::bad("err-alarm-range"));
    }
    Ok(())
}

/// The checks every event and task save shares: text lengths, list lengths, alarm bounds.
pub(crate) fn validate_common(summary: &str, location: &str, description: &str, categories: &[String], alarms: &[Alarm], links: &[Link], related: &[Related]) -> AppResult<()> {
    let long = |s: &str, max: usize| s.len() > max && s.chars().count() > max;
    if long(summary, MAX_TITLE) || long(location, MAX_TITLE) || long(description, MAX_NOTE) || categories.iter().any(|c| long(c, MAX_TITLE)) {
        return Err(AppError::bad("err-too-long"));
    }
    if categories.len() > MAX_LIST || alarms.len() > MAX_LIST || links.len() > MAX_LIST || related.len() > MAX_LIST {
        return Err(AppError::bad("err-too-long"));
    }
    alarms.iter().try_for_each(validate_alarm)
}

pub fn validate_rrule(r: &str) -> AppResult<String> {
    let r = ical::rrule_canon(r);
    if r.is_empty() {
        return Err(AppError::bad("err-rrule-empty"));
    }
    if !r.starts_with("FREQ=") || r.chars().any(|c| c == '\n' || c == '\r') {
        return Err(AppError::bad("err-rrule-freq"));
    }
    let _: caldata::rrule::RRule<caldata::rrule::Unvalidated> = r.parse().map_err(|e| AppError::bad1("err-rrule", "detail", e))?;
    Ok(r)
}

fn user_tz(input: &EventInput, default: chrono_tz::Tz) -> chrono_tz::Tz {
    input.timezone.as_deref().and_then(ical::parse_tz).unwrap_or(default)
}

/// A sharee who writes an object it would then see shortened or not at all (its CLASS under the calendar's
/// levels) has to confirm it first: the write is allowed, the editor asks (req.js writer). Own calendars: nothing to ask. Changing an
/// object it sees only shortened is refused before (`Authorized::ensure_seen_whole`), so that is no question.
pub(crate) fn confirm_visibility(cal: &crate::state::Authorized, obj: &CalendarObject, confirmed: bool) -> AppResult<()> {
    let level = cal.level(obj);
    if !cal.is_own() && !confirmed && level < crate::state::FULL_LEVEL {
        return Err(AppError::ConfirmVisibility(level));
    }
    Ok(())
}

/// A write through a share keeps only the owner's stored reminders and drops those it carries (rustical_ical
/// visibility.rs `with_stored_alarms`): a write that carries some asks first (the editor disables the card there, but a
/// move of an own event into a share, or a category rule, can bring them). Own calendars: nothing to ask.
pub(crate) fn confirm_alarms(cal: &crate::state::Authorized, has_alarms: bool, confirmed: bool) -> AppResult<()> {
    if !cal.is_own() && has_alarms && !confirmed {
        return Err(AppError::ConfirmAlarms);
    }
    Ok(())
}

pub async fn create_event(state: &AppState, user: &Principal, input: EventInput, default_tz: chrono_tz::Tz) -> AppResult<String> {
    // no calendar the user may write into (only read-only ones, or none): say so instead of a bare "not found" /
    // "read-only" for whatever target the request names — the editor's dialog says the same (fill.js openEditor)
    if !collections::calendars_for(state, user, false).await?.iter().any(|c| !c.read_only) {
        return Err(AppError::bad("err-no-writable-calendar"));
    }
    create_event_as(state, user, input, default_tz, None).await
}

/// `keep_uid`: a move to another calendar keeps the event's UID (as a CalDAV MOVE does), so
/// clients and the change history see the same event; a live object with it there gets a new one.
pub async fn create_event_as(state: &AppState, user: &Principal, input: EventInput, default_tz: chrono_tz::Tz, keep_uid: Option<&str>) -> AppResult<String> {
    let cal = collections::ensure_calendar(state, user, &input.principal, &input.cal_id, Need::Read).await?;
    collections::ensure_writable(state, &cal).await?;
    confirm_alarms(&cal, !input.alarms.is_empty(), input.confirm_alarms)?;
    let tz = user_tz(&input, default_tz);
    let keep = match keep_uid {
        Some(u) if state.collections().object(&cal, u).await.is_err() => Some(u.to_string()),
        _ => None,
    };
    let uid = keep.clone().unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let lines = build_vevent(&uid, 0, &input, tz, None)?;
    let ics = ical::assemble(vtimezones_for(&lines, &[], None), "VEVENT", lines, &[]);
    let obj = CalendarObject::import(&ics, None)?;
    confirm_visibility(&cal, &obj, input.confirm_visibility)?;
    let object_id = uid.clone();
    // overwrite only replaces a trashed copy of a kept UID (a move there and back; never through a share)
    state.collections().put_object(&cal, &object_id, obj, keep.is_some(), None).await?;
    Ok(object_id)
}

/// Rewrites the master VEVENT from the input plus every stored line the editor does not model. The RECURRENCE-ID
/// overrides stay tied to the series: one that still shares a value with the old series takes the new one, its own
/// values stay, an untouched one is kept byte for byte (`merge_overrides`); one whose day the new series no longer has
/// is dropped only after the writer confirmed it (`ConfirmSeries`). With `input.occurrence`: that occurrence alone.
pub async fn update_event(state: &AppState, user: &Principal, object_id: &str, input: EventInput, expected_etag: Option<&str>, default_tz: chrono_tz::Tz) -> AppResult<()> {
    let cal = collections::ensure_calendar(state, user, &input.principal, &input.cal_id, Need::Read).await?;
    collections::ensure_writable(state, &cal).await?;
    let tz = user_tz(&input, default_tz);
    let existing = state.collections().object(&cal, object_id).await?;
    cal.ensure_seen_whole(&existing)?;
    if let Some(e) = expected_etag
        && !e.is_empty()
        && e != existing.get_etag()
    {
        return Err(AppError::conflict("err-changed-event"));
    }
    confirm_alarms(&cal, !input.alarms.is_empty(), input.confirm_alarms)?;
    if let Some(at) = input.occurrence {
        return update_occurrence(state, &cal, object_id, &existing, input, at, tz).await;
    }
    if input.following.is_some() {
        return Err(AppError::bad("err-occurrence-move")); // a split writes a second object: `update_following`
    }
    let obj = rewritten(&cal, object_id, &existing, &input, tz)?;
    confirm_visibility(&cal, &obj, input.confirm_visibility)?;
    // the version the editor showed: through a share checked again in the write's transaction
    state.collections().put_object(&cal, object_id, obj, true, Some(&existing.get_etag())).await?;
    Ok(())
}

/// The stored event rewritten from `input`: the master from the input plus every stored line the editor does not model
/// (attachments, X- properties, …), the overrides merged (`merge_overrides`). What `update_event` stores, and what a move
/// carries into the other calendar.
fn rewritten(cal: &crate::state::Authorized, object_id: &str, existing: &CalendarObject, input: &EventInput, tz: chrono_tz::Tz) -> AppResult<CalendarObject> {
    let CalendarInnerData::Event(main, _) = existing.get_inner().get_inner() else {
        return Err(AppError::NotFound);
    };
    let uid = main.get_uid().to_string();
    let sequence: i64 = ical::prop(main, "SEQUENCE").and_then(|p| p.value.parse::<i64>().ok()).unwrap_or(0).saturating_add(1);
    let (raw, extra) = split_ics(&existing.get_ics());
    let mut lines = build_vevent(&uid, sequence, input, tz, Some(&raw))?;
    let old = detail_of(existing, cal, object_id, tz, false)?;
    // times as read, dates as read: the stored lines of all of them as written — a zone named otherwise than its Olson
    // name (Outlook's `W. Europe Standard Time`) or a DURATION would otherwise be rewritten under that name and as DTEND
    // (test `it::interop::a_save_changes_only_what_was_changed`); all or none, so DTSTART and its EXDATEs keep one form
    // (a zero-length event is left to `build_vevent`: it writes no DTEND, it/api_events.rs `zero_length_event_stays_zero_length`;
    // so is a changed or removed rule: without RRULE and RDATE it writes no EXDATE, and a stored EXDATE kept beside no
    // rule made the single event a "series" whose struck DTSTART hid it, test `it::interop::repeat_off_drops_the_exceptions`)
    let rule = input.rrule.as_deref().map(ical::rrule_meaning).filter(|r| !r.is_empty());
    if old.end != old.start && rule == old.rrule.as_deref().map(ical::rrule_meaning) && (input.start, input.end, input.all_day, &input.exdates, &input.rdates) == (old.start, old.end, old.all_day, &old.exdates, &old.rdates) {
        const TIMES: [&str; 5] = ["DTSTART", "DTEND", "DURATION", "EXDATE", "RDATE"];
        // the master's own lines: the VALARM blocks after them have a DURATION of their own
        let alarms = lines.split_off(lines.iter().position(|l| l == "BEGIN:VALARM").unwrap_or(lines.len()));
        lines.retain(|l| !TIMES.contains(&prop_name(l).as_str()));
        lines.extend(raw.props.iter().filter(|l| TIMES.contains(&prop_name(l).as_str())).cloned());
        lines = ical::stabilize(lines, &raw.props, ical::canon_line, prop_name);
        lines.extend(alarms);
    }
    // the occurrences changed on their own follow the series where they still share its values (`merge_overrides`)
    let (extra, lost) = merge_overrides(existing, cal, (&old, old.start), input, &lines, tz, extra)?;
    if lost > 0 && !input.confirm_series {
        return Err(AppError::ConfirmSeries(lost));
    }
    let ics = ical::assemble(vtimezones_for(&lines, &extra, Some(&existing.get_ics())), "VEVENT", lines, &extra);
    Ok(CalendarObject::import(&ics, None)?)
}

/// Moves event `(p, c, object_id)` into the calendar `input` names (as a CalDAV MOVE: same UID, object id = UID or a trashed holder's), saved
/// from `input` like `update_event` — overrides, attachments and every line the editor does not model go along. Read
/// in the version the editor showed (`etag`); the source is deleted first, in that version (checked in the deletion's
/// transaction): a change by someone else in between, or the source gone, refuses the move with nothing written, and a
/// retry after a reload succeeds. A copy the target refuses puts the source back from the trash. A sharee moves only what it sees in full; between two
/// calendars of one owner the owner's reminders go along, an override's with it. A live event with the UID in the
/// target: `err-move-uid`; through a share a UID the owner keeps in the target's trash: `err-move-owner-trash`. Returns
/// the new object id.
pub async fn move_to_calendar(state: &AppState, user: &Principal, (p, c, object_id): (&str, &str, &str), input: EventInput, etag: &str, default_tz: chrono_tz::Tz) -> AppResult<String> {
    let source = collections::ensure_calendar(state, user, p, c, Need::Read).await?;
    // before the copy: out of a read-only calendar the delete would fail after it, one more copy per retry
    collections::ensure_writable(state, &source).await?;
    let target = collections::ensure_calendar(state, user, &input.principal, &input.cal_id, Need::Read).await?;
    collections::ensure_writable(state, &target).await?;
    // the same calendar under another path (a share's copy and the owner's own): nothing moves, the event is saved where
    // it is, through the path the editor read it from (test `it::sharing::a_move_within_one_book_or_calendar_saves_in_place`)
    if (source.owner(), source.id()) == (target.owner(), target.id()) {
        let input = EventInput { principal: p.to_string(), cal_id: c.to_string(), ..input };
        update_event(state, user, object_id, input, Some(etag), default_tz).await?;
        return Ok(object_id.to_string());
    }
    let existing = state.collections().object(&source, object_id).await?;
    // a sharee moves only what it sees in full (the delete below would refuse the rest after the copy)
    source.ensure_seen_whole(&existing)?;
    if existing.get_etag() != etag {
        return Err(AppError::conflict("err-changed-event"));
    }
    confirm_alarms(&target, !input.alarms.is_empty(), input.confirm_alarms)?;
    let tz = user_tz(&input, default_tz);
    let obj = rewritten(&source, object_id, &existing, &input, tz)?;
    confirm_visibility(&target, &obj, input.confirm_visibility)?;
    let shift = input.start - detail_of(&existing, &source, object_id, tz, false)?.start;
    transfer(state, (&source, object_id, &existing), &target, obj, shift, tz).await
}

/// The second half of a move, for an event and a task alike (`move_to_calendar`, `patch_event`, `tasks::patch_task`):
/// `obj` stored in `target`, the source deleted first. `shift`: how much later the moved object starts (its
/// overrides' reminders follow). Everything that refuses the copy is asked before the source is touched.
pub(crate) async fn transfer(state: &AppState, (source, object_id, existing): (&crate::state::Authorized, &str, &CalendarObject), target: &crate::state::Authorized, obj: CalendarObject, shift: Duration, tz: chrono_tz::Tz) -> AppResult<String> {
    let uid = existing.get_uid().to_string();
    // who holds the UID there, before the source is touched: a refusal after its deletion would delete and restore it, and
    // a sync round between the two would delete it remotely. One indexed query, not a read of the whole calendar: 150
    // events into one of 2,900 took 8.9 s with that read (2026-12-24)
    match state.collections().uid_holder(target, &uid).await? {
        // live under any name: the same event already is in the target; through a share it may be hidden from the sharee
        Some((id, false)) => {
            return Err(if target.is_own() || state.collections().object(target, &id).await.is_ok() {
                AppError::conflict("err-move-uid")
            } else {
                AppError::Rejected(axum::http::StatusCode::UNPROCESSABLE_ENTITY, crate::error::Msg { key: "err-share-foreign-uid", args: vec![] })
            });
        }
        // the owner keeps the UID in the trash, which a sharee never revives (`CopyRule`)
        Some((_, true)) if !target.is_own() => return Err(AppError::Rejected(axum::http::StatusCode::UNPROCESSABLE_ENTITY, crate::error::Msg { key: "err-move-owner-trash", args: vec![] })),
        _ => {}
    }
    // a trashed one holds the UID too (`Collections::id_of_uid`, own calendars): overwritten under its id, so it comes back
    // as this event; else a name no object of the target has, live or trashed, parseable or not (as the uploader names
    // one: `uploader::free_id`): a write under the name of another UID's object would replace it
    let id = match state.collections().id_of_uid(target, &uid).await? {
        Some((id, _)) => id,
        None => {
            let mut free = None;
            for c in crate::domain::uploader::id_candidates(&uid).take(100) {
                if !state.collections().id_taken(target, &c).await? {
                    free = Some(c);
                    break;
                }
            }
            free.ok_or_else(|| AppError::conflict("err-move-uid"))?
        }
    };
    // the owner's reminders as stored before anything is written (the sharee's view has none)
    let owner_text = state.collections().owner_text(source, object_id).await?;
    // the source goes first, in the version the editor showed (checked in the deletion's transaction): changed or gone
    // meanwhile, the move is refused with nothing written
    state.collections().delete_object(source, object_id, Some(&existing.get_etag())).await?;
    // the copy refused (only a race is left after the checks above): the source back from the trash as it was
    if let Err(e) = state.collections().put_object(target, &id, obj, true, None).await {
        let e = match e {
            AppError::Store(rustical_store::Error::AlreadyExists | rustical_store::Error::UidConflict(_)) => AppError::conflict("err-move-uid"),
            e => e,
        };
        return Err(restore_or_say(state, source, object_id, (target, e), false).await);
    }
    // through a share the moved event keeps none of the owner's reminders (`carry_owner_alarms`); the copy is stored,
    // so a failure is logged and the move completes
    if let Err(e) = state.collections().carry_owner_alarms((source, owner_text.as_deref()), (target, &id), shift, tz).await {
        tracing::warn!("move of {}/{}/{object_id}: the owner's reminders not carried onto {id}: {e}", source.owner(), source.id());
    }
    Ok(id)
}

/// A move refused after its source was deleted (`move_to_calendar`, the contact move): the source back from the trash
/// (`Collections::restore`), and `refused` answered. Not restored, it stays in the trash bin — through a share the
/// owner's, where the sharee cannot restore it: then the answer says so (`err-move-restore-failed`), logged as an error.
pub(crate) async fn restore_or_say(state: &AppState, source: &crate::state::Authorized, object_id: &str, (target, refused): (&crate::state::Authorized, AppError), card: bool) -> AppError {
    let r = if card { state.collections().restore_address(source, object_id).await } else { state.collections().restore(source, object_id).await };
    match r {
        Ok(()) => refused,
        Err(u) => {
            tracing::error!("move of {}/{}/{object_id} into {}/{} refused ({refused}); the source stays in the trash bin, not restored: {u}", source.owner(), source.id(), target.owner(), target.id());
            AppError::Rejected(axum::http::StatusCode::INTERNAL_SERVER_ERROR, crate::error::Msg { key: "err-move-restore-failed", args: vec![] })
        }
    }
}

/// What the user confirmed for a write that asks first (`AppError::ConfirmVisibility`, `ConfirmAlarms`, `ConfirmSeries`):
/// each on its own, a yes to one question answers no other.
#[derive(Debug, Clone, Copy, Default, serde::Deserialize)]
pub struct Confirmed {
    #[serde(default)]
    pub confirm_visibility: bool,
    #[serde(default)]
    pub confirm_alarms: bool,
    #[serde(default)]
    pub confirm_series: bool,
}

/// One entry of a change to many (`bulk::edit`): `date` moves the whole event to that start day as the views' drag and
/// drop does (`shift_ics`: rule, exceptions and overrides follow), then `change` alters the event as the editor reads it
/// (false: nothing else to change), then `target` moves it into that calendar. Written once, in the version `etag`
/// names. The key it has afterwards (home, calendar, object id); None: it already was as asked, nothing written.
#[allow(clippy::too_many_arguments)]
pub async fn patch_event(state: &AppState, user: &Principal, (p, c, object_id): (&str, &str, &str), etag: &str, date: Option<NaiveDate>, target: Option<(&str, &str)>, confirmed: Confirmed, tz: chrono_tz::Tz, change: impl FnOnce(&EventDetail, &mut EventInput) -> AppResult<bool>) -> AppResult<Option<(String, String, String)>> {
    let cal = collections::ensure_calendar(state, user, p, c, Need::Read).await?;
    collections::ensure_writable(state, &cal).await?;
    let existing = state.collections().object(&cal, object_id).await?;
    cal.ensure_seen_whole(&existing)?;
    if existing.get_etag() != etag {
        return Err(AppError::conflict("err-changed-event"));
    }
    let old = detail_of(&existing, &cal, object_id, tz, false)?;
    let days = date.map_or(0, |d| (d - old.start.date()).num_days());
    if date.is_some_and(|d| !ical::write_date_ok(d)) {
        return Err(AppError::bad("err-date-range"));
    }
    let moved = if days == 0 { None } else { Some(CalendarObject::import(&shift_ics(&existing.get_ics(), days, None, tz)?, None)?) };
    let now = moved.as_ref().unwrap_or(&existing);
    let d = detail_of(now, &cal, object_id, tz, false)?;
    let mut input = EventInput { rrule: d.rrule.clone(), exdates: d.exdates.clone(), rdates: d.rdates.clone(), confirm_series: confirmed.confirm_series, confirm_visibility: confirmed.confirm_visibility, confirm_alarms: confirmed.confirm_alarms, ..input_of(&d, tz) };
    let edited = change(&d, &mut input)?;
    let to = match target {
        Some((tp, tc)) => Some(collections::ensure_calendar(state, user, tp, tc, Need::Read).await?).filter(|t| (t.owner(), t.id()) != (cal.owner(), cal.id())),
        None => None,
    };
    if let Some(t) = &to {
        collections::ensure_writable(state, t).await?;
    }
    if !edited && days == 0 && to.is_none() {
        return Ok(None);
    }
    let obj = if edited { rewritten(&cal, object_id, now, &input, tz)? } else { CalendarObject::import(&now.get_ics(), None)? };
    let dest = to.as_ref().unwrap_or(&cal);
    confirm_alarms(dest, !input.alarms.is_empty(), confirmed.confirm_alarms)?;
    confirm_visibility(dest, &obj, confirmed.confirm_visibility)?;
    let Some(to) = to else {
        state.collections().put_object(&cal, object_id, obj, true, Some(etag)).await?;
        return Ok(Some((p.to_string(), c.to_string(), object_id.to_string())));
    };
    let id = transfer(state, (&cal, object_id, &existing), &to, obj, input.start - old.start, tz).await?;
    Ok(Some((to.home().to_string(), to.name().to_string(), id)))
}

/// One occurrence of a series saved on its own (`input.occurrence`, its local start): its override is written from the
/// input, carrying what the editor does not model of the occurrence as read (`occurrence_object`).
async fn update_occurrence(state: &AppState, cal: &crate::state::Authorized, object_id: &str, existing: &CalendarObject, mut input: EventInput, at: NaiveDateTime, tz: chrono_tz::Tz) -> AppResult<()> {
    let (one, rid) = occurrence_object(existing, at, tz)?;
    let CalendarInnerData::Event(ev, _) = one.get_inner().get_inner() else {
        return Err(AppError::NotFound);
    };
    let sequence: i64 = ical::prop(ev, "SEQUENCE").and_then(|p| p.value.parse::<i64>().ok()).unwrap_or(0).saturating_add(1);
    (input.rrule, input.exdates, input.rdates) = (None, vec![], vec![]); // an occurrence has no rule of its own
    let lines = build_vevent(ev.get_uid(), sequence, &input, tz, Some(&split_ics(&one.get_ics()).0))?;
    let zone = lines.iter().find(|l| prop_name(l) == "DTSTART").and_then(|l| tzid_of(l));
    let ics = put_override(&existing.get_ics(), rid, lines, zone, tz)?;
    let obj = CalendarObject::import(&ics, None)?;
    confirm_visibility(cal, &obj, input.confirm_visibility)?;
    state.collections().put_object(cal, object_id, obj, true, Some(&existing.get_etag())).await?;
    Ok(())
}

/// Deletes the occurrence of a series that starts at `at` (user's zone): an EXDATE, its override removed
/// (`exclude_ics`). `expected_etag` as in `update_event`.
pub async fn delete_occurrence(state: &AppState, user: &Principal, p: &str, c: &str, object_id: &str, at: NaiveDateTime, expected_etag: Option<&str>, tz: chrono_tz::Tz) -> AppResult<()> {
    let cal = collections::ensure_calendar(state, user, p, c, Need::Read).await?;
    collections::ensure_writable(state, &cal).await?;
    let existing = state.collections().object(&cal, object_id).await?;
    cal.ensure_seen_whole(&existing)?;
    if let Some(e) = expected_etag
        && !e.is_empty()
        && e != existing.get_etag()
    {
        return Err(AppError::conflict("err-changed-event"));
    }
    let (_, rid) = occurrence_object(&existing, at, tz)?;
    let obj = CalendarObject::import(&exclude_ics(&existing.get_ics(), rid, tz)?, None)?;
    if no_occurrence_left(&obj) {
        return collections::delete_object(state, user, crate::domain::history_text::Store::Cal, p, c, object_id, Some(&existing.get_etag())).await; // its last date: the event goes
    }
    state.collections().put_object(&cal, object_id, obj, true, Some(&existing.get_etag())).await?;
    Ok(())
}

/// "This and all following" (`input.following`, the local start the series splits at): the stored series ends before
/// it (`truncate_ics`), a new series (new UID, the unmodelled lines of the old one carried) starts there from the input;
/// the overrides from there on move into it, merged as a series save merges them (`merge_overrides`). At the series'
/// first occurrence it is a plain series save. Both objects are checked before either is written; the old one is
/// written first (its version as the editor showed it), and put back if the new one then fails. Returns the new
/// object's id (None: a plain save).
pub async fn update_following(state: &AppState, user: &Principal, object_id: &str, mut input: EventInput, expected_etag: Option<&str>, default_tz: chrono_tz::Tz) -> AppResult<Option<String>> {
    let Some(split) = input.following.take() else { return Err(AppError::bad("err-occurrence-move")) };
    let cal = collections::ensure_calendar(state, user, &input.principal, &input.cal_id, Need::Read).await?;
    collections::ensure_writable(state, &cal).await?;
    let tz = user_tz(&input, default_tz);
    let existing = state.collections().object(&cal, object_id).await?;
    cal.ensure_seen_whole(&existing)?;
    if let Some(e) = expected_etag
        && !e.is_empty()
        && e != existing.get_etag()
    {
        return Err(AppError::conflict("err-changed-event"));
    }
    confirm_alarms(&cal, !input.alarms.is_empty(), input.confirm_alarms)?;
    let old = detail_of(&existing, &cal, object_id, tz, false)?;
    if split <= old.start {
        update_event(state, user, object_id, input, expected_etag, default_tz).await?;
        return Ok(None);
    }
    if !rule_has(&existing, old.start, split, tz)? {
        return Err(AppError::conflict("err-changed-event"));
    }
    let (cut, moved) = truncate_ics(&existing.get_ics(), split, tz)?;
    let uid = uuid::Uuid::new_v4().to_string();
    // the series from the split on continues what the views show there: a THISANDFUTURE override's values and lines
    // where one makes that occurrence, as the editor read them (`following_detail`), else the master's
    let template = following_template_detail(&existing, &cal, object_id, split, tz, false)?;
    let (from, raw) = match template {
        Some((t, ics)) => (t, split_ics(&ics).0),
        None => (EventDetail { start: split, end: split + (old.end - old.start), ..old.clone() }, split_ics(&existing.get_ics()).0),
    };
    let lines = build_vevent(&uid, 0, &input, tz, Some(&raw))?;
    let (extra, lost) = merge_overrides(&existing, &cal, (&from, split), &input, &lines, tz, moved)?;
    if lost > 0 && !input.confirm_series {
        return Err(AppError::ConfirmSeries(lost));
    }
    let new_obj = CalendarObject::import(&ical::assemble(vtimezones_for(&lines, &extra, Some(&existing.get_ics())), "VEVENT", lines, &extra), None)?;
    let cut_obj = CalendarObject::import(&cut, None)?;
    confirm_visibility(&cal, &new_obj, input.confirm_visibility)?;
    // every earlier date excluded: the series from here on is all there is — a plain series save in place
    if no_occurrence_left(&cut_obj) {
        update_event(state, user, object_id, input, expected_etag, default_tz).await?;
        return Ok(None);
    }
    // the owner's reminders as stored before anything is written (the sharee's view has none)
    let owner_text = state.collections().owner_text(&cal, object_id).await?;
    state.collections().put_object(&cal, object_id, cut_obj, true, Some(&existing.get_etag())).await?;
    if let Err(e) = state.collections().put_object(&cal, &uid, new_obj, false, None).await {
        let back = CalendarObject::import(&existing.get_ics(), None)?;
        let _ = state.collections().put_object(&cal, object_id, back, true, None).await;
        return Err(e.into());
    }
    // through a share the new part carries none of the owner's reminders: the series' and its moved overrides' go along
    // (owner's store). Both parts are stored by now, so a failure here is logged: an error would tell the editor the
    // split did not happen
    if let Err(e) = state.collections().carry_owner_alarms((&cal, owner_text.as_deref()), (&cal, &uid), input.start - split, tz).await {
        tracing::warn!("split of {}/{}/{object_id}: the owner's reminders not carried onto {uid}: {e}", cal.owner(), cal.id());
    }
    Ok(Some(uid))
}

/// The VALARM blocks (unfolded lines) of each VEVENT/VTODO of `ics` that has any: the master's under None, an
/// override's under the local start in `tz` its RECURRENCE-ID names.
pub fn component_alarms(ics: &str, tz: chrono_tz::Tz) -> Vec<(Option<NaiveDateTime>, Vec<String>)> {
    let mut out = vec![];
    for b in blocks(ics).into_iter().filter_map(Result::ok).filter(|b| b.first().is_some_and(|l| l == "BEGIN:VEVENT" || l == "BEGIN:VTODO")) {
        let (mut depth, mut alarm, mut lines) = (0usize, false, vec![]);
        for l in &b {
            if l.starts_with("BEGIN:") {
                depth += 1;
                alarm |= depth == 2 && l == "BEGIN:VALARM";
            }
            if alarm {
                lines.push(l.clone());
            }
            if l.starts_with("END:") {
                alarm &= depth != 2;
                depth = depth.saturating_sub(1);
            }
        }
        if !lines.is_empty() {
            out.push((block_rid(&b).map(|r| rid_local(r, tz)), lines));
        }
    }
    out
}

/// `ics` with `alarms` (`component_alarms` of the object it was written from) added, each before the END of its
/// component here: the master's to the master, an override's to the override whose RECURRENCE-ID names its local start
/// `shift` later (a series save moves its overrides' RECURRENCE-IDs with its start: `merge_overrides`). An override
/// this object no longer has takes none. Lines outside the components it adds to stay as they are.
pub fn with_component_alarms(ics: &str, alarms: &[(Option<NaiveDateTime>, Vec<String>)], shift: Duration, tz: chrono_tz::Tz) -> String {
    let (mut depth, mut out, mut cur) = (0usize, Vec::new(), Vec::<String>::new());
    for l in ics.split('\n').map(|l| l.trim_end_matches('\r')) {
        let up = l.to_ascii_uppercase();
        if up.starts_with("BEGIN:") && !l.starts_with([' ', '\t']) {
            depth += 1;
        }
        let closes = depth == 2 && up.starts_with("END:") && !l.starts_with([' ', '\t']);
        if depth >= 2 {
            if closes && (up == "END:VEVENT" || up == "END:VTODO") {
                let b: Block = unfold(&format!("{}\n{l}", cur.join("\n"))).into_iter().filter(|x| !x.is_empty()).collect();
                let key = block_rid(&b).map(|r| rid_local(r, tz));
                if let Some((_, a)) = alarms.iter().find(|(k, _)| k.map(|t| t + shift) == key) {
                    cur.extend(a.iter().map(|x| ical::fold(x)));
                }
            }
            cur.push(l.to_string());
            if closes {
                out.append(&mut cur);
            }
        } else {
            out.push(l.to_string());
        }
        if up.starts_with("END:") && !l.starts_with([' ', '\t']) {
            depth = depth.saturating_sub(1);
        }
    }
    out.append(&mut cur);
    out.join("\r\n")
}

/// "This and all following" deleted: the series ends before the occurrence that starts at `at` (`truncate_ics`); at its
/// first occurrence the whole event goes.
pub async fn delete_following(state: &AppState, user: &Principal, p: &str, c: &str, object_id: &str, at: NaiveDateTime, expected_etag: Option<&str>, tz: chrono_tz::Tz) -> AppResult<()> {
    let cal = collections::ensure_calendar(state, user, p, c, Need::Read).await?;
    collections::ensure_writable(state, &cal).await?;
    let existing = state.collections().object(&cal, object_id).await?;
    cal.ensure_seen_whole(&existing)?;
    if let Some(e) = expected_etag
        && !e.is_empty()
        && e != existing.get_etag()
    {
        return Err(AppError::conflict("err-changed-event"));
    }
    let split = split_point(&existing, at, tz)?;
    let first = detail_of(&existing, &cal, object_id, tz, false)?.start;
    if split <= first {
        return collections::delete_object(state, user, crate::domain::history_text::Store::Cal, p, c, object_id, Some(&existing.get_etag())).await;
    }
    let obj = CalendarObject::import(&truncate_ics(&existing.get_ics(), split, tz)?.0, None)?;
    if no_occurrence_left(&obj) {
        return collections::delete_object(state, user, crate::domain::history_text::Store::Cal, p, c, object_id, Some(&existing.get_etag())).await; // every earlier date excluded
    }
    state.collections().put_object(&cal, object_id, obj, true, Some(&existing.get_etag())).await?;
    Ok(())
}
