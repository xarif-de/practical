//! One stored event as the editor reads it (`get_event`), the editor's save input, RELATED-TO links, and the
//! whole-calendar scans behind the pickers (category and title counts, per-object metadata cache).

use super::*;

#[derive(Debug, Clone, serde::Serialize)]
pub struct EventDetail {
    pub principal: String,
    pub cal_id: String,
    pub object_id: String,
    pub uid: String,
    pub summary: String,
    pub location: String,
    pub description: String,
    /// the stored formatted copies of the note (richtext::stored), first = preferred
    pub description_rich: Vec<crate::domain::richtext::Copy>,
    pub start: NaiveDateTime,
    pub end: NaiveDateTime,
    pub all_day: bool,
    pub rrule: Option<String>,
    /// UNTIL of the RRULE as a local date (the rule itself carries it in UTC)
    pub rrule_until: Option<NaiveDate>,
    pub exdates: Vec<String>,
    pub rdates: Vec<String>,
    pub organizer: Option<Person>,
    pub attendees: Vec<Person>,
    pub alarms: Vec<Alarm>,
    pub categories: Vec<String>,
    /// CONFIRMED | TENTATIVE | CANCELLED | ""
    pub status: String,
    /// OPAQUE | TRANSPARENT | ""
    pub transp: String,
    /// PUBLIC | PRIVATE | CONFIDENTIAL | "" | another client's value verbatim (`class_value`; a save keeps it)
    pub class: String,
    /// the strictest CLASS of the RECURRENCE-ID overrides (`overrides_class`): with `class` it makes what sharees see
    pub class_overrides: String,
    pub priority: Option<i64>,
    /// RFC 7986 COLOR (CSS colour name or #rrggbb)
    pub color: String,
    /// GEO as (lat, lon)
    pub geo: Option<(f64, f64)>,
    /// URL, ATTACH (URIs) and CONFERENCE
    pub links: Vec<Link>,
    /// RELATED-TO, resolved to events/tasks where the UID is known
    pub related: Vec<Related>,
    pub etag: String,
    pub has_overrides: bool,
    /// read for one occurrence of a series (`?at=`, its local start): that occurrence alone (`occurrence_object`), saved
    /// with `occurrence` set it becomes or changes its override
    pub occurrence: Option<NaiveDateTime>,
    /// read for "this and all following" (`?at=…&following=true`): the series from this local start on
    /// (`following_detail`); saved with `following` set the series splits there
    pub following: Option<NaiveDateTime>,
    /// the zone `start`, `end`, `exdates`, `rdates` are wall clocks of (the reader's), so the detail sent back as an
    /// `EventInput` moves nothing; a save writes them in the stored zone again (`TimeForm`)
    pub timezone: String,
    /// how the stored DTSTART names its time: the wall clock a series repeats on
    #[serde(skip)]
    pub(crate) form: TimeForm,
    /// its calendar takes no PractiCal writes (`collections::is_read_only`): the editor stays in view mode
    pub read_only: bool,
}

/// `read_only`: the caller knows it already (`CalInfo::read_only`; the day view reads a detail per entry), else None
/// and it is looked up (`collections::is_read_only`).
pub async fn get_event(state: &AppState, user: &Principal, principal: &str, cal_id: &str, object_id: &str, tz: chrono_tz::Tz, read_only: Option<bool>, at: Option<NaiveDateTime>, following: bool) -> AppResult<EventDetail> {
    let auth = collections::ensure_calendar(state, user, principal, cal_id, Need::Read).await?;
    event_detail_scoped(state, &auth, object_id, tz, read_only, at, following).await
}

/// [`get_event`] in a calendar already resolved; with `following` the series from the occurrence at `at` on
/// (`following_detail`), not it alone. Both the editor and the day view's document ([`day_details`]) show the note
/// formatted, so the formatted copies are read too (`richtext::stored`, up to three sanitiser runs).
pub async fn event_detail_scoped(state: &AppState, auth: &crate::state::Authorized, object_id: &str, tz: chrono_tz::Tz, read_only: Option<bool>, at: Option<NaiveDateTime>, following: bool) -> AppResult<EventDetail> {
    let obj = state.collections().object(auth, object_id).await?;
    // through a share also: read access, or less than full visibility (a sharee changes only what it sees whole)
    let read_only = match read_only { Some(r) => r, None => collections::is_read_only(state, auth.owner(), auth.id()).await? } || !auth.allows(Need::Write) || auth.level(&obj) < crate::state::FULL_LEVEL;
    let Some(at) = at else { return detail_of(&obj, auth, object_id, tz, read_only) };
    if following {
        let split = split_point(&obj, at, tz)?;
        let template = following_template_detail(&obj, auth, object_id, split, tz, read_only)?.map(|(d, _)| d);
        return following_detail(&obj, detail_of(&obj, auth, object_id, tz, read_only)?, template, split, tz);
    }
    let (one, _) = occurrence_object(&obj, at, tz)?;
    let mut d = detail_of(&one, auth, object_id, tz, read_only)?;
    (d.etag, d.occurrence) = (obj.get_etag(), Some(at)); // the stored object's version: a save checks that one
    Ok(d)
}

/// The day view's details of one stored object, read once: the series' (or the single event's), plus one per local
/// start in `starts` (`tz`) that a RECURRENCE-ID override holds — that occurrence's own note, status, links and marks
/// (`occurrence_object`), with the series' rule for the rule row. An occurrence that cannot be read is left out (the
/// series' details stand in). `read_only` as `CalInfo::read_only`; test: it/pages.rs `day_view_shows_an_overrides_own_details`.
pub async fn day_details(state: &AppState, auth: &crate::state::Authorized, object_id: &str, tz: chrono_tz::Tz, read_only: bool, starts: &[NaiveDateTime]) -> AppResult<(EventDetail, Vec<(NaiveDateTime, EventDetail)>)> {
    let obj = state.collections().object(auth, object_id).await?;
    let read_only = read_only || !auth.allows(Need::Write) || auth.level(&obj) < crate::state::FULL_LEVEL;
    let series = detail_of(&obj, auth, object_id, tz, read_only)?;
    let CalendarInnerData::Event(_, overrides) = obj.get_inner().get_inner() else { return Ok((series, vec![])) };
    // an occurrence a THISANDFUTURE override makes is not the series' either (`ical::template_at`): those start at or
    // after the earliest such override's start or RECURRENCE-ID (its shift moves them by the same amount)
    let future = overrides.iter().filter_map(|o| o.recurid.as_ref().filter(|r| r.2 == caldata::property::RecurIdRange::ThisAndFuture).map(|r| ical::local(&r.0, tz).0.min(ical::local(&o.dtstart.0, tz).0))).min();
    let mut own = vec![];
    for &at in starts.iter().filter(|at| future.is_some_and(|f| **at >= f) || overrides.iter().any(|o| ical::local(&o.dtstart.0, tz).0 == **at)) {
        let Ok((one, _)) = occurrence_object(&obj, at, tz) else { continue };
        let Ok(mut d) = detail_of(&one, auth, object_id, tz, read_only) else { continue };
        (d.etag, d.occurrence, d.rrule, d.rrule_until) = (series.etag.clone(), Some(at), series.rrule.clone(), series.rrule_until);
        own.push((at, d));
    }
    Ok((series, own))
}

/// [`event_detail_scoped`] of an object in hand (a stored one, or one occurrence on its own: `occurrence_object`).
pub(super) fn detail_of(obj: &CalendarObject, auth: &crate::state::Authorized, object_id: &str, tz: chrono_tz::Tz, read_only: bool) -> AppResult<EventDetail> {
    let (principal, cal_id) = (auth.home(), auth.name());
    let CalendarInnerData::Event(main, overrides) = obj.get_inner().get_inner() else {
        return Err(AppError::NotFound);
    };
    let cal = CalInfo::bare(auth.clone());
    let i = instance_from(main, &cal, object_id, tz, ical::has_rules(main), (alarm_offsets(main), Trigger::of_event(main, tz)));
    let (raw, extra) = split_ics(&obj.get_ics());
    let rrule = ical::prop(main, "RRULE").map(|p| ical::rrule_canon(&p.value));
    Ok(EventDetail {
        principal: principal.into(),
        cal_id: cal_id.into(),
        object_id: object_id.into(),
        uid: i.uid,
        // the whole texts: an Instance carries cut ones (`MasterText`)
        summary: ical::text(main, "SUMMARY").unwrap_or_else(|| "(ohne Titel)".into()),
        location: ical::text(main, "LOCATION").unwrap_or_default(),
        description: ical::text(main, "DESCRIPTION").unwrap_or_default(),
        description_rich: crate::domain::richtext::stored(&raw.props, main.get_uid()),
        start: i.start,
        end: i.end,
        all_day: i.all_day,
        rrule_until: rrule.as_deref().and_then(|r| rrule_until_local(r, tz)),
        rrule,
        exdates: dates_of(&raw.props, "EXDATE", tz),
        rdates: dates_of(&raw.props, "RDATE", tz),
        organizer: persons_of(&raw.props, "ORGANIZER").into_iter().next(),
        attendees: persons_of(&raw.props, "ATTENDEE"),
        alarms: editor_alarms(&raw.alarms, tz),
        categories: i.categories,
        status: ical::text(main, "STATUS").unwrap_or_default().to_ascii_uppercase(),
        transp: ical::text(main, "TRANSP").unwrap_or_default().to_ascii_uppercase(),
        class: stored_class(ical::prop(main, "CLASS").map(|p| ical::unescape(&p.value)).as_deref()),
        class_overrides: overrides_class(&extra),
        priority: ical::text(main, "PRIORITY").and_then(|p| p.trim().parse().ok()),
        color: ical::text(main, "COLOR").map(|c| c.trim().to_string()).filter(|c| valid_color(c)).unwrap_or_default(),
        geo: ical::text(main, "GEO").and_then(|g| { let (a, b) = g.split_once(';')?; Some((a.trim().parse().ok()?, b.trim().parse().ok()?)) }),
        links: links_of(&raw.props),
        related: related_of(&raw.props),
        etag: obj.get_etag(),
        has_overrides: !overrides.is_empty(),
        occurrence: None,
        following: None,
        timezone: tz.name().to_string(),
        form: TimeForm::of(&raw.props, tz),
        read_only,
    })
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct EventInput {
    pub principal: String,
    pub cal_id: String,
    pub summary: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub description: String,
    /// The formatted note ('' = none; None = the note untouched: its stored lines stay, richtext::save)
    #[serde(default)]
    pub description_html: Option<String>,
    pub start: NaiveDateTime,
    pub end: NaiveDateTime,
    #[serde(default)]
    pub all_day: bool,
    /// RRULE value without the property name, e.g. FREQ=WEEKLY
    #[serde(default)]
    pub rrule: Option<String>,
    #[serde(default)]
    pub alarms: Vec<Alarm>,
    /// local "YYYY-MM-DD" (all-day) or "YYYY-MM-DDTHH:MM:SS" in `timezone`
    #[serde(default)]
    pub exdates: Vec<String>,
    #[serde(default)]
    pub rdates: Vec<String>,
    #[serde(default)]
    pub organizer: Option<Person>,
    #[serde(default)]
    pub attendees: Vec<Person>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub transp: String,
    #[serde(default)]
    pub class: String,
    #[serde(default)]
    pub priority: Option<i64>,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub geo: Option<(f64, f64)>,
    #[serde(default)]
    pub links: Vec<Link>,
    #[serde(default)]
    pub related: Vec<Related>,
    /// the zone `start`, `end`, `exdates`, `rdates` are wall clocks of; absent: the user's. Not the zone written: an
    /// update keeps the stored one (`TimeForm`), a new event takes this one
    #[serde(default)]
    pub timezone: Option<String>,
    /// the writer has confirmed that it will see the event only shortened or not at all afterwards (a share)
    #[serde(default)]
    pub confirm_visibility: bool,
    /// the writer has confirmed that its reminders are not kept (a share: `confirm_alarms`)
    #[serde(default)]
    pub confirm_alarms: bool,
    /// the local start of the one occurrence of a series this save is for (`EventDetail::occurrence`); absent: the
    /// whole event
    #[serde(default)]
    pub occurrence: Option<NaiveDateTime>,
    /// "this and all following" (`EventDetail::following`): the series splits at this local start, the input becomes the
    /// series from there on (`update_following`)
    #[serde(default)]
    pub following: Option<NaiveDateTime>,
    /// the writer has confirmed that the occurrences changed on their own whose day the series no longer has are lost
    /// (`ConfirmSeries`)
    #[serde(default)]
    pub confirm_series: bool,
}

/// RELATED-TO: a link to another event or task by UID; `target` is resolved for the editor
/// (`resolve_related`), never read back from the client.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Related {
    #[serde(default)]
    pub uid: String,
    /// RELTYPE: PARENT | CHILD | SIBLING, or any other RFC 9253 value / iana-token / x-name as stored (`related_lines`);
    /// empty = no parameter
    #[serde(default)]
    pub reltype: String,
    #[serde(default)]
    pub extra: Vec<(String, String)>,
    #[serde(default, skip_deserializing, skip_serializing_if = "Option::is_none")]
    pub target: Option<RelatedTarget>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct RelatedTarget {
    /// event | task
    pub kind: String,
    pub key: String,
    pub summary: String,
    /// start (event) or due (task) as a local date
    pub date: Option<NaiveDate>,
    pub done: bool,
}

pub(crate) fn related_of(props: &[String]) -> Vec<Related> {
    props.iter().filter(|l| prop_name(l) == "RELATED-TO").map(|l| {
        let (_, params, value) = ical::split_line(l);
        let mut r = Related { uid: value.trim().to_string(), ..Default::default() };
        for (k, v) in params {
            if k == "RELTYPE" { r.reltype = v.to_ascii_uppercase() } else { r.extra.push((k, v)) }
        }
        r
    }).collect()
}

pub(crate) fn related_lines(list: &[Related]) -> Vec<String> {
    list.iter().filter(|r| !r.uid.trim().is_empty() && !r.uid.contains(['\n', '\r', ';', ':'])).map(|r| {
        let mut line = "RELATED-TO".to_string();
        // RFC 9253 §5 adds DEPENDS-ON, FIRST, NEXT, FINISHTOSTART, … and allows iana-tokens and x-names: every token is
        // written as it came (`split_line` reads it upper-case, the parameter is case-insensitive); only a value that is
        // no token (RFC 5545 §3.1: ALPHA / DIGIT / "-") is left out, which reads as PARENT (test `pinned::links_and_embedded_limits`)
        let t = r.reltype.trim();
        if !t.is_empty() && t.len() <= 64 && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            line.push_str(&format!(";RELTYPE={}", t.to_ascii_uppercase()));
        }
        for (k, v) in &r.extra {
            line.push_str(&ical::param(k, v));
        }
        format!("{line}:{}", r.uid.trim())
    }).collect()
}

/// Every event title with its number of events, most used first (the vacation rule's title test in
/// the settings runs over it). Same objects as `categories::index`.
pub async fn title_counts(state: &AppState, user: &Principal) -> AppResult<Vec<(String, usize)>> {
    let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for cal in visible_calendars(state, user, None).await? {
        for o in object_meta(state, &cal).await?.objs.iter().filter(|o| o.event) {
            let t = o.summary.as_deref().unwrap_or_default().trim();
            if !t.is_empty() {
                match counts.get_mut(t) {
                    Some(n) => *n += 1,
                    None => {
                        counts.insert(t.to_string(), 1);
                    }
                }
            }
        }
    }
    let mut out: Vec<(String, usize)> = counts.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
    Ok(out)
}

/// What the whole-calendar scans (`categories::index`, `title_counts`, `colors::sources`) read of one
/// event or task, so they do not parse every object on every call.
#[derive(Debug, Clone)]
pub struct ObjMeta {
    pub id: String,
    pub uid: String,
    /// VEVENT; else VTODO (other components are not kept)
    pub event: bool,
    /// `ical::text` of SUMMARY, COLOR; `ical::list` of CATEGORIES
    pub summary: Option<String>,
    pub color: Option<String>,
    pub categories: Vec<String>,
}

fn meta_of(id: String, obj: &CalendarObject) -> Option<ObjMeta> {
    let uid = obj.get_uid().to_string();
    Some(match obj.get_inner().get_inner() {
        CalendarInnerData::Event(ev, _) => ObjMeta { id, uid, event: true, summary: ical::text(ev, "SUMMARY"), color: ical::text(ev, "COLOR"), categories: ical::list(ev, "CATEGORIES") },
        CalendarInnerData::Todo(t, _) => ObjMeta { id, uid, event: false, summary: ical::text(t, "SUMMARY"), color: ical::text(t, "COLOR"), categories: ical::list(t, "CATEGORIES") },
        _ => return None,
    })
}

/// The objects of one calendar at a synctoken, in the store's read order (`get_objects` walks the
/// (principal, cal_id, uid) index: by UID — `EXPLAIN QUERY PLAN` on RustiCal 0.16.4's schema).
pub struct CalMeta {
    token: i64,
    pub objs: Vec<ObjMeta>,
}

/// `CalMeta` per calendar. A moved token is caught up through the store's change log
/// (`sync_changes`, as `tasks::TaskCache` does), so an edit re-reads only what changed. Size: one
/// small record per object of the calendars someone looked at.
#[derive(Default)]
pub struct ObjMetaCache(std::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<CalMeta>>>);

pub async fn object_meta(state: &AppState, cal: &CalInfo) -> AppResult<std::sync::Arc<CalMeta>> {
    // the calendar, its view and its path: a share shows other objects than the calendar itself
    let k = cal.auth.cache_key();
    let cached = state.caches.obj_meta.0.lock().unwrap().get(&k).cloned();
    if let Some(c) = &cached
        && c.token >= cal.synctoken
    {
        // equal, or newer than the caller's calendar row (read before a write): at least as fresh
        return Ok(c.clone());
    }
    // `cal.synctoken` was read before the objects: a write racing this read is applied again next time
    let fresh = match cached {
        Some(c) => {
            let (changed, deleted, _) = state.collections().sync_changes(&cal.auth, c.token).await?;
            let gone: HashSet<&str> = deleted.iter().map(String::as_str).chain(changed.iter().map(|(id, _)| id.as_str())).collect();
            let mut objs: Vec<ObjMeta> = c.objs.iter().filter(|o| !gone.contains(o.id.as_str())).cloned().collect();
            for (id, obj) in changed {
                if let Some(m) = meta_of(id, &obj) {
                    let at = objs.partition_point(|o| o.uid < m.uid);
                    objs.insert(at, m);
                }
            }
            CalMeta { token: cal.synctoken, objs }
        }
        None => {
            let mut objs: Vec<ObjMeta> = state.collections().objects(&cal.auth).await?.into_iter().filter_map(|(id, obj)| meta_of(id, &obj)).collect();
            // collected in place from the parsed objects' buffer: release what the records do not need
            objs.shrink_to_fit();
            CalMeta { token: cal.synctoken, objs }
        }
    };
    let fresh = std::sync::Arc::new(fresh);
    let mut m = state.caches.obj_meta.0.lock().unwrap();
    if m.get(&k).is_none_or(|c| c.token <= fresh.token) {
        m.insert(k, fresh.clone());
    }
    Ok(fresh)
}

/// Fills `target` of every RELATED-TO whose UID is an event or task in a visible calendar. One
/// scan of all objects (≈ 320 ms in a debug build on 3 800 objects), only called when the
/// event has RELATED-TO lines.
pub async fn resolve_related(state: &AppState, user: &Principal, related: &mut [Related], tz: chrono_tz::Tz) -> AppResult<()> {
    let wanted: HashSet<String> = related.iter().map(|r| r.uid.trim().to_string()).filter(|u| !u.is_empty()).collect();
    if wanted.is_empty() {
        return Ok(());
    }
    let mut found: std::collections::HashMap<String, RelatedTarget> = std::collections::HashMap::new();
    for cal in visible_calendars(state, user, None).await? {
        for (id, obj) in state.collections().objects(&cal.auth).await? {
            let uid = obj.get_uid().to_string();
            if !wanted.contains(&uid) || found.contains_key(&uid) {
                continue;
            }
            let key = format!("{}/{}/{}", cal.principal, cal.id, id);
            match obj.get_inner().get_inner() {
                CalendarInnerData::Event(ev, _) => {
                    found.insert(uid, RelatedTarget { kind: "event".into(), key, summary: ical::text(ev, "SUMMARY").unwrap_or_default(), date: Some(ical::local(&ev.dtstart.0, tz).0.date()), done: ical::prop(ev, "STATUS").is_some_and(|s| s.value.eq_ignore_ascii_case("CANCELLED")) });
                }
                CalendarInnerData::Todo(t, _) => {
                    found.insert(uid, RelatedTarget { kind: "task".into(), key, summary: ical::text(t, "SUMMARY").unwrap_or_default(), date: t.due.as_ref().map(|d| ical::local(&d.0, tz).0.date()).or_else(|| Some(ical::local(&t.dtstart.as_ref()?.0, tz).0.checked_add_signed(t.duration.as_ref()?.0)?.date())), done: ical::prop(t, "STATUS").is_some_and(|s| s.value.eq_ignore_ascii_case("COMPLETED")) || ical::prop(t, "COMPLETED").is_some() });
                }
                _ => {}
            }
            if found.len() == wanted.len() {
                break;
            }
        }
    }
    for r in related.iter_mut() {
        r.target = found.get(r.uid.trim()).cloned();
    }
    Ok(())
}
