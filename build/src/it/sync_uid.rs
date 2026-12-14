//! Writers that take a UID from outside (remote sync pull, PractiCalUploader, .ics import, a move between calendars)
//! against RustiCal's one-UID-per-calendar rule, which counts the trash bin too (`Collections::id_of_uid`): an object
//! that holds the UID under another id, live or trashed, is written under its id instead of being refused. Through a
//! share the owner's trash is never revived. Also: a sharee's move or series split keeps the owner's reminders.

use super::seed::{seed, seed_shared};
use crate::testkit::*;
use axum::http::{Method, StatusCode};
use rustical_store::CalendarReadStore;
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
