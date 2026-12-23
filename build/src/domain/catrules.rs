//! Category rules: per user and category, values a category puts on an event — each as a *default*
//! ("Vorlage": prefilled, editable) or a *lock* ("Vorgabe": fixed in this UI). Whole cards (where,
//! repeat) carry one mode; the when and status cards carry a mode per setting, reminders and links a
//! mode per entry. Stored as JSON in `practical_category_rules`; the editor applies them client-side in the
//! order of the event's categories (the first wins per setting).
//!
//! A lock beats a default. Locks hold in this UI only: a DAV client can write anything. The client side is
//! js/editor/categories.js and js/editor/rule-editor.js; the settings page opens the editor dialog through
//! [`crate::routes::editor`].

use crate::domain::events::{self, Alarm, Link};
use crate::error::{AppError, AppResult};
use sqlx::{Row, SqlitePool};
use std::collections::BTreeMap;

fn part_mode(m: &str) -> bool {
    matches!(m, "off" | "default" | "lock")
}
fn setting_mode(m: &str) -> bool {
    matches!(m, "default" | "lock")
}

/// A whole card: off | default | lock.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Part<T> {
    #[serde(default = "off")]
    pub mode: String,
    #[serde(flatten)]
    pub v: T,
}
fn off() -> String {
    "off".into()
}
impl<T: Default> Default for Part<T> {
    fn default() -> Self {
        Part { mode: off(), v: T::default() }
    }
}

/// One setting: default | lock plus its value.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Setting<T> {
    pub mode: String,
    pub value: T,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhenRule {
    #[serde(default)]
    pub all_day: Option<Setting<bool>>,
    /// `principal/calendar id`; applies to new events only (an existing event cannot move)
    #[serde(default)]
    pub calendar: Option<Setting<String>>,
    #[serde(default)]
    pub color: Option<Setting<String>>,
}
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhereRule {
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub geo: Option<(f64, f64)>,
}
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RuleAlarm {
    pub mode: String,
    #[serde(flatten)]
    pub alarm: Alarm,
}
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AlarmRule {
    #[serde(default)]
    pub alarms: Vec<RuleAlarm>,
}
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RepeatRule {
    #[serde(default)]
    pub rrule: String,
}
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct StatusRule {
    #[serde(default)]
    pub status: Option<Setting<String>>,
    #[serde(default)]
    pub transp: Option<Setting<String>>,
    #[serde(default)]
    pub class: Option<Setting<String>>,
    #[serde(default)]
    pub priority: Option<Setting<i64>>,
}
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RuleLink {
    pub mode: String,
    #[serde(flatten)]
    pub link: Link,
}
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LinksRule {
    #[serde(default)]
    pub links: Vec<RuleLink>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Rule {
    /// the event title as template or lock
    #[serde(default)]
    pub title: Option<Setting<String>>,
    #[serde(default)]
    pub when: WhenRule,
    #[serde(default, rename = "where")]
    pub where_: Part<WhereRule>,
    #[serde(default)]
    pub alarm: AlarmRule,
    #[serde(default)]
    pub repeat: Part<RepeatRule>,
    #[serde(default)]
    pub status: StatusRule,
    #[serde(default)]
    pub links: LinksRule,
}

pub fn validate(r: &Rule) -> AppResult<()> {
    let bad = |m: &str| AppError::bad1("err-rule-mode", "mode", m);
    for m in [&r.where_.mode, &r.repeat.mode] {
        if !part_mode(m) {
            return Err(bad(m));
        }
    }
    let modes: Vec<&String> = r.title.iter().map(|s| &s.mode).chain(r.when.all_day.iter().map(|s| &s.mode)).chain(r.when.calendar.iter().map(|s| &s.mode)).chain(r.when.color.iter().map(|s| &s.mode)).chain(r.status.status.iter().map(|s| &s.mode)).chain(r.status.transp.iter().map(|s| &s.mode)).chain(r.status.class.iter().map(|s| &s.mode)).chain(r.status.priority.iter().map(|s| &s.mode)).chain(r.alarm.alarms.iter().map(|a| &a.mode)).chain(r.links.links.iter().map(|l| &l.mode)).collect();
    if let Some(m) = modes.iter().find(|m| !setting_mode(m)) {
        return Err(bad(m));
    }
    if let Some(t) = &r.title
        && (t.value.trim().is_empty() || t.value.chars().count() > 200)
    {
        return Err(AppError::bad("err-rule-title"));
    }
    if let Some(c) = &r.when.color
        && !events::valid_color(&c.value)
    {
        return Err(AppError::bad("err-rule-colour"));
    }
    if r.repeat.mode != "off" && !r.repeat.v.rrule.trim().is_empty() {
        events::validate_rrule(r.repeat.v.rrule.trim())?;
    }
    if r.alarm.alarms.len() > 20 || r.links.links.len() > 50 {
        return Err(AppError::bad("err-rule-entries"));
    }
    if r.links.links.iter().any(|l| l.link.embedded || l.link.data.is_some()) {
        return Err(AppError::bad("err-rule-files"));
    }
    Ok(())
}

/// Rules apply to events or to tasks; a category can carry a different rule in each scope.
pub fn valid_scope(s: &str) -> bool {
    matches!(s, "event" | "task")
}

impl Rule {
    /// sets nothing: what a category made without a rule stores (`placeholder`)
    pub fn is_empty(&self) -> bool {
        serde_json::to_value(self).ok() == serde_json::to_value(Rule::default()).ok()
    }
}

/// The rules of the user's categories in `scope`; a category kept without a rule ([`placeholder`]) has none.
pub async fn all(db: &SqlitePool, principal: &str, scope: &str) -> AppResult<BTreeMap<String, Rule>> {
    let mut out = stored(db, principal, scope).await?;
    out.retain(|_, r| !r.is_empty());
    Ok(out)
}

/// Keeps category `name` without a rule (settings "Kategorien", +): a row with an empty rule, listed with count 0 until an
/// event or task carries it or a rule is saved for it; deleting the category removes it.
pub async fn placeholder(db: &SqlitePool, principal: &str, scope: &str, name: &str) -> AppResult<()> {
    put(db, principal, scope, name, &Rule::default()).await
}

/// The colours a user's rules give, by category ([`crate::domain::categories::key`]): what entries of their own and their
/// groups' calendars inherit ([`CalInfo::shown_color`](crate::domain::collections::CalInfo::shown_color)). Nothing of it
/// is written into an entry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct RuleColors {
    /// key → (the category's name, its colour, a lock), one per spelling not merged yet (`merge_twins`)
    event: BTreeMap<String, Vec<(String, String, bool)>>,
    task: BTreeMap<String, Vec<(String, String, bool)>>,
}

impl RuleColors {
    /// The rule that decides for an entry with `cats` (in its order), as (category, colour, lock): the first lock, else
    /// the first template — the editor's order (js/editor/categories.js `effective`).
    pub fn of(&self, cats: &[String], task: bool) -> Option<(&str, &str, bool)> {
        let m = if task { &self.task } else { &self.event };
        if m.is_empty() {
            return None;
        }
        let hits = || cats.iter().filter_map(|c| {
            let v = m.get(&crate::domain::categories::key(c))?;
            v.iter().find(|r| r.0 == *c).or(v.first()) // the exact spelling first, as the editor's `ruleFor`
        });
        hits().find(|r| r.2).or_else(|| hits().next()).map(|(n, c, l)| (n.as_str(), c.as_str(), *l))
    }
}

/// [`RuleColors`] of `principal`, both scopes in one read (every page asks: `collections::calendars_for`).
pub async fn colors(db: &SqlitePool, principal: &str) -> AppResult<RuleColors> {
    let mut out = RuleColors::default();
    for r in sqlx::query("SELECT scope, category, rule_json FROM practical_category_rules WHERE principal = ? ORDER BY category").bind(principal).fetch_all(db).await? {
        let Ok(rule) = serde_json::from_str::<Rule>(&r.get::<String, _>("rule_json")) else { continue };
        let Some(c) = rule.when.color.filter(|c| events::valid_color(&c.value)) else { continue };
        let name: String = r.get("category");
        let m = if r.get::<String, _>("scope") == "task" { &mut out.task } else { &mut out.event };
        m.entry(crate::domain::categories::key(&name)).or_default().push((name, c.value, c.mode == "lock"));
    }
    Ok(out)
}

/// Every stored row, placeholders included.
pub async fn stored(db: &SqlitePool, principal: &str, scope: &str) -> AppResult<BTreeMap<String, Rule>> {
    let rows = sqlx::query("SELECT category, rule_json FROM practical_category_rules WHERE principal = ? AND scope = ? ORDER BY category").bind(principal).bind(scope).fetch_all(db).await?;
    let mut out = BTreeMap::new();
    for r in rows {
        let name: String = r.get("category");
        if let Ok(rule) = serde_json::from_str::<Rule>(&r.get::<String, _>("rule_json")) {
            out.insert(name, rule);
        }
    }
    Ok(out)
}

/// The stored rule of category `name` in any case (a category is its name, any case: `categories::key`).
pub fn find<'a>(rules: &'a BTreeMap<String, Rule>, name: &str) -> Option<(&'a String, &'a Rule)> {
    let k = crate::domain::categories::key(name);
    // an exact spelling first, then one with a rule, then any
    rules.get_key_value(name.trim()).or_else(|| rules.iter().filter(|(n, _)| crate::domain::categories::key(n) == k).max_by_key(|(_, r)| !r.is_empty()))
}

/// Stores the rule of category `category`; its other spellings go (one category, one rule).
pub async fn put(db: &SqlitePool, principal: &str, scope: &str, category: &str, rule: &Rule) -> AppResult<()> {
    let name = category.trim();
    if name.is_empty() || name.len() > 80 || name.contains([',', '\n', '\r']) {
        return Err(AppError::bad("err-category-name"));
    }
    validate(rule)?;
    if !valid_scope(scope) {
        return Err(AppError::bad("err-rule-scope"));
    }
    let mut tx = db.begin().await?;
    let k = crate::domain::categories::key(name);
    let rows: Vec<String> = sqlx::query_scalar("SELECT category FROM practical_category_rules WHERE principal = ? AND scope = ?").bind(principal).bind(scope).fetch_all(&mut *tx).await?;
    for other in rows.iter().filter(|n| *n != name && crate::domain::categories::key(n) == k) {
        sqlx::query("DELETE FROM practical_category_rules WHERE principal = ? AND scope = ? AND category = ?").bind(principal).bind(scope).bind(other).execute(&mut *tx).await?;
    }
    sqlx::query("INSERT INTO practical_category_rules (principal, scope, category, rule_json, updated_at) VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP) ON CONFLICT(principal, scope, category) DO UPDATE SET rule_json = excluded.rule_json, updated_at = CURRENT_TIMESTAMP")
        .bind(principal).bind(scope).bind(name).bind(serde_json::to_string(rule).unwrap()).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

/// Deletes the rule of `category` in every spelling.
pub async fn delete(db: &SqlitePool, principal: &str, scope: &str, category: &str) -> AppResult<()> {
    let k = crate::domain::categories::key(category);
    let rows: Vec<String> = sqlx::query_scalar("SELECT category FROM practical_category_rules WHERE principal = ? AND scope = ?").bind(principal).bind(scope).fetch_all(db).await?;
    for n in rows.iter().filter(|n| crate::domain::categories::key(n) == k) {
        sqlx::query("DELETE FROM practical_category_rules WHERE principal = ? AND scope = ? AND category = ?").bind(principal).bind(scope).bind(n).execute(db).await?;
    }
    Ok(())
}

/// The whole stored set of the scope, as `stored` read it (an undo of a category edit: `categories::restore_settings`).
pub async fn replace_all(db: &SqlitePool, principal: &str, scope: &str, rules: &BTreeMap<String, Rule>) -> AppResult<()> {
    let mut tx = db.begin().await?;
    sqlx::query("DELETE FROM practical_category_rules WHERE principal = ? AND scope = ?").bind(principal).bind(scope).execute(&mut *tx).await?;
    for (name, rule) in rules {
        sqlx::query("INSERT INTO practical_category_rules (principal, scope, category, rule_json, updated_at) VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP)").bind(principal).bind(scope).bind(name).bind(serde_json::to_string(rule).unwrap()).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Spellings of one category with rules that differ: the user picks one (`/api/categories` `conflict`); a twin
/// without a rule (a placeholder) or with the same rule is merged away by [`merge_twins`].
pub fn conflict(rules: &BTreeMap<String, Rule>, name: &str) -> bool {
    let k = crate::domain::categories::key(name);
    let set: std::collections::HashSet<String> = rules.iter().filter(|(n, r)| crate::domain::categories::key(n) == k && !r.is_empty()).map(|(_, r)| serde_json::to_string(r).unwrap_or_default()).collect();
    set.len() > 1
}

/// Rows of one category in several spellings, from before a category was its name in any case: where they hold at
/// most one rule (the others none or the same), one row stays (the one with the rule, else the first). Runs at start.
pub async fn merge_twins(db: &SqlitePool) -> AppResult<usize> {
    let rows = sqlx::query("SELECT principal, scope, category, rule_json FROM practical_category_rules ORDER BY principal, scope, category").fetch_all(db).await?;
    let mut groups: BTreeMap<(String, String, String), Vec<(String, String)>> = BTreeMap::new();
    for r in rows {
        let (p, s, c, j): (String, String, String, String) = (r.get("principal"), r.get("scope"), r.get("category"), r.get("rule_json"));
        groups.entry((p, s, crate::domain::categories::key(&c))).or_default().push((c, j));
    }
    let mut gone = 0;
    for ((p, s, _), rows) in groups.into_iter().filter(|(_, v)| v.len() > 1) {
        let empty = |j: &str| serde_json::from_str::<Rule>(j).map(|r| r.is_empty()).unwrap_or(false);
        let kinds: std::collections::HashSet<&str> = rows.iter().filter(|(_, j)| !empty(j)).map(|(_, j)| j.as_str()).collect();
        if kinds.len() > 1 {
            continue; // differing rules: the user chooses
        }
        let keep = rows.iter().find(|(_, j)| !empty(j)).unwrap_or(&rows[0]).0.clone();
        for (c, _) in rows.iter().filter(|(c, _)| *c != keep) {
            gone += sqlx::query("DELETE FROM practical_category_rules WHERE principal = ? AND scope = ? AND category = ?").bind(&p).bind(&s).bind(c).execute(db).await?.rows_affected() as usize;
        }
    }
    Ok(gone)
}

/// Whether the user shares their category rules with the people they share calendars with (`categories::people`; the
/// default; a row in `practical_category_rules_private` = opted out).
pub async fn shares(db: &SqlitePool, principal: &str) -> AppResult<bool> {
    Ok(sqlx::query("SELECT 1 FROM practical_category_rules_private WHERE principal = ?").bind(principal).fetch_optional(db).await?.is_none())
}

pub async fn set_shares(db: &SqlitePool, principal: &str, on: bool) -> AppResult<()> {
    if on {
        sqlx::query("DELETE FROM practical_category_rules_private WHERE principal = ?").bind(principal).execute(db).await?;
    } else {
        sqlx::query("INSERT OR IGNORE INTO practical_category_rules_private (principal) VALUES (?)").bind(principal).execute(db).await?;
    }
    Ok(())
}

/// A rule as another person would take it over: their calendar choice is theirs (a calendar the taker may not even
/// see), so it is left out of a comparison and of an adoption.
pub fn without_calendar(r: &Rule) -> Rule {
    let mut r = r.clone();
    r.when.calendar = None;
    r
}

/// Two rules alike for everything but the calendar choice.
pub fn same(a: &Rule, b: &Rule) -> bool {
    serde_json::to_value(without_calendar(a)).ok() == serde_json::to_value(without_calendar(b)).ok()
}

#[cfg(test)]
mod pinned;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_json_shape_and_validation() {
        let r: Rule = serde_json::from_str(r##"{"when":{"all_day":{"mode":"lock","value":true},"color":{"mode":"default","value":"#3478f6"}},"status":{"transp":{"mode":"default","value":"TRANSPARENT"}},"repeat":{"mode":"off","rrule":""},"alarm":{"alarms":[{"mode":"lock","minutes":30,"action":"DISPLAY"}]},"links":{"links":[{"mode":"default","kind":"url","uri":"https://a.example.org/"}]}}"##).unwrap();
        assert_eq!((r.when.all_day.as_ref().map(|s| (s.mode.as_str(), s.value)), r.status.transp.as_ref().map(|s| s.value.as_str()), r.where_.mode.as_str(), r.alarm.alarms[0].alarm.minutes, r.links.links[0].link.uri.as_str()), (Some(("lock", true)), Some("TRANSPARENT"), "off", 30, "https://a.example.org/"));
        validate(&r).unwrap();
        let out = serde_json::to_value(&r).unwrap();
        assert_eq!(out["alarm"]["alarms"][0]["mode"], "lock");
        assert_eq!(out["alarm"]["alarms"][0]["minutes"], 30);
        assert_eq!(out["when"]["calendar"], serde_json::Value::Null);
        let bad: Rule = serde_json::from_str(r#"{"where":{"mode":"maybe"}}"#).unwrap();
        assert!(validate(&bad).is_err());
        let bad: Rule = serde_json::from_str(r#"{"status":{"status":{"mode":"off","value":"CONFIRMED"}}}"#).unwrap();
        assert!(validate(&bad).is_err());
        let bad: Rule = serde_json::from_str(r#"{"repeat":{"mode":"lock","rrule":"FREQ=NEVER"}}"#).unwrap();
        assert!(validate(&bad).is_err());
    }
}
