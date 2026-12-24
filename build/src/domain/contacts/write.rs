//! Writing: `ContactInput` → vCard 3.0 text, 4.0 for a stored 4.0 card (`build_vcf`), create / update / delete through the store.

use super::*;

#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ContactInput {
    pub principal: String,
    pub ab_id: String,
    #[serde(default)]
    pub given: String,
    #[serde(default)]
    pub family: String,
    #[serde(default)]
    pub full_name: String,
    #[serde(default)]
    pub nickname: String,
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub additional: String,
    #[serde(default)]
    pub suffix: String,
    #[serde(default)]
    pub org: String,
    #[serde(default)]
    pub department: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub emails: Vec<Typed>,
    #[serde(default)]
    pub phones: Vec<Typed>,
    #[serde(default)]
    pub addresses: Vec<Address>,
    #[serde(default)]
    pub urls: Vec<Typed>,
    #[serde(default)]
    pub impp: Vec<Typed>,
    #[serde(default)]
    pub related: Vec<Typed>,
    #[serde(default)]
    pub dates: Vec<Dated>,
    #[serde(default)]
    pub birthday: String,
    #[serde(default)]
    pub anniversary: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub note: String,
}

pub(super) fn type_param(kind: &str) -> String {
    let k = kind.trim().to_uppercase();
    if k.is_empty() || !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') { String::new() } else { format!(";TYPE={k}") }
}

/// `;TYPE=KIND[,PREF]` — vCard 3.0 spelling of the preferred flag (Apple and DAVx⁵ read it).
pub(super) fn type_pref(kind: &str, pref: bool) -> String {
    let t = type_param(kind);
    match (t.is_empty(), pref) {
        (true, true) => ";TYPE=PREF".into(),
        (false, true) => format!("{t},PREF"),
        _ => t,
    }
}

/// [`type_pref`] in the card's dialect: vCard 4 marks the preferred value `PREF=1` (RFC 6350 §5.3; TYPE=pref is vCard 3's).
fn type_pref_in(kind: &str, pref: bool, v4: bool) -> String {
    match (v4, pref) {
        (true, true) => format!("{};PREF=1", type_param(kind)),
        _ => type_pref(kind, pref),
    }
}

/// A single-word parameter value; anything else is dropped rather than written unquoted.
pub(super) fn word(v: &str) -> Option<&str> {
    let v = v.trim();
    (!v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')).then_some(v)
}

/// A date of the form as vCard (parameters, value): `19840312`, `--0312`, or Apple's year-less form
/// (`;X-APPLE-OMIT-YEAR=1604`, `1604-03-12`) for a card written in it (`Kept::omit_year`). Empty → None; text that is
/// no date, or a day that does not exist (31 February, month 13), → 400 `err-contact-date`: never a silently
/// deleted or an impossible BDAY (`it::api_more::an_invalid_birthday_is_refused_not_deleted`).
pub(super) fn date_value(v: &str, apple: bool) -> AppResult<Option<(String, String)>> {
    let v = v.trim();
    if v.is_empty() {
        return Ok(None);
    }
    let n = norm_partial(v);
    // a year-less date checked in a leap year: 29 February exists
    let real = partial_parts(&n).is_some_and(|(y, m, d)| NaiveDate::from_ymd_opt(y.unwrap_or(2000), m, d).is_some());
    if !real {
        return Err(AppError::bad1("err-contact-date", "date", v));
    }
    Ok(Some(match n.strip_prefix("--") {
        Some(_) if apple => (";X-APPLE-OMIT-YEAR=1604".into(), format!("1604{}", &n[1..])),
        Some(md) => (String::new(), format!("--{}", md.replace('-', ""))),
        None => (String::new(), n.replace('-', "")),
    }))
}

/// `itemN.` for a value that came in Apple's group `itemN` (`Typed::group`), else nothing.
fn grouped(g: &str) -> String {
    word(g).map(|g| format!("{g}.")).unwrap_or_default()
}

/// A property value split at its unescaped `;` (the parts stay escaped).
fn split_escaped(v: &str) -> Vec<&str> {
    let (mut out, mut start, mut esc) = (vec![], 0, false);
    for (i, c) in v.char_indices() {
        match c {
            '\\' if !esc => esc = true,
            ';' if !esc => {
                out.push(&v[start..i]);
                start = i + 1;
            }
            _ => esc = false,
        }
    }
    out.push(&v[start..]);
    out
}

/// What a save takes over from the stored card besides the form: the lines the editor does not model
/// (`preserved_lines`), the ORG units after organisation and department, and whether the card writes year-less
/// dates in Apple's form (`RawLine::partial`).
#[derive(Debug, Clone, Default)]
pub struct Kept {
    pub lines: Vec<String>,
    /// ORG units 3… as written (escaped): `ORG:ACME;Einkauf;Team Nord` keeps `Team Nord`
    pub org_rest: Vec<String>,
    pub omit_year: bool,
    /// a vCard 4.0 card stays one: its lines the editor does not model (a `data:` PHOTO, KIND, …) are vCard 4 (a 3.0
    /// card read such a PHOTO as BASE64 binary; test `it::interop::a_vcard4_stays_a_vcard4`)
    pub v4: bool,
    /// every stored line (`card_lines`): what the save left as it was is written as stored, in the stored order
    pub stored: Vec<String>,
}

impl Kept {
    pub fn of(vcf: &str) -> Self {
        let raw = raw_lines(vcf);
        let org_rest = raw.iter().find(|l| l.name == "ORG").map(|l| split_escaped(&l.value).into_iter().skip(2).map(str::to_string).collect()).unwrap_or_default();
        let omit_year = raw.iter().any(|l| l.param("X-APPLE-OMIT-YEAR").is_some());
        // a bare parameter among the kept lines as TYPE, or caldata rejects the saved card
        let v4 = raw.iter().any(|l| l.name == "VERSION" && l.value.trim() == "4.0");
        Kept { lines: preserved_lines(&bare_params_as_type(vcf)), org_rest, omit_year, v4, stored: card_lines(vcf) }
    }
    /// Only these lines (a card without ORG units or Apple dates).
    #[cfg(test)]
    pub fn only(lines: &[&str]) -> Self {
        Kept { lines: lines.iter().map(|l| l.to_string()).collect(), ..Default::default() }
    }
}

pub fn build_vcf(uid: &str, i: &ContactInput, kept: &Kept) -> AppResult<String> {
    let given = i.given.trim();
    let family = i.family.trim();
    let mut full = i.full_name.trim().to_string();
    if full.is_empty() {
        full = format!("{given} {family}").trim().to_string();
    }
    if full.is_empty() {
        return Err(AppError::bad("err-name-required"));
    }
    let mut l = vec![
        "BEGIN:VCARD".to_string(),
        if kept.v4 { "VERSION:4.0" } else { "VERSION:3.0" }.to_string(),
        "PRODID:-//xarif.de//PractiCal//DE".to_string(),
        format!("UID:{uid}"),
        format!("FN:{}", ical::escape(&full)),
        format!("N:{};{};{};{};{}", ical::escape(family), ical::escape(given), ical::escape(i.additional.trim()), ical::escape(i.prefix.trim()), ical::escape(i.suffix.trim())),
        format!("REV:{}", ical::fmt_utc_now()),
    ];
    if !i.nickname.trim().is_empty() {
        l.push(format!("NICKNAME:{}", ical::escape(i.nickname.trim())));
    }
    if !i.org.trim().is_empty() || !i.department.trim().is_empty() || kept.org_rest.iter().any(|u| !u.is_empty()) {
        let units: Vec<String> = [ical::escape(i.org.trim()), ical::escape(i.department.trim())].into_iter().chain(kept.org_rest.iter().cloned()).collect();
        l.push(format!("ORG:{}", units.join(";")));
    }
    if !i.title.trim().is_empty() {
        l.push(format!("TITLE:{}", ical::escape(i.title.trim())));
    }
    for e in &i.emails {
        if !e.value.trim().is_empty() {
            l.push(format!("{}EMAIL{}:{}", grouped(&e.group), type_pref_in(&e.kind, e.pref, kept.v4), ical::escape(e.value.trim())));
        }
    }
    for p in &i.phones {
        if !p.value.trim().is_empty() {
            l.push(format!("{}TEL{}:{}", grouped(&p.group), type_pref_in(&p.kind, p.pref, kept.v4), ical::escape(p.value.trim())));
        }
    }
    for a in &i.addresses {
        if !a.one_line().is_empty() {
            l.push(format!("{}ADR{}:{};{};{};{};{};{};{}", grouped(&a.group), type_pref_in(&a.kind, a.pref, kept.v4), ical::escape(a.pobox.trim()), ical::escape(a.ext.trim()), ical::escape(a.street.trim()), ical::escape(a.city.trim()), ical::escape(a.region.trim()), ical::escape(a.code.trim()), ical::escape(a.country.trim())));
        }
    }
    for u in &i.urls {
        if !u.value.trim().is_empty() {
            l.push(format!("{}URL{}:{}", grouped(&u.group), type_param(&u.kind), u.value.trim()));
        }
    }
    for m in &i.impp {
        if !m.value.trim().is_empty() {
            let svc = word(&m.kind).map(|w| format!(";X-SERVICE-TYPE={w}")).unwrap_or_default();
            l.push(format!("{}IMPP{svc}:{}", grouped(&m.group), ical::escape(m.value.trim())));
        }
    }
    for r in &i.related {
        if !r.value.trim().is_empty() {
            l.push(format!("{}RELATED{};VALUE=text:{}", grouped(&r.group), type_param(&r.kind), ical::escape(r.value.trim())));
        }
    }
    let kept_raw: Vec<(String, RawLine)> = kept.lines.iter().filter_map(|x| Some((x.clone(), raw_lines(x).into_iter().next()?))).collect();
    // groups whose `X-ABLabel` this card writes itself (a grouped X-ABDATE)
    let mut labelled: Vec<String> = vec![];
    for d in &i.dates {
        let Some((p, v)) = date_value(&d.date, kept.omit_year)? else { continue };
        let g = grouped(&d.group);
        if g.is_empty() {
            let label = word(&d.label).map(|w| format!(";X-ABLABEL={w}")).unwrap_or_default();
            l.push(format!("X-ABDATE{label}{p}:{v}"));
            continue;
        }
        l.push(format!("{g}X-ABDATE{p}:{v}"));
        let label = d.label.trim();
        if !label.is_empty() {
            // the stored label as written when it still reads the same (`_$!<Anniversary>!$_` stays Apple's built-in one)
            let same = kept_raw.iter().find(|(_, r)| r.name == "X-ABLABEL" && r.group.eq_ignore_ascii_case(&d.group) && apple_label(&r.value) == label);
            l.push(format!("{g}X-ABLabel:{}", same.map_or_else(|| ical::escape(label), |(_, r)| r.value.clone())));
        }
        labelled.push(d.group.to_ascii_lowercase());
    }
    if let Some((p, b)) = date_value(&i.birthday, kept.omit_year)? {
        l.push(format!("BDAY{p}:{b}"));
    }
    if let Some((p, a)) = date_value(&i.anniversary, kept.omit_year)? {
        l.push(format!("ANNIVERSARY{p}:{a}"));
    }
    let cats: Vec<String> = i.categories.iter().map(|c| c.trim()).filter(|c| !c.is_empty()).map(ical::escape).collect();
    if !cats.is_empty() {
        l.push(format!("CATEGORIES:{}", cats.join(",")));
    }
    if !i.note.trim().is_empty() {
        l.push(format!("NOTE:{}", ical::escape(i.note.trim())));
    }
    // an `itemN.X-ABLabel` stays with its value: dropped when this card wrote its own, or no line of its group is left
    let written: Vec<String> = l.iter().filter_map(|x| x.split([';', ':']).next()?.split_once('.').map(|(g, _)| g.to_ascii_lowercase())).collect();
    let others: Vec<String> = kept_raw.iter().filter(|(_, r)| r.name != "X-ABLABEL" && !r.group.is_empty()).map(|(_, r)| r.group.to_ascii_lowercase()).collect();
    l.extend(kept_raw.into_iter().filter(|(_, r)| r.name != "X-ABLABEL" || r.group.is_empty() || {
        let g = r.group.to_ascii_lowercase();
        !labelled.contains(&g) && (written.contains(&g) || others.contains(&g))
    }).map(|(x, _)| x));
    if !kept.stored.is_empty() {
        // what the editor left as it was stays as written, in the stored order (`ical::stabilize`); VERSION first (RFC 6350 §6.7.9)
        let mut body = ical::stabilize(l.split_off(1), &kept.stored, canon_vcard, vcard_name);
        if let Some(v) = body.iter().position(|x| vcard_name(x) == "VERSION") {
            let v = body.remove(v);
            body.insert(0, v);
        }
        l.extend(body);
    }
    l.push("END:VCARD".into());
    Ok(l.iter().map(|x| ical::fold(x)).collect::<Vec<_>>().join("\r\n") + "\r\n")
}

pub async fn create_contact(state: &AppState, user: &Principal, i: ContactInput) -> AppResult<String> {
    create_contact_as(state, user, i).await
}

pub async fn create_contact_as(state: &AppState, user: &Principal, i: ContactInput) -> AppResult<String> {
    create_contact_from(state, user, i, None, None).await
}

/// Where a contact move writes its card: the moved UID under `id` (`overwrite`: a trashed card of that UID held it).
pub struct MoveName {
    pub uid: String,
    pub id: String,
    pub overwrite: bool,
}

/// The name a contact moved into `ab` takes (its UID kept, as `events::move_to_calendar` keeps an event's), decided before
/// the source is deleted. A live card with the UID there, under any name: `err-move-uid-contact`. Else the first of
/// `uploader::id_candidates` no card of `ab` has, live or trashed, parseable or not — the store's REPLACE on the id would
/// destroy that card — except a trashed card of this very UID in an own address book, which the move brings back (a card
/// moved out and back). Through a share a trashed name is never written (`CopyRule::TrashHref`).
pub async fn move_name(state: &AppState, ab: &Authorized, uid: &str) -> AppResult<MoveName> {
    if state.collections().address_objects(ab).await?.iter().any(|(_, o)| parse_vcf(o.get_vcf()).ok().is_some_and(|c| c.get_uid() == Some(uid))) {
        return Err(AppError::conflict("err-move-uid-contact"));
    }
    for id in crate::domain::uploader::id_candidates(uid).take(100) {
        match state.collections().address_name(ab, &id).await? {
            None => return Ok(MoveName { uid: uid.to_string(), id, overwrite: false }),
            Some(Some(held)) if held == uid && ab.is_own() => return Ok(MoveName { uid: uid.to_string(), id, overwrite: true }),
            Some(_) => {}
        }
    }
    Err(AppError::conflict("err-move-uid-contact"))
}

/// `name`: a move's (`move_name`; else a new UID, its own name); `old`: the card a move takes along, whose lines the form
/// does not model (PHOTO, X- properties, …) stay as in `update_contact`.
pub async fn create_contact_from(state: &AppState, user: &Principal, i: ContactInput, name: Option<&MoveName>, old: Option<&str>) -> AppResult<String> {
    let ab = collections::ensure_addressbook(state, user, &i.principal, &i.ab_id, Need::Read).await?;
    collections::ensure_ab_writable(&ab)?;
    let (uid, id, overwrite) = match name {
        Some(n) => (n.uid.clone(), n.id.clone(), n.overwrite),
        None => {
            let u = uuid::Uuid::new_v4().to_string();
            (u.clone(), u, false)
        }
    };
    let kept = old.map(Kept::of).unwrap_or_default();
    let obj = AddressObject::from_vcf(build_vcf(&uid, &i, &kept)?)?;
    state.collections().put_address_object(&ab, &id, obj, overwrite, None).await?;
    Ok(id)
}

pub async fn update_contact(state: &AppState, user: &Principal, object_id: &str, i: ContactInput, expected_etag: Option<&str>) -> AppResult<()> {
    let ab = collections::ensure_addressbook(state, user, &i.principal, &i.ab_id, Need::Read).await?;
    collections::ensure_ab_writable(&ab)?;
    let (existing, etag) = stored_card(state, &ab, object_id).await?;
    if let Some(e) = expected_etag
        && !e.is_empty()
        && e != etag
    {
        return Err(AppError::conflict("err-changed-contact"));
    }
    let uid = parse_vcf(&existing)?.get_uid().unwrap_or(object_id).to_string();
    let obj = AddressObject::from_vcf(build_vcf(&uid, &i, &Kept::of(&existing))?)?;
    state.collections().put_address_object(&ab, object_id, obj, true, Some(&etag)).await?;
    Ok(())
}

/// Saves contact `(p, a, id)` from the editor's input; an input naming another address book moves it there. Its key
/// afterwards (home, address book, object id).
pub async fn save_contact(state: &AppState, user: &Principal, (p, a, id): (&str, &str, &str), input: ContactInput, etag: &str) -> AppResult<(String, String, String)> {
    let here = || (p.to_string(), a.to_string(), id.to_string());
    if input.principal == p && input.ab_id == a {
        update_contact(state, user, id, input, Some(etag)).await?;
        return Ok(here());
    }
    let source = collections::ensure_addressbook(state, user, p, a, Need::Read).await?;
    collections::ensure_ab_writable(&source)?;
    let (tp, ta) = (input.principal.clone(), input.ab_id.clone());
    let (old, old_etag) = stored_card(state, &source, id).await?;
    if old_etag != etag {
        return Err(AppError::conflict("err-changed-contact"));
    }
    let uid = parse_vcf(&old)?.get_uid().unwrap_or(id).to_string();
    // every refusal the target can be known for comes before anything is deleted: a refusal after the deletion
    // would delete and restore the source, and a sync round between the two would delete it remotely
    let target = collections::ensure_addressbook(state, user, &tp, &ta, Need::Read).await?;
    collections::ensure_ab_writable(&target)?;
    // the same address book under another path (a share's copy and the owner's own): nothing moves, the card is saved
    // where it is, through the path the editor read it from (test `it::sharing::a_move_within_one_book_or_calendar_saves_in_place`)
    if (source.owner(), source.id()) == (target.owner(), target.id()) {
        update_contact(state, user, id, ContactInput { principal: p.to_string(), ab_id: a.to_string(), ..input }, Some(etag)).await?;
        return Ok(here());
    }
    let name = move_name(state, &target, &uid).await?;
    // a card the form refuses (no name, a bad date) is refused before the source goes too
    build_vcf(&uid, &input, &Kept::of(&old))?;
    // the source goes first, in the version the editor showed (checked in the deletion's transaction): changed
    // meanwhile, the move is refused with nothing written (as `events::move_to_calendar`; test
    // `it::api_more::a_contact_move_refused_after_its_source_changed_writes_nothing`)
    collections::delete_object(state, user, crate::domain::history_text::Store::Ab, p, a, id, Some(etag)).await?;
    // the card goes along whole: photo and every line the form does not model (`create_contact_from`)
    match create_contact_from(state, user, input, Some(&name), Some(&old)).await {
        Ok(n) => Ok((tp, ta, n)),
        // the copy refused (only a race is left after the checks above): the source back from the trash as it was
        Err(e) => Err(crate::domain::events::restore_or_say(state, &source, id, (&target, e), true).await),
    }
}
