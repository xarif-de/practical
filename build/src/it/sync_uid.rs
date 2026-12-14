//! Writers that take a UID from outside (remote sync pull, PractiCalUploader, .ics import, a move between calendars)
//! against RustiCal's one-UID-per-calendar rule, which counts the trash bin too (`Collections::id_of_uid`): an object
//! that holds the UID under another id, live or trashed, is written under its id instead of being refused. Through a
//! share the owner's trash is never revived. Also: a sharee's move or series split keeps the owner's reminders.

use super::seed::{seed, seed_shared};
use crate::testkit::*;
use axum::http::{Method, StatusCode};
use rustical_store::{CalendarReadStore, CalendarWriteStore};
use serde_json::json;

/// (id, uid, trashed) of every object of `owner/cal` whose UID is one of `uids`, by id.
async fn rows(app: &TestApp, owner: &str, cal: &str, uids: &[&str]) -> Vec<(String, String, bool)> {
    let v: Vec<(String, String, bool)> = sqlx::query_as("SELECT id, uid, deleted_at IS NOT NULL FROM calendarobjects WHERE principal = ? AND cal_id = ? ORDER BY id").bind(owner).bind(cal).fetch_all(&app.state.db).await.unwrap();
    v.into_iter().filter(|r| uids.contains(&r.1.as_str())).collect()
}

fn row(id: &str, uid: &str, trashed: bool) -> (String, String, bool) {
    (id.into(), uid.into(), trashed)
}

async fn stored(app: &TestApp, owner: &str, cal: &str, id: &str) -> Option<String> {
    app.state.raw().calendars.get_object(owner, cal, id, false).await.ok().map(|o| o.get_ics().to_string())
}

async fn own(app: &TestApp, owner: &str, cal: &str) -> crate::state::Authorized {
    app.state.collections().own_calendar(owner, cal, false).await.unwrap().0
}

async fn trash(app: &TestApp, owner: &str, cal: &str, id: &str) {
    app.state.collections().delete_object(&own(app, owner, cal).await, id, None).await.unwrap();
}

fn ev(uid: &str, summary: &str) -> String {
    vevent(uid, summary, "DTSTART:20261023T160000Z\nDTEND:20261023T170000Z")
}

#[tokio::test]
async fn the_id_of_a_uid_is_found_live_and_trashed_and_never_through_a_share() {
    let w = seed_shared().await;
    let app = &w.s.app;
    app.put_ics("bob", &w.team, "x-live", &ev("u-live", "L")).await;
    app.put_ics("bob", &w.team, "x-trash", &ev("u-trash", "T")).await;
    trash(app, "bob", &w.team, "x-trash").await;
    let c = app.state.collections();
    let a = own(app, "bob", &w.team).await;
    assert_eq!(c.id_of_uid(&a, "u-live").await.unwrap(), Some(("x-live".into(), false)));
    assert_eq!(c.id_of_uid(&a, "u-trash").await.unwrap(), Some(("x-trash".into(), true)));
    assert_eq!(c.id_of_uid(&a, "u-none").await.unwrap(), None);
    assert_eq!(c.trashed_ids_by_uid(&a).await.unwrap(), [("u-trash".to_string(), "x-trash".to_string())].into_iter().collect());
    // erin's way in is the share: the owner's objects are not hers to name
    let erin = app.principal("erin").await;
    let (copy, _) = c.ensure_calendar(&erin, "group.team", &w.team_copy, crate::state::Need::Read, false).await.unwrap();
    assert_eq!(c.id_of_uid(&copy, "u-trash").await.unwrap(), None);
    assert!(c.trashed_ids_by_uid(&copy).await.unwrap().is_empty());
}

// ---------- remote sync pull ----------

/// A DAV server that lists one object `href` (etag "e2") with `body`, and answers a sync-token on PROPFIND.
async fn stub(href: &'static str, body: String) -> String {
    use axum::response::IntoResponse;
    let h = move |req: axum::extract::Request| {
        let ics = body.clone();
        async move {
            let m = req.method().as_str().to_string();
            let b = String::from_utf8(axum::body::to_bytes(req.into_body(), 1 << 20).await.unwrap().to_vec()).unwrap();
            let ms = |inner: String| (StatusCode::MULTI_STATUS, [("content-type", "application/xml")], format!(r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav">{inner}</d:multistatus>"#)).into_response();
            if m == "PROPFIND" {
                return ms(r#"<d:response><d:href>/cal/</d:href><d:propstat><d:prop><d:sync-token>tok-1</d:sync-token></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"#.to_string());
            }
            if b.contains("calendar-multiget") {
                return ms(format!(r#"<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:getetag>"e2"</d:getetag><c:calendar-data>{ics}</c:calendar-data></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"#));
            }
            ms(format!(r#"<d:response><d:href>/cal/</d:href><d:propstat><d:prop/><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response><d:response><d:href>{href}</d:href><d:propstat><d:prop><d:getetag>"e2"</d:getetag></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"#))
        }
    };
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, axum::Router::new().fallback(h)).await.unwrap() });
    format!("http://{addr}/")
}

/// A pull link of `principal` into `owner/cal` against `base`, optionally with one mapping (object id, uid, href).
async fn pull_link(app: &TestApp, principal: &str, owner: &str, cal: &str, base: &str, mapped: Option<(&str, &str, &str)>) -> String {
    let (account, link) = (uuid::Uuid::new_v4().to_string(), uuid::Uuid::new_v4().to_string());
    sqlx::query("INSERT INTO practical_remote_accounts (id, principal, base_url, login, secret) VALUES (?, ?, ?, ?, X'00')").bind(&account).bind(principal).bind(base).bind(principal).execute(&app.state.db).await.unwrap();
    sqlx::query("INSERT INTO practical_remote_links (id, account_id, principal, owner, kind, local_id, href, direction, every_min, local_token) VALUES (?, ?, ?, ?, 'cal', ?, '/cal/', 'pull', 5, 0)").bind(&link).bind(&account).bind(principal).bind(owner).bind(cal).execute(&app.state.db).await.unwrap();
    if let Some((object_id, uid, href)) = mapped {
        crate::domain::remote::map_put(&app.state, &link, &crate::domain::remote::Mapped { object_id: object_id.into(), uid: uid.into(), href: href.into(), etag: "\"e1\"".into(), mine: String::new() }).await.unwrap();
    }
    link
}

async fn round(app: &TestApp, link: &str, base: &str) -> crate::domain::remote::round::Report {
    let dav = crate::domain::remote::dav::Dav::new(reqwest::Client::new(), url::Url::parse(base).unwrap(), "x".into(), crate::domain::remote::dav::Secret("pw".into()));
    let l = crate::domain::remote::link_by_id(&app.state, link).await.unwrap();
    crate::domain::remote::round::run(&app.state, &l, &dav, true).await.unwrap()
}

#[tokio::test]
async fn a_remote_move_of_an_object_named_otherwise_keeps_its_local_id() {
    let s = seed().await;
    let app = &s.app;
    app.put_ics("alice", &s.privat, "x-file", &ev("u1", "Eins")).await;
    let base = stub("/cal/new.ics", ev("u1", "Eins")).await;
    let link = pull_link(app, "alice", "alice", &s.privat, &base, Some(("x-file", "u1", "/cal/old.ics"))).await;
    // the old href is gone and the new one carries the UID: trashed by the deletion, back by the pull
    let rep = round(app, &link, &base).await;
    assert_eq!((rep.pulled, rep.deleted_here, rep.refused), (1, 1, 0), "{rep:?}");
    assert_eq!(rows(app, "alice", &s.privat, &["u1"]).await, [row("x-file", "u1", false)]);
    let map: Vec<(String, String)> = crate::domain::remote::mapping(&app.state, &link).await.unwrap().into_iter().map(|m| (m.object_id, m.href)).collect();
    assert_eq!(map, [("x-file".to_string(), "/cal/new.ics".to_string())]);
    // and it stays settled: the next round finds nothing to do and nothing refused
    let rep = round(app, &link, &base).await;
    assert_eq!((rep.pulled, rep.refused), (0, 0), "{rep:?}");
}

#[tokio::test]
async fn a_pulled_uid_held_live_or_trashed_under_another_id_is_written_there() {
    let s = seed().await;
    let app = &s.app;
    // live, written by a CalDAV client under a name of its own, never mapped
    app.put_ics("alice", &s.privat, "client-live", &ev("u-live", "Lokal")).await;
    let base = stub("/cal/a.ics", ev("u-live", "Entfernt")).await;
    let link = pull_link(app, "alice", "alice", &s.privat, &base, None).await;
    let rep = round(app, &link, &base).await;
    assert_eq!((rep.pulled, rep.refused), (1, 0), "{rep:?}");
    assert_eq!(rows(app, "alice", &s.privat, &["u-live"]).await, [row("client-live", "u-live", false)]);
    assert!(stored(app, "alice", &s.privat, "client-live").await.unwrap().contains("SUMMARY:Entfernt"));
    // trashed: comes back under its id with the remote's content
    app.put_ics("alice", &s.arbeit, "client-trash", &ev("u-trash", "Lokal")).await;
    trash(app, "alice", &s.arbeit, "client-trash").await;
    let base = stub("/cal/b.ics", ev("u-trash", "Entfernt")).await;
    let link = pull_link(app, "alice", "alice", &s.arbeit, &base, None).await;
    let rep = round(app, &link, &base).await;
    assert_eq!((rep.pulled, rep.refused), (1, 0), "{rep:?}");
    assert_eq!(rows(app, "alice", &s.arbeit, &["u-trash"]).await, [row("client-trash", "u-trash", false)]);
    assert!(stored(app, "alice", &s.arbeit, "client-trash").await.unwrap().contains("SUMMARY:Entfernt"));
}

#[tokio::test]
async fn a_pull_into_a_group_calendar_takes_the_trashed_holders_id() {
    let s = seed().await;
    let app = &s.app;
    app.put_ics("group.familie", &s.familie, "g-file", &ev("u-g", "Alt")).await;
    trash(app, "group.familie", &s.familie, "g-file").await;
    let base = stub("/cal/g.ics", ev("u-g", "Neu")).await;
    let link = pull_link(app, "alice", "group.familie", &s.familie, &base, None).await;
    let rep = round(app, &link, &base).await;
    assert_eq!((rep.pulled, rep.refused), (1, 0), "{rep:?}");
    assert_eq!(rows(app, "group.familie", &s.familie, &["u-g"]).await, [row("g-file", "u-g", false)]);
}

// ---------- PractiCalUploader ----------

fn code(body: &str, id: &str) -> String {
    for tag in ["code", "pre"] {
        if let Some(at) = body.find(&format!("<{tag} id=\"{id}\">")) {
            let at = at + id.len() + tag.len() + 8;
            return body[at..at + body[at..].find(&format!("</{tag}>")).unwrap()].to_string();
        }
    }
    panic!("no {id}")
}

async fn device(c: &mut Client, owner: &str) -> String {
    let r = c.post_form("/settings/uploader", &[("name", "PractiCalUploader"), ("owner", owner)]).await;
    assert_eq!(r.location().as_deref(), Some("/settings#add-uploader-wait"), "{}", r.body);
    let toml = code(&c.get("/settings").await.body, "up-toml").replace("&#34;", "\"");
    toml.lines().find_map(|l| l.strip_prefix("token = \"")).map(|v| v.trim_end_matches('"').to_string()).unwrap()
}

fn up_ev(uid: &str, summary: &str) -> serde_json::Value {
    json!({ "uid": uid, "ics": vevent(uid, summary, "DTSTART:20261021T090000Z\nDTEND:20261021T100000Z") })
}

async fn upload(app: &TestApp, token: &str, events: Vec<serde_json::Value>) -> Resp {
    use base64ct::Encoding;
    let cals = json!([{ "key": "k", "name": "K", "window": { "start": "2026-07-01T00:00:00Z", "end": "2027-10-01T00:00:00Z" }, "events": events }]);
    let auth = format!("Basic {}", base64ct::Base64::encode_string(format!("alice:{token}").as_bytes()));
    let mut b = Client::for_router(app.router.clone());
    b.send(Method::PUT, "/api/uploader", &[("authorization", &auth), ("content-type", "application/json")], axum::body::Body::from(json!({ "calendars": cals }).to_string())).await
}

/// created, updated, unchanged, deleted of the upload's one calendar
fn counts(j: &serde_json::Value) -> [u64; 4] {
    ["created", "updated", "unchanged", "deleted"].map(|k| j["calendars"][0][k].as_u64().unwrap())
}

/// The uploader matches by UID in `owner`'s managed calendar: a client's object with an uploaded UID is updated under
/// its id (live), comes back under it (trashed), and goes to the trash when the device no longer sends its UID.
async fn uploader_matches_by_uid(owner: &str) {
    let app = TestApp::with(|c| c.uploader = true).await;
    app.user("alice", "Alice").await;
    app.group("team", "Team", &["alice"]).await;
    let mut c = app.login("alice").await;
    let token = device(&mut c, owner).await;
    let j = upload(&app, &token, vec![up_ev("keep@x", "K")]).await.ok().json();
    let k = j["calendars"][0]["calendar"].as_str().unwrap().to_string();
    app.put_ics(owner, &k, "y-file", &vevent("new@x", "Client", "DTSTART:20261021T090000Z\nDTEND:20261021T100000Z")).await;
    let j = upload(&app, &token, vec![up_ev("keep@x", "K"), up_ev("new@x", "Gerät")]).await.ok().json();
    assert_eq!(counts(&j), [0, 1, 1, 0], "{j}");
    assert_eq!(rows(&app, owner, &k, &["new@x"]).await, [row("y-file", "new@x", false)]);
    assert!(stored(&app, owner, &k, "y-file").await.unwrap().contains("SUMMARY:Gerät"));
    trash(&app, owner, &k, "y-file").await;
    let j = upload(&app, &token, vec![up_ev("keep@x", "K"), up_ev("new@x", "Gerät 2")]).await.ok().json();
    assert_eq!(counts(&j), [1, 0, 1, 0], "{j}");
    assert_eq!(rows(&app, owner, &k, &["new@x"]).await, [row("y-file", "new@x", false)]);
    // no longer sent: the object holding the UID goes, whatever its name
    let j = upload(&app, &token, vec![up_ev("keep@x", "K")]).await.ok().json();
    assert_eq!(counts(&j), [0, 0, 1, 1], "{j}");
    assert_eq!(rows(&app, owner, &k, &["new@x", "keep@x"]).await, [row("keep@x", "keep@x", false), row("y-file", "new@x", true)]);
}

#[tokio::test]
async fn the_uploader_matches_by_uid_in_an_own_calendar() {
    uploader_matches_by_uid("alice").await;
}

#[tokio::test]
async fn the_uploader_matches_by_uid_in_a_group_calendar() {
    uploader_matches_by_uid("team").await;
}

/// A new UID whose plain id a client's object of ANOTHER UID holds: the new one gets a free id. Overwriting that id
/// lost the client's event (and, when its UID was not sent, trashed the fresh write in the same upload); two UIDs
/// mapped onto one id kept only the last.
#[tokio::test]
async fn the_uploader_never_writes_two_uids_under_one_id() {
    let app = TestApp::with(|c| c.uploader = true).await;
    app.user("alice", "Alice").await;
    let mut c = app.login("alice").await;
    let token = device(&mut c, "alice").await;
    let j = upload(&app, &token, vec![up_ev("keep@x", "K")]).await.ok().json();
    let k = j["calendars"][0]["calendar"].as_str().unwrap().to_string();
    // the device sends UID "abc", a client holds id "abc" with UID v@x, which the device does not send
    app.put_ics("alice", &k, "abc", &vevent("v@x", "Client", "DTSTART:20261021T090000Z
DTEND:20261021T100000Z")).await;
    let j = upload(&app, &token, vec![up_ev("keep@x", "K"), up_ev("abc", "Gerät")]).await.ok().json();
    assert_eq!(counts(&j), [1, 0, 1, 1], "{j}");
    let r = rows(&app, "alice", &k, &["abc", "v@x"]).await;
    assert!(r.contains(&row("abc", "v@x", true)), "the client's object goes, as its UID is not sent: {r:?}");
    let new: Vec<_> = r.iter().filter(|x| x.1 == "abc").collect();
    assert!(new.len() == 1 && new[0].0 != "abc" && !new[0].2, "the device's event lives under a free id: {r:?}");
    assert!(stored(&app, "alice", &k, &new[0].0).await.unwrap().contains("SUMMARY:Gerät"));
}

/// The same with both UIDs sent: each keeps its own object.
#[tokio::test]
async fn the_uploader_keeps_two_uids_apart_when_both_are_sent() {
    let app = TestApp::with(|c| c.uploader = true).await;
    app.user("alice", "Alice").await;
    let mut c = app.login("alice").await;
    let token2 = device(&mut c, "alice").await;
    let j = upload(&app, &token2, vec![up_ev("keep@x", "K")]).await.ok().json();
    let k2 = j["calendars"][0]["calendar"].as_str().unwrap().to_string();
    app.put_ics("alice", &k2, "abc", &vevent("v@x", "Client", "DTSTART:20261021T090000Z\nDTEND:20261021T100000Z")).await;
    let j = upload(&app, &token2, vec![up_ev("keep@x", "K"), up_ev("v@x", "V Gerät"), up_ev("abc", "ABC Gerät")]).await.ok().json();
    assert_eq!(counts(&j), [1, 1, 1, 0], "{j}");
    let r = rows(&app, "alice", &k2, &["abc", "v@x"]).await;
    assert_eq!(r.len(), 2, "{r:?}");
    assert!(r.iter().all(|x| !x.2), "{r:?}");
    assert!(stored(&app, "alice", &k2, "abc").await.unwrap().contains("SUMMARY:V Gerät"));
    let other = &r.iter().find(|x| x.1 == "abc").unwrap().0;
    assert!(stored(&app, "alice", &k2, other).await.unwrap().contains("SUMMARY:ABC Gerät"));
}

// ---------- .ics import ----------

#[tokio::test]
async fn an_import_brings_a_trashed_object_back_under_its_name() {
    let s = seed().await;
    let app = &s.app;
    let mut c = app.login("alice").await;
    app.put_ics("alice", &s.privat, "client-x", &ev("u-tr", "Alt")).await;
    trash(app, "alice", &s.privat, "client-x").await;
    let file = ics("BEGIN:VEVENT\nUID:u-other\nDTSTAMP:20260901T000000Z\nSUMMARY:Andere\nDTSTART:20261024T160000Z\nDTEND:20261024T170000Z\nEND:VEVENT\nBEGIN:VEVENT\nUID:u-tr\nDTSTAMP:20260901T000000Z\nSUMMARY:Neu\nDTSTART:20261023T160000Z\nDTEND:20261023T170000Z\nEND:VEVENT");
    let r = c.post_raw(&format!("/settings/import/calendars/alice/{}", s.privat), &file).await;
    assert_eq!(r.ok().json(), json!({ "imported": 2 }));
    assert_eq!(rows(app, "alice", &s.privat, &["u-tr", "u-other"]).await, [row("client-x", "u-tr", false), row("u-other", "u-other", false)]);
    assert!(stored(app, "alice", &s.privat, "client-x").await.unwrap().contains("SUMMARY:Neu"));
}

/// The UID in the second chunk: the first chunk is committed before, so a refusal there left half an import.
#[tokio::test]
async fn an_import_with_a_trashed_uid_in_a_later_chunk_is_whole() {
    let s = seed().await;
    let app = &s.app;
    app.put_ics("group.familie", &s.familie, "X", &ev("U", "v1")).await;
    trash(app, "group.familie", &s.familie, "X").await;
    let mut body = String::new();
    for i in 0..crate::domain::transfer::IMPORT_CHUNK {
        body.push_str(&format!("BEGIN:VEVENT\nUID:n{i}\nDTSTAMP:20260901T000000Z\nSUMMARY:n\nDTSTART:20261020T090000Z\nDTEND:20261020T100000Z\nEND:VEVENT\n"));
    }
    body.push_str("BEGIN:VEVENT\nUID:U\nDTSTAMP:20260901T000000Z\nSUMMARY:imp\nDTSTART:20261020T090000Z\nDTEND:20261020T100000Z\nEND:VEVENT");
    // a member imports into the group's calendar
    let alice = app.principal("alice").await;
    let r = crate::domain::transfer::import_calendar(&app.state, &alice, "group.familie", &s.familie, ics(&body).as_bytes()).await.unwrap();
    assert_eq!(r, (crate::domain::transfer::IMPORT_CHUNK + 1, 0, 0, 0));
    assert_eq!(rows(app, "group.familie", &s.familie, &["U"]).await, [row("X", "U", false)]);
}

#[tokio::test]
async fn an_import_through_a_share_never_revives_the_owners_trash() {
    let w = seed_shared().await;
    let app = &w.s.app;
    app.put_ics("bob", &w.team, "client-y", &ev("u-sh", "Alt")).await;
    trash(app, "bob", &w.team, "client-y").await;
    let mut erin = app.login("erin").await;
    let r = erin.post_raw(&format!("/settings/import/calendars/group.team/{}", w.team_copy), &ev("u-sh", "Neu")).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    // the store decides what becomes of the UID (a share write onto a trashed UID is refused and counted); the owner's trashed object stays trashed
    assert!(stored(app, "bob", &w.team, "client-y").await.is_none(), "{:?}", rows(app, "bob", &w.team, &["u-sh"]).await);
}

// ---------- move between calendars ----------

#[tokio::test]
async fn a_sharee_moving_between_two_calendars_of_one_owner_keeps_the_owners_reminders() {
    let w = seed_shared().await;
    let app = &w.s.app;
    let team2 = app.calendar("bob", "Team2", "#ff9500", &["VEVENT", "VTODO"]).await;
    let mut bob = app.login("bob").await;
    assert_eq!(bob.post_form(&format!("/settings/calendars/bob/{team2}/share"), &[("sharee", "group.team"), ("access", "write")]).await.status, StatusCode::SEE_OTHER);
    let o = app.principal("bob").await;
    let a = crate::domain::collections::ensure_calendar(&app.state, &o, "bob", &team2, crate::state::Need::Own).await.unwrap();
    let copy2 = app.state.collections().calendar_shares(&a).await.unwrap().into_iter().find(|x| x.sharee == "group.team").unwrap().name;
    assert!(stored(app, "bob", &w.team, "plan").await.unwrap().contains("Bobalarm"));
    let mut erin = app.login("erin").await;
    let path = format!("/api/events/group.team/{}/plan", w.team_copy);
    let mut d = erin.get_json(&path).await.ok().json();
    (d["principal"], d["cal_id"], d["timezone"]) = (json!("group.team"), json!(copy2), json!(null));
    let id = erin.json(Method::PUT, &path, d).await.ok().json()["id"].as_str().unwrap().to_string();
    assert!(stored(app, "bob", &w.team, "plan").await.is_none(), "source gone");
    let moved = stored(app, "bob", &team2, &id).await.expect("moved into bob's Team2");
    assert!(moved.contains("Bobalarm"), "{moved}");
    // into erin's own calendar the reminders stay bob's: none go along
    let mine = app.calendar("erin", "Eigen", "#000000", &["VEVENT"]).await;
    let path = format!("/api/events/group.team/{copy2}/{id}");
    let mut d = erin.get_json(&path).await.ok().json();
    (d["principal"], d["cal_id"], d["timezone"]) = (json!("erin"), json!(mine), json!(null));
    let id = erin.json(Method::PUT, &path, d).await.ok().json()["id"].as_str().unwrap().to_string();
    assert!(!stored(app, "erin", &mine, &id).await.unwrap().contains("Bobalarm"));
}

#[tokio::test]
async fn a_move_into_a_calendar_holding_the_uid_in_its_trash_takes_that_name() {
    let s = seed().await;
    let app = &s.app;
    app.put_ics("alice", &s.arbeit, "client-z", &ev("u-mv", "Alt")).await;
    trash(app, "alice", &s.arbeit, "client-z").await;
    app.put_ics("alice", &s.privat, "u-mv", &ev("u-mv", "Termin")).await;
    let mut c = app.login("alice").await;
    let path = format!("/api/events/alice/{}/u-mv", s.privat);
    let mut d = c.get_json(&path).await.ok().json();
    (d["cal_id"], d["timezone"]) = (json!(s.arbeit), json!(null));
    let r = c.json(Method::PUT, &path, d).await;
    assert_eq!(r.ok().json()["id"], "client-z");
    assert_eq!(rows(app, "alice", &s.arbeit, &["u-mv"]).await, [row("client-z", "u-mv", false)]);
    assert!(stored(app, "alice", &s.arbeit, "client-z").await.unwrap().contains("SUMMARY:Termin"));
    assert!(stored(app, "alice", &s.privat, "u-mv").await.is_none());
}

/// Both parts of a split are stored before the owner's reminders are carried: a failure of that last step is logged,
/// not answered as an error the editor would take for "nothing saved".
#[tokio::test]
async fn a_split_through_a_share_succeeds_when_carrying_the_reminders_fails() {
    let w = seed_shared().await;
    let app = &w.s.app;
    let series = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//t//EN\r\nBEGIN:VEVENT\r\nUID:jour\r\nDTSTAMP:20261001T000000Z\r\nSUMMARY:Jour fixe\r\nDTSTART:20261005T080000Z\r\nDTEND:20261005T090000Z\r\nRRULE:FREQ=WEEKLY;COUNT=4\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:Bobs Erinnerung\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    app.put_ics("bob", &w.team, "jour", series).await;
    // only the carry onto the new part (another id, with bob's reminder) fails
    for sql in ["CREATE TRIGGER no_carry_i BEFORE INSERT ON calendarobjects WHEN NEW.id != 'jour' AND NEW.ics LIKE '%Bobs Erinnerung%' BEGIN SELECT RAISE(ABORT, 'injected'); END", "CREATE TRIGGER no_carry_u BEFORE UPDATE ON calendarobjects WHEN NEW.id != 'jour' AND NEW.ics LIKE '%Bobs Erinnerung%' BEGIN SELECT RAISE(ABORT, 'injected'); END"] {
        sqlx::query(sql).execute(&app.state.db).await.unwrap();
    }
    let mut erin = app.login("erin").await;
    let path = format!("/api/events/group.team/{}/jour", w.team_copy);
    let mut f = erin.get_json(&format!("{path}?at=2026-10-19T10:00:00&following=true")).await.ok().json();
    (f["summary"], f["principal"], f["cal_id"], f["timezone"]) = (json!("Jour fixe neu"), json!("group.team"), json!(w.team_copy), json!(null));
    let r = erin.json(Method::PUT, &path, f).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let objs = app.state.raw().calendars.get_objects("bob", &w.team).await.unwrap();
    assert!(objs.iter().any(|(id, o)| id != "jour" && o.get_ics().contains("Jour fixe neu")), "the new part is stored");
}

/// The editor's move of `path` into `(principal, cal_id)` as last read; `confirm_alarms` for a share target.
async fn move_to(c: &mut Client, path: &str, principal: &str, cal_id: &str) -> Resp {
    let mut d = c.get_json(path).await.ok().json();
    (d["principal"], d["cal_id"], d["timezone"], d["confirm_alarms"]) = (json!(principal), json!(cal_id), json!(null), json!(true));
    c.json(Method::PUT, path, d).await
}

/// (deleted_at of every row of `owner/cal` with one of `uids`, the calendar's synctoken): what a refused move must leave
/// exactly as it was.
async fn state_of(app: &TestApp, owner: &str, cal: &str, uids: &[&str]) -> (Vec<(String, String, Option<String>)>, i64) {
    let v: Vec<(String, String, Option<String>)> = sqlx::query_as("SELECT id, uid, deleted_at FROM calendarobjects WHERE principal = ? AND cal_id = ? ORDER BY id").bind(owner).bind(cal).fetch_all(&app.state.db).await.unwrap();
    (v.into_iter().filter(|r| uids.contains(&r.1.as_str())).collect(), app.state.raw().calendars.get_calendar(owner, cal, true).await.unwrap().synctoken)
}

/// A move whose source changed after its version check, before its delete (another client's write, held there by
/// `testkit::SyncGate`): refused (409) with nothing written to the target — no copy, no trash entry holding the UID
/// (through a share that would refuse the retry), a trashed holder of the UID untouched (its deletion time too), the
/// target's synctoken where it was — and a retry after a reload moves it. Own calendars, a group calendar, a share to
/// a calendar of the same owner, a share to the sharee's own calendar, an own target whose trash holds the UID.
#[tokio::test]
async fn a_move_refused_after_its_check_writes_nothing() {
    let w = seed_shared().await;
    let app = &w.s.app;
    let team2 = app.calendar("bob", "Team2", "#ff9500", &["VEVENT", "VTODO"]).await;
    let mut bob = app.login("bob").await;
    assert_eq!(bob.post_form(&format!("/settings/calendars/bob/{team2}/share"), &[("sharee", "group.team"), ("access", "write")]).await.status, StatusCode::SEE_OTHER);
    let o = app.principal("bob").await;
    let a = crate::domain::collections::ensure_calendar(&app.state, &o, "bob", &team2, crate::state::Need::Own).await.unwrap();
    let team2_copy = app.state.collections().calendar_shares(&a).await.unwrap().into_iter().find(|x| x.sharee == "group.team").unwrap().name;
    let erins = app.calendar("erin", "Eigen", "#000000", &["VEVENT"]).await;
    // alice's Arbeit holds the UID u-held in its trash under another name
    app.put_ics("alice", &w.s.arbeit, "client-h", &ev("u-held", "Alt")).await;
    trash(app, "alice", &w.s.arbeit, "client-h").await;
    let gate = crate::testkit::SyncGate::on(&app.state.db).await;
    let cases: [(&str, &str, (&str, &str), (&str, &str, &str), (&str, &str, &str)); 5] = [
        // (who, uid, source (owner, cal), (path principal, path cal, target principal), (target owner, target cal, target path cal))
        ("alice", "u-own", ("alice", &w.s.privat), ("alice", &w.s.privat, "alice"), ("alice", &w.s.arbeit, &w.s.arbeit)),
        ("alice", "u-grp", ("alice", &w.s.privat), ("alice", &w.s.privat, "group.familie"), ("group.familie", &w.s.familie, &w.s.familie)),
        ("erin", "u-sh2", ("bob", &w.team), ("group.team", &w.team_copy, "group.team"), ("bob", &team2, &team2_copy)),
        ("erin", "u-mine", ("bob", &w.team), ("group.team", &w.team_copy, "erin"), ("erin", &erins, &erins)),
        ("alice", "u-held", ("alice", &w.s.privat), ("alice", &w.s.privat, "alice"), ("alice", &w.s.arbeit, &w.s.arbeit)),
    ];
    for (who, uid, (so, sc), (pp, pc, tp), (to, tc, tpc)) in cases {
        app.put_ics(so, sc, uid, &ev(uid, "Original")).await;
        let before = state_of(app, to, tc, &[uid]).await;
        let mut c = app.login(who).await;
        let path = format!("/api/events/{pp}/{pc}/{uid}");
        let mut d = c.get_json(&path).await.ok().json();
        (d["principal"], d["cal_id"], d["timezone"], d["confirm_alarms"]) = (json!(tp), json!(tpc), json!(null), json!(true));
        // the other client writes once the move has read the source, before the move's first write transaction
        let r = gate.write_between(|s| s.contains("FROM calendarobjects"), |s| s.starts_with("BEGIN"), c.json(Method::PUT, &path, d), app.put_ics(so, sc, uid, &ev(uid, "Anderswo"))).await;
        assert_eq!((r.status, r.body.as_str()), (StatusCode::CONFLICT, "Der Termin wurde anderswo geändert – bitte neu laden."), "{uid}");
        assert!(stored(app, so, sc, uid).await.expect("source live").contains("SUMMARY:Anderswo"), "{uid}");
        assert_eq!(state_of(app, to, tc, &[uid]).await, before, "{uid}: the target exactly as before");
        // reloaded and moved again
        let r = move_to(&mut c, &path, tp, tpc).await;
        assert_eq!(r.status, StatusCode::OK, "{uid} retry: {}", r.body);
        let id = r.json()["id"].as_str().unwrap().to_string();
        assert!(stored(app, so, sc, uid).await.is_none(), "{uid}: the source went");
        assert!(stored(app, to, tc, &id).await.unwrap().contains("SUMMARY:Anderswo"), "{uid}");
    }
}

/// A move never writes over another UID's object that happens to carry the moved UID as its name — live, trashed, or one
/// the store cannot parse: the copy takes a free name, the other object stays.
#[tokio::test]
async fn a_move_never_writes_over_an_object_of_another_uid() {
    let s = seed().await;
    let app = &s.app;
    let mut c = app.login("alice").await;
    for (name, how) in [("u-live", "live"), ("u-trash", "trashed"), ("u-broken", "broken")] {
        app.put_ics("alice", &s.arbeit, name, &ev("fremd", "Fremd")).await;
        let fremd_uid = format!("fremd-{name}");
        sqlx::query("UPDATE calendarobjects SET uid = ?, ics = replace(ics, 'UID:fremd', ?) WHERE principal = 'alice' AND cal_id = ? AND id = ?").bind(&fremd_uid).bind(format!("UID:{fremd_uid}")).bind(&s.arbeit).bind(name).execute(&app.state.db).await.unwrap();
        match how {
            "trashed" => trash(app, "alice", &s.arbeit, name).await,
            "broken" => {
                sqlx::query("UPDATE calendarobjects SET ics = 'BEGIN:VCALENDAR' WHERE principal = 'alice' AND cal_id = ? AND id = ?").bind(&s.arbeit).bind(name).execute(&app.state.db).await.unwrap();
            }
            _ => {}
        }
        let other: Option<(String, Option<String>)> = sqlx::query_as("SELECT ics, deleted_at FROM calendarobjects WHERE principal = 'alice' AND cal_id = ? AND id = ?").bind(&s.arbeit).bind(name).fetch_optional(&app.state.db).await.unwrap();
        app.put_ics("alice", &s.privat, name, &ev(name, "Wandert")).await;
        let r = move_to(&mut c, &format!("/api/events/alice/{}/{name}", s.privat), "alice", &s.arbeit).await;
        assert_eq!(r.status, StatusCode::OK, "{how}: {}", r.body);
        let id = r.json()["id"].as_str().unwrap().to_string();
        assert_ne!(id, name, "{how}: a free name");
        assert!(stored(app, "alice", &s.arbeit, &id).await.unwrap().contains("SUMMARY:Wandert"), "{how}");
        let after: Option<(String, Option<String>)> = sqlx::query_as("SELECT ics, deleted_at FROM calendarobjects WHERE principal = 'alice' AND cal_id = ? AND id = ?").bind(&s.arbeit).bind(name).fetch_optional(&app.state.db).await.unwrap();
        assert_eq!(after, other, "{how}: the other object as it was");
    }
}

/// A series of bob's: master with his reminder, an override (19 Oct) with a reminder of its own, one (26 Oct) without.
fn series_with_override_alarms(uid: &str) -> String {
    ics(&format!("BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20261001T000000Z\nSUMMARY:Kurs\nDTSTART;TZID=Europe/Berlin:20261005T100000\nDTEND;TZID=Europe/Berlin:20261005T110000\nRRULE:FREQ=WEEKLY;COUNT=6\nBEGIN:VALARM\nACTION:DISPLAY\nDESCRIPTION:Masteralarm\nTRIGGER:-PT15M\nEND:VALARM\nEND:VEVENT\nBEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20261001T000000Z\nRECURRENCE-ID;TZID=Europe/Berlin:20261019T100000\nSUMMARY:Kurs Sonder\nDTSTART;TZID=Europe/Berlin:20261019T100000\nDTEND;TZID=Europe/Berlin:20261019T110000\nBEGIN:VALARM\nACTION:DISPLAY\nDESCRIPTION:Sonderalarm\nTRIGGER:-PT1H\nEND:VALARM\nEND:VEVENT\nBEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20261001T000000Z\nRECURRENCE-ID:20261026T090000Z\nSUMMARY:Kurs ohne\nDTSTART;TZID=Europe/Berlin:20261026T100000\nDTEND;TZID=Europe/Berlin:20261026T110000\nEND:VEVENT"))
}

/// The reminders (DESCRIPTION) of each component of `ics`: "master" or the override's SUMMARY → its alarms.
fn alarms_by_component(ics: &str) -> Vec<String> {
    let obj = rustical_ical::CalendarObject::import(ics, None).unwrap();
    let caldata::CalendarInnerData::Event(main, ov) = obj.get_inner().get_inner() else { panic!("an event") };
    let of = |e: &caldata::IcalEvent| e.alarms.iter().map(|a| crate::domain::ical::prop(a, "DESCRIPTION").map(|p| p.value.clone()).unwrap_or_default()).collect::<Vec<_>>().join(",");
    std::iter::once(format!("master: {}", of(main))).chain(ov.iter().map(|o| format!("{}: {}", crate::domain::ical::text(o, "SUMMARY").unwrap_or_default(), of(o)))).collect()
}

/// A sharee's move between two calendars of one owner, and its split of a series ("this and following", also with
/// the time changed: the overrides' RECURRENCE-IDs move along), keep the owner's reminders of every component — the
/// master's and each override's (an override without one stays without).
#[tokio::test]
async fn a_sharees_move_and_split_keep_the_owners_reminders_of_overrides() {
    let w = seed_shared().await;
    let app = &w.s.app;
    let team2 = app.calendar("bob", "Team2", "#ff9500", &["VEVENT", "VTODO"]).await;
    let mut bob = app.login("bob").await;
    assert_eq!(bob.post_form(&format!("/settings/calendars/bob/{team2}/share"), &[("sharee", "group.team"), ("access", "write")]).await.status, StatusCode::SEE_OTHER);
    let o = app.principal("bob").await;
    let a = crate::domain::collections::ensure_calendar(&app.state, &o, "bob", &team2, crate::state::Need::Own).await.unwrap();
    let copy2 = app.state.collections().calendar_shares(&a).await.unwrap().into_iter().find(|x| x.sharee == "group.team").unwrap().name;
    let all = ["master: Masteralarm", "Kurs Sonder: Sonderalarm", "Kurs ohne: "];
    let mut erin = app.login("erin").await;
    // the move
    app.put_ics("bob", &w.team, "mv", &series_with_override_alarms("mv")).await;
    let r = move_to(&mut erin, &format!("/api/events/group.team/{}/mv", w.team_copy), "group.team", &copy2).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let id = r.json()["id"].as_str().unwrap().to_string();
    assert_eq!(alarms_by_component(&stored(app, "bob", &team2, &id).await.unwrap()), all);
    // the move with the series an hour later: the overrides' RECURRENCE-IDs follow
    app.put_ics("bob", &w.team, "mv2", &series_with_override_alarms("mv2")).await;
    let path = format!("/api/events/group.team/{}/mv2", w.team_copy);
    let mut d = erin.get_json(&path).await.ok().json();
    (d["principal"], d["cal_id"], d["timezone"], d["confirm_alarms"], d["start"], d["end"]) = (json!("group.team"), json!(copy2), json!(null), json!(true), json!("2026-10-05T11:00:00"), json!("2026-10-05T12:00:00"));
    let r = erin.json(Method::PUT, &path, d).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let id = r.json()["id"].as_str().unwrap().to_string();
    assert_eq!(alarms_by_component(&stored(app, "bob", &team2, &id).await.unwrap()), all);
    // the split from 12 Oct: title only, and with the time an hour later
    for (uid, start) in [("sp", None), ("sp2", Some("2026-10-12T11:00:00"))] {
        app.put_ics("bob", &w.team, uid, &series_with_override_alarms(uid)).await;
        let path = format!("/api/events/group.team/{}/{uid}", w.team_copy);
        let mut f = erin.get_json(&format!("{path}?at=2026-10-12T10:00:00&following=true")).await.ok().json();
        (f["summary"], f["timezone"], f["confirm_alarms"]) = (json!("Kurs neu"), json!(null), json!(true));
        if let Some(s) = start {
            (f["start"], f["end"]) = (json!(s), json!(s.replace("T11", "T12")));
        }
        let r = erin.json(Method::PUT, &path, f).await;
        assert_eq!(r.status, StatusCode::OK, "{uid}: {}", r.body);
        let objs = app.state.raw().calendars.get_objects("bob", &w.team).await.unwrap();
        let (_, new) = objs.iter().find(|(id, o)| !["mv", "mv2", "sp", "sp2", "plan", "busy", "gone", "todo", "erledigt", "geheim"].contains(&id.as_str()) && o.get_ics().contains("Kurs neu")).expect("the new part");
        assert_eq!(alarms_by_component(&new.get_ics()), all, "{uid}:\n{}", new.get_ics());
        // the old part keeps its master's reminder and no override
        assert_eq!(alarms_by_component(&stored(app, "bob", &w.team, uid).await.unwrap()), ["master: Masteralarm"], "{uid}");
        app.state.raw().calendars.delete_object("bob", &w.team, objs.iter().find(|(_, o)| o.get_ics().contains("Kurs neu")).unwrap().0.as_str(), false).await.unwrap();
    }
}

/// Fails on the code before: a sharee's move of an Outlook series with an override (its master kept in Outlook's zone,
/// `ical::stabilize`) was refused (400, the merge read the master without its VTIMEZONE), and a series with a
/// THISANDFUTURE override arrived with a one-off override (RANGE dropped). Now both move, unchanged and an hour later,
/// with the owner's reminders on every component (`carry_owner_alarms`) and the override's RANGE.
#[tokio::test]
async fn a_sharees_move_of_an_outlook_or_this_and_future_series_keeps_it_whole() {
    let w = seed_shared().await;
    let app = &w.s.app;
    let team2 = app.calendar("bob", "Team2", "#ff9500", &["VEVENT", "VTODO"]).await;
    let mut bob = app.login("bob").await;
    assert_eq!(bob.post_form(&format!("/settings/calendars/bob/{team2}/share"), &[("sharee", "group.team"), ("access", "write")]).await.status, StatusCode::SEE_OTHER);
    let o = app.principal("bob").await;
    let a = crate::domain::collections::ensure_calendar(&app.state, &o, "bob", &team2, crate::state::Need::Own).await.unwrap();
    let copy2 = app.state.collections().calendar_shares(&a).await.unwrap().into_iter().find(|x| x.sharee == "group.team").unwrap().name;
    let mut erin = app.login("erin").await;
    let tf = |uid: &str| ics(&format!("BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20260901T000000Z\nSUMMARY:Kurs\nDTSTART;TZID=Europe/Berlin:20261005T090000\nDTEND;TZID=Europe/Berlin:20261005T100000\nRRULE:FREQ=WEEKLY;COUNT=5\nBEGIN:VALARM\nACTION:DISPLAY\nDESCRIPTION:Masteralarm\nTRIGGER:-PT15M\nEND:VALARM\nEND:VEVENT\nBEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20260901T000000Z\nSUMMARY:Kurs neu\nRECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Berlin:20261012T090000\nDTSTART;TZID=Europe/Berlin:20261012T110000\nDTEND;TZID=Europe/Berlin:20261012T123000\nBEGIN:VALARM\nACTION:DISPLAY\nDESCRIPTION:Ab-jetzt-Alarm\nTRIGGER:-PT1H\nEND:VALARM\nEND:VEVENT"));
    // (uid, object, start an hour later, the series' first start)
    for (uid, text, later) in [("o1", super::interop::outlook_series("o1", true), None), ("o2", super::interop::outlook_series("o2", true), Some("2026-10-22T11:00:00")), ("t1", tf("t1"), None), ("t2", tf("t2"), Some("2026-10-05T10:00:00"))] {
        app.put_ics("bob", &w.team, uid, &text).await;
        let want = alarms_by_component(&stored(app, "bob", &w.team, uid).await.unwrap());
        let path = format!("/api/events/group.team/{}/{uid}", w.team_copy);
        let mut d = erin.get_json(&path).await.ok().json();
        (d["principal"], d["cal_id"], d["timezone"], d["confirm_alarms"]) = (json!("group.team"), json!(copy2), json!(null), json!(true));
        if let Some(s) = later {
            (d["start"], d["end"]) = (json!(s), json!(s.replace("T11:", "T12:").replace("T10:", "T11:")));
        }
        let r = erin.json(Method::PUT, &path, d).await;
        assert_eq!(r.status, StatusCode::OK, "{uid}: {}", r.body);
        let id = r.json()["id"].as_str().unwrap().to_string();
        let got = stored(app, "bob", &team2, &id).await.unwrap();
        assert_eq!(alarms_by_component(&got), want, "{uid}:\n{got}");
        if uid.starts_with('t') {
            assert!(got.contains("RANGE=THISANDFUTURE"), "{uid}: {got}");
        }
    }
    // what the views show of the moved ones: the override in place, the THISANDFUTURE part shifted and titled by it
    let w2 = bob.get_json("/api/events?start=2026-10-01&end=2026-11-14").await.ok().json();
    let mut shown: Vec<String> = w2.as_array().unwrap().iter().filter(|i| i["cal_id"] == team2.as_str()).map(|i| format!("{} {}", i["start"].as_str().unwrap(), i["summary"].as_str().unwrap())).collect();
    shown.sort();
    assert_eq!(shown, [
        "2026-10-05T09:00:00 Kurs", "2026-10-05T10:00:00 Kurs", "2026-10-12T11:00:00 Kurs neu", "2026-10-12T11:00:00 Kurs neu", "2026-10-19T11:00:00 Kurs neu", "2026-10-19T11:00:00 Kurs neu",
        "2026-10-22T10:00:00 Jour", "2026-10-22T11:00:00 Jour", "2026-10-26T11:00:00 Kurs neu", "2026-10-26T11:00:00 Kurs neu", "2026-10-29T14:00:00 Sonder", "2026-10-29T14:00:00 Sonder",
        "2026-11-02T11:00:00 Kurs neu", "2026-11-02T11:00:00 Kurs neu", "2026-11-05T10:00:00 Jour", "2026-11-05T11:00:00 Jour", "2026-11-12T10:00:00 Jour", "2026-11-12T11:00:00 Jour",
    ]);
    // a writer in London moving the Outlook series an hour later (its 10:00 Berlin is 09:00 there): the override's
    // reminder found under its RECURRENCE-ID read in Outlook's zone (`ical::tzid_zone`; before: lost, on v0.37.0 refused)
    app.put_ics("bob", &w.team, "o3", &super::interop::outlook_series("o3", true)).await;
    let want = alarms_by_component(&stored(app, "bob", &w.team, "o3").await.unwrap());
    let path = format!("/api/events/group.team/{}/o3", w.team_copy);
    let mut d = erin.get_json(&path).await.ok().json();
    (d["principal"], d["cal_id"], d["timezone"], d["confirm_alarms"], d["start"], d["end"]) = (json!("group.team"), json!(copy2), json!("Europe/London"), json!(true), json!("2026-10-22T10:00:00"), json!("2026-10-22T11:00:00"));
    let r = erin.json(Method::PUT, &path, d).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let id = r.json()["id"].as_str().unwrap().to_string();
    assert_eq!(alarms_by_component(&stored(app, "bob", &team2, &id).await.unwrap()), want);
}

/// Fails on the code before: a contact import took only the live cards' names as taken, so a card whose UID was the
/// name of a trashed card of another UID overwrote that one. Now the trash bin's names are taken (as the calendar
/// import and the contact move do); a trashed card of the same UID comes back as the imported one in an own book;
/// through a share the owner's trash stays untouched.
#[tokio::test]
async fn a_contact_import_spares_a_trashed_card() {
    let w = seed_shared().await;
    let app = &w.s.app;
    let vcf = |uid: &str, fn_: &str| format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:{uid}\r\nFN:{fn_}\r\nN:;{fn_};;;\r\nEND:VCARD\r\n");
    let row = |owner: &'static str, ab: String, id: &'static str| async move { sqlx::query_as::<_, (String, Option<String>)>("SELECT vcf, deleted_at FROM addressobjects WHERE principal = ? AND addressbook_id = ? AND id = ?").bind(owner).bind(ab).bind(id).fetch_optional(&app.state.db).await.unwrap() };
    let by_uid = |owner: &'static str, ab: String, uid: &'static str| async move {
        let v: Vec<(String, String, bool)> = sqlx::query_as("SELECT id, vcf, deleted_at IS NOT NULL FROM addressobjects WHERE principal = ? AND addressbook_id = ? ORDER BY id").bind(owner).bind(ab).fetch_all(&app.state.db).await.unwrap();
        v.into_iter().filter(|(_, v, _)| v.contains(&format!("UID:{uid}\r\n"))).map(|(id, _, t)| (id, t)).collect::<Vec<_>>()
    };
    // alice's own book: "k1" trashed holds another UID, "k2" trashed holds the same UID
    for (id, uid) in [("k1", "fremd"), ("k2", "k2")] {
        app.put_vcf("alice", &w.s.freunde, id, &vcf(uid, "Alt")).await;
        let own = app.state.collections().own_addressbook("alice", &w.s.freunde, false).await.unwrap().0;
        app.state.collections().delete_address_object(&own, id, None).await.unwrap();
    }
    let held = row("alice", w.s.freunde.clone(), "k1").await;
    let mut alice = app.login("alice").await;
    let r = alice.post_raw(&format!("/settings/import/addressbooks/alice/{}", w.s.freunde), &format!("{}{}", vcf("k1", "Neu eins"), vcf("k2", "Neu zwei"))).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(row("alice", w.s.freunde.clone(), "k1").await, held, "the trashed card of another UID as it was");
    let k1 = by_uid("alice", w.s.freunde.clone(), "k1").await;
    assert!(k1.len() == 1 && k1[0].0 != "k1" && !k1[0].1, "k1 under a free name: {k1:?}");
    assert_eq!(by_uid("alice", w.s.freunde.clone(), "k2").await, [("k2".to_string(), false)], "the trashed card of the same UID back as the imported one");
    // through a share: bob's trash holds "s1" (another UID) and "s2" (the same UID); both stay as they were
    let own = app.state.collections().own_addressbook("bob", &w.team_ab, false).await.unwrap().0;
    for (id, uid) in [("s1", "fremd"), ("s2", "s2")] {
        app.put_vcf("bob", &w.team_ab, id, &vcf(uid, "Alt")).await;
        app.state.collections().delete_address_object(&own, id, None).await.unwrap();
    }
    let held = (row("bob", w.team_ab.clone(), "s1").await, row("bob", w.team_ab.clone(), "s2").await);
    let mut erin = app.login("erin").await;
    let r = erin.post_raw(&format!("/settings/import/addressbooks/group.team/{}", w.team_ab_copy), &format!("{}{}", vcf("s1", "Neu eins"), vcf("s2", "Neu zwei"))).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!((row("bob", w.team_ab.clone(), "s1").await, row("bob", w.team_ab.clone(), "s2").await), held, "the owner's trash untouched");
    for uid in ["s1", "s2"] {
        assert!(by_uid("bob", w.team_ab.clone(), uid).await.iter().any(|(id, t)| id != uid && !t), "{uid}: imported under a free name");
    }
}

/// A sharee moved an owner's event out of the shared calendar (into the owner's trash) and moves it back: refused —
/// a share never revives the owner's trash — with the reason, whether the object's name is its UID or not.
#[tokio::test]
async fn a_sharees_move_back_onto_the_owners_trash_says_why() {
    let w = seed_shared().await;
    let app = &w.s.app;
    app.put_ics("bob", &w.team, "named.ics", &ev("other-uid", "Anders benannt")).await;
    let mine = app.calendar("erin", "Eigen", "#000000", &["VEVENT"]).await;
    let mut erin = app.login("erin").await;
    for src in ["plan", "named.ics"] {
        let r = move_to(&mut erin, &format!("/api/events/group.team/{}/{src}", w.team_copy), "erin", &mine).await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.body);
        let id = r.json()["id"].as_str().unwrap().to_string();
        let before = app.state.raw().calendars.get_calendar("erin", &mine, true).await.unwrap().synctoken;
        let r = move_to(&mut erin, &format!("/api/events/erin/{mine}/{id}"), "group.team", &w.team_copy).await;
        assert_eq!((r.status, r.body.as_str()), (StatusCode::UNPROCESSABLE_ENTITY, "Der Besitzer dieses Kalenders hat den Termin noch im Papierkorb, und über eine Freigabe lässt er sich von dort nicht zurückholen. Der Besitzer kann ihn unter „Änderungen“ wiederherstellen; deine Kopie kannst du danach löschen."), "{src}");
        // refused before the source was touched (a delete and restore would move its synctoken, and a sync round between
        // the two would delete it remotely)
        assert_eq!(rows(app, "erin", &mine, &[if src == "plan" { "plan" } else { "other-uid" }]).await, [row(&id, if src == "plan" { "plan" } else { "other-uid" }, false)], "{src}: stays in erin's calendar");
        assert_eq!(app.state.raw().calendars.get_calendar("erin", &mine, true).await.unwrap().synctoken, before, "{src}: the source untouched");
    }
    // what the message says: bob restores it under "Changes" (the undo of erin's move out)
    let mut bob = app.login("bob").await;
    let h = bob.get_json("/api/history").await.ok().json();
    let out = h["changes"].as_array().unwrap().iter().find(|c| c["who"] == "erin" && c["items"][0]["act"] == "delete").expect("erin's move out in bob's changes")["id"].as_i64().unwrap();
    bob.json(Method::POST, &format!("/api/history/{out}/undo"), json!({})).await.ok();
    assert!(stored(app, "bob", &w.team, "plan").await.is_some(), "restored");
}

/// A copy the target refuses after the source was deleted (only a race is left: here a trigger makes the write fail)
/// puts the source back; if even that fails, the answer says where the event is (the trash) and who can restore it.
#[tokio::test]
async fn a_move_whose_copy_fails_puts_the_source_back_or_says_where_it_is() {
    let s = seed().await;
    let app = &s.app;
    let mut c = app.login("alice").await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("CREATE TRIGGER no_copy BEFORE INSERT ON calendarobjects WHEN NEW.cal_id = '{}' BEGIN SELECT RAISE(ABORT, 'injected'); END", s.arbeit))).execute(&app.state.db).await.unwrap();
    app.put_ics("alice", &s.privat, "zurueck", &ev("zurueck", "Zurück")).await;
    let r = move_to(&mut c, &format!("/api/events/alice/{}/zurueck", s.privat), "alice", &s.arbeit).await;
    assert_eq!(r.status, StatusCode::INTERNAL_SERVER_ERROR, "{}", r.body);
    assert_eq!(rows(app, "alice", &s.privat, &["zurueck"]).await, [row("zurueck", "zurueck", false)], "back, live");
    // the restore fails too
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("CREATE TRIGGER no_restore BEFORE UPDATE ON calendarobjects WHEN NEW.cal_id = '{}' AND OLD.deleted_at IS NOT NULL AND NEW.deleted_at IS NULL BEGIN SELECT RAISE(ABORT, 'injected'); END", s.privat))).execute(&app.state.db).await.unwrap();
    let r = move_to(&mut c, &format!("/api/events/alice/{}/zurueck", s.privat), "alice", &s.arbeit).await;
    assert_eq!((r.status, r.body.as_str()), (StatusCode::INTERNAL_SERVER_ERROR, "Das Verschieben ist fehlgeschlagen, und der Eintrag ließ sich nicht an seinen Platz zurücklegen: Er liegt jetzt im Papierkorb seines Kalenders oder Adressbuchs. Der Besitzer kann ihn unter „Änderungen“ wiederherstellen."));
    assert_eq!(rows(app, "alice", &s.privat, &["zurueck"]).await, [row("zurueck", "zurueck", true)], "in the trash");
}

/// A UID that is no plain name (spaces, a slash) gives the copy the uploader's name for it (`uploader::object_id`), not
/// the raw UID.
#[tokio::test]
async fn a_moved_event_with_an_unusual_uid_takes_the_uploaders_name() {
    let s = seed().await;
    let app = &s.app;
    let mut c = app.login("alice").await;
    app.put_ics("alice", &s.privat, "odd", &ev("a b/c", "Seltsam")).await;
    let r = move_to(&mut c, &format!("/api/events/alice/{}/odd", s.privat), "alice", &s.arbeit).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(r.json()["id"].as_str().unwrap(), crate::domain::uploader::object_id("a b/c"));
    assert!(r.json()["id"].as_str().unwrap().starts_with("u-"));
}

/// A two-way sync round that read an object as gone locally while it came back before the push (a refused move restores
/// its source from the trash) sends no DELETE: the object stays mapped on the server, and its return is the next
/// round's change.
#[tokio::test]
async fn a_local_object_back_before_the_push_is_not_deleted_remotely() {
    use axum::response::IntoResponse;
    let s = seed().await;
    let app = &s.app;
    app.put_ics("alice", &s.privat, "da", &ev("da", "Da")).await;
    let deletes = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let d2 = deletes.clone();
    let h = move |req: axum::extract::Request| {
        let deletes = d2.clone();
        async move {
            let ms = |inner: &str| (StatusCode::MULTI_STATUS, [("content-type", "application/xml")], format!(r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav">{inner}</d:multistatus>"#)).into_response();
            match (req.method().as_str(), req.headers().get("depth").and_then(|v| v.to_str().ok())) {
                ("DELETE", _) => {
                    deletes.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    StatusCode::NO_CONTENT.into_response()
                }
                (_, Some("0")) => ms(r#"<d:response><d:href>/cal/</d:href><d:propstat><d:prop><d:sync-token>tok-1</d:sync-token></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"#),
                _ => ms(r#"<d:response><d:href>/cal/</d:href><d:propstat><d:prop/><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response><d:response><d:href>/cal/da.ics</d:href><d:propstat><d:prop><d:getetag>"e1"</d:getetag></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"#),
            }
        }
    };
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, axum::Router::new().fallback(h)).await.unwrap() });
    // a two-way link that has seen everything so far, "da" mapped to /cal/da.ics
    let token = app.state.raw().calendars.get_calendar("alice", &s.privat, true).await.unwrap().synctoken;
    let (account, link) = (uuid::Uuid::new_v4().to_string(), uuid::Uuid::new_v4().to_string());
    sqlx::query("INSERT INTO practical_remote_accounts (id, principal, base_url, login, secret) VALUES (?, 'alice', ?, 'alice', X'00')").bind(&account).bind(&base).execute(&app.state.db).await.unwrap();
    sqlx::query("INSERT INTO practical_remote_links (id, account_id, principal, owner, kind, local_id, href, direction, every_min, local_token) VALUES (?, ?, 'alice', 'alice', 'cal', ?, '/cal/', 'both', 5, ?)").bind(&link).bind(&account).bind(&s.privat).bind(token).execute(&app.state.db).await.unwrap();
    let mine = crate::domain::remote::fingerprint(crate::domain::remote::dav::Kind::Cal, &stored(app, "alice", &s.privat, "da").await.unwrap()).unwrap();
    crate::domain::remote::map_put(&app.state, &link, &crate::domain::remote::Mapped { object_id: "da".into(), uid: "da".into(), href: "/cal/da.ics".into(), etag: "\"e1\"".into(), mine }).await.unwrap();
    // deleted locally; back while the round runs (after it read the local changes, before its push)
    trash(app, "alice", &s.privat, "da").await;
    let gate = crate::testkit::SyncGate::on(&app.state.db).await;
    let own = own(app, "alice", &s.privat).await;
    let rep = gate.write_between(|q| q.contains("calendarobjectchangelog") && q.contains("ROW_NUMBER"), |q| q.contains("practical_remote_objects"), round(app, &link, &base), async { app.state.collections().restore(&own, "da").await.unwrap() }).await;
    assert_eq!((deletes.load(std::sync::atomic::Ordering::SeqCst), rep.deleted_there), (0, 0), "{rep:?}");
    assert!(stored(app, "alice", &s.privat, "da").await.is_some());
    assert_eq!(crate::domain::remote::mapping(&app.state, &link).await.unwrap().len(), 1, "still mapped");
}
