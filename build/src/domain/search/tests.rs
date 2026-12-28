use super::*;

#[test]
fn date_queries() {
    let today = NaiveDate::from_ymd_opt(2026, 9, 15).unwrap();
    assert_eq!(parse_date_query("2027", today).unwrap().date, NaiveDate::from_ymd_opt(2027, 1, 1).unwrap());
    assert_eq!(parse_date_query("März", today).unwrap().date, NaiveDate::from_ymd_opt(2026, 3, 1).unwrap());
    assert_eq!(parse_date_query("3. März 2027", today).unwrap().date, NaiveDate::from_ymd_opt(2027, 3, 3).unwrap());
    assert_eq!(parse_date_query("15.09.", today).unwrap().date, NaiveDate::from_ymd_opt(2026, 9, 15).unwrap());
    assert_eq!(parse_date_query("1.1.27", today).unwrap().date, NaiveDate::from_ymd_opt(2027, 1, 1).unwrap());
    assert!(parse_date_query("Zahnarzt", today).is_none());
    assert_eq!(parse_date_query("sep 2027", today).unwrap().view, "month");
}

#[test]
fn folding_and_scopes() {
    assert_eq!(fold("Müller Straße ÉTÉ"), "muller strasse ete");
    assert_eq!(split_scope("termin: Zahnarzt"), (Some("event"), " Zahnarzt"));
    assert_eq!(split_scope("Kontakt:anna"), (Some("contact"), "anna"));
    assert_eq!(split_scope("todo: x").0, Some("task"));
    assert_eq!(split_scope("12:30 Treffen"), (None, "12:30 Treffen"));
}

fn doc(text: &str) -> Doc {
    Doc { fields: vec![Field::new("t", text, 1.0)], ..Default::default() }
}
fn score(q: &str, text: &str) -> f32 {
    score_doc(&Query::new(q), &doc(text)).score
}
/// the exact pass only (typos are the fallback)
fn strict(q: &str, text: &str) -> f32 {
    score_doc(&Query { tier: 0, ..Query::new(q) }, &doc(text)).score
}

#[test]
fn ranking_by_match_kind() {
    // one query against different fields: the whole field, its start, a word, a word's start, inside a word, a typo
    let order = [score("zahnarzt", "Zahnarzt"), score("zahnarzt", "Zahnarzt Weber"), score("zahnarzt", "Termin Zahnarzt"), score("zahnarzt", "Termin Zahnarztpraxis"), score("zahnarzt", "Kinderzahnarzt"), score("zahnartz", "Termin Zahnarzt")];
    assert!(order.windows(2).all(|w| w[0] > w[1]) && order[5] > 0.0, "{order:?}");
    assert_eq!(score("zahnarzt weber", "Zahnarzt"), 0.0, "every word must match");
    assert!(score("muller", "Müller") > 0.9, "diacritics fold");
    assert_eq!(score("xy", "Zahnarzt"), 0.0);
    assert!(score("dietmarstein", "Dietmar Steinbach") > score("steinba", "Dietmar Steinbach") * 0.8, "words run together");
    assert_eq!(score("marstein", "Dietmar Steinbach"), 0.0, "run together only from a word's start");
    assert_eq!(score("dietm", "Dietmar Steinbach") > 0.0, true);
    let chain = score("dietstein", "Dietmar Steinbach");
    assert!(chain > 0.0 && chain < score("dietmarstein", "Dietmar Steinbach"), "starts of consecutive words: {chain}");
    assert!(score("chrstein", "Christin Steinbach") > 0.0);
    assert_eq!(strict("dstein", "Dietmar Steinbach"), 0.0, "a part needs 2 letters");
    assert_eq!(strict("urlab", "Urlaubs-Abrechnung"), 0.0, "the last part needs 3 letters");
    let loose = |q: &str, d: &Doc| score_doc(&Query { tier: 2, ..Query::new(q) }, d).score;
    assert!(loose("zahnarzt weber", &doc("Zahnarzt")) > 0.0 && score("zahnarzt weber", "Zahnarzt") == 0.0, "the loosest tier lets half the words go missing");
    assert_eq!(loose("zahnarzt weber meier", &doc("Zahnarzt")), 0.0, "but not more than half");
    let note = Doc { fields: vec![Field::new("t", "x", 1.0), Field::new("note", "abgesagt", 0.4)], ..Default::default() };
    assert!(loose("abgesagx", &note) > 0.0, "the loosest tier allows typos everywhere");
    assert_eq!(loose("zugesagt", &note), 0.0, "a typo keeps the first letter");
    assert_eq!(strict("dietbach", "Dietmar Steinbach"), 0.0, "no skipped word, starts only");
    let d = Doc { fields: vec![Field::new("t", "Zahnarzt", 1.0), Field::collection("Familie")], ..Default::default() };
    assert!(score_doc(&Query::new("familie zahn"), &d).score > 0.0 && score_doc(&Query::new("familie"), &d).score == 0.0, "a collection name only narrows");
    let bday = DateField::vcard("bday", "1987-11-17", 0.95).unwrap();
    assert!(bday.hits((Some(1987), 11, 17)) && bday.hits((None, 11, 17)) && !bday.hits((Some(1988), 11, 17)));
    assert!(DateField::vcard("bday", "--11-17", 1.0).unwrap().hits((Some(2030), 11, 17)), "a date without a year");
    assert_eq!(date_parts("17.11.1987"), Some((Some(1987), Some(11), Some(17))));
    let long = format!("{} Zahnarzt abgesagt {}", "x".repeat(300), "y".repeat(300));
    let c = crop(&long, &["abgesagt"]);
    assert!(c.contains("abgesagt") && c.starts_with('…') && c.ends_with('…') && c.chars().count() <= 122, "{c}");
    assert!(score("chrstinb", "Christin Steinbach") > score("chrstinb", "Christine Ackermann"), "letters in order break the tie");
    assert!(score("chrstinbach", "Christin Steinbach") > 0.0, "letters left out");
    assert!(score("chrstinb", "Christin Steinbach") > score("chrstinb", "Christian Berger"), "a typo of a whole word beats letters left out");
    assert_eq!(strict("christina", "Christin Altersvorsorge"), 0.0, "one letter of the next word is no joined match");
    assert_eq!(score("chrstinbach", "Christine Ackermann"), 0.0);
    let note = Doc { fields: vec![Field::new("t", "Einkauf", 1.0), Field::new("note", "Christin Steinbach kommt", 0.4)], ..Default::default() };
    assert_eq!(score_doc(&Query::new("chrstinbach"), &note).score, 0.0, "no fuzzy kinds in a note");
    assert_eq!(score_doc(&Query::new("zugesagt"), &Doc { fields: vec![Field::new("t", "x", 1.0), Field::new("note", "abgesagt", 0.4)], ..Default::default() }).score, 0.0, "no typos in a note");
    let m = score_doc(&Query::new("chrstinb"), &doc("Christin Steinbach"));
    assert_eq!((m.hits[0].kind, m.hits[0].typo.as_deref()), (Kind::Typo, Some("christin")));
    assert!(score("kalnder", "Kalender") > 0.0, "one edit below 8 letters");
    let m = score_doc(&Query::new("kalner"), &doc("Kalender"));
    assert!(m.score > 0.0 && m.hits[0].kind == Kind::Gaps, "two edits on 6 letters are no typo, but letters left out");
    assert_eq!(score("demo", "devops"), 0.0, "no typos below 5 letters");
    assert_eq!(score("kalner", "Termin Zahnarzt"), 0.0);
    assert!(score("0171 234", "x") == 0.0 && score_doc(&Query::new("234"), &Doc { digits: vec!["01712345".into()], ..doc("Anna") }).score > 0.0, "digits match phone numbers");
}

fn ev(title: &str, days_ago: &[i64], cancelled: bool) -> EvDoc {
    let now = NaiveDate::from_ymd_opt(2026, 9, 15).unwrap().and_hms_opt(12, 0, 0).unwrap();
    let mut occ: Vec<(NaiveDateTime, String)> = days_ago.iter().map(|d| (now - Duration::days(*d), format!("t{d}"))).collect();
    occ.sort();
    EvDoc { key: format!("k/{title}/{}", days_ago.first().unwrap_or(&0)), uid: String::new(), summary: title.into(), color: String::new(), cal_name: String::new(), cancelled, occ, older: 0, doc: Doc { fields: vec![Field::new("title", title, 1.0)], ..Default::default() } }
}

fn suggest_titles(evs: &[EvDoc], q: &str) -> Vec<(String, usize)> {
    let now = NaiveDate::from_ymd_opt(2026, 9, 15).unwrap().and_hms_opt(12, 0, 0).unwrap();
    let mut query = Query::new(q);
    query.tier = 1;
    suggestions(evs, &query, now, 3).into_iter().map(|s| (s.summary, s.count)).collect()
}

#[test]
fn suggestions_rank_by_frequency_before_the_exact_title() {
    let evs = vec![
        ev("Zahnarzt", &[40], false),
        ev("Zahnarzt Kontrolle", &[10, 100, 200], false),
        ev("zahnarzt kontrolle", &[300], false), // same title, another event: counted together
        ev("Zahnarztpraxis", &[5, 6], false),
        ev("Zahnreinigung", &[1, 2, 3, 4, 5], false), // no match for "zahnarzt"
        ev("Zahnarzt Notdienst", &[-3], false),     // only in the future: no template
        ev("Zahnarzt abgesagt", &[1, 2, 3, 4, 5, 6], true), // cancelled
    ];
    assert_eq!(suggest_titles(&evs, "zahnarzt"), vec![("Zahnarzt Kontrolle".into(), 4), ("Zahnarztpraxis".into(), 2), ("Zahnarzt".into(), 1)]);
}

#[test]
fn suggestions_take_the_latest_occurrence_and_drop_typos_beside_clear_matches() {
    let evs = vec![ev("Yoga", &[30], false), ev("Yoga", &[2, 9], false), ev("Yogo Kurs", &[1, 2, 3, 4], false), ev("Kalender pflegen", &[7], false)];
    let now = NaiveDate::from_ymd_opt(2026, 9, 15).unwrap().and_hms_opt(12, 0, 0).unwrap();
    let mut q = Query::new("yoga");
    q.tier = 1;
    let s = suggestions(&evs, &q, now, 3);
    assert_eq!(s.len(), 1, "a typo (.5) falls below a whole word's floor");
    assert_eq!((s[0].count, s[0].key.as_str(), s[0].time.as_str()), (3, "k/Yoga/2", "t2"));
    assert_eq!(suggest_titles(&evs, "kalnder"), vec![("Kalender pflegen".into(), 1)], "a typo alone is still offered");
}

#[test]
fn category_filters_split_off() {
    let f = |c: &[&str], s: &[&str], r: &str| Filters { cats: c.iter().map(|x| x.to_string()).collect(), sources: s.iter().map(|x| x.to_string()).collect(), rest: r.into(), ..Default::default() };
    assert_eq!(split_filters("category:Geschäftlich"), f(&["geschaftlich"], &[], ""));
    assert_eq!(split_filters("zahn Kategorie:\"Team Ost\" arzt catégorie: Privat"), f(&["team ost", "privat"], &[], "zahn arzt"));
    assert_eq!(split_filters("uhrzeit:10 category:"), f(&[], &[], "uhrzeit:10"), "other words with a colon stay");
    assert_eq!(split_filters("source:Privat zahn Quelle:\"Familie (Gruppe)\" category:Rad"), f(&["rad"], &["privat", "familie (gruppe)"], "zahn"));
    let t = split_filters("title:\"Büro  Köln\" farbe:#0AF Color:tomato colour:nope title:\"\" titel:");
    assert_eq!((t.titles, t.colors, t.rest), (vec!["buro koln".to_string(), String::new()], vec!["#00aaff".to_string(), "#ff6347".into(), "nope".into()], String::new()));
}

/// An occurrence changed on its own (RECURRENCE-ID) is found by its own title and place, and its hit is that
/// occurrence (its day, its title); the series is found once by its own title with its own occurrences, also where
/// such an occurrence comes first; a date query on that day finds the occurrence. The old corpus took every text of
/// the first occurrence only.
#[tokio::test]
async fn an_occurrence_changed_on_its_own_is_found_by_its_own_texts() {
    use crate::testkit::{TestApp, ics};
    let app = TestApp::new().await;
    app.user("alice", "Alice").await;
    let cal = app.calendar("alice", "Kal", "#0a84ff", &["VEVENT"]).await;
    // relative to the real clock: the corpus is today ± 730 days
    let d0 = crate::clock::today_in(&chrono_tz::Europe::Berlin) + Duration::days(7);
    let f = |d: NaiveDate| d.format("%Y%m%d").to_string();
    let (a, b) = (f(d0), f(d0 + Duration::days(14)));
    app.put_ics("alice", &cal, "jf", &ics(&format!("BEGIN:VEVENT\nUID:jf\nDTSTAMP:20260901T000000Z\nSUMMARY:Jourfix\nLOCATION:Raum 1\nDTSTART;TZID=Europe/Berlin:{a}T090000\nDTEND;TZID=Europe/Berlin:{a}T100000\nRRULE:FREQ=WEEKLY;COUNT=6\nEND:VEVENT\nBEGIN:VEVENT\nUID:jf\nDTSTAMP:20260901T000000Z\nRECURRENCE-ID;TZID=Europe/Berlin:{b}T090000\nSUMMARY:Sondertermin Budget\nLOCATION:Kantine\nDTSTART;TZID=Europe/Berlin:{b}T090000\nDTEND;TZID=Europe/Berlin:{b}T100000\nEND:VEVENT"))).await;
    app.put_ics("alice", &cal, "wr", &ics(&format!("BEGIN:VEVENT\nUID:wr\nDTSTAMP:20260901T000000Z\nSUMMARY:Wochenrunde\nDTSTART;TZID=Europe/Berlin:{a}T140000\nDTEND;TZID=Europe/Berlin:{a}T150000\nRRULE:FREQ=WEEKLY;COUNT=4\nEND:VEVENT\nBEGIN:VEVENT\nUID:wr\nDTSTAMP:20260901T000000Z\nRECURRENCE-ID;TZID=Europe/Berlin:{a}T140000\nSUMMARY:Auftakt Zeppelin\nDTSTART;TZID=Europe/Berlin:{a}T140000\nDTEND;TZID=Europe/Berlin:{a}T150000\nEND:VEVENT"))).await;
    let mut c = app.login("alice").await;
    let hits = |v: serde_json::Value| v["events"].as_array().unwrap().iter().map(|e| format!("{} {} {}", e["summary"].as_str().unwrap(), e["date"].as_str().unwrap(), e["count"])).collect::<Vec<_>>();
    let other = (d0 + Duration::days(14)).to_string();
    for q in ["Sondertermin", "Kantine", "sondertermin%20kantine"] {
        for all in ["", "&all=1&span=all"] {
            assert_eq!(hits(c.get_json(&format!("/api/search?q={q}{all}")).await.ok().json()), [format!("Sondertermin Budget {other} 1")], "{q}{all}");
        }
    }
    assert_eq!(hits(c.get_json("/api/search?q=Jourfix").await.ok().json()), [format!("Jourfix {d0} 5")]);
    assert_eq!(hits(c.get_json("/api/search?q=Wochenrunde").await.ok().json()), [format!("Wochenrunde {} 3", d0 + Duration::days(7))]);
    assert_eq!(hits(c.get_json("/api/search?q=Zeppelin").await.ok().json()), [format!("Auftakt Zeppelin {d0} 1")]);
    let day = hits(c.get_json(&format!("/api/search?q={}", (d0 + Duration::days(14)).format("%d.%m.%Y"))).await.ok().json());
    assert!(day.contains(&format!("Sondertermin Budget {other} 1")) && !day.iter().any(|h| h.starts_with("Jourfix")), "{day:?}");
}

/// A daily series running since 2015 is offered with every past occurrence counted and yesterday's or today's as the
/// last: the suggestions read 1900 … tomorrow in one window, where the views' cap stopped the series after 2 048
/// occurrences (mid-2020).
#[tokio::test]
async fn a_long_daily_series_suggests_its_true_count_and_last_day() {
    use crate::testkit::{TestApp, vevent};
    let app = TestApp::new().await;
    let user = app.user("alice", "Alice").await;
    let cal = app.calendar("alice", "P", "#336699", &["VEVENT"]).await;
    app.put_ics("alice", &cal, "old", &vevent("old", "Yogakurs", "DTSTART;TZID=Europe/Berlin:20150101T180000\nDTEND;TZID=Europe/Berlin:20150101T190000\nRRULE:FREQ=DAILY")).await;
    app.put_ics("alice", &cal, "new", &vevent("new", "Laufgruppe", "DTSTART;TZID=Europe/Berlin:20220101T070000\nDTEND;TZID=Europe/Berlin:20220101T080000\nRRULE:FREQ=DAILY\nEXDATE;TZID=Europe/Berlin:20220102T070000")).await;
    let now = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap().and_hms_opt(12, 0, 0).unwrap();
    let d = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
    // 18:00 today is still ahead for Yoga, 07:00 today is past for Laufgruppe (one day excluded)
    for (q, n, last, time) in [("Yogakurs", (d("2026-12-13") - d("2015-01-01")).num_days() as usize + 1, "2026-12-13", "18:00"), ("Laufgruppe", (d("2026-12-14") - d("2022-01-01")).num_days() as usize, "2026-12-14", "07:00")] {
        let s = suggest(&app.state, &user, q, now, chrono_tz::Europe::Berlin, "de", 3).await.unwrap();
        let got = s.iter().find(|x| x.summary == q).map(|x| (x.count, x.last.to_string(), x.time.clone()));
        assert_eq!(got, Some((n, last.to_string(), time.to_string())), "{q}");
    }
}

/// An occurrence with its own title keeps the series' categories, people and status: a category filter and a
/// search for an attendee find it too (its date is no longer the series' document's).
#[tokio::test]
async fn an_occurrence_with_its_own_title_keeps_categories_and_people() {
    use crate::testkit::{TestApp, ics};
    let app = TestApp::new().await;
    app.user("alice", "Alice").await;
    let cal = app.calendar("alice", "Kal", "#0a84ff", &["VEVENT"]).await;
    let d0 = crate::clock::today_in(&chrono_tz::Europe::Berlin) + Duration::days(7);
    let f = |d: NaiveDate| d.format("%Y%m%d").to_string();
    let (a, b) = (f(d0), f(d0 + Duration::days(7)));
    app.put_ics("alice", &cal, "s", &ics(&format!("BEGIN:VEVENT\nUID:s\nDTSTAMP:20260901T000000Z\nSUMMARY:Planung\nCATEGORIES:Projekt Nordlicht\nATTENDEE;CN=Gundula Wegerich:mailto:gw@example.org\nDTSTART;TZID=Europe/Berlin:{a}T090000\nDTEND;TZID=Europe/Berlin:{a}T100000\nRRULE:FREQ=WEEKLY;COUNT=3\nEND:VEVENT\nBEGIN:VEVENT\nUID:s\nDTSTAMP:20260901T000000Z\nRECURRENCE-ID;TZID=Europe/Berlin:{b}T090000\nSUMMARY:Planung Sonder\nCATEGORIES:Projekt Nordlicht\nATTENDEE;CN=Gundula Wegerich:mailto:gw@example.org\nDTSTART;TZID=Europe/Berlin:{b}T090000\nDTEND;TZID=Europe/Berlin:{b}T100000\nEND:VEVENT"))).await;
    let mut c = app.login("alice").await;
    let titles = |v: serde_json::Value| { let mut t: Vec<String> = v["events"].as_array().unwrap().iter().map(|e| e["summary"].as_str().unwrap().to_string()).collect(); t.sort(); t };
    assert_eq!(titles(c.get_json("/api/search?q=category:%22Projekt%20Nordlicht%22").await.ok().json()), ["Planung", "Planung Sonder"]);
    assert_eq!(titles(c.get_json("/api/search?q=Wegerich").await.ok().json()), ["Planung", "Planung Sonder"]);
}

/// An occurrence under a title of its own is found by its own attendees, not the series'; one that changed only its
/// place stays in the series' document (found by that place, one hit).
#[tokio::test]
async fn an_occurrence_s_own_attendees_and_a_place_change_under_the_series_title() {
    use crate::testkit::{TestApp, ics};
    let app = TestApp::new().await;
    app.user("alice", "Alice").await;
    let cal = app.calendar("alice", "Kal", "#0a84ff", &["VEVENT"]).await;
    let d0 = crate::clock::today_in(&chrono_tz::Europe::Berlin) + Duration::days(7);
    let f = |d: NaiveDate| d.format("%Y%m%d").to_string();
    let (a, b, c2) = (f(d0), f(d0 + Duration::days(7)), f(d0 + Duration::days(14)));
    let ev = |extra: &str| format!("BEGIN:VEVENT\nUID:s\nDTSTAMP:20260901T000000Z\n{extra}\nEND:VEVENT");
    let body = [
        ev(&format!("SUMMARY:Beirat\nATTENDEE;CN=Ottilie Brennecke:mailto:ob@example.org\nDTSTART;TZID=Europe/Berlin:{a}T090000\nDTEND;TZID=Europe/Berlin:{a}T100000\nRRULE:FREQ=WEEKLY;COUNT=4")),
        ev(&format!("RECURRENCE-ID;TZID=Europe/Berlin:{b}T090000\nSUMMARY:Beirat extern\nATTENDEE;CN=Hartwig Quellmalz:mailto:hq@example.org\nDTSTART;TZID=Europe/Berlin:{b}T090000\nDTEND;TZID=Europe/Berlin:{b}T100000")),
        ev(&format!("RECURRENCE-ID;TZID=Europe/Berlin:{c2}T090000\nSUMMARY:Beirat\nLOCATION:Turmzimmer\nATTENDEE;CN=Ottilie Brennecke:mailto:ob@example.org\nDTSTART;TZID=Europe/Berlin:{c2}T090000\nDTEND;TZID=Europe/Berlin:{c2}T100000")),
    ]
    .join("\n");
    app.put_ics("alice", &cal, "s", &ics(&body)).await;
    let mut c = app.login("alice").await;
    let titles = |v: serde_json::Value| v["events"].as_array().unwrap().iter().map(|e| format!("{} {}", e["summary"].as_str().unwrap(), e["count"])).collect::<Vec<_>>();
    assert_eq!(titles(c.get_json("/api/search?q=Quellmalz").await.ok().json()), ["Beirat extern 1"]);
    assert_eq!(titles(c.get_json("/api/search?q=Brennecke").await.ok().json()), ["Beirat 3"]);
    assert_eq!(titles(c.get_json("/api/search?q=Turmzimmer").await.ok().json()), ["Beirat 3"]);
}

/// Many clear hits raise the floor above a word inside a title: a title or name holding every word stays all the same.
#[test]
fn a_title_holding_the_words_stays_beside_many_clear_hits() {
    let titled = |t: &str, extra: Vec<Field>| Doc { fields: std::iter::once(Field::new("title", t, 1.0)).chain(extra).collect(), ..Default::default() };
    let kept = |q: &str, d: Doc| {
        let q = Query { tier: 0, ..Query::new(q) };
        let mut all: Vec<_> = (0..12).map(|i| (0u8, i, score_doc(&q, &titled("Urlaub", vec![])))).collect();
        all.push((0, 99, score_doc(&q, &d)));
        cutoff(&mut all);
        all.iter().any(|x| x.1 == 99)
    };
    assert!(kept("urlaub", titled("Winterurlaub", vec![])));
    assert!(kept("urlaub", titled("Winterurlaub", vec![Field::new("cats", "Urlaub", 0.7)])), "its category scores better than its title");
    assert!(!kept("urlaub", titled("Packen", vec![Field::new("note", "Urlaub", 0.4)])), "a note alone falls below the floor as before");
    assert!(!kept("urlaub", titled("Packen", vec![Field::new("note", "Urlaub", 0.4), Field::collection("Urlaub")])), "a collection's name is not the entry's");
    let m = |q: &str, d: &Doc| score_doc(&Query { tier: 2, ..Query::new(q) }, d).named;
    assert!(m("urlaub steini", &titled("Winterurlaub", vec![Field::collection("Steini")])), "the collection narrows");
    assert!(!m("urluab", &titled("Urlaub", vec![])), "a typo is not the word as typed");
    assert!(!kept("urlaub", titled("Urs Laube", vec![])), "nor are the starts of two words");
    assert!(!m("urlaub meier", &titled("Winterurlaub", vec![])), "a word is missing");
}

#[tokio::test]
async fn all_results_hold_compound_titles_beside_many_equal_ones() {
    let s = crate::it::seed::seed().await;
    for i in 0..12 {
        s.app.put_ics("alice", &s.privat, &format!("u{i}"), &crate::testkit::vevent(&format!("u{i}"), "Urlaub", &format!("DTSTART;VALUE=DATE:202701{:02}", i + 1))).await;
    }
    s.app.put_ics("alice", &s.privat, "w", &crate::testkit::vevent("w", "Winterurlaub", "DTSTART;VALUE=DATE:20270201\nCATEGORIES:Urlaub")).await;
    s.app.put_ics("alice", &s.privat, "o", &crate::testkit::vevent("o", "Osterurlaub Slowenien", "DTSTART;VALUE=DATE:20270301")).await;
    let mut c = s.app.login("alice").await;
    let r = c.get_json("/api/search?q=termin:%20urlaub%20source:Privat&all=1&span=all").await.ok().json();
    let titles: Vec<&str> = r["events"].as_array().unwrap().iter().map(|e| e["summary"].as_str().unwrap()).collect();
    assert!(titles.contains(&"Winterurlaub") && titles.contains(&"Osterurlaub Slowenien"), "{titles:?}");
    assert_eq!((titles[0], r["totals"]["events"].as_u64().unwrap() as usize), ("Urlaub", titles.len()), "the title itself first; the count is what is listed");
}
