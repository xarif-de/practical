//! Categories across own, group and shared calendars (`domain::categories`): one per name in any case, the section
//! where it is used, rename and delete in a choice of calendars with rules and views following (and undone with
//! them), other people's rules (offers, adopt, opt-out), and the colour actions (a group's calendars are its members' own).

use crate::testkit::{TestApp, vevent};
use rustical_store::CalendarReadStore;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

struct World {
    app: TestApp,
    /// alice's own calendar, the group's, bob's (shared with alice for writing), carol's (shared with alice to read)
    own: String,
    group: String,
    bob: String,
    carol: String,
    /// the paths alice reaches bob's and carol's calendars by ("alice/<copy>")
    bob_copy: String,
    carol_copy: String,
}

fn ev(uid: &str, cats: &str) -> String {
    vevent(uid, uid, &format!("DTSTART;VALUE=DATE:20261020\nDTEND;VALUE=DATE:20261021\nCATEGORIES:{cats}\nCOLOR:tomato"))
}

/// alice, bob and carol; alice and bob form a group; the category "Ausflug" in four spellings over four calendars
async fn world() -> World {
    let app = TestApp::new().await;
    app.user("alice", "Alice Beispiel").await;
    app.user("bob", "Bob Muster").await;
    app.user("carol", "Carol Leser").await;
    app.user("dave", "Dave Fremd").await;
    app.group("group.fam", "Familie", &["alice", "bob"]).await;
    let own = app.calendar("alice", "Privat", "#3478f6", &["VEVENT"]).await;
    let group = app.calendar("group.fam", "Familie", "#30b46c", &["VEVENT"]).await;
    let bob = app.calendar("bob", "Bobs", "#ff9f0a", &["VEVENT"]).await;
    let carol = app.calendar("carol", "Carols", "#af52de", &["VEVENT"]).await;
    let dave = app.calendar("dave", "Daves", "#a2845e", &["VEVENT"]).await;
    app.put_ics("alice", &own, "a1", &ev("a1", "Ausflug")).await;
    app.put_ics("alice", &own, "a2", &ev("a2", "Ausflug,Meins")).await;
    app.put_ics("group.fam", &group, "g1", &ev("g1", "ausflug,Sport")).await;
    app.put_ics("bob", &bob, "b1", &ev("b1", "AUSFLUG,Rad")).await;
    app.put_ics("carol", &carol, "c1", &ev("c1", "Ausflug,Lesen")).await;
    app.put_ics("dave", &dave, "d1", &ev("d1", "Ausflug")).await;
    let mut b = app.login("bob").await;
    assert_eq!(b.post_form(&format!("/settings/calendars/bob/{bob}/share"), &[("sharee", "alice"), ("access", "write")]).await.status, StatusCode::SEE_OTHER);
    let mut c = app.login("carol").await;
    assert_eq!(c.post_form(&format!("/settings/calendars/carol/{carol}/share"), &[("sharee", "alice"), ("access", "read")]).await.status, StatusCode::SEE_OTHER);
    let alice = app.principal("alice").await;
    let cals = crate::domain::collections::calendars_for(&app.state, &alice, false).await.unwrap();
    let copy = |owner: &str| cals.iter().find(|c| c.owner == owner && c.view.is_copy()).map(|c| format!("{}/{}", c.principal, c.id)).unwrap();
    let (bob_copy, carol_copy) = (copy("bob"), copy("carol"));
    World { app, own, group, bob, carol, bob_copy, carol_copy }
}

fn row<'a>(cats: &'a Value, name: &str) -> Option<&'a Value> {
    cats.as_array().unwrap().iter().find(|c| c["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(name)))
}

async fn cats_of(app: &TestApp, owner: &str, cal: &str, id: &str) -> String {
    let o = app.state.raw().calendars.get_object(owner, cal, id, false).await.unwrap().get_ics().to_string();
    o.lines().find(|l| l.starts_with("CATEGORIES")).unwrap_or("").trim().to_string()
}

#[tokio::test]
async fn one_category_per_name_in_any_case_in_the_section_of_its_strongest_calendar() {
    let w = world().await;
    let mut c = w.app.login("alice").await;
    let cats = c.get_json("/api/categories?scope=event").await.ok().json();
    // four spellings, one category; "Ausflug" is the most used spelling (a1, a2, c1); dave's calendar is not alice's to see
    assert_eq!(row(&cats, "ausflug").unwrap(), &json!({ "name": "Ausflug", "count": 5, "rule": false, "section": "own" }), "{cats}");
    // a group's calendar is the user's own
    for (name, section) in [("Meins", "own"), ("Sport", "own"), ("Rad", "write"), ("Lesen", "read")] {
        assert_eq!(row(&cats, name).unwrap()["section"], section, "{name}: {cats}");
    }
    // the calendars carrying it, for the dialog: own (by name) first, read-only last
    let at = c.get_json("/api/categories/where?scope=event&name=AUSFLUG").await.ok().json();
    let got: Vec<(String, String, u64)> = at.as_array().unwrap().iter().map(|r| (r["key"].as_str().unwrap().into(), r["section"].as_str().unwrap().into(), r["count"].as_u64().unwrap())).collect();
    assert_eq!(got, [(format!("group.fam/{}", w.group), "own".into(), 1), (format!("alice/{}", w.own), "own".into(), 2), (w.bob_copy.clone(), "write".into(), 1), (w.carol_copy.clone(), "read".into(), 1)]);
    // the mentions index (the note's # suggestions) counts the same way
    let m = c.get_json("/api/mentions?scope=event").await.ok().json();
    assert_eq!(row(&m["categories"], "ausflug").unwrap()["count"], 5);
}

#[tokio::test]
async fn a_rename_in_some_calendars_keeps_the_old_name_elsewhere_and_its_undo_puts_rules_and_views_back() {
    let w = world().await;
    let mut c = w.app.login("alice").await;
    c.json(Method::PUT, "/api/category-rules/ausflug?scope=event", json!({ "when": { "color": { "mode": "lock", "value": "#ff0000" } } })).await.ok();
    let mut v = crate::domain::views::load(&w.app.state.db, "alice").await.unwrap();
    v.year.rules = vec![crate::domain::views::Rule { id: "r1".into(), categories: vec!["Ausflug".into()], ..Default::default() }];
    crate::domain::views::save(&w.app.state.db, "alice", &v).await.unwrap();
    let rules0 = c.get_json("/api/category-rules?scope=event").await.ok().json();
    // only in her own calendar: two events change, three keep the old name (group, bob's, carol's)
    let body = json!({ "scope": "event", "name": "Ausflug", "to": "Reise", "apply": true, "cals": [format!("alice/{}", w.own)] });
    assert_eq!(c.json(Method::POST, "/api/categories/edit", body).await.ok().json(), json!({ "count": 2, "skipped": 0, "failed": 0, "rest": 3 }));
    assert_eq!(cats_of(&w.app, "alice", &w.own, "a2").await, "CATEGORIES:Reise,Meins");
    assert_eq!(cats_of(&w.app, "group.fam", &w.group, "g1").await, "CATEGORIES:ausflug,Sport", "a calendar not chosen keeps it");
    // the rule: copied to the new name, the old one keeps its own; the view rule matches both now
    let rules = c.get_json("/api/category-rules?scope=event").await.ok().json();
    assert_eq!((rules["ausflug"]["when"]["color"]["value"].clone(), rules["Reise"]["when"]["color"]["value"].clone()), (json!("#ff0000"), json!("#ff0000")), "{rules}");
    let v = crate::domain::views::load(&w.app.state.db, "alice").await.unwrap();
    assert_eq!(v.year.rules[0].categories, ["Ausflug", "Reise"]);
    // undo: the events and the settings back as they were
    let h = c.get_json("/api/history").await.ok().json();
    let id = h["changes"].as_array().unwrap().last().unwrap()["id"].as_i64().unwrap();
    c.json(Method::POST, &format!("/api/history/{id}/undo"), json!({})).await.ok();
    assert_eq!(cats_of(&w.app, "alice", &w.own, "a2").await, "CATEGORIES:Ausflug,Meins");
    assert_eq!(c.get_json("/api/category-rules?scope=event").await.ok().json(), rules0);
    assert_eq!(crate::domain::views::load(&w.app.state.db, "alice").await.unwrap().year.rules[0].categories, ["Ausflug"]);
}

#[tokio::test]
async fn an_undo_leaves_settings_changed_since_alone() {
    let w = world().await;
    let mut c = w.app.login("alice").await;
    c.json(Method::PUT, "/api/category-rules/Meins?scope=event", json!({ "when": { "color": { "mode": "default", "value": "#ff0000" } } })).await.ok();
    c.json(Method::POST, "/api/categories/edit", json!({ "scope": "event", "name": "Meins", "to": "Mir", "apply": true })).await.ok();
    c.json(Method::PUT, "/api/category-rules/Mir?scope=event", json!({ "when": { "color": { "mode": "default", "value": "#00ff00" } } })).await.ok();
    let h = c.get_json("/api/history").await.ok().json();
    let id = h["changes"].as_array().unwrap().last().unwrap()["id"].as_i64().unwrap();
    c.json(Method::POST, &format!("/api/history/{id}/undo"), json!({})).await.ok();
    assert_eq!(cats_of(&w.app, "alice", &w.own, "a2").await, "CATEGORIES:Ausflug,Meins", "the events go back");
    let rules = c.get_json("/api/category-rules?scope=event").await.ok().json();
    assert_eq!((rules.as_object().unwrap().len(), rules["Mir"]["when"]["color"]["value"].clone()), (1, json!("#00ff00")), "the rule edited since stays: {rules}");
}

#[tokio::test]
async fn undoing_the_undo_of_a_rename_moves_the_rules_forward_again() {
    let w = world().await;
    let mut c = w.app.login("alice").await;
    c.json(Method::PUT, "/api/category-rules/Meins?scope=event", json!({ "when": { "color": { "mode": "default", "value": "#ff0000" } } })).await.ok();
    let rules0 = c.get_json("/api/category-rules?scope=event").await.ok().json();
    c.json(Method::POST, "/api/categories/edit", json!({ "scope": "event", "name": "Meins", "to": "Mir", "apply": true })).await.ok();
    let rules1 = c.get_json("/api/category-rules?scope=event").await.ok().json();
    assert_ne!(rules0, rules1);
    let last = |h: Value| h["changes"].as_array().unwrap().last().unwrap()["id"].as_i64().unwrap();
    let id = last(c.get_json("/api/history").await.ok().json());
    let u = c.json(Method::POST, &format!("/api/history/{id}/undo"), json!({ "confirm": true })).await.ok().json()["id"].as_i64().unwrap();
    assert_eq!(c.get_json("/api/category-rules?scope=event").await.ok().json(), rules0);
    // the undo of the undo: the events carry the new name again, and the rules follow it
    let r = c.json(Method::POST, &format!("/api/history/{u}/undo"), json!({ "confirm": true })).await.ok().json()["id"].as_i64().unwrap();
    assert_eq!(cats_of(&w.app, "alice", &w.own, "a2").await, "CATEGORIES:Ausflug,Mir");
    assert_eq!(c.get_json("/api/category-rules?scope=event").await.ok().json(), rules1);
    // and once more back
    c.json(Method::POST, &format!("/api/history/{r}/undo"), json!({ "confirm": true })).await.ok();
    assert_eq!(c.get_json("/api/category-rules?scope=event").await.ok().json(), rules0);
}

#[tokio::test]
async fn a_whole_delete_takes_the_rule_and_leaves_the_view_rule_and_read_only_calendars_never_change() {
    let w = world().await;
    let mut c = w.app.login("alice").await;
    c.json(Method::PUT, "/api/category-rules/Sport?scope=event", json!({ "when": { "color": { "mode": "default", "value": "#ff0000" } } })).await.ok();
    let mut v = crate::domain::views::load(&w.app.state.db, "alice").await.unwrap();
    v.year.rules = vec![crate::domain::views::Rule { id: "r1".into(), categories: vec!["Sport".into()], cals: Some(vec![format!("group.fam/{}", w.group)]), ..Default::default() }];
    crate::domain::views::save(&w.app.state.db, "alice", &v).await.unwrap();
    // no choice: her own and her groups' calendars; Sport is only in the group's, so the delete is whole
    assert_eq!(c.json(Method::POST, "/api/categories/edit", json!({ "scope": "event", "name": "sport", "apply": true })).await.ok().json(), json!({ "count": 1, "skipped": 0, "failed": 0, "rest": 0 }));
    assert_eq!(cats_of(&w.app, "group.fam", &w.group, "g1").await, "CATEGORIES:ausflug");
    assert!(c.get_json("/api/category-rules?scope=event").await.ok().json().get("Sport").is_none());
    // the view rule keeps the name (it matches nothing): emptied it would match every category in that calendar
    assert_eq!(crate::domain::views::load(&w.app.state.db, "alice").await.unwrap().year.rules[0].categories, ["Sport"]);
    // a read share chosen: nothing is written, the entry counts as skipped
    let r = c.json(Method::POST, "/api/categories/edit", json!({ "scope": "event", "name": "Lesen", "apply": true, "cals": [w.carol_copy] })).await.ok().json();
    assert_eq!(r, json!({ "count": 0, "skipped": 1, "failed": 0, "rest": 1 }));
    assert_eq!(cats_of(&w.app, "carol", &w.carol, "c1").await, "CATEGORIES:Ausflug,Lesen");
    // a write share chosen: the owner's event changes
    let r = c.json(Method::POST, "/api/categories/edit", json!({ "scope": "event", "name": "Rad", "to": "Fahrrad", "apply": true, "cals": [w.bob_copy] })).await.ok().json();
    assert_eq!(r["count"], 1);
    assert_eq!(cats_of(&w.app, "bob", &w.bob, "b1").await, "CATEGORIES:AUSFLUG,Fahrrad");
}

#[tokio::test]
async fn the_dialog_names_the_people_whose_rules_a_change_in_a_shared_calendar_touches() {
    let w = world().await;
    let mut c = w.app.login("alice").await;
    let mut b = w.app.login("bob").await;
    b.json(Method::PUT, "/api/category-rules/Rad?scope=event", json!({ "when": { "color": { "mode": "default", "value": "#00ff00" } } })).await.ok();
    b.json(Method::PUT, "/api/category-rules/Sport?scope=event", json!({ "when": { "color": { "mode": "default", "value": "#00ff00" } } })).await.ok();
    let at = c.get_json("/api/categories/where?scope=event&name=Rad").await.ok().json();
    assert_eq!((at[0]["affects"].clone(), at[0]["affects_more"].clone()), (json!(["Bob Muster"]), json!(0)), "the write share's owner: {at}");
    // a group calendar is the members' own: no one is named
    let at = c.get_json("/api/categories/where?scope=event&name=Sport").await.ok().json();
    assert_eq!((at[0]["affects"].clone(), at[0]["affects_more"].clone()), (json!([]), json!(0)), "{at}");
    // bob keeps his rules to himself: counted, not named
    b.json(Method::PUT, "/api/category-sharing", json!({ "share": false })).await.ok();
    let at = c.get_json("/api/categories/where?scope=event&name=Rad").await.ok().json();
    assert_eq!((at[0]["affects"].clone(), at[0]["affects_more"].clone()), (json!([]), json!(1)), "{at}");
}

#[tokio::test]
async fn other_peoples_different_rules_are_offered_and_taken_over_without_their_calendar() {
    let w = world().await;
    let mut c = w.app.login("alice").await;
    let mine = json!({ "when": { "color": { "mode": "default", "value": "#0000ff" }, "calendar": { "mode": "default", "value": format!("alice/{}", w.own) } } });
    c.json(Method::PUT, "/api/category-rules/Ausflug?scope=event", mine).await.ok();
    let theirs = json!({ "when": { "color": { "mode": "lock", "value": "#ff0000" }, "calendar": { "mode": "lock", "value": format!("bob/{}", w.bob) } } });
    for who in ["bob", "carol", "dave"] {
        let mut o = w.app.login(who).await;
        o.json(Method::PUT, "/api/category-rules/ausflug?scope=event", theirs.clone()).await.ok();
    }
    // bob (group, write share) and carol (read share) are connected to alice; dave is not
    let cats = c.get_json("/api/categories?scope=event").await.ok().json();
    assert_eq!(row(&cats, "Ausflug").unwrap()["others"], json!([{ "id": "bob", "label": "Bob Muster" }, { "id": "carol", "label": "Carol Leser" }]), "{cats}");
    let offers = c.get_json("/api/category-offers?scope=event&name=AUSFLUG").await.ok().json();
    assert_eq!(offers[0]["rule"]["when"]["calendar"], Value::Null, "their calendar choice is theirs: {offers}");
    assert_eq!(c.json(Method::POST, "/api/category-offers/adopt", json!({ "scope": "event", "name": "Ausflug", "from": "dave" })).await.status, StatusCode::NOT_FOUND);
    let r = c.json(Method::POST, "/api/category-offers/adopt", json!({ "scope": "event", "name": "Ausflug", "from": "bob" })).await.ok().json();
    assert_eq!(r["before"]["when"]["color"]["value"], "#0000ff");
    let now = c.get_json("/api/category-rules?scope=event").await.ok().json();
    assert_eq!((now["Ausflug"]["when"]["color"]["value"].clone(), now["Ausflug"]["when"]["calendar"]["value"].clone()), (json!("#ff0000"), json!(format!("alice/{}", w.own))), "{now}");
    // alike now: bob is no longer offered; carol's rule is the same, so neither is she
    assert!(row(&c.get_json("/api/categories?scope=event").await.ok().json(), "Ausflug").unwrap().get("others").is_none());
    // carol opts out: nothing of hers is offered
    let mut k = w.app.login("carol").await;
    k.json(Method::PUT, "/api/category-rules/ausflug?scope=event", json!({ "when": { "color": { "mode": "lock", "value": "#123456" } } })).await.ok();
    assert_eq!(row(&c.get_json("/api/categories?scope=event").await.ok().json(), "Ausflug").unwrap()["others"][0]["id"], "carol");
    assert_eq!(k.json(Method::PUT, "/api/category-sharing", json!({ "share": false })).await.ok().json(), json!({ "share": false }));
    assert_eq!(k.get_json("/api/category-sharing").await.ok().json(), json!({ "share": false }));
    assert!(row(&c.get_json("/api/categories?scope=event").await.ok().json(), "Ausflug").unwrap().get("others").is_none());
}

#[tokio::test]
async fn colour_actions_treat_group_calendars_as_own_and_shares_as_their_owners() {
    let w = world().await;
    let alice = w.app.principal("alice").await;
    let src = crate::domain::colors::sources(&w.app.state, &alice).await.unwrap();
    let editable = |key: &str| src.iter().find(|s| s.key == key).unwrap().editable;
    assert!(editable(&format!("alice/{}/a1", w.own)) && editable(&format!("group.fam/{}/g1", w.group)), "a group's entries are the members' own");
    assert!(!editable(&format!("{}/b1", w.bob_copy)), "a share's entries are its owner's");
    let only: std::collections::HashSet<String> = [format!("alice/{}", w.own)].into();
    let all = crate::domain::colors::category_objects(&w.app.state, &alice, "event", "ausflug", "tomato", None).await.unwrap();
    assert_eq!(all.len(), 3, "own and group by default: {all:?}");
    assert_eq!(crate::domain::colors::category_objects(&w.app.state, &alice, "event", "ausflug", "tomato", Some(&only)).await.unwrap().len(), 2);
}

#[tokio::test]
async fn spellings_with_at_most_one_rule_merge_at_start_and_differing_ones_wait_for_the_user() {
    let w = world().await;
    let db = &w.app.state.db;
    let put = |n: &'static str, j: &'static str| sqlx::query("INSERT INTO practical_category_rules (principal, scope, category, rule_json) VALUES ('alice', 'event', ?, ?)").bind(n).bind(j).execute(db);
    put("Ausflug", r##"{"when":{"color":{"mode":"default","value":"#ff0000"}}}"##).await.unwrap();
    put("ausflug", "{}").await.unwrap();
    put("Rad", r##"{"when":{"color":{"mode":"default","value":"#ff0000"}}}"##).await.unwrap();
    put("RAD", r##"{"when":{"color":{"mode":"default","value":"#00ff00"}}}"##).await.unwrap();
    assert_eq!(crate::domain::catrules::merge_twins(db).await.unwrap(), 1);
    let left: Vec<String> = sqlx::query_scalar("SELECT category FROM practical_category_rules WHERE principal = 'alice' ORDER BY category").fetch_all(db).await.unwrap();
    assert_eq!(left, ["Ausflug", "RAD", "Rad"]);
    let mut c = w.app.login("alice").await;
    let cats = c.get_json("/api/categories?scope=event").await.ok().json();
    assert_eq!((row(&cats, "Rad").unwrap()["conflict"].clone(), row(&cats, "Ausflug").unwrap().get("conflict")), (json!(true), None), "{cats}");
    // saving the rule keeps one spelling
    c.json(Method::PUT, "/api/category-rules/Rad?scope=event", json!({ "when": { "color": { "mode": "default", "value": "#0000ff" } } })).await.ok();
    let left: Vec<String> = sqlx::query_scalar("SELECT category FROM practical_category_rules WHERE principal = 'alice' ORDER BY category").fetch_all(db).await.unwrap();
    assert_eq!(left, ["Ausflug", "Rad"]);
}
