//! Recurrence expansion (RFC 5545 §3.8.5) on caldata's rule engine (`RRuleSet`, checked against python-dateutil:
//! events/tests.rs `recurrence_matches_dateutil_oracle`): which occurrences of a series a window holds.
//!
//! - An override (RECURRENCE-ID) replaces the occurrence its RECURRENCE-ID names and stands where its own DTSTART
//!   puts it: a window holds it by its own span, wherever its original date lies, and the original date shows
//!   nothing. An override whose RECURRENCE-ID names no occurrence (an EXDATE, a date off the rule) is not shown.
//! - RANGE=THISANDFUTURE: every later occurrence takes that override's properties, its duration and its shift of the
//!   start (wall clock in the series' zone) — whether or not the override's own date is in the window.
//! - Duration (§3.8.5.3): DTEND = the same exact duration for every occurrence; DURATION = nominal days (the same
//!   wall clock n days on, in the series' zone) plus an exact time. caldata keeps DURATION as one chrono Duration
//!   (P1D and PT24H read alike, and it writes either as `P1D`), so its whole days count as days.
//! - RDATE;VALUE=PERIOD: that occurrence lasts its period.
//! - Cost: a sub-daily rule without COUNT and BY-parts starts iterating at its last instance before the window
//!   (`skip_ahead`; caldata walks every instance from DTSTART otherwise); one expansion iterates at most
//!   `EXPAND_BUDGET` rule dates (the rest of the series is cut: `each_occurrence` says so).

use super::{local, to_utc};
use caldata::property::{IcalDTENDProperty, IcalDTSTARTProperty, IcalDURATIONProperty, IcalRDATEProperty, IcalRECURIDProperty, RecurIdRange};
use caldata::rrule::{Frequency, RRuleSet};
use caldata::types::{CalDate, CalDateOrDateTime, CalDateTime, DateOrDateTimeOrPeriod, Tz, Value};
use caldata::IcalEvent;
use chrono::{DateTime, Duration, NaiveDateTime, TimeZone, Utc};

/// Occurrences one series yields per window at most (caldata 0.18's `expand_recurrence` limit; the views count only
/// those the window shows, `Sel::Touching`).
pub const EXPAND_CAP: usize = 2048;

/// Rule dates one expansion iterates at most, before and in its window. caldata walks a rule from DTSTART; past
/// this the series is cut (`each_occurrence` → true). Measured 2026-12-14 in the VM, test profile (debug):
/// 1 000 000 MINUTELY;BYDAY dates in 2.0 s (events/recurrence.rs `the_budget_bounds_an_unskippable_rule`); the
/// optimised profiles iterate ~10× faster. A DAILY series since 1900 is ~46 000 dates.
pub const EXPAND_BUDGET: usize = 1_000_000;

/// Which occurrences an expansion yields.
#[derive(Clone, Copy, Debug)]
pub enum Sel {
    /// those starting in `[start, end]` (instants; a floating or whole-day start read as UTC; `None` = open)
    Starts(Option<DateTime<Utc>>, Option<DateTime<Utc>>),
    /// those a view of `[from, to)` in that zone shows: their span (`span`) overlaps it, or a zero-length one in it
    Touching(NaiveDateTime, NaiveDateTime, chrono_tz::Tz),
}

impl Sel {
    fn holds(&self, o: &Occ) -> bool {
        match *self {
            Sel::Starts(a, b) => {
                let s = o.start.utc();
                a.is_none_or(|a| s >= a) && b.is_none_or(|b| s <= b)
            }
            Sel::Touching(from, to, tz) => {
                let (s, e, _) = o.span(tz);
                (s < to && e > from) || (s == e && s >= from && s < to)
            }
        }
    }

    /// The RECURRENCE-IDs whose generated occurrence can be held: `longest` = the longest occurrence, `ahead` /
    /// `behind` = the largest shift of a start after / before its RECURRENCE-ID (THISANDFUTURE).
    fn rid_range(&self, longest: Duration, ahead: Duration, behind: Duration) -> (Option<DateTime<Utc>>, Option<DateTime<Utc>>) {
        // a shift is wall-clock time: a DST change in between moves it by up to 2 h either way
        let slack = if ahead.is_zero() && behind.is_zero() { Duration::zero() } else { Duration::hours(3) };
        match *self {
            Sel::Starts(a, b) => (a.and_then(|a| a.checked_sub_signed(ahead + slack)), b.and_then(|b| b.checked_add_signed(behind + slack))),
            // a floating or whole-day start is read as UTC here and in the user's zone by `span`: ±1 day
            Sel::Touching(from, to, tz) => (to_utc(from, tz).checked_sub_signed(Duration::days(1) + longest + ahead + slack), to_utc(to, tz).checked_add_signed(Duration::days(1) + behind + slack)),
        }
    }
}

/// How long an occurrence lasts (RFC 5545 §3.8.5.3).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Len {
    Exact(Duration),
    /// days, then an exact time
    Nominal(i64, Duration),
}

impl Len {
    fn of(ev: &IcalEvent) -> Option<Len> {
        match &ev.duration {
            Some(d) if d.0.num_days() != 0 => Some(Len::Nominal(d.0.num_days(), d.0 - Duration::days(d.0.num_days()))),
            _ => ev.get_effective_duration().map(Len::Exact),
        }
    }

    /// the most it can last: a nominal day is at most 26 h (DST changes are ≤ 2 h)
    fn longest(self) -> Duration {
        match self {
            Len::Exact(d) => d,
            Len::Nominal(n, t) => Duration::seconds(n.saturating_mul(26 * 3600)) + t,
        }
        .max(Duration::zero())
    }

    fn exact(self) -> Duration {
        match self {
            Len::Exact(d) => d,
            Len::Nominal(n, t) => Duration::days(n) + t,
        }
    }

    fn end(self, start: DateTime<Tz>) -> Option<DateTime<Tz>> {
        match self {
            Len::Exact(d) => start.checked_add_signed(d),
            Len::Nominal(n, t) => wall(start.timezone(), start.naive_local().checked_add_signed(Duration::days(n))?)?.checked_add_signed(t),
        }
    }
}

/// A wall-clock time in `tz` as RFC 5545 §3.3.5 reads it: a time the DST change repeats is its first instance, a
/// time it skips takes the offset before the gap (as `ical::wall_to_utc`).
fn wall(tz: Tz, t: NaiveDateTime) -> Option<DateTime<Tz>> {
    use chrono::Offset;
    if let Some(d) = tz.from_local_datetime(&t).earliest() {
        return Some(d);
    }
    let before = tz.offset_from_utc_datetime(&t.checked_sub_signed(Duration::days(1))?).fix().local_minus_utc();
    Some(Utc.from_utc_datetime(&t.checked_sub_signed(Duration::seconds(before as i64))?).with_timezone(&tz))
}

/// A view's span of a component: local start, exclusive end, whole day (`dtend` before `dur` for a timed one; a whole
/// day lasts its whole days, at least one — `ical::local` would shift a DATE + duration that caldata made a UTC
/// DateTime into the zone).
pub fn span(start: &CalDateOrDateTime, dtend: Option<&CalDateOrDateTime>, dur: Option<Duration>, tz: chrono_tz::Tz) -> (NaiveDateTime, NaiveDateTime, bool) {
    let (s, all_day) = local(start, tz);
    let e = if all_day {
        let days = dur.map(|d| d.num_days()).filter(|d| *d > 0).unwrap_or(1);
        s.checked_add_signed(Duration::days(days)).unwrap_or(s)
    } else {
        match (dtend, dur) {
            (Some(e), _) => local(e, tz).0,
            (None, Some(d)) => s.checked_add_signed(d).unwrap_or(s),
            (None, None) => s,
        }
        .max(s)
    };
    (s, e, all_day)
}

/// One occurrence an expansion yields: a component as stored (the master of an event without recurrence set, an
/// override) or one generated from a template (the master, or a THISANDFUTURE override).
pub struct Occ<'a> {
    src: Src<'a>,
    pub start: CalDateOrDateTime,
    end: Option<CalDateOrDateTime>,
    dur: Option<Duration>,
}

enum Src<'a> {
    Own(&'a IcalEvent),
    /// `future`: the template is a THISANDFUTURE override (its VALARMs go with it)
    Gen { template: &'a IcalEvent, rid: CalDateOrDateTime, future: bool },
}

impl<'a> Occ<'a> {
    fn own(e: &'a IcalEvent) -> Self {
        Occ { src: Src::Own(e), start: e.dtstart.0, end: e.dtend.as_ref().map(|p| p.0), dur: e.get_effective_duration() }
    }

    /// local start, exclusive end, whole day in `tz` — what `events::instance_with` makes of `event()`
    pub fn span(&self, tz: chrono_tz::Tz) -> (NaiveDateTime, NaiveDateTime, bool) {
        span(&self.start, self.end.as_ref(), self.dur, tz)
    }

    /// The occurrence as a component: a stored one in UTC (or floating, or a DATE); a generated one with the
    /// template's properties, RECURRENCE-ID (RANGE=THIS), DTSTART, DTEND and DURATION, no rule — and no VALARM
    /// unless a THISANDFUTURE override is the template (the views give one without own alarms the master's).
    pub fn event(&self) -> IcalEvent {
        match self.src {
            Src::Own(e) => e.clone().to_utc_or_local(),
            Src::Gen { template, rid, future } => IcalEvent {
                uid: template.uid.clone(),
                dtstamp: template.dtstamp.clone(),
                dtstart: IcalDTSTARTProperty(self.start, Default::default()),
                rdate: vec![],
                rrule: vec![],
                exdate: vec![],
                exrule: vec![],
                duration: self.dur.map(|d| IcalDURATIONProperty(d, Default::default())),
                dtend: self.end.map(|e| IcalDTENDProperty(e, Default::default())),
                recurid: Some(IcalRECURIDProperty(rid, Default::default(), RecurIdRange::This)),
                summary: template.summary.clone(),
                other_properties: template.other_properties.clone(),
                alarms: if future { template.alarms.clone() } else { vec![] },
                rruleset: None,
            },
        }
    }
}

/// The RECURRENCE-ID the rule date `at` gives its occurrence: a DATE for a whole-day series, else a UTC (or
/// floating) date-time.
fn rid_of(at: DateTime<Tz>, whole_day: bool) -> CalDateOrDateTime {
    if whole_day { CalDateOrDateTime::Date(CalDate(at.date_naive())) } else { CalDateOrDateTime::DateTime(CalDateTime::from(at)).utc_or_local() }
}

/// The set with DTSTART among its dates: RFC 5545 §3.8.5.2 makes it the first instance; caldata's set yields it only
/// through an RRULE (rrule/iter/rruleset_iter.rs: rules from DTSTART, RDATEs as listed), so a set of RDATEs alone
/// lacked it.
fn with_dtstart(mut set: RRuleSet, main: &IcalEvent) -> RRuleSet {
    if main.rrule.is_empty() {
        let first = main.dtstart.0.as_datetime_floor();
        if !set.get_rdate().contains(&first) {
            set = set.rdate(first);
        }
    }
    set
}

/// The set started at the last instance of its rule some hours before `before`, if that gives the same dates from
/// there on: one sub-daily RRULE (HOURLY, MINUTELY, SECONDLY) with only FREQ, INTERVAL, UNTIL and WKST, no COUNT (it
/// counts from DTSTART) and no EXRULE. caldata steps such a rule by INTERVAL units of the wall clock from DTSTART
/// (rrule/iter/counter_date.rs `increment_hourly` …: day, hour, minute, second counters), so a start a whole number
/// of steps on, at a time the zone has once, continues the same sequence. Other rules stay as they are.
fn skip_ahead(set: &RRuleSet, main: &IcalEvent, before: DateTime<Utc>) -> Option<RRuleSet> {
    let [rule] = set.get_rrule().as_slice() else { return None };
    let [raw] = main.rrule.as_slice() else { return None };
    let unit: i64 = match rule.get_freq() {
        Frequency::Hourly => 3600,
        Frequency::Minutely => 60,
        Frequency::Secondly => 1,
        _ => return None,
    };
    let r = &raw.0;
    let plain = r.get_count().is_none() && r.get_by_set_pos().is_empty() && r.get_by_month().is_empty() && r.get_by_month_day().is_empty() && r.get_by_year_day().is_empty() && r.get_by_week_no().is_empty() && r.get_by_weekday().is_empty() && r.get_by_hour().is_empty() && r.get_by_minute().is_empty() && r.get_by_second().is_empty() && r.get_by_easter().is_none();
    if !plain || rule.get_count().is_some() || !set.get_exrule().is_empty() {
        return None;
    }
    let step = unit * i64::from(rule.get_interval().max(1));
    let start = *set.get_dt_start();
    let tz = start.timezone();
    let n0 = start.naive_local();
    // three hours early: a DST change between the new start and `before` shifts wall clock against instants
    let target = before.with_timezone(&tz).naive_local().checked_sub_signed(Duration::hours(3))?;
    let mut k = (target - n0).num_seconds() / step;
    for _ in 0..8 {
        if k <= 0 {
            return None;
        }
        let n = n0.checked_add_signed(Duration::seconds(k.checked_mul(step)?))?;
        if let chrono::LocalResult::Single(dt) = tz.from_local_datetime(&n) {
            return Some(RRuleSet::new(dt).set_rrules(set.get_rrule().clone()).set_rdates(set.get_rdate().clone()).set_exdates(set.get_exdate().clone()));
        }
        // in a DST gap or repeated hour: back past it
        k -= (3 * 3600 / step).max(1);
    }
    None
}

/// Whether `rid` names an occurrence of the set (EXDATEs applied), at the cost of `budget`.
fn is_occurrence(set: &RRuleSet, main: &IcalEvent, rid: CalDateOrDateTime, whole_day: bool, budget: &mut usize) -> bool {
    let target = rid.utc();
    let s = skip_ahead(set, main, target).unwrap_or_else(|| set.clone()).limit();
    for at in &s {
        if *budget == 0 {
            return false;
        }
        *budget -= 1;
        if rid_of(at, whole_day) == rid {
            return true;
        }
        if at.with_timezone(&Utc) > target + Duration::days(1) {
            break;
        }
    }
    false
}

/// Instant and duration of every RDATE;VALUE=PERIOD (RFC 5545 §3.8.5.2: the period is that instance's span).
fn periods(main: &IcalEvent) -> Vec<(DateTime<Utc>, Duration)> {
    let mut out = vec![];
    for IcalRDATEProperty(dates, _) in &main.rdate {
        for d in dates {
            let DateOrDateTimeOrPeriod::Period(p) = d else { continue };
            let start = d.clone().start();
            let mut text = String::new();
            if p.generate(&mut text).is_err() {
                continue;
            }
            let Some((_, end)) = text.split_once('/') else { continue };
            let su = start.utc();
            let eu = if end.contains('P') {
                super::parse_duration(end).and_then(|x| su.checked_add_signed(x))
            } else if let Some(e) = end.strip_suffix('Z') {
                NaiveDateTime::parse_from_str(e, "%Y%m%dT%H%M%S").ok().map(|e| e.and_utc())
            } else {
                // a local end is in the start's zone (one TZID for the whole value)
                let tz = match start {
                    CalDateOrDateTime::DateTime(dt) => dt.timezone(),
                    CalDateOrDateTime::Date(_) => Tz::Local,
                };
                NaiveDateTime::parse_from_str(end, "%Y%m%dT%H%M%S").ok().and_then(|e| wall(tz, e)).map(|e| e.with_timezone(&Utc))
            };
            if let Some(eu) = eu.filter(|eu| *eu >= su) {
                out.push((su, eu - su));
            }
        }
    }
    out
}

/// A THISANDFUTURE override as the template of the occurrences after it: its RECURRENCE-ID instant, itself, the
/// shift of its start (wall clock in the series' zone; whole days for a whole-day series) and its duration.
struct Future<'a> {
    rid: DateTime<Utc>,
    o: &'a IcalEvent,
    shift: Duration,
    len: Option<Len>,
}

/// The THISANDFUTURE overrides of `overs` whose RECURRENCE-ID is an occurrence, by RECURRENCE-ID.
fn futures<'a>(main: &IcalEvent, overs: &[&'a IcalEvent], set: &RRuleSet, whole_day: bool, budget: &mut usize) -> Vec<Future<'a>> {
    let mut v: Vec<Future> = overs
        .iter()
        .filter_map(|o| {
            let IcalRECURIDProperty(rid, _, range) = o.recurid.as_ref()?;
            (*range == RecurIdRange::ThisAndFuture).then_some((*o, *rid))
        })
        .filter(|(_, rid)| is_occurrence(set, main, *rid, whole_day, budget))
        .map(|(o, rid)| Future { rid: rid.utc(), o, shift: shift_of(main, o, rid, whole_day), len: Len::of(o) })
        .collect();
    v.sort_by_key(|f| f.rid);
    v
}

/// The THISANDFUTURE override that makes the occurrence with RECURRENCE-ID `rid` (an instant; a whole day's at
/// midnight UTC, as caldata reads floating and whole-day values), as `each_occurrence` applies it: the override, the
/// shift of the start (wall clock in the series' zone; whole days for a whole-day series) and its length. `None`:
/// the master is the template. The editor's "only this one" and a drag build the new override from it
/// (`events::occurrence_object`, `events::move_event`), so they match what the views show.
pub fn template_at<'a>(main: &'a IcalEvent, overrides: &'a [IcalEvent], rid: DateTime<Utc>) -> Option<(&'a IcalEvent, Duration, Option<Duration>)> {
    let overs: Vec<&IcalEvent> = overrides.iter().filter(|o| o.recurid.is_some()).collect();
    let set = with_dtstart(main.rruleset.clone()?, main);
    let mut budget = EXPAND_BUDGET;
    futures(main, &overs, &set, main.dtstart.0.is_date(), &mut budget).into_iter().rev().find(|f| f.rid < rid).map(|f| (f.o, f.shift, f.len.map(Len::exact)))
}

fn shift_of(main: &IcalEvent, o: &IcalEvent, rid: CalDateOrDateTime, whole_day: bool) -> Duration {
    if whole_day {
        return Duration::days((o.dtstart.0.date_floor() - rid.date_floor()).num_days());
    }
    let tz = main.dtstart.0.as_datetime_floor().timezone();
    let w = |c: CalDateOrDateTime| c.as_datetime_floor().with_timezone(&tz).naive_local();
    w(o.dtstart.0) - w(rid)
}

/// The occurrence generated at the rule date `at`: the last THISANDFUTURE override before it is the template (else
/// the master), shifting its start and giving its duration; a PERIOD gives its own duration.
fn generated<'a>(main: &'a IcalEvent, futures: &[Future<'a>], periods: &[(DateTime<Utc>, Duration)], master_len: Option<Len>, at: DateTime<Tz>, rid: CalDateOrDateTime, whole_day: bool) -> Occ<'a> {
    let at_u = at.with_timezone(&Utc);
    let (template, shift, len, future) = match futures.iter().rev().find(|f| f.rid < at_u) {
        Some(f) => (f.o, f.shift, f.len, true),
        None => (main, Duration::zero(), master_len, false),
    };
    let len = periods.iter().find(|p| p.0 == at_u).map(|p| Len::Exact(p.1)).or(len);
    if whole_day {
        let start = if shift.is_zero() { rid } else { at.date_naive().checked_add_signed(Duration::days(shift.num_days())).map_or(rid, |d| CalDateOrDateTime::Date(CalDate(d))) };
        let dur = len.map(Len::exact);
        let end = dur.and_then(|d| start.as_datetime_floor().checked_add_signed(d)).map(|e| CalDateOrDateTime::DateTime(CalDateTime::from(e)));
        return Occ { src: Src::Gen { template, rid, future }, start, end, dur };
    }
    let (start_at, start) = match at.naive_local().checked_add_signed(shift).and_then(|n| wall(at.timezone(), n)) {
        Some(s) if !shift.is_zero() => (s, CalDateOrDateTime::DateTime(CalDateTime::from(s)).utc_or_local()),
        _ => (at, rid),
    };
    let end_at = len.and_then(|l| l.end(start_at));
    Occ { src: Src::Gen { template, rid, future }, start, end: end_at.map(|e| CalDateOrDateTime::DateTime(CalDateTime::from(e)).utc_or_local()), dur: end_at.map(|e| e - start_at) }
}

/// Calls `f` with every occurrence of the event `sel` holds — generated ones in the order of their RECURRENCE-ID,
/// then the overrides whose RECURRENCE-ID lies outside the iterated range — until `f` returns false. Without a
/// recurrence set: the master and every override, `sel` not applied (0.18 and 0.19 alike). Returns whether
/// `EXPAND_BUDGET` cut the series.
pub fn each_occurrence<'a>(main: &'a IcalEvent, overrides: &'a [IcalEvent], sel: Sel, mut f: impl FnMut(Occ<'a>) -> bool) -> bool {
    let mut overs: Vec<&IcalEvent> = overrides.iter().filter(|o| o.recurid.is_some()).collect();
    overs.sort_by(|a, b| a.recurid.as_ref().map(|r| &r.0).cmp(&b.recurid.as_ref().map(|r| &r.0)));
    let Some(set) = main.rruleset.clone() else {
        for e in std::iter::once(main).chain(overs) {
            if !f(Occ::own(e)) {
                break;
            }
        }
        return false;
    };
    let set = with_dtstart(set, main);
    let whole_day = main.dtstart.0.is_date();
    let mut budget = EXPAND_BUDGET;
    let futures = futures(main, &overs, &set, whole_day, &mut budget);
    let periods = periods(main);
    let master_len = Len::of(main);
    let longest = futures.iter().filter_map(|f| f.len).chain(master_len).map(Len::longest).chain(periods.iter().map(|p| p.1)).max().unwrap_or_default();
    let ahead = futures.iter().map(|f| f.shift).max().unwrap_or_default().max(Duration::zero());
    let behind = -futures.iter().map(|f| f.shift).min().unwrap_or_default().min(Duration::zero());
    let (lo, hi) = sel.rid_range(longest, ahead, behind);
    let iter_set = lo.and_then(|lo| skip_ahead(&set, main, lo)).unwrap_or_else(|| set.clone()).limit();
    let mut matched = vec![false; overs.len()];
    let (mut cut, mut stopped, mut last, mut ended) = (false, false, None, true);
    for at in &iter_set {
        if budget == 0 {
            (cut, ended) = (true, false);
            break;
        }
        budget -= 1;
        let at_u = at.with_timezone(&Utc);
        // an RDATE on a date the rule makes too: caldata yields it twice (rruleset_iter.rs merges without dedup)
        if last == Some(at_u) {
            continue;
        }
        last = Some(at_u);
        if lo.is_some_and(|lo| at_u < lo) {
            continue;
        }
        if hi.is_some_and(|hi| at_u > hi) {
            ended = false;
            break;
        }
        let rid = rid_of(at, whole_day);
        let occ = match overs.iter().position(|o| o.recurid.as_ref().is_some_and(|r| r.0 == rid)) {
            Some(i) => {
                matched[i] = true;
                Occ::own(overs[i])
            }
            None => generated(main, &futures, &periods, master_len, at, rid, whole_day),
        };
        if sel.holds(&occ) && !f(occ) {
            (stopped, ended) = (true, false);
            break;
        }
    }
    // a rule without COUNT and UNTIL never ends: an end of the iteration is caldata's limit (rrule/iter MAX_ITER_LOOP:
    // 100 000 steps without a date, e.g. BYMONTHDAY=31;BYMONTH=2) — the series is cut there
    cut |= ended && set.get_rrule().iter().any(|r| r.get_count().is_none() && r.get_until().is_none());
    if stopped {
        return cut;
    }
    // the iteration ran through [lo, reached]: an override with its RECURRENCE-ID there that matched nothing names
    // no occurrence; one outside is shown where it stands if its RECURRENCE-ID is an occurrence
    let reached = if cut { last } else { hi };
    for (i, o) in overs.iter().enumerate() {
        let Some(IcalRECURIDProperty(rid, _, _)) = o.recurid.as_ref() else { continue };
        let r = rid.utc();
        let iterated = lo.is_none_or(|lo| r >= lo) && (reached.is_none() && !cut || reached.is_some_and(|h| r <= h));
        if matched[i] || iterated {
            continue;
        }
        let occ = Occ::own(o);
        if sel.holds(&occ) && is_occurrence(&set, main, *rid, whole_day, &mut budget) && !f(occ) {
            break;
        }
    }
    cut
}

/// The occurrences of a series `sel` holds, as components (`Occ::event`), in the order `each_occurrence` yields
/// them, at most `EXPAND_CAP`; and whether `EXPAND_BUDGET` cut the series.
pub fn expand(main: &IcalEvent, overrides: &[IcalEvent], sel: Sel) -> (Vec<IcalEvent>, bool) {
    let mut out = vec![];
    let cut = each_occurrence(main, overrides, sel, |o| {
        out.push(o.event());
        out.len() < EXPAND_CAP
    });
    (out, cut)
}

/// The occurrences of a series starting in `[start, end]` (`Sel::Starts`, see the module doc), at most `EXPAND_CAP`.
pub fn expand_recurrence(main: &IcalEvent, start: Option<DateTime<Utc>>, end: Option<DateTime<Utc>>, overrides: &[IcalEvent]) -> Vec<IcalEvent> {
    expand(main, overrides, Sel::Starts(start, end)).0
}
