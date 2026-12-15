//! The event API the editor uses: create, read, update (ETag), move, delete, attachments, the views' move by days
//! (drag and drop), and the read-only JSON the calendar page fetches.

use super::seed::seed;
use axum::http::{Method, StatusCode};
use serde_json::json;

#[tokio::test]
async fn event_create_read_update_move_delete() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let input = json!({
        "principal": "alice", "cal_id": s.privat, "summary": "Kino", "location": "Schauburg",
        "description": "Karten\nabholen", "start": "2026-10-22T19:30:00", "end": "2026-10-22T22:00:00",
        "alarms": [{ "minutes": 30 }], "categories": ["Freizeit"], "status": "confirmed", "class": "private",
        "priority": 5, "color": "#ff0000", "geo": [51.0, 13.7],
        "links": [{ "kind": "url", "uri": "https://example.org/kino" }]
    });
    let r = c.json(Method::POST, "/api/events", input.clone()).await;
    let id = r.ok().json()["id"].as_str().unwrap().to_string();
    assert_eq!(id.len(), 36, "a new UUID is the object id and the UID");
    let path = format!("/api/events/alice/{}/{id}", s.privat);
    let d = c.get_json(&path).await.ok().json();
    for (k, v) in [
        ("summary", json!("Kino")),
        ("location", json!("Schauburg")),
        ("description", json!("Karten\nabholen")),
        ("start", json!("2026-10-22T19:30:00")),
        ("end", json!("2026-10-22T22:00:00")),
        ("all_day", json!(false)),
        ("status", json!("CONFIRMED")),
        ("class", json!("PRIVATE")),
        ("priority", json!(5)),
        ("color", json!("#ff0000")),
        ("geo", json!([51.0, 13.7])),
        ("categories", json!(["Freizeit"])),
        ("timezone", json!("Europe/Berlin")),
        ("uid", json!(id)),
        ("rrule", json!(null)),
        ("has_overrides", json!(false)),
    ] {
        assert_eq!(d[k], v, "{k}");
    }
    assert_eq!(d["alarms"][0]["minutes"], 30);
    assert_eq!(d["alarms"][0]["action"], "DISPLAY");
    assert_eq!(d["links"][0]["uri"], "https://example.org/kino");
    let etag = d["etag"].as_str().unwrap().to_string();

    // update with the current ETag: a weekly series now
    let mut upd = input.clone();
    upd["summary"] = json!("Kino (wöchentlich)");
    upd["rrule"] = json!("FREQ=WEEKLY;COUNT=3");
    upd["etag"] = json!(etag);
    c.json(Method::PUT, &path, upd.clone()).await.ok();
    let d2 = c.get_json(&path).await.ok().json();
    assert_eq!((d2["summary"].as_str(), d2["rrule"].as_str()), (Some("Kino (wöchentlich)"), Some("FREQ=WEEKLY;COUNT=3")));
    assert_ne!(d2["etag"], d["etag"]);
    let win = c.get_json("/api/events?start=2026-10-20&end=2026-11-10").await.ok().json();
    assert_eq!(win.as_array().unwrap().iter().filter(|i| i["object_id"] == id.as_str()).count(), 3);
    // the stale ETag is a conflict
    let r = c.json(Method::PUT, &path, upd.clone()).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body, "Der Termin wurde anderswo geändert – bitte neu laden.");

    // moving to another calendar: new object there (same UID), gone here
    let mut mv = upd.clone();
    mv["cal_id"] = json!(s.arbeit);
    mv["etag"] = c.get_json(&path).await.json()["etag"].clone(); // a write names the version it is based on (w3/http)
    let new_id = c.json(Method::PUT, &path, mv).await.ok().json()["id"].as_str().unwrap().to_string();
    assert_eq!(new_id, id, "the UID is kept, so is the object id");
    assert_eq!(c.get_json(&path).await.status, StatusCode::NOT_FOUND);
    let moved = c.get_json(&format!("/api/events/alice/{}/{id}", s.arbeit)).await.ok().json();
    assert_eq!(moved["uid"], id.as_str());

    let r = c.delete(&format!("/api/events/alice/{}/{id}", s.arbeit)).await;
    assert_eq!(r.ok().json(), json!({ "id": id }));
    assert_eq!(c.get_json(&format!("/api/events/alice/{}/{id}", s.arbeit)).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn event_input_errors() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let base = json!({ "principal": "alice", "cal_id": s.privat, "summary": "x", "start": "2026-10-22T19:30:00", "end": "2026-10-22T20:00:00" });
    let with = |k: &str, v: serde_json::Value| { let mut b = base.clone(); b[k] = v; b };
    for (body, status, text) in [
        (with("summary", json!("  ")), StatusCode::BAD_REQUEST, "Bitte einen Titel angeben."),
        (with("end", json!("2026-10-22T19:00:00")), StatusCode::BAD_REQUEST, "Das Ende liegt vor dem Beginn."),
        (with("rrule", json!("DAILY")), StatusCode::BAD_REQUEST, "Die Wiederholungsregel muss mit FREQ= beginnen."),
        // a browser session reads the translated message, never the store's own English text
        (with("principal", json!("bob")), StatusCode::FORBIDDEN, "Dafür fehlt die Berechtigung."),
        (with("cal_id", json!("missing")), StatusCode::NOT_FOUND, "Nicht gefunden."),
    ] {
        let r = c.json(Method::POST, "/api/events", body).await;
        assert_eq!((r.status, r.body.as_str()), (status, text));
    }
    // a body of the wrong shape: 400 naming the field (extract.rs; axum answered 422 in English)
    let r = c.json(Method::POST, "/api/events", json!({ "summary": "x" })).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "Ungültige Angabe im Feld „principal“."));
    // another principal's object is forbidden, an unknown one not found
    assert_eq!(c.get_json(&format!("/api/events/bob/{}/x", s.privat)).await.status, StatusCode::FORBIDDEN);
    assert_eq!(c.get_json(&format!("/api/events/alice/{}/missing", s.privat)).await.status, StatusCode::NOT_FOUND);
    // a group member writes into the group's calendar; carol may not
    let r = c.json(Method::POST, "/api/events", with("principal", json!("group.familie")).as_object().map(|o| { let mut o = o.clone(); o.insert("cal_id".into(), json!(s.familie)); serde_json::Value::Object(o) }).unwrap()).await;
    r.ok();
    let mut carol = s.app.login("carol").await;
    assert_eq!(carol.get_json(&format!("/api/events/group.familie/{}/treffen", s.familie)).await.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn event_detail_of_the_seeded_review() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let d = c.get_json(&format!("/api/events/alice/{}/review", s.arbeit)).await.ok().json();
    assert_eq!(d["summary"], "Quartalsreview");
    assert_eq!(d["location"], "Raum 4.12, Hauptgebäude");
    assert_eq!((d["status"].as_str(), d["transp"].as_str(), d["class"].as_str()), (Some("TENTATIVE"), Some("TRANSPARENT"), Some("CONFIDENTIAL")));
    assert_eq!(d["priority"], 1);
    assert_eq!(d["geo"], json!([51.050407, 13.737262]));
    assert_eq!(d["organizer"]["name"], "Bob Muster");
    assert_eq!(d["organizer"]["email"], "bob@example.org");
    assert_eq!(d["attendees"][0]["status"], "ACCEPTED");
    // the attendee is matched with the address book by e-mail
    assert_eq!(d["attendees"][0]["contacts"][0]["name"], "Anna Schmidt");
    assert!(d["organizer"].get("contacts").is_none(), "no match: the field is left out");
    // RELATED-TO is resolved to the series it names
    assert_eq!(d["related"][0]["uid"], "standup");
    assert_eq!(d["related"][0]["target"]["kind"], "event");
    assert_eq!(d["related"][0]["target"]["summary"], "Standup");
    assert_eq!(d["related"][0]["target"]["date"], "2026-09-02");
    // the series: rule, exception as a local date-time, reminder
    let st = c.get_json(&format!("/api/events/alice/{}/standup", s.arbeit)).await.ok().json();
    assert_eq!(st["rrule"], "FREQ=WEEKLY;BYDAY=WE");
    assert_eq!(st["exdates"], json!(["2026-10-07T09:00:00"]));
    assert_eq!(st["alarms"][0]["minutes"], 10);
    assert_eq!(st["start"], "2026-09-02T09:00:00");
    // an all-day birthday series
    let b = c.get_json(&format!("/api/events/alice/{}/bday", s.privat)).await.ok().json();
    assert_eq!((b["all_day"].as_bool(), b["start"].as_str(), b["end"].as_str()), (Some(true), Some("1950-03-12T00:00:00"), Some("1950-03-13T00:00:00")));
}

#[tokio::test]
async fn embedded_attachment_download() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let input = json!({
        "principal": "alice", "cal_id": s.privat, "summary": "Mit Anhang", "start": "2026-10-22T19:30:00", "end": "2026-10-22T20:00:00",
        "links": [{ "kind": "attach", "embedded": true, "data": "SGFsbG8=", "fmt": "text/plain", "filename": "gruß.txt" }]
    });
    let id = c.json(Method::POST, "/api/events", input).await.ok().json()["id"].as_str().unwrap().to_string();
    let d = c.get_json(&format!("/api/events/alice/{}/{id}", s.privat)).await.json();
    assert_eq!(d["links"][0]["embedded"], true);
    assert_eq!(d["links"][0]["size"], 5);
    let r = c.get_json(&format!("/api/events/alice/{}/{id}/attach/0", s.privat)).await;
    r.ok();
    assert_eq!(r.bytes, b"Hallo");
    assert_eq!(r.header("content-type").as_deref(), Some("text/plain"));
    // a name outside ASCII: an ASCII stand-in and the name itself (RFC 6266 filename*)
    assert_eq!(r.header("content-disposition").as_deref(), Some("attachment; filename=\"gru_.txt\"; filename*=UTF-8''gru%C3%9F.txt"));
    assert_eq!(r.header("cache-control").as_deref(), Some("private, max-age=0"));
    assert_eq!(c.get_json(&format!("/api/events/alice/{}/{id}/attach/1", s.privat)).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn window_density_and_errors() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let w = c.get_json("/api/events?start=2026-10-14&end=2026-10-15").await.ok().json();
    let rows: Vec<(String, String, String)> = w.as_array().unwrap().iter().map(|i| (i["summary"].as_str().unwrap().into(), i["start"].as_str().unwrap().into(), i["end"].as_str().unwrap().into())).collect();
    assert_eq!(rows, [
        ("Standup".to_string(), "2026-10-14T09:00:00".to_string(), "2026-10-14T09:15:00".to_string()),
        ("Quartalsreview".into(), "2026-10-14T14:00:00".into(), "2026-10-14T15:30:00".into()),
        ("Abendessen".into(), "2026-10-14T20:00:00".into(), "2026-10-14T22:00:00".into()),
    ]);
    assert_eq!(w[0]["alarms"], json!([10]), "the series' reminder reaches every instance");
    assert_eq!(w[0]["recurring"], true);
    // the exception date is skipped, the all-day fair spans three days
    let oct = c.get_json("/api/events?start=2026-10-01&end=2026-11-01").await.json();
    let starts: Vec<&str> = oct.as_array().unwrap().iter().filter(|i| i["summary"] == "Standup").map(|i| i["start"].as_str().unwrap()).collect();
    assert_eq!(starts, ["2026-10-14T09:00:00", "2026-10-21T09:00:00", "2026-10-28T09:00:00"]);
    let messe = oct.as_array().unwrap().iter().find(|i| i["summary"] == "Messe").unwrap();
    assert_eq!((messe["start"].as_str(), messe["end"].as_str(), messe["all_day"].as_bool()), (Some("2026-10-20T00:00:00"), Some("2026-10-23T00:00:00"), Some(true)));
    // filter by calendar
    let only = c.get_json(&format!("/api/events?start=2026-10-01&end=2026-11-01&cals=group.familie/{}", s.familie)).await.json();
    assert_eq!(only.as_array().unwrap().len(), 1);
    // limits
    let r = c.get_json("/api/events?start=2026-01-01&end=2027-02-06").await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "Der Zeitraum ist zu groß."));
    let r = c.get_json("/api/events?start=2026-10-02&end=2026-10-01").await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(c.get_json("/api/density?year=2026").await.ok().json(), json!([0, 0, 1, 0, 0, 0, 0, 0, 5, 10, 4, 5]));
    assert_eq!(c.get_json("/api/density?year=2025").await.ok().json(), json!([0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
}

#[tokio::test]
async fn categories_titles_rules_presets() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    assert_eq!(c.get_json("/api/categories?scope=event").await.ok().json(), json!([{ "name": "Arbeit", "count": 2, "rule": false, "section": "own" }, { "name": "Meeting", "count": 1, "rule": false, "section": "own" }, { "name": "Urlaub", "count": 1, "rule": false, "section": "own" }]));
    assert_eq!(c.get_json("/api/categories?scope=task").await.ok().json(), json!([{ "name": "Haushalt", "count": 1, "rule": false, "section": "own" }]));
    assert_eq!(c.get_json("/api/categories").await.json(), c.get_json("/api/categories?scope=bogus").await.json(), "anything but task is the event scope");
    let titles = c.get_json("/api/titles").await.ok().json();
    assert_eq!(titles[0], json!(["Abendessen", 1]));
    assert_eq!(titles.as_array().unwrap().len(), 9);

    // a rule for a category nobody uses yet shows up with count 0
    let rule = json!({ "when": { "color": { "mode": "default", "value": "#ff0000" } } });
    let r = c.json(Method::PUT, "/api/category-rules/Sport?scope=event", rule.clone()).await;
    r.ok();
    let rules = c.get_json("/api/category-rules?scope=event").await.ok().json();
    assert!(rules.get("Sport").is_some(), "{rules}");
    assert_eq!(c.get_json("/api/category-rules?scope=task").await.json(), json!({}), "rules are per scope");
    let cats = c.get_json("/api/categories?scope=event").await.json();
    assert_eq!(cats.as_array().unwrap().last().unwrap(), &json!({ "name": "Sport", "count": 0, "rule": true, "section": "own" }));
    assert_eq!(c.delete("/api/category-rules/Sport?scope=event").await.ok().json(), json!({ "id": "Sport" }));
    assert_eq!(c.get_json("/api/category-rules?scope=event").await.json(), json!({}));

    // reminder presets: null until saved, validated
    assert_eq!(c.get_json("/api/alarm-presets").await.ok().json(), json!(null));
    let presets = json!([{ "action": "DISPLAY", "minutes": 15 }, { "action": "EMAIL", "minutes": 1440, "attendees": ["a@example.org"] }]);
    c.json(Method::PUT, "/api/alarm-presets", presets).await.ok();
    let back = c.get_json("/api/alarm-presets").await.json();
    assert_eq!(back[0], json!({ "action": "DISPLAY", "minutes": 15, "related_end": false, "repeat": 0, "duration_minutes": 0, "attendees": [], "attach": "", "proximity": "" }));
    let r = c.json(Method::PUT, "/api/alarm-presets", json!([{ "action": "PROCEDURE" }])).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "Ungültige Erinnerungsvorlage."));
    // the calendar page carries them for the editor
    c.get("/calendar?date=2026-10-14").await.ok().has("\"action\":\"EMAIL\"");
}

#[tokio::test]
async fn colours_api() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let src = c.get_json("/api/colors").await.ok().json();
    let kinds: Vec<&str> = src.as_array().unwrap().iter().map(|x| x["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["calendar", "calendar", "calendar", "calendar", "addressbook", "holiday", "school", "event"]);
    assert_eq!(src[7]["name"], "Zahnarzt Dr. Weiß");
    assert_eq!(src[7]["color"], "tomato");
    // a calendar's colour, an address book's, an event's
    let r = c.json(Method::PUT, &format!("/api/colors/calendar/alice/{}", s.privat), json!({ "color": " #AABBCC " })).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = c.json(Method::PUT, &format!("/api/colors/addressbook/alice/{}", s.freunde), json!({ "color": "#112233" })).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = c.json(Method::PUT, &format!("/api/colors/addressbook/alice/{}", s.freunde), json!({ "color": "red" })).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "Die Farbe muss #rrggbb sein."));
    let r = c.json(Method::PUT, &format!("/api/colors/event/alice/{}/review", s.arbeit), json!({ "color": "#00ff00" })).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = c.json(Method::PUT, "/api/colors/planet/x", json!({ "color": "#00ff00" })).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "Unbekanntes Ziel für die Farbe."));
    let after = c.get_json("/api/colors").await.json();
    let find = |kind: &str, name: &str| after.as_array().unwrap().iter().find(|x| x["kind"] == kind && x["name"] == name).unwrap()["color"].clone();
    assert_eq!(find("calendar", "Privat"), json!("#aabbcc"));
    assert_eq!(find("addressbook", "Freunde"), json!("#112233"));
    assert_eq!(find("event", "Quartalsreview"), json!("#00ff00"));
    assert_eq!(c.get_json(&format!("/api/events/alice/{}/review", s.arbeit)).await.json()["color"], "#00ff00");

    // recolouring a category: the objects with that category still carrying the old colour (an
    // object without a COLOR of its own never matches) — count only, then apply
    let r = c.json(Method::POST, "/api/colors/category", json!({ "scope": "event", "name": "Arbeit", "from": "", "to": "#123456" })).await;
    assert_eq!(r.ok().json()["count"], 0);
    let r = c.json(Method::POST, "/api/colors/category", json!({ "scope": "event", "name": "Arbeit", "from": "#00FF00", "to": "#123456" })).await;
    assert_eq!(r.ok().json()["count"], 1, "the review");
    assert_eq!(c.get_json(&format!("/api/events/alice/{}/review", s.arbeit)).await.json()["color"], "#00ff00", "counting changes nothing");
    let r = c.json(Method::POST, "/api/colors/category", json!({ "scope": "event", "name": "Arbeit", "from": "#00ff00", "to": "#123456", "apply": true })).await;
    assert_eq!(r.json()["count"], 1);
    assert_eq!(c.get_json(&format!("/api/events/alice/{}/review", s.arbeit)).await.json()["color"], "#123456");
    assert_eq!(c.get_json(&format!("/api/events/alice/{}/standup", s.arbeit)).await.json()["color"], "");

    // the optimiser's batch: one good change, one for an object that does not exist
    let r = c.json(Method::POST, "/api/colors/batch", json!({ "changes": [
        { "kind": "event", "key": format!("alice/{}/zahnarzt", s.privat), "color": "#654321" },
        { "kind": "event", "key": format!("alice/{}/missing", s.privat), "color": "#654321" },
    ] })).await;
    assert_eq!(r.ok().json(), json!({ "count": 1, "failed": 1 }));
}

#[tokio::test]
async fn mentions_index_shape() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let m = c.get_json("/api/mentions").await.ok().json();
    assert_eq!(m["contacts"], json!([
        { "name": "ACME GmbH", "email": "", "key": format!("alice/{}/acme", s.freunde) },
        { "name": "Anna Schmidt", "email": "anna@example.org", "key": format!("alice/{}/anna", s.freunde) },
    ]));
    assert_eq!(m["categories"][0], json!({ "name": "Arbeit", "count": 2 }));
    let tasks: Vec<&str> = m["tasks"].as_array().unwrap().iter().map(|t| t["summary"].as_str().unwrap()).collect();
    assert_eq!(tasks.len(), 2, "open tasks only: {tasks:?}");
    assert!(m["events"].is_array());
}

/// `POST …/move` (the views' drag and drop): whole days, times kept; one occurrence or the whole series; the group's
/// calendar as the user's own; refusals.
#[tokio::test]
async fn event_move_by_days() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let starts = |w: &serde_json::Value, id: &str| -> Vec<String> { w.as_array().unwrap().iter().filter(|i| i["object_id"] == id).map(|i| i["start"].as_str().unwrap().to_string()).collect() };
    let win = "/api/events?start=2026-10-01&end=2026-11-01";
    let from14 = |w: &serde_json::Value| starts(w, "standup").into_iter().filter(|x| x.as_str() >= "2026-10-14").collect::<Vec<_>>();
    // a three-day fair two days later, whole
    c.json(Method::POST, &format!("/api/events/alice/{}/messe/move", s.arbeit), json!({ "days": 2 })).await.ok();
    let w = c.get_json(win).await.ok().json();
    let m = w.as_array().unwrap().iter().find(|i| i["object_id"] == "messe").unwrap();
    assert_eq!((m["start"].as_str(), m["end"].as_str()), (Some("2026-10-22T00:00:00"), Some("2026-10-25T00:00:00")));
    // one standup (Wednesdays 09:00) to Thursday: only that one moves
    let sp = format!("/api/events/alice/{}/standup/move", s.arbeit);
    c.json(Method::POST, &sp, json!({ "days": 1, "at": "2026-10-14T09:00:00" })).await.ok();
    // the moved one again, two days on and back: its override is found however far it lies from its own day
    c.json(Method::POST, &sp, json!({ "days": 2, "at": "2026-10-15T09:00:00" })).await.ok();
    c.json(Method::POST, &sp, json!({ "days": -2, "at": "2026-10-17T09:00:00" })).await.ok();
    let w = c.get_json(win).await.ok().json();
    assert_eq!(from14(&w), ["2026-10-15T09:00:00", "2026-10-21T09:00:00", "2026-10-28T09:00:00"]);
    // the whole series a day earlier: Tuesdays, the moved one with it (to the 14th), the exception too (no 6th)
    c.json(Method::POST, &sp, json!({ "days": -1 })).await.ok();
    let w = c.get_json(win).await.ok().json();
    assert_eq!(from14(&w), ["2026-10-14T09:00:00", "2026-10-20T09:00:00", "2026-10-27T09:00:00"]);
    assert!(!starts(&w, "standup").contains(&"2026-10-06T09:00:00".to_string()), "the exception moved along");
    // the group's calendar is hers to change; bob's own calendars are not
    c.json(Method::POST, &format!("/api/events/group.familie/{}/treffen/move", s.familie), json!({ "days": -3 })).await.ok();
    assert_eq!(starts(&c.get_json(win).await.ok().json(), "treffen"), vec!["2026-10-15T00:00:00".to_string()]);
    assert_eq!(c.json(Method::POST, "/api/events/bob/x/y/move", json!({ "days": 1 })).await.status, StatusCode::FORBIDDEN);
    // nothing to do, an occurrence that is not there, a rule that cannot follow
    assert_eq!(c.json(Method::POST, &sp, json!({ "days": 0 })).await.status, StatusCode::BAD_REQUEST);
    assert_eq!(c.json(Method::POST, &sp, json!({ "days": i64::MIN })).await.status, StatusCode::BAD_REQUEST, "no overflow: a 400, not a panic");
    assert_eq!(c.json(Method::POST, &sp, json!({ "days": 1, "at": "2026-10-16T09:00:00" })).await.status, StatusCode::CONFLICT);
    s.app.put_ics("alice", &s.arbeit, "letzter", &crate::testkit::vevent("letzter", "Letzter Werktag", "DTSTART;TZID=Europe/Berlin:20261030T090000\nDTEND;TZID=Europe/Berlin:20261030T100000\nRRULE:FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1")).await;
    let r = c.json(Method::POST, &format!("/api/events/alice/{}/letzter/move", s.arbeit), json!({ "days": 1 })).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST, "{}", r.body);
}

#[tokio::test]
async fn category_search_rename_delete() {
    let s = seed().await;
    s.app.put_ics("alice", &s.arbeit, "old", &crate::testkit::vevent("old", "Altes Meeting", "DTSTART;TZID=Europe/Berlin:20200302T090000\nDTEND;TZID=Europe/Berlin:20200302T100000\nCATEGORIES:Arbeit")).await;
    let mut c = s.app.login("alice").await;
    let summaries = |r: &serde_json::Value| r["events"].as_array().unwrap().iter().map(|e| e["summary"].as_str().unwrap().to_string()).collect::<std::collections::BTreeSet<_>>();
    // the window (±2 years) leaves the 2020 event out; the dialog's switch and a category filter search every year
    assert_eq!(c.get_json("/api/search?q=altes").await.ok().json()["totals"]["events"], 0);
    assert_eq!(c.get_json("/api/search?q=altes&all=1&span=all").await.ok().json()["totals"]["events"], 1);
    let r = c.get_json("/api/search?q=termin:%20kategorie:ARBEIT&all=1").await.ok().json();
    assert_eq!(summaries(&r), ["Altes Meeting", "Quartalsreview", "Standup"].map(String::from).into());
    assert_eq!((r["totals"]["contacts"].clone(), r["totals"]["tasks"].clone()), (json!(0), json!(0)), "the kind prefix narrows");
    let r = c.get_json("/api/search?q=category:%22Meeting%22%20quartal").await.ok().json();
    assert_eq!(summaries(&r), ["Quartalsreview"].map(String::from).into(), "filter and words together");
    assert_eq!(c.get_json("/api/search?q=category:arb").await.ok().json()["totals"]["events"], 0, "a whole name only");

    // rename: counted first, then applied; the rule moves with it
    c.json(Method::PUT, "/api/category-rules/Arbeit?scope=event", json!({ "when": { "color": { "mode": "default", "value": "#8d6e63" } } })).await.ok();
    let edit = |to: serde_json::Value, apply: bool| json!({ "scope": "event", "name": "Arbeit", "to": to, "apply": apply });
    assert_eq!(c.json(Method::POST, "/api/categories/edit", edit(json!("Bad,Name"), false)).await.status, StatusCode::BAD_REQUEST);
    assert_eq!(c.json(Method::POST, "/api/categories/edit", edit(json!("Büro"), false)).await.ok().json(), json!({ "count": 3, "skipped": 0, "failed": 0, "rest": 0 }));
    assert_eq!(c.get_json(&format!("/api/events/alice/{}/review", s.arbeit)).await.json()["categories"], json!(["Arbeit", "Meeting"]), "counting changes nothing");
    assert_eq!(c.json(Method::POST, "/api/categories/edit", edit(json!(" Büro "), true)).await.ok().json()["count"], 3);
    assert_eq!(c.get_json(&format!("/api/events/alice/{}/review", s.arbeit)).await.json()["categories"], json!(["Büro", "Meeting"]));
    let rules = c.get_json("/api/category-rules?scope=event").await.ok().json();
    assert!(rules.get("Arbeit").is_none() && rules.get("Büro").is_some(), "{rules}");
    assert_eq!(c.get_json("/api/search?q=category:b%C3%BCro&all=1").await.ok().json()["totals"]["events"], 3, "the index follows");

    // delete: from every event, with its rule
    let r = c.json(Method::POST, "/api/categories/edit", json!({ "scope": "event", "name": "Büro", "apply": true })).await.ok().json();
    assert_eq!(r["count"], 3);
    assert_eq!(c.get_json(&format!("/api/events/alice/{}/review", s.arbeit)).await.json()["categories"], json!(["Meeting"]));
    assert_eq!(c.get_json(&format!("/api/events/alice/{}/standup", s.arbeit)).await.json()["categories"], json!([]));
    assert!(c.get_json("/api/category-rules?scope=event").await.ok().json().get("Büro").is_none());
    let cats = c.get_json("/api/categories?scope=event").await.ok().json();
    assert!(!cats.as_array().unwrap().iter().any(|x| x["name"] == "Büro" || x["name"] == "Arbeit"), "{cats}");

    // a new category: kept without a rule, listed with 0; a rule saved and deleted again keeps it; deleting removes it
    let find = |cats: &serde_json::Value| cats.as_array().unwrap().iter().find(|x| x["name"] == "Neu").cloned();
    assert_eq!(c.json(Method::POST, "/api/categories/new", json!({ "scope": "event", "name": "Neu" })).await.ok().json()["id"], "Neu");
    assert_eq!(find(&c.get_json("/api/categories?scope=event").await.ok().json()), Some(json!({ "name": "Neu", "count": 0, "rule": false, "section": "own" })));
    assert!(c.get_json("/api/category-rules?scope=event").await.ok().json().get("Neu").is_none(), "no rule to apply");
    c.json(Method::PUT, "/api/category-rules/Neu?scope=event", json!({ "when": { "color": { "mode": "default", "value": "#8d6e63" } } })).await.ok();
    c.json(Method::POST, "/api/categories/new", json!({ "scope": "event", "name": "Neu" })).await.ok();
    assert!(c.get_json("/api/category-rules?scope=event").await.ok().json().get("Neu").is_some(), "+ on a name with a rule keeps it");
    c.json(Method::DELETE, "/api/category-rules/Neu?scope=event", json!({})).await.ok();
    assert_eq!(find(&c.get_json("/api/categories?scope=event").await.ok().json()), Some(json!({ "name": "Neu", "count": 0, "rule": false, "section": "own" })));
    c.json(Method::POST, "/api/categories/edit", json!({ "scope": "event", "name": "Neu", "apply": true })).await.ok();
    assert_eq!(find(&c.get_json("/api/categories?scope=event").await.ok().json()), None);
    assert_eq!(c.json(Method::POST, "/api/categories/new", json!({ "scope": "event", "name": "a,b" })).await.status, StatusCode::BAD_REQUEST);
}

/// One occurrence of a series on its own (`?at=` / `occurrence`): read, changed, deleted; then the whole series
/// changed: each changed occurrence keeps what it changed itself and takes the rest from the series; a pattern change
/// that leaves one without its day asks first.
#[tokio::test]
async fn series_occurrence_alone_and_series_follow() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let series = json!({
        "principal": "alice", "cal_id": s.privat, "summary": "Yoga", "location": "Halle",
        "start": "2026-10-05T18:00:00", "end": "2026-10-05T19:00:00", "rrule": "FREQ=WEEKLY;COUNT=5", "alarms": [{ "minutes": 15 }]
    });
    let id = c.json(Method::POST, "/api/events", series.clone()).await.ok().json()["id"].as_str().unwrap().to_string();
    let path = format!("/api/events/alice/{}/{id}", s.privat);
    let one = |at: &str| format!("{path}?at={at}");
    // read one occurrence: itself, no rule, the stored object's version
    let etag0 = c.get_json(&path).await.ok().json()["etag"].clone();
    let d = c.get_json(&one("2026-10-12T18:00:00")).await.ok().json();
    assert_eq!((d["summary"].as_str(), d["start"].as_str(), d["rrule"].is_null(), d["occurrence"].as_str()), (Some("Yoga"), Some("2026-10-12T18:00:00"), true, Some("2026-10-12T18:00:00")));
    assert_eq!(d["etag"], etag0);
    assert_eq!(c.get_json(&one("2026-10-13T18:00:00")).await.status, StatusCode::CONFLICT, "no occurrence starts then");
    // change it alone: another title; another one an hour later
    let mut o = d.clone();
    o["summary"] = json!("Yoga extra");
    c.json(Method::PUT, &path, o).await.ok();
    let mut o = c.get_json(&one("2026-10-19T18:00:00")).await.ok().json();
    (o["start"], o["end"]) = (json!("2026-10-19T20:00:00"), json!("2026-10-19T21:00:00"));
    c.json(Method::PUT, &path, o.clone()).await.ok();
    // another calendar for one occurrence alone: refused
    o["cal_id"] = json!(s.arbeit);
    o["etag"] = c.get_json(&path).await.json()["etag"].clone();
    assert_eq!(c.json(Method::PUT, &path, o).await.status, StatusCode::BAD_REQUEST);
    // delete one alone (the version shown: a stale one is a conflict)
    let etag = c.get_json(&path).await.json()["etag"].as_str().unwrap().replace('"', "%22");
    assert_eq!(c.delete(&format!("{}&etag={}", one("2026-10-26T18:00:00"), etag0.as_str().unwrap().replace('"', "%22"))).await.status, StatusCode::CONFLICT);
    c.delete(&format!("{}&etag={etag}", one("2026-10-26T18:00:00"))).await.ok();
    assert_eq!(occurrences(&mut c, &id).await, ["2026-10-05T18:00:00 Yoga", "2026-10-12T18:00:00 Yoga extra", "2026-10-19T20:00:00 Yoga", "2026-11-02T18:00:00 Yoga"]);
    assert_eq!(c.get_json(&one("2026-10-12T18:00:00")).await.ok().json()["location"], "Halle");

    // the series: other title and place, half an hour later — the occurrences keep only what they changed
    let d = c.get_json(&path).await.ok().json();
    assert_eq!(d["exdates"], json!(["2026-10-26T18:00:00"]));
    let mut upd = series.clone();
    (upd["summary"], upd["location"], upd["start"], upd["end"]) = (json!("Pilates"), json!("Studio"), json!("2026-10-05T18:30:00"), json!("2026-10-05T19:30:00"));
    (upd["exdates"], upd["etag"]) = (json!(["2026-10-26T18:30:00"]), d["etag"].clone());
    c.json(Method::PUT, &path, upd.clone()).await.ok();
    assert_eq!(occurrences(&mut c, &id).await, ["2026-10-05T18:30:00 Pilates", "2026-10-12T18:30:00 Yoga extra", "2026-10-19T20:00:00 Pilates", "2026-11-02T18:30:00 Pilates"]);
    let extra = c.get_json(&one("2026-10-12T18:30:00")).await.ok().json();
    assert_eq!((extra["location"].as_str(), extra["alarms"][0]["minutes"].as_i64()), (Some("Studio"), Some(15)));
    // a pattern without the 12th (every second week from the 5th): asked first, then that occurrence is gone
    upd["rrule"] = json!("FREQ=WEEKLY;INTERVAL=2;COUNT=3");
    upd["etag"] = c.get_json(&path).await.json()["etag"].clone();
    let r = c.json(Method::PUT, &path, upd.clone()).await;
    assert_eq!((r.status, r.json()), (StatusCode::UNPROCESSABLE_ENTITY, json!({ "code": "confirm-series", "lost": 1 })));
    upd["confirm_series"] = json!(true);
    c.json(Method::PUT, &path, upd).await.ok();
    assert_eq!(occurrences(&mut c, &id).await, ["2026-10-05T18:30:00 Pilates", "2026-10-19T20:00:00 Pilates", "2026-11-02T18:30:00 Pilates"]);
}

/// "This and all following": the series splits at an occurrence — the old one ends before it, a new one starts there
/// with the change and takes the later changed occurrences along (they keep what they changed); deleting from an
/// occurrence on ends the series there, from its first one deletes it.
#[tokio::test]
async fn series_split_this_and_following() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let series = json!({ "principal": "alice", "cal_id": s.privat, "summary": "Kurs", "start": "2026-10-05T18:00:00", "end": "2026-10-05T19:00:00", "rrule": "FREQ=WEEKLY;COUNT=6" });
    let id = c.json(Method::POST, "/api/events", series.clone()).await.ok().json()["id"].as_str().unwrap().to_string();
    let path = format!("/api/events/alice/{}/{id}", s.privat);
    // one changed alone (the 19th), one deleted alone (the 26th)
    let mut o = c.get_json(&format!("{path}?at=2026-10-19T18:00:00")).await.ok().json();
    o["summary"] = json!("Kurs extra");
    c.json(Method::PUT, &path, o).await.ok();
    let etag = c.get_json(&path).await.json()["etag"].as_str().unwrap().replace('"', "%22");
    c.delete(&format!("{path}?at=2026-10-26T18:00:00&etag={etag}")).await.ok();
    // read from the 12th on: its start, the rule's remaining count, the exceptions from there
    let d = c.get_json(&format!("{path}?at=2026-10-12T18:00:00&following=true")).await.ok().json();
    assert_eq!((d["start"].as_str(), d["rrule"].as_str(), d["following"].as_str()), (Some("2026-10-12T18:00:00"), Some("FREQ=WEEKLY;COUNT=5"), Some("2026-10-12T18:00:00")));
    assert_eq!(d["exdates"], json!(["2026-10-26T18:00:00"]));
    // from the 12th on: another title, an hour later
    let mut f = d.clone();
    (f["summary"], f["start"], f["end"], f["exdates"]) = (json!("Kurs neu"), json!("2026-10-12T19:00:00"), json!("2026-10-12T20:00:00"), json!(["2026-10-26T19:00:00"]));
    c.json(Method::PUT, &path, f).await.ok();
    let w = c.get_json("/api/events?start=2026-10-01&end=2026-11-30").await.ok().json();
    let mine: Vec<(String, String, String)> = w.as_array().unwrap().iter().filter(|i| i["summary"].as_str().unwrap().starts_with("Kurs")).map(|i| (i["start"].as_str().unwrap().to_string(), i["summary"].as_str().unwrap().to_string(), i["object_id"].as_str().unwrap().to_string())).collect();
    let shown: Vec<String> = mine.iter().map(|(a, b, _)| format!("{a} {b}")).collect();
    assert_eq!(shown, ["2026-10-05T18:00:00 Kurs", "2026-10-12T19:00:00 Kurs neu", "2026-10-19T19:00:00 Kurs extra", "2026-11-02T19:00:00 Kurs neu", "2026-11-09T19:00:00 Kurs neu"]);
    let new_id = mine[1].2.clone();
    assert_ne!(new_id, id, "the series from the 12th on is an object of its own");
    assert_eq!(mine[2].2, new_id, "the changed occurrence moved along");
    let old = c.get_json(&path).await.ok().json();
    assert!(old["rrule"].as_str().unwrap().contains("UNTIL=") && !old["rrule"].as_str().unwrap().contains("COUNT"), "{}", old["rrule"]);
    assert_eq!(old["has_overrides"], false);
    // delete from the 2nd of November on: the new series ends; from the old one's first: it goes whole
    let np = format!("/api/events/alice/{}/{new_id}", s.privat);
    c.delete(&format!("{np}?at=2026-11-02T19:00:00&following=true")).await.ok();
    c.delete(&format!("{path}?at=2026-10-05T18:00:00&following=true")).await.ok();
    assert_eq!(c.get_json(&path).await.status, StatusCode::NOT_FOUND);
    let w = c.get_json("/api/events?start=2026-10-01&end=2026-11-30").await.ok().json();
    let left: Vec<String> = w.as_array().unwrap().iter().filter(|i| i["summary"].as_str().unwrap().starts_with("Kurs")).map(|i| i["start"].as_str().unwrap().to_string()).collect();
    assert_eq!(left, ["2026-10-12T19:00:00", "2026-10-19T19:00:00"]);
}

/// The last date of a series deleted on its own, or every date before a split excluded: no empty object stays behind.
#[tokio::test]
async fn a_series_without_dates_left_is_deleted() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let id = c.json(Method::POST, "/api/events", json!({ "principal": "alice", "cal_id": s.privat, "summary": "Zweimal", "start": "2026-10-05T18:00:00", "end": "2026-10-05T19:00:00", "rrule": "FREQ=WEEKLY;COUNT=2" })).await.ok().json()["id"].as_str().unwrap().to_string();
    let path = format!("/api/events/alice/{}/{id}", s.privat);
    c.delete(&format!("{path}?at=2026-10-05T18:00:00")).await.ok();
    assert_eq!(c.get_json(&path).await.ok().json()["exdates"], json!(["2026-10-05T18:00:00"]));
    c.delete(&format!("{path}?at=2026-10-12T18:00:00")).await.ok();
    assert_eq!(c.get_json(&path).await.status, StatusCode::NOT_FOUND, "its last date gone: the event is gone");
    // from the 12th on, with the 5th excluded: nothing before the split is left, so it goes whole
    let id = c.json(Method::POST, "/api/events", json!({ "principal": "alice", "cal_id": s.privat, "summary": "Dreimal", "start": "2026-10-05T18:00:00", "end": "2026-10-05T19:00:00", "rrule": "FREQ=WEEKLY;COUNT=3" })).await.ok().json()["id"].as_str().unwrap().to_string();
    let path = format!("/api/events/alice/{}/{id}", s.privat);
    c.delete(&format!("{path}?at=2026-10-05T18:00:00")).await.ok();
    c.delete(&format!("{path}?at=2026-10-12T18:00:00&following=true")).await.ok();
    assert_eq!(c.get_json(&path).await.status, StatusCode::NOT_FOUND);
}

/// Start and title of each occurrence of `id` in October 2026 (and early November).
async fn occurrences(c: &mut crate::testkit::Client, id: &str) -> Vec<String> {
    let w = c.get_json("/api/events?start=2026-10-01&end=2026-11-10").await.ok().json();
    w.as_array().unwrap().iter().filter(|i| i["object_id"] == id).map(|i| format!("{} {}", i["start"].as_str().unwrap(), i["summary"].as_str().unwrap())).collect()
}

/// Local starts (the user's zone, Europe/Berlin) of every occurrence of `id` from October to early December 2026.
async fn starts(c: &mut crate::testkit::Client, id: &str) -> Vec<String> {
    let w = c.get_json("/api/events?start=2026-10-01&end=2026-12-10").await.ok().json();
    w.as_array().unwrap().iter().filter(|i| i["object_id"] == id).map(|i| i["start"].as_str().unwrap().to_string()).collect()
}

async fn stored(app: &crate::testkit::TestApp, owner: &str, cal: &str, id: &str) -> String {
    use rustical_store::CalendarReadStore;
    app.state.raw().calendars.get_object(owner, cal, id, false).await.unwrap().get_ics().replace("\r\n ", "")
}

/// A save writes the times in the zone form the event is stored in (a TZID zone, UTC, floating), whatever zone the
/// editor's times are in: a New York series (Monday 20:00 there = Tuesday 02:00 in Berlin) keeps its Mondays, a UTC
/// series its UTC hour across the DST change, a floating one its wall clock (with a floating UNTIL). The editor sends
/// the page's zone, an API client the detail's own `timezone`: neither moves anything.
#[tokio::test]
async fn a_save_keeps_the_stored_zone() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    for (id, body, rrule, kept) in [
        ("ny", "DTSTART;TZID=America/New_York:20261012T200000\nDTEND;TZID=America/New_York:20261012T210000\nRRULE:FREQ=WEEKLY;BYDAY=MO;COUNT=4\nEXDATE;TZID=America/New_York:20261019T200000", None, ["DTSTART;TZID=America/New_York:20261012T200000\r\n", "DTEND;TZID=America/New_York:20261012T210000\r\n", "EXDATE;TZID=America/New_York:20261019T200000\r\n", "TZID:America/New_York\r\n"]),
        ("utc", "DTSTART:20261014T180000Z\nDTEND:20261014T190000Z\nRRULE:FREQ=WEEKLY;COUNT=4\nEXDATE:20261021T180000Z", None, ["DTSTART:20261014T180000Z\r\n", "DTEND:20261014T190000Z\r\n", "EXDATE:20261021T180000Z\r\n", "RRULE:FREQ=WEEKLY;COUNT=4\r\n"]),
        ("fl", "DTSTART:20261014T180000\nDTEND:20261014T190000\nRRULE:FREQ=WEEKLY;UNTIL=20261104T235959", Some("FREQ=WEEKLY;UNTIL=20261104"), ["DTSTART:20261014T180000\r\n", "DTEND:20261014T190000\r\n", "RRULE:FREQ=WEEKLY;UNTIL=20261104T235959\r\n", "SUMMARY:fl 2\r\n"]),
    ] {
        s.app.put_ics("alice", &s.privat, id, &crate::testkit::vevent(id, id, body)).await;
        let path = format!("/api/events/alice/{}/{id}", s.privat);
        let before = starts(&mut c, id).await;
        assert!(before.len() >= 3, "{id}: {before:?}");
        let d = c.get_json(&path).await.ok().json();
        assert_eq!(d["timezone"], "Europe/Berlin", "{id}: the zone of the detail's times");
        // as the editor sends it: the page's zone; the UNTIL as a bare date
        let mut b = d.clone();
        (b["summary"], b["timezone"]) = (json!(format!("{id} 1")), json!("Europe/Berlin"));
        if let Some(r) = rrule {
            b["rrule"] = json!(r);
        }
        c.json(Method::PUT, &path, b).await.ok();
        assert_eq!(starts(&mut c, id).await, before, "{id}: an editor save moved the occurrences");
        // as an API client sends the detail back
        let mut b = c.get_json(&path).await.ok().json();
        b["summary"] = json!(format!("{id} 2"));
        c.json(Method::PUT, &path, b).await.ok();
        assert_eq!(starts(&mut c, id).await, before, "{id}: the detail sent back moved the occurrences");
        let ics = stored(&s.app, "alice", &s.privat, id).await;
        for k in kept {
            assert!(ics.contains(k), "{id}: {k:?} missing in\n{ics}");
        }
    }
    // a changed time is taken in the editor's zone and written in the stored one: an hour later is 21:00 in New York
    let path = format!("/api/events/alice/{}/ny", s.privat);
    let mut b = c.get_json(&path).await.ok().json();
    (b["start"], b["end"], b["exdates"]) = (json!("2026-10-13T03:00:00"), json!("2026-10-13T04:00:00"), json!([]));
    c.json(Method::PUT, &path, b).await.ok();
    let ics = stored(&s.app, "alice", &s.privat, "ny").await;
    assert!(ics.contains("DTSTART;TZID=America/New_York:20261012T210000\r\n") && ics.contains("DTEND;TZID=America/New_York:20261012T220000\r\n"), "{ics}");
    assert_eq!(starts(&mut c, "ny").await, ["2026-10-13T03:00:00", "2026-10-20T03:00:00", "2026-10-27T02:00:00", "2026-11-03T03:00:00"], "Mondays in New York");
}

/// One occurrence alone, "this and all following" and a move to another calendar write in the stored zone too.
#[tokio::test]
async fn occurrence_split_and_move_keep_the_stored_zone() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.privat, "ny", &crate::testkit::vevent("ny", "NY", "DTSTART;TZID=America/New_York:20261012T200000\nDTEND;TZID=America/New_York:20261012T210000\nRRULE:FREQ=WEEKLY;BYDAY=MO;COUNT=6")).await;
    let path = format!("/api/events/alice/{}/ny", s.privat);
    let before = starts(&mut c, "ny").await;
    // the second one alone, retitled
    let mut o = c.get_json(&format!("{path}?at={}", before[1])).await.ok().json();
    (o["summary"], o["timezone"]) = (json!("NY one"), json!("Europe/Berlin"));
    c.json(Method::PUT, &path, o).await.ok();
    assert_eq!(starts(&mut c, "ny").await, before);
    let ics = stored(&s.app, "alice", &s.privat, "ny").await;
    assert!(ics.contains("RECURRENCE-ID;TZID=America/New_York:20261019T200000\r\n") && ics.contains("DTSTART;TZID=America/New_York:20261019T200000\r\n"), "{ics}");
    // from the fourth on, retitled: the new series is a New York one as well
    let mut f = c.get_json(&format!("{path}?at={}&following=true", before[3])).await.ok().json();
    (f["summary"], f["timezone"]) = (json!("NY later"), json!("Europe/Berlin"));
    c.json(Method::PUT, &path, f).await.ok();
    let w = c.get_json("/api/events?start=2026-10-01&end=2026-12-10").await.ok().json();
    let all: Vec<(String, String)> = w.as_array().unwrap().iter().filter(|i| i["summary"].as_str().unwrap().starts_with("NY")).map(|i| (i["start"].as_str().unwrap().to_string(), i["object_id"].as_str().unwrap().to_string())).collect();
    assert_eq!(all.iter().map(|x| x.0.clone()).collect::<Vec<_>>(), before, "the split moved occurrences");
    let new_id = all[3].1.clone();
    assert_ne!(new_id, "ny");
    let ics = stored(&s.app, "alice", &s.privat, &new_id).await;
    assert!(ics.contains("DTSTART;TZID=America/New_York:20261102T200000\r\n") && ics.contains("BYDAY=MO"), "{ics}");
    // the old part into another calendar
    let mut m = c.get_json(&path).await.ok().json();
    (m["cal_id"], m["timezone"]) = (json!(s.arbeit), json!("Europe/Berlin"));
    let moved = c.json(Method::PUT, &path, m).await.ok().json()["id"].as_str().unwrap().to_string();
    let ics = stored(&s.app, "alice", &s.arbeit, &moved).await;
    assert!(ics.contains("DTSTART;TZID=America/New_York:20261012T200000\r\n") && ics.contains("RECURRENCE-ID;TZID=America/New_York:20261019T200000\r\n"), "{ics}");
    assert_eq!(starts(&mut c, &moved).await, before[..3]);
}

/// A series of RDATEs alone (no RRULE; PractiCalUploader sends series so): DTSTART is its first date (RFC 5545
/// §3.8.5.2), and a save keeps its RDATEs and EXDATEs.
#[tokio::test]
async fn rdate_only_series_keeps_its_dates() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.privat, "rd", &crate::testkit::vevent("rd", "Termine", "DTSTART;TZID=Europe/Berlin:20261005T180000\nDTEND;TZID=Europe/Berlin:20261005T190000\nRDATE;TZID=Europe/Berlin:20261012T180000,20261019T180000,20261026T180000\nEXDATE;TZID=Europe/Berlin:20261019T180000")).await;
    let path = format!("/api/events/alice/{}/rd", s.privat);
    let all = ["2026-10-05T18:00:00", "2026-10-12T18:00:00", "2026-10-26T18:00:00"];
    assert_eq!(starts(&mut c, "rd").await, all, "DTSTART is the first date");
    let d = c.get_json(&path).await.ok().json();
    assert_eq!((d["rrule"].is_null(), d["rdates"].as_array().unwrap().len(), d["exdates"].as_array().unwrap().len()), (true, 3, 1));
    let mut b = d.clone();
    (b["summary"], b["timezone"]) = (json!("Termine neu"), json!("Europe/Berlin"));
    c.json(Method::PUT, &path, b).await.ok();
    assert_eq!(starts(&mut c, "rd").await, all, "a save lost dates");
    let d2 = c.get_json(&path).await.ok().json();
    assert_eq!((&d2["rdates"], &d2["exdates"]), (&d["rdates"], &d["exdates"]));
    // one of them alone, and from the second on
    let mut o = c.get_json(&format!("{path}?at=2026-10-05T18:00:00")).await.ok().json();
    o["summary"] = json!("Erster");
    c.json(Method::PUT, &path, o).await.ok();
    assert_eq!(starts(&mut c, "rd").await, all);
    // a plain event's leftover EXDATE is not written: it would exclude its only date
    let id = c.json(Method::POST, "/api/events", json!({ "principal": "alice", "cal_id": s.privat, "summary": "Einmal", "start": "2026-10-07T10:00:00", "end": "2026-10-07T11:00:00", "exdates": ["2026-10-07T10:00:00"] })).await.ok().json()["id"].as_str().unwrap().to_string();
    assert!(!stored(&s.app, "alice", &s.privat, &id).await.contains("EXDATE"));
}

/// An event without length (DTEND = DTSTART, or DTSTART alone) keeps it through a save: no DTEND, zero duration (RFC
/// 5545 §3.6.1); a new one with end = start through the API as well (the editor gives a new event's empty end an hour).
#[tokio::test]
async fn zero_length_event_stays_zero_length() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.privat, "z", &crate::testkit::vevent("z", "Marker", "DTSTART;TZID=Europe/Berlin:20261005T180000\nDTEND;TZID=Europe/Berlin:20261005T180000")).await;
    s.app.put_ics("alice", &s.privat, "z2", &crate::testkit::vevent("z2", "Nur Start", "DTSTART;TZID=Europe/Berlin:20261006T180000")).await;
    let new = c.json(Method::POST, "/api/events", json!({ "principal": "alice", "cal_id": s.privat, "summary": "Null", "start": "2026-10-07T10:00:00", "end": "2026-10-07T10:00:00" })).await.ok().json()["id"].as_str().unwrap().to_string();
    for id in ["z", "z2", new.as_str()] {
        let path = format!("/api/events/alice/{}/{id}", s.privat);
        let mut d = c.get_json(&path).await.ok().json();
        assert_eq!(d["end"], d["start"], "{id}");
        (d["summary"], d["timezone"]) = (json!("neu"), json!("Europe/Berlin"));
        c.json(Method::PUT, &path, d.clone()).await.ok();
        let d2 = c.get_json(&path).await.ok().json();
        assert_eq!((&d2["start"], &d2["end"]), (&d["start"], &d["start"]), "{id}: a save gave it a length");
        assert!(!stored(&s.app, "alice", &s.privat, id).await.contains("DTEND"), "{id}");
    }
}

/// A whole-object delete names the version the editor showed (`?etag=` or If-Match): a version changed since is not
/// deleted (409 with the err-changed-* text), the shown one is; without a version (scripts, the seed) it goes as before.
/// Events, occurrences, tasks and contacts, an own calendar and a group's write share.
#[tokio::test]
async fn a_delete_checks_the_version() {
    let w = super::seed::seed_shared().await;
    let s = &w.s;
    let mut c = s.app.login("alice").await;
    let q = |e: &serde_json::Value| e.as_str().unwrap().replace('"', "%22");
    // an event: read, changed elsewhere (DAV), the stale delete refused and the event still there
    let path = format!("/api/events/alice/{}/zahnarzt", s.privat);
    let old = c.get_json(&path).await.ok().json()["etag"].clone();
    s.app.put_ics("alice", &s.privat, "zahnarzt", &crate::testkit::vevent("zahnarzt", "Zahnarzt verlegt", "DTSTART;TZID=Europe/Berlin:20261016T100000\nDTEND;TZID=Europe/Berlin:20261016T110000")).await;
    let r = c.delete(&format!("{path}?etag={}", q(&old))).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::CONFLICT, "Der Termin wurde anderswo geändert – bitte neu laden."));
    assert_eq!(c.get_json(&path).await.ok().json()["summary"], "Zahnarzt verlegt");
    // the same through If-Match; then the version shown now
    let tok = c.csrf.clone();
    let stale = old.as_str().unwrap().to_string();
    let r = c.send(Method::DELETE, &path, &[("if-match", &stale), ("sec-fetch-site", "same-origin"), ("x-csrf-token", &tok)], axum::body::Body::empty()).await;
    assert_eq!(r.status, StatusCode::CONFLICT, "If-Match");
    let now = c.get_json(&path).await.ok().json()["etag"].clone();
    c.delete(&format!("{path}?etag={}", q(&now))).await.ok();
    assert_eq!(c.get_json(&path).await.status, StatusCode::NOT_FOUND);
    // a series' occurrence and "this and following" check the same version (events::delete_occurrence / _following)
    let sp = format!("/api/events/alice/{}/standup", s.arbeit);
    let old = c.get_json(&sp).await.ok().json()["etag"].clone();
    s.app.put_ics("alice", &s.arbeit, "standup", &crate::testkit::vevent("standup", "Standup neu", "DTSTART;TZID=Europe/Berlin:20260902T090000\nDTEND;TZID=Europe/Berlin:20260902T091500\nRRULE:FREQ=WEEKLY;BYDAY=WE")).await;
    assert_eq!(c.delete(&format!("{sp}?at=2026-10-14T09:00:00&etag={}", q(&old))).await.status, StatusCode::CONFLICT);
    assert_eq!(c.delete(&format!("{sp}?at=2026-10-14T09:00:00&following=true&etag={}", q(&old))).await.status, StatusCode::CONFLICT);
    assert_eq!(c.delete(&format!("{sp}?etag={}", q(&old))).await.status, StatusCode::CONFLICT);
    assert_eq!(c.get_json(&sp).await.ok().json()["summary"], "Standup neu");
    // a task: the task's own text
    let tp = format!("/api/tasks/alice/{}/steuer", s.aufgaben);
    let old = c.get_json(&tp).await.ok().json()["etag"].clone();
    s.app.put_ics("alice", &s.aufgaben, "steuer", &crate::testkit::vtodo("steuer", "Steuer bis Ende Oktober", "DUE;VALUE=DATE:20261031")).await;
    let r = c.delete(&format!("{tp}?etag={}", q(&old))).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::CONFLICT, "Die Aufgabe wurde anderswo geändert – bitte neu laden."));
    let now = c.get_json(&tp).await.ok().json()["etag"].clone();
    c.delete(&format!("{tp}?etag={}", q(&now))).await.ok();
    assert_eq!(c.get_json(&tp).await.status, StatusCode::NOT_FOUND);
    // without a version: deleted whatever it is now (unchanged for API clients)
    c.delete(&format!("/api/tasks/alice/{}/fenster", s.aufgaben)).await.ok();
    // a contact
    let cp = format!("/api/contacts/alice/{}/anna", s.freunde);
    let old = c.get_json(&cp).await.ok().json()["etag"].clone();
    s.app.put_vcf("alice", &s.freunde, "anna", "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:anna\r\nFN:Anna Schmidt-Neu\r\nN:Schmidt-Neu;Anna;;;\r\nEND:VCARD\r\n").await;
    let r = c.delete(&format!("{cp}?etag={}", q(&old))).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::CONFLICT, "Der Kontakt wurde anderswo geändert – bitte neu laden."));
    let now = c.get_json(&cp).await.ok().json()["etag"].clone();
    c.delete(&format!("{cp}?etag={}", q(&now))).await.ok();
    assert_eq!(c.get_json(&cp).await.status, StatusCode::NOT_FOUND);
    // a group's write share: erin's stale delete of bob's event refused, the shown version deleted
    let mut erin = s.app.login("erin").await;
    let ep = format!("/api/events/group.team/{}/plan", w.team_copy);
    let old = erin.get_json(&ep).await.ok().json()["etag"].clone();
    s.app.put_ics("bob", &w.team, "plan", &crate::testkit::vevent("plan", "Teamplan verschoben", "DTSTART;TZID=Europe/Berlin:20261014T120000\nDTEND;TZID=Europe/Berlin:20261014T130000")).await;
    assert_eq!(erin.delete(&format!("{ep}?etag={}", q(&old))).await.status, StatusCode::CONFLICT);
    let now = erin.get_json(&ep).await.ok().json()["etag"].clone();
    erin.delete(&format!("{ep}?etag={}", q(&now))).await.ok();
    assert_eq!(erin.get_json(&ep).await.status, StatusCode::NOT_FOUND);
}

/// The editor sends a series' EXDATE/RDATE values back as the detail gave them (strip.js `rrDates`), and a day struck
/// on its strip as that date with the form's start time: a UTC series across the DST change and a New York one in the
/// week only one of the two zones changed keep their exceptions, an extra date its own time, and a newly struck day
/// takes its occurrence away (events/props.rs `snap_exdates`).
#[tokio::test]
async fn exceptions_keep_naming_their_occurrences_across_zones() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.privat, "utc", &crate::testkit::vevent("utc", "UTC-Serie", "DTSTART:20260302T080000Z\nDTEND:20260302T090000Z\nRRULE:FREQ=DAILY;COUNT=60\nEXDATE:20260401T080000Z")).await;
    s.app.put_ics("alice", &s.privat, "ny", &crate::testkit::vevent("ny", "NY-Serie", "DTSTART;TZID=America/New_York:20261012T200000\nDTEND;TZID=America/New_York:20261012T210000\nRRULE:FREQ=WEEKLY;BYDAY=MO;COUNT=5\nEXDATE;TZID=America/New_York:20261019T200000")).await;
    s.app.put_ics("alice", &s.privat, "rd", &crate::testkit::vevent("rd", "RDATE-Serie", "DTSTART;TZID=Europe/Berlin:20261005T090000\nDTEND;TZID=Europe/Berlin:20261005T100000\nRRULE:FREQ=WEEKLY;COUNT=3\nRDATE;TZID=Europe/Berlin:20261007T150000")).await;
    assert_eq!(day(&mut c, "utc", "2026-04-15").await, ["2026-04-15T10:00:00"]);
    assert_eq!(day(&mut c, "ny", "2026-10-27").await, ["2026-10-27T01:00:00"]);
    // the detail sent back with a new title, its lists as read plus one struck day each (date + start time)
    for (id, struck) in [("utc", "2026-04-15"), ("ny", "2026-10-27"), ("rd", "")] {
        let path = format!("/api/events/alice/{}/{id}", s.privat);
        let mut d = c.get_json(&path).await.ok().json();
        let time = d["start"].as_str().unwrap()[11..].to_string();
        if !struck.is_empty() {
            d["exdates"].as_array_mut().unwrap().push(json!(format!("{struck}T{time}")));
        }
        d["summary"] = json!(format!("{id} umbenannt"));
        c.json(Method::PUT, &path, d).await.ok();
    }
    assert_eq!(day(&mut c, "utc", "2026-04-01").await, Vec::<String>::new(), "the stored exception stays (10:00 CEST = 08:00Z)");
    assert_eq!(day(&mut c, "utc", "2026-04-15").await, Vec::<String>::new(), "the struck day's occurrence is gone");
    assert_eq!(day(&mut c, "utc", "2026-04-16").await, ["2026-04-16T10:00:00"]);
    assert_eq!(day(&mut c, "ny", "2026-10-20").await, Vec::<String>::new());
    assert_eq!(day(&mut c, "ny", "2026-10-27").await, Vec::<String>::new());
    assert_eq!(day(&mut c, "ny", "2026-11-03").await, ["2026-11-03T02:00:00"]);
    assert_eq!(day(&mut c, "rd", "2026-10-07").await, ["2026-10-07T15:00:00"], "the extra date keeps its time");
    let ics = stored(&s.app, "alice", &s.privat, "utc").await;
    assert!(ics.contains("EXDATE:20260401T080000Z") && ics.contains("EXDATE:20260415T080000Z"), "{ics}");
    let ics = stored(&s.app, "alice", &s.privat, "ny").await;
    assert!(ics.contains("EXDATE;TZID=America/New_York:20261019T200000") && ics.contains("EXDATE;TZID=America/New_York:20261026T200000"), "{ics}");
}

/// A UTC series' start moved to a day of another Berlin offset at the time it shows (09:00 CET → 09:00 CEST: 08:00Z →
/// 07:00Z), 28 days later: the exception moved with its occurrence as the editor sends it (its date 28 days later, its
/// time as read: 15 April 10:00 CEST = the old 08:00Z → 13 May 10:00, strip.js `rrFollowDate`) names the new
/// occurrence of its day (`snap_exdates`); 15 April is no longer skipped.
#[tokio::test]
async fn a_kept_exception_follows_a_start_moved_across_dst() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.privat, "utc", &crate::testkit::vevent("utc", "UTC-Serie", "DTSTART:20260302T080000Z\nDTEND:20260302T090000Z\nRRULE:FREQ=DAILY;COUNT=60\nEXDATE:20260415T080000Z")).await;
    let path = format!("/api/events/alice/{}/utc", s.privat);
    let mut d = c.get_json(&path).await.ok().json();
    assert_eq!(d["exdates"], json!(["2026-04-15T10:00:00"]));
    (d["start"], d["end"], d["exdates"]) = (json!("2026-03-30T09:00:00"), json!("2026-03-30T10:00:00"), json!(["2026-05-13T10:00:00"]));
    c.json(Method::PUT, &path, d).await.ok();
    assert_eq!(day(&mut c, "utc", "2026-04-15").await, ["2026-04-15T09:00:00"]);
    assert_eq!(day(&mut c, "utc", "2026-05-12").await, ["2026-05-12T09:00:00"]);
    assert_eq!(day(&mut c, "utc", "2026-05-13").await, Vec::<String>::new());
    assert!(stored(&s.app, "alice", &s.privat, "utc").await.contains("EXDATE:20260513T070000Z"));
}

/// Local starts (Europe/Berlin) of `id`'s occurrences on the day `d`.
async fn day(c: &mut crate::testkit::Client, id: &str, d: &str) -> Vec<String> {
    let next = chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").unwrap().succ_opt().unwrap();
    let w = c.get_json(&format!("/api/events?start={d}&end={next}")).await.ok().json();
    w.as_array().unwrap().iter().filter(|i| i["object_id"] == id).map(|i| i["start"].as_str().unwrap().to_string()).collect()
}

/// "This and all following" with an occurrence after the split changed on its own: every kind of change of that
/// occurrence (title, location, time, drag, saved unchanged) × every kind of save from the split on (title, location,
/// rule, start, nothing), by the owner and by a sharee through a group's share. An override the save leaves as it is
/// moves into the new series under the new series' UID (it kept the old one, and the store refused the object:
/// "Differing UIDs inside a calendar object"); a changed title stays the occurrence's own.
#[tokio::test]
async fn series_split_after_an_override_of_any_kind() {
    let w = crate::it::seed::seed_shared().await;
    let app = &w.s.app;
    let mut n = 0;
    let mut bad = vec![];
    for (who, principal, cal, owner, store_cal) in [("alice", "alice", w.s.privat.clone(), "alice", w.s.privat.clone()), ("erin", "group.team", w.team_copy.clone(), "bob", w.team.clone())] {
        let mut c = app.login(who).await;
        for ov in ["title", "location", "time", "drag", "unchanged"] {
            for ed in ["title", "location", "rule", "start", "nothing"] {
                n += 1;
                let name = format!("Kurs{n}");
                let series = json!({ "principal": principal, "cal_id": cal, "summary": name, "start": "2026-11-02T10:00:00", "end": "2026-11-02T11:00:00", "rrule": "FREQ=WEEKLY;COUNT=8" });
                let id = c.json(Method::POST, "/api/events", series).await.ok().json()["id"].as_str().unwrap().to_string();
                let path = format!("/api/events/{principal}/{cal}/{id}");
                // the 4th occurrence (23 Nov) on its own
                if ov == "drag" {
                    let etag = c.get_json(&path).await.ok().json()["etag"].clone();
                    c.json(Method::POST, &format!("{path}/move"), json!({ "days": 1, "at": "2026-11-23T10:00:00", "etag": etag })).await.ok();
                } else {
                    let mut o = c.get_json(&format!("{path}?at=2026-11-23T10:00:00")).await.ok().json();
                    o["timezone"] = json!(null);
                    match ov {
                        "title" => o["summary"] = json!(format!("{name} Sonder")),
                        "location" => o["location"] = json!("Raum 9"),
                        "time" => (o["start"], o["end"]) = (json!("2026-11-23T11:00:00"), json!("2026-11-23T12:00:00")),
                        _ => {}
                    }
                    c.json(Method::PUT, &path, o).await.ok();
                }
                // from the 3rd (16 Nov) on
                let mut f = c.get_json(&format!("{path}?at=2026-11-16T10:00:00&following=true")).await.ok().json();
                f["timezone"] = json!(null);
                match ed {
                    "title" => f["summary"] = json!(format!("{name} neu")),
                    "location" => f["location"] = json!("Raum 1"),
                    "rule" => f["rrule"] = json!("FREQ=WEEKLY;COUNT=10"),
                    "start" => (f["start"], f["end"]) = (json!("2026-11-16T09:00:00"), json!("2026-11-16T10:00:00")),
                    _ => {}
                }
                let r = c.json(Method::PUT, &path, f).await;
                if r.status != StatusCode::OK {
                    bad.push(format!("{who} override={ov} edit={ed}: {} {}", r.status, r.body));
                    continue;
                }
                // every stored object of the calendar has one UID; the renamed occurrence keeps its title
                for (oid, o) in rustical_store::CalendarReadStore::get_objects(app.state.raw().calendars, owner, &store_cal).await.unwrap() {
                    let uids: std::collections::BTreeSet<&str> = o.get_ics().lines().filter_map(|l| l.trim_end().strip_prefix("UID:")).collect();
                    assert!(uids.len() <= 1, "{who} {ov}/{ed}: {oid} has the UIDs {uids:?}");
                }
                if ov == "title" {
                    let v = c.get_json("/api/events?start=2026-11-23&end=2026-11-24").await.ok().json();
                    assert!(v.as_array().unwrap().iter().any(|i| i["summary"] == json!(format!("{name} Sonder"))), "{who} {ov}/{ed}: {v}");
                }
            }
        }
    }
    assert!(bad.is_empty(), "failed saves:\n{}", bad.join("\n"));
}

/// A contact delete with the version the editor showed checks it in the store's delete transaction, as calendars do:
/// a change landing between PractiCal's own check and the delete is not deleted (409 with the contact's text). Own
/// address book and a group's write share (`testkit::SyncGate` holds the delete there).
#[tokio::test]
async fn a_contact_changed_after_the_version_check_is_not_deleted() {
    let w = super::seed::seed_shared().await;
    let app = &w.s.app;
    let gate = crate::testkit::SyncGate::on(&app.state.db).await;
    let vcf = |fn_: &str| format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:rennt\r\nFN:{fn_}\r\nN:;{fn_};;;\r\nEND:VCARD\r\n");
    for (who, owner, ab, path_p, path_ab) in [("alice", "alice", w.s.freunde.clone(), "alice", w.s.freunde.clone()), ("erin", "bob", w.team_ab.clone(), "group.team", w.team_ab_copy.clone())] {
        app.put_vcf(owner, &ab, "rennt", &vcf("Vorher")).await;
        let user = app.principal(who).await;
        let etag = crate::domain::contacts::stored_card(&app.state, &crate::domain::collections::ensure_addressbook(&app.state, &user, path_p, &path_ab, crate::state::Need::Read).await.unwrap(), "rennt").await.unwrap().1;
        let del = crate::domain::collections::delete_object(&app.state, &user, crate::domain::history_text::Store::Ab, path_p, &path_ab, "rennt", Some(&etag));
        // held after its own check's read, before the delete's transaction begins
        let r = gate.write_between(|s| s.contains("FROM addressobjects"), |s| s.starts_with("BEGIN"), del, app.put_vcf(owner, &ab, "rennt", &vcf("Nachher"))).await;
        assert!(matches!(&r, Err(crate::error::AppError::Conflict(m)) if m.key == "err-changed-contact"), "{who}: {r:?}");
        let mut c = app.login(who).await;
        assert!(c.get_json(&format!("/api/contacts/{path_p}/{path_ab}/rennt")).await.ok().body.contains("Nachher"), "{who}: the newer version stays");
    }
}

/// A weekly series (5 Oct 09:00–10:00 "Kurs", ×5) whose occurrences from `day` Oct on a THISANDFUTURE override
/// changes: 11:00–12:30 "Kurs neu" (RFC 5545 §3.8.4.4).
fn this_and_future_series(uid: &str, day: u32) -> String {
    crate::testkit::ics(&format!("BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20260901T000000Z\nSUMMARY:Kurs\nDTSTART;TZID=Europe/Berlin:20261005T090000\nDTEND;TZID=Europe/Berlin:20261005T100000\nRRULE:FREQ=WEEKLY;COUNT=5\nEND:VEVENT\nBEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20260901T000000Z\nSUMMARY:Kurs neu\nRECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:202610{day}T090000\nDTSTART;TZID=Europe/Berlin:202610{day}T110000\nDTEND;TZID=Europe/Berlin:202610{day}T123000\nEND:VEVENT"))
}

/// Start, end and title of every "Kurs…" occurrence the views show in October/early November 2026, any object.
async fn kurs(c: &mut crate::testkit::Client) -> Vec<String> {
    let w = c.get_json("/api/events?start=2026-10-01&end=2026-11-10").await.ok().json();
    w.as_array().unwrap().iter().filter(|i| i["summary"].as_str().unwrap().starts_with("Kurs")).map(|i| format!("{} {} {}", i["start"].as_str().unwrap(), &i["end"].as_str().unwrap()[11..16], i["summary"].as_str().unwrap())).collect()
}

/// Fails on the code before: a series save rebuilt a THISANDFUTURE override's RECURRENCE-ID without its RANGE (and
/// compared it with one without), so any save of the series turned it into a one-off — the occurrences after it went
/// back to the series' time and title (also for CalDAV clients). Now RANGE stays: unchanged it is kept as stored, and
/// a change it follows (the location) is written with RANGE.
#[tokio::test]
async fn a_series_save_keeps_a_this_and_future_override() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.privat, "tf", &this_and_future_series("tf", 12)).await;
    let path = format!("/api/events/alice/{}/tf", s.privat);
    assert_eq!(kurs(&mut c).await, ["2026-10-05T09:00:00 10:00 Kurs", "2026-10-12T11:00:00 12:30 Kurs neu", "2026-10-19T11:00:00 12:30 Kurs neu", "2026-10-26T11:00:00 12:30 Kurs neu", "2026-11-02T11:00:00 12:30 Kurs neu"]);
    let ov = |t: &str| t[t.find("RECURRENCE-ID").unwrap()..].split("END:VEVENT").next().unwrap().to_string();
    let stored0 = stored(&s.app, "alice", &s.privat, "tf").await;
    // a title the override does not share: kept as stored
    let mut d = c.get_json(&path).await.ok().json();
    d["summary"] = json!("Kurs alt");
    c.json(Method::PUT, &path, d).await.ok();
    assert_eq!(ov(&stored(&s.app, "alice", &s.privat, "tf").await), ov(&stored0), "unchanged: as stored");
    // a location it shares: written anew, with RANGE
    let mut d = c.get_json(&path).await.ok().json();
    d["location"] = json!("Raum 2");
    c.json(Method::PUT, &path, d).await.ok();
    let after = stored(&s.app, "alice", &s.privat, "tf").await;
    assert!(after.contains("RECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:20261012T090000") && ov(&after).contains("LOCATION:Raum 2"), "{after}");
    assert_eq!(kurs(&mut c).await, ["2026-10-05T09:00:00 10:00 Kurs alt", "2026-10-12T11:00:00 12:30 Kurs neu", "2026-10-19T11:00:00 12:30 Kurs neu", "2026-10-26T11:00:00 12:30 Kurs neu", "2026-11-02T11:00:00 12:30 Kurs neu"]);
    // the series an hour later: the override's RECURRENCE-ID moves along with RANGE, its own time stays
    let mut d = c.get_json(&path).await.ok().json();
    (d["start"], d["end"]) = (json!("2026-10-05T10:00:00"), json!("2026-10-05T11:00:00"));
    c.json(Method::PUT, &path, d).await.ok();
    assert!(stored(&s.app, "alice", &s.privat, "tf").await.contains("RECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:20261012T100000"));
    assert_eq!(kurs(&mut c).await, ["2026-10-05T10:00:00 11:00 Kurs alt", "2026-10-12T11:00:00 12:30 Kurs neu", "2026-10-19T11:00:00 12:30 Kurs neu", "2026-10-26T11:00:00 12:30 Kurs neu", "2026-11-02T11:00:00 12:30 Kurs neu"]);
}

/// Fails on the code before: "this and all following" read from an occurrence a THISANDFUTURE override makes showed
/// the master's values (09:00 "Kurs"), so saving it unchanged rewrote the occurrences from there as the master; and a
/// split before such an override handed it to the new series without its RANGE. Now the editor reads what the views
/// show there (the override's title, shift and length; at the override's own occurrence that one), and the override
/// keeps its RANGE in the new series (`truncate_ics` → `merge_overrides`).
#[tokio::test]
async fn a_split_follows_a_this_and_future_override() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.privat, "tf", &this_and_future_series("tf", 12)).await;
    let path = format!("/api/events/alice/{}/tf", s.privat);
    let before = kurs(&mut c).await;
    // from 26 Oct (made by the override): its values in the editor; saved unchanged, nothing moves
    let f = c.get_json(&format!("{path}?at=2026-10-26T11:00:00&following=true")).await.ok().json();
    assert_eq!((f["summary"].as_str(), f["start"].as_str(), f["end"].as_str(), f["rrule"].as_str(), f["following"].as_str()), (Some("Kurs neu"), Some("2026-10-26T11:00:00"), Some("2026-10-26T12:30:00"), Some("FREQ=WEEKLY;COUNT=2"), Some("2026-10-26T09:00:00")));
    let r = c.json(Method::PUT, &path, f).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(kurs(&mut c).await, before);
    // from 19 Oct with another title: those from there change, the earlier ones stay
    let mut f = c.get_json(&format!("{path}?at=2026-10-19T11:00:00&following=true")).await.ok().json();
    assert_eq!((f["summary"].as_str(), f["start"].as_str()), (Some("Kurs neu"), Some("2026-10-19T11:00:00")));
    f["summary"] = json!("Kurs B");
    c.json(Method::PUT, &path, f).await.ok();
    assert_eq!(kurs(&mut c).await, ["2026-10-05T09:00:00 10:00 Kurs", "2026-10-12T11:00:00 12:30 Kurs neu", "2026-10-19T11:00:00 12:30 Kurs B", "2026-10-26T11:00:00 12:30 Kurs neu", "2026-11-02T11:00:00 12:30 Kurs neu"], "26 Oct on: the part split off before");
    // the override's own occurrence: its values
    let f = c.get_json(&format!("{path}?at=2026-10-12T11:00:00&following=true")).await.ok().json();
    assert_eq!((f["summary"].as_str(), f["start"].as_str(), f["end"].as_str()), (Some("Kurs neu"), Some("2026-10-12T11:00:00"), Some("2026-10-12T12:30:00")));
    // a split before the override (12 Oct of a series whose override is on 19 Oct): it moves into the new series with
    // RANGE and keeps making the later occurrences
    s.app.put_ics("alice", &s.arbeit, "tf2", &this_and_future_series("tf2", 19)).await;
    let p2 = format!("/api/events/alice/{}/tf2", s.arbeit);
    let mut f = c.get_json(&format!("{p2}?at=2026-10-12T09:00:00&following=true")).await.ok().json();
    assert_eq!((f["summary"].as_str(), f["start"].as_str()), (Some("Kurs"), Some("2026-10-12T09:00:00")), "the master makes 12 Oct");
    f["summary"] = json!("Kurs C");
    let r = c.json(Method::PUT, &p2, f).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let w = c.get_json("/api/events?start=2026-10-01&end=2026-11-10").await.ok().json();
    let arbeit: Vec<String> = w.as_array().unwrap().iter().filter(|i| i["cal_id"] == s.arbeit.as_str() && i["summary"].as_str().unwrap().starts_with("Kurs")).map(|i| format!("{} {}", i["start"].as_str().unwrap(), i["summary"].as_str().unwrap())).collect();
    assert_eq!(arbeit, ["2026-10-05T09:00:00 Kurs", "2026-10-12T09:00:00 Kurs C", "2026-10-19T11:00:00 Kurs neu", "2026-10-26T11:00:00 Kurs neu", "2026-11-02T11:00:00 Kurs neu"]);
}

/// Start and title of every occurrence the views show in calendar `cal` from October to early December 2026, any object.
async fn in_cal(c: &mut crate::testkit::Client, cal: &str) -> Vec<String> {
    let w = c.get_json("/api/events?start=2026-10-01&end=2026-12-10").await.ok().json();
    w.as_array().unwrap().iter().filter(|i| i["cal_id"] == cal).map(|i| format!("{} {}", i["start"].as_str().unwrap(), i["summary"].as_str().unwrap())).collect()
}

/// Fails on the code before: "this and all following" read from an occurrence a THISANDFUTURE override makes (09:00
/// moved to 11:00) gave the series' exceptions and extra dates at their rule dates (09:00) beside the override's start
/// (11:00). The new series starts at 11:00, so its EXDATEs named no occurrence (the excluded dates came back) and its
/// RDATE moved two hours earlier. Now they are given where the views show them (`following_detail`): saved unchanged
/// nothing moves; moved an hour later as the editor moves them (by as much as the form's start, strip.js `rrDates`)
/// they follow. Covers a multi-value EXDATE line, an EXDATE in UTC beside a zoned DTSTART, a series kept in UTC split
/// before the DST change and excluded after it, and a whole-day series whose override moved its dates a day later
/// (EXDATE;VALUE=DATE).
#[tokio::test]
async fn a_split_after_a_this_and_future_override_keeps_its_exceptions() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let zoned = |uid: &str| crate::testkit::ics(&format!("BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20260901T000000Z\nSUMMARY:Kurs\nDTSTART;TZID=Europe/Berlin:20261005T090000\nDTEND;TZID=Europe/Berlin:20261005T100000\nRRULE:FREQ=WEEKLY;COUNT=7\nEXDATE;TZID=Europe/Berlin:20261026T090000,20261109T090000\nEXDATE:20261102T080000Z\nRDATE;TZID=Europe/Berlin:20261028T090000\nEND:VEVENT\nBEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20260901T000000Z\nSUMMARY:Kurs neu\nRECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:20261012T090000\nDTSTART;TZID=Europe/Berlin:20261012T110000\nDTEND;TZID=Europe/Berlin:20261012T123000\nEND:VEVENT"));
    let shown = ["2026-10-05T09:00:00 Kurs", "2026-10-12T11:00:00 Kurs neu", "2026-10-19T11:00:00 Kurs neu", "2026-10-28T11:00:00 Kurs neu", "2026-11-16T11:00:00 Kurs neu"];
    // saved back unchanged but for the title: nothing moves, nothing comes back
    let cal = s.app.calendar("alice", "TF-A", "#000000", &["VEVENT"]).await;
    s.app.put_ics("alice", &cal, "tfa", &zoned("tfa")).await;
    assert_eq!(in_cal(&mut c, &cal).await, shown);
    let path = format!("/api/events/alice/{cal}/tfa");
    let mut f = c.get_json(&format!("{path}?at=2026-10-19T11:00:00&following=true")).await.ok().json();
    assert_eq!((f["start"].as_str(), f["following"].as_str()), (Some("2026-10-19T11:00:00"), Some("2026-10-19T09:00:00")));
    assert_eq!((&f["exdates"], &f["rdates"]), (&json!(["2026-10-26T11:00:00", "2026-11-09T11:00:00", "2026-11-02T11:00:00"]), &json!(["2026-10-28T11:00:00"])));
    f["summary"] = json!("Kurs B");
    let r = c.json(Method::PUT, &path, f).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(in_cal(&mut c, &cal).await, ["2026-10-05T09:00:00 Kurs", "2026-10-12T11:00:00 Kurs neu", "2026-10-19T11:00:00 Kurs B", "2026-10-28T11:00:00 Kurs B", "2026-11-16T11:00:00 Kurs B"]);
    // an hour later, the lists moved by as much as the start (what the editor sends)
    let cal = s.app.calendar("alice", "TF-B", "#000000", &["VEVENT"]).await;
    s.app.put_ics("alice", &cal, "tfb", &zoned("tfb")).await;
    let path = format!("/api/events/alice/{cal}/tfb");
    let mut f = c.get_json(&format!("{path}?at=2026-10-19T11:00:00&following=true")).await.ok().json();
    let later = |v: &serde_json::Value| json!(v.as_array().unwrap().iter().map(|x| (chrono::NaiveDateTime::parse_from_str(x.as_str().unwrap(), "%Y-%m-%dT%H:%M:%S").unwrap() + chrono::Duration::hours(1)).format("%Y-%m-%dT%H:%M:%S").to_string()).collect::<Vec<_>>());
    (f["start"], f["end"], f["exdates"], f["rdates"]) = (json!("2026-10-19T12:00:00"), json!("2026-10-19T13:30:00"), later(&f["exdates"]), later(&f["rdates"]));
    let r = c.json(Method::PUT, &path, f).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(in_cal(&mut c, &cal).await, ["2026-10-05T09:00:00 Kurs", "2026-10-12T11:00:00 Kurs neu", "2026-10-19T12:00:00 Kurs neu", "2026-10-28T12:00:00 Kurs neu", "2026-11-16T12:00:00 Kurs neu"]);
    // kept in UTC (09:00 CEST = 07:00Z), the override 2 h later; split at its own occurrence before the DST change,
    // 2 November (CET) excluded: the new series runs at 09:00Z = 10:00 CET. A guard only: the code before passed it too
    // (`snap_exdates` puts a UTC series' exception on its day's occurrence); the zoned steps above are the proof
    let cal = s.app.calendar("alice", "TF-U", "#000000", &["VEVENT"]).await;
    s.app.put_ics("alice", &cal, "tfu", &crate::testkit::ics("BEGIN:VEVENT\nUID:tfu\nDTSTAMP:20260901T000000Z\nSUMMARY:Kurs\nDTSTART:20261012T070000Z\nDTEND:20261012T080000Z\nRRULE:FREQ=WEEKLY;COUNT=5\nEXDATE:20261102T070000Z\nEND:VEVENT\nBEGIN:VEVENT\nUID:tfu\nDTSTAMP:20260901T000000Z\nSUMMARY:Kurs neu\nRECURRENCE-ID;RANGE=THISANDFUTURE:20261019T070000Z\nDTSTART:20261019T090000Z\nDTEND:20261019T100000Z\nEND:VEVENT")).await;
    let utc_shown = ["2026-10-12T09:00:00 Kurs", "2026-10-19T11:00:00 Kurs neu", "2026-10-26T10:00:00 Kurs neu", "2026-11-09T10:00:00 Kurs neu"];
    assert_eq!(in_cal(&mut c, &cal).await, utc_shown);
    let path = format!("/api/events/alice/{cal}/tfu");
    let f = c.get_json(&format!("{path}?at=2026-10-19T11:00:00&following=true")).await.ok().json();
    assert_eq!(f["exdates"], json!(["2026-11-02T10:00:00"]));
    let r = c.json(Method::PUT, &path, f).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(in_cal(&mut c, &cal).await, utc_shown);
    // whole days, the override a day later (Mondays → Tuesdays), 26 October (→ 27th) excluded
    let cal = s.app.calendar("alice", "TF-D", "#000000", &["VEVENT"]).await;
    s.app.put_ics("alice", &cal, "tfd", &crate::testkit::ics("BEGIN:VEVENT\nUID:tfd\nDTSTAMP:20260901T000000Z\nSUMMARY:Kurs\nDTSTART;VALUE=DATE:20261005\nDTEND;VALUE=DATE:20261006\nRRULE:FREQ=WEEKLY;COUNT=5\nEXDATE;VALUE=DATE:20261026\nEND:VEVENT\nBEGIN:VEVENT\nUID:tfd\nDTSTAMP:20260901T000000Z\nSUMMARY:Kurs neu\nRECURRENCE-ID;RANGE=THISANDFUTURE;VALUE=DATE:20261012\nDTSTART;VALUE=DATE:20261013\nDTEND;VALUE=DATE:20261014\nEND:VEVENT")).await;
    let days = in_cal(&mut c, &cal).await;
    assert_eq!(days.iter().map(|x| &x[..10]).collect::<Vec<_>>(), ["2026-10-05", "2026-10-13", "2026-10-20", "2026-11-03"]);
    let path = format!("/api/events/alice/{cal}/tfd");
    let at = days[2].split(' ').next().unwrap().to_string();
    let f = c.get_json(&format!("{path}?at={at}&following=true")).await.ok().json();
    assert_eq!((f["start"].as_str().map(|x| &x[..10]), &f["exdates"]), (Some("2026-10-20"), &json!(["2026-10-27"])));
    let r = c.json(Method::PUT, &path, f).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(in_cal(&mut c, &cal).await, days);
}

/// Start and title of every occurrence the views show in calendar `cal` from `from` to `to` (dates), any object.
async fn shown(c: &mut crate::testkit::Client, cal: &str, (from, to): (&str, &str)) -> Vec<String> {
    let w = c.get_json(&format!("/api/events?start={from}&end={to}")).await.ok().json();
    w.as_array().unwrap().iter().filter(|i| i["cal_id"] == cal).map(|i| format!("{} {}", i["start"].as_str().unwrap(), i["summary"].as_str().unwrap())).collect()
}

/// "This and all following" saved unchanged shows what the views showed before, from any occurrence a THISANDFUTURE
/// override makes: the new series takes the override's start, so its rule, exceptions, extra dates and UNTIL move with
/// it (`following_detail`). Fails on the code before for the day moves (a rule kept on Mondays beside a start moved to
/// Tuesday: `BYDAY`, `BYMONTHDAY`, a day back) and an UNTIL that named the last rule date (that date fell out); the
/// exceptions of a same-zone or floating series came back (`a_split_after_a_this_and_future_override_keeps_its_exceptions`).
/// A DST gap: the views put an override's 02:30 on the spring day at 03:30 CEST (the offset before the gap), and so does
/// the moved exception.
#[tokio::test]
async fn a_split_saved_unchanged_shows_what_it_showed() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let ev = |uid: &str, master: &str, overs: &[(&str, &str, &str)]| {
        let mut t = format!("BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20260901T000000Z\nSUMMARY:Kurs\n{master}\nEND:VEVENT");
        for (rid, start, end) in overs {
            t += &format!("\nBEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20260901T000000Z\nSUMMARY:Kurs neu\nRECURRENCE-ID;RANGE=THISANDFUTURE{rid}\nDTSTART{start}\nDTEND{end}\nEND:VEVENT");
        }
        crate::testkit::ics(&t)
    };
    const B: &str = ";TZID=Europe/Berlin:";
    let autumn = ("2026-10-01", "2026-12-10");
    // (name, object, window, index of the occurrence the split starts at among those shown)
    let cases: Vec<(&str, String, (&str, &str), usize)> = vec![
        ("same zone", ev("s1", &format!("DTSTART{B}20261005T090000\nDTEND{B}20261005T100000\nRRULE:FREQ=WEEKLY;COUNT=6\nEXDATE{B}20261026T090000"), &[(&format!("{B}20261012T090000"), &format!("{B}20261012T110000"), &format!("{B}20261012T120000"))]), autumn, 2),
        ("utc", ev("s2", "DTSTART:20261012T070000Z\nDTEND:20261012T080000Z\nRRULE:FREQ=WEEKLY;COUNT=5\nEXDATE:20261102T070000Z", &[(":20261019T070000Z", ":20261019T090000Z", ":20261019T100000Z")]), autumn, 1),
        ("floating", ev("s3", "DTSTART:20261005T090000\nDTEND:20261005T100000\nRRULE:FREQ=WEEKLY;COUNT=6\nEXDATE:20261026T090000", &[(":20261012T090000", ":20261012T110000", ":20261012T120000")]), autumn, 2),
        ("new york", ev("s4", "DTSTART;TZID=America/New_York:20261005T200000\nDTEND;TZID=America/New_York:20261005T210000\nRRULE:FREQ=WEEKLY;BYDAY=MO;COUNT=6\nEXDATE;TZID=America/New_York:20261026T200000", &[(";TZID=America/New_York:20261012T200000", ";TZID=America/New_York:20261012T220000", ";TZID=America/New_York:20261012T230000")]), autumn, 2),
        ("whole days", ev("s5", "DTSTART;VALUE=DATE:20261005\nDTEND;VALUE=DATE:20261006\nRRULE:FREQ=WEEKLY;COUNT=5\nEXDATE;VALUE=DATE:20261026", &[(";VALUE=DATE:20261012", ";VALUE=DATE:20261013", ";VALUE=DATE:20261014")]), autumn, 2),
        ("byday a day later", ev("s6", &format!("DTSTART{B}20261005T090000\nDTEND{B}20261005T100000\nRRULE:FREQ=WEEKLY;BYDAY=MO;COUNT=6\nEXDATE{B}20261026T090000"), &[(&format!("{B}20261012T090000"), &format!("{B}20261013T090000"), &format!("{B}20261013T100000"))]), autumn, 2),
        ("byday a day back", ev("s7", &format!("DTSTART{B}20261006T090000\nDTEND{B}20261006T100000\nRRULE:FREQ=WEEKLY;BYDAY=TU;COUNT=6\nEXDATE{B}20261027T090000"), &[(&format!("{B}20261013T090000"), &format!("{B}20261012T090000"), &format!("{B}20261012T100000"))]), autumn, 2),
        ("bymonthday", ev("s8", &format!("DTSTART{B}20261005T090000\nDTEND{B}20261005T100000\nRRULE:FREQ=MONTHLY;BYMONTHDAY=5;COUNT=6\nEXDATE{B}20270205T090000"), &[(&format!("{B}20261105T090000"), &format!("{B}20261107T090000"), &format!("{B}20261107T100000"))]), ("2026-10-01", "2027-04-10"), 2),
        ("until", ev("s9", &format!("DTSTART{B}20261005T090000\nDTEND{B}20261005T100000\nRRULE:FREQ=WEEKLY;UNTIL=20261109T080000Z\nEXDATE{B}20261026T090000"), &[(&format!("{B}20261012T090000"), &format!("{B}20261012T110000"), &format!("{B}20261012T120000"))]), autumn, 2),
        ("two overrides, after the second", ev("s10", &format!("DTSTART{B}20261005T090000\nDTEND{B}20261005T100000\nRRULE:FREQ=WEEKLY;COUNT=8\nEXDATE{B}20261019T090000,20261109T090000"), &[(&format!("{B}20261012T090000"), &format!("{B}20261012T110000"), &format!("{B}20261012T120000")), (&format!("{B}20261026T090000"), &format!("{B}20261026T100000"), &format!("{B}20261026T110000"))]), autumn, 3),
        ("two overrides, at the first", ev("s11", &format!("DTSTART{B}20261005T090000\nDTEND{B}20261005T100000\nRRULE:FREQ=WEEKLY;COUNT=8\nEXDATE{B}20261019T090000,20261109T090000"), &[(&format!("{B}20261012T090000"), &format!("{B}20261012T110000"), &format!("{B}20261012T120000")), (&format!("{B}20261026T090000"), &format!("{B}20261026T100000"), &format!("{B}20261026T110000"))]), autumn, 1),
        ("dst gap", ev("s12", &format!("DTSTART{B}20270307T013000\nDTEND{B}20270307T020000\nRRULE:FREQ=WEEKLY;COUNT=6\nEXDATE{B}20270404T013000"), &[(&format!("{B}20270314T013000"), &format!("{B}20270314T023000"), &format!("{B}20270314T030000"))]), ("2027-03-01", "2027-04-20"), 2),
        ("byhour", ev("s14", &format!("DTSTART{B}20261005T090000\nDTEND{B}20261005T100000\nRRULE:FREQ=DAILY;BYHOUR=9,15;COUNT=14\nEXDATE{B}20261009T150000"), &[(&format!("{B}20261006T090000"), &format!("{B}20261006T110000"), &format!("{B}20261006T120000"))]), ("2026-10-01", "2026-10-20"), 4),
        ("byminute", ev("s15", &format!("DTSTART{B}20261005T090000\nDTEND{B}20261005T091000\nRRULE:FREQ=DAILY;BYHOUR=9;BYMINUTE=0,20;COUNT=10\nEXDATE{B}20261008T092000"), &[(&format!("{B}20261006T090000"), &format!("{B}20261006T093000"), &format!("{B}20261006T094000"))]), ("2026-10-01", "2026-10-20"), 4),
        ("bysecond", ev("s16", &format!("DTSTART{B}20261005T090000\nDTEND{B}20261005T090010\nRRULE:FREQ=DAILY;BYHOUR=9;BYMINUTE=0;BYSECOND=0,30;COUNT=10\nEXDATE{B}20261008T090030"), &[(&format!("{B}20261006T090000"), &format!("{B}20261006T090010"), &format!("{B}20261006T090020"))]), ("2026-10-01", "2026-10-20"), 4),
        ("dst gap excluded", ev("s13", &format!("DTSTART{B}20270307T013000\nDTEND{B}20270307T020000\nRRULE:FREQ=WEEKLY;COUNT=6\nEXDATE{B}20270328T013000"), &[(&format!("{B}20270314T013000"), &format!("{B}20270314T023000"), &format!("{B}20270314T030000"))]), ("2027-03-01", "2027-04-20"), 2),
    ];
    let mut wrong = vec![];
    for (n, (name, ics, window, at)) in cases.into_iter().enumerate() {
        let (cal, uid) = (s.app.calendar("alice", &format!("SP{n}"), "#000000", &["VEVENT"]).await, format!("sp{n}"));
        s.app.put_ics("alice", &cal, &uid, &ics).await;
        let before = shown(&mut c, &cal, window).await;
        let at = before[at].split(' ').next().unwrap().to_string();
        let path = format!("/api/events/alice/{cal}/{uid}");
        let f = c.get_json(&format!("{path}?at={at}&following=true")).await.ok().json();
        let r = c.json(Method::PUT, &path, f.clone()).await;
        assert_eq!(r.status, StatusCode::OK, "{name}: {}", r.body);
        let after = shown(&mut c, &cal, window).await;
        if after != before {
            wrong.push(format!("{name}: split at {at}\n  before {before:?}\n  after  {after:?}\n  read   rrule {} exdates {} rdates {}", f["rrule"], f["exdates"], f["rdates"]));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // hours a move cannot carry (23:00 two hours later leaves its day): rule and exceptions as stored, as before the
    // template's shift moved anything; the excluded 23:00 of 9 October stays excluded
    let cal = s.app.calendar("alice", "SP-R", "#000000", &["VEVENT"]).await;
    s.app.put_ics("alice", &cal, "spr", &ev("spr", &format!("DTSTART{B}20261005T090000\nDTEND{B}20261005T100000\nRRULE:FREQ=DAILY;BYHOUR=9,23;COUNT=14\nEXDATE{B}20261009T230000"), &[(&format!("{B}20261006T090000"), &format!("{B}20261006T110000"), &format!("{B}20261006T120000"))])).await;
    let path = format!("/api/events/alice/{cal}/spr");
    let f = c.get_json(&format!("{path}?at=2026-10-07T11:00:00&following=true")).await.ok().json();
    assert_eq!((&f["rrule"], &f["exdates"]), (&json!("FREQ=DAILY;COUNT=10;BYHOUR=9,23"), &json!(["2026-10-09T23:00:00"])));
    let r = c.json(Method::PUT, &path, f).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(!shown(&mut c, &cal, ("2026-10-09", "2026-10-10")).await.iter().any(|x| x.starts_with("2026-10-09T23:00")));
}

/// Fails on the code before: "only this one" changed or deleted at a THISANDFUTURE override's own occurrence replaced
/// it by a one-off (or removed it), so the occurrences after it went back to the series' time and title. Now what it
/// gives them moves, with RANGE, to the next occurrence without an override of its own (a one-off in between stays).
#[tokio::test]
async fn this_one_alone_of_a_this_and_future_override_keeps_its_followers() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    // (calendar, object, extra override, what "only this one" does) → the occurrences shown afterwards
    let extra = "\nBEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20260901T000000Z\nSUMMARY:Kurs extra\nRECURRENCE-ID;TZID=Europe/Berlin:20261019T090000\nDTSTART;TZID=Europe/Berlin:20261019T150000\nDTEND;TZID=Europe/Berlin:20261019T160000\nEND:VEVENT";
    let series = |uid: &str, one_off: bool| {
        let t = this_and_future_series(uid, 12);
        if one_off { t.replace("END:VEVENT\r\nEND:VCALENDAR", &format!("END:VEVENT{}\r\nEND:VCALENDAR", extra.replace("{uid}", uid).replace("\n", "\r\n"))) } else { t }
    };
    let cases = [
        ("change", false, vec!["2026-10-05T09:00:00 Kurs", "2026-10-12T11:00:00 Kurs heute", "2026-10-19T11:00:00 Kurs neu", "2026-10-26T11:00:00 Kurs neu", "2026-11-02T11:00:00 Kurs neu"], "20261019T090000"),
        ("delete", false, vec!["2026-10-05T09:00:00 Kurs", "2026-10-19T11:00:00 Kurs neu", "2026-10-26T11:00:00 Kurs neu", "2026-11-02T11:00:00 Kurs neu"], "20261019T090000"),
        ("delete", true, vec!["2026-10-05T09:00:00 Kurs", "2026-10-19T15:00:00 Kurs extra", "2026-10-26T11:00:00 Kurs neu", "2026-11-02T11:00:00 Kurs neu"], "20261026T090000"),
    ];
    for (n, (how, one_off, want, at)) in cases.into_iter().enumerate() {
        let (cal, uid) = (s.app.calendar("alice", &format!("TF{n}"), "#000000", &["VEVENT"]).await, format!("tf{n}"));
        s.app.put_ics("alice", &cal, &uid, &series(&uid, one_off)).await;
        let path = format!("/api/events/alice/{cal}/{uid}");
        let r = if how == "change" {
            let mut d = c.get_json(&format!("{path}?at=2026-10-12T11:00:00")).await.ok().json();
            d["summary"] = json!("Kurs heute");
            c.json(Method::PUT, &path, d).await
        } else {
            let etag = c.get_json(&path).await.ok().json()["etag"].as_str().unwrap().replace('"', "%22");
            c.delete(&format!("{path}?at=2026-10-12T11:00:00&etag={etag}")).await
        };
        assert_eq!(r.status, StatusCode::OK, "{n}: {}", r.body);
        let w = c.get_json("/api/events?start=2026-10-01&end=2026-11-10").await.ok().json();
        let got: Vec<String> = w.as_array().unwrap().iter().filter(|i| i["object_id"] == uid.as_str()).map(|i| format!("{} {}", i["start"].as_str().unwrap(), i["summary"].as_str().unwrap())).collect();
        assert_eq!(got, want, "{n} {how}");
        let st = stored(&s.app, "alice", &cal, &uid).await;
        assert!(st.contains(&format!("RECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:{at}")) && st.matches("RANGE=").count() == 1, "{n}: {st}");
    }
}
