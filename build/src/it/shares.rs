//! What sharing and groups must not lose or leak beyond the basics in sharing.rs: a move keeps what the editor does not
//! model, a series split through a share keeps the owner's reminders, purging needs the trash, an import into a share
//! says which reminders it dropped, the task list marks what cannot be changed, a person's birthday counts once, the
//! search history forgets results of collections gone, and an ended share reaches the sharee's open pages.

use super::seed::{seed, seed_shared};
use crate::testkit::vevent;
use axum::http::{Method, StatusCode};
use rustical_store::{AddressbookReadStore, CalendarReadStore};
use serde_json::json;

async fn stored(app: &crate::testkit::TestApp, owner: &str, cal: &str, id: &str) -> String {
    app.state.raw().calendars.get_object(owner, cal, id, false).await.unwrap().get_ics().to_string()
}

#[tokio::test]
async fn a_move_takes_the_changed_dates_attachments_and_unmodelled_lines_along() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let ics = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//t//EN\r\nBEGIN:VEVENT\r\nUID:kurs\r\nDTSTAMP:20261001T000000Z\r\nSUMMARY:Kurs\r\nDTSTART:20261005T160000Z\r\nDTEND:20261005T170000Z\r\nRRULE:FREQ=WEEKLY;COUNT=3\r\nX-KEEP-ME:ja\r\nATTACH;VALUE=BINARY;ENCODING=BASE64;FMTTYPE=text/plain;X-FILENAME=a.txt:aGFsbG8=\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:kurs\r\nDTSTAMP:20261001T000000Z\r\nRECURRENCE-ID:20261012T160000Z\r\nSUMMARY:Kurs extra\r\nDTSTART:20261012T170000Z\r\nDTEND:20261012T180000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    s.app.put_ics("alice", &s.privat, "kurs", ics).await;
    let path = format!("/api/events/alice/{}/kurs", s.privat);
    let mut d = c.get_json(&path).await.ok().json();
    (d["cal_id"], d["timezone"]) = (json!(s.arbeit), json!(null)); // the editor's times are in the user's zone
    let id = c.json(Method::PUT, &path, d).await.ok().json()["id"].as_str().unwrap().to_string();
    let moved = stored(&s.app, "alice", &s.arbeit, &id).await;
    for want in ["X-KEEP-ME:ja", "RECURRENCE-ID", "SUMMARY:Kurs extra", "X-FILENAME=a.txt"] {
        assert!(moved.contains(want), "{want}: {moved}");
    }
    assert_eq!(c.get_json(&path).await.status, StatusCode::NOT_FOUND);
    // a live event with the UID in the target: a clear refusal, the source stays
    s.app.put_ics("alice", &s.privat, "zwei", &vevent("doppelt", "Zwei", "DTSTART:20261020T100000Z\nDTEND:20261020T110000Z")).await;
    s.app.put_ics("alice", &s.arbeit, "andere-id", &vevent("doppelt", "Zwei dort", "DTSTART:20261020T100000Z\nDTEND:20261020T110000Z")).await;
    let p2 = format!("/api/events/alice/{}/zwei", s.privat);
    let mut d = c.get_json(&p2).await.ok().json();
    d["cal_id"] = json!(s.arbeit);
    let r = c.json(Method::PUT, &p2, d).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::CONFLICT, "Im Zielkalender gibt es diesen Termin schon (gleiche UID). Verschieben abgebrochen."));
    c.get_json(&p2).await.ok();
}

#[tokio::test]
async fn a_contact_moved_keeps_its_photo_and_unmodelled_lines() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let fam = s.app.addressbook("group.familie", "Familie", "#af52de").await;
    s.app.put_vcf("alice", &s.freunde, "foto", "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:foto\r\nFN:Fritz Foto\r\nN:Foto;Fritz;;;\r\nPHOTO;ENCODING=b;TYPE=JPEG:/9j/4AAQ\r\nX-PHONE-ONLY:ja\r\nEND:VCARD\r\n").await;
    let path = format!("/api/contacts/alice/{}/foto", s.freunde);
    let mut d = c.get_json(&path).await.ok().json();
    (d["principal"], d["ab_id"]) = (json!("group.familie"), json!(fam));
    let id = c.json(Method::PUT, &path, d).await.ok().json()["id"].as_str().unwrap().to_string();
    let card = AddressbookReadStore::get_object(s.app.state.raw().addressbooks, "group.familie", &fam, &id, false).await.unwrap().get_vcf().to_string();
    assert!(card.contains("PHOTO") && card.contains("/9j/4AAQ") && card.contains("X-PHONE-ONLY:ja"), "{card}");
    // the UID live there under another name: refused, nothing replaced
    s.app.put_vcf("alice", &s.freunde, "zwilling", "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:zwilling-uid\r\nFN:Zwilling\r\nN:;Zwilling;;;\r\nEND:VCARD\r\n").await;
    s.app.put_vcf("group.familie", &fam, "anders", "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:zwilling-uid\r\nFN:Zwilling dort\r\nN:;Zwilling;;;\r\nEND:VCARD\r\n").await;
    let p2 = format!("/api/contacts/alice/{}/zwilling", s.freunde);
    let mut d = c.get_json(&p2).await.ok().json();
    (d["principal"], d["ab_id"]) = (json!("group.familie"), json!(fam));
    assert_eq!(c.json(Method::PUT, &p2, d).await.status, StatusCode::CONFLICT);
    assert!(AddressbookReadStore::get_object(s.app.state.raw().addressbooks, "group.familie", &fam, "anders", false).await.unwrap().get_vcf().contains("Zwilling dort"));
}

#[tokio::test]
async fn a_series_split_through_a_share_keeps_the_owners_reminders() {
    let w = seed_shared().await;
    let app = &w.s.app;
    let series = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//t//EN\r\nBEGIN:VEVENT\r\nUID:jour\r\nDTSTAMP:20261001T000000Z\r\nSUMMARY:Jour fixe\r\nDTSTART:20261005T080000Z\r\nDTEND:20261005T090000Z\r\nRRULE:FREQ=WEEKLY;COUNT=4\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:Bobs Erinnerung\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    app.put_ics("bob", &w.team, "jour", series).await;
    let mut erin = app.login("erin").await;
    let path = format!("/api/events/group.team/{}/jour", w.team_copy);
    let mut f = erin.get_json(&format!("{path}?at=2026-10-19T10:00:00&following=true")).await.ok().json();
    (f["summary"], f["principal"], f["cal_id"], f["timezone"]) = (json!("Jour fixe neu"), json!("group.team"), json!(w.team_copy), json!(null));
    let r = erin.json(Method::PUT, &path, f.clone()).await;
    assert_eq!(r.status, StatusCode::OK, "{} {}", r.body, f);
    let new_id = app.state.raw().calendars.get_objects("bob", &w.team).await.unwrap().into_iter().find(|(id, o)| id != "jour" && o.get_ics().contains("Jour fixe neu")).map(|(id, _)| id).expect("the new part");
    assert!(stored(app, "bob", &w.team, &new_id).await.contains("Bobs Erinnerung"), "the new part keeps bob's reminder");
    assert!(stored(app, "bob", &w.team, "jour").await.contains("Bobs Erinnerung"), "the old part too");
}

#[tokio::test]
async fn a_collection_is_purged_only_from_the_trash() {
    let s = seed().await;
    let mut c = s.app.login("bob").await;
    let fam = s.app.addressbook("group.familie", "Familie", "#af52de").await;
    for (kind, id) in [("calendars", &s.familie), ("addressbooks", &fam)] {
        let r = c.post_form_json(&format!("/settings/{kind}/group.familie/{id}/purge"), &[]).await;
        assert_eq!(r.json(), json!({ "ok": false, "msg": "Endgültig löschen geht nur aus dem Papierkorb." }), "{kind}");
    }
    let alice = s.app.principal("alice").await;
    assert!(crate::domain::collections::calendars_for(&s.app.state, &alice, false).await.unwrap().iter().any(|c| c.id == s.familie), "still there");
}

#[tokio::test]
async fn an_import_into_a_share_names_the_reminders_it_dropped_and_read_only_tasks_are_marked() {
    let w = seed_shared().await;
    let app = &w.s.app;
    let mut erin = app.login("erin").await;
    let file = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//t//EN\r\nBEGIN:VEVENT\r\nUID:mit\r\nDTSTAMP:20261001T000000Z\r\nSUMMARY:Mit\r\nDTSTART:20261023T100000Z\r\nDTEND:20261023T110000Z\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:x\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:ohne\r\nDTSTAMP:20261001T000000Z\r\nSUMMARY:Ohne\r\nDTSTART:20261023T100000Z\r\nDTEND:20261023T110000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let r = erin.post_raw(&format!("/settings/import/calendars/group.team/{}", w.team_copy), file).await;
    assert_eq!(r.ok().json(), json!({ "imported": 2, "alarms": 1 }));
    // erin sees bob's private tasks shortened: marked, the public one not
    let erin_p = app.principal("erin").await;
    let cals = crate::domain::events::visible_calendars(&app.state, &erin_p, None).await.unwrap();
    let tasks = crate::domain::tasks::tasks_for(&app.state, &cals, chrono_tz::Europe::Berlin).await.unwrap();
    let ro = |id: &str| tasks.iter().find(|t| t.object_id == id).map(|t| t.ro);
    assert_eq!((ro("todo"), ro("geheim")), (Some(false), Some(true)));
    // dave's read share of alice's Privat holds no tasks; alice's own are never marked
    let alice = app.principal("alice").await;
    let own = crate::domain::tasks::tasks_for(&app.state, &crate::domain::events::visible_calendars(&app.state, &alice, None).await.unwrap(), chrono_tz::Europe::Berlin).await.unwrap();
    assert!(own.iter().all(|t| !t.ro));
}

#[tokio::test]
async fn a_persons_birthday_counts_once_across_address_books() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let views = ["/calendar?view=countdown&date=2026-10-14&fragment=1", "/calendar?view=numbers&date=2026-10-14&fragment=1"];
    let mut before = vec![];
    for v in views {
        before.push(c.get(v).await.ok().body.matches("Anna Schmidt").count());
    }
    assert!(before[0] > 0, "the countdown shows her birthday");
    // the same person in a group's address book (another UID, as a second card is)
    let fam = s.app.addressbook("group.familie", "Familie", "#af52de").await;
    let anna = AddressbookReadStore::get_object(s.app.state.raw().addressbooks, "alice", &s.freunde, "anna", false).await.unwrap().get_vcf().to_string();
    s.app.put_vcf("group.familie", &fam, "anna2", &anna.replace("UID:anna", "UID:anna2")).await;
    for (v, n) in views.iter().zip(before) {
        assert_eq!(c.get(v).await.ok().body.matches("Anna Schmidt").count(), n, "{v}");
    }
}

#[tokio::test]
async fn the_search_history_forgets_results_of_collections_gone_and_an_ended_share_reaches_open_pages() {
    let w = seed_shared().await;
    let app = &w.s.app;
    let mut dave = app.login("dave").await;
    let key = format!("dave/{}/urlaub", w.privat_copy);
    dave.json(Method::POST, "/api/search/history", json!({ "q": "ostsee", "target": { "kind": "event", "key": key, "date": "2026-10-26", "label": "Urlaub Ostsee" } })).await.ok();
    assert_eq!(dave.get_json("/api/search/history").await.ok().json()[0]["target"]["label"], "Urlaub Ostsee");
    let mut rx = app.state.changes.subscribe();
    let alice = app.principal("alice").await;
    let a = crate::domain::collections::ensure_calendar(&app.state, &alice, "alice", &w.s.privat, crate::state::Need::Own).await.unwrap();
    app.state.collections().unshare_calendar(&a, "dave").await.unwrap();
    let ev = rx.try_recv().expect("a live change for dave's copy");
    assert_eq!((ev.principal.as_str(), ev.id.as_str()), ("dave", w.privat_copy.as_str()));
    let h = dave.get_json("/api/search/history").await.ok().json();
    assert_eq!((h[0]["q"].as_str(), h[0]["target"].is_null()), (Some("ostsee"), true), "{h}");
}
