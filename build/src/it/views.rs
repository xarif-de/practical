//! View configurations through `/api/views` and the three views they drive (`domain::views`): own rules, what a
//! sharer offers, what a sharee adopts, and that an offered rule never reaches past the sharer's calendars.

use super::seed::{seed, seed_shared};
use crate::testkit::vevent;
use axum::http::{Method, StatusCode};
use serde_json::json;

const PLANNER: &str = "/calendar?view=planner&date=2026-10-14";

#[tokio::test]
async fn own_rules_drive_year_view_countdown_and_vacation_planner() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    // no row yet: the former default, the category "Urlaub", in each view
    let d = c.get_json("/api/views").await.ok().json();
    assert_eq!((d["config"]["year"]["rules"][0]["categories"][0].as_str(), d["config"]["countdown"]["rules"][0]["icon"].as_str(), d["config"]["vacation"]["share"].as_bool()), (Some("Urlaub"), Some("luggage"), Some(false)));
    assert!(d["calendars"].as_array().unwrap().iter().any(|x| x["key"] == format!("alice/{}", s.privat) && x["name"] == "Privat"), "{d}");
    c.get(PLANNER).await.ok().has("data-date=\"2026-10-27\" title=\"Urlaub Ostsee\"><b>27</b><s>D</s><span class=\"u\" style=\"--u:#32ade6\">");

    let mut cfg = d["config"].clone();
    cfg["year"]["rules"] = json!([{ "name": "Ferien", "categories": ["urlaub", "Reise"], "color": "#FF9F0A", "icon": "plane" }]);
    cfg["countdown"]["rules"] = json!([{ "categories": [], "cals": [format!("alice/{}", s.arbeit)], "icon": "heart" }]);
    cfg["vacation"]["days"] = json!(30);
    let r = c.json(Method::PUT, "/api/views", cfg.clone()).await.ok().json();
    let rule = &r["config"]["year"]["rules"][0];
    assert_eq!((rule["color"].as_str(), rule["id"].as_str().map(str::len)), (Some("#ff9f0a"), Some(8)), "colour normalised, an id made");
    let p = c.get(PLANNER).await.ok().body.clone();
    assert!(p.contains("<span class=\"u\" style=\"--u:#ff9f0a\"><svg class=\"ico\""), "{p}");
    assert!(p.contains("i-plane\"/></svg>Ferien</span>"), "the legend names the rule: {p}");
    // countdown: the events of Arbeit (the calendar rule) with its icon; the weekly standup once, at its next date
    let cd = c.get("/calendar?view=countdown&date=2026-10-14").await.ok().body.clone();
    assert!(cd.contains("i-heart") && cd.matches("<h3>Standup</h3>").count() == 1, "{cd}");
    let v = c.get("/calendar?view=vacation&date=2026-10-14").await.ok().body.clone();
    assert!(v.contains("<span>Resturlaub von 30</span>") && v.contains("<a href=\"/settings#views-vacation\">"), "{}", &v[v.find("class=\"grid2\"").unwrap_or(0)..]);

    // a rule that names neither a category nor a calendar would mark everything: refused, nothing stored
    let mut bad = r["config"].clone();
    bad["year"]["rules"] = json!([{ "categories": [" "] }]);
    let r2 = c.json(Method::PUT, "/api/views", bad).await;
    assert_eq!(r2.status, StatusCode::BAD_REQUEST, "{}", r2.body);
    assert_eq!(c.get_json("/api/views").await.ok().json()["config"], r["config"]);
    // the preferences' autosave rewrites its own row only
    c.post_form_json("/settings/prefs", &[("lang", "de"), ("scheme", "light")]).await.ok();
    assert_eq!(c.get_json("/api/views").await.ok().json()["config"], r["config"]);
    // the settings page counts the rules per view
    c.get("/settings").await.ok().has("id=\"v-views-year\">1 Regel</span>").has("id=\"v-views\">3 Regeln</span>");
}

#[tokio::test]
async fn offered_rules_reach_only_the_sharers_calendars_and_only_when_adopted() {
    let w = seed_shared().await;
    let app = &w.s.app;
    // dave's own calendar holds an event of the same category: alice's rule must never mark it
    let own = app.calendar("dave", "Daves", "#5856d6", &["VEVENT"]).await;
    app.put_ics("dave", &own, "eigen", &vevent("eigen", "Daves Urlaub", "DTSTART;VALUE=DATE:20261110\nDTEND;VALUE=DATE:20261112\nCATEGORIES:Urlaub")).await;
    // nothing is offered until alice chooses to (her row does not exist yet: the default)
    let mut dave = app.login("dave").await;
    assert_eq!(dave.get_json("/api/views").await.ok().json()["people"][0]["offer"]["year"], json!([]));
    let mut alice_c = app.login("alice").await;
    let mut a = alice_c.get_json("/api/views").await.ok().json()["config"].clone();
    a["year"]["share"] = json!(true);
    alice_c.json(Method::PUT, "/api/views", a).await.ok();
    let d = dave.get_json("/api/views").await.ok().json();
    let alice = d["people"].as_array().unwrap().iter().find(|p| p["id"] == "alice").expect("alice shares Privat with dave").clone();
    assert_eq!(alice["label"], "Alice Beispiel");
    assert_eq!(alice["offer"]["year"][0]["categories"], json!(["Urlaub"]));
    assert!(alice["offer"]["vacation"].is_null(), "vacation is offered only when alice says so: {alice}");
    // dave without own year rules, alice's adopted with his own colour
    let mut cfg = d["config"].clone();
    cfg["year"]["rules"] = json!([]);
    cfg["year"]["adopt"] = json!({ "alice": { alice["offer"]["year"][0]["id"].as_str().unwrap(): { "on": true, "color": "#123456" } }, "carol": { "x": { "on": true } } });
    let r = dave.json(Method::PUT, "/api/views", cfg).await.ok().json();
    assert!(r["config"]["year"]["adopt"].get("carol").is_none(), "a choice about someone who shares nothing with dave goes");
    let p = dave.get(PLANNER).await.ok().body.clone();
    assert!(p.contains("title=\"Urlaub Ostsee\"><b>27</b><s>D</s><span class=\"u\" style=\"--u:#123456\">"), "{p}");
    assert!(p.contains("Urlaub <small>(Alice Beispiel)</small></span>"), "{p}");
    let nov = dave.get("/calendar?view=planner&date=2026-11-10").await.ok().body.clone();
    assert!(nov.contains("title=\"Daves Urlaub\"><b>10</b><s>D</s><span>Daves Urlaub</span>"), "alice's rule leaves dave's own calendar alone: {nov}");

    // vacation: offered once alice shares it, shown once dave picks her
    let mut a = alice_c.get_json("/api/views").await.ok().json()["config"].clone();
    a["vacation"]["share"] = json!(true);
    a["vacation"]["days"] = json!(28);
    alice_c.json(Method::PUT, "/api/views", a.clone()).await.ok();
    let vac = "/calendar?view=vacation&date=2026-10-14";
    assert!(!dave.get(vac).await.ok().body.contains("data-l=\"Urlaub · Alice Beispiel\""), "not picked yet");
    let mut cfg = r["config"].clone();
    cfg["vacation"]["people"] = json!({ "alice": true });
    dave.json(Method::PUT, "/api/views", cfg).await.ok();
    // 26.10.–30.10.: five workdays (Reformationstag is a Saturday)
    dave.get(vac).await.ok().has("data-l=\"Urlaub · Alice Beispiel\"").has("<li><b>Alice Beispiel</b> — 5 Urlaubstage geplant · 23 Resturlaub von 28</li>");
    a["vacation"]["share"] = json!(false);
    alice_c.json(Method::PUT, "/api/views", a).await.ok();
    assert!(!dave.get(vac).await.ok().body.contains("data-l=\"Urlaub · Alice Beispiel\""), "withdrawn");

    // someone with no share from alice learns nothing of her rules
    let mut carol = app.login("carol").await;
    assert_eq!(carol.get_json("/api/views").await.ok().json()["people"], json!([]));
}

/// The vacation planner's planned-days figure (its first KPI)
fn planned(body: &str) -> i64 {
    let k = "class=\"grid2\"><div class=\"kpi\"><div><b>";
    let at = body.find(k).unwrap_or_else(|| panic!("no kpi: {body}")) + k.len();
    body[at..].split('<').next().unwrap().parse().unwrap()
}

/// The vacation planner's bridge-day list. The running year's leaves out the days before today (the real clock), so the
/// tests ask for one far ahead: 2099, whose dates from March on fall on the weekdays of 2026.
fn bridges(body: &str) -> &str {
    let at = body.find("class=\"ybox brg\"").unwrap_or_else(|| panic!("no bridge box: {body}"));
    &body[at..at + body[at..].find("</ul>").unwrap()]
}

#[tokio::test]
async fn hiding_public_holidays_in_the_filter_keeps_the_days_off() {
    let s = seed().await;
    let app = &s.app;
    // Mon 16.–Fri 20.11.2026 over Buß- und Bettag (Wed 18.11., DE-SN): 4 vacation days, plus the seed's 26.–30.10. (5)
    app.put_ics("alice", &s.privat, "nov", &vevent("nov", "Urlaub Herbst", "DTSTART;VALUE=DATE:20261116\nDTEND;VALUE=DATE:20261121\nCATEGORIES:Urlaub")).await;
    // 2099: a holiday on a Tuesday → the Monday is a bridge day
    crate::domain::holidays::cache_put_for_test(&app.state, "DE", "DE-SN", 2099, "public2-de", &json!([{ "start": "2099-06-02", "end": "2099-06-02", "name": "Testfeiertag", "kind": "public", "nationwide": true, "source": "test", "regions": [] }]).to_string()).await;
    let mut c = app.login("alice").await;
    let (y26, y99) = ("/calendar?view=vacation&date=2026-10-14", "/calendar?view=vacation&date=2099-03-01");
    assert_eq!(planned(&c.get(y26).await.ok().body.clone()), 9);
    assert!(bridges(&c.get(y99).await.ok().body.clone()).contains("Testfeiertag"));
    assert_eq!(c.json(Method::POST, "/settings/holiday-display", json!({ "public": false })).await.status, StatusCode::NO_CONTENT);
    let off = c.get(y26).await.ok().body.clone();
    assert!(!off.contains("class=\"bar hol\""), "the filter hides the holiday lane");
    assert_eq!(planned(&off), 9, "Buß- und Bettag stays a day off");
    assert!(bridges(&c.get(y99).await.ok().body.clone()).contains("Testfeiertag"), "the bridge day stays");
}

#[tokio::test]
async fn a_whole_country_is_off_on_nationwide_holidays_only() {
    let s = seed().await;
    let app = &s.app;
    let mut p = crate::domain::prefs::get(&app.state.db, "alice").await.unwrap();
    p.public_regions = Some("DE".into());
    crate::domain::prefs::set(&app.state.db, "alice", &p).await.unwrap();
    // two Thursdays: one holiday in all of Germany, one in Bavaria only
    crate::domain::holidays::cache_put_for_test(&app.state, "DE", "", 2099, "public2-de", &json!([
        { "start": "2099-12-24", "end": "2099-12-24", "name": "Landesweiter Testtag", "kind": "public", "nationwide": true, "source": "test", "regions": [] },
        { "start": "2099-11-19", "end": "2099-11-19", "name": "Bayerischer Testtag", "kind": "public", "nationwide": false, "source": "test", "regions": ["DE-BY"] }
    ]).to_string()).await;
    app.put_ics("alice", &s.privat, "nov", &vevent("nov", "Urlaub Herbst", "DTSTART;VALUE=DATE:20991116\nDTEND;VALUE=DATE:20991121\nCATEGORIES:Urlaub")).await;
    let mut c = app.login("alice").await;
    let v = c.get("/calendar?view=vacation&date=2099-10-14").await.ok().body.clone();
    assert!(v.contains("title=\"Bayerischer Testtag (BY)\""), "the lane still shows it: {v}");
    assert_eq!(planned(&v), 5, "16.–20.11. (5): a Bavarian holiday is no day off in all of Germany");
    let b = bridges(&v);
    assert!(b.contains("Landesweiter Testtag") && !b.contains("Bayerischer Testtag"), "{b}");
}

#[tokio::test]
async fn a_rule_names_each_calendar_once() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let mut cfg = c.get_json("/api/views").await.ok().json()["config"].clone();
    let (a, b) = (format!("alice/{}", s.arbeit), format!("alice/{}", s.privat));
    cfg["countdown"]["rules"] = json!([{ "categories": [], "cals": [a, b, a, b], "icon": "heart" }]);
    let r = c.json(Method::PUT, "/api/views", cfg).await.ok().json();
    assert_eq!(r["config"]["countdown"]["rules"][0]["cals"], json!([a, b]));
}

/// Holiday cache rows for alice's region DE-SN in German (her language): (date, name), one day each.
async fn holidays(app: &crate::testkit::TestApp, year: i32, kind: &str, list: &[(&str, &str)]) {
    let v: Vec<serde_json::Value> = list.iter().map(|(d, n)| json!({ "start": d, "end": d, "name": n, "kind": kind, "nationwide": kind == "public", "source": "test", "regions": [] })).collect();
    crate::domain::holidays::cache_put_for_test(&app.state, "DE", "DE-SN", year, &format!("{kind}2-de"), &serde_json::Value::Array(v).to_string()).await;
}

/// The countdown counts from today whatever date is picked (it showed the picked year's items), and reaches a year
/// ahead into next year's public holidays too (in December it had none); next year's Neujahr stands for the new year.
#[tokio::test]
async fn the_countdown_counts_from_today_into_next_years_holidays() {
    use chrono::{Datelike, Duration};
    let s = seed().await;
    let today = crate::clock::today_in(&chrono_tz::Europe::Berlin);
    let (y, ny) = (today.year(), today.year() + 1);
    let soon = today + Duration::days(5);
    s.app.put_ics("alice", &s.privat, "bald", &vevent("bald", "Reise Bald", &format!("DTSTART;VALUE=DATE:{}\nDTEND;VALUE=DATE:{}\nCATEGORIES:Urlaub", soon.format("%Y%m%d"), (soon + Duration::days(1)).format("%Y%m%d")))).await;
    // the seed's rows stay for 2026; every other year read gets its own (no view asks OpenHolidays)
    for yr in (y - 2..=ny + 2).filter(|yr| *yr != 2026) {
        holidays(&s.app, yr, "public", &[]).await;
        holidays(&s.app, yr, "school", &[]).await;
    }
    holidays(&s.app, ny, "public", &[(&format!("{ny}-01-01"), "Neujahr Test")]).await;
    let mut c = s.app.login("alice").await;
    for picked in [today.to_string(), format!("{ny}-06-01"), format!("{}-06-01", y - 2)] {
        let b = c.get(&format!("/calendar?view=countdown&date={picked}&fragment=1")).await.ok().body.clone();
        assert!(b.contains("<h3>Reise Bald</h3>"), "{picked}: {b}");
        // (on 1 Jan of a leap year next year's lies 366 days ahead: past the wall's year)
        if (chrono::NaiveDate::from_ymd_opt(ny, 1, 1).unwrap() - today).num_days() <= 365 {
            assert!(b.contains("<h3>Neujahr Test</h3>") && !b.contains("<h3>Neues Jahr</h3>"), "{picked}: next year's holiday, once: {b}");
        }
    }
    // without next year's holidays the new year keeps its own tile
    holidays(&s.app, ny, "public", &[]).await;
    let b = c.get(&format!("/calendar?view=countdown&date={today}&fragment=1")).await.ok().body.clone();
    assert!(b.contains("<h3>Neues Jahr</h3>"), "{b}");
}

/// The free weekends at the year's edge: Sat 31 Dec 2022 is followed by Sun 1 Jan 2023 (its entry makes it busy); Sat
/// 30 Dec 2028 by Mon 1 Jan 2029 (a holiday: long); Sat 1 Jan 2022 follows Fri 31 Dec 2021 (a holiday: long).
#[tokio::test]
async fn weekends_at_the_year_boundary_look_into_the_next_and_last_year() {
    let s = seed().await;
    for yr in [2021, 2022, 2023, 2027, 2028, 2029] {
        holidays(&s.app, yr, "public", &[]).await;
        holidays(&s.app, yr, "school", &[]).await;
    }
    holidays(&s.app, 2021, "public", &[("2021-12-31", "Silvestertesttag")]).await;
    holidays(&s.app, 2028, "public", &[("2028-05-01", "Tag der Arbeit")]).await;
    holidays(&s.app, 2029, "public", &[("2029-01-01", "Neujahr")]).await;
    s.app.put_ics("alice", &s.privat, "nyd", &vevent("nyd", "Neujahrsbrunch", "DTSTART;TZID=Europe/Berlin:20230101T110000\nDTEND;TZID=Europe/Berlin:20230101T130000")).await;
    let mut c = s.app.login("alice").await;
    let cell = |b: &str, d: &str| {
        let at = b.find(&format!("data-date=\"{d}\"")).unwrap_or_else(|| panic!("no cell {d}"));
        let st = b[..at].rfind("<div class=\"we ").unwrap();
        b[st..at + b[at..].find("</div>").unwrap()].to_string()
    };
    let b = c.get("/calendar?view=weekends&date=2028-06-01&fragment=1").await.ok().body.clone();
    assert!(cell(&b, "2028-04-29").contains(" long"), "control: Monday 1 May");
    assert!(cell(&b, "2028-12-30").contains(" long"), "{}", cell(&b, "2028-12-30"));
    let b = c.get("/calendar?view=weekends&date=2022-06-01&fragment=1").await.ok().body.clone();
    let last = cell(&b, "2022-12-31");
    assert!(last.contains("we busy") && last.contains("Neujahrsbrunch"), "{last}");
    assert!(cell(&b, "2022-01-01").contains(" long"), "{}", cell(&b, "2022-01-01"));
    assert!(!cell(&b, "2022-01-08").contains(" long"), "control: an ordinary weekend");
}

/// The year in numbers counts per ISO week of the year's own ISO year: 30 Dec 2025 lies in week 1 of 2026 and 1 Jan
/// 2027 in week 53 of 2026 — neither joins the shown year's week 1 or 53.
#[tokio::test]
async fn numbers_count_weeks_of_the_years_own_iso_year() {
    let s = seed().await;
    for yr in [2025, 2027] {
        holidays(&s.app, yr, "public", &[]).await;
        holidays(&s.app, yr, "school", &[]).await;
    }
    s.app.put_ics("alice", &s.privat, "n1", &vevent("n1", "Neujahrstermin", "DTSTART;TZID=Europe/Berlin:20250101T100000\nDTEND;TZID=Europe/Berlin:20250101T110000")).await;
    s.app.put_ics("alice", &s.privat, "n2", &vevent("n2", "Jahresendtermin", "DTSTART;TZID=Europe/Berlin:20251230T100000\nDTEND;TZID=Europe/Berlin:20251230T110000")).await;
    s.app.put_ics("alice", &s.privat, "j1", &vevent("j1", "Jahresanfang", "DTSTART;TZID=Europe/Berlin:20270101T110000\nDTEND;TZID=Europe/Berlin:20270101T120000")).await;
    let mut c = s.app.login("alice").await;
    let l = crate::testkit::lang("de");
    let bar = |b: &str, w: u32| {
        let k = format!("title=\"{}: ", l.week_short(w));
        let at = b.find(&k).unwrap_or_else(|| panic!("no bar {w}"));
        b[at + k.len()..at + k.len() + b[at + k.len()..].find('"').unwrap()].to_string()
    };
    let b = c.get("/calendar?view=numbers&date=2025-06-01&fragment=1").await.ok().body.clone();
    assert_eq!(bar(&b, 1), "1", "week 1 of 2025 holds 1 Jan only");
    let b = c.get("/calendar?view=numbers&date=2027-06-01&fragment=1").await.ok().body.clone();
    assert_eq!(bar(&b, 53), "0", "2027 has no week 53");
}

/// The weekends view reads the year before or after only where its first or last weekend touches it: 2026 (Thu 1 Jan,
/// Thu 31 Dec) reads 2026 alone, 2022 (Sat 1 Jan, Sat 31 Dec) both neighbours, 2028 (Sat 1 Jan, Sun 31 Dec) too, 2027
/// (Fri 1 Jan, Fri 31 Dec) neither. Each read may be a network fetch on a cold cache.
#[tokio::test]
async fn weekends_read_the_neighbouring_years_only_where_a_weekend_touches_them() {
    let s = seed().await;
    for yr in 2021..=2029 {
        if yr != 2026 {
            holidays(&s.app, yr, "public", &[]).await;
            holidays(&s.app, yr, "school", &[]).await;
        }
    }
    let mut c = s.app.login("alice").await;
    for (year, read) in [(2026, vec![2026]), (2027, vec![2027]), (2022, vec![2021, 2022, 2023]), (2028, vec![2027, 2028, 2029])] {
        s.app.state.caches.holidays.clear();
        c.get(&format!("/calendar?view=weekends&date={year}-06-01&fragment=1")).await.ok();
        assert_eq!(s.app.state.caches.holidays.years_read("DE", "DE-SN"), read, "{year}");
    }
}
