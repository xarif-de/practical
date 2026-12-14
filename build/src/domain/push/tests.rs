//! When reminders fire: planned by trigger date (far reaches, absolute triggers), never for a cancelled event, DST
//! per RFC 5545 §3.3.6, the catch-up after a downtime, and the sent-log written before the delivery.

use super::*;
use crate::testkit::{TestApp, vevent, vtodo};
use std::sync::{Arc, Mutex};

const VALARM: &str = "BEGIN:VALARM\nACTION:DISPLAY\nDESCRIPTION:x\nTRIGGER";

fn alarm(trigger: &str) -> String {
    format!("{VALARM}{trigger}\nEND:VALARM")
}

fn at(s: &str) -> chrono::DateTime<Utc> {
    chrono::DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
}

/// alice (Europe/Berlin, the default zone) with one subscription and a calendar holding `items`.
async fn app_with(items: &[(&str, String)]) -> TestApp {
    let app = TestApp::new().await;
    app.user("alice", "Alice").await;
    let cal = app.calendar("alice", "Plan", "#3478f6", &["VEVENT", "VTODO"]).await;
    for (id, ics) in items {
        app.put_ics("alice", &cal, id, ics).await;
    }
    sqlx::query("INSERT INTO practical_push_subscriptions (id, principal, endpoint, p256dh, auth) VALUES ('s', 'alice', 'https://fcm.googleapis.com/fcm/send/s', ?, ?)").bind(super::guard::P256DH).bind(super::guard::AUTH).execute(&app.state.db).await.unwrap();
    app
}

/// alice's planned reminders at `now`: "object trigger" (RFC 3339 UTC), sorted.
async fn planned(app: &TestApp, now: &str) -> Vec<String> {
    let sub = vec![Sub { endpoint: "https://fcm.googleapis.com/fcm/send/s".into(), p256dh: String::new(), auth: String::new() }];
    let (p, err) = plan_for(&app.state, at(now), "alice".into(), sub).await.unwrap();
    assert_eq!(err, None);
    let mut v: Vec<String> = p.unwrap().fires.iter().map(|f| format!("{} {}", f.object_id, f.trigger.to_rfc3339())).collect();
    v.sort();
    v
}

/// The plan used to read events only for the dates today−1 … today+3: a reminder further ahead of its event never fired.
#[tokio::test]
async fn a_reminder_far_ahead_of_its_event_fires() {
    let app = app_with(&[
        ("week", vevent("week", "Woche", &format!("DTSTART;TZID=Europe/Berlin:20261021T100000\nDTEND;TZID=Europe/Berlin:20261021T110000\n{}", alarm(":-P7D")))),
        // a month, over the change to winter time: 10:00 the same wall clock
        ("month", vevent("month", "Monat", &format!("DTSTART;TZID=Europe/Berlin:20261113T100000\nDTEND;TZID=Europe/Berlin:20261113T110000\n{}", alarm(":-P30D")))),
        // an absolute trigger seven weeks before its event
        ("abs", vevent("abs", "Absolut", &format!("DTSTART:20261201T100000Z\nDTEND:20261201T110000Z\n{}", alarm(";VALUE=DATE-TIME:20261014T081500Z")))),
        // after the start: counts back from it
        ("after", vevent("after", "Danach", &format!("DTSTART:20261007T090000Z\nDTEND:20261007T100000Z\n{}", alarm(":P7DT30M")))),
    ])
    .await;
    let p = planned(&app, "2026-10-14T08:00:17Z").await;
    for want in ["week 2026-10-14T08:00:00+00:00", "month 2026-10-14T08:00:00+00:00", "abs 2026-10-14T08:15:00+00:00", "after 2026-10-14T09:30:00+00:00"] {
        assert!(p.contains(&want.to_string()), "{want} in {p:?}");
    }
    // and the round sends it
    let mut plan = Plan::default();
    let mut watch = crate::db::Watch::new(app.state.db.clone());
    let (fired, _) = tick_with(&app.state, &mut plan, watch.stamp().await, at("2026-10-14T08:00:17Z"), |_, _| async { Ok(()) }).await.unwrap();
    let mut tags: Vec<&str> = fired.iter().map(|f| f.tag.rsplit('/').next().unwrap()).collect();
    tags.sort();
    assert_eq!(tags, ["month", "week"]);
}

/// A calendar's reaches come from `ReachCache`, caught up after a write; a calendar without alarms is not expanded.
#[tokio::test]
async fn the_reach_cache_is_read_back_and_caught_up() {
    let app = app_with(&[("a", vevent("a", "A", &format!("DTSTART:20261021T100000Z\nDTEND:20261021T110000Z\n{}\n{}", alarm(":-P7D"), alarm(":-PT15M"))))]).await;
    let tz = chrono_tz::Europe::Berlin;
    let cal = || async { collections::calendars_for(&app.state, &app.state.principals().get_principal("alice").await.unwrap().unwrap(), false).await.unwrap().into_iter().find(|c| c.displayname == "Plan").unwrap() };
    let first = reach(&app.state, &cal().await, tz).await.unwrap();
    assert_eq!(first.days, [0, 7]);
    assert!(Arc::ptr_eq(&first, &reach(&app.state, &cal().await, tz).await.unwrap()), "read back, not computed again");
    let id = cal().await.id;
    app.put_ics("alice", &id, "b", &vevent("b", "B", &format!("DTSTART:20261021T100000Z\nDTEND:20261021T110000Z\n{}", alarm(":PT2H")))).await;
    app.put_ics("alice", &id, "a", &vevent("a", "A", "DTSTART:20261021T100000Z\nDTEND:20261021T110000Z")).await;
    assert_eq!(reach(&app.state, &cal().await, tz).await.unwrap().days, [-1]);
    let today = NaiveDate::from_ymd_opt(2026, 10, 14).unwrap();
    let d = |n: i64| today + Duration::days(n);
    assert_eq!(windows(today, &[-1, 0, 7, 30]), [(d(-3), d(4)), (d(5), d(11)), (d(28), d(34))]);
    assert_eq!(windows(today, &[]), []);
}

/// A cancelled event, or a cancelled occurrence of a series, does not remind; the series' other occurrences do.
#[tokio::test]
async fn a_cancelled_event_does_not_remind() {
    let app = app_with(&[
        ("c", vevent("c", "Abgesagt", &format!("STATUS:CANCELLED\nDTSTART:20261014T100000Z\nDTEND:20261014T110000Z\n{}", alarm(":-PT15M")))),
        (
            "s",
            vevent("s", "Serie", &format!("DTSTART:20261013T100000Z\nDTEND:20261013T110000Z\nRRULE:FREQ=DAILY;COUNT=3\n{}\nEND:VEVENT\nBEGIN:VEVENT\nUID:s\nDTSTAMP:20260901T000000Z\nRECURRENCE-ID:20261014T100000Z\nSTATUS:CANCELLED\nSUMMARY:Serie\nDTSTART:20261014T100000Z\nDTEND:20261014T110000Z", alarm(":-PT10M"))),
        ),
    ])
    .await;
    assert_eq!(planned(&app, "2026-10-14T09:00:17Z").await, ["s 2026-10-13T09:50:00+00:00", "s 2026-10-15T09:50:00+00:00"]);
}

/// RFC 5545 §3.3.6: a day is nominal (the same wall clock), an hour exact — across both DST changes, for events and
/// tasks; an absolute trigger in the hour autumn repeats fires at its own instant.
#[tokio::test]
async fn days_are_nominal_and_hours_exact_across_dst() {
    let app = app_with(&[
        // Sunday 2026-10-25 09:00 CET = 08:00Z; the day before is CEST
        ("day", vevent("day", "Tag", &format!("DTSTART;TZID=Europe/Berlin:20261025T090000\nDTEND;TZID=Europe/Berlin:20261025T100000\n{}", alarm(":-P1D")))),
        ("h24", vevent("h24", "24 h", &format!("DTSTART;TZID=Europe/Berlin:20261025T090000\nDTEND;TZID=Europe/Berlin:20261025T100000\n{}", alarm(":-PT24H")))),
        // the end anchors RELATED=END: 10:00 CET − 1 day = 10:00 CEST
        ("end", vevent("end", "Ende", &format!("DTSTART;TZID=Europe/Berlin:20261025T090000\nDTEND;TZID=Europe/Berlin:20261025T100000\n{}", alarm(";RELATED=END:-P1D")))),
        ("abs", vtodo("abs", "Zweimal", &format!("DUE:20261026T120000Z\n{}", alarm(";VALUE=DATE-TIME:20261025T013000Z")))),
    ])
    .await;
    // abs: 02:30 CET, the second 02:30 of that night (a task's reminders are planned by their date, today−1 … today+4)
    assert_eq!(planned(&app, "2026-10-24T07:00:17Z").await, ["abs 2026-10-25T01:30:00+00:00", "day 2026-10-24T07:00:00+00:00", "end 2026-10-24T08:00:00+00:00", "h24 2026-10-24T08:00:00+00:00"]);

    // spring: a task due 04:00 CEST (02:00Z) with −2 h reminds at 00:00Z, not in the skipped hour
    let app = app_with(&[
        ("t", vtodo("t", "Früh", &format!("DUE;TZID=Europe/Berlin:20260329T040000\n{}", alarm(";RELATED=END:-PT2H")))),
        // 09:00 CEST − 1 day = 09:00 CET (08:00Z; 24 h would be 07:00Z)
        ("d", vtodo("d", "Tag", &format!("DUE;TZID=Europe/Berlin:20260329T090000\n{}", alarm(";RELATED=END:-P1D")))),
    ])
    .await;
    assert_eq!(planned(&app, "2026-03-29T00:00:17Z").await, ["d 2026-03-28T08:00:00+00:00", "t 2026-03-29T00:00:00+00:00"]);
    // a nominal shift into the skipped hour takes the offset before it (RFC 5545 §3.3.5)
    assert_eq!(crate::domain::ical::wall_to_utc(NaiveDate::from_ymd_opt(2026, 3, 29).unwrap().and_hms_opt(2, 30, 0).unwrap(), chrono_tz::Europe::Berlin), Some(at("2026-03-29T01:30:00Z")));
}

/// One event's reminder at 08:00Z, another's at 07:40Z and one at 07:10Z: what a restart at 08:05Z fires.
async fn gap_app() -> TestApp {
    app_with(&[
        ("a", vevent("a", "A", &format!("DTSTART:20261014T081000Z\nDTEND:20261014T090000Z\n{}", alarm(":-PT10M")))),
        ("b", vevent("b", "B", &format!("DTSTART:20261014T075000Z\nDTEND:20261014T090000Z\n{}", alarm(":-PT10M")))),
        ("c", vevent("c", "C", &format!("DTSTART:20261014T072000Z\nDTEND:20261014T090000Z\n{}", alarm(":-PT10M")))),
    ])
    .await
}

async fn round(app: &TestApp, plan: &mut Plan, now: &str) -> Vec<String> {
    let (fired, _) = tick_with(&app.state, plan, None, at(now), |_, _| async { Ok(()) }).await.unwrap();
    fired.iter().map(|f| f.tag.rsplit('/').next().unwrap().to_string()).collect()
}

/// After a downtime the first round fires what fell due since the last round before it, at most `CATCH_UP` back;
/// once only, and not at all without a recorded round (a first start).
#[tokio::test]
async fn a_downtime_is_caught_up_at_most_30_minutes_back() {
    let app = gap_app().await;
    sqlx::query(TICK_SQL).bind("2026-10-14T07:00:17+00:00").execute(&app.state.db).await.unwrap();
    let mut plan = Plan::default();
    // c (07:10Z) is 55 min old: dropped; b (07:40Z) and a (08:00Z) are within 30 min
    assert_eq!(round(&app, &mut plan, "2026-10-14T08:05:17Z").await, ["b", "a"]);
    assert_eq!(round(&app, &mut plan, "2026-10-14T08:06:17Z").await, Vec::<String>::new());

    // the last round shortly before: nothing older than it
    let app = gap_app().await;
    sqlx::query(TICK_SQL).bind("2026-10-14T07:50:17+00:00").execute(&app.state.db).await.unwrap();
    assert_eq!(round(&app, &mut Plan::default(), "2026-10-14T08:05:17Z").await, ["a"]);

    // no round recorded
    let app = gap_app().await;
    assert_eq!(round(&app, &mut Plan::default(), "2026-10-14T08:05:17Z").await, Vec::<String>::new());
}

/// The round's own time goes through the watch's connection: the push loop's stamp does not move for it (no rebuild
/// every minute), the pool reads it back, and another watch sees the commit.
#[tokio::test]
async fn the_rounds_own_record_moves_no_stamp() {
    let app = TestApp::new().await;
    let mut own = crate::db::Watch::new(app.state.db.clone());
    let mut other = crate::db::Watch::new(app.state.db.clone());
    let (s0, o0) = (own.stamp().await, other.stamp().await);
    own.write_unseen(TICK_SQL, "2026-10-14T07:00:17+00:00").await.unwrap();
    assert_eq!(own.stamp().await, s0);
    assert_ne!(other.stamp().await, o0);
    assert_eq!(catch_up_from(&app.state, at("2026-10-14T07:20:00Z")).await, Some(at("2026-10-14T07:00:17Z")));
    assert_eq!(catch_up_from(&app.state, at("2026-10-14T07:01:00Z")).await, None, "within the normal window");
}

/// The loop stores its round's time on the first round after a start and then every `TICK_EVERY`, not every minute:
/// each store is a commit another watch (the change poller's) wakes for.
#[tokio::test]
async fn the_rounds_time_is_stored_every_five_minutes_not_every_round() {
    let app = TestApp::new().await;
    let mut own = crate::db::Watch::new(app.state.db.clone());
    let mut poller = crate::db::Watch::new(app.state.db.clone());
    let mut stored = None;
    let mut wakes = 0;
    let mut last = poller.stamp().await;
    // 11 rounds a minute apart (each reads its stamp first, as the loop does): stored at 07:00, 07:05, 07:10
    for m in 0..=10 {
        own.stamp().await;
        store_round(&app.state, &mut own, &mut stored, at(&format!("2026-10-14T07:{m:02}:17Z"))).await;
        let s = poller.stamp().await;
        wakes += usize::from(s != last);
        last = s;
    }
    assert_eq!(wakes, 3);
    assert_eq!(stored, Some(at("2026-10-14T07:10:17Z")));
    assert_eq!(*app.state.push_round.lock().unwrap(), Some(at("2026-10-14T07:10:17Z")), "every round in memory");
    *app.state.push_round.lock().unwrap() = None; // a new process: the stored time
    assert_eq!(catch_up_from(&app.state, at("2026-10-14T07:20:00Z")).await, Some(at("2026-10-14T07:10:17Z")));
    // the clock went back: stored at once
    own.stamp().await;
    store_round(&app.state, &mut own, &mut stored, at("2026-10-14T07:08:17Z")).await;
    assert_eq!(stored, Some(at("2026-10-14T07:08:17Z")));
}

/// A reminder at 07:38Z that never went out while the server ran (its event saved after the trigger passed: no round
/// had it in its window), and one at 08:00Z.
async fn late_app() -> TestApp {
    app_with(&[
        ("late", vevent("late", "Spät", &format!("DTSTART:20261014T074800Z\nDTEND:20261014T090000Z\n{}", alarm(":-PT10M")))),
        ("a", vevent("a", "A", &format!("DTSTART:20261014T081000Z\nDTEND:20261014T090000Z\n{}", alarm(":-PT10M")))),
    ])
    .await
}

/// A round that panicked starts the plan over: its catch-up reads back to the last round this process ran, not to
/// the older stored time, so a reminder no round sent while running stays unsent (as when every round was stored).
#[tokio::test]
async fn a_plan_started_over_catches_up_from_the_last_round_run_not_the_stored_one() {
    let app = late_app().await;
    sqlx::query(TICK_SQL).bind("2026-10-14T07:36:17+00:00").execute(&app.state.db).await.unwrap();
    // the round at 07:40:17 completed (store_round: not due for storing, kept in memory); the next one panicked
    *app.state.push_round.lock().unwrap() = Some(at("2026-10-14T07:40:17Z"));
    assert_eq!(round(&app, &mut Plan::default(), "2026-10-14T07:42:17Z").await, Vec::<String>::new());
}

/// The shutdown stores the last round: the next start catches up from exactly there, so a reminder no round sent
/// while running stays unsent, and what fell due in the downtime fires.
#[tokio::test]
async fn the_shutdown_stores_the_last_round_for_the_next_starts_catch_up() {
    let app = late_app().await;
    sqlx::query(TICK_SQL).bind("2026-10-14T07:36:17+00:00").execute(&app.state.db).await.unwrap();
    *app.state.push_round.lock().unwrap() = Some(at("2026-10-14T07:40:17Z"));
    store_last_round(&app.state).await;
    *app.state.push_round.lock().unwrap() = None; // the next process
    assert_eq!(round(&app, &mut Plan::default(), "2026-10-14T08:05:17Z").await, ["a"]);
}

/// A process killed between two stores (no shutdown): the stored time is up to `TICK_EVERY` older than its last round.
/// The catch-up reads back to it, the sent-log keeps what that round sent from going out again, and what fell due in
/// the downtime still fires.
#[tokio::test]
async fn a_tick_stored_minutes_before_the_last_round_repeats_and_misses_nothing() {
    let app = gap_app().await;
    // the last round before the downtime (07:40:17) sends b (07:40Z); the stored time is from 07:36:17
    assert_eq!(round(&app, &mut Plan::default(), "2026-10-14T07:40:17Z").await, ["b"]);
    sqlx::query(TICK_SQL).bind("2026-10-14T07:36:17+00:00").execute(&app.state.db).await.unwrap();
    // the start after it: b is not repeated, a (08:00Z) fires, c (07:10Z) stays before the stored time
    let mut plan = Plan::default();
    assert_eq!(round(&app, &mut plan, "2026-10-14T08:05:17Z").await, ["a"]);
    assert_eq!(round(&app, &mut plan, "2026-10-14T08:06:17Z").await, Vec::<String>::new());
}

/// The sent-log row is written before the delivery: a reminder whose row cannot be written is not sent (it was,
/// and again every round of its window); once the row can be written it goes out once.
#[tokio::test]
async fn a_reminder_that_cannot_be_recorded_is_not_sent() {
    let app = gap_app().await;
    sqlx::query("CREATE TRIGGER no_log BEFORE INSERT ON practical_alarms_sent BEGIN SELECT RAISE(ABORT, 'disk full'); END").execute(&app.state.db).await.unwrap();
    let sent = Arc::new(Mutex::new(0));
    let deliver = |s: Arc<Mutex<i32>>| move |_: Sub, _: String| {
        let s = s.clone();
        async move {
            *s.lock().unwrap() += 1;
            Ok(())
        }
    };
    let mut plan = Plan::default();
    assert!(tick_with(&app.state, &mut plan, None, at("2026-10-14T08:00:17Z"), deliver(sent.clone())).await.is_err());
    assert_eq!(*sent.lock().unwrap(), 0);
    sqlx::query("DROP TRIGGER no_log").execute(&app.state.db).await.unwrap();
    for now in ["2026-10-14T08:00:47Z", "2026-10-14T08:01:17Z"] {
        tick_with(&app.state, &mut plan, None, at(now), deliver(sent.clone())).await.unwrap();
    }
    assert_eq!(*sent.lock().unwrap(), 1);
}

/// An occurrence moved a month away from its RECURRENCE-ID reminds on its new day (its own VALARM, or the series'),
/// and not on the day it left: the plan reads only windows around today, which used to hold the override only
/// beside its original date.
#[tokio::test]
async fn a_moved_occurrence_reminds_on_its_new_day() {
    let body = format!("BEGIN:VEVENT\nUID:s\nDTSTAMP:20260901T000000Z\nSUMMARY:Serie\nDTSTART;TZID=Europe/Berlin:20261005T100000\nDTEND;TZID=Europe/Berlin:20261005T110000\nRRULE:FREQ=WEEKLY;COUNT=10\n{}\nEND:VEVENT\nBEGIN:VEVENT\nUID:s\nDTSTAMP:20260901T000000Z\nRECURRENCE-ID;TZID=Europe/Berlin:20261012T100000\nSUMMARY:Verschoben\nDTSTART;TZID=Europe/Berlin:20261112T100000\nDTEND;TZID=Europe/Berlin:20261112T110000\nEND:VEVENT\nBEGIN:VEVENT\nUID:s\nDTSTAMP:20260901T000000Z\nRECURRENCE-ID;TZID=Europe/Berlin:20261019T100000\nSUMMARY:Eigene Erinnerung\nDTSTART;TZID=Europe/Berlin:20261204T100000\nDTEND;TZID=Europe/Berlin:20261204T110000\n{}\nEND:VEVENT", alarm(":-PT15M"), alarm(":-PT1H"));
    let app = app_with(&[("s", crate::testkit::ics(&body))]).await;
    // 12 Nov 09:45 CET = 08:45Z (the series' alarm); 4 Dec 09:00 CET = 08:00Z (the override's own)
    assert!(planned(&app, "2026-11-12T08:40:17Z").await.contains(&"s 2026-11-12T08:45:00+00:00".to_string()));
    assert!(planned(&app, "2026-12-04T07:58:17Z").await.contains(&"s 2026-12-04T08:00:00+00:00".to_string()));
    // the days they left: nothing at 09:45 CEST (07:45Z)
    assert!(!planned(&app, "2026-10-12T07:40:17Z").await.contains(&"s 2026-10-12T07:45:00+00:00".to_string()));
    assert!(!planned(&app, "2026-10-19T07:40:17Z").await.iter().any(|p| p.starts_with("s 2026-10-19")));
}

/// `ReachCache`'s catch-up keeps the synctoken read BEFORE the change list (as `tasks::TaskCache`): RustiCal's
/// `sync_changes` reads its token after the list, so an event written between the two lost its reach, and its
/// reminder a week ahead was never planned (`testkit::SyncGate` holds the read there).
#[tokio::test]
async fn a_reminder_written_during_the_reach_catch_up_fires() {
    let app = app_with(&[("plain", vevent("plain", "Ohne", "DTSTART:20261023T160000Z\nDTEND:20261023T170000Z"))]).await;
    let gate = crate::testkit::SyncGate::on(&app.state.db).await;
    let tz = chrono_tz::Europe::Berlin;
    let alice = app.principal("alice").await;
    let cal = || async { collections::calendars_for(&app.state, &alice, false).await.unwrap().into_iter().find(|c| c.displayname == "Plan").unwrap() };
    assert_eq!(reach(&app.state, &cal().await, tz).await.unwrap().days, Vec::<i64>::new());
    // the token moves, and a week-ahead reminder lands between the catch-up's two reads
    let id = cal().await.id;
    app.put_ics("alice", &id, "plain2", &vevent("plain2", "Ohne 2", "DTSTART:20261024T160000Z\nDTEND:20261024T170000Z")).await;
    let lead = vevent("lead", "Woche", &format!("DTSTART;TZID=Europe/Berlin:20261021T100000\nDTEND;TZID=Europe/Berlin:20261021T110000\n{}", alarm(":-P7D")));
    let c = cal().await;
    gate.write_during(reach(&app.state, &c, tz), app.put_ics("alice", &id, "lead", &lead)).await.unwrap();
    assert_eq!(reach(&app.state, &cal().await, tz).await.unwrap().days, [7]);
    // and the round sends it
    let mut plan = Plan::default();
    let mut watch = crate::db::Watch::new(app.state.db.clone());
    let sent = Arc::new(Mutex::new(vec![]));
    let (fired, n) = tick_with(&app.state, &mut plan, watch.stamp().await, at("2026-10-14T08:00:17Z"), |_, p| {
        let sent = sent.clone();
        async move {
            sent.lock().unwrap().push(p);
            Ok(())
        }
    })
    .await
    .unwrap();
    assert_eq!((fired.iter().map(|f| f.tag.rsplit('/').next().unwrap().to_string()).collect::<Vec<_>>(), n), (vec!["lead".to_string()], 1));
    assert!(sent.lock().unwrap()[0].contains("Woche"));
}
