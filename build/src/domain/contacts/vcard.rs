//! Reading vCards: unfolded raw lines with every parameter, the lines a save preserves verbatim, parsing
//! (incl. other clients' dialects) into `Contact`.

use super::*;

/// One unfolded vCard content line with every parameter value — caldata's `get_param` returns only
/// the first value, which hides `TYPE=HOME,PREF` and Apple's repeated `;type=…` parameters.
#[derive(Debug, Clone, Default)]
pub struct RawLine {
    /// Apple's `itemN` of `itemN.TEL` (as written; empty without one): it ties the value to `itemN.X-ABLabel`
    pub group: String,
    pub name: String,
    /// (NAME, value) per value; `TYPE=HOME,PREF` becomes two entries, a bare `CELL` (vCard 2.1) a TYPE
    pub params: Vec<(String, String)>,
    pub value: String,
}

fn unfold(vcf: &str) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    for raw in vcf.split("\r\n").flat_map(|l| l.split('\n')) {
        if let Some(cont) = raw.strip_prefix(' ').or_else(|| raw.strip_prefix('\t')) {
            if let Some(last) = lines.last_mut() {
                last.push_str(cont);
            }
        } else if !raw.trim().is_empty() {
            lines.push(raw.to_string());
        }
    }
    lines
}

/// Byte length of a content line's head (name and parameters): up to its first `:` outside double quotes.
fn head_len(l: &str) -> usize {
    let mut q = false;
    for (i, c) in l.char_indices() {
        match c {
            '"' => q = !q,
            ':' if !q => return i,
            _ => {}
        }
    }
    l.len()
}

/// Split at `sep` outside double quotes (the quotes stay in the parts).
fn split_unquoted(s: &str, sep: char) -> Vec<String> {
    let (mut out, mut cur, mut q) = (vec![], String::new(), false);
    for c in s.chars() {
        match c {
            '"' => {
                q = !q;
                cur.push(c);
            }
            c if c == sep && !q => out.push(std::mem::take(&mut cur)),
            c => cur.push(c),
        }
    }
    out.push(cur);
    out
}

pub fn raw_lines(vcf: &str) -> Vec<RawLine> {
    unfold(vcf)
        .into_iter()
        .filter_map(|l| {
            let h = head_len(&l);
            let (head, value) = (&l[..h], l.get(h + 1..).unwrap_or("").to_string());
            let mut it = split_unquoted(head, ';').into_iter();
            let full = it.next()?;
            let (group, name) = full.rsplit_once('.').map_or((String::new(), full.to_ascii_uppercase()), |(g, n)| (g.to_string(), n.to_ascii_uppercase()));
            let mut params = vec![];
            for p in it {
                let (k, v) = p.split_once('=').map(|(k, v)| (k.to_ascii_uppercase(), v.to_string())).unwrap_or(("TYPE".into(), p.clone()));
                // a quoted list is a list too (RFC 6350 §5.6: TYPE="voice,home")
                for v in v.replace('"', "").split(',') {
                    params.push((k.clone(), v.to_string()));
                }
            }
            Some(RawLine { group, name, params, value })
        })
        .collect()
}

impl RawLine {
    pub(super) fn param(&self, k: &str) -> Option<&str> {
        self.params.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
    }
    pub(super) fn types(&self) -> impl Iterator<Item = String> + '_ {
        self.params.iter().filter(|(n, _)| n == "TYPE").map(|(_, v)| v.to_lowercase())
    }
    /// first TYPE that is a real kind (home/work/cell/…), not a flag
    pub(super) fn kind(&self) -> String {
        self.types().find(|t| !t.is_empty() && !matches!(t.as_str(), "pref" | "voice" | "internet" | "text" | "x-mobile")).unwrap_or_default()
    }
    pub(super) fn pref(&self) -> bool {
        self.types().any(|t| t == "pref") || self.param("PREF").is_some_and(|p| p.trim() == "1")
    }
    /// The date of a BDAY/ANNIVERSARY/X-ABDATE line (`norm_partial`); Apple's year-less form
    /// `BDAY;X-APPLE-OMIT-YEAR=1604:1604-03-15` (the placeholder year as the parameter) is `--03-15`.
    pub(super) fn partial(&self) -> String {
        let n = norm_partial(&self.value);
        match self.param("X-APPLE-OMIT-YEAR") {
            Some(y) if n.len() == 10 && n[..4] == *y.trim() => format!("-{}", &n[4..]),
            _ => n,
        }
    }
}

/// Apple's built-in label `_$!<Anniversary>!$_` as `Anniversary`; a custom label as it is.
pub(super) fn apple_label(v: &str) -> String {
    let v = ical::unescape(v);
    v.strip_prefix("_$!<").and_then(|r| r.strip_suffix(">!$_")).map_or(v.clone(), str::to_string)
}

/// Property names build_vcf writes itself; every other line of an existing vCard (PHOTO, X-…,
/// client-specific items) is carried over untouched so an edit here never drops what another
/// client stored.
const MANAGED: &[&str] = &[
    "BEGIN", "END", "VERSION", "PRODID", "UID", "REV", "FN", "N", "NICKNAME", "ORG", "TITLE", "EMAIL", "TEL", "ADR", "URL", "IMPP", "RELATED", "X-ABDATE", "BDAY", "ANNIVERSARY", "CATEGORIES", "NOTE",
];

/// What a vCard line means for `ical::stabilize`: group (lower-case), name, value as written, and its parameters with
/// the flags the editor does not model read as none (TYPE voice/internet/text/x-mobile, VALUE=text, a PREF other than
/// 1) and `PREF=1` as TYPE pref — so an unchanged row keeps Apple's `type=INTERNET;type=HOME;type=pref` or vCard 4's
/// `PREF=1`, `VALUE=TEXT` as stored (`build_vcf`; tests `it::interop::a_contact_save_changes_only_what_was_changed`).
pub(super) fn canon_vcard(l: &str) -> String {
    let Some(r) = raw_lines(l).into_iter().next() else { return l.to_string() };
    // a date as `norm_partial` reads it (`1984-03-12` = `19840312`, VALUE=date the default), without the TYPE the
    // editor has no field for
    let date = matches!(r.name.as_str(), "BDAY" | "ANNIVERSARY" | "X-ABDATE");
    // only EMAIL, TEL and ADR carry the preferred flag in the editor (`Typed::pref`, `Address::pref`)
    let pref = matches!(r.name.as_str(), "EMAIL" | "TEL" | "ADR");
    // ORG `Firma;` (an empty department, as `build_vcf` writes it) is `Firma`
    let value = if date { norm_partial(&r.value) } else if r.name == "ORG" { r.value.trim_end_matches(';').to_string() } else { r.value.clone() };
    let mut params: Vec<(String, String)> = r
        .params
        .iter()
        .filter_map(|(k, v)| {
            let low = v.trim().to_lowercase();
            match k.as_str() {
                "TYPE" | "VALUE" if date => None,
                "TYPE" if matches!(low.as_str(), "voice" | "internet" | "text" | "x-mobile" | "") || (!pref && low == "pref") => None,
                "TYPE" => Some((k.clone(), low)),
                "VALUE" if low == "text" => None,
                // `TEL;VALUE=uri:tel:…` (vCard 4): the editor holds the value as written and writes no VALUE
                "VALUE" if low == "uri" && matches!(r.name.as_str(), "TEL" | "URL" | "IMPP") => None,
                "VALUE" => Some((k.clone(), low)),
                "PREF" if low == "1" && pref => Some(("TYPE".into(), "pref".into())),
                "PREF" => None,
                _ => Some((k.clone(), v.clone())),
            }
        })
        .collect();
    params.sort();
    params.dedup();
    format!("{}\u{1}{}\u{1}{:?}\u{1}{value}", r.group.to_ascii_lowercase(), r.name, params)
}

/// A vCard line's property name without its group (`ical::stabilize`).
pub(super) fn vcard_name(l: &str) -> String {
    let head = l.split([';', ':']).next().unwrap_or("");
    head.rsplit('.').next().unwrap_or(head).to_ascii_uppercase()
}

/// Every unfolded line of a card between BEGIN and END, as a save compares them (`readable_card`: what caldata
/// reads).
pub(super) fn card_lines(vcf: &str) -> Vec<String> {
    unfold(&readable_card(vcf)).into_iter().filter(|l| !matches!(vcard_name(l).as_str(), "BEGIN" | "END")).collect()
}

/// Unfolded raw lines of `vcf` whose property is not managed by the editor.
pub fn preserved_lines(vcf: &str) -> Vec<String> {
    unfold(vcf)
        .into_iter()
        .filter(|l| {
            let head = l.split([';', ':']).next().unwrap_or("");
            let name = head.rsplit('.').next().unwrap_or(head).to_ascii_uppercase();
            !MANAGED.contains(&name.as_str())
        })
        .collect()
}

/// Parses one vCard, its lines as caldata takes them (`readable_card`).
pub fn parse_vcf(vcf: &str) -> AppResult<VcardContact> {
    Ok(VcardParser::from_slice(readable_card(vcf).as_bytes()).expect_one()?)
}

/// A card with the lines caldata rejects written as it takes them — it rejects the WHOLE card otherwise, and RustiCal's
/// store then hides it. A card without such a line comes back unchanged (borrowed); one with it unfolded.
/// - vCard 2.1 parameters without a name (`TEL;CELL;VOICE:…`, `EMAIL;INTERNET:…`; RFC 2426 §5: "The "TYPE="
///   prefix to parameter values is required. In \[VCARD\] this was optional.") become `TYPE=` parameters: caldata's
///   content-line parser takes every parameter as `name=value`. Reported upstream:
///   <https://github.com/lennart-k/caldata-rs/issues/12> — drop this once caldata reads such cards.
/// - the VALUE of a typed media property ([`media_value`]).
///
/// For reading and importing only: a stored card stays as it is until the user saves it here.
pub fn readable_card(vcf: &str) -> std::borrow::Cow<'_, str> {
    let lines: Vec<(String, Option<String>)> = unfold(vcf).into_iter().map(|l| { let r = readable_line(&l); (l, r) }).collect();
    if lines.iter().all(|(_, r)| r.is_none()) {
        return std::borrow::Cow::Borrowed(vcf);
    }
    let mut out = String::with_capacity(vcf.len() + 32);
    for (l, r) in lines {
        out.push_str(&r.unwrap_or(l));
        out.push_str("\r\n");
    }
    std::borrow::Cow::Owned(out)
}

/// One unfolded line for `readable_card`; None when caldata takes it as it is.
fn readable_line(l: &str) -> Option<String> {
    let (head, value) = l.split_at(head_len(l));
    let mut parts = split_unquoted(head, ';');
    let bare = parts.iter().skip(1).any(|p| !p.contains('='));
    if bare {
        let name = parts.remove(0);
        parts = std::iter::once(name).chain(parts.into_iter().filter(|p| !p.is_empty()).map(|p| if p.contains('=') { p } else { format!("TYPE={p}") })).collect();
    }
    let media = matches!(vcard_name(l).as_str(), "PHOTO" | "LOGO" | "SOUND" | "KEY") && media_value(&mut parts, value);
    (bare || media).then(|| format!("{}{value}", parts.join(";")))
}

/// caldata (0.20) types PHOTO, LOGO, SOUND and KEY as binary or URI: it takes the value type only in lower case
/// (`VALUE=URI` is legal, RFC 2426 §4 and RFC 6350 §5: parameter values are case-insensitive) and no other one
/// (`KEY;VALUE=text`, RFC 6350 §6.8.1): written in lower case, any other left out (the value stays as it is). And a
/// web address without VALUE (`PHOTO:https://…`, as Google exports) is "binary" to a vCard 3.0: converted to 4.0 for a
/// client that asks for it, it would come out as base64 data — it gets the `VALUE=uri` it lacks. Returns whether
/// `parts` (name, parameters) changed.
fn media_value(parts: &mut Vec<String>, value: &str) -> bool {
    let before = parts.clone();
    let has = |parts: &[String], n: &str| parts.iter().skip(1).any(|p| p.split('=').next().unwrap_or("").eq_ignore_ascii_case(n));
    if has(parts, "VALUE") {
        let name = parts.remove(0);
        parts.retain_mut(|p| match p.split_once('=') {
            Some((n, v)) if n.eq_ignore_ascii_case("VALUE") => {
                let v = v.trim_matches('"').to_ascii_lowercase();
                *p = format!("{n}={v}");
                matches!(v.as_str(), "uri" | "binary")
            }
            _ => true,
        });
        parts.insert(0, name);
    }
    let web = value.get(1..9).is_some_and(|v| v.to_ascii_lowercase().starts_with("http://") || v.eq_ignore_ascii_case("https://"));
    if web && !has(parts, "VALUE") && !has(parts, "ENCODING") {
        parts.push("VALUE=uri".into());
    }
    *parts != before
}

/// A card caldata generated anew, its birthdays without a year as Apple writes them. Apple stores year 1604 and
/// `X-APPLE-OMIT-YEAR=1604`; caldata (0.20) reads that as "no year" and generates `--0203`, which vCard 3.0 does not
/// know: an iPhone would lose the birthday.
pub fn with_apple_years(vcf: &str) -> std::borrow::Cow<'_, str> {
    const PARAM: &str = ";X-APPLE-OMIT-YEAR=";
    let year_of = |l: &str| -> Option<String> {
        let (head, value) = l.split_at(head_len(l));
        let year = &head[head.to_ascii_uppercase().find(PARAM)? + PARAM.len()..];
        let year = year.split(';').next().filter(|y| y.len() == 4 && y.bytes().all(|b| b.is_ascii_digit()))?;
        let md: String = value.strip_prefix(":--")?.replace('-', "");
        (md.len() == 4 && md.bytes().all(|b| b.is_ascii_digit())).then(|| format!("{head}:{year}-{}-{}", &md[..2], &md[2..]))
    };
    if !vcf.contains(PARAM) {
        return std::borrow::Cow::Borrowed(vcf);
    }
    std::borrow::Cow::Owned(vcf.split("\r\n").map(|l| year_of(l).unwrap_or_else(|| l.to_string())).collect::<Vec<_>>().join("\r\n"))
}

/// RustiCal's ETag of a stored text (rustical_ical address_object.rs `get_etag`: the quoted hex SHA-256 of
/// the vCard text) — for a card the store hands out no `AddressObject` for (`stored_card`).
pub(super) fn etag_of(vcf: &str) -> String {
    use sha2::Digest;
    let h = sha2::Sha256::digest(vcf.as_bytes());
    format!("\"{}\"", h.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

/// The stored text and ETag of one card. A card caldata rejects (`readable_card`) has no
/// `AddressObject` — the store answers its parse error — and is read from the table as RustiCal stored it.
pub async fn stored_card(state: &AppState, ab: &Authorized, object_id: &str) -> AppResult<(String, String)> {
    match state.collections().address_object(ab, object_id).await {
        Ok(obj) => Ok((obj.get_vcf().to_string(), obj.get_etag())),
        Err(AppError::Store(rustical_store::Error::IcalError(_))) => {
            // the address book itself (`(owner, id)`), never the path of a share
            let row = sqlx::query("SELECT vcf FROM addressobjects WHERE principal = ? AND addressbook_id = ? AND id = ? AND deleted_at IS NULL").bind(ab.owner()).bind(ab.id()).bind(object_id).fetch_optional(&state.db).await?;
            let vcf: String = sqlx::Row::get(&row.ok_or(AppError::NotFound)?, "vcf");
            let etag = etag_of(&vcf);
            Ok((vcf, etag))
        }
        Err(e) => Err(e.into()),
    }
}

/// The cards of an address book the store left out of `get_objects` (with skip_broken, every card caldata
/// rejects): (id, stored text) of each live object whose id is not in `have`. One count query when none is
/// missing.
pub(super) async fn unparsed_cards(state: &AppState, ab: &Authorized, have: &(dyn Fn(&str) -> bool + Sync), n_have: usize) -> AppResult<Vec<(String, String)>> {
    let (principal, ab_id) = (ab.owner(), ab.id());
    let n: i64 = sqlx::Row::get(&sqlx::query("SELECT count(*) AS n FROM addressobjects WHERE principal = ? AND addressbook_id = ? AND deleted_at IS NULL").bind(principal).bind(ab_id).fetch_one(&state.db).await?, "n");
    if usize::try_from(n).unwrap_or(0) <= n_have {
        return Ok(vec![]);
    }
    let rows = sqlx::query("SELECT id, vcf FROM addressobjects WHERE principal = ? AND addressbook_id = ? AND deleted_at IS NULL").bind(principal).bind(ab_id).fetch_all(&state.db).await?;
    Ok(rows.iter().map(|r| (sqlx::Row::get::<String, _>(r, "id"), sqlx::Row::get::<String, _>(r, "vcf"))).filter(|(id, _)| !have(id)).collect())
}

/// Every card of an address book's trash bin as (id, stored text), through a share the owner's: their names are taken
/// (a write under one would overwrite that card: `put_address_object` replaces the row of the id given, trashed too).
pub async fn trashed_cards(state: &AppState, ab: &Authorized) -> AppResult<Vec<(String, String)>> {
    let rows = sqlx::query("SELECT id, vcf FROM addressobjects WHERE principal = ? AND addressbook_id = ? AND deleted_at IS NOT NULL").bind(ab.owner()).bind(ab.id()).fetch_all(&state.db).await?;
    Ok(rows.iter().map(|r| (sqlx::Row::get::<String, _>(r, "id"), sqlx::Row::get::<String, _>(r, "vcf"))).collect())
}

/// Every card of an address book as (id, stored text): the store's, plus those it hides (`unparsed_cards`).
pub async fn ab_cards(state: &AppState, ab: &Authorized) -> AppResult<Vec<(String, String)>> {
    let mut out: Vec<(String, String)> = state.collections().address_objects(ab).await?.into_iter().map(|(id, o)| (id, o.get_vcf().to_string())).collect();
    let have: std::collections::HashSet<String> = out.iter().map(|(id, _)| id.clone()).collect();
    out.extend(unparsed_cards(state, ab, &|id| have.contains(id), have.len()).await?);
    Ok(out)
}

pub fn contact_from(vc: &VcardContact, raw: &[RawLine], ab: &AbInfo, object_id: &str, etag: String) -> Contact {
    let n: Vec<String> = vc.n.as_ref().map(|n| n.0.split(';').map(ical::unescape).collect()).unwrap_or_default();
    let full_name = vc.full_name.first().map(|f| ical::unescape(&f.0)).unwrap_or_default();
    let family = n.first().cloned().unwrap_or_default();
    let given = n.get(1).cloned().unwrap_or_default();
    let full_name = if full_name.is_empty() { format!("{given} {family}").trim().to_string() } else { full_name };
    let part = |i: usize| n.get(i).cloned().unwrap_or_default();
    fn lines<'a>(raw: &'a [RawLine], name: &'a str) -> impl Iterator<Item = &'a RawLine> + 'a {
        raw.iter().filter(move |l| l.name == name)
    }
    let typed = |name: &str| -> Vec<Typed> {
        lines(raw, name).map(|l| Typed { kind: l.kind(), value: ical::unescape(&l.value), pref: l.pref(), group: l.group.clone() }).filter(|t| !t.value.is_empty()).collect()
    };
    // Apple's label of a grouped value: `itemN.X-ABLabel` next to `itemN.X-ABDATE`
    let group_label = |g: &str| -> Option<String> {
        if g.is_empty() {
            return None;
        }
        lines(raw, "X-ABLABEL").find(|l| l.group.eq_ignore_ascii_case(g)).map(|l| apple_label(&l.value))
    };
    let addresses: Vec<Address> = lines(raw, "ADR")
        .map(|l| {
            let parts: Vec<String> = l.value.split(';').map(ical::unescape).collect();
            let g = |i: usize| parts.get(i).cloned().unwrap_or_default();
            // ADR: pobox;ext;street;locality;region;postal;country
            Address { kind: l.kind(), pobox: g(0), ext: g(1), street: g(2), city: g(3), region: g(4), code: g(5), country: g(6), pref: l.pref(), group: l.group.clone() }
        })
        .filter(|a| !a.one_line().is_empty())
        .collect();
    let org_parts: Vec<String> = ical::text(vc, "ORG").map(|o| o.split(';').map(str::to_string).collect()).unwrap_or_default();
    let impp: Vec<Typed> = lines(raw, "IMPP")
        .map(|l| Typed { kind: l.param("X-SERVICE-TYPE").map(str::to_string).unwrap_or_else(|| l.kind()), value: ical::unescape(&l.value), pref: false, group: l.group.clone() })
        .filter(|t| !t.value.is_empty())
        .collect();
    let dates: Vec<Dated> = lines(raw, "X-ABDATE")
        .map(|l| Dated { label: l.param("X-ABLABEL").map(str::to_string).or_else(|| group_label(&l.group)).unwrap_or_default(), date: l.partial(), group: l.group.clone() })
        .filter(|d| !d.date.is_empty())
        .collect();
    Contact {
        principal: ab.principal.clone(),
        ab_id: ab.id.clone(),
        ab_name: ab.displayname.clone(),
        ab_color: ab.color.clone(),
        is_group: ab.is_group,
        read_only: ab.read_only,
        object_id: object_id.to_string(),
        uid: vc.get_uid().unwrap_or(object_id).to_string(),
        full_name,
        given,
        family,
        nickname: ical::text(vc, "NICKNAME").unwrap_or_default(),
        prefix: part(3),
        additional: part(2),
        suffix: part(4),
        org: org_parts.first().cloned().unwrap_or_default(),
        department: org_parts.get(1).cloned().unwrap_or_default(),
        title: ical::text(vc, "TITLE").unwrap_or_default(),
        emails: typed("EMAIL"),
        phones: typed("TEL"),
        addresses,
        urls: typed("URL"),
        impp,
        related: typed("RELATED"),
        dates,
        birthday: lines(raw, "BDAY").next().map(RawLine::partial).unwrap_or_default(),
        anniversary: lines(raw, "ANNIVERSARY").next().map(RawLine::partial).unwrap_or_default(),
        categories: ical::list(vc, "CATEGORIES"),
        note: ical::text(vc, "NOTE").unwrap_or_default(),
        etag,
    }
}
