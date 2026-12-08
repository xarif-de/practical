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

/// The rules of the user's categories in `scope`; a category kept without a rule (`placeholder`) has none.
pub async fn all(db: &SqlitePool, principal: &str, scope: &str) -> AppResult<BTreeMap<String, Rule>> {
    let mut out = stored(db, principal, scope).await?;
    out.retain(|_, r| !r.is_empty());
    Ok(out)
}

/// The categories kept without a rule and without any event or task carrying them yet (settings "Kategorien", +):
/// a row with an empty rule. A rule saved later replaces it; deleting the category removes it.
pub async fn placeholders(db: &SqlitePool, principal: &str, scope: &str) -> AppResult<Vec<String>> {
    Ok(stored(db, principal, scope).await?.into_iter().filter(|(_, r)| r.is_empty()).map(|(n, _)| n).collect())
}

/// Keeps category `name` without a rule (`placeholders`).
pub async fn placeholder(db: &SqlitePool, principal: &str, scope: &str, name: &str) -> AppResult<()> {
    put(db, principal, scope, name, &Rule::default()).await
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

pub async fn put(db: &SqlitePool, principal: &str, scope: &str, category: &str, rule: &Rule) -> AppResult<()> {
    let name = category.trim();
    if name.is_empty() || name.len() > 80 || name.contains([',', '\n', '\r']) {
        return Err(AppError::bad("err-category-name"));
    }
    validate(rule)?;
    if !valid_scope(scope) {
        return Err(AppError::bad("err-rule-scope"));
    }
    sqlx::query("INSERT INTO practical_category_rules (principal, scope, category, rule_json, updated_at) VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP) ON CONFLICT(principal, scope, category) DO UPDATE SET rule_json = excluded.rule_json, updated_at = CURRENT_TIMESTAMP")
        .bind(principal).bind(scope).bind(name).bind(serde_json::to_string(rule).unwrap()).execute(db).await?;
    Ok(())
}

pub async fn delete(db: &SqlitePool, principal: &str, scope: &str, category: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM practical_category_rules WHERE principal = ? AND scope = ? AND category = ?").bind(principal).bind(scope).bind(category.trim()).execute(db).await?;
    Ok(())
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
