//! Data fidelity with other clients' objects (Apple, Outlook, Thunderbird, DAVx⁵, Google): a save through PractiCal
//! changes what the user changed and the stamps (DTSTAMP, SEQUENCE, LAST-MODIFIED, REV) — every other line stays as the
//! other client wrote it, in its order (`ical::stabilize`); what PractiCal cannot model is kept, never rewritten into
//! something else (a CAL-ADDRESS, an ACTION:NONE alarm, a task's DURATION, a RELTYPE, ADR components, a vCard 4 card).

use crate::it::seed::{Seed, seed};
use crate::testkit::{Client, TestApp, ics, vevent, vtodo};
use axum::http::{Method, StatusCode};
use rustical_store::{AddressbookReadStore, CalendarReadStore};
use serde_json::{Value, json};

async fn stored(app: &TestApp, owner: &str, cal: &str, id: &str) -> String {
    app.state.raw().calendars.get_object(owner, cal, id, false).await.unwrap().get_ics().to_string()
}

async fn stored_vcf(app: &TestApp, ab: &str, id: &str) -> String {
    AddressbookReadStore::get_object(app.state.raw().addressbooks, "alice", ab, id, false).await.unwrap().get_vcf().to_string()
}

/// Unfolded content lines of `text`.
fn lines(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for l in text.split("\r\n").flat_map(|l| l.split('\n')) {
        match l.strip_prefix(' ') {
            Some(c) if !out.is_empty() => out.last_mut().unwrap().push_str(c),
            _ if !l.is_empty() => out.push(l.to_string()),
            _ => {}
        }
    }
    out
}

/// The lines of the first `comp` block (its VALARMs included), without its BEGIN/END.
fn component(text: &str, comp: &str) -> Vec<String> {
    let all = lines(text);
    let begin = all.iter().position(|l| *l == format!("BEGIN:{comp}")).unwrap();
    let end = all.iter().skip(begin).position(|l| *l == format!("END:{comp}")).unwrap() + begin;
    all[begin + 1..end].to_vec()
}

fn name(l: &str) -> String {
    let head = l.split([';', ':']).next().unwrap_or("");
    head.rsplit('.').next().unwrap_or(head).to_ascii_uppercase()
}

/// `before` and `after` without the lines of `changed` (and the stamps a save renews) are the same, line for line.
fn same_but(before: &[String], after: &[String], changed: &[&str]) {
    let skip = |l: &&String| !["DTSTAMP", "SEQUENCE", "LAST-MODIFIED", "REV", "PRODID"].contains(&name(l).as_str()) && !changed.contains(&name(l).as_str());
    let (b, a): (Vec<&String>, Vec<&String>) = (before.iter().filter(skip).collect(), after.iter().filter(skip).collect());
    let gone: Vec<&&String> = b.iter().filter(|l| !a.contains(l)).collect();
    let new: Vec<&&String> = a.iter().filter(|l| !b.contains(l)).collect();
    assert!(gone.is_empty() && new.is_empty(), "lines changed beyond {changed:?}:\n gone {gone:#?}\n new {new:#?}");
    assert_eq!(b, a, "same lines, other order");
}

/// The editor's save: GET the detail, change what `f` changes, PUT it back as the page does.
async fn edit(c: &mut Client, path: &str, f: impl FnOnce(&mut Value)) {
    let mut d = c.get_json(path).await.ok().json();
    f(&mut d);
    let r = c.json(Method::PUT, path, d).await;
    assert_eq!(r.status, StatusCode::OK, "save: {}", r.body);
}

/// A VTIMEZONE as Outlook exports it (a Windows zone name no Olson zone matches).
pub(super) const OUTLOOK_TZ: &str = "BEGIN:VTIMEZONE\nTZID:W. Europe Standard Time\nBEGIN:STANDARD\nDTSTART:16010101T030000\nTZOFFSETFROM:+0200\nTZOFFSETTO:+0100\nRRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=10\nEND:STANDARD\nBEGIN:DAYLIGHT\nDTSTART:16010101T020000\nTZOFFSETFROM:+0100\nTZOFFSETTO:+0200\nRRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=3\nEND:DAYLIGHT\nEND:VTIMEZONE";

fn apple_event() -> String {
    ics("BEGIN:VEVENT\nCREATED:20260901T080000Z\nDTEND;TZID=Europe/Berlin:20261021T110000\nDTSTAMP:20260901T080000Z\nDTSTART;TZID=Europe/Berlin:20261021T100000\nLAST-MODIFIED:20260901T080000Z\nLOCATION:Rathaus\\nDr.-Külz-Ring 19\\n01067 Dresden\nSEQUENCE:0\nSUMMARY:Planung\nTRANSP:OPAQUE\nUID:6A1B2C3D-4E5F-4A1B-9C2D-0E1F2A3B4C5D\nURL;VALUE=URI:https://example.org/termin\nX-APPLE-CREATOR-IDENTITY:com.apple.mobilecal\nX-APPLE-CREATOR-TEAM-IDENTITY:0000000000\nX-APPLE-STRUCTURED-LOCATION;VALUE=URI;X-ADDRESS=\"Dr.-Külz-Ring 19\\n01067 Dresden\";X-APPLE-RADIUS=70;X-TITLE=Rathaus:geo:51.049,13.738\nORGANIZER;CN=Bob Muster;EMAIL=bob@example.org:urn:uuid:0b3c1a2e-1111-4222-8333-944445555666\nATTENDEE;CN=Bob Muster;CUTYPE=INDIVIDUAL;EMAIL=bob@example.org;PARTSTAT=ACCEPTED;ROLE=CHAIR:urn:uuid:0b3c1a2e-1111-4222-8333-944445555666\nATTENDEE;CN=Kein Postfach;CUTYPE=INDIVIDUAL;PARTSTAT=NEEDS-ACTION;ROLE=REQ-PARTICIPANT;RSVP=TRUE:invalid:nomail\nATTENDEE;CN=Alice Beispiel;CUTYPE=INDIVIDUAL;EMAIL=alice@example.org;PARTSTAT=ACCEPTED:mailto:alice@example.org\nBEGIN:VALARM\nACTION:NONE\nTRIGGER;VALUE=DATE-TIME:19760401T005545Z\nUID:5D1C0A8E-0000-4000-8000-000000000001\nX-WR-ALARMUID:5D1C0A8E-0000-4000-8000-000000000001\nEND:VALARM\nBEGIN:VALARM\nX-WR-ALARMUID:5D1C0A8E-0000-4000-8000-000000000002\nUID:5D1C0A8E-0000-4000-8000-000000000002\nTRIGGER:-PT15M\nATTACH;VALUE=URI:Chord\nACTION:AUDIO\nX-APPLE-DEFAULT-ALARM:TRUE\nACKNOWLEDGED:20261021T074500Z\nEND:VALARM\nEND:VEVENT")
}

fn thunderbird_event() -> String {
    ics("BEGIN:VEVENT\nCREATED:20260901T080000Z\nLAST-MODIFIED:20260901T080000Z\nDTSTAMP:20260901T080000Z\nUID:7c1f9a52-3b1e-4f6e-9a1d-2b3c4d5e6f70\nSUMMARY:Chorprobe\nORGANIZER;CN=\"Doe, John\";SENT-BY=\"mailto:sec@example.org\":mailto:john@example.org\nATTENDEE;CN=\"Müller, Anna\";PARTSTAT=TENTATIVE;RSVP=TRUE;ROLE=OPT-PARTICIPANT;X-NUM-GUESTS=0;DELEGATED-FROM=\"mailto:a@example.org\",\"mailto:b@example.org\":mailto:anna@example.org\nRRULE:FREQ=WEEKLY;UNTIL=20261231T225959Z;BYDAY=WE\nEXDATE;TZID=Europe/Berlin:20261028T190000\nCATEGORIES:Musik,Verein\nDTSTART;TZID=Europe/Berlin:20261021T190000\nDTEND;TZID=Europe/Berlin:20261021T210000\nSTATUS:CONFIRMED\nCLASS:PUBLIC\nLOCATION:Kreuzkirche\nDESCRIPTION:Noten mitbringen\\, Stifte\nX-MOZ-GENERATION:4\nX-MOZ-SNOOZE-TIME-1792000000000000:20261021T075500Z\nX-MOZ-LASTACK:20261014T165000Z\nBEGIN:VALARM\nACTION:DISPLAY\nTRIGGER;VALUE=DURATION:-PT15M\nDESCRIPTION:Default Mozilla Description\nEND:VALARM\nEND:VEVENT")
}

fn davx5_event() -> String {
    ics("BEGIN:VEVENT\nDTSTAMP:20260901T080000Z\nUID:3c1e5b9a-7f2d-4c8e-b1a0-9d8e7f6a5b4c\nSUMMARY:Laufen\nDTSTART;TZID=Europe/Berlin:20261020T070000\nDTEND;TZID=Europe/Berlin:20261020T080000\nRRULE:FREQ=WEEKLY;WKST=MO;BYDAY=TU,TH\nSTATUS:CONFIRMED\nCLASS:PRIVATE\nCOLOR:dodgerblue\nGEO:51.05;13.74\nX-DAVX5-TEST:1\nBEGIN:VALARM\nTRIGGER:-PT10M\nACTION:DISPLAY\nDESCRIPTION:Laufen\nEND:VALARM\nEND:VEVENT")
}

fn outlook_event() -> String {
    let body = format!("{OUTLOOK_TZ}\nBEGIN:VEVENT\nCLASS:PUBLIC\nCREATED:20260901T080000Z\nDESCRIPTION:Agenda folgt\\n\\n\nDTEND;TZID=\"W. Europe Standard Time\":20261022T110000\nDTSTAMP:20260901T080000Z\nDTSTART;TZID=\"W. Europe Standard Time\":20261022T100000\nLAST-MODIFIED:20260901T080000Z\nLOCATION;LANGUAGE=de-DE;ALTREP=\"https://maps.example.org/r12\":Raum 12\nORGANIZER;CN=\"Chef, Clara\":mailto:chef@example.org\nATTENDEE;CN=alice@example.org;RSVP=TRUE:mailto:alice@example.org\nPRIORITY:5\nSEQUENCE:0\nSUMMARY;LANGUAGE=de-DE:Besprechung\nTRANSP:OPAQUE\nUID:040000008200E00074C5B7101A82E00800000000A0B1C2D3E4F5A6B7C8D9E0F1A2B3C4D5\nX-ALT-DESC;FMTTYPE=text/html:<html><body><p>Agenda folgt</p></body></html>\nX-MICROSOFT-CDO-BUSYSTATUS:BUSY\nX-MICROSOFT-CDO-IMPORTANCE:1\nX-MICROSOFT-DISALLOW-COUNTER:FALSE\nBEGIN:VALARM\nTRIGGER:-PT15M\nACTION:DISPLAY\nDESCRIPTION:Reminder\nEND:VALARM\nEND:VEVENT");
    format!("BEGIN:VCALENDAR\r\nPRODID:-//Microsoft Corporation//Outlook 16.0 MIMEDIR//EN\r\nVERSION:2.0\r\n{}\r\nEND:VCALENDAR\r\n", body.replace('\n', "\r\n"))
}

fn apple_todo() -> String {
    ics("BEGIN:VTODO\nCREATED:20260901T080000Z\nDTSTAMP:20260901T080000Z\nLAST-MODIFIED:20260901T080000Z\nSUMMARY:Steuer\nUID:A2B3C4D5-E6F7-4A8B-9C0D-1E2F3A4B5C6D\nDUE;VALUE=DATE:20261030\nPRIORITY:0\nX-APPLE-SORT-ORDER:747300000\nRELATED-TO;RELTYPE=DEPENDS-ON:steuer\nEND:VTODO")
}

fn tasks_org_todo() -> String {
    ics("BEGIN:VTODO\nDTSTAMP:20260901T080000Z\nUID:9182736455463728190\nCREATED:20260901T080000Z\nLAST-MODIFIED:20260901T080000Z\nSUMMARY:Reifen wechseln\nPRIORITY:9\nDTSTART;TZID=Europe/Berlin:20261020T090000\nDURATION:PT2H\nX-APPLE-SORT-ORDER:12\nCATEGORIES:Auto\nBEGIN:VALARM\nTRIGGER;RELATED=END:PT0S\nACTION:DISPLAY\nDESCRIPTION:Default Tasks.org description\nEND:VALARM\nEND:VTODO")
}

async fn put_outlook(s: &Seed) {
    let obj = rustical_ical::CalendarObject::import(&outlook_event(), None).unwrap();
    rustical_store::CalendarWriteStore::put_object(s.app.state.raw().calendars, "alice", &s.privat, "outlook", obj, true).await.unwrap();
}

/// One field changed in the editor, each client's object otherwise as it wrote it: lines, parameters and order.
#[tokio::test]
async fn a_save_changes_only_what_was_changed() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.privat, "apple", &apple_event()).await;
    s.app.put_ics("alice", &s.privat, "tb", &thunderbird_event()).await;
    s.app.put_ics("alice", &s.privat, "davx5", &davx5_event()).await;
    put_outlook(&s).await;
    s.app.put_ics("alice", &s.aufgaben, "reminders", &apple_todo()).await;
    s.app.put_ics("alice", &s.aufgaben, "tasksorg", &tasks_org_todo()).await;
    let cases: [(&str, &str, &str, &str, fn(&mut Value)); 7] = [
        ("events", "privat", "apple", "SUMMARY", |d| d["summary"] = json!("Planung neu")),
        ("events", "privat", "apple", "LOCATION", |d| d["location"] = json!("Neues Rathaus")),
        ("events", "privat", "tb", "LOCATION", |d| d["location"] = json!("Frauenkirche")),
        ("events", "privat", "davx5", "DESCRIPTION", |d| d["description"] = json!("Mit Hund")),
        ("events", "privat", "outlook", "SUMMARY", |d| d["summary"] = json!("Besprechung 2")),
        ("tasks", "aufgaben", "reminders", "SUMMARY", |d| d["summary"] = json!("Steuer 2026")),
        ("tasks", "aufgaben", "tasksorg", "SUMMARY", |d| d["summary"] = json!("Winterreifen")),
    ];
    for (kind, cal, id, field, f) in cases {
        let cal = if cal == "privat" { &s.privat } else { &s.aufgaben };
        let comp = if kind == "events" { "VEVENT" } else { "VTODO" };
        let before = component(&stored(&s.app, "alice", cal, id).await, comp);
        edit(&mut c, &format!("/api/{kind}/alice/{cal}/{id}"), f).await;
        let after = component(&stored(&s.app, "alice", cal, id).await, comp);
        println!("{id} / {field}: {after:#?}");
        same_but(&before, &after, &[field]);
        assert!(after.iter().any(|l| name(l) == "LAST-MODIFIED") && after.iter().any(|l| name(l) == "SEQUENCE"), "{id}: stamps renewed");
    }
    // Outlook's own zone stays (a TZID no Olson zone matches; RustiCal stored it unquoted), the formatted note is dropped only with a changed note
    let out = stored(&s.app, "alice", &s.privat, "outlook").await;
    assert!(out.contains("DTSTART;TZID=W. Europe Standard Time:20261022T100000") && out.contains("X-ALT-DESC"), "{out}");
    // ticking a task off changes its status lines only
    let before = component(&stored(&s.app, "alice", &s.aufgaben, "tasksorg").await, "VTODO");
    let r = c.json(Method::PUT, &format!("/api/tasks/alice/{}/tasksorg", s.aufgaben), json!({ "principal": "alice", "cal_id": s.aufgaben, "summary": "", "completed": true })).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let after = component(&stored(&s.app, "alice", &s.aufgaben, "tasksorg").await, "VTODO");
    same_but(&before, &after, &["STATUS", "PERCENT-COMPLETE", "COMPLETED"]);
}

/// Contacts of Apple, Google (DAVx⁵) and Thunderbird (vCard 4): a changed note rewrites the note.
#[tokio::test]
async fn a_contact_save_changes_only_what_was_changed() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let apple = "BEGIN:VCARD\r\nVERSION:3.0\r\nPRODID:-//Apple Inc.//iOS 18.0//EN\r\nN:Muster;Erika;Maria;Dr.;jun.\r\nFN:Dr. Erika Muster\r\nORG:ACME\\, Inc.;Forschung\r\nTITLE:Leiterin\r\nitem1.EMAIL;type=INTERNET;type=HOME;type=pref:erika@example.org\r\nitem1.X-ABLabel:_$!<Other>!$_\r\nEMAIL;type=INTERNET;type=WORK:e.muster@acme.example\r\nTEL;type=CELL;type=VOICE;type=pref:+49 151 1\r\nTEL;type=HOME;type=VOICE:+49 351 2\r\nitem2.ADR;type=HOME;type=pref:;;Hauptstr. 1;Dresden;Sachsen;01067;Deutschland\r\nitem2.X-ABADR:de\r\nitem3.URL;type=pref:https://example.org\r\nitem3.X-ABLabel:_$!<HomePage>!$_\r\nIMPP;X-SERVICE-TYPE=Signal;type=pref:+49 151 1\r\nBDAY;VALUE=date:1984-03-12\r\nNICKNAME:Eri\r\nNOTE:Zeile\\nzwei\r\nPHOTO;ENCODING=b;TYPE=JPEG:/9j/4AAQSkZJRg==\r\nX-CUSTOM:bleibt\r\nUID:erika\r\nEND:VCARD\r\n";
    let google = "BEGIN:VCARD\r\nVERSION:3.0\r\nPRODID:-//DAVx5/4.4.2-ose ez-vcard/0.12.1\r\nUID:a1b2c3d4-0000-4000-8000-00000000abcd\r\nFN:Gustav Google\r\nN:Google;Gustav;;;\r\nTEL;TYPE=cell:+49 170 5\r\nEMAIL;TYPE=work:gustav@example.org\r\nADR;TYPE=work:Postfach 1234;Gebäude B;Hauptstr. 5;Dresden;Sachsen;01067;Deutschland\r\nORG:Firma\r\nX-ANDROID-CUSTOM:vnd.android.cursor.item/nickname;Gus;1;;;;;;;;;;;;;\r\nX-PHONETIC-FIRST-NAME:Gustaf\r\nNOTE:alt\r\nREV:20260901T080000Z\r\nEND:VCARD\r\n";
    let thunderbird = "BEGIN:VCARD\r\nVERSION:4.0\r\nPRODID:-//Mozilla.org//NONSGML Thunderbird//EN\r\nUID:tb\r\nFN:Theo Bird\r\nN:Bird;Theo;;;\r\nEMAIL;PREF=1:theo@example.org\r\nEMAIL;TYPE=work:t.bird@example.org\r\nTEL;VALUE=TEXT;TYPE=cell:+49 151 1111\r\nPHOTO:data:image/png;base64,iVBORw0KGgo=\r\nKIND:individual\r\nNOTE:alt\r\nEND:VCARD\r\n";
    for (id, vcf) in [("erika", apple), ("gustav", google), ("tb", thunderbird)] {
        s.app.put_vcf("alice", &s.freunde, id, vcf).await;
        let before = lines(&stored_vcf(&s.app, &s.freunde, id).await);
        edit(&mut c, &format!("/api/contacts/alice/{}/{id}", s.freunde), |d| d["note"] = json!("neu")).await;
        let after = lines(&stored_vcf(&s.app, &s.freunde, id).await);
        println!("{id}: {after:#?}");
        same_but(&before, &after, &["NOTE"]);
    }
}

/// Apple writes an attendee without a mail address as `invalid:nomail`, iCloud addresses people by `urn:uuid:` (with
/// their mail in EMAIL): both stay; the editor shows the mail address; a person the editor adds gets a mailto.
#[tokio::test]
async fn non_mailto_people_keep_their_uri() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.privat, "apple", &apple_event()).await;
    let path = format!("/api/events/alice/{}/apple", s.privat);
    let d = c.get_json(&path).await.ok().json();
    assert_eq!((d["organizer"]["email"].as_str(), d["organizer"]["uri"].as_str()), (Some("bob@example.org"), Some("urn:uuid:0b3c1a2e-1111-4222-8333-944445555666")));
    assert_eq!((d["attendees"][1]["email"].as_str(), d["attendees"][2]["uri"].as_str()), (Some("invalid:nomail"), None), "a mailto has no uri");
    edit(&mut c, &path, |d| {
        d["summary"] = json!("Planung 2");
        // an API client that changed one address and added a person
        d["attendees"][0]["email"] = json!("bob@neu.example.org");
        d["attendees"].as_array_mut().unwrap().push(json!({ "name": "Neu", "email": "neu@example.org", "role": "REQ-PARTICIPANT", "status": "", "cutype": "", "extra": [] }));
    })
    .await;
    let out = component(&stored(&s.app, "alice", &s.privat, "apple").await, "VEVENT");
    let people: Vec<&String> = out.iter().filter(|l| name(l) == "ORGANIZER" || name(l) == "ATTENDEE").collect();
    println!("{people:#?}");
    assert!(people.iter().any(|l| l.as_str() == "ORGANIZER;CN=Bob Muster;EMAIL=bob@example.org:urn:uuid:0b3c1a2e-1111-4222-8333-944445555666"), "{people:#?}");
    assert!(people.iter().any(|l| l.as_str() == "ATTENDEE;CN=Kein Postfach;CUTYPE=INDIVIDUAL;PARTSTAT=NEEDS-ACTION;ROLE=REQ-PARTICIPANT;RSVP=TRUE:invalid:nomail"), "{people:#?}");
    assert!(people.iter().any(|l| l.starts_with("ATTENDEE;CN=Bob Muster;") && l.ends_with(":mailto:bob@neu.example.org") && !l.contains("EMAIL=bob@example.org")), "a changed address is a mailto, without the old EMAIL: {people:#?}");
    assert!(people.iter().any(|l| l.as_str() == "ATTENDEE;CN=Neu;ROLE=REQ-PARTICIPANT:mailto:neu@example.org"), "{people:#?}");
    assert!(!people.iter().any(|l| l.contains("mailto:urn") || l.contains("mailto:invalid")), "{people:#?}");
}

/// Apple's placeholder `ACTION:NONE` alarm: no reminder in the editor, the views or the push, written back as it was;
/// the alarms beside it keep their place, ACKNOWLEDGED, UID and X- lines.
#[tokio::test]
async fn apple_placeholder_alarm_stays_none() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.privat, "apple", &apple_event()).await;
    // a placeholder with a relative trigger (other clients) is no reminder either
    s.app.put_ics("alice", &s.privat, "rel", &vevent("rel", "Rel", "DTSTART;TZID=Europe/Berlin:20261021T100000\nDTEND;TZID=Europe/Berlin:20261021T110000\nBEGIN:VALARM\nACTION:NONE\nTRIGGER:-PT30M\nEND:VALARM")).await;
    let path = format!("/api/events/alice/{}/apple", s.privat);
    let d = c.get_json(&path).await.ok().json();
    assert_eq!(d["alarms"].as_array().unwrap().iter().map(|a| (a["action"].as_str().unwrap().to_string(), a["idx"].as_u64().unwrap())).collect::<Vec<_>>(), [("AUDIO".to_string(), 1)], "the placeholder is no reminder; the other keeps its index");
    let w = c.get_json("/api/events?start=2026-10-21&end=2026-10-22").await.ok().json();
    let alarms = |id: &str| w.as_array().unwrap().iter().find(|i| i["object_id"] == id).map(|i| i["alarms"].clone());
    assert_eq!((alarms("apple"), alarms("rel")), (Some(json!([15])), Some(json!([]))));
    let before = component(&stored(&s.app, "alice", &s.privat, "apple").await, "VEVENT");
    edit(&mut c, &path, |d| d["summary"] = json!("Planung 2")).await;
    let after = component(&stored(&s.app, "alice", &s.privat, "apple").await, "VEVENT");
    same_but(&before, &after, &["SUMMARY"]);
    // the reminder removed in the editor: the placeholder stays
    edit(&mut c, &path, |d| d["alarms"] = json!([])).await;
    let out = component(&stored(&s.app, "alice", &s.privat, "apple").await, "VEVENT");
    assert_eq!(out.iter().filter(|l| *l == "BEGIN:VALARM").count(), 1);
    assert!(out.contains(&"ACTION:NONE".to_string()) && !out.contains(&"ACTION:DISPLAY".to_string()), "{out:#?}");
    // a task with one: no reminder counted
    s.app.put_ics("alice", &s.aufgaben, "tn", &vtodo("tn", "Mit Platzhalter", "DUE;VALUE=DATE:20261030\nBEGIN:VALARM\nACTION:NONE\nTRIGGER;VALUE=DATE-TIME:19760401T005545Z\nEND:VALARM")).await;
    let t = c.get_json(&format!("/api/tasks/alice/{}/tn", s.aufgaben)).await.ok().json();
    assert_eq!(t["alarms"], json!([]));
    edit(&mut c, &format!("/api/tasks/alice/{}/tn", s.aufgaben), |d| d["summary"] = json!("Mit Platzhalter 2")).await;
    assert!(stored(&s.app, "alice", &s.aufgaben, "tn").await.contains("ACTION:NONE"));
}

/// RFC 5545 §3.6.2: a VTODO's end as DTSTART + DURATION. The editor and the list read it as the due date; a tick or a
/// save that leaves start and due alone keeps the DURATION; a changed due date is written as DUE alone.
#[tokio::test]
async fn a_task_duration_is_its_due_and_survives_tick_and_save() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    for id in ["d1", "d2", "d3", "d4"] {
        s.app.put_ics("alice", &s.aufgaben, id, &vtodo(id, "Bericht", "DTSTART;TZID=Europe/Berlin:20261020T090000\nDURATION:PT2H")).await;
    }
    s.app.put_ics("alice", &s.aufgaben, "abgabe", &vtodo("abgabe", "Abgabe", "DTSTART;VALUE=DATE:20261220\nDURATION:P3D")).await;
    let path = |id: &str| format!("/api/tasks/alice/{}/{id}", s.aufgaben);
    let d = c.get_json(&path("d1")).await.ok().json();
    assert_eq!((d["start"].as_str(), d["due"].as_str(), d["due_all_day"].as_bool()), (Some("2026-10-20T09:00:00"), Some("2026-10-20T11:00:00"), Some(false)));
    let a = c.get_json(&path("abgabe")).await.ok().json();
    assert_eq!((a["due"].as_str(), a["due_all_day"].as_bool()), (Some("2026-12-23T00:00:00"), Some(true)));
    let end = |t: &str| lines(t).into_iter().filter(|l| ["DUE", "DURATION"].contains(&name(l).as_str())).collect::<Vec<_>>();
    // the tick box
    let r = c.json(Method::PUT, &path("d1"), json!({ "principal": "alice", "cal_id": s.aufgaben, "summary": "", "completed": true })).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(end(&stored(&s.app, "alice", &s.aufgaben, "d1").await), ["DURATION:PT2H"]);
    // a title save
    edit(&mut c, &path("d2"), |d| d["summary"] = json!("Bericht schreiben")).await;
    assert_eq!(end(&stored(&s.app, "alice", &s.aufgaben, "d2").await), ["DURATION:PT2H"]);
    // a new due date: DUE alone
    edit(&mut c, &path("d3"), |d| d["due"] = json!("2026-10-21T12:00:00")).await;
    assert_eq!(end(&stored(&s.app, "alice", &s.aufgaben, "d3").await), ["DUE;TZID=Europe/Berlin:20261021T120000"]);
    // a new start with the due date left: the due date stays where it was, as DUE
    edit(&mut c, &path("d4"), |d| d["start"] = json!("2026-10-20T08:00:00")).await;
    assert_eq!(end(&stored(&s.app, "alice", &s.aufgaben, "d4").await), ["DUE;TZID=Europe/Berlin:20261020T110000"]);
    // the due date removed: neither
    edit(&mut c, &path("abgabe"), |d| d["due"] = Value::Null).await;
    assert!(end(&stored(&s.app, "alice", &s.aufgaben, "abgabe").await).is_empty());
    // the list sorts and shows it by that due date
    let alice = s.app.principal("alice").await;
    let cals = crate::domain::collections::calendars_for(&s.app.state, &alice, false).await.unwrap();
    let tasks = crate::domain::tasks::tasks_for(&s.app.state, &cals, chrono_tz::Europe::Berlin).await.unwrap();
    let d2 = tasks.iter().find(|t| t.object_id == "d2").unwrap();
    assert_eq!(d2.due.map(|d| d.to_string()), Some("2026-10-20 11:00:00".into()));
}

/// Web feeds and CMS exports use URLs as UIDs: an import stores those objects under an id of their own (the UID as it
/// was), finds them again on the next import, and an object whose id equals another object's UID is not overwritten.
#[tokio::test]
async fn an_import_keeps_objects_whose_uid_has_a_slash() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    // a DAV client stored an event under the id `plain-1` with another UID
    s.app.put_ics("alice", &s.privat, "plain-1", &vevent("client-uid", "Vom Client", "DTSTART:20261020T080000Z\nDTEND:20261020T090000Z")).await;
    let file = |title: &str| ics(&format!("BEGIN:VEVENT\nUID:https://events.example.org/event/42\nDTSTAMP:20260901T000000Z\nSUMMARY:{title}\nDTSTART:20261022T180000Z\nDTEND:20261022T200000Z\nEND:VEVENT\nBEGIN:VEVENT\nUID:plain-1\nDTSTAMP:20260901T000000Z\nSUMMARY:Lesung\nDTSTART:20261023T180000Z\nDTEND:20261023T200000Z\nEND:VEVENT"));
    let r = c.post_raw(&format!("/settings/import/calendars/alice/{}", s.privat), &file("Konzert")).await;
    assert_eq!(r.ok().json(), json!({ "imported": 2 }));
    let by_uid = |objs: &Vec<(String, rustical_ical::CalendarObject)>, uid: &str| objs.iter().filter(|(_, o)| o.get_uid() == uid).map(|(id, o)| (id.clone(), o.get_ics().to_string())).collect::<Vec<_>>();
    let objs = s.app.state.raw().calendars.get_objects("alice", &s.privat).await.unwrap();
    let feed = by_uid(&objs, "https://events.example.org/event/42");
    assert_eq!(feed.len(), 1);
    assert!(feed[0].0.starts_with("u-") && feed[0].1.contains("SUMMARY:Konzert"), "{feed:?}");
    assert!(by_uid(&objs, "client-uid")[0].1.contains("SUMMARY:Vom Client"), "the client's object under the id `plain-1` stays");
    let lesung = by_uid(&objs, "plain-1");
    assert!(lesung.len() == 1 && lesung[0].0 != "plain-1", "{lesung:?}");
    // the editor reaches it
    c.get_json(&format!("/api/events/alice/{}/{}", s.privat, feed[0].0)).await.ok();
    // the same file again: the same objects, updated
    c.post_raw(&format!("/settings/import/calendars/alice/{}", s.privat), &file("Konzert (verlegt)")).await.ok();
    let objs = s.app.state.raw().calendars.get_objects("alice", &s.privat).await.unwrap();
    let again = by_uid(&objs, "https://events.example.org/event/42");
    assert!(again.len() == 1 && again[0].0 == feed[0].0 && again[0].1.contains("verlegt"), "{again:?}");
    // trashed, then imported again: it comes back under its id
    crate::domain::collections::delete_object(&s.app.state, &s.app.principal("alice").await, crate::domain::history_text::Store::Cal, "alice", &s.privat, &feed[0].0, None).await.unwrap();
    c.post_raw(&format!("/settings/import/calendars/alice/{}", s.privat), &file("Konzert 3")).await.ok();
    let objs = s.app.state.raw().calendars.get_objects("alice", &s.privat).await.unwrap();
    assert_eq!(by_uid(&objs, "https://events.example.org/event/42").iter().map(|(id, _)| id.clone()).collect::<Vec<_>>(), [feed[0].0.clone()]);
    // a new calendar from the file
    let r = c.post_raw("/settings/import/calendars?owner=alice&name=Feed&color=%23101010&components=VEVENT", &file("Neu")).await;
    let j = r.ok().json();
    assert_eq!(j["imported"], 2);
    let objs = s.app.state.raw().calendars.get_objects("alice", j["id"].as_str().unwrap()).await.unwrap();
    assert_eq!(objs.len(), 2);
    // address books, existing and new
    let vcf = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:https://crm.example.org/people/7\r\nFN:Uwe URL\r\nEND:VCARD\r\nBEGIN:VCARD\r\nVERSION:3.0\r\nUID:plain-8\r\nFN:Petra Plain\r\nEND:VCARD\r\n";
    assert_eq!(c.post_raw(&format!("/settings/import/addressbooks/alice/{}", s.freunde), vcf).await.ok().json()["imported"], 2);
    let cards = AddressbookReadStore::get_objects(s.app.state.raw().addressbooks, "alice", &s.freunde).await.unwrap();
    let uwe: Vec<&String> = cards.iter().filter(|(_, o)| o.get_vcf().contains("Uwe URL")).map(|(id, _)| id).collect();
    assert!(uwe.len() == 1 && uwe[0].starts_with("u-"), "{uwe:?}");
    c.post_raw(&format!("/settings/import/addressbooks/alice/{}", s.freunde), vcf).await.ok();
    assert_eq!(AddressbookReadStore::get_objects(s.app.state.raw().addressbooks, "alice", &s.freunde).await.unwrap().len(), cards.len(), "a second import finds them again");
    let j = c.post_raw("/settings/import/addressbooks?owner=alice&name=Import&color=%23202020", vcf).await.ok().json();
    assert_eq!(AddressbookReadStore::get_objects(s.app.state.raw().addressbooks, "alice", j["id"].as_str().unwrap()).await.unwrap().len(), 2);
}

/// ADR's post office box and extended address (Google and Outlook exports fill them) stay in their components: an
/// address the user did not touch is written back as stored, an edited one keeps them, a cleared one drops them.
#[tokio::test]
async fn an_address_keeps_po_box_and_extended_address() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let adr = "ADR;TYPE=work:Postfach 1234;Gebäude B;Hauptstr. 5;Dresden;Sachsen;01067;Deutschland";
    s.app.put_vcf("alice", &s.freunde, "post", &format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:post\r\nFN:Paul Post\r\nN:Post;Paul;;;\r\n{adr}\r\nNOTE:alt\r\nEND:VCARD\r\n")).await;
    let path = format!("/api/contacts/alice/{}/post", s.freunde);
    let d = c.get_json(&path).await.ok().json();
    assert_eq!((d["addresses"][0]["pobox"].as_str(), d["addresses"][0]["ext"].as_str(), d["addresses"][0]["street"].as_str()), (Some("Postfach 1234"), Some("Gebäude B"), Some("Hauptstr. 5")));
    let adr_of = |v: &str| lines(v).into_iter().filter(|l| name(l) == "ADR").collect::<Vec<_>>();
    edit(&mut c, &path, |d| d["note"] = json!("neu")).await;
    assert_eq!(adr_of(&stored_vcf(&s.app, &s.freunde, "post").await), [adr]);
    edit(&mut c, &path, |d| d["addresses"][0]["street"] = json!("Hauptstr. 7")).await;
    assert_eq!(adr_of(&stored_vcf(&s.app, &s.freunde, "post").await), ["ADR;TYPE=WORK:Postfach 1234;Gebäude B;Hauptstr. 7;Dresden;Sachsen;01067;Deutschland"]);
    edit(&mut c, &path, |d| (d["addresses"][0]["pobox"], d["addresses"][0]["ext"]) = (json!(""), json!(""))).await;
    assert_eq!(adr_of(&stored_vcf(&s.app, &s.freunde, "post").await), ["ADR;TYPE=WORK:;;Hauptstr. 7;Dresden;Sachsen;01067;Deutschland"]);
}

/// Thunderbird's address book writes vCard 4.0: it stays 4.0, so its `data:` PHOTO and KIND stay valid; a preferred
/// value written anew is `PREF=1`.
#[tokio::test]
async fn a_vcard4_stays_a_vcard4() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_vcf("alice", &s.freunde, "tb", "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:tb\r\nFN:Theo Bird\r\nN:Bird;Theo;;;\r\nEMAIL;PREF=1:theo@example.org\r\nTEL;VALUE=TEXT;TYPE=cell:+49 151 1111\r\nPHOTO:data:image/png;base64,iVBORw0KGgo=\r\nKIND:individual\r\nEND:VCARD\r\n").await;
    let path = format!("/api/contacts/alice/{}/tb", s.freunde);
    // a vCard 4 phone as a tel: URI stays as written through a note-only save
    s.app.put_vcf("alice", &s.freunde, "uri", "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:uri\r\nFN:Uri Tel\r\nTEL;VALUE=uri;TYPE=cell:tel:+49-151-1\r\nEND:VCARD\r\n").await;
    edit(&mut c, &format!("/api/contacts/alice/{}/uri", s.freunde), |d| d["note"] = json!("n")).await;
    assert!(lines(&stored_vcf(&s.app, &s.freunde, "uri").await).contains(&"TEL;VALUE=uri;TYPE=cell:tel:+49-151-1".to_string()));
    edit(&mut c, &path, |d| {
        d["nickname"] = json!("T");
        d["phones"] = json!([{ "kind": "work", "value": "+49 351 9", "pref": true }]);
    })
    .await;
    let out = lines(&stored_vcf(&s.app, &s.freunde, "tb").await);
    println!("{out:#?}");
    assert_eq!(out[..2], ["BEGIN:VCARD", "VERSION:4.0"]);
    for want in ["EMAIL;PREF=1:theo@example.org", "PHOTO:data:image/png;base64,iVBORw0KGgo=", "KIND:individual", "NICKNAME:T", "TEL;TYPE=WORK;PREF=1:+49 351 9"] {
        assert!(out.iter().any(|l| l == want), "{want} missing: {out:#?}");
    }
    // a 3.0 card stays 3.0
    s.app.put_vcf("alice", &s.freunde, "v3", "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:v3\r\nFN:Drei\r\nEND:VCARD\r\n").await;
    edit(&mut c, &format!("/api/contacts/alice/{}/v3", s.freunde), |d| d["phones"] = json!([{ "kind": "work", "value": "1", "pref": true }])).await;
    let out = lines(&stored_vcf(&s.app, &s.freunde, "v3").await);
    assert!(out.contains(&"VERSION:3.0".to_string()) && out.contains(&"TEL;TYPE=WORK,PREF:1".to_string()), "{out:#?}");
}

/// RFC 9253 RELTYPE values (DEPENDS-ON, FINISHTOSTART, NEXT, …) and x-names stay on a save of an event and a task.
#[tokio::test]
async fn any_reltype_survives_a_save() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.privat, "dep", &vevent("dep", "Aufbau", "DTSTART;TZID=Europe/Berlin:20261021T100000\nDTEND;TZID=Europe/Berlin:20261021T110000\nRELATED-TO;RELTYPE=FINISHTOSTART:zahnarzt\nRELATED-TO;RELTYPE=x-follows:utc\nRELATED-TO:standup")).await;
    s.app.put_ics("alice", &s.arbeit, "t", &vtodo("t", "Schritt 2", "DUE;VALUE=DATE:20261025\nRELATED-TO;RELTYPE=DEPENDS-ON:steuer\nRELATED-TO;RELTYPE=PARENT:fenster")).await;
    edit(&mut c, &format!("/api/events/alice/{}/dep", s.privat), |d| d["summary"] = json!("Aufbau Bühne")).await;
    edit(&mut c, &format!("/api/tasks/alice/{}/t", s.arbeit), |d| d["summary"] = json!("Schritt 2b")).await;
    let rel = |t: &str| lines(t).into_iter().filter(|l| name(l) == "RELATED-TO").collect::<Vec<_>>();
    assert_eq!(rel(&stored(&s.app, "alice", &s.privat, "dep").await), ["RELATED-TO;RELTYPE=FINISHTOSTART:zahnarzt", "RELATED-TO;RELTYPE=x-follows:utc", "RELATED-TO:standup"]);
    assert_eq!(rel(&stored(&s.app, "alice", &s.arbeit, "t").await), ["RELATED-TO;RELTYPE=DEPENDS-ON:steuer", "RELATED-TO;RELTYPE=PARENT:fenster"]);
}

/// Outlook writes `SUMMARY;LANGUAGE=de-DE`, Exchange `LOCATION;ALTREP=…`: an unchanged text keeps every parameter; a
/// changed one keeps LANGUAGE and drops ALTREP, which described the old text.
#[tokio::test]
async fn summary_and_location_keep_their_parameters() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    put_outlook(&s).await;
    s.app.put_ics("alice", &s.aufgaben, "tl", &vtodo("tl", "x", "LOCATION;LANGUAGE=de-DE;ALTREP=\"https://maps.example.org/r1\":Raum 1").replace("SUMMARY:x", "SUMMARY;LANGUAGE=de-DE:Aufgabe")).await;
    let path = format!("/api/events/alice/{}/outlook", s.privat);
    let texts = |t: &str| lines(t).into_iter().filter(|l| ["SUMMARY", "LOCATION"].contains(&name(l).as_str())).collect::<Vec<_>>();
    edit(&mut c, &path, |d| d["description"] = json!("Neue Agenda")).await;
    assert_eq!(texts(&stored(&s.app, "alice", &s.privat, "outlook").await), ["SUMMARY;LANGUAGE=de-DE:Besprechung", "LOCATION;LANGUAGE=de-DE;ALTREP=\"https://maps.example.org/r12\":Raum 12"]);
    edit(&mut c, &path, |d| (d["summary"], d["location"]) = (json!("Besprechung neu"), json!("Raum 14"))).await;
    assert_eq!(texts(&stored(&s.app, "alice", &s.privat, "outlook").await), ["SUMMARY;LANGUAGE=de-DE:Besprechung neu", "LOCATION;LANGUAGE=de-DE:Raum 14"]);
    let tpath = format!("/api/tasks/alice/{}/tl", s.aufgaben);
    edit(&mut c, &tpath, |d| d["description"] = json!("n")).await;
    assert_eq!(texts(&stored(&s.app, "alice", &s.aufgaben, "tl").await), ["SUMMARY;LANGUAGE=de-DE:Aufgabe", "LOCATION;LANGUAGE=de-DE;ALTREP=\"https://maps.example.org/r1\":Raum 1"]);
    edit(&mut c, &tpath, |d| d["location"] = json!("Raum 2")).await;
    assert_eq!(texts(&stored(&s.app, "alice", &s.aufgaben, "tl").await), ["SUMMARY;LANGUAGE=de-DE:Aufgabe", "LOCATION;LANGUAGE=de-DE:Raum 2"]);
}

/// The repeat switched off in the editor (strip.js keeps the struck dates and sends them with `rrule: null`): the event
/// is a single one again — no RRULE and no EXDATE, also not one on its own start, which hid it; a move does the same.
#[tokio::test]
async fn repeat_off_drops_the_exceptions() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let series = |uid: &str, ex: &str| vevent(uid, "Kurs", &format!("DTSTART;TZID=Europe/Berlin:20261021T100000\nDTEND;TZID=Europe/Berlin:20261021T110000\nRRULE:FREQ=WEEKLY;COUNT=4\n{ex}"));
    s.app.put_ics("alice", &s.privat, "own", &series("own", "EXDATE;TZID=Europe/Berlin:20261021T100000\nEXDATE;TZID=Europe/Berlin:20261028T100000")).await;
    s.app.put_ics("alice", &s.privat, "plain", &series("plain", "")).await;
    s.app.put_ics("alice", &s.privat, "moved", &series("moved", "EXDATE;TZID=Europe/Berlin:20261021T100000")).await;
    let rule = |t: &str| component(t, "VEVENT").into_iter().filter(|l| ["RRULE", "EXDATE", "RDATE"].contains(&name(l).as_str())).collect::<Vec<_>>();
    for id in ["own", "plain"] {
        edit(&mut c, &format!("/api/events/alice/{}/{id}", s.privat), |d| d["rrule"] = Value::Null).await;
        let left = rule(&stored(&s.app, "alice", &s.privat, id).await);
        assert!(left.is_empty(), "{id}: {left:?}");
    }
    edit(&mut c, &format!("/api/events/alice/{}/moved", s.privat), |d| (d["rrule"], d["cal_id"]) = (Value::Null, json!(s.arbeit))).await;
    let moved = s.app.state.raw().calendars.get_objects("alice", &s.arbeit).await.unwrap().into_iter().find(|(_, o)| o.get_uid() == "moved").unwrap().1;
    assert!(rule(moved.get_ics()).is_empty());
    // each shows as the single event it is, also the one whose start had been struck
    let w = c.get_json("/api/events?start=2026-10-21&end=2026-10-22").await.ok().json();
    let ids: Vec<&str> = w.as_array().unwrap().iter().filter(|i| i["summary"] == "Kurs").map(|i| i["object_id"].as_str().unwrap()).collect();
    assert!(ids.contains(&"own") && ids.contains(&"plain") && ids.contains(&"moved"), "{ids:?}");
    // a rule left as it was keeps its stored exceptions
    s.app.put_ics("alice", &s.privat, "kept", &series("kept", "EXDATE;TZID=Europe/Berlin:20261028T100000")).await;
    edit(&mut c, &format!("/api/events/alice/{}/kept", s.privat), |d| d["summary"] = json!("Kurs 2")).await;
    assert_eq!(rule(&stored(&s.app, "alice", &s.privat, "kept").await), ["RRULE:FREQ=WEEKLY;COUNT=4", "EXDATE;TZID=Europe/Berlin:20261028T100000"]);
}

/// The rule as js/editor/recurrence.js `rrBuild` sends a stored one back: FREQ, INTERVAL (> 1), BYDAY, BYMONTHDAY,
/// BYMONTH, WKST, COUNT / UNTIL — not the store's order.
fn rr_build(rule: &str) -> String {
    let kv: Vec<(&str, &str)> = rule.split(';').filter_map(|p| p.split_once('=')).collect();
    let get = |k: &str| kv.iter().find(|(n, _)| *n == k).map(|(_, v)| *v);
    let mut p = vec![format!("FREQ={}", get("FREQ").unwrap())];
    if let Some(i) = get("INTERVAL").filter(|i| *i != "1") {
        p.push(format!("INTERVAL={i}"));
    }
    for k in ["BYDAY", "BYMONTHDAY", "BYMONTH", "WKST", "COUNT", "UNTIL"] {
        if let Some(v) = get(k) {
            p.push(format!("{k}={v}"));
        }
    }
    p.join(";")
}

/// A series saved from the editor gets its rule back in the editor's order: the same rule, so an Outlook zone, a
/// DURATION, the exceptions and the RRULE line itself stay as stored; a changed rule is written anew.
#[tokio::test]
async fn a_rule_sent_back_in_the_editors_order_is_unchanged() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let outlook = format!("BEGIN:VCALENDAR\r\nPRODID:-//Microsoft Corporation//Outlook 16.0 MIMEDIR//EN\r\nVERSION:2.0\r\n{}\r\nBEGIN:VEVENT\r\nUID:ol-series\r\nDTSTAMP:20260901T080000Z\r\nSUMMARY;LANGUAGE=de-DE:Jour fixe\r\nDTSTART;TZID=\"W. Europe Standard Time\":20261022T100000\r\nDTEND;TZID=\"W. Europe Standard Time\":20261022T110000\r\nRRULE:FREQ=WEEKLY;UNTIL=20261231T090000Z;INTERVAL=1;BYDAY=TH;WKST=MO\r\nEXDATE;TZID=\"W. Europe Standard Time\":20261029T100000\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n", OUTLOOK_TZ.replace('\n', "\r\n"));
    let obj = rustical_ical::CalendarObject::import(&outlook, None).unwrap();
    rustical_store::CalendarWriteStore::put_object(s.app.state.raw().calendars, "alice", &s.privat, "ol-series", obj, true).await.unwrap();
    s.app.put_ics("alice", &s.privat, "dur", &vevent("dur", "Monatlich", "DTSTART;TZID=Europe/Berlin:20261103T180000\nDURATION:PT1H30M\nRRULE:FREQ=MONTHLY;COUNT=5;BYMONTHDAY=3")).await;
    for (id, field) in [("ol-series", "SUMMARY"), ("dur", "SUMMARY")] {
        let path = format!("/api/events/alice/{}/{id}", s.privat);
        let before = component(&stored(&s.app, "alice", &s.privat, id).await, "VEVENT");
        let d = c.get_json(&path).await.ok().json();
        let sent = rr_build(d["rrule"].as_str().unwrap());
        assert_ne!(Some(sent.as_str()), d["rrule"].as_str(), "{id}: the editor's order differs from the stored one");
        edit(&mut c, &path, |d| (d["summary"], d["rrule"]) = (json!("Neu"), json!(sent))).await;
        same_but(&before, &component(&stored(&s.app, "alice", &s.privat, id).await, "VEVENT"), &[field]);
    }
    // a changed rule is a change: written from the editor
    let path = format!("/api/events/alice/{}/dur", s.privat);
    edit(&mut c, &path, |d| d["rrule"] = json!("FREQ=MONTHLY;BYMONTHDAY=3;COUNT=6")).await;
    let out = component(&stored(&s.app, "alice", &s.privat, "dur").await, "VEVENT");
    assert!(out.iter().any(|l| l.starts_with("RRULE:") && crate::domain::ical::rrule_meaning(&l[6..]) == "BYMONTHDAY=3;COUNT=6;FREQ=MONTHLY"), "{out:#?}");
    // a mailto attendee's own EMAIL (an alias) stays through an unrelated save
    s.app.put_ics("alice", &s.privat, "alias", &vevent("alias", "Alias", "DTSTART:20261020T080000Z\nDTEND:20261020T090000Z\nATTENDEE;CN=Al;EMAIL=al.alias@example.org:mailto:al@example.org")).await;
    edit(&mut c, &format!("/api/events/alice/{}/alias", s.privat), |d| d["summary"] = json!("Alias 2")).await;
    assert!(component(&stored(&s.app, "alice", &s.privat, "alias").await, "VEVENT").contains(&"ATTENDEE;CN=Al;EMAIL=al.alias@example.org:mailto:al@example.org".to_string()));
}

/// An Outlook series (its own zone `W. Europe Standard Time`, 22 Oct 10:00, weekly ×4, a reminder) with an override of
/// 29 Oct moved to 14:00 ("Sonder"; with a reminder of its own when `override_alarm`).
pub(super) fn outlook_series(uid: &str, override_alarm: bool) -> String {
    let al = if override_alarm { "BEGIN:VALARM\nACTION:DISPLAY\nDESCRIPTION:Sonderalarm\nTRIGGER:-PT1H\nEND:VALARM\n" } else { "" };
    let body = format!("{OUTLOOK_TZ}\nBEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20260901T080000Z\nSUMMARY:Jour\nDTSTART;TZID=\"W. Europe Standard Time\":20261022T100000\nDTEND;TZID=\"W. Europe Standard Time\":20261022T110000\nRRULE:FREQ=WEEKLY;COUNT=4\nBEGIN:VALARM\nACTION:DISPLAY\nDESCRIPTION:Masteralarm\nTRIGGER:-PT15M\nEND:VALARM\nEND:VEVENT\nBEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20260901T080000Z\nRECURRENCE-ID;TZID=\"W. Europe Standard Time\":20261029T100000\nSUMMARY:Sonder\nDTSTART;TZID=\"W. Europe Standard Time\":20261029T140000\nDTEND;TZID=\"W. Europe Standard Time\":20261029T150000\n{al}END:VEVENT");
    format!("BEGIN:VCALENDAR\r\nPRODID:-//Microsoft Corporation//Outlook 16.0 MIMEDIR//EN\r\nVERSION:2.0\r\n{}\r\nEND:VCALENDAR\r\n", body.replace('\n', "\r\n"))
}

/// Start (local, the reader's zone), end and title of every occurrence of `id` the views show from 20 Oct to 14 Nov 2026.
async fn shown(c: &mut Client, id: &str) -> Vec<String> {
    let w = c.get_json("/api/events?start=2026-10-20&end=2026-11-14").await.ok().json();
    w.as_array().unwrap().iter().filter(|i| i["object_id"] == id).map(|i| format!("{} {} {}", i["start"].as_str().unwrap(), &i["end"].as_str().unwrap()[11..16], i["summary"].as_str().unwrap())).collect()
}

/// Fails on the code before: a save of an Outlook series with an override that leaves its times as they were keeps the
/// master's DTSTART in Outlook's zone (`ical::stabilize`), and the overrides' merge read that master without its
/// VTIMEZONE (400 "TZID … does not refer to a valid timezone"), then could not write a RECURRENCE-ID in that zone.
/// Now: the override stays as stored, byte for byte; a writer in another zone (London) finds its instance too (as
/// caldata places it with the object's VTIMEZONE); a changed start moves the series and keeps the moved override.
#[tokio::test]
async fn an_outlook_series_with_an_override_saves() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.privat, "ol", &outlook_series("ol", false)).await;
    let path = format!("/api/events/alice/{}/ol", s.privat);
    let ov = |t: &str| t[t.find("RECURRENCE-ID").unwrap()..].split("END:VEVENT").next().unwrap().to_string();
    let before = stored(&s.app, "alice", &s.privat, "ol").await;
    edit(&mut c, &path, |d| d["summary"] = json!("Jour neu")).await;
    let after = stored(&s.app, "alice", &s.privat, "ol").await;
    assert_eq!(ov(&after), ov(&before), "the override as stored");
    assert!(after.contains("DTSTART;TZID=W. Europe Standard Time:20261022T100000"), "{after}");
    assert_eq!(shown(&mut c, "ol").await, ["2026-10-22T10:00:00 11:00 Jour neu", "2026-10-29T14:00:00 15:00 Sonder", "2026-11-05T10:00:00 11:00 Jour neu", "2026-11-12T10:00:00 11:00 Jour neu"]);
    // a writer in London (an hour behind): the same instants, its wall clock
    let mut d = c.get_json(&path).await.ok().json();
    (d["summary"], d["timezone"], d["start"], d["end"]) = (json!("Jour London"), json!("Europe/London"), json!("2026-10-22T09:00:00"), json!("2026-10-22T10:00:00"));
    let r = c.json(Method::PUT, &path, d).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(ov(&stored(&s.app, "alice", &s.privat, "ol").await), ov(&before), "the override as stored");
    assert_eq!(shown(&mut c, "ol").await, ["2026-10-22T10:00:00 11:00 Jour London", "2026-10-29T14:00:00 15:00 Sonder", "2026-11-05T10:00:00 11:00 Jour London", "2026-11-12T10:00:00 11:00 Jour London"]);
    // the series an hour later: written in the writer's zone, the moved override keeps its time
    edit(&mut c, &path, |d| (d["start"], d["end"]) = (json!("2026-10-22T11:00:00"), json!("2026-10-22T12:00:00"))).await;
    assert_eq!(shown(&mut c, "ol").await, ["2026-10-22T11:00:00 12:00 Jour London", "2026-10-29T14:00:00 15:00 Sonder", "2026-11-05T11:00:00 12:00 Jour London", "2026-11-12T11:00:00 12:00 Jour London"]);
}

/// Fails on v0.37.0 and on the code before: Outlook's zone (`W. Europe Standard Time`, which caldata maps to
/// Europe/Berlin) was read as no zone — "only this one" and deleting one occurrence were refused (400: a RECURRENCE-ID
/// could not be written in that form), "this and all following" wrote the old series' UNTIL as a floating time
/// (400: RRule validation, UTC required). Now each works, also for a writer in London.
#[tokio::test]
async fn an_outlook_series_takes_one_occurrence_and_a_split() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    s.app.put_ics("alice", &s.privat, "ol", &outlook_series("ol", false)).await;
    let path = format!("/api/events/alice/{}/ol", s.privat);
    // besides its override (29 Oct, 14:00): one alone on 22 Oct, one deleted alone on 5 Nov
    let mut d = c.get_json(&format!("{path}?at=2026-10-22T10:00:00")).await.ok().json();
    d["summary"] = json!("Allein");
    let r = c.json(Method::PUT, &path, d).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(stored(&s.app, "alice", &s.privat, "ol").await.contains("RECURRENCE-ID;TZID=W. Europe Standard Time:20261022T100000"));
    let etag = c.get_json(&path).await.ok().json()["etag"].as_str().unwrap().replace('"', "%22");
    let r = c.delete(&format!("{path}?at=2026-11-05T10:00:00&etag={etag}")).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    // from 12 Nov on, written by a writer in London (an hour behind)
    let mut f = c.get_json(&format!("{path}?at=2026-11-12T10:00:00&following=true")).await.ok().json();
    (f["summary"], f["timezone"], f["start"], f["end"], f["following"]) = (json!("Teil"), json!("Europe/London"), json!("2026-11-12T09:00:00"), json!("2026-11-12T10:00:00"), json!("2026-11-12T09:00:00"));
    let r = c.json(Method::PUT, &path, f).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(stored(&s.app, "alice", &s.privat, "ol").await.contains("UNTIL=20261112T085959Z"));
    let w = c.get_json("/api/events?start=2026-10-20&end=2026-11-14").await.ok().json();
    let got: Vec<String> = w.as_array().unwrap().iter().filter(|i| ["Jour", "Allein", "Teil", "Sonder"].contains(&i["summary"].as_str().unwrap())).map(|i| format!("{} {}", i["start"].as_str().unwrap(), i["summary"].as_str().unwrap())).collect();
    assert_eq!(got, ["2026-10-22T10:00:00 Allein", "2026-10-29T14:00:00 Sonder", "2026-11-12T10:00:00 Teil"]);
}

/// Fails with crates.io caldata 0.19.1: "this and all following" from 31 Dec of the last weekday of each month stored
/// the old series' rule as exactly 74 octets, which caldata's generator folded between CR and LF; RustiCal then read
/// BYDAY …,"FR\r" (InvalidWeekday), the event could not be opened and vanished from every view while still stored.
/// Fixed by the fork's `caldata-fold-fix` (caldata folds by octets, never inside the line break).
#[tokio::test]
async fn a_split_whose_rule_ends_74_octets_into_a_line_stays_readable() {
    let s = seed().await;
    let mut c = s.app.login("alice").await;
    let series = json!({ "principal": "alice", "cal_id": s.privat, "summary": "Abschluss", "timezone": "Europe/Berlin", "start": "2026-09-30T09:00:00", "end": "2026-09-30T10:00:00", "rrule": "FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1;COUNT=6" });
    let id = c.json(Method::POST, "/api/events", series).await.ok().json()["id"].as_str().unwrap().to_string();
    let path = format!("/api/events/alice/{}/{id}", s.privat);
    let mut f = c.get_json(&format!("{path}?at=2026-12-31T09:00:00&following=true")).await.ok().json();
    f["summary"] = json!("Abschluss neu");
    let r = c.json(Method::PUT, &path, f).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let text = stored(&s.app, "alice", &s.privat, &id).await;
    let rule = lines(&text).into_iter().skip_while(|l| l != "BEGIN:VEVENT").find(|l| l.starts_with("RRULE")).unwrap();
    assert_eq!((rule.as_str(), rule.len()), ("RRULE:FREQ=MONTHLY;UNTIL=20261231T075959Z;BYSETPOS=-1;BYDAY=MO,TU,WE,TH,FR", 74));
    assert!(!text.contains("\r\r"), "{text:?}");
    let old = c.get_json(&path).await;
    assert_eq!(old.status, StatusCode::OK, "the series before the split opens: {}", old.body);
    let w = c.get_json("/api/events?start=2026-09-01&end=2027-03-31").await.ok().json();
    let shown: Vec<String> = w.as_array().unwrap().iter().filter(|i| i["summary"].as_str().unwrap().starts_with("Abschluss")).map(|i| format!("{} {}", i["start"].as_str().unwrap(), i["summary"].as_str().unwrap())).collect();
    assert_eq!(shown, ["2026-09-30T09:00:00 Abschluss", "2026-10-30T09:00:00 Abschluss", "2026-11-30T09:00:00 Abschluss", "2026-12-31T09:00:00 Abschluss neu", "2027-01-29T09:00:00 Abschluss neu", "2027-02-26T09:00:00 Abschluss neu"]);
}
