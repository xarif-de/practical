use super::*;

const ICS: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Eins\r\nCATEGORIES:Arbeit,Privat\r\nCATEGORIES:Extra\r\nBEGIN:VALARM\r\nCATEGORIES:Arbeit\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID:20261210T100000Z\r\nCATEGORIES:Arbeit\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

#[test]
fn rename_rewrites_master_and_overrides_only() {
    let out = with_categories(ICS, "Arbeit", &Edit::Rename("Büro, neu")).unwrap();
    assert_eq!(out, "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Eins\r\nCATEGORIES:Büro\\, neu,Privat,Extra\r\nBEGIN:VALARM\r\nCATEGORIES:Arbeit\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID:20261210T100000Z\r\nCATEGORIES:Büro\\, neu\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n");
}

#[test]
fn rename_onto_an_existing_category_merges() {
    let out = with_categories(ICS, "Arbeit", &Edit::Rename("Privat")).unwrap();
    assert!(out.contains("\r\nCATEGORIES:Privat,Extra\r\nBEGIN:VALARM"), "{out}");
}

#[test]
fn delete_drops_the_line_when_nothing_is_left() {
    let out = with_categories(ICS, "Arbeit", &Edit::Delete).unwrap();
    assert!(out.contains("SUMMARY:Eins\r\nCATEGORIES:Privat,Extra\r\nBEGIN:VALARM\r\nCATEGORIES:Arbeit\r\n"), "{out}");
    assert!(out.contains("RECURRENCE-ID:20261210T100000Z\r\nEND:VEVENT"), "{out}");
}

#[test]
fn untouched_without_the_category() {
    assert_eq!(with_categories(ICS, "Urlaub", &Edit::Delete), None);
    // a folded line is read whole
    let folded = "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nCATEGORIES:Ein sehr\r\n  langer Name\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    assert_eq!(with_categories(folded, "Ein sehr langer Name", &Edit::Rename("Kurz")).unwrap(), "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nCATEGORIES:Kurz\r\nEND:VTODO\r\nEND:VCALENDAR\r\n");
}

#[test]
fn a_category_is_its_name_in_any_case() {
    // any spelling matches; a name left twice in any case is kept once (the first)
    let out = with_categories(ICS, "ARBEIT", &Edit::Rename("privat")).unwrap();
    assert!(out.contains("SUMMARY:Eins\r\nCATEGORIES:privat,Extra\r\nBEGIN:VALARM"), "{out}");
    let mixed = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nCATEGORIES:urlaub,Reise\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    assert_eq!(with_categories(mixed, " Urlaub ", &Edit::Delete).unwrap(), "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nCATEGORIES:Reise\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n");
    // a rename in case only rewrites the spelling
    assert_eq!(with_categories(mixed, "URLAUB", &Edit::Rename("Urlaub")).unwrap(), "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nCATEGORIES:Urlaub,Reise\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n");
    assert_eq!(key(" Ärger "), "ärger");
}
