//! The five "more" views on a fixed year (today injected): golden files plus the numbers they show.
use super::*;
use crate::testkit::{assert_snapshot, date, instance, lang, lines_of_html};

fn hol(name: &str, start: &str, end: &str, tags: &[&str]) -> Holiday {
    Holiday { start: date(start), end: date(end), name: name.into(), kind: "public".into(), nationwide: tags.is_empty(), source: "test".into(), regions: vec![], tags: tags.iter().map(|t| t.to_string()).collect() }
}

fn person(uid: &str, name: &str, bday: &str) -> Contact {
    Contact { uid: uid.into(), full_name: name.into(), birthday: bday.into(), ..Default::default() }
}

fn year(today: &str) -> YearData {
    let mut instances = vec![
        instance("a", "standup", "Standup", "2026-10-14T09:00", "2026-10-14T09:15"),
        instance("a", "abend", "Theater", "2026-10-16T19:30", "2026-10-16T22:00"),
        instance("a", "sa", "Radtour", "2026-10-17T10:00", "2026-10-17T16:00"),
        instance("b", "so", "Brunch", "2026-10-18T11:00", "2026-10-18T13:00"),
        instance("b", "silvester", "Silvester", "2026-12-31T20:00", "2027-01-01T02:00"),
        instance("a", "alt", "Vorjahr", "2025-12-31T10:00", "2025-12-31T11:00"),
    ];
    let urlaub = instance("b", "urlaub", "Urlaub Ostsee", "2026-10-26", "2026-11-02");
    let sommer = instance("b", "sommer", "Urlaub Alpen", "2026-07-06", "2026-07-18");
    instances.push(urlaub.clone());
    instances.push(sommer.clone());
    let public = vec![hol("Neujahr", "2026-01-01", "2026-01-01", &[]), hol("Christi Himmelfahrt", "2026-05-14", "2026-05-14", &[]), hol("Tag der Deutschen Einheit", "2026-10-03", "2026-10-03", &[]), hol("Reformationstag", "2026-10-31", "2026-10-31", &["SN"]), hol("Buß- und Bettag", "2026-11-18", "2026-11-18", &["SN"]), hol("1. Weihnachtsfeiertag", "2026-12-25", "2026-12-25", &[])];
    let mut school = vec![hol("Herbstferien", "2026-10-05", "2026-10-17", &[])];
    school[0].kind = "school".into();
    YearData {
        year: 2026,
        cal_colors: Default::default(),
        today: date(today),
        own: public.clone(),
        public,
        school,
        marks: vec![MarkInfo { label: "Urlaub".into(), color: "#32ade6".into(), icon: None, by: None }],
        mark_of: [&sommer, &urlaub].iter().map(|i| ((i.key(), i.start), vec![0])).collect(),
        countdown: vec![(sommer.clone(), "luggage".into()), (urlaub.clone(), "luggage".into())],
        others: vec![],
        vacations: vec![sommer, urlaub],
        birthdays: vec![person("anna", "Anna Schmidt", "1985-10-20"), person("ben", "Ben", "--10-02"), person("leap", "Lea Schaltjahr", "--02-29"), person("bad", "Ohne Datum", "irgendwann")],
        vacation_days: Some(30),
        vacation_rule: "Urlaub".into(),
        school_regions: "DE-SN".into(),
        instances,
    }
}

#[test]
fn planner_golden() {
    let html = planner(&year("2026-10-14"), &lang("de"));
    assert_snapshot("more/planner_de.html", &lines_of_html(&html));
    assert_eq!(html.matches("<div class=\"mcol\">").count(), 12);
    assert_eq!(html.matches("<div class=\"c x\"></div>").count(), 31 * 12 - 365, "the days a month lacks");
    // a holiday names the cell before a vacation, a vacation before an event
    assert!(html.contains("<div class=\"c we hol\" data-date=\"2026-10-31\" data-e=\""), "{html}");
    assert!(html.contains("<b>27</b><s>D</s><span class=\"u\" style=\"--u:#32ade6\">Urlaub Ostsee</span>"), "{html}");
    // the day's pop-up: the holiday first, marked before unmarked entries, the school holiday last; whole titles and times
    let lines: Vec<&str> = html.split_once("<ul class=\"yl\" hidden>").unwrap().1.split_once("</ul>").unwrap().0.split("<li").skip(1).map(str::trim_start).collect();
    let day = |d: &str| -> Vec<&str> {
        let at = html.split_once(&format!("data-date=\"{d}\"")).unwrap().1.split_once('>').unwrap().0;
        at.split_once("data-e=\"").map(|x| x.1.trim_end_matches('"').split(' ').map(|n| lines[n.parse::<usize>().unwrap()]).collect()).unwrap_or_default()
    };
    assert_eq!(day("2026-10-27"), ["style=\"--c:#32ade6\"><i></i><span>Urlaub Ostsee<small>Urlaub · 26.10. – 1.11.</small></span></li>"]);
    assert_eq!(day("2026-10-14").iter().map(|x| x.split_once("<span>").unwrap().1).collect::<Vec<_>>(), ["Standup<small>09:00–09:15</small></span></li>", "Herbstferien<small>Schulferien</small></span></li>"]);
    assert!(day("2026-10-31")[0].contains("Reformationstag (SN)<small>Feiertag</small>") && day("2026-10-31")[1].contains("Urlaub Ostsee"), "{:?}", day("2026-10-31"));
    assert!(day("2026-12-31")[0].contains("Silvester<small>31.12.2026 20:00 – 01.01.2027 02:00</small>"), "{:?}", day("2026-12-31"));
    assert!(day("2026-10-20").is_empty() && !html.contains("Vorjahr"), "an empty day has none");
    // the legend: one entry per rule; an adopted one names whose it is, an icon leads
    assert!(html.contains("<span><i style=\"background:color-mix(in srgb,#32ade6 35%,var(--bg))\"></i>Urlaub</span>"), "{html}");
    let mut y = year("2026-10-14");
    y.marks.push(MarkInfo { label: "Reise".into(), color: "#ff9f0a".into(), icon: Some("plane".into()), by: Some("Anna".into()) });
    y.marks.push(MarkInfo { label: "Nichts davon".into(), color: "#123456".into(), icon: None, by: None });
    let ostsee = y.vacations[1].clone();
    y.mark_of.insert((ostsee.key(), ostsee.start), vec![1]);
    let html = planner(&y, &lang("de"));
    assert!(html.contains("i-plane\"/></svg>Reise <small>(Anna)</small></span>"), "{html}");
    assert!(!html.contains("Nichts davon"), "a rule that marks no day this year stays out of the legend");
    assert!(html.contains("<b>27</b><s>D</s><span class=\"u\" style=\"--u:#ff9f0a\"><svg"), "the event's rule tints its days: {html}");
    // several rules on a day, by one entry or by several: all of them share it, in the rules' order
    y.mark_of.insert((ostsee.key(), ostsee.start), vec![0, 1]);
    let theater = y.instances.iter().find(|i| &*i.summary == "Theater").unwrap().clone();
    let mut brunch = theater.clone();
    (brunch.start, brunch.end, brunch.object_id) = (date("2026-10-28").and_hms_opt(9, 0, 0).unwrap(), date("2026-10-28").and_hms_opt(10, 0, 0).unwrap(), "x".into());
    y.mark_of.insert((brunch.key(), brunch.start), vec![2]);
    y.instances.push(brunch);
    let html = planner(&y, &lang("de"));
    let cell = |d: &str| html.split_once(&format!("data-date=\"{d}\"")).unwrap().1.split_once("<div class=\"c").unwrap().0.to_string();
    assert!(cell("2026-10-27").contains("<div class=\"us\" role=\"img\" aria-label=\"Urlaub Ostsee\"><span class=\"u\" style=\"--u:#32ade6\"></span><span class=\"u\" style=\"--u:#ff9f0a\"><svg"), "{}", cell("2026-10-27"));
    assert_eq!(cell("2026-10-28").matches("class=\"u\"").count(), 3, "{}", cell("2026-10-28"));
    assert!(html.contains("Nichts davon</span>"), "in the legend now");
    // a series at its time of day reads the same every day: one line; a cancelled entry is struck through
    let mut y = year("2026-10-14");
    let mut next = y.instances.iter().find(|i| &*i.summary == "Standup").unwrap().clone();
    (next.start, next.end) = (next.start + Duration::days(1), next.end + Duration::days(1));
    y.instances.push(next);
    y.instances.iter_mut().find(|i| &*i.summary == "Theater").unwrap().cancelled = true;
    let html = planner(&y, &lang("de"));
    assert_eq!((html.matches("Standup<small>").count(), html.matches("<li class=\"x\"").count()), (1, 1), "{html}");
    assert!(html.contains("<div class=\"c t fer\"") || html.contains("<div class=\"c fer t\""), "today is marked");
}

#[test]
fn weekends_golden() {
    let y = year("2026-10-14");
    let html = weekends(&y, &lang("de"));
    assert_snapshot("more/weekends_de.html", &lines_of_html(&html));
    assert_eq!(html.matches("<div class=\"we ").count(), 52, "Saturdays of 2026");
    // 17./18.10. is busy (two titles), the next free one after today is the 24th
    assert!(html.contains("<div class=\"we busy\" data-date=\"2026-10-17\"><b>17.10.</b><small>KW 42</small><span>Radtour, Brunch</span></div>"), "{html}");
    assert!(html.contains("<div class=\"we free next\" data-date=\"2026-10-24\">"), "{html}");
    // a holiday on the Friday before (25.12.) or the Monday after makes it long; one ON the Saturday does not
    assert!(html.contains("<div class=\"we free long\" data-date=\"2026-12-26\">"), "{html}");
    assert!(html.contains("<div class=\"we free past\" data-date=\"2026-10-03\">"), "{html}");
    assert!(html.starts_with("<div class=\"kpi\"><div><b>49</b><span>freie Wochenenden</span></div><div><b>3</b><span>verplant</span></div><div><b>1</b><span>verlängert durch Feiertag</span></div></div>"), "{html}");
}

#[test]
fn vacation_golden() {
    let y = year("2026-10-14");
    let html = vacation(&y, &lang("de"));
    assert_snapshot("more/vacation_de.html", &lines_of_html(&html));
    // summer: 06.07.–17.07. = 10 workdays; autumn: 26.10.–01.11. = 5 (the 31st is a Saturday anyway)
    assert!(html.contains("<div class=\"kpi\"><div><b>15</b><span>Urlaubstage geplant</span></div><div><b>15</b><span>Resturlaub von 30</span></div><div><b>2</b><span>Reisen</span></div></div>"), "{html}");
    // bridge days: Himmelfahrt (Thursday) lies before today → skipped; none after today in 2026
    assert!(html.contains("<code>Urlaub</code> · <a href=\"/settings#views-vacation\">"), "{html}");
    assert!(!html.contains("class=\"ybox oth\""), "no shared vacations, no box");
    // a person who shares their vacation: a lane and their numbers by their own region (no holidays here: 26.10.–01.11. = 5)
    let mut y = year("2026-10-14");
    y.others.push(OtherVacation { label: "Anna".into(), days: Some(28), vacations: vec![y.vacations[1].clone()], own: vec![] });
    let html = vacation(&y, &lang("de"));
    assert!(html.contains("<div class=\"lane\" data-l=\"Urlaub · Anna\"><div class=\"bar u o\""), "{html}");
    assert!(html.contains("<li><b>Anna</b> — 5 Urlaubstage geplant · 23 Resturlaub von 28</li>"), "{html}");
    let early = vacation(&year("2026-01-02"), &lang("de"));
    assert!(early.contains("Christi Himmelfahrt"), "before the day the bridge day is offered: {early}");
    let none = vacation(&YearData { own: vec![], ..year("2026-10-14") }, &lang("en"));
    assert!(none.contains("<li class=\"muted\">No bridge days this year.</li>"));
    let unknown = vacation(&YearData { vacation_days: None, ..year("2026-10-14") }, &lang("de"));
    assert!(unknown.contains("<b>–</b><span>Resturlaub von ?</span>"), "{unknown}");
}

#[test]
fn countdown_golden() {
    let y = year("2026-10-14");
    let html = countdown(&y, &lang("de"));
    assert_snapshot("more/countdown_de.html", &lines_of_html(&html));
    // Ben's birthday was 12 days ago: in "just passed", and next year's in the coming list
    assert!(html.contains("<b>−12</b>"), "{html}");
    assert!(html.contains("Anna Schmidt · 41"), "the age it turns: {html}");
    // a 29 February birthday in a common year is on the 28th; this year's is past, so the next one
    // (28 February 2027) — never a negative count
    assert!(html.contains(&format!("<b>137</b><small>Tage</small></div><div><div class=\"ic\"><svg class=\"ico\" aria-hidden=\"true\"><use href=\"{}#i-cake\"/></svg></div><h3>Lea Schaltjahr</h3><span>Sonntag, 28. Februar 2027</span>", crate::routes::assets::icons())), "{html}");
    assert!(!html.contains("<b>-"), "{html}");
    // the unit under the count is a plural: one day is "Tag"
    let tomorrow = countdown(&year("2026-10-19"), &lang("de"));
    assert!(tomorrow.contains(&format!("<b>1</b><small>Tag</small></div><div><div class=\"ic\"><svg class=\"ico\" aria-hidden=\"true\"><use href=\"{}#i-cake\"/></svg></div><h3>Anna Schmidt · 41</h3>", crate::routes::assets::icons())), "{tomorrow}");
}

#[test]
fn numbers_golden() {
    let y = year("2026-10-14");
    let html = numbers(&y, &lang("de"));
    assert_snapshot("more/numbers_de.html", &lines_of_html(&html));
    // instances of 2026 only: 7 of the 8 (the 2025 one is out)
    assert!(html.starts_with("<div class=\"kpis\"><div><b>7</b>"), "{html}");
    // the spark bars: `--h` the share of the busiest week, the title the week and its count
    assert!(html.contains("<i style=\"--h:0%\" title=\"KW 1: 0\"></i>") && html.contains("<i style=\"--h:100%\" title=\"KW 42: 4\"></i><i style=\"--h:0%\" title=\"KW 43: 0\"></i><i style=\"--h:25%\" title=\"KW 44: 1\"></i>"), "{html}");
    // counts are plurals ("1 Termin")
    assert!(html.contains("<li><b>KW 28</b> — 1 Termin</li>") && html.contains("<li><b>KW 42</b> — 4 Termine</li>"), "{html}");
}

#[test]
fn helpers() {
    let y = year("2026-10-14");
    assert!(in_hol(&y.public, date("2026-10-03")).is_some() && in_hol(&y.public, date("2026-10-04")).is_none());
    assert!(!workday(date("2026-10-03"), &y.public), "a Saturday");
    assert!(!workday(date("2026-12-25"), &y.public), "a holiday");
    assert!(workday(date("2026-10-14"), &y.public));
}
