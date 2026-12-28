//! Which occurrences a window holds (`ical::each_occurrence` through `instances` and the views): an override where it
//! stands, a long occurrence that began before the window, PERIOD RDATEs, nominal DURATION days, THISANDFUTURE, the
//! cost of an old sub-daily rule and what its cap counts.

use super::*;
use crate::testkit::{TestApp, date, ics, vevent};

fn berlin() -> chrono_tz::Tz {
    chrono_tz::Europe::Berlin
}

fn rows(v: &[Instance]) -> Vec<String> {
    v.iter().map(|i| format!("{} {}→{}{}", i.summary, i.start.format("%Y-%m-%dT%H:%M"), i.end.format("%Y-%m-%dT%H:%M"), if i.all_day { " allday" } else { "" })).collect()
}

async fn app() -> (TestApp, Vec<CalInfo>) {
    let app = TestApp::new().await;
    app.user("alice", "Alice").await;
    app.calendar("alice", "Kal", "#0a84ff", &["VEVENT", "VTODO"]).await;
    let user = app.principal("alice").await;
    let cals = collections::calendars_for(&app.state, &user, false).await.unwrap();
    (app, cals)
}

async fn win(app: &TestApp, cals: &[CalInfo], a: &str, b: &str) -> Vec<String> {
    rows(&instances(&app.state, cals, date(a), date(b), berlin()).await.unwrap())
}

/// A series master plus override components in one object.
fn series(uid: &str, master: &str, overrides: &[&str]) -> String {
    let mut body = format!("BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20260901T000000Z\n{}\nEND:VEVENT", master.trim());
    for o in overrides {
        body.push_str(&format!("\nBEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20260901T000000Z\n{}\nEND:VEVENT", o.trim()));
    }
    ics(&body)
}

/// An occurrence moved far from its RECURRENCE-ID shows in every window holding its own date — not only in one that
/// also holds the original date — and nowhere at its original date; both directions, a whole-day series too.
#[tokio::test]
async fn a_moved_occurrence_shows_where_it_stands() {
    let (app, cals) = app().await;
    let cal = cals[0].id.clone();
    // weekly Monday 10:00 from 2026-10-05; the 10-12 occurrence moved to Thu 11-12, the 11-23 one back to Wed 10-07
    app.put_ics("alice", &cal, "s", &series("s", "SUMMARY:Serie\nDTSTART;TZID=Europe/Berlin:20261005T100000\nDTEND;TZID=Europe/Berlin:20261005T110000\nRRULE:FREQ=WEEKLY;COUNT=10", &["SUMMARY:Verschoben\nRECURRENCE-ID;TZID=Europe/Berlin:20261012T100000\nDTSTART;TZID=Europe/Berlin:20261112T100000\nDTEND;TZID=Europe/Berlin:20261112T110000", "SUMMARY:Vorgezogen\nRECURRENCE-ID;TZID=Europe/Berlin:20261123T100000\nDTSTART;TZID=Europe/Berlin:20261007T150000\nDTEND;TZID=Europe/Berlin:20261007T160000"])).await;
    assert_eq!(win(&app, &cals, "2026-11-12", "2026-11-13").await, ["Verschoben 2026-11-12T10:00→2026-11-12T11:00"]);
    assert_eq!(win(&app, &cals, "2026-10-05", "2026-10-12").await, ["Serie 2026-10-05T10:00→2026-10-05T11:00", "Vorgezogen 2026-10-07T15:00→2026-10-07T16:00"]);
    // the original dates hold nothing (no ghost, no double)
    assert!(win(&app, &cals, "2026-10-12", "2026-10-13").await.is_empty());
    assert!(win(&app, &cals, "2026-11-23", "2026-11-24").await.is_empty());
    let wide = win(&app, &cals, "2026-10-01", "2026-12-31").await;
    assert_eq!(wide.iter().filter(|r| r.starts_with("Verschoben")).count(), 1, "{wide:?}");
    assert_eq!(wide.len(), 10, "{wide:?}");
    // a yearly series' occurrence dragged 300 days on (the UI's move), and a whole-day one moved into the next year
    app.put_ics("alice", &cal, "y", &series("y", "SUMMARY:Jahrestreffen\nDTSTART;TZID=Europe/Berlin:20260311T100000\nDTEND;TZID=Europe/Berlin:20260311T110000\nRRULE:FREQ=YEARLY", &["SUMMARY:Jahrestreffen\nRECURRENCE-ID;TZID=Europe/Berlin:20260311T100000\nDTSTART;TZID=Europe/Berlin:20270105T100000\nDTEND;TZID=Europe/Berlin:20270105T110000"])).await;
    app.put_ics("alice", &cal, "d", &series("d", "SUMMARY:Ganztags\nDTSTART;VALUE=DATE:20261207\nDTEND;VALUE=DATE:20261208\nRRULE:FREQ=WEEKLY;COUNT=4", &["SUMMARY:Ganztags verlegt\nRECURRENCE-ID;VALUE=DATE:20261228\nDTSTART;VALUE=DATE:20270112\nDTEND;VALUE=DATE:20270113"])).await;
    let jan = win(&app, &cals, "2027-01-04", "2027-01-18").await;
    assert_eq!(jan, ["Jahrestreffen 2027-01-05T10:00→2027-01-05T11:00", "Ganztags verlegt 2027-01-12T00:00→2027-01-13T00:00 allday"]);
    assert!(win(&app, &cals, "2026-12-28", "2026-12-29").await.is_empty());
    assert!(win(&app, &cals, "2026-03-11", "2026-03-12").await.is_empty());
}

/// What hides an occurrence still hides its override: an EXDATE on its RECURRENCE-ID, a RECURRENCE-ID the rule does
/// not have; a cancelled override stays shown as cancelled where it stands.
#[tokio::test]
async fn an_excluded_or_foreign_recurrence_id_stays_hidden() {
    let (app, cals) = app().await;
    let cal = cals[0].id.clone();
    app.put_ics("alice", &cal, "s", &series("s", "SUMMARY:Serie\nDTSTART;TZID=Europe/Berlin:20261005T100000\nDTEND;TZID=Europe/Berlin:20261005T110000\nRRULE:FREQ=WEEKLY;COUNT=4\nEXDATE;TZID=Europe/Berlin:20261012T100000", &[
        "SUMMARY:Ausgeschlossen\nRECURRENCE-ID;TZID=Europe/Berlin:20261012T100000\nDTSTART;TZID=Europe/Berlin:20261112T100000\nDTEND;TZID=Europe/Berlin:20261112T110000",
        "SUMMARY:Fremd\nRECURRENCE-ID;TZID=Europe/Berlin:20261013T100000\nDTSTART;TZID=Europe/Berlin:20261113T100000\nDTEND;TZID=Europe/Berlin:20261113T110000",
        "SUMMARY:Abgesagt\nSTATUS:CANCELLED\nRECURRENCE-ID;TZID=Europe/Berlin:20261019T100000\nDTSTART;TZID=Europe/Berlin:20261114T100000\nDTEND;TZID=Europe/Berlin:20261114T110000",
    ])).await;
    let nov = instances(&app.state, &cals, date("2026-11-09"), date("2026-11-16"), berlin()).await.unwrap();
    assert_eq!(rows(&nov), ["Abgesagt 2026-11-14T10:00→2026-11-14T11:00"]);
    assert!(nov[0].cancelled);
    assert_eq!(win(&app, &cals, "2026-10-01", "2026-11-01").await, ["Serie 2026-10-05T10:00→2026-10-05T11:00", "Serie 2026-10-26T10:00→2026-10-26T11:00"]);
}

/// A recurring occurrence spanning days shows on each of them, however long before the window it began: whole days
/// (Fri–Sun weekly; 26 Dec – 6 Jan yearly) and timed (3 days from the 1st, monthly).
#[tokio::test]
async fn a_long_occurrence_that_began_before_the_window_shows() {
    let (app, cals) = app().await;
    let cal = cals[0].id.clone();
    app.put_ics("alice", &cal, "wk", &vevent("wk", "Wochenende", "DTSTART;VALUE=DATE:20261002\nDTEND;VALUE=DATE:20261005\nRRULE:FREQ=WEEKLY;COUNT=4")).await;
    app.put_ics("alice", &cal, "mt", &vevent("mt", "Monat3", "DTSTART;TZID=Europe/Berlin:20261001T080000\nDTEND;TZID=Europe/Berlin:20261004T080000\nRRULE:FREQ=MONTHLY;COUNT=3")).await;
    app.put_ics("alice", &cal, "ny", &vevent("ny", "Winterferien", "DTSTART;VALUE=DATE:20251226\nDTEND;VALUE=DATE:20260107\nRRULE:FREQ=YEARLY\nCATEGORIES:Urlaub")).await;
    assert_eq!(win(&app, &cals, "2026-10-11", "2026-10-12").await, ["Wochenende 2026-10-09T00:00→2026-10-12T00:00 allday"]);
    assert_eq!(win(&app, &cals, "2026-11-03", "2026-11-04").await, ["Monat3 2026-11-01T08:00→2026-11-04T08:00"]);
    let y27 = win(&app, &cals, "2027-01-01", "2028-01-01").await;
    assert_eq!(y27, ["Winterferien 2026-12-26T00:00→2027-01-07T00:00 allday", "Winterferien 2027-12-26T00:00→2028-01-07T00:00 allday"]);
    // the year's views: January's grid and planner, the vacation count
    let mut c = app.login("alice").await;
    assert!(c.get("/calendar?view=month&date=2027-01-15&fragment=1").await.ok().body.contains("Winterferien"));
    let p = c.get("/calendar?view=planner&date=2027-01-03&fragment=1").await.ok().body.clone();
    assert!(p.split_once("data-date=\"2027-01-04\"").unwrap().1.split_once("</div>").unwrap().0.contains("Winterferien"), "planner 2027 lacks 4 Jan");
    assert!(c.get("/calendar?view=vacation&date=2027-01-10").await.ok().body.contains("Winterferien"));
}

/// RFC 5545 §3.8.5.2 / §3.3.6 / §3.8.4.4: a PERIOD RDATE lasts its period; DURATION days are nominal across a DST
/// change (the same wall clock), its time part exact; a THISANDFUTURE override shifts and lengthens every later
/// occurrence, whether or not its own date is in the window.
#[tokio::test]
async fn period_nominal_duration_and_this_and_future() {
    let (app, cals) = app().await;
    let cal = cals[0].id.clone();
    app.put_ics("alice", &cal, "rp", &vevent("rp", "Periode", "DTSTART;TZID=Europe/Berlin:20261005T100000\nDTEND;TZID=Europe/Berlin:20261005T110000\nRRULE:FREQ=WEEKLY;COUNT=2\nRDATE;VALUE=PERIOD:20261020T080000Z/20261020T130000Z,20261022T080000Z/PT30M")).await;
    assert_eq!(win(&app, &cals, "2026-10-19", "2026-10-24").await, ["Periode 2026-10-20T10:00→2026-10-20T15:00", "Periode 2026-10-22T10:00→2026-10-22T10:30"]);
    // DST ends Sun 2026-10-25 in Berlin
    app.put_ics("alice", &cal, "pd", &vevent("pd", "Tagesdienst", "DTSTART;TZID=Europe/Berlin:20261024T120000\nDURATION:P1D\nRRULE:FREQ=DAILY;COUNT=2")).await;
    app.put_ics("alice", &cal, "ph", &vevent("ph", "Stunden", "DTSTART;TZID=Europe/Berlin:20261025T013000\nDURATION:PT3H\nRRULE:FREQ=DAILY;COUNT=1")).await;
    let dst = win(&app, &cals, "2026-10-24", "2026-10-26").await;
    assert!(dst.contains(&"Tagesdienst 2026-10-24T12:00→2026-10-25T12:00".to_string()), "{dst:?}");
    // three exact hours from 01:30 CEST over the repeated 02:00–03:00: 03:30 CET (not the wall clock's 04:30)
    assert!(dst.contains(&"Stunden 2026-10-25T01:30→2026-10-25T03:30".to_string()), "{dst:?}");
    app.put_ics("alice", &cal, "tf", &series("tf", "SUMMARY:Kurs\nDTSTART;TZID=Europe/Berlin:20261005T090000\nDTEND;TZID=Europe/Berlin:20261005T100000\nRRULE:FREQ=WEEKLY;COUNT=5", &["SUMMARY:Kurs neu\nRECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:20261012T090000\nDTSTART;TZID=Europe/Berlin:20261012T110000\nDTEND;TZID=Europe/Berlin:20261012T123000"])).await;
    let kurs = |v: Vec<String>| v.into_iter().filter(|r| r.starts_with("Kurs")).collect::<Vec<_>>();
    assert_eq!(kurs(win(&app, &cals, "2026-10-01", "2026-11-10").await), ["Kurs 2026-10-05T09:00→2026-10-05T10:00", "Kurs neu 2026-10-12T11:00→2026-10-12T12:30", "Kurs neu 2026-10-19T11:00→2026-10-19T12:30", "Kurs neu 2026-10-26T11:00→2026-10-26T12:30", "Kurs neu 2026-11-02T11:00→2026-11-02T12:30"]);
    assert_eq!(kurs(win(&app, &cals, "2026-10-26", "2026-11-03").await), ["Kurs neu 2026-10-26T11:00→2026-10-26T12:30", "Kurs neu 2026-11-02T11:00→2026-11-02T12:30"]);
    // the occurrence the view shows at 11:00 is the one the rule put at 09:00 (the editor's "only this one")
    use rustical_store::CalendarReadStore;
    let obj = app.state.raw().calendars.get_object("alice", &cal, "tf", false).await.unwrap();
    let at = NaiveDate::from_ymd_opt(2026, 10, 26).unwrap().and_hms_opt(11, 0, 0).unwrap();
    assert_eq!(split_point(&obj, at, berlin()).unwrap(), NaiveDate::from_ymd_opt(2026, 10, 26).unwrap().and_hms_opt(9, 0, 0).unwrap());
}

/// An endless minutely series begun years ago: a day shows all of its 1 440 occurrences, a week the cap of 2 048
/// (counted from the window's start, not from a day before it), a secondly one its cap too — and the old start
/// costs no more than a recent one: without `skip_ahead` the budget would cut both series before the window.
#[tokio::test]
async fn an_old_sub_daily_series_shows_its_window() {
    let (app, cals) = app().await;
    let cal = cals[0].id.clone();
    app.put_ics("alice", &cal, "m", &vevent("m", "Minute", "DTSTART:20160101T000000Z\nDTEND:20160101T000030Z\nRRULE:FREQ=MINUTELY")).await;
    let day = instances(&app.state, &cals, date("2026-10-14"), date("2026-10-15"), berlin()).await.unwrap();
    assert_eq!(day.len(), 1440);
    assert_eq!(day[0].start, NaiveDate::from_ymd_opt(2026, 10, 14).unwrap().and_hms_opt(0, 0, 0).unwrap());
    let week = instances(&app.state, &cals, date("2026-10-19"), date("2026-10-26"), berlin()).await.unwrap();
    assert_eq!(week.len(), ical::EXPAND_CAP);
    assert_eq!(week[0].start, NaiveDate::from_ymd_opt(2026, 10, 19).unwrap().and_hms_opt(0, 0, 0).unwrap());
    use rustical_store::CalendarWriteStore;
    app.state.raw().calendars.delete_object("alice", &cal, "m", false).await.unwrap();
    app.put_ics("alice", &cal, "s", &vevent("s", "Sekunde", "DTSTART:20260601T000000Z\nDTEND:20260601T000001Z\nRRULE:FREQ=SECONDLY;INTERVAL=7")).await;
    // the calendar read again: its synctoken moved (the instance cache keys it)
    let user = app.principal("alice").await;
    let cals = collections::calendars_for(&app.state, &user, false).await.unwrap();
    let sec = instances(&app.state, &cals, date("2026-10-14"), date("2026-10-15"), berlin()).await.unwrap();
    assert_eq!(sec.len(), ical::EXPAND_CAP);
    // 7-second steps from 2026-06-01 00:00:00Z: the first at or after 2026-10-13 22:00Z
    let first = sec[0].start.and_local_timezone(berlin()).unwrap().with_timezone(&chrono::Utc);
    let from = chrono::NaiveDate::from_ymd_opt(2026, 6, 1).unwrap().and_hms_opt(0, 0, 0).unwrap().and_utc();
    assert_eq!((first - from).num_seconds() % 7, 0);
    assert!(first - chrono::NaiveDate::from_ymd_opt(2026, 10, 13).unwrap().and_hms_opt(22, 0, 0).unwrap().and_utc() < chrono::Duration::seconds(7));
}

/// `skip_ahead` continues caldata's own sequence: an old sub-daily rule gives the dates caldata gives from its DTSTART
/// (each instant once), across DST changes, for every interval, zone and UNTIL, and for an EXDATE and RDATE in the window.
#[test]
fn skipping_ahead_keeps_the_rule_s_dates() {
    let cases = [
        "DTSTART;TZID=Europe/Berlin:20260301T013000\nRRULE:FREQ=HOURLY;INTERVAL=5",
        "DTSTART;TZID=Europe/Berlin:20260301T023000\nRRULE:FREQ=HOURLY",
        "DTSTART;TZID=Europe/Berlin:20260301T000700\nRRULE:FREQ=MINUTELY;INTERVAL=7;WKST=SU",
        "DTSTART;TZID=America/New_York:20260301T000000\nRRULE:FREQ=MINUTELY;INTERVAL=13;UNTIL=20261102T120000Z",
        "DTSTART:20260301T000003\nRRULE:FREQ=SECONDLY;INTERVAL=599",
        "DTSTART:20260301T000003Z\nRRULE:FREQ=HOURLY;INTERVAL=11\nEXDATE:20261025T140003Z\nRDATE:20261025T020000Z",
    ];
    for body in cases {
        let obj = CalendarObject::from_ics(vevent("x", "X", &format!("{body}\nDURATION:PT1M"))).unwrap();
        let CalendarInnerData::Event(main, ov) = obj.get_inner().get_inner() else { panic!() };
        // the spring and autumn DST changes of 2026 in Berlin and New York
        for (a, b) in [("2026-03-28", "2026-03-31"), ("2026-10-24", "2026-10-27"), ("2026-10-31", "2026-11-03")] {
            let (a, b) = (date(a).and_hms_opt(0, 0, 0).unwrap().and_utc(), date(b).and_hms_opt(0, 0, 0).unwrap().and_utc());
            let reference: Vec<String> = main.rruleset.clone().unwrap().after(a.with_timezone(&caldata::types::Tz::UTC)).before(b.with_timezone(&caldata::types::Tz::UTC)).all(u16::MAX).dates.iter().map(|d| d.naive_utc().to_string()).collect();
            // a set holds each instant once: caldata yields the spring gap's 02:30 (read as 03:30) beside 03:30
            let mut reference = reference;
            reference.dedup();
            let got: Vec<String> = ical::expand(main, ov, ical::Sel::Starts(Some(a), Some(b))).0.iter().map(|e| e.dtstart.0.as_datetime_floor().naive_utc().to_string()).collect();
            assert!(!reference.is_empty() || body.contains("UNTIL"), "{body}");
            let n = reference.len().min(ical::EXPAND_CAP);
            assert_eq!(got[..n.min(got.len())], reference[..n], "{body} {a}..{b}");
        }
    }
}

/// A rule `skip_ahead` cannot shorten (here BYDAY with MINUTELY) stops after `EXPAND_BUDGET` rule dates: the series
/// is cut instead of the request running for seconds (the old code walked every minute since DTSTART).
#[test]
fn the_budget_bounds_an_unskippable_rule() {
    let obj = CalendarObject::from_ics(vevent("x", "X", "DTSTART:20000101T000000Z\nDURATION:PT1M\nRRULE:FREQ=MINUTELY;BYDAY=MO,TU,WE,TH,FR,SA,SU")).unwrap();
    let CalendarInnerData::Event(main, ov) = obj.get_inner().get_inner() else { panic!() };
    let t0 = std::time::Instant::now();
    let a = date("2026-10-14").and_hms_opt(0, 0, 0).unwrap();
    let (got, cut) = ical::expand(main, ov, ical::Sel::Touching(a, a + Duration::days(1), berlin()));
    eprintln!("budget: {} rule dates in {:?}", ical::EXPAND_BUDGET, t0.elapsed());
    assert!(cut && got.is_empty());
    // a near start is not cut
    let obj = CalendarObject::from_ics(vevent("x", "X", "DTSTART:20261001T000000Z\nDURATION:PT1M\nRRULE:FREQ=MINUTELY;BYDAY=MO,TU,WE,TH,FR,SA,SU")).unwrap();
    let CalendarInnerData::Event(main, ov) = obj.get_inner().get_inner() else { panic!() };
    let (got, cut) = ical::expand(main, ov, ical::Sel::Touching(a, a + Duration::days(1), berlin()));
    assert!(!cut);
    assert_eq!(got.len(), 1440);
}

/// An occurrence a THISANDFUTURE override makes is opened and moved as the views show it: the editor's "only this
/// one" has that override's time, title and length (not the master's 09:00 "Kurs"), a drag keeps them, and the day
/// view's details are that occurrence's.
#[tokio::test]
async fn an_occurrence_of_a_this_and_future_override_opens_and_moves_as_shown() {
    let (app, cals) = app().await;
    let cal = cals[0].id.clone();
    app.put_ics("alice", &cal, "tf", &series("tf", "SUMMARY:Kurs\nDTSTART;TZID=Europe/Berlin:20261005T090000\nDTEND;TZID=Europe/Berlin:20261005T100000\nRRULE:FREQ=WEEKLY;COUNT=5", &["SUMMARY:Kurs neu\nRECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:20261012T090000\nDTSTART;TZID=Europe/Berlin:20261012T110000\nDTEND;TZID=Europe/Berlin:20261012T123000"])).await;
    use rustical_store::CalendarReadStore;
    let obj = app.state.raw().calendars.get_object("alice", &cal, "tf", false).await.unwrap();
    let t = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").unwrap();
    let (one, _) = occurrence_object(&obj, t("2026-10-26T11:00"), berlin()).unwrap();
    let one_rows: Vec<String> = object_instances(&one, &cals[0], "tf", date("2026-10-26"), date("2026-10-27"), berlin()).iter().map(|i| format!("{} {}→{}", i.summary, i.start.format("%H:%M"), i.end.format("%H:%M"))).collect();
    assert_eq!(one_rows, ["Kurs neu 11:00→12:30"]);
    // the day view's details of that occurrence
    // (09:00 on 5 October is the master's: not read as an occurrence of its own)
    let (_, own) = day_details(&app.state, &cals[0].auth, "tf", berlin(), false, &[t("2026-10-05T09:00"), t("2026-10-26T11:00")]).await.unwrap();
    assert_eq!(own.iter().map(|(at, d)| (*at, d.summary.clone(), d.start, d.end)).collect::<Vec<_>>(), [(t("2026-10-26T11:00"), "Kurs neu".to_string(), t("2026-10-26T11:00"), t("2026-10-26T12:30"))]);
    // dragged a day on: the same time, title and length a day later, nothing left on its day
    let user = app.principal("alice").await;
    move_event(&app.state, &user, "alice", &cal, "tf", 1, Some(t("2026-10-26T11:00")), None, berlin()).await.unwrap();
    let cals = collections::calendars_for(&app.state, &user, false).await.unwrap();
    assert_eq!(win(&app, &cals, "2026-10-26", "2026-10-28").await, ["Kurs neu 2026-10-27T11:00→2026-10-27T12:30"]);
}

/// caldata ends a rule that finds no date for 100 000 steps (rrule/iter MAX_ITER_LOOP): an endless rule that ends so
/// is reported as cut (logged), not as a series without occurrences; an RDATE on a date the rule makes too is one
/// occurrence, not two.
#[test]
fn a_rule_caldata_gives_up_on_is_cut_and_an_rdate_on_a_rule_date_counts_once() {
    let obj = CalendarObject::from_ics(vevent("x", "X", "DTSTART:20260101T090000Z\nDURATION:PT1H\nRRULE:FREQ=DAILY;BYMONTH=2;BYMONTHDAY=31")).unwrap();
    let CalendarInnerData::Event(main, ov) = obj.get_inner().get_inner() else { panic!() };
    let (got, cut) = ical::expand(main, ov, ical::Sel::Starts(None, None));
    assert!(got.is_empty() && cut);
    let obj = CalendarObject::from_ics(vevent("y", "Y", "DTSTART:20261005T090000Z\nDURATION:PT1H\nRRULE:FREQ=WEEKLY;COUNT=3\nRDATE:20261012T090000Z,20261014T090000Z")).unwrap();
    let CalendarInnerData::Event(main, ov) = obj.get_inner().get_inner() else { panic!() };
    let starts: Vec<String> = ical::expand_recurrence(main, None, None, ov).iter().map(|e| e.dtstart.0.utc().to_string()).collect();
    assert_eq!(starts, ["2026-10-05 09:00:00 UTC", "2026-10-12 09:00:00 UTC", "2026-10-14 09:00:00 UTC", "2026-10-19 09:00:00 UTC"]);
}

/// `PastCache`: a calendar's history is read once per synctoken, zone and dates, and again after a write.
#[tokio::test]
async fn the_past_cache_is_read_back_and_renewed_after_a_write() {
    let (app, cals) = app().await;
    let cal = cals[0].id.clone();
    app.put_ics("alice", &cal, "d", &vevent("d", "Täglich", "DTSTART;TZID=Europe/Berlin:20260101T080000\nDTEND;TZID=Europe/Berlin:20260101T081500\nRRULE:FREQ=DAILY")).await;
    let user = app.principal("alice").await;
    let cals = collections::calendars_for(&app.state, &user, false).await.unwrap();
    let (from, split, to) = (date("1900-01-01"), date("2026-12-13"), date("2026-12-15"));
    let a = past(&app.state, &cals, from, split, to, berlin()).await.unwrap();
    assert_eq!((a.len(), a[0].older, a[0].recent.len(), &*a[0].first.cal_name), (1, 346, 2, "Kal"));
    let key = cals[0].auth.cache_key();
    assert_eq!(app.state.caches.past.token_of(&key), Some(cals[0].synctoken));
    let b = past(&app.state, &cals, from, split, to, berlin()).await.unwrap();
    assert_eq!((b[0].older, b[0].recent.len(), &*b[0].first.summary), (346, 2, "Täglich"));
    app.put_ics("alice", &cal, "e", &vevent("e", "Einmal", "DTSTART;TZID=Europe/Berlin:20260301T080000\nDTEND;TZID=Europe/Berlin:20260301T081500")).await;
    let cals = collections::calendars_for(&app.state, &user, false).await.unwrap();
    assert_eq!(past(&app.state, &cals, from, split, to, berlin()).await.unwrap().len(), 2);
    assert_eq!(app.state.caches.past.token_of(&key), Some(cals[0].synctoken));
}

/// A THISANDFUTURE override without DTEND/DURATION makes zero-length occurrences, in the views and for "only this
/// one"; its VALARMs remind for the occurrences it makes, and one without VALARMs leaves them the master's (as the
/// new override "only this one" writes them).
#[tokio::test]
async fn a_this_and_future_override_s_length_and_alarms_go_with_its_occurrences() {
    let (app, cals) = app().await;
    let cal = cals[0].id.clone();
    let alarm = |t: &str| format!("BEGIN:VALARM\nACTION:DISPLAY\nDESCRIPTION:x\nTRIGGER:{t}\nEND:VALARM");
    app.put_ics("alice", &cal, "a", &series("a", &format!("SUMMARY:Serie\nDTSTART;TZID=Europe/Berlin:20261005T090000\nDTEND;TZID=Europe/Berlin:20261005T100000\nRRULE:FREQ=WEEKLY;COUNT=4\n{}", alarm("-PT15M")), &[&format!("SUMMARY:Ab jetzt\nRECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:20261012T090000\nDTSTART;TZID=Europe/Berlin:20261012T100000\n{}", alarm("-PT1H"))])).await;
    app.put_ics("alice", &cal, "b", &series("b", &format!("SUMMARY:Zweite\nDTSTART;TZID=Europe/Berlin:20261006T090000\nDTEND;TZID=Europe/Berlin:20261006T100000\nRRULE:FREQ=WEEKLY;COUNT=4\n{}", alarm("-PT15M")), &["SUMMARY:Zweite neu\nRECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:20261013T090000\nDTSTART;TZID=Europe/Berlin:20261013T110000\nDTEND;TZID=Europe/Berlin:20261013T120000"])).await;
    let w = instances(&app.state, &cals, date("2026-10-19"), date("2026-10-21"), berlin()).await.unwrap();
    assert_eq!(w.iter().map(|i| (rows(std::slice::from_ref(i))[0].clone(), i.alarms.clone())).collect::<Vec<_>>(), [("Ab jetzt 2026-10-19T10:00→2026-10-19T10:00".to_string(), vec![60]), ("Zweite neu 2026-10-20T11:00→2026-10-20T12:00".to_string(), vec![15])]);
    use rustical_store::CalendarReadStore;
    let t = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").unwrap();
    for (id, at, want) in [("a", "2026-10-19T10:00", ("Ab jetzt", t("2026-10-19T10:00"), t("2026-10-19T10:00"), vec![60])), ("b", "2026-10-20T11:00", ("Zweite neu", t("2026-10-20T11:00"), t("2026-10-20T12:00"), vec![15]))] {
        let obj = app.state.raw().calendars.get_object("alice", &cal, id, false).await.unwrap();
        let (one, _) = occurrence_object(&obj, t(at), berlin()).unwrap();
        let d = detail_of(&one, &cals[0].auth, id, berlin(), false).unwrap();
        assert_eq!((d.summary.as_str(), d.start, d.end, d.alarms.iter().map(|a| a.minutes).collect::<Vec<_>>()), (want.0, want.1, want.2, want.3), "{id}");
    }
}

/// Dragging the THISANDFUTURE override's own occurrence moves that override, and the occurrences after it with it:
/// its start shift is theirs (RFC 5545 §3.8.4.4). An occurrence after it moves alone.
#[tokio::test]
async fn moving_a_this_and_future_override_moves_its_followers() {
    let (app, cals) = app().await;
    let cal = cals[0].id.clone();
    app.put_ics("alice", &cal, "tf", &series("tf", "SUMMARY:Kurs\nDTSTART;TZID=Europe/Berlin:20261005T090000\nDTEND;TZID=Europe/Berlin:20261005T100000\nRRULE:FREQ=WEEKLY;COUNT=4", &["SUMMARY:Kurs neu\nRECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:20261012T090000\nDTSTART;TZID=Europe/Berlin:20261012T110000\nDTEND;TZID=Europe/Berlin:20261012T120000"])).await;
    let user = app.principal("alice").await;
    let t = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").unwrap();
    move_event(&app.state, &user, "alice", &cal, "tf", 1, Some(t("2026-10-12T11:00")), None, berlin()).await.unwrap();
    let cals = collections::calendars_for(&app.state, &user, false).await.unwrap();
    assert_eq!(win(&app, &cals, "2026-10-05", "2026-11-01").await, ["Kurs 2026-10-05T09:00→2026-10-05T10:00", "Kurs neu 2026-10-13T11:00→2026-10-13T12:00", "Kurs neu 2026-10-20T11:00→2026-10-20T12:00", "Kurs neu 2026-10-27T11:00→2026-10-27T12:00"]);
}

/// `PastCache` keeps many calendars within its bytes (least recently used first) and a newly read entry replaces a
/// calendar's old one whatever its synctoken (a recreated calendar starts lower).
#[test]
fn the_past_cache_keeps_many_calendars_and_takes_the_newest_read() {
    let c = PastCache::default();
    let past = |n: usize| std::sync::Arc::new(vec![Past { first: crate::testkit::instance("a", "x", "X", "2026-10-01T09:00", "2026-10-01T10:00"), older: n, latest_older: None, recent: vec![] }]);
    let k = |t: i64| (t, berlin(), date("1900-01-01"), date("2026-10-01"), date("2026-10-03"));
    for n in 0..100 {
        c.put(format!("cal{n}"), k(5), past(n));
    }
    assert!(c.get("cal0", &k(5)).is_some_and(|p| p[0].older == 0), "a hundred small calendars fit");
    c.put("cal0".into(), k(1), past(7));
    assert_eq!(c.token_of("cal0"), Some(1));
    assert!(c.get("cal0", &k(5)).is_none());
    assert_eq!(c.get("cal0", &k(1)).map(|p| p[0].older), Some(7));
}

/// The views' expansions have their own pool: two whole-calendar jobs (`offload_bulk`) running and waiting do not
/// hold up a view's window.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_view_is_served_while_bulk_jobs_run() {
    let (app, cals) = app().await;
    app.put_ics("alice", &cals[0].id, "w", &vevent("w", "Woche", "DTSTART;TZID=Europe/Berlin:20261005T090000\nDTEND;TZID=Europe/Berlin:20261005T100000\nRRULE:FREQ=WEEKLY")).await;
    let user = app.principal("alice").await;
    let cals = collections::calendars_for(&app.state, &user, false).await.unwrap();
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let rx = std::sync::Arc::new(std::sync::Mutex::new(rx));
    let jobs: Vec<_> = (0..2).map(|_| { let rx = rx.clone(); tokio::spawn(offload_bulk(move || { let _ = rx.lock().unwrap().recv(); })) }).collect();
    let view = tokio::time::timeout(std::time::Duration::from_secs(20), instances(&app.state, &cals, date("2026-10-12"), date("2026-10-19"), berlin())).await;
    for _ in 0..2 {
        let _ = tx.send(());
    }
    for j in jobs {
        j.await.unwrap().unwrap();
    }
    assert_eq!(view.expect("the view waited for the bulk jobs").unwrap().len(), 1);
}
