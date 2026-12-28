//! One change to many entries (`domain::bulk`, `/api/bulk/*`) and the search field's filters: the merged form, only the
//! changed fields written, one change in the history undone in one step, refusals named while the others go through.

use super::seed::{seed, seed_shared};
use crate::testkit::{TestApp, vevent};
use axum::http::StatusCode;
use rustical_store::CalendarReadStore;
use serde_json::{Value, json};

async fn ics(app: &TestApp, owner: &str, cal: &str, id: &str) -> Option<String> {
    app.state.raw().calendars.get_object(owner, cal, id, false).await.ok().map(|o| o.get_ics().replace("\r\n ", ""))
}

/// [`read`](crate::domain::bulk::read) then edit; the answer of the edit
macro_rules! edit {
    ($c:expr, $kind:expr, $keys:expr, $patch:expr) => {{
        let form = $c.json(axum::http::Method::POST, "/api/bulk/read", json!({ "kind": $kind, "keys": $keys })).await.ok().json();
        let mut body = $patch;
        body["kind"] = json!($kind);
        body["items"] = form["items"].clone();
        $c.json(axum::http::Method::POST, "/api/bulk/edit", body).await.ok().json()
    }};
}

#[tokio::test]
async fn the_form_shows_what_the_entries_share() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let k = |cal: &str, id: &str| format!("alice/{cal}/{id}");
    let f = c.json(axum::http::Method::POST, "/api/bulk/read", json!({ "kind": "event", "keys": [k(&s.privat, "urlaub"), k(&s.privat, "zahnarzt"), k(&s.privat, "zahnarzt"), k(&s.arbeit, "standup"), "alice/nope/x"] })).await.ok().json();
    assert_eq!((f["items"].as_array().unwrap().len(), &f["skipped"], &f["series"]), (3, &json!(1), &json!(1)), "{f}");
    assert_eq!(f["fields"]["title"], Value::Null);
    assert_eq!(f["fields"]["source"], Value::Null);
    assert_eq!(f["fields"]["transp"], json!(""), "none has one: shared, empty");
    assert_eq!(f["categories"], json!([{ "name": "Arbeit", "count": 1 }, { "name": "Urlaub", "count": 1 }]));
    let one = c.json(axum::http::Method::POST, "/api/bulk/read", json!({ "kind": "event", "keys": [k(&s.privat, "zahnarzt")] })).await.ok().json();
    assert_eq!((&one["fields"]["from"], &one["fields"]["to"], &one["fields"]["date"], &one["fields"]["class"]), (&json!("08:30"), &json!("09:15"), &json!("2026-10-16"), &json!("PRIVATE")));
}

#[tokio::test]
async fn only_the_changed_fields_are_written_and_one_undo_takes_all_back() {
    let s = seed().await;
    let (mut c, a) = (s.app.login("alice").await, &s.app);
    let keys = [format!("alice/{}/urlaub", s.privat), format!("alice/{}/zahnarzt", s.privat), format!("alice/{}/standup", s.arbeit)];
    let before = [ics(a, "alice", &s.privat, "urlaub").await.unwrap(), ics(a, "alice", &s.privat, "zahnarzt").await.unwrap(), ics(a, "alice", &s.arbeit, "standup").await.unwrap()];
    let r = edit!(c, "event", keys, json!({ "set": { "transp": "TRANSPARENT", "location": "Dresden" }, "add": ["Reise"], "remove": ["urlaub"] }));
    assert_eq!((&r["changed"], r["failed"].as_array().unwrap().len()), (&json!(3), 0), "{r}");
    for (id, cal) in [("urlaub", &s.privat), ("zahnarzt", &s.privat), ("standup", &s.arbeit)] {
        let t = ics(a, "alice", cal, id).await.unwrap();
        assert!(t.contains("TRANSP:TRANSPARENT") && t.contains("LOCATION:Dresden"), "{t}");
        assert!(t.contains(if id == "standup" { "CATEGORIES:Arbeit,Reise" } else { "CATEGORIES:Reise" }), "added, the others kept: {t}");
    }
    let z = ics(a, "alice", &s.privat, "zahnarzt").await.unwrap();
    assert!(z.contains("COLOR:tomato") && z.contains("CLASS:PRIVATE") && z.contains("SUMMARY:Zahnarzt Dr. Weiß") && z.contains("20261016T083000"), "the rest stays: {z}");
    let st = ics(a, "alice", &s.arbeit, "standup").await.unwrap();
    assert!(st.contains("RRULE:FREQ=WEEKLY;BYDAY=WE") && st.contains("EXDATE") && st.contains("BEGIN:VALARM"), "{st}");
    // again: nothing to do, nothing written
    let again = edit!(c, "event", keys, json!({ "set": { "transp": "TRANSPARENT" }, "add": ["reise"] }));
    assert_eq!((&again["changed"], &again["same"], &again["change"]), (&json!(0), &json!(3), &Value::Null), "{again}");
    let u = c.json(axum::http::Method::POST, &format!("/api/history/{}/undo", r["change"]), json!({ "confirm": false })).await;
    assert_eq!(u.status, StatusCode::OK, "{}", u.body);
    for (n, (id, cal)) in [("urlaub", &s.privat), ("zahnarzt", &s.privat), ("standup", &s.arbeit)].into_iter().enumerate() {
        let t = ics(a, "alice", cal, id).await.unwrap();
        assert!(!t.contains("Dresden") && !t.contains("TRANSPARENT") && !t.contains("Reise"), "{t}");
        assert_eq!(t.contains("CATEGORIES:Urlaub"), before[n].contains("CATEGORIES:Urlaub"));
    }
}

#[tokio::test]
async fn a_date_moves_like_drag_and_drop_and_a_time_keeps_the_length_and_the_exceptions() {
    let s = seed().await;
    let (mut c, a) = (s.app.login("alice").await, &s.app);
    a.put_ics("alice", &s.privat, "kurs", &vevent("kurs", "Kurs", "DTSTART;TZID=Europe/Berlin:20261005T090000\nDTEND;TZID=Europe/Berlin:20261005T103000\nRRULE:FREQ=WEEKLY;BYDAY=MO;UNTIL=20261026T080000Z\nEXDATE;TZID=Europe/Berlin:20261012T090000")).await;
    let days = async |c: &mut crate::testkit::Client| {
        let d = c.get_json(&format!("/api/events/alice/{}/kurs", s.privat)).await.ok().json();
        (d["start"].clone(), d["end"].clone(), d["exdates"].clone(), d["rrule_until"].clone(), d["rrule"].as_str().unwrap().to_string())
    };
    // later in the day: the length, the struck day and the last occurrence stay
    let r = edit!(c, "event", [format!("alice/{}/kurs", s.privat)], json!({ "set": { "from": "18:00" } }));
    assert_eq!(r["changed"], 1, "{r}");
    let d = days(&mut c).await;
    assert_eq!((d.0, d.1, d.2, d.3), (json!("2026-10-05T18:00:00"), json!("2026-10-05T19:30:00"), json!(["2026-10-12T18:00:00"]), json!("2026-10-26")));
    // two days on: Wednesdays
    let r = edit!(c, "event", [format!("alice/{}/kurs", s.privat)], json!({ "set": { "date": "2026-10-07", "status": "TENTATIVE" } }));
    assert_eq!(r["changed"], 1, "{r}");
    let d = days(&mut c).await;
    assert_eq!((d.0, d.2), (json!("2026-10-07T18:00:00"), json!(["2026-10-14T18:00:00"])));
    assert!(d.4.contains("BYDAY=WE"), "{}", d.4);
}

#[tokio::test]
async fn a_refused_entry_is_named_and_the_others_are_written() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let keys = [format!("alice/{}/zahnarzt", s.privat), format!("alice/{}/review", s.arbeit), format!("alice/{}/messe", s.arbeit)];
    // review starts at 14:00; the fair is all day and gets no beginning
    let r = edit!(c, "event", keys, json!({ "set": { "to": "12:00" } }));
    assert_eq!(r["changed"], 1, "{r}");
    let mut titles: Vec<&str> = r["failed"].as_array().unwrap().iter().map(|f| f["title"].as_str().unwrap()).collect();
    titles.sort_unstable();
    assert_eq!(titles, ["Messe", "Quartalsreview"]);
    // an entry changed since the form was read
    let form = c.json(axum::http::Method::POST, "/api/bulk/read", json!({ "kind": "event", "keys": [keys[0]] })).await.ok().json();
    edit!(c, "event", [&keys[0]], json!({ "set": { "location": "Praxis" } }));
    let r = c.json(axum::http::Method::POST, "/api/bulk/edit", json!({ "kind": "event", "items": form["items"], "set": { "location": "Alt" } })).await.ok().json();
    assert_eq!((&r["changed"], r["failed"].as_array().unwrap().len()), (&json!(0), 1), "{r}");
    // no field of the form
    let bad = c.json(axum::http::Method::POST, "/api/bulk/edit", json!({ "kind": "event", "items": form["items"], "set": { "rrule": "FREQ=DAILY" } })).await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn entries_of_every_kind_move_to_another_collection() {
    let s = seed().await;
    let (mut c, a) = (s.app.login("alice").await, &s.app);
    let to = format!("group.familie/{}", s.familie);
    let r = edit!(c, "event", [format!("alice/{}/zahnarzt", s.privat), format!("alice/{}/standup", s.arbeit)], json!({ "set": { "source": to, "color": "" } }));
    assert_eq!((&r["changed"], r["failed"].as_array().unwrap().len()), (&json!(2), 0), "{r}");
    assert_eq!(r["moved"][format!("alice/{}/zahnarzt", s.privat)], format!("{to}/zahnarzt"), "{r}");
    let same = edit!(c, "event", [format!("{to}/zahnarzt")], json!({ "set": { "location": "Praxis" } }));
    assert_eq!((&same["changed"], &same["moved"]), (&json!(1), &json!({})), "{same}");
    assert!(ics(a, "alice", &s.privat, "zahnarzt").await.is_none());
    assert!(ics(a, "group.familie", &s.familie, "standup").await.unwrap().contains("RRULE"));
    let r = edit!(c, "task", [format!("alice/{}/steuer", s.aufgaben), format!("alice/{}/irgendwann", s.aufgaben)], json!({ "set": { "source": to, "date": "2026-11-02", "status": "COMPLETED" } }));
    assert_eq!((&r["changed"], r["failed"].as_array().unwrap().len()), (&json!(2), 0), "{r}");
    let t = ics(a, "group.familie", &s.familie, "steuer").await.unwrap();
    assert!(t.contains("DUE;VALUE=DATE:20261102") && t.contains("PERCENT-COMPLETE:100") && t.contains("CATEGORIES:Haushalt"), "{t}");
    assert!(ics(a, "group.familie", &s.familie, "irgendwann").await.unwrap().contains("DUE;VALUE=DATE:20261102"), "no due date before: a whole day");
    assert!(ics(a, "alice", &s.aufgaben, "steuer").await.is_none());
    let u = c.json(axum::http::Method::POST, &format!("/api/history/{}/undo", r["change"]), json!({ "confirm": true })).await;
    assert_eq!(u.status, StatusCode::OK, "{}", u.body);
    assert!(ics(a, "alice", &s.aufgaben, "steuer").await.unwrap().contains("DUE;VALUE=DATE:20261015"));
    let book = a.addressbook("alice", "Firmen", "#0a84ff").await;
    let r = edit!(c, "contact", [format!("alice/{}/anna", s.freunde), format!("alice/{}/acme", s.freunde)], json!({ "set": { "source": format!("alice/{book}"), "city": "Leipzig", "org": "Neu AG" }, "add": ["Kunde"] }));
    assert_eq!((&r["changed"], r["failed"].as_array().unwrap().len()), (&json!(2), 0), "{r}");
    let d = c.get_json(&format!("/api/contacts/alice/{book}/anna")).await.ok().json();
    assert_eq!((&d["org"], &d["addresses"][0]["city"], &d["categories"], &d["full_name"], d["phones"].as_array().unwrap().len()), (&json!("Neu AG"), &json!("Leipzig"), &json!(["Familie", "Kunde"]), &json!("Anna Schmidt"), 1));
    assert_eq!(c.get_json(&format!("/api/contacts/alice/{book}/acme")).await.ok().json()["department"], "Einkauf");
}

#[tokio::test]
async fn a_deleted_selection_comes_back_with_one_undo() {
    let s = seed().await;
    let (mut c, a) = (s.app.login("alice").await, &s.app);
    let form = c.json(axum::http::Method::POST, "/api/bulk/read", json!({ "kind": "event", "keys": [format!("alice/{}/urlaub", s.privat), format!("alice/{}/messe", s.arbeit)] })).await.ok().json();
    let r = c.json(axum::http::Method::POST, "/api/bulk/delete", json!({ "kind": "event", "items": form["items"] })).await.ok().json();
    assert_eq!(r["changed"], 2, "{r}");
    assert!(ics(a, "alice", &s.privat, "urlaub").await.is_none() && ics(a, "alice", &s.arbeit, "messe").await.is_none());
    let u = c.json(axum::http::Method::POST, &format!("/api/history/{}/undo", r["change"]), json!({ "confirm": false })).await;
    assert_eq!(u.status, StatusCode::OK, "{}", u.body);
    assert!(ics(a, "alice", &s.privat, "urlaub").await.is_some() && ics(a, "alice", &s.arbeit, "messe").await.is_some());
}

#[tokio::test]
async fn a_read_share_is_left_alone_and_a_write_share_asks_about_reminders() {
    let w = seed_shared().await;
    let a = &w.s.app;
    let mut dave = a.login("dave").await;
    let key = format!("dave/{}/urlaub", w.privat_copy);
    let f = dave.json(axum::http::Method::POST, "/api/bulk/read", json!({ "kind": "event", "keys": [key] })).await.ok().json();
    assert_eq!((f["items"].as_array().unwrap().len(), &f["skipped"]), (0, &json!(1)), "{f}");
    // a request made by hand writes nothing either
    let etag = a.login("alice").await.get_json(&format!("/api/events/alice/{}/urlaub", w.s.privat)).await.ok().json()["etag"].clone();
    let r = dave.json(axum::http::Method::POST, "/api/bulk/edit", json!({ "kind": "event", "items": [{ "key": key, "etag": etag }], "set": { "title": "X" } })).await.ok().json();
    assert_eq!((&r["changed"], r["failed"].as_array().unwrap().len()), (&json!(0), 1), "{r}");
    let hits = dave.get_json("/api/search?q=urlaub&all=1").await.ok().json();
    assert_eq!(hits["events"][0]["read_only"], true, "{hits}");
    let mut erin = a.login("erin").await;
    let keys = [format!("group.team/{}/plan", w.team_copy)];
    let r = edit!(erin, "event", keys, json!({ "set": { "alarm": "15", "location": "Saal" } }));
    assert_eq!((&r["changed"], r["ask"].as_array().unwrap().len(), &r["ask"][0]["q"]), (&json!(0), 1, &json!("confirm_alarms")), "{r}");
    let r = erin.json(axum::http::Method::POST, "/api/bulk/edit", json!({ "kind": "event", "items": r["ask"], "set": { "alarm": "15", "location": "Saal" }, "confirm_alarms": true })).await.ok().json();
    assert_eq!(r["changed"], 1, "{r}");
    let t = ics(a, "bob", &w.team, "plan").await.unwrap();
    assert!(t.contains("LOCATION:Saal") && t.contains("Bobal"), "the owner's reminder stays: {t}");
}

#[tokio::test]
async fn a_source_filter_keeps_one_collection_and_the_field_knows_the_values() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let n = |v: &Value| [v["totals"]["events"].as_u64().unwrap(), v["totals"]["contacts"].as_u64().unwrap(), v["totals"]["tasks"].as_u64().unwrap()];
    let all = c.get_json("/api/search?q=source:privat&all=1&span=all").await.ok().json();
    assert_eq!(n(&all), [4, 0, 0], "{all}");
    assert_eq!(n(&c.get_json("/api/search?q=quelle:Privat%20zahnarzt&all=1").await.ok().json()), [1, 0, 0]);
    assert_eq!(n(&c.get_json("/api/search?q=quelle:Arbeit%20zahnarzt&all=1").await.ok().json()), [0, 0, 0]);
    assert_eq!(n(&c.get_json("/api/search?q=source:Freunde%20source:Aufgaben&all=1").await.ok().json()), [0, 2, 4]);
    assert_eq!(n(&c.get_json("/api/search?q=source:gibtsnicht&all=1").await.ok().json()), [0, 0, 0]);
    s.app.calendar("group.familie", "Privat", "#112233", &["VEVENT"]).await;
    let v = c.get_json("/api/search/values").await.ok().json();
    let full: Vec<&str> = v["sources"].as_array().unwrap().iter().filter(|x| x["name"] == "Privat").map(|x| x["full"].as_str().unwrap()).collect();
    assert!(full.contains(&"Privat") && full.contains(&"Privat (Familie)"), "{v}");
    assert!(v["categories"].as_array().unwrap().iter().any(|x| x["name"] == "Haushalt" && x["task"] == 1), "{v}");
    assert_eq!(n(&c.get_json("/api/search?q=source:%22Privat%20(Familie)%22&all=1").await.ok().json()), [0, 0, 0]);
}

/// The stored reminder names its event (`DESCRIPTION`): two events' equal reminders are shared all the same.
#[tokio::test]
async fn equal_reminders_are_shared_whatever_the_titles() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let keys = [format!("alice/{}/zahnarzt", s.privat), format!("alice/{}/review", s.arbeit)];
    let r = edit!(c, "event", keys, json!({ "set": { "alarm": "60" } }));
    assert_eq!(r["changed"], 2, "{r}");
    let f = c.json(axum::http::Method::POST, "/api/bulk/read", json!({ "kind": "event", "keys": keys })).await.ok().json();
    assert_eq!(f["fields"]["alarm"], "60", "{f}");
    // a task with only a start: its reminder counts from there, and from the due date once it gets one
    s.app.put_ics("alice", &s.aufgaben, "beginn", &crate::testkit::vtodo("beginn", "Beginnt", "DTSTART;VALUE=DATE:20261101\nBEGIN:VALARM\nACTION:DISPLAY\nDESCRIPTION:Beginnt\nTRIGGER:-PT30M\nEND:VALARM")).await;
    let r = edit!(c, "task", [format!("alice/{}/beginn", s.aufgaben)], json!({ "set": { "alarm": "30", "date": "2026-11-05" } }));
    assert_eq!(r["changed"], 1, "{r}");
    let t = ics(&s.app, "alice", &s.aufgaben, "beginn").await.unwrap();
    assert!(t.contains("TRIGGER;RELATED=END:-PT30M"), "{t}");
}

/// Both times are one statement, whatever an entry has already; over midnight and days long are kept apart.
#[tokio::test]
async fn both_times_give_every_entry_the_same_span() {
    let s = seed().await;
    let (mut c, a) = (s.app.login("alice").await, &s.app);
    for (id, from, to) in [("a", "20261103T080000", "20261103T100000"), ("b", "20261103T130000", "20261103T140000"), ("n", "20261103T220000", "20261104T020000"), ("l", "20261103T080000", "20261105T170000")] {
        a.put_ics("alice", &s.privat, id, &vevent(id, id, &format!("DTSTART;TZID=Europe/Berlin:{from}\nDTEND;TZID=Europe/Berlin:{to}"))).await;
    }
    let key = |id: &str| format!("alice/{}/{id}", s.privat);
    let span = async |c: &mut crate::testkit::Client, id: &str| {
        let d = c.get_json(&format!("/api/events/{}", key(id))).await.ok().json();
        format!("{} {}", &d["start"].as_str().unwrap()[8..16], &d["end"].as_str().unwrap()[8..16])
    };
    let r = edit!(c, "event", [key("a"), key("b"), key("n"), key("l")], json!({ "set": { "from": "09:00", "to": "10:00" } }));
    assert_eq!(r["changed"], 4, "{r}");
    assert_eq!([span(&mut c, "a").await, span(&mut c, "b").await, span(&mut c, "n").await, span(&mut c, "l").await], ["03T09:00 03T10:00", "03T09:00 03T10:00", "03T09:00 03T10:00", "03T09:00 05T10:00"]);
    edit!(c, "event", [key("a")], json!({ "set": { "from": "22:00", "to": "01:30" } }));
    assert_eq!(span(&mut c, "a").await, "03T22:00 04T01:30");
    edit!(c, "event", [key("a")], json!({ "set": { "to": "23:00" } }));
    assert_eq!(span(&mut c, "a").await, "03T22:00 03T23:00");
}

/// Occurrences changed on their own that the edit would drop are asked about as such; a yes to another question does not count.
#[tokio::test]
async fn losing_changed_occurrences_is_its_own_question() {
    let s = seed().await;
    let (mut c, a) = (s.app.login("alice").await, &s.app);
    let one = vevent("tage", "Tage", "DTSTART;VALUE=DATE:20261102\nDTEND;VALUE=DATE:20261103\nRRULE:FREQ=WEEKLY;COUNT=4");
    let both = one.replacen("END:VCALENDAR", "BEGIN:VEVENT\r\nUID:tage\r\nDTSTAMP:20260101T000000Z\r\nRECURRENCE-ID;VALUE=DATE:20261109\r\nSUMMARY:Anders\r\nDTSTART;VALUE=DATE:20261110\r\nDTEND;VALUE=DATE:20261111\r\nEND:VEVENT\r\nEND:VCALENDAR", 1);
    a.put_ics("alice", &s.privat, "tage", &both).await;
    let key = format!("alice/{}/tage", s.privat);
    let r = edit!(c, "event", [key], json!({ "set": { "from": "09:00", "to": "10:00" }, "confirm_visibility": true, "confirm_alarms": true }));
    assert_eq!((&r["changed"], &r["ask"][0]["q"], &r["ask"][0]["lost"]), (&json!(0), &json!("confirm_series"), &json!(1)), "{r}");
    assert!(ics(a, "alice", &s.privat, "tage").await.unwrap().contains("Anders"));
}

#[tokio::test]
async fn a_task_in_progress_can_be_set_open_again() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.aufgaben, "halb", &crate::testkit::vtodo("halb", "Halb", "STATUS:IN-PROCESS\nPERCENT-COMPLETE:50")).await;
    let r = edit!(c, "task", [format!("alice/{}/halb", s.aufgaben)], json!({ "set": { "status": "NEEDS-ACTION" } }));
    assert_eq!(r["changed"], 1, "{r}");
    let t = ics(&s.app, "alice", &s.aufgaben, "halb").await.unwrap();
    assert!(t.contains("STATUS:NEEDS-ACTION") && !t.contains("PERCENT-COMPLETE"), "{t}");
}

/// "All day": the days stay, the times go, exceptions and the end of a series follow; back again only with a beginning.
#[tokio::test]
async fn all_day_keeps_the_days_and_needs_a_beginning_to_go_back() {
    let s = seed().await;
    let (mut c, a) = (s.app.login("alice").await, &s.app);
    let at = |from: &str, to: &str| format!("DTSTART;TZID=Europe/Berlin:{from}\nDTEND;TZID=Europe/Berlin:{to}");
    for (id, props) in [
        ("hour", at("20261103T200000", "20261103T210000")),
        ("late", at("20261103T200000", "20261104T000000")),
        ("days", at("20261103T080000", "20261105T170000")),
        ("point", "DTSTART;TZID=Europe/Berlin:20261103T080000".into()),
        ("whole", "DTSTART;VALUE=DATE:20261103\nDTEND;VALUE=DATE:20261105".into()),
        ("kurs", format!("{}\nRRULE:FREQ=WEEKLY;BYDAY=MO;UNTIL=20261026T080000Z\nEXDATE;TZID=Europe/Berlin:20261012T090000", at("20261005T090000", "20261005T103000"))),
    ] {
        a.put_ics("alice", &s.privat, id, &vevent(id, id, &props)).await;
    }
    let key = |id: &str| format!("alice/{}/{id}", s.privat);
    let ids = ["hour", "late", "days", "point", "whole", "kurs"];
    let f = c.json(axum::http::Method::POST, "/api/bulk/read", json!({ "kind": "event", "keys": [key("hour"), key("whole")] })).await.ok().json();
    assert_eq!(f["fields"]["allday"], Value::Null, "{f}");
    let r = edit!(c, "event", ids.map(key), json!({ "set": { "allday": "1" } }));
    assert_eq!((&r["changed"], &r["same"], r["failed"].as_array().unwrap().len()), (&json!(5), &json!(1), 0), "{r}");
    for (id, from, to) in [("hour", "20261103", "20261104"), ("late", "20261103", "20261104"), ("days", "20261103", "20261106"), ("point", "20261103", "20261104"), ("whole", "20261103", "20261105"), ("kurs", "20261005", "20261006")] {
        let t = ics(a, "alice", &s.privat, id).await.unwrap();
        assert!(t.contains(&format!("DTSTART;VALUE=DATE:{from}")) && t.contains(&format!("DTEND;VALUE=DATE:{to}")), "{id}: {t}");
    }
    let t = ics(a, "alice", &s.privat, "kurs").await.unwrap();
    assert!(t.contains("EXDATE;VALUE=DATE:20261012") && t.contains("UNTIL=20261026"), "{t}");
    let n = c.get_json("/api/events?start=2026-10-01&end=2026-11-30").await.ok().json().as_array().unwrap().iter().filter(|e| e["summary"] == "kurs").count();
    assert_eq!(n, 3, "5, 19 and 26 October");
    // one undo: the times are back, with their zone
    let u = c.json(axum::http::Method::POST, &format!("/api/history/{}/undo", r["change"]), json!({ "confirm": false })).await;
    assert_eq!(u.status, StatusCode::OK, "{}", u.body);
    let t = ics(a, "alice", &s.privat, "hour").await.unwrap();
    assert!(t.contains("DTSTART;TZID=Europe/Berlin:20261103T200000") && t.contains("BEGIN:VTIMEZONE"), "{t}");
    edit!(c, "event", ["hour", "kurs"].map(key), json!({ "set": { "allday": "1" } }));
    // a series split at 26 October ends a second before it: that day does not come back; a rule in another zone's days is refused
    a.put_ics("alice", &s.privat, "teil", &vevent("teil", "teil", &format!("{}\nRRULE:FREQ=WEEKLY;BYDAY=MO;UNTIL=20261026T075959Z", at("20261012T090000", "20261012T103000")))).await;
    a.put_ics("alice", &s.privat, "utc", &vevent("utc", "utc", "DTSTART:20261004T220000Z\nDTEND:20261004T230000Z\nRRULE:FREQ=WEEKLY;BYDAY=SU")).await;
    let r = edit!(c, "event", [key("teil"), key("utc")], json!({ "set": { "allday": "1" } }));
    assert_eq!((&r["changed"], &r["failed"][0]["title"]), (&json!(1), &json!("utc")), "{r}");
    let t = ics(a, "alice", &s.privat, "teil").await.unwrap();
    assert!(t.contains("UNTIL=20261025") && t.contains("DTSTART;VALUE=DATE:20261012"), "{t}");
    // stored in UTC, 08:00Z is 10:00 here before the DST change and 09:00 after it: 26 October stays the last (UNTIL on
    // the occurrence) or stays out (an hour before it); several days named, one of them the one it is here, are refused too
    for (id, until) in [("z-on", "20261026T080000Z"), ("z-off", "20261026T070000Z")] {
        a.put_ics("alice", &s.privat, id, &vevent(id, id, &format!("DTSTART:20261005T080000Z\nDTEND:20261005T090000Z\nRRULE:FREQ=WEEKLY;BYDAY=MO;UNTIL={until}"))).await;
    }
    for (id, rule) in [("z-days", "FREQ=WEEKLY;BYDAY=SU,MO"), ("z-last", "FREQ=MONTHLY;BYMONTHDAY=-28")] {
        a.put_ics("alice", &s.privat, id, &vevent(id, id, &format!("DTSTART:20261004T220000Z\nDTEND:20261004T230000Z\nRRULE:{rule}"))).await;
    }
    // no day named: 22:00Z on Sundays is a Monday here, the last one 19 October
    a.put_ics("alice", &s.privat, "z-plain", &vevent("z-plain", "z-plain", "DTSTART:20261004T220000Z\nDTEND:20261004T230000Z\nRRULE:FREQ=WEEKLY;UNTIL=20261018T220000Z")).await;
    let r = edit!(c, "event", ["z-on", "z-off", "z-days", "z-last", "z-plain"].map(key), json!({ "set": { "allday": "1" } }));
    assert_eq!((&r["changed"], r["failed"].as_array().unwrap().len()), (&json!(3), 2), "{r}");
    for (id, start, until) in [("z-on", "20261005", "20261026"), ("z-off", "20261005", "20261025"), ("z-plain", "20261005", "20261019")] {
        let t = ics(a, "alice", &s.privat, id).await.unwrap();
        assert!(t.contains(&format!("DTSTART;VALUE=DATE:{start}")) && t.contains(&format!("UNTIL={until}")), "{id}: {t}");
    }
    // Sundays 22:30Z are Sundays here in winter, Mondays in summer: neither whole days nor other times keep them all. The
    // same on a Monday here all the time (23:00Z): its hour may change, not to one that is a Monday there too
    a.put_ics("alice", &s.privat, "z-dst", &vevent("z-dst", "z-dst", "DTSTART:20260301T223000Z\nDTEND:20260301T224000Z\nRRULE:FREQ=WEEKLY;BYDAY=SU;UNTIL=20260405T223000Z\nEXDATE:20260405T223000Z")).await;
    a.put_ics("alice", &s.privat, "z-mon", &vevent("z-mon", "z-mon", "DTSTART:20261004T230000Z\nDTEND:20261004T233000Z\nRRULE:FREQ=WEEKLY;BYDAY=SU;UNTIL=20261025T230000Z")).await;
    // monthly on the 31st there is the 1st here in some months only; several times a day the end is no day before
    a.put_ics("alice", &s.privat, "z-month", &vevent("z-month", "z-month", "DTSTART:20260131T230000Z\nDTEND:20260131T233000Z\nRRULE:FREQ=MONTHLY")).await;
    a.put_ics("alice", &s.privat, "oft", &vevent("oft", "oft", &format!("{}\nRRULE:FREQ=DAILY;BYHOUR=8,20;UNTIL=20261007T060000Z", at("20261005T200000", "20261005T201500")))).await;
    for (id, set, changed) in [("z-dst", json!({ "allday": "1" }), 0), ("z-dst", json!({ "from": "23:15" }), 0), ("z-dst", json!({ "to": "23:45" }), 1), ("z-month", json!({ "allday": "1" }), 0), ("oft", json!({ "from": "19:30" }), 1), ("z-mon", json!({ "from": "09:00" }), 0), ("z-mon", json!({ "to": "02:00" }), 1)] {
        let r = edit!(c, "event", [key(id)], json!({ "set": set }));
        assert_eq!((&r["changed"], r["failed"].as_array().unwrap().len()), (&json!(changed), 1 - changed), "{id}: {r}");
    }
    let n = c.get_json("/api/events?start=2026-10-01&end=2026-11-30").await.ok().json().as_array().unwrap().iter().filter(|e| e["summary"] == "z-mon").count();
    assert_eq!(n, 4, "5, 12, 19 and 26 October");
    assert!(ics(a, "alice", &s.privat, "z-dst").await.unwrap().contains("UNTIL=20260405T223000Z"));
    assert!(ics(a, "alice", &s.privat, "oft").await.unwrap().contains("UNTIL=20261007T215959Z"));
    // the hour a DST change repeats: the end on the occurrence keeps it
    a.put_ics("alice", &s.privat, "z-rep", &vevent("z-rep", "z-rep", "DTSTART:20261004T013000Z\nDTEND:20261004T014000Z\nRRULE:FREQ=WEEKLY;UNTIL=20261025T013000Z")).await;
    edit!(c, "event", [key("z-rep")], json!({ "set": { "allday": "1" } }));
    assert!(ics(a, "alice", &s.privat, "z-rep").await.unwrap().contains("UNTIL=20261025"));
    // back: a time needs its beginning, and whole days have none
    let r = edit!(c, "event", [key("hour")], json!({ "set": { "allday": "0" } }));
    assert_eq!((&r["changed"], r["failed"].as_array().unwrap().len()), (&json!(0), 1), "{r}");
    let r = edit!(c, "event", [key("hour")], json!({ "set": { "allday": "0", "from": "09:00", "to": "10:30" } }));
    assert_eq!(r["changed"], 1, "{r}");
    let t = ics(a, "alice", &s.privat, "hour").await.unwrap();
    assert!(t.contains("20261103T090000") && t.contains("20261103T103000"), "{t}");
    for set in [json!({ "allday": "1", "from": "09:00" }), json!({ "allday": "ja" })] {
        let r = c.json(axum::http::Method::POST, "/api/bulk/edit", json!({ "kind": "event", "items": [], "set": set })).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{}", r.body);
    }
}

/// A category added brings its rule's locks along, as in the event editor; not into a calendar someone shares.
#[tokio::test]
async fn an_added_category_applies_its_locks() {
    let w = seed_shared().await;
    let (mut c, a) = (w.s.app.login("alice").await, &w.s.app);
    let privat = &w.s.privat;
    c.json(axum::http::Method::PUT, "/api/category-rules/Dienst?scope=event", json!({ "title": { "mode": "lock", "value": "Bereitschaft" }, "when": { "all_day": { "mode": "lock", "value": true }, "color": { "mode": "lock", "value": "#00c7be" } },
        "where": { "mode": "lock", "location": "Zuhause", "geo": [51.0, 13.7] }, "status": { "transp": { "mode": "lock", "value": "TRANSPARENT" }, "class": { "mode": "default", "value": "PRIVATE" } } })).await.ok();
    c.json(axum::http::Method::PUT, "/api/category-rules/Erste?scope=event", json!({ "title": { "mode": "lock", "value": "Zuerst" } })).await.ok();
    let at = "DTSTART;TZID=Europe/Berlin:20261103T200000\nDTEND;TZID=Europe/Berlin:20261103T210000";
    a.put_ics("alice", privat, "a", &vevent("a", "RB", &format!("{at}\nCOLOR:#34c759"))).await;
    a.put_ics("alice", privat, "b", &vevent("b", "RB", &format!("{at}\nCATEGORIES:Erste"))).await;
    let keys = [format!("alice/{privat}/a"), format!("alice/{privat}/b")];
    let f = c.json(axum::http::Method::POST, "/api/bulk/read", json!({ "kind": "event", "keys": keys })).await.ok().json();
    assert_eq!((&f["locks"]["dienst"], &f["shared"]), (&json!({ "title": "Bereitschaft", "allday": "1", "location": "Zuhause", "transp": "TRANSPARENT" }), &json!(0)), "{f}");
    // what the form sets gives way where a lock holds
    let r = edit!(c, "event", keys, json!({ "add": ["dienst"], "set": { "title": "Anders", "from": "08:00", "status": "CONFIRMED" } }));
    assert_eq!(r["changed"], 2, "{r}");
    for (id, title) in [("a", "Bereitschaft"), ("b", "Zuerst")] {
        let t = ics(a, "alice", privat, id).await.unwrap();
        assert!(t.contains(&format!("SUMMARY:{title}")), "the entry's first category wins: {t}");
        assert!(t.contains("DTSTART;VALUE=DATE:20261103") && t.contains("LOCATION:Zuhause") && t.contains("GEO:51") && t.contains("TRANSP:TRANSPARENT") && t.contains("STATUS:CONFIRMED"), "{t}");
        assert!(!t.contains("CLASS:") && !t.contains("00c7be"), "no template, the colour is inherited: {t}");
    }
    assert!(ics(a, "alice", privat, "a").await.unwrap().contains("COLOR:#34c759"), "its own colour stays stored");
    // a share: the owner's entries keep their values
    let mut erin = a.login("erin").await;
    erin.json(axum::http::Method::PUT, "/api/category-rules/Dienst?scope=event", json!({ "title": { "mode": "lock", "value": "Bereitschaft" } })).await.ok();
    let key = format!("group.team/{}/plan", w.team_copy);
    let f = erin.json(axum::http::Method::POST, "/api/bulk/read", json!({ "kind": "event", "keys": [key] })).await.ok().json();
    assert_eq!(f["shared"], 1, "{f}");
    let r = edit!(erin, "event", [key], json!({ "add": ["Dienst"], "confirm_alarms": true, "confirm_visibility": true }));
    assert_eq!(r["changed"], 1, "{r}");
    let t = ics(a, "bob", &w.team, "plan").await.unwrap();
    assert!(t.contains("Dienst") && !t.contains("SUMMARY:Bereitschaft"), "{t}");
    // tasks have rules of their own
    c.json(axum::http::Method::PUT, "/api/category-rules/Dienst?scope=task", json!({ "status": { "priority": { "mode": "lock", "value": 1 } } })).await.ok();
    a.put_ics("alice", &w.s.aufgaben, "t", &crate::testkit::vtodo("t", "Aufgabe", "PRIORITY:9")).await;
    let r = edit!(c, "task", [format!("alice/{}/t", w.s.aufgaben)], json!({ "add": ["Dienst"] }));
    assert_eq!(r["changed"], 1, "{r}");
    let t = ics(a, "alice", &w.s.aufgaben, "t").await.unwrap();
    assert!(t.contains("PRIORITY:1") && t.contains("SUMMARY:Aufgabe"), "{t}");
}
