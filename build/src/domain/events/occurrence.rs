//! One occurrence of a series on its own (the editor's "only this one", `?at=` / `occurrence`), and what a change of
//! the whole series does to the occurrences changed on their own (RFC 5545 RECURRENCE-ID overrides, as Outlook keeps
//! them: tied to the series).
//! - Read ([`occurrence_object`]): its override, else the master at that instance without its rule — a standalone
//!   event, read like any other (`detail_of`).
//! - Write ([`put_override`]): the override of that instance, RECURRENCE-ID in the master's DTSTART form (`rid_form`).
//! - Delete ([`exclude_ics`]): an EXDATE in the master's DTSTART form; its override goes.
//! - A series save ([`merge_overrides`]): per field, an override that still has the old series' value takes the new
//!   one, one that differs keeps its own; its time follows the series' start (wall clock) unless it was moved on its
//!   own. An override whose instance the new series no longer has is lost — the editor asks first (`ConfirmSeries`).

use super::*;

/// The RECURRENCE-ID (an instant, `When::instant`) of the occurrence that starts at `at` in the user's zone: an override
/// first (by its own start, without expanding), else as the expansion runs the rule around `at` (a THISANDFUTURE
/// shift included: `ical::each_occurrence`).
pub(super) fn occurrence_rid(main: &caldata::IcalEvent, overrides: &[caldata::IcalEvent], at: NaiveDateTime, tz: chrono_tz::Tz) -> Option<When> {
    let rid_of = |e: &caldata::IcalEvent| ical::prop(e, "RECURRENCE-ID").and_then(|r| When::parse(&r.value).map(|w| w.instant(r.params.get_param("TZID").and_then(ical::tzid_zone))));
    match overrides.iter().find(|o| ical::local(&o.dtstart.0, tz).0 == at) {
        Some(o) => rid_of(o),
        None => {
            let (ws, we) = (ical::to_utc(at, tz) - Duration::days(1), ical::to_utc(at, tz) + Duration::days(1));
            ical::expand_recurrence(main, Some(ws), Some(we), overrides).iter().find(|e| ical::local(&e.dtstart.0, tz).0 == at).and_then(rid_of)
        }
    }
}

fn is_event(b: &Block) -> bool {
    b.first().is_some_and(|l| l == "BEGIN:VEVENT")
}

/// The RECURRENCE-ID instant of a VEVENT block; None for the master.
pub(super) fn block_rid(b: &Block) -> Option<When> {
    top(b, "RECURRENCE-ID").and_then(|l| When::parse(head_value(l).1).map(|w| w.instant(tzid_of(l))))
}

/// The object's VCALENDAR lines and VTIMEZONEs around one VEVENT block: a standalone event.
fn standalone(parts: &[Result<Block, String>], ev: Block) -> String {
    let mut out: Vec<Result<Block, String>> = vec![];
    let mut put = Some(ev);
    for p in parts {
        match p {
            Ok(b) if is_event(b) => {
                if let Some(e) = put.take() {
                    out.push(Ok(e));
                }
            }
            Ok(b) if b.first().is_some_and(|l| l.starts_with("BEGIN:VTIMEZONE")) => out.push(Ok(b.clone())),
            Ok(_) => {}
            Err(l) => {
                if l == "END:VCALENDAR"
                    && let Some(e) = put.take()
                {
                    out.push(Ok(e));
                }
                out.push(Err(l.clone()));
            }
        }
    }
    render(&out)
}

/// The occurrence `rid` of the stored object as a standalone event (module doc), without RECURRENCE-ID.
pub(super) fn occurrence_ics(ics: &str, rid: When, dur: Duration, tz: chrono_tz::Tz) -> AppResult<String> {
    let parts = blocks(ics);
    let events: Vec<&Block> = parts.iter().filter_map(|p| p.as_ref().ok()).filter(|b| is_event(b)).collect();
    let ev = match events.iter().find(|b| block_rid(b) == Some(rid)) {
        Some(o) => (*o).clone(),
        None => {
            let master = events.iter().find(|b| block_rid(b).is_none()).ok_or(AppError::NotFound)?;
            // made by a THISANDFUTURE override: that one's lines, shift and length, as the views show it
            match template_of(ics, &parts, rid) {
                Some((base, shift, len)) => new_override_from(master, &base, rid, 0, (shift, len.unwrap_or_default()), tz)?,
                None => new_override(master, rid, 0, dur, tz)?,
            }
        }
    };
    let mut depth = 0;
    let ev: Block = ev
        .into_iter()
        .filter(|l| {
            if l.starts_with("BEGIN:") {
                depth += 1;
            }
            let keep = !(depth == 1 && prop_name(l) == "RECURRENCE-ID");
            if l.starts_with("END:") {
                depth -= 1;
            }
            keep
        })
        .collect();
    Ok(standalone(&parts, ev))
}

/// The occurrence that starts at `at` (user's zone) as a standalone object, and its RECURRENCE-ID instant.
pub fn occurrence_object(obj: &CalendarObject, at: NaiveDateTime, tz: chrono_tz::Tz) -> AppResult<(CalendarObject, When)> {
    let CalendarInnerData::Event(main, overrides) = obj.get_inner().get_inner() else {
        return Err(AppError::NotFound);
    };
    if !ical::has_rules(main) {
        return Err(AppError::conflict("err-changed-event"));
    }
    let rid = occurrence_rid(main, overrides, at, tz).ok_or(AppError::conflict("err-changed-event"))?;
    let ics = occurrence_ics(&obj.get_ics(), rid, main.get_effective_duration().unwrap_or_default(), tz)?;
    Ok((CalendarObject::import(&ics, None)?, rid))
}

/// The VTIMEZONE of `tz` as block lines, unless the object has one for it already.
fn missing_vtimezone(parts: &[Result<Block, String>], tz: chrono_tz::Tz) -> Option<Block> {
    let have = parts.iter().filter_map(|p| p.as_ref().ok()).any(|b| b.first().is_some_and(|l| l.starts_with("BEGIN:VTIMEZONE")) && b.iter().any(|l| prop_name(l) == "TZID" && head_value(l).1.trim() == tz.name()));
    if have {
        return None;
    }
    ical::vtimezone(tz.name()).map(|v| unfold(&v.replace("\r\n", "\n")).into_iter().filter(|l| !l.is_empty()).collect())
}

/// Whether an override block carries RANGE=THISANDFUTURE (RFC 5545 §3.2.13): it makes the occurrences after it too.
fn this_and_future(b: &Block) -> bool {
    top(b, "RECURRENCE-ID").is_some_and(|l| ical::split_line(l).1.iter().any(|(k, v)| k == "RANGE" && v.eq_ignore_ascii_case("THISANDFUTURE")))
}

/// The THISANDFUTURE override at `rid` about to become a one-off (`put_override`) or to go (`exclude_ics`): what it
/// gives the occurrences after it moves to the next one the rule makes that has no override of its own — its lines,
/// shift and length (`template_of`, `new_override_from`), RECURRENCE-ID with RANGE=THISANDFUTURE — so they look as
/// before (test `it::api_events::this_one_alone_of_a_this_and_future_override_keeps_its_followers`). None: no such
/// override at `rid`, or a later THISANDFUTURE override or the series' end comes first.
fn handed_on_template(ics: &str, parts: &[Result<Block, String>], rid: When, tz: chrono_tz::Tz) -> AppResult<Option<Block>> {
    let evs: Vec<&Block> = parts.iter().filter_map(|p| p.as_ref().ok()).filter(|b| is_event(b)).collect();
    if !evs.iter().any(|b| block_rid(b) == Some(rid) && this_and_future(b)) {
        return Ok(None);
    }
    let master = evs.iter().find(|b| block_rid(b).is_none()).ok_or(AppError::NotFound)?;
    let obj = CalendarObject::import(ics, None)?;
    let CalendarInnerData::Event(main, _) = obj.get_inner().get_inner() else { return Err(AppError::NotFound) };
    // caldata reads floating and whole-day values at UTC (as `template_of`)
    let at = match rid {
        When::Date(d) => d.and_time(chrono::NaiveTime::MIN).and_utc(),
        When::Local(t) | When::Utc(t) => t.and_utc(),
    };
    let rid_of = |e: &caldata::IcalEvent| ical::prop(e, "RECURRENCE-ID").and_then(|r| When::parse(&r.value).map(|w| w.instant(r.params.get_param("TZID").and_then(ical::tzid_zone))));
    let at_of = |w: When| match w {
        When::Date(d) => d.and_time(chrono::NaiveTime::MIN).and_utc(),
        When::Local(t) | When::Utc(t) => t.and_utc(),
    };
    // the rule's occurrences after `rid` (EXDATEs left out), in order, until one is free
    let mut next = None;
    for e in ical::expand_recurrence(main, Some(at), None, &[]) {
        let Some(r) = rid_of(&e).filter(|r| at_of(*r) > at) else { continue };
        match evs.iter().find(|b| block_rid(b) == Some(r)) {
            Some(b) if this_and_future(b) => return Ok(None),
            Some(_) => {}
            None => {
                next = Some(r);
                break;
            }
        }
    }
    let Some(next) = next else { return Ok(None) };
    let Some((base, shift, len)) = template_of(ics, parts, next) else { return Ok(None) };
    let mut depth = 0;
    let out = new_override_from(master, &base, next, 0, (shift, len.unwrap_or_default()), tz)?
        .into_iter()
        .map(|l| {
            if l.starts_with("BEGIN:") {
                depth += 1;
            }
            let l = if depth == 1 && prop_name(&l) == "RECURRENCE-ID" { l.replacen("RECURRENCE-ID", "RECURRENCE-ID;RANGE=THISANDFUTURE", 1) } else { l };
            if l.starts_with("END:") {
                depth -= 1;
            }
            l
        })
        .collect();
    Ok(Some(out))
}

/// The stored object with the occurrence `rid`'s override set to the VEVENT `lines` (without BEGIN/END, without
/// RECURRENCE-ID: written here in the master's DTSTART form): an existing override replaced, else one added after the
/// master. `tz`: the zone the lines' TZIDs name (its VTIMEZONE is added when missing); None for whole days, UTC, floating.
/// A THISANDFUTURE override replaced hands what it gives the later occurrences on (`handed_on_template`; `user_tz`: the
/// writer's zone).
pub(super) fn put_override(ics: &str, rid: When, lines: Vec<String>, tz: Option<chrono_tz::Tz>, user_tz: chrono_tz::Tz) -> AppResult<String> {
    let mut parts = blocks(ics);
    let handed = handed_on_template(ics, &parts, rid, user_tz)?;
    let at = parts.iter().position(|p| p.as_ref().is_ok_and(|b| is_event(b) && block_rid(b).is_none())).ok_or(AppError::NotFound)?;
    let Ok(master) = &parts[at] else { return Err(AppError::NotFound) };
    let (tail, r) = rid_form(master, rid)?;
    let mut ev: Block = vec!["BEGIN:VEVENT".into()];
    for l in lines.into_iter().filter(|l| prop_name(l) != "RECURRENCE-ID") {
        let uid = prop_name(&l) == "UID";
        ev.push(l);
        if uid {
            ev.push(format!("RECURRENCE-ID{tail}:{}", r.fmt()));
        }
    }
    ev.push("END:VEVENT".into());
    match parts.iter().position(|p| p.as_ref().is_ok_and(|b| is_event(b) && block_rid(b) == Some(rid))) {
        Some(i) => {
            parts[i] = Ok(ev);
            if let Some(h) = handed {
                parts.insert(i + 1, Ok(h));
            }
        }
        None => parts.insert(at + 1, Ok(ev)),
    }
    if let Some(v) = tz.and_then(|z| missing_vtimezone(&parts, z)) {
        let first = parts.iter().position(|p| p.as_ref().is_ok_and(is_event)).unwrap_or(at);
        parts.insert(first, Ok(v));
    }
    Ok(render(&parts))
}

/// The stored object without the occurrence `rid`: an EXDATE in the master's DTSTART form (SEQUENCE, DTSTAMP renewed),
/// its override removed.
pub fn exclude_ics(ics: &str, rid: When, tz: chrono_tz::Tz) -> AppResult<String> {
    let mut parts = blocks(ics);
    // a THISANDFUTURE override that goes hands what it gives the later occurrences on (`handed_on_template`)
    let handed = handed_on_template(ics, &parts, rid, tz)?;
    parts.retain(|p| !p.as_ref().is_ok_and(|b| is_event(b) && block_rid(b) == Some(rid)));
    let at = parts.iter().position(|p| p.as_ref().is_ok_and(|b| is_event(b) && block_rid(b).is_none())).ok_or(AppError::NotFound)?;
    let Ok(master) = &parts[at] else { return Err(AppError::NotFound) };
    let (tail, r) = rid_form(master, rid)?;
    let mut m = master.clone();
    let end = m.iter().position(|l| l.starts_with("BEGIN:VALARM") || l == "END:VEVENT").unwrap_or(m.len());
    m.insert(end, format!("EXDATE{tail}:{}", r.fmt()));
    parts[at] = Ok(shift_block(&m, 0, false, tz)?);
    if let Some(h) = handed {
        parts.insert(at + 1, Ok(h));
    }
    Ok(render(&parts))
}

/// Whether a series has no occurrence left (every date excluded or cut off): it is then deleted, not kept as an empty
/// object no view shows (`delete_occurrence`, `delete_following`, `update_following`). The expansion stops at
/// `ical::EXPAND_CAP` occurrences, so an endless rule costs no more.
pub fn no_occurrence_left(obj: &CalendarObject) -> bool {
    match obj.get_inner().get_inner() {
        CalendarInnerData::Event(main, overrides) => ical::expand_recurrence(main, None, None, overrides).is_empty(),
        _ => false,
    }
}

/// The local start (user's zone) of the instance a RECURRENCE-ID instant names.
pub(super) fn rid_local(rid: When, tz: chrono_tz::Tz) -> NaiveDateTime {
    match rid {
        When::Date(d) => d.and_time(chrono::NaiveTime::MIN),
        When::Local(t) => t,
        When::Utc(t) => tz.from_utc_datetime(&t).naive_local(),
    }
}

/// [`rid_local`] of an override's RECURRENCE-ID line `l` (`rid`: its `block_rid`): a TZID `ical::tzid_zone` cannot map
/// (a VTIMEZONE known only by its X-LIC-LOCATION), which `block_rid` reads as a wall clock in `tz`, as caldata resolved it
/// with the object's own VTIMEZONE (`parsed`: the object's overrides) — as the views place it.
fn rid_local_parsed(l: &str, rid: When, parsed: &[caldata::IcalEvent], tz: chrono_tz::Tz) -> NaiveDateTime {
    let zone = ical::split_line(l).1.into_iter().find(|(k, _)| k == "TZID").map(|(_, v)| v);
    let Some(zone) = zone.filter(|z| ical::tzid_zone(z).is_none()) else { return rid_local(rid, tz) };
    let value = head_value(l).1;
    parsed.iter().find(|o| ical::prop(*o, "RECURRENCE-ID").is_some_and(|p| p.value == value && p.params.get_param("TZID").is_some_and(|z| z.trim_matches('"') == zone))).and_then(|o| o.recurid.as_ref()).map(|r| ical::local(&r.0, tz).0).unwrap_or_else(|| rid_local(rid, tz))
}

/// The local start (user's zone) a value of a date line names (its TZID, else floating / UTC / whole day).
pub(super) fn when_local(w: When, tzid: Option<chrono_tz::Tz>, tz: chrono_tz::Tz) -> NaiveDateTime {
    rid_local(w.instant(tzid), tz)
}

/// The master block of a stored object without its EXDATEs, alone: its rule's occurrences before any exception.
fn rule_only(ics: &str) -> AppResult<CalendarObject> {
    let parts = blocks(ics);
    let master = parts.iter().filter_map(|p| p.as_ref().ok()).find(|b| is_event(b) && block_rid(b).is_none()).ok_or(AppError::NotFound)?;
    let mut depth = 0;
    let m: Block = master
        .iter()
        .filter(|l| {
            if l.starts_with("BEGIN:") {
                depth += 1;
            }
            let keep = !(depth == 1 && matches!(prop_name(l).as_str(), "EXDATE" | "EXRULE"));
            if l.starts_with("END:") {
                depth -= 1;
            }
            keep
        })
        .cloned()
        .collect();
    Ok(CalendarObject::import(&standalone(&parts, m), None)?)
}

/// The local starts of the rule's occurrences (EXDATEs ignored) from the series' start up to `to`.
fn rule_starts(ics: &str, first: NaiveDateTime, to: NaiveDateTime, tz: chrono_tz::Tz) -> AppResult<Vec<NaiveDateTime>> {
    let obj = rule_only(ics)?;
    let CalendarInnerData::Event(main, _) = obj.get_inner().get_inner() else {
        return Err(AppError::NotFound);
    };
    Ok(ical::expand_recurrence(main, Some(ical::to_utc(first, tz) - Duration::days(1)), Some(ical::to_utc(to, tz) + Duration::days(1)), &[]).iter().map(|e| ical::local(&e.dtstart.0, tz).0).filter(|t| *t <= to).collect())
}

/// Where "this and all following" splits the series for the occurrence that starts at `at` (as the views show it): its
/// instance's own start (a moved occurrence splits where the rule put it).
pub fn split_point(obj: &CalendarObject, at: NaiveDateTime, tz: chrono_tz::Tz) -> AppResult<NaiveDateTime> {
    let CalendarInnerData::Event(main, overrides) = obj.get_inner().get_inner() else {
        return Err(AppError::NotFound);
    };
    if !ical::has_rules(main) {
        return Err(AppError::conflict("err-changed-event"));
    }
    occurrence_rid(main, overrides, at, tz).map(|r| rid_local(r, tz)).ok_or(AppError::conflict("err-changed-event"))
}

/// The occurrence at the rule date `split` as the series from there on continues it, when a THISANDFUTURE override
/// makes it (`template_of`, one at `split` itself included: RFC 5545 §3.8.4.4): that override's lines, shifted and
/// lasting as it does (`new_override_from`, as the views show it), as a standalone event; None: the master makes it.
pub(super) fn following_template(ics: &str, split: NaiveDateTime, tz: chrono_tz::Tz) -> AppResult<Option<String>> {
    let parts = blocks(ics);
    let master = parts.iter().filter_map(|p| p.as_ref().ok()).find(|b| is_event(b) && block_rid(b).is_none()).ok_or(AppError::NotFound)?;
    // the instant of the rule date in the master's form (`block_rid`: a whole day, a floating wall clock, else UTC)
    let rid = match top(master, "DTSTART").map(|l| (When::parse(head_value(l).1), ical::split_line(l).1.iter().any(|(k, _)| k == "TZID"))) {
        Some((Some(When::Date(_)), _)) => When::Date(split.date()),
        Some((Some(When::Local(_)), false)) => When::Local(split),
        _ => When::Utc(ical::to_utc(split, tz).naive_utc()),
    };
    // `template_of` takes the override strictly before (its own occurrence is the override itself); one second later
    // takes one at `split` too, and no other: rule dates are whole seconds apart (RFC 5545 §3.3.5)
    let sec = Duration::seconds(1);
    let probe = match rid {
        When::Date(d) => When::Local(d.and_time(chrono::NaiveTime::MIN) + sec),
        When::Local(t) => When::Local(t + sec),
        When::Utc(t) => When::Utc(t + sec),
    };
    let Some((base, shift, len)) = template_of(ics, &parts, probe) else { return Ok(None) };
    let mut depth = 0;
    let ev: Block = new_override_from(master, &base, rid, 0, (shift, len.unwrap_or_default()), tz)?
        .into_iter()
        .filter(|l| {
            if l.starts_with("BEGIN:") {
                depth += 1;
            }
            let keep = !(depth == 1 && prop_name(l) == "RECURRENCE-ID");
            if l.starts_with("END:") {
                depth -= 1;
            }
            keep
        })
        .collect();
    Ok(Some(standalone(&parts, ev)))
}

/// [`following_template`] read as the editor reads an event (`detail_of`), with its standalone text; None: the master
/// makes the occurrence at `split`.
pub(super) fn following_template_detail(obj: &CalendarObject, auth: &crate::state::Authorized, object_id: &str, split: NaiveDateTime, tz: chrono_tz::Tz, read_only: bool) -> AppResult<Option<(EventDetail, String)>> {
    let Some(ics) = following_template(&obj.get_ics(), split, tz)? else { return Ok(None) };
    let d = detail_of(&CalendarObject::import(&ics, None)?, auth, object_id, tz, read_only)?;
    Ok(Some((d, ics)))
}

/// The series from `split` on, as the editor reads it to change "this and all following": the series' values (`d`),
/// or those of the THISANDFUTURE override that makes the occurrence at `split` (`template`:
/// `following_template_detail`, its start and length included) — what the views show from there; its start moved to
/// `split`, a COUNT reduced by the occurrences before it, the exceptions and extra dates from it on — with a template,
/// moved by its shift as the views show their occurrences (`moved_like_template`).
pub(super) fn following_detail(obj: &CalendarObject, mut d: EventDetail, template: Option<EventDetail>, split: NaiveDateTime, tz: chrono_tz::Tz) -> AppResult<EventDetail> {
    let len = d.end - d.start;
    let before = rule_starts(&obj.get_ics(), d.start, split, tz)?.into_iter().filter(|t| *t < split).count();
    d.rrule = d.rrule.map(|r| {
        r.split(';')
            .map(|p| match p.strip_prefix("COUNT=").and_then(|n| n.parse::<usize>().ok()) {
                Some(n) => format!("COUNT={}", n.saturating_sub(before).max(1)),
                None => p.to_string(),
            })
            .collect::<Vec<_>>()
            .join(";")
    });
    let from = |v: &String| v.as_str() >= &split.format(if v.len() == 10 { "%Y-%m-%d" } else { "%Y-%m-%dT%H:%M:%S" }).to_string()[..];
    d.exdates.retain(from);
    d.rdates.retain(from);
    (d.start, d.end, d.following) = (split, split + len, Some(split));
    let Some(t) = template else { return Ok(d) };
    // the rule, the exceptions and the extra dates where the template puts their occurrences, beside its start: the new
    // series starts there without the template, and the editor sends the lists back moved by as much as that start
    // (strip.js `rrDates`). A rule turned a day with it (BYDAY/BYMONTHDAY/BYMONTH, `shift_rrule`), UNTIL by the whole
    // shift; one that cannot follow a day's move keeps all three as stored. Saved unchanged, the views stay as they
    // were (tests `it::api_events::a_split_saved_unchanged_shows_what_it_showed`,
    // `it::api_events::a_split_after_a_this_and_future_override_keeps_its_exceptions`)
    if d.all_day == t.all_day && t.start != split {
        let form = TimeForm::of(&split_ics(&obj.get_ics()).0.props, tz);
        let rule = match d.rrule.as_deref() {
            Some(r) => moved_rule(r, (split, t.start), d.all_day, form, tz).map(Some),
            None => Some(None),
        };
        if let Some(rule) = rule {
            d.rrule_until = rule.as_deref().and_then(|r| rrule_until_local(r, tz));
            d.rrule = rule;
            d.exdates = moved_like_template(&d.exdates, (split, t.start), d.all_day, form, tz);
            d.rdates = moved_like_template(&d.rdates, (split, t.start), d.all_day, form, tz);
        }
    }
    // the occurrence's own values; the series' rule, exceptions, version and where it lives stay
    Ok(EventDetail { principal: d.principal, cal_id: d.cal_id, object_id: d.object_id, uid: d.uid, rrule: d.rrule, rrule_until: d.rrule_until, exdates: d.exdates, rdates: d.rdates, class_overrides: d.class_overrides, etag: d.etag, has_overrides: d.has_overrides, occurrence: d.occurrence, following: d.following, timezone: d.timezone, form: d.form, read_only: d.read_only, ..t })
}

/// `t`, a wall clock in `tz`, on the wall clock of the series' `form` (`TimeForm`).
pub(super) fn series_wall(t: NaiveDateTime, form: TimeForm, tz: chrono_tz::Tz) -> NaiveDateTime {
    match form {
        TimeForm::Zone(z) => ical::to_utc(t, tz).with_timezone(&z).naive_local(),
        TimeForm::Utc => ical::to_utc(t, tz).naive_utc(),
        TimeForm::Floating => t,
    }
}

/// A wall clock of the series' `form` as UTC: a time a DST change skips takes the offset before the gap, as the views
/// place a shifted occurrence there (`ical::expand` `wall`, `ical::wall_to_utc`); floating: None.
pub(super) fn series_instant(w: NaiveDateTime, form: TimeForm) -> Option<chrono::DateTime<chrono::Utc>> {
    match form {
        TimeForm::Zone(z) => ical::wall_to_utc(w, z),
        TimeForm::Utc => Some(chrono::Utc.from_utc_datetime(&w)),
        TimeForm::Floating => None,
    }
}

/// EXDATE/RDATE values as the editor reads them (wall clocks in `tz`, a whole day as its date) moved as a THISANDFUTURE
/// template moves the occurrences of their rule dates (`ical::expand` `generated`): the shift `from` → `to` (rule date →
/// the template's start) taken and added on the wall clock of the series' `form` (`shift_of`), whole days on a
/// whole-day series. A date on a timed series and a date-time on a whole-day one stay as they are.
pub(super) fn moved_like_template(values: &[String], (from, to): (NaiveDateTime, NaiveDateTime), all_day: bool, form: TimeForm, tz: chrono_tz::Tz) -> Vec<String> {
    let wall = |t: NaiveDateTime| series_wall(t, form, tz);
    let back = |w: NaiveDateTime| series_instant(w, form).map_or(w, |u| u.with_timezone(&tz).naive_local());
    let (shift, days) = (wall(to) - wall(from), Duration::days((to.date() - from.date()).num_days()));
    let one = |v: &str| -> Option<String> {
        if all_day {
            return NaiveDate::parse_from_str(v, "%Y-%m-%d").ok()?.checked_add_signed(days).map(|d| d.format("%Y-%m-%d").to_string());
        }
        let t = NaiveDateTime::parse_from_str(v, "%Y-%m-%dT%H:%M:%S").ok()?;
        Some(back(wall(t).checked_add_signed(shift)?).format("%Y-%m-%dT%H:%M:%S").to_string())
    };
    values.iter().map(|v| one(v).unwrap_or_else(|| v.clone())).collect()
}

/// The RRULE of the series from a split on, turned as a THISANDFUTURE template moves its rule dates `from` → `to`
/// (`moved_like_template`): the parts that name a day follow the days the start moved on the series' wall clock
/// (`shift_rrule`; a monthly "3rd Friday" a day later is the new day's "nth Saturday"), UNTIL moves by the whole shift
/// (a rule date at or before it stays at or before it), BYHOUR/BYMINUTE/BYSECOND by the time of day it moved
/// (`moved_times`). None: a part cannot follow the move (`shift_rrule` or `moved_times` refuses it), or UNTIL leaves the
/// dates a calendar keeps.
pub(super) fn moved_rule(rule: &str, (from, to): (NaiveDateTime, NaiveDateTime), all_day: bool, form: TimeForm, tz: chrono_tz::Tz) -> Option<String> {
    let (wf, wt) = if all_day { (from, to) } else { (series_wall(from, form, tz), series_wall(to, form, tz)) };
    let (shift, days) = (wt - wf, (wt.date() - wf.date()).num_days());
    let turned = if days == 0 { ical::rrule_canon(rule) } else { shift_rrule(rule, days, wf.date(), wt.date(), tz).ok()? };
    let turned = moved_times(&turned, wf, wt)?;
    let Some(until) = ical::rrule_canon(rule).split(';').find_map(|p| p.strip_prefix("UNTIL=").map(str::to_string)) else { return Some(turned) };
    let moved = match When::parse(&until)? {
        When::Date(d) => When::Date(d.checked_add_signed(Duration::days(days))?),
        When::Local(t) => When::Local(t.checked_add_signed(shift)?),
        When::Utc(t) => {
            let w = match form { TimeForm::Zone(z) => chrono::Utc.from_utc_datetime(&t).with_timezone(&z).naive_local(), _ => t }.checked_add_signed(shift)?;
            When::Utc(series_instant(w, form).map_or(w, |u| u.naive_utc()))
        }
    };
    let day = match moved { When::Date(d) => d, When::Local(t) | When::Utc(t) => t.date() };
    ical::write_date_ok(day).then(|| turned.split(';').map(|p| if p.starts_with("UNTIL=") { format!("UNTIL={}", moved.fmt()) } else { p.to_string() }).collect::<Vec<_>>().join(";"))
}

/// `rule` with its BYHOUR/BYMINUTE/BYSECOND moved by the time of day its start moved `from` → `to` (wall clocks of the
/// series): every time of day the parts make (a missing part: the start's own value) moved by that much must stay on
/// its day and the moved times must again be every combination of the moved parts, a missing part keeping the new
/// start's value — else None (9:30 and 15:30 an hour later are 10:30 and 16:30: BYHOUR=10,16; 23:00 two hours later
/// leaves its day; 9:00 and 9:45 half an hour later need two hours with different minutes). A sub-daily frequency
/// with such a part and a moved time: None (its hours or minutes come from the start's steps, not the parts). Without
/// such parts or a moved time: as it is.
pub(super) fn moved_times(rule: &str, from: NaiveDateTime, to: NaiveDateTime) -> Option<String> {
    use chrono::Timelike;
    let delta = (to.time() - from.time()).num_seconds();
    let parts: Vec<(&str, &str)> = rule.split(';').filter(|p| !p.is_empty()).map(|p| p.split_once('=').unwrap_or((p, ""))).collect();
    let get = |k: &str| parts.iter().find(|(n, _)| *n == k).map(|(_, v)| *v);
    let keys = ["BYHOUR", "BYMINUTE", "BYSECOND"];
    if delta == 0 || keys.iter().all(|k| get(k).is_none()) {
        return Some(rule.to_string());
    }
    if matches!(get("FREQ"), Some("HOURLY" | "MINUTELY" | "SECONDLY")) {
        return None;
    }
    let set = |k: &str, own: u32| -> Option<Vec<i64>> {
        match get(k) {
            Some(v) => v.split(',').map(|x| x.trim().parse::<i64>().ok()).collect(),
            None => Some(vec![own as i64]),
        }
    };
    let (hs, ms, ss) = (set("BYHOUR", from.hour())?, set("BYMINUTE", from.minute())?, set("BYSECOND", from.second())?);
    let mut moved = std::collections::BTreeSet::new();
    for h in &hs {
        for m in &ms {
            for s in &ss {
                let t = h * 3600 + m * 60 + s + delta;
                if !(0..86_400).contains(&t) {
                    return None;
                }
                moved.insert(t);
            }
        }
    }
    let of = |f: fn(i64) -> i64| moved.iter().map(|t| f(*t)).collect::<std::collections::BTreeSet<i64>>();
    let (nh, nm, ns) = (of(|t| t / 3600), of(|t| t / 60 % 60), of(|t| t % 60));
    if nh.len() * nm.len() * ns.len() != moved.len() {
        return None;
    }
    let own = [to.hour() as i64, to.minute() as i64, to.second() as i64];
    let mut out = vec![];
    for (k, v) in &parts {
        let i = keys.iter().position(|x| x == k);
        let new = match i {
            Some(0) => &nh,
            Some(1) => &nm,
            Some(2) => &ns,
            _ => {
                out.push(format!("{k}={v}"));
                continue;
            }
        };
        out.push(format!("{k}={}", new.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")));
    }
    // a part the rule leaves out takes the new start's value: it must be the only one left
    for (i, (k, new)) in keys.iter().zip([&nh, &nm, &ns]).enumerate() {
        if get(k).is_none() && (new.len() != 1 || new.first() != Some(&own[i])) {
            return None;
        }
    }
    Some(out.join(";"))
}

/// The stored object ended before `split` ("this and all following"): its RRULE ends there (UNTIL in the form RFC
/// 5545 asks for its DTSTART; COUNT replaced), its EXDATEs and RDATEs from `split` on go, and so do the overrides from
/// there — handed back (folded blocks) for the series that continues.
pub(super) fn truncate_ics(ics: &str, split: NaiveDateTime, tz: chrono_tz::Tz) -> AppResult<(String, Vec<String>)> {
    let mut parts = blocks(ics);
    let mut moved = vec![];
    parts.retain(|p| match p {
        Ok(b) if is_event(b) => match top(b, "RECURRENCE-ID") {
            Some(l) if When::parse(head_value(l).1).is_some_and(|w| when_local(w, tzid_of(l), tz) >= split) => {
                moved.push(b.iter().map(|l| ical::fold(l)).collect::<Vec<_>>().join("\r\n"));
                false
            }
            _ => true,
        },
        _ => true,
    });
    let at = parts.iter().position(|p| p.as_ref().is_ok_and(|b| is_event(b) && block_rid(b).is_none())).ok_or(AppError::NotFound)?;
    let Ok(master) = &parts[at] else { return Err(AppError::NotFound) };
    let ds = top(master, "DTSTART").ok_or_else(unsupported)?;
    let until = match When::parse(head_value(ds).1).ok_or_else(unsupported)? {
        When::Date(_) => ical::fmt_date(split.date().pred_opt().ok_or(AppError::bad("err-date-range"))?),
        When::Local(_) if tzid_of(ds).is_none() => ical::fmt_dt(split - Duration::seconds(1)),
        _ => format!("{}Z", ical::fmt_dt((ical::to_utc(split, tz) - Duration::seconds(1)).naive_utc())),
    };
    let mut out: Block = vec![];
    let mut depth = 0;
    for l in master {
        if l.starts_with("BEGIN:") {
            depth += 1;
        }
        let name = prop_name(l);
        match (depth, name.as_str()) {
            (1, "RRULE") => {
                let (head, value) = head_value(l);
                let rest: Vec<&str> = value.split(';').filter(|p| !p.is_empty() && !p.starts_with("COUNT=") && !p.starts_with("UNTIL=")).collect();
                out.push(format!("{head}:{};UNTIL={until}", rest.join(";")));
            }
            (1, "EXDATE" | "RDATE") => {
                let (head, value) = head_value(l);
                let z = tzid_of(l);
                let keep: Vec<&str> = value.split(',').filter(|x| When::parse(x.split('/').next().unwrap_or(x)).is_some_and(|w| when_local(w, z, tz) < split)).collect();
                if !keep.is_empty() {
                    out.push(format!("{head}:{}", keep.join(",")));
                }
            }
            _ => out.push(l.clone()),
        }
        if l.starts_with("END:") {
            depth -= 1;
        }
    }
    parts[at] = Ok(shift_block(&out, 0, false, tz)?);
    Ok((render(&parts), moved))
}

/// Whether the rule of the stored series has an occurrence starting at `at` (EXDATEs ignored).
pub(super) fn rule_has(obj: &CalendarObject, first: NaiveDateTime, at: NaiveDateTime, tz: chrono_tz::Tz) -> AppResult<bool> {
    Ok(rule_starts(&obj.get_ics(), first, at, tz)?.contains(&at))
}

fn js<T: serde::Serialize + ?Sized>(v: &T) -> serde_json::Value {
    serde_json::to_value(v).unwrap_or_default()
}

/// A standalone event as a save input: what the editor would send for it unchanged (no rule, note untouched).
pub(super) fn input_of(d: &EventDetail, tz: chrono_tz::Tz) -> EventInput {
    EventInput {
        principal: d.principal.clone(),
        cal_id: d.cal_id.clone(),
        summary: d.summary.clone(),
        location: d.location.clone(),
        description: d.description.clone(),
        description_html: None,
        start: d.start,
        end: d.end,
        all_day: d.all_day,
        rrule: None,
        alarms: d.alarms.clone(),
        exdates: vec![],
        rdates: vec![],
        organizer: d.organizer.clone(),
        attendees: d.attendees.clone(),
        categories: d.categories.clone(),
        status: d.status.clone(),
        transp: d.transp.clone(),
        class: d.class.clone(),
        priority: d.priority,
        color: d.color.clone(),
        geo: d.geo,
        links: d.links.clone(),
        related: d.related.clone(),
        timezone: Some(tz.name().to_string()),
        confirm_visibility: true,
        confirm_alarms: true,
        occurrence: None,
        following: None,
        confirm_series: false,
    }
}

/// What a series save does to the stored overrides (module doc). `old`: the series as the editor reads it (the stored
/// master; for a split the occurrence at the split as the views show it, `following_template`), `first`: the rule date
/// of its start (the master's DTSTART; the split) — the new series' rule dates are the old ones moved by `input.start -
/// first`; `input`/`new_master`: the save and the master lines built from it; `overrides`: the stored override blocks
/// (`split_ics`), each kept verbatim unless something of it changes. Returns the blocks to store and how many were lost
/// (their instance is gone).
pub(super) fn merge_overrides(obj: &CalendarObject, auth: &crate::state::Authorized, (old, first): (&EventDetail, NaiveDateTime), input: &EventInput, new_master: &[String], tz: chrono_tz::Tz, overrides: Vec<String>) -> AppResult<(Vec<String>, usize)> {
    if overrides.is_empty() {
        return Ok((overrides, 0));
    }
    let stored = obj.get_ics();
    let parts = blocks(&stored);
    let CalendarInnerData::Event(_, stored_ovs) = obj.get_inner().get_inner() else {
        return Err(AppError::NotFound);
    };
    // the stored VTIMEZONEs too: a master kept in a zone no Olson name matches (Outlook's `W. Europe Standard Time`,
    // `rewritten`) names its own block (it/interop.rs `an_outlook_series_with_an_override_saves`)
    let new_obj = CalendarObject::import(&ical::assemble(vtimezones_for(new_master, &[], Some(&stored)), "VEVENT", new_master.to_vec(), &[]), None)?;
    let CalendarInnerData::Event(new_main, _) = new_obj.get_inner().get_inner() else {
        return Err(AppError::NotFound);
    };
    let master_block: Block = std::iter::once("BEGIN:VEVENT".to_string()).chain(new_master.iter().cloned()).chain(std::iter::once("END:VEVENT".to_string())).collect();
    let uid = new_main.get_uid().to_string();
    // the master's DTSTART as stored: kept as it was, the stored RECURRENCE-IDs still match it
    let stored_start = parts.iter().filter_map(|p| p.as_ref().ok()).find(|b| is_event(b) && block_rid(b).is_none()).and_then(|m| top(m, "DTSTART"));
    let start_kept = stored_start.is_some() && stored_start == top(&master_block, "DTSTART");
    // `old` shows its start `shift` after its rule date (a THISANDFUTURE override's shift for a split; else none)
    let (delta, shift) = (input.start - first, old.start - first);
    let (old_len, new_len) = (old.end - old.start, input.end - input.start);
    let plain = |a: &[Alarm]| a.iter().map(|x| js(&Alarm { idx: None, ..x.clone() })).collect::<Vec<_>>();
    // a block kept as stored, under the new master's UID: a split's new series has a UID of its own (`update_following`),
    // and RustiCal refuses an object whose components differ in it ("Differing UIDs inside a calendar object")
    let kept = |text: String, b: &Block| -> String {
        if top(b, "UID").is_none_or(|l| head_value(l).1 == uid) {
            return text;
        }
        let mut depth = 0;
        let mut lines = vec![];
        for l in b {
            if l.starts_with("BEGIN:") {
                depth += 1;
            }
            lines.push(if depth == 1 && prop_name(l) == "UID" { ical::fold(&format!("UID:{uid}")) } else { ical::fold(l) });
            if l.starts_with("END:") {
                depth -= 1;
            }
        }
        lines.join("\r\n")
    };
    let (mut out, mut lost) = (vec![], 0usize);
    for text in overrides {
        let b: Block = unfold(&text.replace("\r\n", "\n")).into_iter().filter(|l| !l.is_empty()).collect();
        let Some(rid) = block_rid(&b) else {
            out.push(kept(text, &b));
            continue;
        };
        // a whole-day series turned timed or back: no instance keeps its RECURRENCE-ID form
        if input.all_day != old.all_day {
            lost += 1;
            continue;
        }
        let rid_line_stored = top(&b, "RECURRENCE-ID").cloned().unwrap_or_default();
        let was = rid_local_parsed(&rid_line_stored, rid, stored_ovs, tz);
        let now = was + delta;
        let (ws, we) = (ical::to_utc(now, tz) - Duration::days(1), ical::to_utc(now, tz) + Duration::days(1));
        if !ical::expand_recurrence(new_main, Some(ws), Some(we), &[]).iter().any(|e| ical::local(&e.dtstart.0, tz).0 == now) {
            lost += 1;
            continue;
        }
        let mut depth = 0;
        let ev: Block = b
            .iter()
            .filter(|l| {
                if l.starts_with("BEGIN:") {
                    depth += 1;
                }
                let keep = !(depth == 1 && prop_name(l) == "RECURRENCE-ID");
                if l.starts_with("END:") {
                    depth -= 1;
                }
                keep
            })
            .cloned()
            .collect();
        let one = CalendarObject::import(&standalone(&parts, ev), None)?;
        let d = detail_of(&one, auth, &old.object_id, tz, false)?;
        let mut m = input_of(&d, tz);
        let mut changed = false;
        // a field the occurrence still shares with the old series takes the new series' value
        macro_rules! follow {
            ($($f:ident),*) => { $( if js(&d.$f) == js(&old.$f) { changed |= js(&input.$f) != js(&d.$f); m.$f = input.$f.clone(); } )* };
        }
        follow!(summary, location, categories, status, transp, class, priority, color, geo, links, related, organizer, attendees);
        if d.description == old.description && js(&d.description_rich) == js(&old.description_rich) && (input.description != d.description || input.description_html.is_some()) {
            changed = true;
            (m.description, m.description_html) = (input.description.clone(), input.description_html.clone());
        }
        // reminders compared without their index into the stored blocks (each block has its own); followed ones are new
        if plain(&d.alarms) == plain(&old.alarms) && plain(&input.alarms) != plain(&d.alarms) {
            changed = true;
            m.alarms = input.alarms.iter().map(|x| Alarm { idx: None, ..x.clone() }).collect();
        }
        // its time follows the series unless it was moved (or lengthened) on its own
        if !(d.all_day != old.all_day || d.start != was + shift || d.end - d.start != old_len) {
            changed |= now != d.start || new_len != old_len;
            (m.start, m.end, m.all_day) = (now, now + new_len, input.all_day);
        }
        let rid_new = if input.all_day { When::Date(now.date()) } else { When::Utc(ical::to_utc(now, tz).naive_utc()) };
        // RANGE=THISANDFUTURE stays: without it the override would change its own occurrence only, and the later ones
        // would turn back to the series' (`ical::template_at`; test `a_series_save_keeps_a_this_and_future_override`)
        let range = ical::split_line(&rid_line_stored).1.into_iter().find(|(k, _)| k == "RANGE").map(|(_, v)| format!(";RANGE={v}")).unwrap_or_default();
        let rid_line = match rid_form(&master_block, rid_new) {
            Ok((tail, r)) => format!("RECURRENCE-ID{range}{tail}:{}", r.fmt()),
            // a DTSTART `rid_form` cannot write in (a TZID no zone matches, `ical::tzid_zone`), kept as stored with the
            // instance in place: the stored RECURRENCE-ID still names it
            Err(_) if start_kept && now == was => rid_line_stored.clone(),
            Err(e) => return Err(e),
        };
        // compared as meant (parameter order, quoting: `ical::canon_line`), so one written by another client stays as it is
        if !changed && ical::canon_line(&rid_line_stored) == ical::canon_line(&rid_line) {
            out.push(kept(text, &b));
            continue;
        }
        let seq = top(&b, "SEQUENCE").and_then(|l| head_value(l).1.trim().parse::<i64>().ok()).unwrap_or(0).saturating_add(1);
        let raw = split_ics(&one.get_ics()).0;
        let mut ev: Vec<String> = vec!["BEGIN:VEVENT".into()];
        for l in build_vevent(&uid, seq, &m, tz, Some(&raw))? {
            let u = prop_name(&l) == "UID";
            ev.push(l);
            if u {
                ev.push(rid_line.clone());
            }
        }
        ev.push("END:VEVENT".into());
        out.push(ev.iter().map(|l| ical::fold(l)).collect::<Vec<_>>().join("\r\n"));
    }
    Ok((out, lost))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BER: chrono_tz::Tz = chrono_tz::Europe::Berlin;

    fn cal(body: &str) -> String {
        format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//t//EN\r\n{}\r\n{}\r\nEND:VCALENDAR\r\n", ical::vtimezone("Europe/Berlin").unwrap(), body.trim().replace('\n', "\r\n"))
    }

    /// local start and title of every occurrence in 2026, as caldata expands the object
    fn shown(ics: &str) -> Vec<String> {
        let obj = CalendarObject::import(ics, None).expect("parses");
        let CalendarInnerData::Event(main, ov) = obj.get_inner().get_inner() else { panic!("no event") };
        let (a, b) = (ical::to_utc(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap(), BER), ical::to_utc(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap(), BER));
        ical::expand_recurrence(main, Some(a), Some(b), ov).iter().map(|e| format!("{} {}", ical::local(&e.dtstart.0, BER).0.format("%m-%d %H:%M"), ical::text(e, "SUMMARY").unwrap_or_default())).collect()
    }

    fn day(d: u32) -> When {
        When::Date(NaiveDate::from_ymd_opt(2026, 10, d).unwrap())
    }

    #[test]
    fn whole_day_occurrence_alone() {
        let ics = cal("BEGIN:VEVENT\nUID:w\nDTSTAMP:20260101T000000Z\nSUMMARY:W\nDTSTART;VALUE=DATE:20261014\nDTEND;VALUE=DATE:20261015\nRRULE:FREQ=WEEKLY;COUNT=3\nEND:VEVENT");
        let one = occurrence_ics(&ics, day(21), Duration::days(1), BER).unwrap();
        let ev = &one[one.find("BEGIN:VEVENT").unwrap()..]; // the VTIMEZONE has rules of its own
        assert!(ev.contains("DTSTART;VALUE=DATE:20261021") && ev.contains("DTEND;VALUE=DATE:20261022") && !ev.contains("RRULE") && !ev.contains("RECURRENCE-ID"), "{one}");
        let lines = vec!["UID:w".into(), "DTSTAMP:20260101T000000Z".into(), "SUMMARY:W2".into(), "DTSTART;VALUE=DATE:20261021".into(), "DTEND;VALUE=DATE:20261022".into()];
        let out = put_override(&ics, day(21), lines.clone(), None, BER).unwrap();
        assert!(out.contains("RECURRENCE-ID;VALUE=DATE:20261021"), "{out}");
        assert_eq!(shown(&out), ["10-14 00:00 W", "10-21 00:00 W2", "10-28 00:00 W"]);
        // the same occurrence again: its override replaced, no second one
        let again = put_override(&out, day(21), lines, None, BER).unwrap();
        assert_eq!(again.matches("RECURRENCE-ID").count(), 1);
        // read back alone: the override, without its RECURRENCE-ID
        assert!(occurrence_ics(&again, day(21), Duration::days(1), BER).unwrap().contains("SUMMARY:W2"));
        // deleted alone: an EXDATE, the override gone
        let gone = exclude_ics(&again, day(21), BER).unwrap();
        assert!(gone.contains("EXDATE;VALUE=DATE:20261021") && !gone.contains("RECURRENCE-ID") && gone.contains("SEQUENCE:1"), "{gone}");
        assert_eq!(shown(&gone), ["10-14 00:00 W", "10-28 00:00 W"]);
    }

    /// "this and all following" ends the series before the split in its DTSTART's UNTIL form (UTC for a zone or UTC,
    /// floating, a DATE), drops the exceptions and extra dates from there and hands over the overrides from there
    #[test]
    fn truncate_ends_the_series_before_the_split() {
        let split = NaiveDate::from_ymd_opt(2026, 10, 19).unwrap().and_hms_opt(18, 0, 0).unwrap();
        for (start, until) in [
            ("DTSTART;TZID=Europe/Berlin:20261005T180000\nDTEND;TZID=Europe/Berlin:20261005T190000\nEXDATE;TZID=Europe/Berlin:20261012T180000,20261026T180000", "UNTIL=20261019T155959Z"),
            ("DTSTART:20261005T160000Z\nDTEND:20261005T170000Z", "UNTIL=20261019T155959Z"),
            ("DTSTART:20261005T180000\nDTEND:20261005T190000", "UNTIL=20261019T175959"),
        ] {
            let ics = cal(&format!("BEGIN:VEVENT\nUID:k\nDTSTAMP:20260101T000000Z\nSUMMARY:K\n{start}\nRRULE:FREQ=WEEKLY;COUNT=6\nEND:VEVENT\nBEGIN:VEVENT\nUID:k\nDTSTAMP:20260101T000000Z\nRECURRENCE-ID:20261102T170000Z\nSUMMARY:K2\nDTSTART:20261102T170000Z\nDTEND:20261102T180000Z\nEND:VEVENT"));
            let (cut, moved) = truncate_ics(&ics, split, BER).unwrap();
            assert!(cut.contains(&format!("RRULE:FREQ=WEEKLY;{until}")) && !cut.contains("COUNT"), "{start}: {cut}");
            assert_eq!(moved.len(), 1, "{start}");
            assert_eq!(shown(&cut).len(), if start.contains("EXDATE") { 1 } else { 2 }, "{start}: {cut}");
            if start.contains("EXDATE") {
                assert!(cut.contains("EXDATE;TZID=Europe/Berlin:20261012T180000\r\n"), "{cut}");
            }
        }
        let day = cal("BEGIN:VEVENT\nUID:d\nDTSTAMP:20260101T000000Z\nSUMMARY:D\nDTSTART;VALUE=DATE:20261005\nDTEND;VALUE=DATE:20261006\nRRULE:FREQ=WEEKLY\nRDATE;VALUE=DATE:20261007,20261030\nEND:VEVENT");
        let (cut, _) = truncate_ics(&day, split.date().and_time(chrono::NaiveTime::MIN), BER).unwrap();
        assert!(cut.contains("RRULE:FREQ=WEEKLY;UNTIL=20261018") && cut.contains("RDATE;VALUE=DATE:20261007\r\n"), "{cut}");
        assert_eq!(shown(&cut), ["10-05 00:00 D", "10-07 00:00 D", "10-12 00:00 D"]);
    }

    /// the RECURRENCE-ID and EXDATE written in the master's DTSTART form (caldata matches no other): a zone, UTC,
    /// floating; an override in another zone than the object's gets its VTIMEZONE
    #[test]
    fn timed_forms_follow_the_master() {
        for (start, rid, ex) in [
            ("DTSTART;TZID=Europe/Berlin:20261005T180000\nDTEND;TZID=Europe/Berlin:20261005T190000", "RECURRENCE-ID;TZID=Europe/Berlin:20261012T180000", "EXDATE;TZID=Europe/Berlin:20261012T180000"),
            ("DTSTART:20261005T160000Z\nDTEND:20261005T170000Z", "RECURRENCE-ID:20261012T160000Z", "EXDATE:20261012T160000Z"),
            ("DTSTART:20261005T180000\nDTEND:20261005T190000", "RECURRENCE-ID:20261012T180000", "EXDATE:20261012T180000"),
        ] {
            let ics = cal(&format!("BEGIN:VEVENT\nUID:y\nDTSTAMP:20260101T000000Z\nSUMMARY:Y\n{start}\nRRULE:FREQ=WEEKLY;COUNT=3\nEND:VEVENT"));
            let obj = CalendarObject::import(&ics, None).unwrap();
            let at = NaiveDate::from_ymd_opt(2026, 10, 12).unwrap().and_hms_opt(18, 0, 0).unwrap();
            let (one, r) = occurrence_object(&obj, at, BER).unwrap();
            let ics1 = one.get_ics();
            assert!(!ics1[ics1.find("BEGIN:VEVENT").unwrap()..].contains("RRULE"), "{start}");
            let lines = vec!["UID:y".into(), "DTSTAMP:20260101T000000Z".into(), "SUMMARY:Y2".into(), "DTSTART;TZID=Europe/London:20261012T180000".into(), "DTEND;TZID=Europe/London:20261012T190000".into()];
            let out = put_override(&ics, r, lines, Some(chrono_tz::Europe::London), BER).unwrap();
            assert!(out.contains(rid) && out.contains("TZID:Europe/London"), "{start}: {out}");
            assert_eq!(shown(&out)[1], "10-12 19:00 Y2", "{start}");
            let gone = exclude_ics(&ics, r, BER).unwrap();
            assert!(gone.contains(ex), "{start}: {gone}");
            assert_eq!(shown(&gone).len(), 2, "{start}");
        }
    }
}
