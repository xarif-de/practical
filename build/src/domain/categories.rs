//! Renaming and deleting a category across the user's events or tasks (settings "Kategorien",
//! `/api/categories/edit`): every object of the scope carrying it gets its CATEGORIES rewritten (master and
//! overrides), the category rule moves with a rename (a rule the new name already has wins) or goes with a
//! delete, and a renamed event category is renamed in the view rules (`domain::views`) too. A deleted one stays
//! in the view rules: taking it out could leave a rule without categories, which matches every category.
//!
//! Only the user's own writable calendars change, as with a category's colour (`colors::category_objects`):
//! subscriptions, read-only calendars and shares (someone else's data) are counted as skipped.

use crate::domain::{catrules, collections, events, ical, views};
use crate::error::{AppError, AppResult};
use crate::state::{AppState, Need};
use rustical_ical::CalendarObject;
use rustical_store::auth::Principal;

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

/// The objects to change ("principal/calendar/object") and how many carry the category in calendars left alone.
pub async fn objects(state: &AppState, user: &Principal, scope: &str, name: &str) -> AppResult<(Vec<String>, usize)> {
    let name = name.trim();
    let (mut out, mut skipped) = (vec![], 0);
    for cal in events::visible_calendars(state, user, None).await? {
        let mine = !cal.read_only && !cal.view.is_copy();
        for o in events::object_meta(state, &cal).await?.objs.iter().filter(|o| o.event == (scope == "event")) {
            if o.categories.iter().any(|c| c.trim() == name) {
                if mine {
                    out.push(format!("{}/{}/{}", cal.principal, cal.id, o.id));
                } else {
                    skipped += 1;
                }
            }
        }
    }
    Ok((out, skipped))
}

/// One object's categories changed (none carried `from`: nothing written).
pub async fn edit_object(state: &AppState, user: &Principal, key: &str, from: &str, edit: &Edit<'_>) -> AppResult<bool> {
    let [p, cal, id] = key.splitn(3, '/').collect::<Vec<_>>()[..] else { return Ok(false) };
    let cal = collections::ensure_calendar(state, user, p, cal, Need::Read).await?;
    collections::ensure_writable(state, &cal).await?;
    let existing = state.collections().object(&cal, id).await?;
    let Some(ics) = with_categories(&existing.get_ics(), from, edit) else { return Ok(false) };
    let obj = CalendarObject::import(&ics, None)?;
    state.collections().put_object(&cal, id, obj, true, Some(&existing.get_etag())).await?;
    Ok(true)
}

/// The category rule and the view rules follow the edit.
pub async fn edit_rules(state: &AppState, user: &Principal, scope: &str, from: &str, edit: &Edit<'_>) -> AppResult<()> {
    let from = from.trim();
    let rules = catrules::stored(&state.db, &user.id, scope).await?; // a placeholder moves too
    if let Some(r) = rules.get(from) {
        if let Edit::Rename(to) = edit
            && rules.get(to.trim()).is_none_or(|t| t.is_empty())
        {
            catrules::put(&state.db, &user.id, scope, to, r).await?;
        }
        catrules::delete(&state.db, &user.id, scope, from).await?;
    }
    if let (Edit::Rename(to), "event") = (edit, scope) {
        let (to, low) = (to.trim(), from.to_lowercase());
        let mut c = views::load(&state.db, &user.id).await?;
        let mut changed = false;
        for r in c.year.rules.iter_mut().chain(c.countdown.rules.iter_mut()).chain(c.vacation.rules.iter_mut()) {
            // view rules match categories in any case (`views::Rule::categories`)
            if r.categories.iter().any(|k| k.to_lowercase() == low) {
                let mut v: Vec<String> = vec![];
                for k in r.categories.iter().map(|k| if k.to_lowercase() == low { to.to_string() } else { k.clone() }) {
                    if !v.iter().any(|x| x.to_lowercase() == k.to_lowercase()) {
                        v.push(k);
                    }
                }
                r.categories = v;
                changed = true;
            }
        }
        if changed {
            views::save(&state.db, &user.id, &c).await?;
        }
    }
    Ok(())
}

/// The object text with category `from` renamed or removed in every top-level VEVENT/VTODO (master and
/// overrides; nested VALARMs never). Works on physical lines like `colors::with_color`, so every other line stays
/// as it was; a component's CATEGORIES lines become one line where it changed. None: nothing carried `from`.
pub fn with_categories(ics: &str, from: &str, edit: &Edit<'_>) -> Option<String> {
    let from = from.trim();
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
                if old.iter().any(|c| c == from) {
                    let mut new: Vec<String> = vec![];
                    for c in old {
                        let c = if c == from { match edit { Edit::Rename(to) => to.trim().to_string(), Edit::Delete => continue } } else { c };
                        if !new.contains(&c) {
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
