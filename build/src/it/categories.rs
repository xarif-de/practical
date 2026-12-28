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
async fn a_whole_delete_takes_the_rule_and_leaves_a_view_rule_not_chosen_and_read_only_calendars_never_change() {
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
    // the view rule was not chosen (`views`): it keeps the name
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
    assert_eq!((at[0]["affects"].clone(), at[0]["affects_hidden"].clone()), (json!(["Bob Muster"]), Value::Null), "the write share's owner: {at}");
    // a group calendar is the members' own: no one is named
    let at = c.get_json("/api/categories/where?scope=event&name=Sport").await.ok().json();
    assert_eq!((at[0]["affects"].clone(), at[0]["affects_hidden"].clone()), (json!([]), Value::Null), "{at}");
    // bob keeps his rules to himself: counted, not named, and counted alike for a category he keeps no rule for, so
    // a writer learns nothing of his rules by tagging a guess in his calendar
    b.json(Method::PUT, "/api/category-sharing", json!({ "share": false })).await.ok();
    let at = c.get_json("/api/categories/where?scope=event&name=Rad").await.ok().json();
    assert_eq!((at[0]["affects"].clone(), at[0]["affects_hidden"].clone()), (json!([]), json!(1)), "{at}");
    let at = c.get_json("/api/categories/where?scope=event&name=Ausflug").await.ok().json();
    let bobs = at.as_array().unwrap().iter().find(|r| r["key"] == json!(w.bob_copy)).unwrap();
    assert_eq!((bobs["affects"].clone(), bobs["affects_hidden"].clone()), (json!([]), json!(1)), "{at}");
    // a read share's owner is never counted (nothing is written there)
    let carols = at.as_array().unwrap().iter().find(|r| r["key"] == json!(w.carol_copy)).unwrap();
    assert_eq!(carols.get("affects_hidden"), None, "{at}");
    // one person, not one per calendar: bob shares a second calendar with alice for writing, dave (also private) one;
    // bob's rows carry one number, dave's another, so the dialog says "2 more people" for all three ticked
    let bob2 = w.app.calendar("bob", "Bobs Zweiter", "#ff9f0a", &["VEVENT"]).await;
    w.app.put_ics("bob", &bob2, "b2", &ev("b2", "Rad")).await;
    assert_eq!(b.post_form(&format!("/settings/calendars/bob/{bob2}/share"), &[("sharee", "alice"), ("access", "write")]).await.status, StatusCode::SEE_OTHER);
    let dave = w.app.calendar("dave", "Daves Zweiter", "#a2845e", &["VEVENT"]).await;
    w.app.put_ics("dave", &dave, "d2", &ev("d2", "Rad")).await;
    let mut d = w.app.login("dave").await;
    d.json(Method::PUT, "/api/category-sharing", json!({ "share": false })).await.ok();
    assert_eq!(d.post_form(&format!("/settings/calendars/dave/{dave}/share"), &[("sharee", "alice"), ("access", "write")]).await.status, StatusCode::SEE_OTHER);
    let at = c.get_json("/api/categories/where?scope=event&name=Rad").await.ok().json();
    let mut by: Vec<(String, u64)> = at.as_array().unwrap().iter().map(|r| (r["by"].as_str().unwrap().to_string(), r["affects_hidden"].as_u64().unwrap())).collect();
    by.sort();
    assert_eq!(by.len(), 3, "{at}");
    assert_eq!((by[0].0.as_str(), by[1].0.as_str(), by[2].0.as_str()), ("Bob Muster", "Bob Muster", "Dave Fremd"), "{at}");
    assert!(by[0].1 == by[1].1 && by[0].1 != by[2].1, "{at}");
    // sharing again: a category he keeps no rule for names no one
    b.json(Method::PUT, "/api/category-sharing", json!({ "share": true })).await.ok();
    let at = c.get_json("/api/categories/where?scope=event&name=Ausflug").await.ok().json();
    let bobs = at.as_array().unwrap().iter().find(|r| r["key"] == json!(w.bob_copy)).unwrap();
    assert_eq!((bobs["affects"].clone(), bobs["affects_hidden"].clone()), (json!([]), Value::Null), "{at}");
}

/// A person's category rules are offered to the viewer only when that person shares a calendar with the viewer
/// (directly or with a group of the viewer's, to read or to write, and still): a share needs no consent from its
/// sharee and any group member adds members, so a share the viewer gives or a common group alone would hand the
/// other's rules (location, title, links) to whoever shares with them or adds them to a group.
#[tokio::test]
async fn only_people_sharing_with_the_viewer_offer_their_rules() {
    let app = TestApp::new().await;
    app.user("vera", "Vera").await;
    // ro, rw: share with vera to read / to write; grp: shares with a group vera is in; mate: only in that group;
    // out: vera shares with out; gone: shared with vera, then ended it; priv: shares with vera, keeps rules private
    for (id, name) in [("ro", "Ro"), ("rw", "Rw"), ("grp", "Grp"), ("mate", "Mate"), ("out", "Out"), ("gone", "Gone"), ("priv", "Priv")] {
        app.user(id, name).await;
    }
    app.group("group.club", "Club", &["vera", "grp", "mate"]).await;
    let own = app.calendar("vera", "Vera", "#3478f6", &["VEVENT"]).await;
    app.put_ics("vera", &own, "v1", &ev("v1", "Kat")).await;
    let mut v = app.login("vera").await;
    v.json(Method::PUT, "/api/category-rules/Kat?scope=event", json!({ "where": { "mode": "default", "location": "Veras Ort" } })).await.ok();
    let share = |who: &'static str, to: &'static str, access: &'static str| {
        let app = &app;
        async move {
            let cal = app.calendar(who, who, "#ff9f0a", &["VEVENT"]).await;
            app.put_ics(who, &cal, "x", &ev("x", "Kat")).await;
            let mut s = app.login(who).await;
            assert_eq!(s.post_form(&format!("/settings/calendars/{who}/{cal}/share"), &[("sharee", to), ("access", access)]).await.status, StatusCode::SEE_OTHER);
            cal
        }
    };
    share("ro", "vera", "read").await;
    share("rw", "vera", "write").await;
    share("grp", "group.club", "read").await;
    share("priv", "vera", "read").await;
    let gone = share("gone", "vera", "read").await;
    let mate = app.calendar("mate", "mate", "#ff9f0a", &["VEVENT"]).await;
    app.put_ics("mate", &mate, "x", &ev("x", "Kat")).await;
    let out = app.calendar("out", "out", "#ff9f0a", &["VEVENT"]).await;
    app.put_ics("out", &out, "x", &ev("x", "Kat")).await;
    assert_eq!(v.post_form(&format!("/settings/calendars/vera/{own}/share"), &[("sharee", "out"), ("access", "write")]).await.status, StatusCode::SEE_OTHER);
    for who in ["ro", "rw", "grp", "mate", "out", "gone", "priv"] {
        let mut o = app.login(who).await;
        o.json(Method::PUT, "/api/category-rules/Kat?scope=event", json!({ "where": { "mode": "default", "location": format!("{who} Ort") } })).await.ok();
    }
    let mut p = app.login("priv").await;
    p.json(Method::PUT, "/api/category-sharing", json!({ "share": false })).await.ok();
    let mut g = app.login("gone").await;
    g.post_form(&format!("/settings/calendars/gone/{gone}/unshare"), &[("sharee", "vera")]).await;
    let ids = |v: &Value| v.as_array().unwrap().iter().map(|o| o["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let offers = v.get_json("/api/category-offers?scope=event&name=Kat").await.ok().json();
    assert_eq!(ids(&offers), ["grp", "ro", "rw"], "{offers}");
    assert_eq!(offers[0]["rule"]["where"]["location"], "grp Ort", "{offers}");
    let cats = v.get_json("/api/categories?scope=event&others=1").await.ok().json();
    assert_eq!(row(&cats, "Kat").unwrap()["others"], json!([{ "id": "grp", "label": "Grp" }, { "id": "ro", "label": "Ro" }, { "id": "rw", "label": "Rw" }]), "{cats}");
    for who in ["mate", "out", "gone", "priv"] {
        assert_eq!(v.json(Method::POST, "/api/category-offers/adopt", json!({ "scope": "event", "name": "Kat", "from": who })).await.status, StatusCode::NOT_FOUND, "{who}");
    }
    // the other way round: vera shares with out, so out is offered vera's rule; mate (group only; offered grp's, who
    // shares with the group) and ro (vera never shared with ro) are not
    let mut o = app.login("out").await;
    assert_eq!(ids(&o.get_json("/api/category-offers?scope=event&name=Kat").await.ok().json()), ["vera"]);
    let mut o = app.login("mate").await;
    assert_eq!(ids(&o.get_json("/api/category-offers?scope=event&name=Kat").await.ok().json()), ["grp"]);
    let mut o = app.login("ro").await;
    assert_eq!(o.get_json("/api/category-offers?scope=event&name=Kat").await.ok().json(), json!([]));
}

/// `others` (the offers, most of the call's time) only when asked for with `?others=1`: the editor's category index
/// and the views settings do not show them.
#[tokio::test]
async fn the_category_index_lists_other_peoples_rules_only_when_asked() {
    let w = world().await;
    let mut b = w.app.login("bob").await;
    b.json(Method::PUT, "/api/category-rules/Ausflug?scope=event", json!({ "when": { "color": { "mode": "lock", "value": "#ff0000" } } })).await.ok();
    let mut c = w.app.login("alice").await;
    let with = c.get_json("/api/categories?scope=event&others=1").await.ok().json();
    assert_eq!(row(&with, "Ausflug").unwrap()["others"], json!([{ "id": "bob", "label": "Bob Muster" }]), "{with}");
    let without = c.get_json("/api/categories?scope=event").await.ok().json();
    assert!(row(&without, "Ausflug").unwrap().get("others").is_none(), "{without}");
    // the rest of every row is the same
    let strip = |v: &Value| v.as_array().unwrap().iter().map(|r| { let mut r = r.clone(); r.as_object_mut().unwrap().remove("others"); r }).collect::<Vec<_>>();
    assert_eq!(strip(&with), strip(&without));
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
    // bob (write share) and carol (read share) share with alice; dave does not
    let cats = c.get_json("/api/categories?scope=event&others=1").await.ok().json();
    assert_eq!(row(&cats, "Ausflug").unwrap()["others"], json!([{ "id": "bob", "label": "Bob Muster" }, { "id": "carol", "label": "Carol Leser" }]), "{cats}");
    let offers = c.get_json("/api/category-offers?scope=event&name=AUSFLUG").await.ok().json();
    assert_eq!(offers[0]["rule"]["when"]["calendar"], Value::Null, "their calendar choice is theirs: {offers}");
    assert_eq!(c.json(Method::POST, "/api/category-offers/adopt", json!({ "scope": "event", "name": "Ausflug", "from": "dave" })).await.status, StatusCode::NOT_FOUND);
    let r = c.json(Method::POST, "/api/category-offers/adopt", json!({ "scope": "event", "name": "Ausflug", "from": "bob" })).await.ok().json();
    assert_eq!(r["before"]["when"]["color"]["value"], "#0000ff");
    let now = c.get_json("/api/category-rules?scope=event").await.ok().json();
    assert_eq!((now["Ausflug"]["when"]["color"]["value"].clone(), now["Ausflug"]["when"]["calendar"]["value"].clone()), (json!("#ff0000"), json!(format!("alice/{}", w.own))), "{now}");
    // alike now: bob is no longer offered; carol's rule is the same, so neither is she
    assert!(row(&c.get_json("/api/categories?scope=event&others=1").await.ok().json(), "Ausflug").unwrap().get("others").is_none());
    // carol opts out: nothing of hers is offered
    let mut k = w.app.login("carol").await;
    k.json(Method::PUT, "/api/category-rules/ausflug?scope=event", json!({ "when": { "color": { "mode": "lock", "value": "#123456" } } })).await.ok();
    assert_eq!(row(&c.get_json("/api/categories?scope=event&others=1").await.ok().json(), "Ausflug").unwrap()["others"][0]["id"], "carol");
    assert_eq!(k.json(Method::PUT, "/api/category-sharing", json!({ "share": false })).await.ok().json(), json!({ "share": false }));
    assert_eq!(k.get_json("/api/category-sharing").await.ok().json(), json!({ "share": false }));
    assert!(row(&c.get_json("/api/categories?scope=event&others=1").await.ok().json(), "Ausflug").unwrap().get("others").is_none());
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

/// Entries of own and group calendars inherit a category rule's colour at use (nothing is written): own colour over
/// template, lock over own colour, each user by their own rules; a share's entries keep their owner's look. The caches
/// (views, tasks, search) follow a changed rule although no synctoken moves.
#[tokio::test]
async fn entries_inherit_their_category_rules_colour() {
    let w = world().await;
    let app = &w.app;
    let plain = |uid: &str, cats: &str| vevent(uid, uid, &format!("DTSTART;VALUE=DATE:20261020\nDTEND;VALUE=DATE:20261021\nCATEGORIES:{cats}"));
    app.put_ics("alice", &w.own, "p1", &plain("p1", "Zoo,ausflug")).await;
    app.put_ics("group.fam", &w.group, "p2", &plain("p2", "Ausflug")).await;
    app.put_ics("bob", &w.bob, "p3", &plain("p3", "Ausflug")).await;
    let todo = app.calendar("alice", "Aufgaben", "#111111", &["VTODO"]).await;
    app.put_ics("alice", &todo, "t1", &crate::testkit::vtodo("t1", "t1", "CATEGORIES:Haus")).await;
    let (mut a, mut b) = (app.login("alice").await, app.login("bob").await);
    let rule = |mode: &str, color: &str| json!({ "when": { "color": { "mode": mode, "value": color } } });
    async fn shown(c: &mut crate::testkit::Client) -> std::collections::BTreeMap<String, String> {
        let v = c.get_json("/api/events?start=2026-10-20&end=2026-10-21").await.ok().json();
        v.as_array().unwrap().iter().map(|e| (e["summary"].as_str().unwrap().to_string(), e["color"].as_str().unwrap().to_string())).collect()
    }
    let before = shown(&mut a).await;
    assert_eq!((before["p1"].as_str(), before["p2"].as_str(), before["a1"].as_str()), ("#3478f6", "#30b46c", "tomato"));
    let found = |v: Value, kind: &str| v[kind][0]["color"].as_str().unwrap().to_string();
    assert_eq!(found(a.get_json("/api/search?q=p1").await.ok().json(), "events"), "#3478f6");
    let stored = app.state.raw().calendars.get_object("alice", &w.own, "p1", false).await.unwrap().get_ics().to_string();

    a.json(Method::PUT, "/api/category-rules/Ausflug?scope=event", rule("default", "#111111")).await.ok();
    a.json(Method::PUT, "/api/category-rules/Haus?scope=task", rule("default", "#222222")).await.ok();
    let s = shown(&mut a).await;
    assert_eq!((s["p1"].as_str(), s["p2"].as_str(), s["a1"].as_str(), s["p3"].as_str()), ("#111111", "#111111", "tomato", "#ff9f0a"), "template: own colour wins, a share stays its owner's");
    assert_eq!(shown(&mut b).await["p2"], "#30b46c", "bob has no such rule");
    assert_eq!(found(a.get_json("/api/search?q=p1").await.ok().json(), "events"), "#111111", "the search corpus follows the rule");
    assert_eq!(found(a.get_json("/api/search?q=t1").await.ok().json(), "tasks"), "#222222");
    // the colours page: an entry with a colour of its own names what it would inherit
    let src = a.get_json("/api/colors").await.ok().json();
    let of = |src: &Value, key: String| src.as_array().unwrap().iter().find(|s| s["key"] == key).cloned();
    let a1 = of(&src, format!("alice/{}/a1", w.own)).unwrap();
    assert_eq!(a1["parent"], json!({ "kind": "category", "name": "Ausflug", "color": "#111111" }));
    assert!(a1.get("seen").is_none() && of(&src, format!("group.fam/{}/g1", w.group)).unwrap()["seen"] == true);
    assert_eq!(of(&src, format!("{}/b1", w.bob_copy)).unwrap()["parent"]["kind"], "calendar");
    assert_eq!(of(&src, w.bob_copy.clone()).unwrap()["parent"], json!({ "kind": "owner", "name": "Bob Muster", "color": "#ff9f0a" }));
    assert!(of(&src, format!("alice/{}/p1", w.own)).is_none(), "an entry without COLOR is no source");

    // a lock wins over the own colour, which stays stored; the first category's template wins otherwise
    a.json(Method::PUT, "/api/category-rules/Ausflug?scope=event", rule("lock", "#333333")).await.ok();
    a.json(Method::PUT, "/api/category-rules/Zoo?scope=event", rule("default", "#444444")).await.ok();
    let s = shown(&mut a).await;
    assert_eq!((s["p1"].as_str(), s["a1"].as_str(), s["g1"].as_str(), s["b1"].as_str()), ("#333333", "#333333", "#333333", "tomato"));
    assert!(of(&a.get_json("/api/colors").await.ok().json(), format!("alice/{}/a1", w.own)).is_none(), "locked over: not shown anywhere");
    assert_eq!(a.get_json(&format!("/api/events/alice/{}/a1", w.own)).await.ok().json()["color"], "tomato", "the editor gets what is stored");
    a.json(Method::DELETE, "/api/category-rules/Ausflug?scope=event", json!({})).await;
    assert_eq!(shown(&mut a).await["p1"], "#444444");
    assert_eq!(app.state.raw().calendars.get_object("alice", &w.own, "p1", false).await.unwrap().get_ics(), stored, "nothing written");
}

/// The colours page's row actions: exactly the counted entries as search results, all colours taken away as one change
/// that one undo brings back.
#[tokio::test]
async fn a_colours_row_shows_and_clears_exactly_its_entries() {
    let w = world().await;
    let mut a = w.app.login("alice").await;
    let keys = [format!("alice/{}/a1", w.own), format!("group.fam/{}/g1", w.group)];
    // the row's search says all it needs: anywhere it is typed it finds the row's entries, of every year (tomato = #ff6347)
    a.json(Method::PUT, "/api/category-rules/Meins?scope=event", json!({ "when": { "color": { "mode": "lock", "value": "#123456" } } })).await.ok();
    w.app.put_ics("alice", &w.own, "old", &vevent("old", "a1", "DTSTART;VALUE=DATE:20150101\nCOLOR:#FF6347")).await;
    w.app.put_ics("alice", &w.own, "long", &vevent("long", "a1 lang", "DTSTART;VALUE=DATE:20261020\nCOLOR:#ff6347")).await;
    w.app.put_ics("alice", &w.own, "same", &vevent("same", "a1", "DTSTART;VALUE=DATE:20261020\nCOLOR:#3478f6")).await;
    let mut found = async |q: &str| {
        let r = a.json(Method::GET, &format!("/api/search?q={}&all=1", q.replace('#', "%23").replace(' ', "%20").replace('"', "%22")), Value::Null).await.ok().json();
        let mut got: Vec<String> = r["events"].as_array().unwrap().iter().map(|e| e["key"].as_str().unwrap().rsplit('/').next().unwrap().to_string()).collect();
        got.sort();
        assert_eq!(r["totals"]["events"].as_u64().unwrap() as usize, got.len());
        got.join(" ")
    };
    assert_eq!(found("termin: title:\"A1\" source:Privat color:#ff6347").await, "a1 old");
    assert_eq!(found("title:a1").await, "a1 old same", "the whole title, whatever its colour");
    assert_eq!(found("farbe:tomato source:Privat").await, "a1 long old", "not a2: a lock hides its colour");
    assert_eq!(found("color:#3478f6").await, "", "the calendar's colour written into an entry is not its own");
    assert_eq!(found("color:#ff6347 lang").await, "long");
    assert_eq!(found("title:\"\"").await, "");
    // an occurrence renamed on its own is no entry of that title; one without a title is found as such
    w.app.put_ics("alice", &w.own, "serie", &crate::testkit::ics("BEGIN:VEVENT\nUID:serie\nDTSTAMP:20260101T000000Z\nSUMMARY:Kurs\nCOLOR:#123123\nDTSTART;VALUE=DATE:20261020\nRRULE:FREQ=DAILY;COUNT=3\nEND:VEVENT\nBEGIN:VEVENT\nUID:serie\nDTSTAMP:20260101T000000Z\nRECURRENCE-ID;VALUE=DATE:20261021\nSUMMARY:a1\nDTSTART;VALUE=DATE:20261021\nEND:VEVENT")).await;
    w.app.put_ics("alice", &w.own, "leer", &vevent("leer", "", "DTSTART;VALUE=DATE:20261020\nCOLOR:#123123")).await;
    assert_eq!(found("title:a1").await, "a1 old same");
    assert_eq!(found("title:\"\" color:#123123").await, "leer");
    assert_eq!(found("color:#123123").await, "leer serie", "each once");
    let v = a.get_json("/api/search/values").await.ok().json();
    assert_eq!(v["colors"], json!([{ "hex": "#ff6347", "event": 6, "task": 0 }, { "hex": "#123123", "event": 2, "task": 0 }]), "a1, old, long, g1, b1, c1; serie, leer");
    let changes: Vec<Value> = keys.iter().map(|k| json!({ "kind": "event", "key": k, "color": "" })).collect();
    assert_eq!(a.json(Method::POST, "/api/colors/batch", json!({ "name": "Ausflug\n", "changes": changes })).await.ok().json(), json!({ "count": 2, "failed": 0 }));
    let label: String = sqlx::query_scalar("SELECT label FROM practical_history_changes ORDER BY id DESC LIMIT 1").fetch_one(&w.app.state.db).await.unwrap();
    assert_eq!(label, "colors-rm:Ausflug");
    assert_eq!(a.get_json(&format!("/api/events/{}", keys[0])).await.ok().json()["color"], "");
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

/// The delete dialog's view rules: which name the category, which calendars they cover, and only the chosen ones lose
/// it; a rule left without a category goes (with none it would match every event of its calendars). Undone as one.
#[tokio::test]
async fn a_delete_takes_the_category_out_of_the_chosen_view_rules_and_its_undo_puts_them_back() {
    let w = world().await;
    let mut c = w.app.login("alice").await;
    let rule = |id: &str, cats: &[&str], cals: Option<Vec<String>>| crate::domain::views::Rule { id: id.into(), categories: cats.iter().map(|c| c.to_string()).collect(), cals, ..Default::default() };
    let mut v = crate::domain::views::load(&w.app.state.db, "alice").await.unwrap();
    v.year.rules = vec![rule("y1", &["ausflug"], None), rule("y2", &["Meins"], None)];
    v.countdown.rules = vec![rule("c1", &["Ausflug", "Meins"], Some(vec![format!("bob/{}", w.bob)])), rule("c2", &["Ausflug"], None)];
    v.vacation.rules = vec![rule("v1", &["Ausflug"], Some(vec![format!("alice/{}", w.own)]))];
    crate::domain::views::save(&w.app.state.db, "alice", &v).await.unwrap();
    // every rule naming it, any case; `at`: the user's own calendars for "all", the shared one by the path alice has it at
    let at = c.get_json("/api/categories/views?scope=event&name=AUSFLUG").await.ok().json();
    let got: Vec<(&str, &str, Value, usize)> = at.as_array().unwrap().iter().map(|r| (r["view"].as_str().unwrap(), r["id"].as_str().unwrap(), r["others"].clone(), r["at"].as_array().unwrap().len())).collect();
    assert_eq!(got, [("year", "y1", json!([]), 2), ("countdown", "c1", json!(["Meins"]), 1), ("countdown", "c2", json!([]), 2), ("vacation", "v1", json!([]), 1)], "{at}");
    assert_eq!((at[1]["at"].clone(), at[3]["at"].clone()), (json!([w.bob_copy]), json!([format!("alice/{}", w.own)])), "{at}");
    assert_eq!(c.get_json("/api/categories/views?scope=task&name=Ausflug").await.ok().json(), json!([]), "tasks are in no such view");
    // y1 and v1 go, c1 keeps its other category, c2 was not chosen; an id of a rule without the category changes nothing
    c.json(Method::POST, "/api/categories/edit", json!({ "scope": "event", "name": "Ausflug", "apply": true, "views": ["y1", "y2", "c1", "v1", "nope"] })).await.ok();
    let now = crate::domain::views::load(&w.app.state.db, "alice").await.unwrap();
    let ids = |r: &[crate::domain::views::Rule]| r.iter().map(|r| format!("{}:{}", r.id, r.categories.join("+"))).collect::<Vec<_>>();
    assert_eq!((ids(&now.year.rules), ids(&now.countdown.rules), ids(&now.vacation.rules)), (vec!["y2:Meins".into()], vec!["c1:Meins".into(), "c2:Ausflug".into()], vec![]));
    // undo: events and view rules back together
    let h = c.get_json("/api/history").await.ok().json();
    let id = h["changes"].as_array().unwrap().last().unwrap()["id"].as_i64().unwrap();
    c.json(Method::POST, &format!("/api/history/{id}/undo"), json!({})).await.ok();
    assert_eq!(cats_of(&w.app, "alice", &w.own, "a2").await, "CATEGORIES:Ausflug,Meins");
    assert_eq!(crate::domain::views::load(&w.app.state.db, "alice").await.unwrap(), v);
}

#[tokio::test]
async fn a_rename_ignores_the_view_choice_and_moves_every_view_rule() {
    let w = world().await;
    let mut c = w.app.login("alice").await;
    let mut v = crate::domain::views::load(&w.app.state.db, "alice").await.unwrap();
    v.year.rules = vec![crate::domain::views::Rule { id: "y1".into(), categories: vec!["Meins".into()], ..Default::default() }];
    crate::domain::views::save(&w.app.state.db, "alice", &v).await.unwrap();
    c.json(Method::POST, "/api/categories/edit", json!({ "scope": "event", "name": "Meins", "to": "Mir", "apply": true, "views": ["y1"] })).await.ok();
    assert_eq!(crate::domain::views::load(&w.app.state.db, "alice").await.unwrap().year.rules[0].categories, ["Mir"]);
}
