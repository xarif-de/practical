//! Categories (settings "Kategorien", `/api/categories*`): one is its name, any case (`key`); the text in an
//! object keeps its own spelling. Where it is used decides its [`Section`] (the strongest calendar that carries it).
//!
//! Renaming and deleting (`/api/categories/edit`) work on a choice of calendars ([`objects`]): every object of the
//! scope carrying the category there gets its CATEGORIES rewritten (master and overrides). Read-only calendars
//! (subscriptions, PractiCalUploader's, read shares) are never changed: [`Section::Read`]. An edit that leaves no
//! calendar with the old name is *whole*: the category rule moves with a rename (a rule the new name already has
//! wins) or goes with a delete, and a renamed event category is renamed in the view rules (`domain::views`). A
//! *partial* rename copies the rule to the new name (unless that has one) and adds the new name next to the old one
//! in the view rules, so both keep matching what they matched; a partial delete leaves rules and views alone. A
//! deleted category stays in the view rules (it matches nothing): taking it out could leave a rule without
//! categories, which matches every category. [`edit_rules`] returns what it changed for the history
//! (`history::settings`), so undoing the edit puts rules and views back too.

use crate::domain::collections::{CalInfo, View};
use crate::domain::{catrules, collections, events, ical, views};
use crate::error::{AppError, AppResult};
use crate::state::{AppState, Need};
use rustical_ical::CalendarObject;
use rustical_store::auth::{AuthenticationProvider, Principal};
use std::collections::{BTreeMap, HashMap, HashSet};

/// What happens to the category: a new name, or none (deleted).
pub enum Edit<'a> {
    Rename(&'a str),
    Delete,
}

/// A category name as a rule and a CATEGORIES value can hold it (`catrules::put`'s limits).
pub fn valid_name(n: &str) -> bool {
    let n = n.trim();
    !n.is_empty() && n.len() <= 80 && !n.contains([',', '\n', '\r'])
}

/// The identity of a category: its name trimmed, in lower case ("Urlaub" and "urlaub" are one).
pub fn key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// How the user reaches a calendar, as far as its categories go; ordered from the strongest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Section {
    /// the user's own writable calendar
    Own,
    /// a writable calendar of one of the user's groups: every member sees a change
    Group,
    /// a calendar someone shares with the user for writing: the owner sees a change
    Write,
    /// nothing is written here: a read share, a subscription, a calendar PractiCalUploader fills
    Read,
}

pub fn section_of(c: &CalInfo) -> Section {
    if c.read_only || c.view == View::Read {
        Section::Read
    } else if c.view == View::Write {
        Section::Write
    } else if c.is_group {
        Section::Group
    } else {
        Section::Own
    }
}

/// a CATEGORIES value that names a category (Outlook's "Come From : …" tags do not)
fn counted(c: &str) -> bool {
    let c = c.trim();
    !c.is_empty() && !c.starts_with("Come From :")
}

/// One category of the user's calendars: its shown spelling (the most used one), how many objects carry it, and the
/// strongest section of a calendar that does.
#[derive(Debug, Clone)]
pub struct Used {
    pub name: String,
    pub count: usize,
    pub section: Section,
}

/// Every category of the scope in the visible calendars, most used first; [`key`] → spellings counted apart, the
/// most used one shown.
pub async fn index(state: &AppState, user: &Principal, scope: &str) -> AppResult<Vec<Used>> {
    struct Acc {
        count: usize,
        section: Section,
        spellings: Vec<(String, usize)>,
    }
    let mut by: HashMap<String, Acc> = HashMap::new();
    for cal in events::visible_calendars(state, user, None).await? {
        let s = section_of(&cal);
        for o in events::object_meta(state, &cal).await?.objs.iter().filter(|o| o.event == (scope == "event")) {
            let mut seen: HashSet<String> = HashSet::new();
            for c in o.categories.iter().map(|c| c.trim()).filter(|c| counted(c)) {
                let k = key(c);
                if !seen.insert(k.clone()) {
                    continue;
                }
                let a = by.entry(k).or_insert(Acc { count: 0, section: s, spellings: vec![] });
                a.count += 1;
                a.section = a.section.min(s);
                match a.spellings.iter_mut().find(|(n, _)| n == c) {
                    Some((_, n)) => *n += 1,
                    None => a.spellings.push((c.to_string(), 1)),
                }
            }
        }
    }
    let mut out: Vec<Used> = by.into_values().map(|a| Used { name: a.spellings.iter().max_by(|x, y| x.1.cmp(&y.1).then(y.0.cmp(&x.0))).map(|s| s.0.clone()).unwrap_or_default(), count: a.count, section: a.section }).collect();
    out.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(out)
}

/// One calendar carrying a category, for the edit dialog.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Carrier {
    /// "principal/calendar id": what [`objects`] takes
    pub key: String,
    pub name: String,
    /// the group's name or the sharer's, if any
    pub by: Option<String>,
    pub color: String,
    pub section: Section,
    pub count: usize,
    /// the other people who see this calendar and keep a rule or a view rule naming the category: their names
    /// (those who share their category rules) and how many more
    pub affects: Vec<String>,
    pub affects_more: usize,
}

/// The calendars carrying category `name` in the scope, own first, then by section and name.
pub async fn carriers(state: &AppState, user: &Principal, scope: &str, name: &str) -> AppResult<Vec<Carrier>> {
    let k = key(name);
    let mut out = vec![];
    for cal in events::visible_calendars(state, user, None).await? {
        let count = events::object_meta(state, &cal).await?.objs.iter().filter(|o| o.event == (scope == "event") && o.categories.iter().any(|c| key(c) == k)).count();
        if count == 0 {
            continue;
        }
        let section = section_of(&cal);
        let (affects, affects_more) = match section {
            Section::Group | Section::Write => affected(state, user, &cal, scope, &k).await?,
            _ => (vec![], 0),
        };
        out.push(Carrier { key: format!("{}/{}", cal.principal, cal.id), name: cal.displayname.clone(), by: cal.label().map(str::to_string), color: cal.color.clone(), section, count, affects, affects_more });
    }
    out.sort_by(|a, b| a.section.cmp(&b.section).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(out)
}

/// The people besides the user who see `cal` (a group calendar: the group's members; a share: its owner) and name
/// category `k` in a rule of theirs: (names of those who share their rules, how many others).
async fn affected(state: &AppState, user: &Principal, cal: &CalInfo, scope: &str, k: &str) -> AppResult<(Vec<String>, usize)> {
    let people: Vec<String> = if cal.view.is_copy() { vec![cal.owner.clone()] } else { state.principals().list_members(&cal.owner).await? };
    let (mut named, mut more) = (vec![], 0);
    for p in people.into_iter().filter(|p| *p != user.id) {
        let Some(who) = state.principals().get_principal(&p).await? else { continue };
        if who.principal_type != rustical_store::auth::PrincipalType::Individual {
            continue;
        }
        let rule = catrules::stored(&state.db, &p, scope).await?.keys().any(|n| key(n) == k);
        let view = scope == "event" && {
            let c = views::load(&state.db, &p).await?;
            c.year.rules.iter().chain(c.countdown.rules.iter()).chain(c.vacation.rules.iter()).any(|r| r.categories.iter().any(|n| key(n) == k))
        };
        if !rule && !view {
            continue;
        }
        if catrules::shares(&state.db, &p).await? {
            named.push(who.displayname.clone().unwrap_or(p));
        } else {
            more += 1;
        }
    }
    named.sort_by_key(|n| n.to_lowercase());
    Ok((named, more))
}

/// What an edit of category `name` would change: the objects ("principal/calendar/object") in the chosen calendars
/// (`only`; none: every own and group calendar) that can be written, how many carry it in chosen calendars that
/// cannot (read-only), and how many carry it outside the edit (any calendar not chosen, read-only ones included).
pub async fn objects(state: &AppState, user: &Principal, scope: &str, name: &str, only: Option<&HashSet<String>>) -> AppResult<(Vec<String>, usize, usize)> {
    let k = key(name);
    let (mut out, mut skipped, mut rest) = (vec![], 0, 0);
    for cal in events::visible_calendars(state, user, None).await? {
        let path = format!("{}/{}", cal.principal, cal.id);
        let section = section_of(&cal);
        let chosen = match only {
            Some(o) => o.contains(&path),
            None => matches!(section, Section::Own | Section::Group),
        };
        for o in events::object_meta(state, &cal).await?.objs.iter().filter(|o| o.event == (scope == "event")) {
            if o.categories.iter().any(|c| key(c) == k) {
                if !chosen {
                    rest += 1;
                } else if section == Section::Read {
                    skipped += 1;
                    rest += 1;
                } else {
                    out.push(format!("{path}/{}", o.id));
                }
            }
        }
    }
    Ok((out, skipped, rest))
}

/// One object's categories changed (none carried `from`: nothing written).
pub async fn edit_object(state: &AppState, user: &Principal, key: &str, from: &str, edit: &Edit<'_>) -> AppResult<bool> {
    let [p, cal, id] = key.splitn(3, '/').collect::<Vec<_>>()[..] else { return Ok(false) };
    let cal = collections::ensure_calendar(state, user, p, cal, Need::Read).await?;
    collections::ensure_writable(state, &cal).await?;
    let existing = state.collections().object(&cal, id).await?;
    cal.ensure_seen_whole(&existing)?;
    let Some(ics) = with_categories(&existing.get_ics(), from, edit) else { return Ok(false) };
    let obj = CalendarObject::import(&ics, None)?;
    state.collections().put_object(&cal, id, obj, true, Some(&existing.get_etag())).await?;
    Ok(true)
}

/// The user's settings an edit touches, before and after (`history::settings`): the category rules of the scope and
/// the view configuration, as stored JSON.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    pub rules: String,
    pub views: String,
}

pub async fn settings(state: &AppState, user: &Principal, scope: &str) -> AppResult<Settings> {
    let rules = catrules::stored(&state.db, &user.id, scope).await?;
    let views = views::load(&state.db, &user.id).await?;
    Ok(Settings { rules: serde_json::to_string(&rules).unwrap_or_default(), views: serde_json::to_string(&views).unwrap_or_default() })
}

/// The category rule and the view rules follow the edit (module doc: `whole` = no calendar keeps the old name).
pub async fn edit_rules(state: &AppState, user: &Principal, scope: &str, from: &str, edit: &Edit<'_>, whole: bool) -> AppResult<()> {
    let k = key(from);
    let rules = catrules::stored(&state.db, &user.id, scope).await?; // a placeholder moves too
    let own = catrules::find(&rules, from).map(|(_, r)| r.clone());
    match (edit, whole) {
        (Edit::Rename(to), _) => {
            if let Some(r) = &own {
                let target = catrules::find(&rules, to).filter(|(n, _)| key(n) != k).map(|(_, r)| r.clone());
                if whole {
                    catrules::delete(&state.db, &user.id, scope, from).await?;
                }
                if target.as_ref().is_none_or(catrules::Rule::is_empty) {
                    catrules::put(&state.db, &user.id, scope, to, r).await?;
                }
            }
        }
        (Edit::Delete, true) => catrules::delete(&state.db, &user.id, scope, from).await?,
        (Edit::Delete, false) => {}
    }
    if let (Edit::Rename(to), "event") = (edit, scope) {
        let to = to.trim();
        let mut c = views::load(&state.db, &user.id).await?;
        let mut changed = false;
        for r in c.year.rules.iter_mut().chain(c.countdown.rules.iter_mut()).chain(c.vacation.rules.iter_mut()) {
            // view rules match categories in any case (`views::Rule::categories`)
            if r.categories.iter().any(|n| key(n) == k) {
                let mut v: Vec<String> = vec![];
                let renamed: Vec<String> = r.categories.iter().flat_map(|n| if key(n) != k { vec![n.clone()] } else if whole { vec![to.to_string()] } else { vec![n.clone(), to.to_string()] }).collect();
                for n in renamed {
                    if !v.iter().any(|x| key(x) == key(&n)) {
                        v.push(n);
                    }
                }
                if v != r.categories {
                    r.categories = v;
                    changed = true;
                }
            }
        }
        if changed {
            views::save(&state.db, &user.id, &c).await?;
        }
    }
    Ok(())
}

/// Puts the settings an edit changed back, if they are still what it left (`history::settings`): false when they
/// moved since (nothing written then).
pub async fn restore_settings(state: &AppState, principal: &str, scope: &str, before: &Settings, after: &Settings) -> AppResult<bool> {
    let now_rules = serde_json::to_string(&catrules::stored(&state.db, principal, scope).await?).unwrap_or_default();
    let now_views = serde_json::to_string(&views::load(&state.db, principal).await?).unwrap_or_default();
    if now_rules != after.rules || now_views != after.views {
        return Ok(false);
    }
    let rules: BTreeMap<String, catrules::Rule> = serde_json::from_str(&before.rules).map_err(|e| AppError::Internal(e.to_string()))?;
    catrules::replace_all(&state.db, principal, scope, &rules).await?;
    let v: views::ViewConfig = serde_json::from_str(&before.views).map_err(|e| AppError::Internal(e.to_string()))?;
    views::save(&state.db, principal, &v).await?;
    Ok(true)
}

/// The people the user shares calendars with either way, or a group with (persons only, never the user): those whose
/// category rules the user may take over, and who may take the user's. (id, name), by name.
pub async fn people(state: &AppState, user: &Principal) -> AppResult<Vec<(String, String)>> {
    use rustical_store::auth::PrincipalType;
    let mut ids: HashSet<String> = HashSet::new();
    for g in crate::domain::groups::list_for_user(state, user).await? {
        ids.extend(g.members);
    }
    for cal in events::visible_calendars(state, user, None).await? {
        if cal.view.is_copy() {
            ids.insert(cal.owner.clone());
        } else if let Ok(shares) = state.collections().calendar_shares(&cal.auth).await {
            for sh in shares {
                match state.principals().get_principal(&sh.sharee).await? {
                    Some(p) if p.principal_type == PrincipalType::Group => ids.extend(state.principals().list_members(&p.id).await?),
                    Some(p) => {
                        ids.insert(p.id);
                    }
                    None => {}
                }
            }
        }
    }
    ids.remove(&user.id);
    let mut out = vec![];
    for id in ids {
        let Some(p) = state.principals().get_principal(&id).await? else { continue };
        if p.principal_type == PrincipalType::Individual {
            out.push((p.id.clone(), p.displayname.clone().unwrap_or(p.id)));
        }
    }
    out.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()).then(a.0.cmp(&b.0)));
    Ok(out)
}

/// Another person's category rule as offered to the user.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Offered {
    pub id: String,
    pub label: String,
    pub rule: catrules::Rule,
}

/// Per category the user sees (`seen`: keys), the rules of the [`people`] who share theirs that differ from the
/// user's own (`mine`), the calendar choice left out (`catrules::same`). Key → offers, by name.
pub async fn offers(state: &AppState, user: &Principal, scope: &str, seen: &HashSet<String>, mine: &BTreeMap<String, catrules::Rule>) -> AppResult<HashMap<String, Vec<Offered>>> {
    let mut out: HashMap<String, Vec<Offered>> = HashMap::new();
    for (id, label) in people(state, user).await? {
        if !catrules::shares(&state.db, &id).await? {
            continue;
        }
        for (name, rule) in catrules::all(&state.db, &id, scope).await? {
            let k = key(&name);
            if !seen.contains(&k) || catrules::find(mine, &name).is_some_and(|(_, r)| catrules::same(r, &rule)) {
                continue;
            }
            out.entry(k).or_default().push(Offered { id: id.clone(), label: label.clone(), rule: catrules::without_calendar(&rule) });
        }
    }
    Ok(out)
}

/// The object text with category `from` (any case) renamed or removed in every top-level VEVENT/VTODO (master and
/// overrides; nested VALARMs never); a name left twice in any case is kept once. Works on physical lines like `colors::with_color`, so every other line stays
/// as it was; a component's CATEGORIES lines become one line where it changed. None: nothing carried `from`.
pub fn with_categories(ics: &str, from: &str, edit: &Edit<'_>) -> Option<String> {
    let from = &key(from);
    let mut groups: Vec<Vec<&str>> = vec![];
    for l in ics.split('\n').map(|l| l.trim_end_matches('\r')) {
        if (l.starts_with(' ') || l.starts_with('\t')) && !groups.is_empty() {
            groups.last_mut().unwrap().push(l);
        } else {
            groups.push(vec![l]);
        }
    }
    // per top-level component: the groups of its own CATEGORIES lines
    let (mut depth, mut comp, mut cats): (usize, bool, Vec<usize>) = (0, false, vec![]);
    let mut replace: Vec<(Vec<usize>, Option<String>)> = vec![];
    for (i, g) in groups.iter().enumerate() {
        let line = g[0].to_ascii_uppercase();
        if line.starts_with("BEGIN:") {
            depth += 1;
            if depth == 2 {
                comp = line == "BEGIN:VEVENT" || line == "BEGIN:VTODO";
            }
        } else if line.starts_with("END:") {
            if depth == 2 && comp && !cats.is_empty() {
                let old: Vec<String> = cats.iter().flat_map(|&k| ical::split_list(&ical::split_line(&unfold(&groups[k])).2)).collect();
                if old.iter().any(|c| key(c) == *from) {
                    let mut new: Vec<String> = vec![];
                    for c in old {
                        let c = if key(&c) == *from { match edit { Edit::Rename(to) => to.trim().to_string(), Edit::Delete => continue } } else { c };
                        if !new.iter().any(|n| key(n) == key(&c)) {
                            new.push(c);
                        }
                    }
                    let line = (!new.is_empty()).then(|| ical::fold(&format!("CATEGORIES:{}", new.iter().map(|c| ical::escape(c)).collect::<Vec<_>>().join(","))));
                    replace.push((std::mem::take(&mut cats), line));
                }
                cats.clear();
            }
            if depth == 2 {
                comp = false;
            }
            depth = depth.saturating_sub(1);
        } else if depth == 2 && comp && events::prop_name(g[0]) == "CATEGORIES" {
            cats.push(i);
        }
    }
    if replace.is_empty() {
        return None;
    }
    let mut out: Vec<&str> = vec![];
    for (i, g) in groups.iter().enumerate() {
        match replace.iter().find(|(c, _)| c.contains(&i)) {
            Some((c, line)) => {
                if c[0] == i
                    && let Some(l) = line
                {
                    out.push(l);
                }
            }
            None => out.extend(g.iter().copied()),
        }
    }
    // the input's trailing CRLF made an empty last group, which is kept, so the ending survives
    Some(out.join("\r\n"))
}

/// a content line from its physical lines
fn unfold(g: &[&str]) -> String {
    let mut s = g[0].to_string();
    for l in &g[1..] {
        s.push_str(&l[1..]);
    }
    s
}

/// The new name of a rename, checked.
pub fn checked_name(to: &str) -> AppResult<&str> {
    if valid_name(to) { Ok(to.trim()) } else { Err(AppError::bad("err-category-name")) }
}

#[cfg(test)]
mod tests;
