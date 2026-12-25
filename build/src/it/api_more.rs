//! Tasks, contacts, search, search history, push, geocoder, live updates, holiday regions.

use super::seed::seed;
use crate::testkit::TestApp;
use axum::http::{Method, StatusCode};
use serde_json::json;

#[tokio::test]
async fn task_create_tick_update_delete() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let input = json!({ "principal": "alice", "cal_id": s.aufgaben, "summary": "Reifen wechseln", "due": "2026-10-30", "priority": 3, "categories": ["Auto"], "percent": 40 });
    let id = c.json(Method::POST, "/api/tasks", input.clone()).await.ok().json()["id"].as_str().unwrap().to_string();
    let path = format!("/api/tasks/alice/{}/{id}", s.aufgaben);
    let d = c.get_json(&path).await.ok().json();
    assert_eq!((d["summary"].as_str(), d["due"].as_str(), d["due_all_day"].as_bool()), (Some("Reifen wechseln"), Some("2026-10-30T00:00:00"), Some(true)));
    // percent above 0 with no status: in process
    assert_eq!((d["status"].as_str(), d["percent"].as_i64()), (Some("IN-PROCESS"), Some(40)));
    assert_eq!(d["priority"], 3);
    assert_eq!(d["has_rrule"], false);
    // the tick box: completed, then open again
    c.json(Method::PUT, &path, json!({ "principal": "alice", "cal_id": s.aufgaben, "summary": "", "completed": true })).await.ok();
    let done = c.get_json(&path).await.json();
    assert_eq!((done["status"].as_str(), done["percent"].as_i64()), (Some("COMPLETED"), Some(100)));
    assert!(done["completed_at"].is_string());
    assert_eq!(done["summary"], "Reifen wechseln", "a tick keeps everything else");
    c.json(Method::PUT, &path, json!({ "principal": "alice", "cal_id": s.aufgaben, "summary": "", "completed": false })).await.ok();
    let open = c.get_json(&path).await.json();
    assert_eq!(open["completed_at"], json!(null));
    assert_ne!(open["status"], "COMPLETED");
    // a full save; a stale ETag conflicts; another calendar is refused
    let mut upd = input.clone();
    upd["summary"] = json!("Winterreifen");
    upd["etag"] = open["etag"].clone();
    c.json(Method::PUT, &path, upd.clone()).await.ok();
    assert_eq!(c.json(Method::PUT, &path, upd.clone()).await.status, StatusCode::CONFLICT);
    upd["cal_id"] = json!(s.arbeit);
    upd["etag"] = c.get_json(&path).await.json()["etag"].clone();
    let r = c.json(Method::PUT, &path, upd).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "Eine Aufgabe kann den Kalender nicht wechseln."));
    c.delete(&path).await.ok();
    assert_eq!(c.get_json(&path).await.status, StatusCode::NOT_FOUND);
}

async fn stored(app: &TestApp, owner: &str, cal: &str, id: &str) -> String {
    use rustical_store::CalendarReadStore;
    app.state.raw().calendars.get_object(owner, cal, id, false).await.unwrap().get_ics().replace("\r\n ", "")
}

/// A task keeps the zone form its DTSTART/DUE are stored in (`events::TimeForm`), as an event does: a tick and a save
/// from a Berlin page leave a New York, UTC or floating task's times (and with them the weekdays its RRULE names) as
/// stored, and every TZID keeps its VTIMEZONE — a foreign zone used to lose it (400) and a UTC task to move to Berlin.
#[tokio::test]
async fn a_task_save_keeps_its_stored_zone() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let alarm = "BEGIN:VALARM\nACTION:DISPLAY\nTRIGGER:-PT1H\nDESCRIPTION:x\nEND:VALARM";
    let cases = [
        ("ny", format!("DTSTART;TZID=America/New_York:20261012T200000\nDUE;TZID=America/New_York:20261012T210000\nRRULE:FREQ=WEEKLY;BYDAY=MO;COUNT=4\nEXDATE;TZID=America/New_York:20261019T200000\n{alarm}"), vec!["DTSTART;TZID=America/New_York:20261012T200000\r\n", "DUE;TZID=America/New_York:20261012T210000\r\n", "EXDATE;TZID=America/New_York:20261019T200000\r\n", "TZID:America/New_York\r\n"]),
        ("nydue", format!("DUE;TZID=America/New_York:20261015T170000\n{alarm}"), vec!["DUE;TZID=America/New_York:20261015T170000\r\n", "TZID:America/New_York\r\n"]),
        ("utc", "DTSTART:20261012T230000Z\nDUE:20261012T233000Z\nRRULE:FREQ=WEEKLY;BYDAY=MO;COUNT=4".into(), vec!["DTSTART:20261012T230000Z\r\n", "DUE:20261012T233000Z\r\n"]),
        ("fl", "DUE:20261015T170000".into(), vec!["DUE:20261015T170000\r\n"]),
        ("be", "DUE;TZID=Europe/Berlin:20261015T170000".into(), vec!["DUE;TZID=Europe/Berlin:20261015T170000\r\n", "TZID:Europe/Berlin\r\n"]),
    ];
    for (id, body, kept) in &cases {
        s.app.put_ics("alice", &s.aufgaben, id, &crate::testkit::vtodo(id, id, body)).await;
        let path = format!("/api/tasks/alice/{}/{id}", s.aufgaben);
        let before = c.get_json(&path).await.ok().json();
        // the tick box, ticked and unticked; then the detail sent back as the editor saves it
        for done in [true, false] {
            c.json(Method::PUT, &path, json!({ "principal": "alice", "cal_id": s.aufgaben, "summary": "", "completed": done })).await.ok();
        }
        let mut b = c.get_json(&path).await.ok().json();
        b["summary"] = json!(format!("{id} 2"));
        c.json(Method::PUT, &path, b).await.ok();
        let after = c.get_json(&path).await.ok().json();
        assert_eq!((&after["start"], &after["due"]), (&before["start"], &before["due"]), "{id}: the shown times moved");
        let ics = stored(&s.app, "alice", &s.aufgaben, id).await;
        for k in kept {
            assert!(ics.contains(k), "{id}: {k:?} missing in\n{ics}");
        }
        assert!(!ics.contains("TZID=Europe/Berlin") || *id == "be", "{id}: rewritten into the writer's zone\n{ics}");
    }
    // a changed time is taken in the page's zone and written in the stored one: 03:00 in Berlin is 21:00 in New York
    let path = format!("/api/tasks/alice/{}/ny", s.aufgaben);
    let mut b = c.get_json(&path).await.ok().json();
    (b["start"], b["due"]) = (json!("2026-10-13T03:00:00"), json!("2026-10-13T04:00:00"));
    c.json(Method::PUT, &path, b).await.ok();
    let ics = stored(&s.app, "alice", &s.aufgaben, "ny").await;
    assert!(ics.contains("DTSTART;TZID=America/New_York:20261012T210000\r\n") && ics.contains("DUE;TZID=America/New_York:20261012T220000\r\n") && ics.contains("BYDAY=MO"), "{ics}");
    // an override in another zone than the master keeps its VTIMEZONE too
    let ovr = crate::testkit::ics("BEGIN:VTODO\nUID:ov\nDTSTAMP:20260901T000000Z\nSUMMARY:ov\nDTSTART;TZID=America/New_York:20261012T200000\nRRULE:FREQ=WEEKLY;COUNT=3\nEND:VTODO\nBEGIN:VTODO\nUID:ov\nDTSTAMP:20260901T000000Z\nRECURRENCE-ID;TZID=America/New_York:20261019T200000\nSUMMARY:ov moved\nDTSTART;TZID=America/Chicago:20261019T200000\nEND:VTODO");
    s.app.put_ics("alice", &s.aufgaben, "ov", &ovr).await;
    let path = format!("/api/tasks/alice/{}/ov", s.aufgaben);
    c.json(Method::PUT, &path, json!({ "principal": "alice", "cal_id": s.aufgaben, "summary": "", "completed": true })).await.ok();
    let ics = stored(&s.app, "alice", &s.aufgaben, "ov").await;
    assert!(ics.contains("TZID:America/Chicago\r\n") && ics.contains("TZID:America/New_York\r\n") && ics.contains("DTSTART;TZID=America/New_York:20261012T200000\r\n"), "{ics}");
    // a new task is written in the writer's zone
    let id = c.json(Method::POST, "/api/tasks", json!({ "principal": "alice", "cal_id": s.aufgaben, "summary": "neu", "due": "2026-10-20T09:00", "due_all_day": false })).await.ok().json()["id"].as_str().unwrap().to_string();
    let ics = stored(&s.app, "alice", &s.aufgaben, &id).await;
    assert!(ics.contains("DUE;TZID=Europe/Berlin:20261020T090000\r\n") && ics.contains("TZID:Europe/Berlin\r\n"), "{ics}");
}

/// A TZID parameter another client wrote in lower case (`;tzid=`, RFC 5545 §3.2) on a carried-over line keeps its
/// VTIMEZONE on a tick, an editor save and an event save (the unit test `vtimezones_for_reads_a_tzid_in_any_case`
/// covers text that reaches `vtimezones_for` in lower case).
#[tokio::test]
async fn a_lowercase_tzid_keeps_its_vtimezone() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let wrap = |body: &str| format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//test//test//EN\r\n{}\r\n{}\r\n{}\r\nEND:VCALENDAR\r\n", crate::domain::ical::vtimezone("Europe/Berlin").unwrap().trim_end(), crate::domain::ical::vtimezone("America/New_York").unwrap().trim_end(), body.replace('\n', "\r\n"));
    // a task: an EXDATE another client wrote with a lower-case parameter name (carried over verbatim)
    s.app.put_ics("alice", &s.aufgaben, "lc", &wrap("BEGIN:VTODO\nUID:lc\nDTSTAMP:20260901T000000Z\nSUMMARY:lc\nDUE;TZID=Europe/Berlin:20261012T170000\nRRULE:FREQ=WEEKLY;COUNT=4\nEXDATE;tzid=America/New_York:20261019T110000\nEND:VTODO")).await;
    // the store writes parameter names back in upper case (caldata's serialiser): the carried line arrives as `TZID=`
    assert!(stored(&s.app, "alice", &s.aufgaben, "lc").await.contains("EXDATE;TZID=America/New_York:20261019T110000"));
    let path = format!("/api/tasks/alice/{}/lc", s.aufgaben);
    c.json(Method::PUT, &path, json!({ "principal": "alice", "cal_id": s.aufgaben, "summary": "", "completed": true })).await.ok();
    let mut b = c.get_json(&path).await.ok().json();
    b["summary"] = json!("lc 2");
    c.json(Method::PUT, &path, b).await.ok();
    let ics = stored(&s.app, "alice", &s.aufgaben, "lc").await;
    assert!(ics.contains("TZID:America/New_York\r\n") && ics.to_ascii_uppercase().contains("EXDATE;TZID=AMERICA/NEW_YORK:20261019T110000"), "{ics}");
    // an event: an override in another zone, its TZID in lower case
    s.app.put_ics("alice", &s.privat, "lce", &wrap("BEGIN:VEVENT\nUID:lce\nDTSTAMP:20260901T000000Z\nSUMMARY:lce\nDTSTART;TZID=Europe/Berlin:20261012T170000\nDTEND;TZID=Europe/Berlin:20261012T180000\nRRULE:FREQ=WEEKLY;COUNT=4\nEND:VEVENT\nBEGIN:VEVENT\nUID:lce\nDTSTAMP:20260901T000000Z\nRECURRENCE-ID;TZID=Europe/Berlin:20261019T170000\nSUMMARY:lce moved\nDTSTART;tzid=America/New_York:20261019T090000\nDTEND;tzid=America/New_York:20261019T100000\nEND:VEVENT")).await;
    let path = format!("/api/events/alice/{}/lce", s.privat);
    let mut b = c.get_json(&path).await.ok().json();
    b["summary"] = json!("lce 2");
    c.json(Method::PUT, &path, b).await.ok();
    let ics = stored(&s.app, "alice", &s.privat, "lce").await;
    assert!(ics.contains("TZID:America/New_York\r\n") && ics.contains("SUMMARY:lce 2"), "{ics}");
}

#[tokio::test]
async fn done_tasks_are_paged() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let p = c.get_json("/api/tasks/done?back=all&offset=0&limit=1").await.ok().json();
    assert_eq!((p["total"].as_u64(), p["offset"].as_u64()), (Some(2), Some(0)));
    assert_eq!(p["items"].as_array().unwrap().len(), 1);
    assert_eq!(p["items"][0]["summary"], "Garage ausmisten");
    let p = c.get_json("/api/tasks/done?back=all&offset=1&limit=1").await.json();
    assert_eq!(p["items"][0]["summary"], "Fenster putzen");
    assert_eq!(p["items"][0]["completed_at"], "2026-10-01T12:00:00", "COMPLETED is UTC, shown in the user's zone");
    // offset beyond the end is clamped, limit 0 becomes 1
    let p = c.get_json("/api/tasks/done?back=all&offset=99&limit=0").await.json();
    assert_eq!((p["offset"].as_u64(), p["items"].as_array().unwrap().len()), (Some(2), 0));
    // the task detail of a seeded VTODO
    let d = c.get_json(&format!("/api/tasks/alice/{}/steuer", s.aufgaben)).await.ok().json();
    assert_eq!((d["priority"].as_i64(), d["categories"].clone()), (Some(1), json!(["Haushalt"])));
}

#[tokio::test]
async fn contact_create_read_vcf_update_move_delete() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let input = json!({ "principal": "alice", "ab_id": s.freunde, "given": "Jörg", "family": "Öztürk", "emails": [{ "kind": "work", "value": "joerg@example.org", "pref": true }], "phones": [{ "kind": "cell", "value": "+49 151 000" }], "birthday": "--05-17", "note": "Zeile 1\nZeile 2", "categories": ["Verein"] });
    let id = c.json(Method::POST, "/api/contacts", input.clone()).await.ok().json()["id"].as_str().unwrap().to_string();
    let path = format!("/api/contacts/alice/{}/{id}", s.freunde);
    let d = c.get_json(&path).await.ok().json();
    assert_eq!((d["full_name"].as_str(), d["given"].as_str(), d["family"].as_str()), (Some("Jörg Öztürk"), Some("Jörg"), Some("Öztürk")));
    assert_eq!(d["emails"], json!([{ "kind": "work", "value": "joerg@example.org", "pref": true }]));
    assert_eq!(d["birthday"], "--05-17");
    assert_eq!(d["note"], "Zeile 1\nZeile 2");
    assert_eq!(d["ab_name"], "Freunde");
    let vcf = c.get_json(&format!("{path}/vcf")).await;
    vcf.ok().has("BEGIN:VCARD\r\nVERSION:3.0\r\n").has("EMAIL;TYPE=WORK,PREF:joerg@example.org").has("BDAY:--0517").has("NOTE:Zeile 1\\nZeile 2");
    assert_eq!(vcf.header("content-type").as_deref(), Some("text/vcard; charset=utf-8"));
    assert_eq!(vcf.header("content-disposition"), Some(format!("attachment; filename=\"{id}.vcf\"")));
    // update keeps lines it does not model (a photo written by another client)
    let with_photo = vcf.body.replace("END:VCARD", "PHOTO;ENCODING=b;TYPE=JPEG:/9j/4AAQ\r\nEND:VCARD");
    s.app.put_vcf("alice", &s.freunde, &id, &with_photo).await;
    let mut upd = input.clone();
    upd["nickname"] = json!("Jo");
    upd["etag"] = c.get_json(&path).await.json()["etag"].clone();
    c.json(Method::PUT, &path, upd.clone()).await.ok();
    c.get_json(&format!("{path}/vcf")).await.has("NICKNAME:Jo").has("PHOTO;ENCODING=b;TYPE=JPEG:/9j/4AAQ");
    upd["etag"] = json!("stale");
    assert_eq!(c.json(Method::PUT, &path, upd.clone()).await.status, StatusCode::CONFLICT);
    // move to a second address book keeps the UID
    let other = s.app.addressbook("alice", "Arbeit", "#000000").await;
    upd["ab_id"] = json!(other);
    upd["etag"] = c.get_json(&path).await.json()["etag"].clone();
    let new_id = c.json(Method::PUT, &path, upd).await.ok().json()["id"].as_str().unwrap().to_string();
    assert_eq!(new_id, id);
    assert_eq!(c.get_json(&path).await.status, StatusCode::NOT_FOUND);
    c.delete(&format!("/api/contacts/alice/{other}/{id}")).await.ok();
    // errors
    let r = c.json(Method::POST, "/api/contacts", json!({ "principal": "alice", "ab_id": s.freunde })).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "Bitte einen Namen angeben."));
    let r = c.json(Method::POST, "/api/contacts", json!({ "principal": "bob", "ab_id": s.freunde, "given": "x" })).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
}

/// Fails on the code before: a card's PO box and extended address (ADR components 1 and 2, since they have fields of
/// their own) were left out of the search's address field, so a search for them found nothing.
#[tokio::test]
async fn search_finds_a_card_by_po_box_and_extended_address() {
    let s = seed().await;
    s.app.put_vcf("alice", &s.freunde, "post", "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:post\r\nFN:Paula Post\r\nN:Post;Paula;;;\r\nADR;TYPE=work:Postfach 4711;Gebäude Quarzhof;Hauptstr. 5;Dresden;Sachsen;01067;Deutschland\r\nEND:VCARD\r\n").await;
    let mut c = s.app.login("alice").await;
    for q in ["4711", "quarzhof", "hauptstr"] {
        let r = c.get_json(&format!("/api/search?q={q}")).await.ok().json();
        assert_eq!(r["contacts"][0]["name"], "Paula Post", "{q}: {r}");
    }
}

#[tokio::test]
async fn search_api_and_history() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let r = c.get_json("/api/search?q=zahn").await.ok().json();
    assert_eq!(r["totals"], json!({ "events": 1, "contacts": 0, "tasks": 0 }));
    assert_eq!(r["events"][0]["summary"], "Zahnarzt Dr. Weiß");
    assert_eq!(r["events"][0]["date"], "2026-10-16");
    assert_eq!(r["events"][0]["time"], "08:30");
    assert_eq!(r["events"][0]["why"][0]["hits"][0], json!({ "w": "zahn", "k": "prefix" }));
    let r = c.get_json("/api/search?q=anna").await.json();
    assert_eq!(r["contacts"][0]["name"], "Anna Schmidt");
    let r = c.get_json("/api/search?q=steuer").await.json();
    assert_eq!(r["tasks"][0]["summary"], "Steuererklärung");
    // a date jumps
    let r = c.get_json("/api/search?q=14.10.2026").await.json();
    assert_eq!(r["jump"]["date"], "2026-10-14");
    // the all-results dialog allows more than five
    assert!(c.get_json("/api/search?q=e&all=1").await.ok().json().is_object());

    // history: record, list, forget one, clear
    assert_eq!(c.get_json("/api/search/history").await.ok().json(), json!([]));
    assert_eq!(c.json(Method::POST, "/api/search/history", json!({ "q": "Zahnarzt", "target": { "key": "x" } })).await.ok().json(), json!(true));
    c.json(Method::POST, "/api/search/history", json!({ "q": "zahnarzt" })).await.ok();
    c.json(Method::POST, "/api/search/history", json!({ "q": "Steuer" })).await.ok();
    let h = c.get_json("/api/search/history").await.json();
    let qs: Vec<&str> = h.as_array().unwrap().iter().map(|e| e["q"].as_str().unwrap()).collect();
    assert_eq!(qs.len(), 2, "the same folded query is one entry: {h}");
    let zahn = h.as_array().unwrap().iter().find(|e| e["q"].as_str().unwrap().eq_ignore_ascii_case("zahnarzt")).unwrap();
    assert_eq!(zahn["uses"], 2);
    let id = zahn["id"].as_i64().unwrap();
    c.delete(&format!("/api/search/history/{id}")).await.ok();
    assert_eq!(c.get_json("/api/search/history").await.json().as_array().unwrap().len(), 1);
    c.delete("/api/search/history").await.ok();
    assert_eq!(c.get_json("/api/search/history").await.json(), json!([]));
    let r = c.json(Method::POST, "/api/search/history", json!({ "q": "x".repeat(201) })).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "Zu lang."));
    // with the history switched off nothing is kept and the answer says so
    c.post_form("/settings/prefs", &[("search_history_days", "0")]).await;
    assert_eq!(c.json(Method::POST, "/api/search/history", json!({ "q": "a" })).await.json(), json!(false));
    assert_eq!(c.get_json("/api/search/history").await.json(), json!([]));
}

#[tokio::test]
async fn push_without_vapid() {
    let app = TestApp::new().await;
    app.user("alice", "Alice").await;
    let mut c = app.login("alice").await;
    assert_eq!(c.get_json("/api/push/key").await.ok().json(), json!({ "key": null }));
    let r = c.json(Method::POST, "/api/push/subscriptions", json!({ "endpoint": "https://push.example.org/x", "keys": { "p256dh": "a", "auth": "b" } })).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "Benachrichtigungen sind auf diesem Server ausgeschaltet."));
    assert_eq!(c.get_json("/api/push/subscriptions").await.ok().json(), json!([]));
    assert_eq!(c.send(Method::DELETE, "/api/push/subscriptions", &[("content-type", "application/json"), ("sec-fetch-site", "same-origin"), ("x-csrf-token", &c.csrf.clone())], axum::body::Body::from(r#"{"endpoint":"https://push.example.org/x"}"#)).await.json(), json!({ "id": "" }));
}

#[tokio::test]
async fn push_with_vapid() {
    let kp = rustical_dav_push::VapidKeypair::generate_p256();
    let pem = kp.to_pem().unwrap();
    let app = TestApp::new().await;
    // the keypair lives in the state, not in the config: rebuild the state around it
    let state = std::sync::Arc::new(crate::state::AppState::new(crate::state::StateParts {
        remote_http: crate::domain::remote::client(&[]),
        config: app.state.config.clone(),
        db: app.state.db.clone(),
        i18n: app.state.i18n.clone(),
        changes: app.state.changes.clone(),
        dev_reload: app.state.dev_reload.clone(),
        http: app.state.http.clone(),
        vapid: Some(rustical_dav_push::VapidKeypair::from_pem(&pem).unwrap()),
        started_at: app.state.started_at,
    }));
    let router = crate::build_router(&state).unwrap();
    app.user("alice", "Alice").await;
    let mut c = crate::testkit::Client::for_router(router);
    c.login_as("alice").await;
    let key = c.get_json("/api/push/key").await.ok().json();
    assert_eq!(key["key"].as_str().unwrap(), kp.public().encode_b64().0);
    let r = c.json(Method::POST, "/api/push/subscriptions", json!({ "endpoint": "http://push.example.org/x", "keys": { "p256dh": "a", "auth": "b" } })).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "Der Endpunkt muss https sein."));
    // the server POSTs to the endpoint — only a browser push service, with keys
    // the encryption can use (the endpoint cut mid-character used to panic every reminder round)
    let (p256dh, auth) = (crate::domain::push::guard::P256DH, crate::domain::push::guard::AUTH);
    for e in ["https://push.example.org/x", "https://127.0.0.1:4000/", "https://127.0.0.1:4598/xxxxxxxxxxxxxxxxä", "https://plan.xarif.de/api/events", "https://fcm.googleapis.com.evil.example/x"] {
        let r = c.json(Method::POST, "/api/push/subscriptions", json!({ "endpoint": e, "keys": { "p256dh": p256dh, "auth": auth } })).await;
        assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "Das ist keine Push-Adresse eines Browsers."), "{e}");
    }
    let r = c.json(Method::POST, "/api/push/subscriptions", json!({ "endpoint": "https://fcm.googleapis.com/fcm/send/x", "keys": { "p256dh": "a", "auth": "b" } })).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "Die Schlüssel der Push-Anmeldung sind ungültig."));
    assert_eq!(c.get_json("/api/push/subscriptions").await.json(), json!([]));
    let r = c.json(Method::POST, "/api/push/subscriptions", json!({ "endpoint": "https://fcm.googleapis.com/fcm/send/x", "keys": { "p256dh": p256dh, "auth": auth }, "user_agent": "Test" })).await;
    assert_eq!(r.ok().json()["id"].as_str().unwrap().len(), 36);
    let list = c.get_json("/api/push/subscriptions").await.json();
    assert_eq!((list[0]["endpoint"].as_str(), list[0]["user_agent"].as_str()), (Some("https://fcm.googleapis.com/fcm/send/x"), Some("Test")));
    c.send(Method::DELETE, "/api/push/subscriptions", &[("content-type", "application/json"), ("sec-fetch-site", "same-origin"), ("x-csrf-token", &c.csrf.clone())], axum::body::Body::from(r#"{"endpoint":"https://fcm.googleapis.com/fcm/send/x"}"#)).await.ok();
    assert_eq!(c.get_json("/api/push/subscriptions").await.json(), json!([]));
    // a bounded list per user: the eleventh device drops the oldest; a renewed one keeps its place
    for i in 0..11 {
        let e = format!("https://updates.push.services.mozilla.com/wpush/v2/{i}");
        c.json(Method::POST, "/api/push/subscriptions", json!({ "endpoint": e, "keys": { "p256dh": p256dh, "auth": auth }, "user_agent": "u".repeat(400) })).await.ok();
        if i == 10 {
            c.json(Method::POST, "/api/push/subscriptions", json!({ "endpoint": "https://updates.push.services.mozilla.com/wpush/v2/1", "keys": { "p256dh": p256dh, "auth": auth } })).await.ok();
        }
    }
    let list = c.get_json("/api/push/subscriptions").await.json();
    let ends: Vec<&str> = list.as_array().unwrap().iter().map(|s| s["endpoint"].as_str().unwrap().rsplit('/').next().unwrap()).collect();
    assert_eq!((ends.len(), ends.contains(&"0"), ends.contains(&"1")), (10, false, true), "{ends:?}");
    let two = list.as_array().unwrap().iter().find(|s| s["endpoint"].as_str().unwrap().ends_with("/2")).unwrap();
    assert_eq!(two["user_agent"].as_str().unwrap().len(), 300);
    // the page offers push now
    c.get("/settings").await.ok();
    // logout drops what this session subscribed, not alice's other devices
    sqlx::query("INSERT INTO practical_push_subscriptions (id, principal, endpoint, p256dh, auth) VALUES ('o', 'alice', 'https://web.push.apple.com/other-device', ?, ?)").bind(p256dh).bind(auth).execute(&app.state.db).await.unwrap();
    let csrf = c.csrf.clone();
    assert_eq!(c.post_form_raw("/logout", &[("csrf", &csrf)]).await.location().as_deref(), Some("/login?manual=1"));
    let left: Vec<String> = sqlx::query_scalar("SELECT endpoint FROM practical_push_subscriptions").fetch_all(&app.state.db).await.unwrap();
    assert_eq!(left, ["https://web.push.apple.com/other-device"]);
}

#[tokio::test]
async fn geocoder_without_network() {
    let app = TestApp::new().await;
    app.user("alice", "Alice").await;
    let mut c = app.login("alice").await;
    // too short: answered without asking anyone
    assert_eq!(c.get_json("/api/geo/search?q=ab").await.ok().json(), json!([]));
    let r = c.get_json("/api/geo/reverse?lat=91&lon=0").await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "Breite/Länge außerhalb des gültigen Bereichs."));
    // the provider cannot be reached: a 500, quickly; the session reads the translated message (the
    // geocoder's own error goes to the log)
    let t = std::time::Instant::now();
    let r = c.get_json("/api/geo/search?q=Dresden").await;
    assert_eq!(r.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(r.body, "Das hat nicht geklappt – die Einzelheiten stehen im Server-Log.");
    assert!(t.elapsed() < std::time::Duration::from_secs(5));
}

#[tokio::test]
async fn live_update_stream_is_sse() {
    let app = TestApp::new().await;
    app.user("alice", "Alice").await;
    let mut c = app.login("alice").await;
    let (status, headers) = c.open("/api/changes").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get("content-type").unwrap(), "text/event-stream");
    let (status, _) = app.anonymous().open("/api/changes").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // the browser's EventSource: the session's end comes as an event (a 401 never reaches the page), then the stream ends
    let r = app.anonymous().send(Method::GET, "/api/changes", &[("accept", "text/event-stream")], axum::body::Body::empty()).await;
    assert_eq!((r.status, r.header("content-type").as_deref(), r.body.as_str()), (StatusCode::OK, Some("text/event-stream"), "event: auth\ndata: login\n\n"));
    assert_eq!(r.header("set-cookie"), None);
}

#[tokio::test]
async fn holiday_regions() {
    let app = TestApp::new().await;
    app.user("alice", "Alice").await;
    let mut c = app.login("alice").await;
    let countries = c.get_json("/api/holidays/countries").await.ok().json();
    let de = countries.as_array().unwrap().iter().find(|r| r["code"] == "DE").unwrap();
    assert_eq!(de, &json!({ "code": "DE", "name": "Deutschland", "parent": "", "depth": 0, "category": "", "school": true }));
    // sorted by name without accents: Ägypten among the A's
    assert_eq!(countries[0]["code"], "EG");
    // the cached subdivision list (seeded for de/en); French is not cached and the source is
    // unreachable: the built-in CLDR tree answers
    assert_eq!(c.get_json("/api/holidays/subdivisions?country=de").await.ok().json(), json!([{ "code": "DE-SN", "name": "Sachsen", "parent": "DE", "depth": 0, "category": "", "school": false }]));
    c.post_form("/settings/prefs", &[("lang", "fr")]).await;
    let fr = c.get_json("/api/holidays/subdivisions?country=DE").await.ok().json();
    let codes: Vec<&str> = fr.as_array().unwrap().iter().map(|r| r["code"].as_str().unwrap()).collect();
    assert_eq!(codes.len(), 16, "{codes:?}");
    assert!(codes.contains(&"DE-SN"));
    // a code no source covers: nothing
    assert_eq!(c.get_json("/api/holidays/subdivisions?country=XX").await.ok().json(), json!([]));
}

#[tokio::test]
async fn a_card_with_bare_parameters_shows_everywhere() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    // the contact cache is warm: the card below arrives through the change log
    c.get("/contacts").await.ok().has("Anna Schmidt");
    // a vCard 2.1-style card as stored before RustiCal parsed what it stores: caldata rejects it, the
    // store hides it (skip_broken) and fails a change list holding it
    let v21 = "BEGIN:VCARD\r\nVERSION:2.1\r\nUID:otto\r\nN:Alt;Otto;;;\r\nFN:Otto Alt\r\nTEL;CELL;VOICE:0151 222\r\nEMAIL;INTERNET:otto@example.org\r\nBDAY:1972-02-29\r\nEND:VCARD\r\n";
    s.app.put_vcf("alice", &s.freunde, "otto", "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:otto\r\nFN:Otto\r\nEND:VCARD\r\n").await;
    sqlx::query("UPDATE addressobjects SET vcf = ? WHERE id = 'otto'").bind(v21).execute(&s.app.state.db).await.unwrap();
    assert!(rustical_store::AddressbookReadStore::get_objects(s.app.state.raw().addressbooks, "alice", &s.freunde).await.unwrap().iter().all(|(id, _)| id != "otto"), "the store alone leaves it out");
    // list, table, search, the birthdays of the year views, the detail, the download
    c.get("/contacts").await.ok().has("Otto Alt").has("29.02.1972");
    c.get("/contacts?view=table").await.ok().has("0151 222").has("otto@example.org");
    let hits = c.get_json("/api/search?q=Otto").await.ok().json();
    assert_eq!(hits["contacts"][0]["name"], "Otto Alt");
    let abs = crate::domain::collections::addressbooks_for(&s.app.state, &s.app.principal("alice").await, false).await.unwrap();
    assert!(crate::domain::contacts::contacts_for(&s.app.state, &abs).await.unwrap().iter().any(|x| x.full_name == "Otto Alt" && x.birthday == "1972-02-29"));
    let path = format!("/api/contacts/alice/{}/otto", s.freunde);
    let d = c.get_json(&path).await.ok().json();
    assert_eq!((d["phones"].clone(), d["emails"][0]["value"].clone()), (json!([{ "kind": "cell", "value": "0151 222", "pref": false }]), json!("otto@example.org")));
    assert_eq!(c.get_json(&format!("{path}/vcf")).await.ok().body, v21, "the stored card, as stored");
    // reading never rewrites it; a save from here does (as vCard 3.0, which caldata reads; the unchanged phone as read,
    // its bare parameters as TYPE: `ical::stabilize` on `bare_params_as_type`)
    let stored = || async { sqlx::Row::get::<String, _>(&sqlx::query("SELECT vcf FROM addressobjects WHERE id = 'otto'").fetch_one(&s.app.state.db).await.unwrap(), "vcf") };
    assert_eq!(stored().await, v21);
    let mut upd = d.clone();
    upd["nickname"] = json!("Ottilein");
    c.json(Method::PUT, &path, upd).await.ok();
    let saved = stored().await;
    assert!(saved.contains("NICKNAME:Ottilein") && saved.contains("TEL;TYPE=CELL;TYPE=VOICE:0151 222") && rustical_ical::AddressObject::from_vcf(saved.clone()).is_ok(), "{saved}");
}

/// A contact saved unchanged from its JSON (the editor, a table cell) keeps what another client wrote that the form
/// shows in part: ORG units after the department, Apple's `itemN.` groups with their `itemN.X-ABLabel`, and
/// Apple's year-less birthday (`X-APPLE-OMIT-YEAR`), which reads as one without a year.
#[tokio::test]
async fn a_save_keeps_org_units_apple_groups_and_year_less_birthdays() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_vcf("alice", &s.freunde, "apple", "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:apple\r\nFN:Ada Apfel\r\nN:Apfel;Ada;;;\r\nORG:ACME;Einkauf;Team Nord\r\nitem1.EMAIL;type=INTERNET:ada@example.org\r\nitem1.X-ABLabel:Verein\r\nitem2.X-ABDATE:2010-06-12\r\nitem2.X-ABLabel:_$!<Anniversary>!$_\r\nBDAY;X-APPLE-OMIT-YEAR=1604:1604-03-15\r\nEND:VCARD\r\n").await;
    let path = format!("/api/contacts/alice/{}/apple", s.freunde);
    let d = c.get_json(&path).await.ok().json();
    assert_eq!((d["birthday"].as_str(), d["dates"][0]["label"].as_str(), d["emails"][0]["group"].as_str()), (Some("--03-15"), Some("Anniversary"), Some("item1")));
    let table = c.get("/contacts?view=table").await;
    let page = &table.ok().body;
    assert!(page.contains(">15.03.<"), "the birthday without a year");
    // the date itself, not a bare "1604": the random address book id in every row may hold that
    assert!(!page.contains("15.03.1604") && !page.contains("1604-03-15"), "the placeholder year shows");
    c.json(Method::PUT, &path, d).await.ok();
    let vcf = c.get_json(&format!("{path}/vcf")).await.ok().body.clone();
    // unchanged lines as stored (`ical::stabilize`): Apple's `type=INTERNET` and date form stay
    for want in ["ORG:ACME;Einkauf;Team Nord", "item1.EMAIL;type=INTERNET:ada@example.org", "item1.X-ABLabel:Verein", "item2.X-ABDATE:2010-06-12", "item2.X-ABLabel:_$!<Anniversary>!$_", "BDAY;X-APPLE-OMIT-YEAR=1604:1604-03-15"] {
        assert!(vcf.split("\r\n").any(|l| l == want), "{want} missing:\n{vcf}");
    }
}

/// A birthday the server cannot read, or a day that does not exist, is refused with a message (the table cell used
/// to send what was typed: the card lost its BDAY, or kept 31 February); an empty one still clears it.
#[tokio::test]
async fn an_invalid_birthday_is_refused_not_deleted() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let path = format!("/api/contacts/alice/{}/anna", s.freunde);
    let d = c.get_json(&path).await.ok().json();
    for bad in ["12.5.90", "1990-02-31", "--13-01"] {
        let mut b = d.clone();
        b["birthday"] = json!(bad);
        let r = c.json(Method::PUT, &path, b).await;
        assert!(r.status == StatusCode::BAD_REQUEST && r.body.starts_with("Das ist kein gültiges Datum") && r.body.contains(bad), "{bad}: {} {}", r.status, r.body);
        assert_eq!(c.get_json(&path).await.ok().json()["birthday"], "1985-04-02", "{bad}");
    }
    let mut b = d.clone();
    b["birthday"] = json!("--02-29");
    c.json(Method::PUT, &path, b).await.ok();
    assert_eq!(c.get_json(&path).await.ok().json()["birthday"], "--02-29");
    let mut b = c.get_json(&path).await.json();
    b["birthday"] = json!("");
    c.json(Method::PUT, &path, b).await.ok();
    assert!(!c.get_json(&format!("{path}/vcf")).await.ok().body.contains("BDAY"));
}

#[tokio::test]
async fn own_error_texts_speak_the_session_language_api_clients_read_english() {
    let s = seed().await;
    let body = json!({ "principal": "alice", "ab_id": s.freunde });
    // an app token (Basic auth): the English text, as before
    let mut b = s.app.basic("alice").await;
    let r = b.json(Method::POST, "/api/contacts", body.clone()).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, "bad request: name required"));
    // a browser session: its page language
    let mut c = s.app.login("alice").await;
    assert_eq!(c.json(Method::POST, "/api/contacts", body.clone()).await.body, "Bitte einen Namen angeben.");
    for (lang, text) in [("en", "name required"), ("fr", "Indiquez un nom."), ("es", "Indica un nombre.")] {
        c.post_form("/settings/prefs", &[("lang", lang)]).await;
        let r = c.json(Method::POST, "/api/contacts", body.clone()).await;
        assert_eq!((r.status, r.body.as_str()), (StatusCode::BAD_REQUEST, text), "{lang}");
    }
}

#[tokio::test]
async fn download_names_outside_ascii_are_sent_as_rfc6266_filename_star() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    // a contact whose object id (the .vcf file name) is not ASCII, as another DAV client may name it
    s.app.put_vcf("alice", &s.freunde, "jörg \"ö\".vcf", "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:joerg\r\nFN:Jörg\r\nN:;Jörg;;;\r\nEND:VCARD\r\n").await;
    let r = c.get_json(&format!("/api/contacts/alice/{}/j%C3%B6rg%20%22%C3%B6%22.vcf/vcf", s.freunde)).await;
    r.ok().has("FN:Jörg");
    assert_eq!(r.header("content-disposition").as_deref(), Some("attachment; filename=\"j_rg ___.vcf.vcf\"; filename*=UTF-8''j%C3%B6rg%20%22%C3%B6%22.vcf.vcf"));
    // an address book named outside ASCII: its export
    let ab = s.app.addressbook("alice", "Grüße", "#000000").await;
    let v = c.get(&format!("/settings/export/addressbooks/alice/{ab}")).await;
    v.ok();
    assert_eq!(v.header("content-disposition").as_deref(), Some("attachment; filename=\"Gr__e.vcf\"; filename*=UTF-8''Gr%C3%BC%C3%9Fe.vcf"));
}

/// A contact move whose source changed after its version check, before its delete (another client's write, held there
/// by `testkit::SyncGate`): refused (409) with nothing written to the target — no copy, a trashed card under its name
/// untouched (its deletion time too), the target's synctoken where it was — and a retry after a reload moves it. Own
/// address books, one holding the UID's name in its trash, and a group's write share.
#[tokio::test]
async fn a_contact_move_refused_after_its_source_changed_writes_nothing() {
    let w = super::seed::seed_shared().await;
    let app = &w.s.app;
    let other = app.addressbook("alice", "Arbeit", "#000000").await;
    let erins = app.addressbook("erin", "Eigen", "#000000").await;
    let vcf = |uid: &str, fn_: &str| format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:{uid}\r\nFN:{fn_}\r\nN:;{fn_};;;\r\nEND:VCARD\r\n");
    // alice's Arbeit holds the name c-held in its trash
    app.put_vcf("alice", &other, "c-held", &vcf("c-held", "Alt")).await;
    let own = app.state.collections().own_addressbook("alice", &other, false).await.unwrap().0;
    app.state.collections().delete_address_object(&own, "c-held", None).await.unwrap();
    let state_of = |owner: &'static str, ab: String, id: &'static str| async move {
        let rows = sqlx::query_as::<_, (String, Option<String>)>("SELECT vcf, deleted_at FROM addressobjects WHERE principal = ? AND addressbook_id = ? AND id = ?").bind(owner).bind(&ab).bind(id).fetch_all(&app.state.db).await.unwrap();
        let token: i64 = sqlx::query_scalar("SELECT synctoken FROM addressbooks WHERE principal = ? AND id = ?").bind(owner).bind(&ab).fetch_one(&app.state.db).await.unwrap();
        (rows, token)
    };
    let gate = crate::testkit::SyncGate::on(&app.state.db).await;
    for (who, id, (so, sa), (pp, pa), (to, ta, tp, tpa)) in [
        ("alice", "c-own", ("alice", w.s.freunde.clone()), ("alice", w.s.freunde.clone()), ("alice", other.clone(), "alice", other.clone())),
        ("alice", "c-held", ("alice", w.s.freunde.clone()), ("alice", w.s.freunde.clone()), ("alice", other.clone(), "alice", other.clone())),
        ("erin", "c-sh", ("bob", w.team_ab.clone()), ("group.team", w.team_ab_copy.clone()), ("erin", erins.clone(), "erin", erins.clone())),
    ] {
        app.put_vcf(so, &sa, id, &vcf(id, "Original")).await;
        let before = state_of(to, ta.clone(), id).await;
        let mut c = app.login(who).await;
        let path = format!("/api/contacts/{pp}/{pa}/{id}");
        let mut d = c.get_json(&path).await.ok().json();
        (d["principal"], d["ab_id"]) = (json!(tp), json!(tpa));
        let r = gate.write_between(|s| s.contains("FROM addressobjects"), |s| s.starts_with("BEGIN"), c.json(Method::PUT, &path, d), app.put_vcf(so, &sa, id, &vcf(id, "Anderswo"))).await;
        assert_eq!((r.status, r.body.as_str()), (StatusCode::CONFLICT, "Der Kontakt wurde anderswo geändert – bitte neu laden."), "{id}");
        assert_eq!(state_of(to, ta.clone(), id).await, before, "{id}: the target exactly as before");
        assert!(c.get_json(&path).await.ok().body.contains("Anderswo"), "{id}: the source stays, as edited elsewhere");
        // reloaded and moved again
        let mut d = c.get_json(&path).await.ok().json();
        (d["principal"], d["ab_id"]) = (json!(tp), json!(tpa));
        let r = c.json(Method::PUT, &path, d).await;
        assert_eq!(r.status, StatusCode::OK, "{id} retry: {}", r.body);
        assert_eq!(c.get_json(&path).await.status, StatusCode::NOT_FOUND, "{id}: the source went");
        let nid = r.json()["id"].as_str().unwrap().to_string();
        assert!(c.get_json(&format!("/api/contacts/{tp}/{tpa}/{nid}")).await.ok().body.contains("Anderswo"), "{id}");
    }
    // a target holding the UID live under another name refuses before the source is touched (a delete and restore would
    // move its synctoken, and a sync round between the two would delete it remotely)
    app.put_vcf("alice", &w.s.freunde, "c-twice", &vcf("c-twice", "Zweimal")).await;
    app.put_vcf("alice", &other, "elsewhere", &vcf("c-twice", "Zweimal")).await;
    let before = state_of("alice", w.s.freunde.clone(), "c-twice").await;
    let mut c = app.login("alice").await;
    let path = format!("/api/contacts/alice/{}/c-twice", w.s.freunde);
    let mut d = c.get_json(&path).await.ok().json();
    d["ab_id"] = json!(other);
    let r = c.json(Method::PUT, &path, d).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::CONFLICT, "Im Ziel-Adressbuch gibt es diesen Kontakt schon (gleiche UID). Verschieben abgebrochen."));
    assert_eq!(state_of("alice", w.s.freunde.clone(), "c-twice").await, before, "the source untouched");
}

/// A moved contact keeps its UID and never replaces another card named like it: a trashed card of another UID under
/// that name stays as it was (the store replaces by name, whatever the UID), a live one of another UID too — the moved
/// card takes a free name instead of a new UID; a trashed card of the same UID (moved out before) is brought back.
#[tokio::test]
async fn a_moved_contact_keeps_its_uid_and_never_replaces_another_card() {
    let s = seed().await;
    let app = &s.app;
    let other = app.addressbook("alice", "Arbeit", "#000000").await;
    let own = app.state.collections().own_addressbook("alice", &other, false).await.unwrap().0;
    let vcf = |uid: &str, fn_: &str| format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:{uid}\r\nFN:{fn_}\r\nN:;{fn_};;;\r\nEND:VCARD\r\n");
    let row = |ab: String, id: String| async move { sqlx::query_as::<_, (String, Option<String>)>("SELECT vcf, deleted_at FROM addressobjects WHERE principal = 'alice' AND addressbook_id = ? AND id = ?").bind(ab).bind(id).fetch_optional(&app.state.db).await.unwrap() };
    let mut c = app.login("alice").await;
    for (uid, how) in [("k-trash", "trashed"), ("k-live", "live"), ("k-mine", "same uid")] {
        let other_uid = if how == "same uid" { uid.to_string() } else { format!("fremd-{uid}") };
        app.put_vcf("alice", &other, uid, &vcf(&other_uid, "Fremd")).await;
        if how != "live" {
            app.state.collections().delete_address_object(&own, uid, None).await.unwrap();
        }
        let held = row(other.clone(), uid.to_string()).await;
        app.put_vcf("alice", &s.freunde, uid, &vcf(uid, "Wandert")).await;
        let path = format!("/api/contacts/alice/{}/{uid}", s.freunde);
        let mut d = c.get_json(&path).await.ok().json();
        d["ab_id"] = json!(other);
        let r = c.json(Method::PUT, &path, d).await;
        assert_eq!(r.status, StatusCode::OK, "{how}: {}", r.body);
        let id = r.json()["id"].as_str().unwrap().to_string();
        let moved = c.get_json(&format!("/api/contacts/alice/{other}/{id}/vcf")).await.ok().body.clone();
        assert!(moved.contains(&format!("UID:{uid}")) && moved.contains("Wandert"), "{how}: the UID kept: {moved}");
        if how == "same uid" {
            assert_eq!(id, uid, "{how}: its trashed card brought back under its name");
        } else {
            assert_ne!(id, uid, "{how}: a free name");
            assert_eq!(row(other.clone(), uid.to_string()).await, held, "{how}: the other card as it was");
        }
    }
}
