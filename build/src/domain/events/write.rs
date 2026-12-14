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
    // times as read, dates as read: the stored lines of all of them as written — a zone no Olson name matches (Outlook's
    // `W. Europe Standard Time`) or a DURATION would otherwise be rewritten in the writer's zone and as DTEND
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
    let (extra, lost) = merge_overrides(existing, cal, &old, input, &lines, tz, extra)?;
    if lost > 0 && !input.confirm_series {
        return Err(AppError::ConfirmSeries(lost));
    }
    let ics = ical::assemble(vtimezones_for(&lines, &extra, Some(&existing.get_ics())), "VEVENT", lines, &extra);
    Ok(CalendarObject::import(&ics, None)?)
}

/// Moves event `(p, c, object_id)` into the calendar `input` names (as a CalDAV MOVE: same UID, object id = UID or a trashed holder's), saved
/// from `input` like `update_event` — overrides, attachments and every line the editor does not model go along. Read
/// in the version the editor showed (`etag`), and deleted at the source only in that version (a change by someone else
/// in between: refused, nothing deleted). A sharee moves only what it sees in full; between two calendars of one owner the
/// owner's reminders go along. A live event with the UID in the target: `err-move-uid`. Returns the new object id.
pub async fn move_to_calendar(state: &AppState, user: &Principal, (p, c, object_id): (&str, &str, &str), input: EventInput, etag: &str, default_tz: chrono_tz::Tz) -> AppResult<String> {
    let source = collections::ensure_calendar(state, user, p, c, Need::Read).await?;
    // before the copy: out of a read-only calendar the delete would fail after it, one more copy per retry
    collections::ensure_writable(state, &source).await?;
    let target = collections::ensure_calendar(state, user, &input.principal, &input.cal_id, Need::Read).await?;
    collections::ensure_writable(state, &target).await?;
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
    let uid = existing.get_uid().to_string();
    // a live object with the UID there, under any name: the same event already is in the target
    if state.collections().objects(&target).await?.iter().any(|(_, o)| o.get_uid() == uid) {
        return Err(AppError::conflict("err-move-uid"));
    }
    // a trashed one holds the UID too (`Collections::id_of_uid`): overwritten under its id, so it comes back as this event
    let id = state.collections().id_of_uid(&target, &uid).await?.map_or_else(|| uid.clone(), |(id, _)| id);
    match state.collections().put_object(&target, &id, obj, true, None).await {
        Err(AppError::Store(rustical_store::Error::AlreadyExists | rustical_store::Error::UidConflict(_))) => return Err(AppError::conflict("err-move-uid")),
        r => r?,
    };
    // through a share the moved event keeps none of the owner's reminders (`carry_owner_alarms`); the copy is stored,
    // so a failure is logged and the move completes
    if let Err(e) = state.collections().carry_owner_alarms((&source, object_id), (&target, &id)).await {
        tracing::warn!("move of {}/{}/{object_id}: the owner's reminders not carried onto {id}: {e}", source.owner(), source.id());
    }
    state.collections().delete_object(&source, object_id, Some(&existing.get_etag())).await?;
    Ok(id)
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
    let ics = put_override(&existing.get_ics(), rid, lines, zone)?;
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
    let lines = build_vevent(&uid, 0, &input, tz, Some(&split_ics(&existing.get_ics()).0))?;
    let from = EventDetail { start: split, end: split + (old.end - old.start), ..old.clone() };
    let (extra, lost) = merge_overrides(&existing, &cal, &from, &input, &lines, tz, moved)?;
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
    state.collections().put_object(&cal, object_id, cut_obj, true, Some(&existing.get_etag())).await?;
    if let Err(e) = state.collections().put_object(&cal, &uid, new_obj, false, None).await {
        let back = CalendarObject::import(&existing.get_ics(), None)?;
        let _ = state.collections().put_object(&cal, object_id, back, true, None).await;
        return Err(e.into());
    }
    // through a share the new part carries none of the owner's reminders: the series' go along (owner's store). Both
    // parts are stored by now, so a failure here is logged: an error would tell the editor the split did not happen
    if let Err(e) = state.collections().carry_owner_alarms((&cal, object_id), (&cal, &uid)).await {
        tracing::warn!("split of {}/{}/{object_id}: the owner's reminders not carried onto {uid}: {e}", cal.owner(), cal.id());
    }
    Ok(Some(uid))
}

/// The VALARM blocks of the master component (the VEVENT/VTODO without RECURRENCE-ID), as physical lines.
pub fn master_alarms(ics: &str) -> Vec<String> {
    let (mut depth, mut out, mut cur, mut block, mut rid, mut in_alarm) = (0usize, vec![], vec![], vec![], false, false);
    for l in ics.split('\n').map(|l| l.trim_end_matches('\r')) {
        let up = l.to_ascii_uppercase();
        if up.starts_with("BEGIN:") {
            depth += 1;
            if depth == 2 {
                (cur, rid) = (vec![], false);
            }
            if depth == 3 && up == "BEGIN:VALARM" {
                in_alarm = true;
            }
        }
        if in_alarm {
            block.push(l.to_string());
        } else if depth == 2 && up.starts_with("RECURRENCE-ID") {
            rid = true;
        }
        if up.starts_with("END:") {
            if depth == 3 && up == "END:VALARM" {
                in_alarm = false;
                cur.append(&mut block);
            }
            if depth == 2 && !rid {
                out.append(&mut cur);
            }
            depth = depth.saturating_sub(1);
        }
    }
    out
}

/// `ics` with `alarms` (whole VALARM blocks) added to its master component, before its END.
pub fn with_master_alarms(ics: &str, alarms: &[String]) -> String {
    let (mut depth, mut rid, mut done, mut out) = (0usize, false, false, Vec::new());
    for l in ics.split('\n').map(|l| l.trim_end_matches('\r')) {
        let up = l.to_ascii_uppercase();
        if up.starts_with("BEGIN:") {
            depth += 1;
            if depth == 2 {
                rid = false;
            }
        } else if depth == 2 && up.starts_with("RECURRENCE-ID") {
            rid = true;
        } else if up.starts_with("END:") {
            if depth == 2 && !rid && !done && (up == "END:VEVENT" || up == "END:VTODO") {
                out.extend(alarms.iter().cloned());
                done = true;
            }
            depth = depth.saturating_sub(1);
        }
        out.push(l.to_string());
    }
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
