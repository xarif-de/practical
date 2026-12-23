//! /api/categories, /api/titles, /api/colors, /api/category-rules: the category and title index, colour changes,
//! per-user category rules.

use super::*;

/// One row of settings "Kategorien": the category, how many objects carry it, whether the user keeps a rule for it,
/// where it is used (`categories::Section`; a category only kept or only ruled is the user's own), whether two
/// spellings of it carry different rules, and (`?others=1`) the people whose different rule the user may take over.
#[derive(serde::Serialize)]
pub struct CategoryInfo {
    pub name: String,
    pub count: usize,
    pub rule: bool,
    pub section: crate::domain::categories::Section,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub conflict: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub others: Vec<Other>,
}

#[derive(serde::Serialize)]
pub struct Other {
    pub id: String,
    pub label: String,
}

#[derive(serde::Deserialize, Default)]
pub struct ScopeQ {
    /// "event" (the default) or "task" — category rules are kept apart per component
    #[serde(default)]
    pub scope: Option<String>,
}
pub(super) fn scope_of(q: &ScopeQ) -> &str {
    match q.scope.as_deref() {
        Some("task") => "task",
        _ => "event",
    }
}

#[derive(serde::Deserialize, Default)]
pub struct CategoriesQ {
    #[serde(default)]
    pub scope: Option<String>,
    /// "1": fill `others` (`categories::offers`, most of the call's time: only settings "Kategorien" shows them)
    #[serde(default)]
    pub others: Option<String>,
}

/// Every category of the visible calendars with its count, plus rule-only and kept categories (`catrules::placeholder`,
/// count 0); one per name in any case (`categories::key`); `others` only with `?others=1`. `PageView`: a page context,
/// so the call extends the session as before (it/sessions.rs).
pub(super) async fn categories(State(state): State<SharedState>, user: Principal, PageView(..): PageView, Query(q): Query<CategoriesQ>) -> AppResult<Json<Vec<CategoryInfo>>> {
    use crate::domain::categories::{self, Section, key};
    let sq = ScopeQ { scope: q.scope };
    let scope = scope_of(&sq);
    let stored = crate::domain::catrules::stored(&state.db, &user.id, scope).await?;
    let used = categories::index(&state, &user, scope).await?;
    let mut offers = if q.others.as_deref() == Some("1") {
        let seen: std::collections::HashSet<String> = used.iter().map(|u| key(&u.name)).collect();
        categories::offers(&state, &user, scope, &seen, &stored).await?
    } else {
        Default::default()
    };
    let ruled = |n: &str| crate::domain::catrules::find(&stored, n).is_some_and(|(_, r)| !r.is_empty());
    let mut out: Vec<CategoryInfo> = used
        .into_iter()
        .map(|u| CategoryInfo { rule: ruled(&u.name), conflict: crate::domain::catrules::conflict(&stored, &u.name), others: offers.remove(&key(&u.name)).unwrap_or_default().into_iter().map(|o| Other { id: o.id, label: o.label }).collect(), name: u.name, count: u.count, section: u.section })
        .collect();
    // rule-only and kept categories: one row per name in any case, the spelling with a rule first
    let mut rest: Vec<(&String, &crate::domain::catrules::Rule)> = stored.iter().collect();
    rest.sort_by_key(|(_, r)| r.is_empty());
    for (name, _) in rest {
        if !out.iter().any(|c| key(&c.name) == key(name)) {
            out.push(CategoryInfo { rule: ruled(name), conflict: crate::domain::catrules::conflict(&stored, name), others: vec![], name: name.clone(), count: 0, section: Section::Own });
        }
    }
    Ok(Json(out))
}

#[derive(Deserialize)]
pub(super) struct NameQ {
    #[serde(default)]
    scope: Option<String>,
    name: String,
}

/// The calendars carrying a category (`categories::carriers`): the choice of the rename, delete and recolour dialogs.
pub(super) async fn category_where(State(state): State<SharedState>, user: Principal, Query(q): Query<NameQ>) -> AppResult<Json<Vec<crate::domain::categories::Carrier>>> {
    let sq = ScopeQ { scope: q.scope };
    let scope = scope_of(&sq);
    Ok(Json(crate::domain::categories::carriers(&state, &user, scope, &q.name).await?))
}

/// The user's view rules naming a category (`categories::view_rules`): the rename dialog names them, the delete dialog
/// offers them as a choice.
pub(super) async fn category_views(State(state): State<SharedState>, user: Principal, Query(q): Query<NameQ>) -> AppResult<Json<Vec<crate::domain::categories::ViewRule>>> {
    let sq = ScopeQ { scope: q.scope };
    Ok(Json(crate::domain::categories::view_rules(&state, &user, scope_of(&sq), &q.name).await?))
}

/// The rules other people keep for a category that differ from the user's (`categories::offers`; only for a category
/// the user sees, only from people who share a calendar with the user and their rules).
pub(super) async fn category_offers(State(state): State<SharedState>, user: Principal, Query(q): Query<NameQ>) -> AppResult<Json<Vec<crate::domain::categories::Offered>>> {
    use crate::domain::categories::{self, key};
    let sq = ScopeQ { scope: q.scope };
    let scope = scope_of(&sq);
    let seen: std::collections::HashSet<String> = categories::index(&state, &user, scope).await?.iter().map(|u| key(&u.name)).collect();
    let stored = crate::domain::catrules::stored(&state.db, &user.id, scope).await?;
    Ok(Json(categories::offers(&state, &user, scope, &seen, &stored).await?.remove(&key(&q.name)).unwrap_or_default()))
}

#[derive(Deserialize)]
pub(super) struct Adopt {
    scope: String,
    name: String,
    /// whose rule
    from: String,
}

#[derive(serde::Serialize)]
pub(super) struct Adopted {
    /// the user's rule before, to put back (none: there was none)
    before: Option<crate::domain::catrules::Rule>,
    rule: crate::domain::catrules::Rule,
}

/// Takes over another person's rule for a category (one `category_offers` names). Their calendar choice stays the
/// user's own (`catrules::without_calendar`): the user's former choice is kept.
pub(super) async fn category_adopt(State(state): State<SharedState>, user: Principal, _: csrf::TokenOrBasic, Json(a): Json<Adopt>) -> AppResult<Json<Adopted>> {
    use crate::domain::{categories, catrules};
    let scope = if a.scope == "task" { "task" } else { "event" };
    let seen: std::collections::HashSet<String> = categories::index(&state, &user, scope).await?.iter().map(|u| categories::key(&u.name)).collect();
    let stored = catrules::stored(&state.db, &user.id, scope).await?;
    let offer = categories::offers(&state, &user, scope, &seen, &stored).await?.remove(&categories::key(&a.name)).unwrap_or_default().into_iter().find(|o| o.id == a.from).ok_or(AppError::NotFound)?;
    let before = catrules::find(&stored, &a.name).map(|(_, r)| r.clone()).filter(|r| !r.is_empty());
    let mut rule = offer.rule;
    rule.when.calendar = before.as_ref().and_then(|r| r.when.calendar.clone());
    let name = catrules::find(&stored, &a.name).map(|(n, _)| n.clone()).unwrap_or_else(|| a.name.trim().to_string());
    catrules::put(&state.db, &user.id, scope, &name, &rule).await?;
    Ok(Json(Adopted { before, rule }))
}

#[derive(Deserialize, serde::Serialize)]
pub(super) struct Sharing {
    share: bool,
}

/// Whether the user's category rules are offered to the people the user shares calendars with (`categories::people`
/// seen from their side; on unless switched off).
pub(super) async fn rule_sharing_get(State(state): State<SharedState>, user: Principal) -> AppResult<Json<Sharing>> {
    Ok(Json(Sharing { share: crate::domain::catrules::shares(&state.db, &user.id).await? }))
}

pub(super) async fn rule_sharing_put(State(state): State<SharedState>, user: Principal, _: csrf::TokenOrBasic, Json(s): Json<Sharing>) -> AppResult<Json<Sharing>> {
    crate::domain::catrules::set_shares(&state.db, &user.id, s.share).await?;
    Ok(Json(s))
}

/// Event titles with their counts: [[title, n], …], most used first.
pub(super) async fn titles(State(state): State<SharedState>, user: Principal) -> AppResult<Json<Vec<(String, usize)>>> {
    Ok(Json(events::title_counts(&state, &user).await?))
}

/// The colours in use, for the colour picker and the settings page "Farben".
pub(super) async fn colors_get(State(state): State<SharedState>, user: Principal) -> AppResult<Json<Vec<crate::domain::colors::Source>>> {
    Ok(Json(crate::domain::colors::sources(&state, &user).await?))
}

#[derive(Deserialize)]
pub(super) struct ColorSet {
    color: String,
}

#[derive(Deserialize)]
pub(super) struct CategoryRecolor {
    scope: String,
    pub(super) name: String,
    from: String,
    to: String,
    /// false: only count
    #[serde(default)]
    apply: bool,
    /// the calendars to recolour in ("principal/calendar id"); none: the user's own and their groups'
    #[serde(default)]
    cals: Option<Vec<String>>,
}

#[derive(serde::Serialize)]
pub(super) struct Count {
    pub(super) count: usize,
}

/// A category's colour changed from `from` to `to`: how many events/tasks with that category still carry
/// `from`, and with `apply` give them `to`.
pub(super) async fn color_category(State(state): State<SharedState>, user: Principal, _: csrf::TokenOrBasic, Json(c): Json<CategoryRecolor>) -> AppResult<Json<Count>> {
    use crate::domain::colors;
    let scope = if c.scope == "task" { "task" } else { "event" };
    let only = c.cals.as_ref().map(|v| v.iter().cloned().collect::<std::collections::HashSet<String>>());
    let keys = colors::category_objects(&state, &user, scope, &c.name, &c.from, only.as_ref()).await?;
    if c.apply {
        let to = c.to.trim().to_lowercase();
        // all of them are one change in the history
        let mut g = history::begin(&state, Actor { label: Some(format!("colors:{}", c.name)), ..Actor::ui(&user) }).await;
        for k in &keys {
            let [p, cal, id] = k.splitn(3, '/').collect::<Vec<_>>()[..] else { continue };
            g.object(Store::Cal, p, cal, id);
            colors::set_object_color(&state, &user, p, cal, id, &to).await?;
        }
        g.commit().await;
    }
    Ok(Json(Count { count: keys.len() }))
}

#[derive(Deserialize)]
pub(super) struct ColorBatch {
    pub(super) changes: Vec<crate::domain::colors::Change>,
    /// what the history calls it (a colours-page row: the entries' title)
    #[serde(default)]
    pub(super) name: String,
}

#[derive(serde::Serialize)]
pub(super) struct BatchDone {
    pub(super) count: usize,
    failed: usize,
}

/// The colour optimiser's result, or one colours-page row's entries, in one go (one change in the history, labelled
/// `colors:<name>`, or `colors-rm:<name>` when it only takes own colours away; assets/history.js `bulkTitle`): every change it lists; a failing one is counted, not fatal.
pub(super) async fn colors_batch(State(state): State<SharedState>, user: Principal, _: csrf::TokenOrBasic, Json(b): Json<ColorBatch>) -> AppResult<Json<BatchDone>> {
    if b.changes.len() > 5000 {
        return Err(AppError::bad("err-too-many-changes"));
    }
    let mut g = history::begin(&state, Actor { label: Some(format!("{}{}", if !b.changes.is_empty() && b.changes.iter().all(|c| c.color.is_empty()) { "colors-rm:" } else { "colors:" }, b.name.chars().filter(|c| !c.is_control()).take(200).collect::<String>())), ..Actor::ui(&user) }).await;
    for ch in &b.changes {
        if let ("event" | "task", [p, cal, id]) = (ch.kind.as_str(), ch.key.split('/').collect::<Vec<_>>().as_slice()) {
            g.object(Store::Cal, p, cal, id);
        }
    }
    // holiday colours are a read-modify-write of the user's settings (colors::apply)
    let _lock = match b.changes.iter().any(|c| matches!(c.kind.as_str(), "holiday" | "school")) {
        true => Some(state.guards.prefs(&user.id).await),
        false => None,
    };
    let (count, failed) = crate::domain::colors::apply(&state, &user, &b.changes).await?;
    g.commit().await;
    Ok(Json(BatchDone { count, failed }))
}

/// One element's colour: calendar and addressbook `{principal}/{id}`, event and task
/// `{principal}/{calendar}/{object}` ("" = it inherits again).
pub(super) async fn color_put(State(state): State<SharedState>, user: Principal, Path((kind, key)): Path<(String, String)>, _: csrf::TokenOrBasic, Json(c): Json<ColorSet>) -> AppResult<axum::http::StatusCode> {
    use crate::domain::colors;
    let parts: Vec<&str> = key.split('/').collect();
    let color = c.color.trim().to_lowercase();
    match (kind.as_str(), parts.as_slice()) {
        ("calendar", [p, id]) => colors::set_calendar_color(&state, &user, p, id, &color).await?,
        ("addressbook", [p, id]) => crate::domain::collections::set_addressbook_color_checked(&state, &user, p, id, &color).await?,
        ("event" | "task", [p, cal, id]) => {
            let mut g = history::begin(&state, Actor::ui(&user)).await;
            g.object(Store::Cal, p, cal, id);
            colors::set_object_color(&state, &user, p, cal, id, &color).await?;
            g.commit().await;
        }
        _ => return Err(AppError::bad("err-colour-target")),
    }
    Ok(axum::http::StatusCode::NO_CONTENT)
}

pub(super) async fn category_rules_get(State(state): State<SharedState>, user: Principal, Query(q): Query<ScopeQ>) -> AppResult<Json<std::collections::BTreeMap<String, crate::domain::catrules::Rule>>> {
    Ok(Json(crate::domain::catrules::all(&state.db, &user.id, scope_of(&q)).await?))
}

pub(super) async fn category_rule_put(State(state): State<SharedState>, user: Principal, Path(name): Path<String>, Query(q): Query<ScopeQ>, _: csrf::TokenOrBasic, Json(rule): Json<crate::domain::catrules::Rule>) -> AppResult<Json<crate::domain::catrules::Rule>> {
    crate::domain::catrules::put(&state.db, &user.id, scope_of(&q), &name, &rule).await?;
    Ok(Json(rule))
}

/// Deletes a category's rule; a category nothing carries stays, without a rule (deleting a category is
/// `/api/categories/edit`).
pub(super) async fn category_rule_delete(State(state): State<SharedState>, user: Principal, Path(name): Path<String>, Query(q): Query<ScopeQ>, _: csrf::TokenOrBasic) -> AppResult<Json<Created>> {
    crate::domain::catrules::delete(&state.db, &user.id, scope_of(&q), &name).await?;
    let (keys, _, rest) = crate::domain::categories::objects(&state, &user, scope_of(&q), &name, None).await?;
    if keys.is_empty() && rest == 0 && crate::domain::categories::valid_name(&name) {
        crate::domain::catrules::placeholder(&state.db, &user.id, scope_of(&q), &name).await?;
    }
    Ok(Json(Created { id: name }))
}

#[derive(Deserialize)]
pub(super) struct CategoryEdit {
    scope: String,
    name: String,
    /// the new name; none: delete the category
    #[serde(default)]
    to: Option<String>,
    /// false: only count
    #[serde(default)]
    apply: bool,
    /// the calendars to change ("principal/calendar id", `categories::carriers`); none: the user's own and their groups'
    #[serde(default)]
    cals: Option<Vec<String>>,
    /// a delete: the view rules to take the category out of (ids, `categories::view_rules`); a rename moves them all
    #[serde(default)]
    views: std::collections::HashSet<String>,
}

#[derive(serde::Serialize)]
pub(super) struct EditCount {
    /// the events/tasks that change (with `apply`: that changed)
    count: usize,
    /// those carrying the category in chosen calendars that are never written (read-only)
    skipped: usize,
    failed: usize,
    /// those keeping the old name: in calendars not chosen, read-only ones included (0: the edit is whole)
    rest: usize,
}

/// Renames (`to`) or deletes a category in a choice of calendars (`domain::categories`); without `apply` only counts.
/// All objects are one change in the history, with the rules and views it changed (`history::record_settings`), so it
/// can be undone; its label (assets/history.js `bulkTitle`) is `cat-rename:<name>\n<new name>` or `cat-delete:<name>`
/// (a category name holds no line break).
pub(super) async fn category_edit(State(state): State<SharedState>, user: Principal, _: csrf::TokenOrBasic, Json(c): Json<CategoryEdit>) -> AppResult<Json<EditCount>> {
    use crate::domain::categories::{self, Edit};
    let scope = if c.scope == "task" { "task" } else { "event" };
    let edit = match c.to.as_deref() {
        Some(to) => Edit::Rename(categories::checked_name(to)?),
        None => Edit::Delete,
    };
    let only = c.cals.as_ref().map(|v| v.iter().cloned().collect::<std::collections::HashSet<String>>());
    let (keys, skipped, rest) = categories::objects(&state, &user, scope, &c.name, only.as_ref()).await?;
    let mut failed = 0;
    if c.apply {
        let label = match &edit {
            Edit::Rename(to) => format!("cat-rename:{}\n{to}", c.name.trim()),
            Edit::Delete => format!("cat-delete:{}", c.name.trim()),
        };
        let before = categories::settings(&state, &user, scope).await?;
        let mut g = history::begin(&state, Actor { label: Some(label), ..Actor::ui(&user) }).await;
        for k in &keys {
            let [p, cal, id] = k.splitn(3, '/').collect::<Vec<_>>()[..] else { continue };
            g.object(Store::Cal, p, cal, id);
            if let Err(e) = categories::edit_object(&state, &user, k, &c.name, &edit).await {
                tracing::warn!("category edit {k}: {e}");
                failed += 1;
            }
        }
        let change = g.commit().await;
        categories::edit_rules(&state, &user, scope, &c.name, &edit, rest + failed == 0).await?;
        // after a failed object the category is still there: its view rules stay, and a second try offers them again
        if matches!(edit, Edit::Delete) && scope == "event" && failed == 0 && !c.views.is_empty() {
            categories::drop_from_views(&state, &user, &c.name, &c.views).await?;
        }
        let after = categories::settings(&state, &user, scope).await?;
        if let Some(id) = change.filter(|_| before != after) {
            history::record_settings(&state, id, &user.id, scope, &before, &after).await?;
        }
    }
    Ok(Json(EditCount { count: keys.len() - failed, skipped, failed, rest: rest + failed }))
}

#[derive(Deserialize)]
pub(super) struct CategoryNew {
    scope: String,
    name: String,
}

/// A new category without a rule (settings "Kategorien", +): kept as a placeholder until an event or task carries it
/// or a rule is saved for it; a name that already has a rule keeps it.
pub(super) async fn category_new(State(state): State<SharedState>, user: Principal, _: csrf::TokenOrBasic, Json(c): Json<CategoryNew>) -> AppResult<Json<Created>> {
    let scope = if c.scope == "task" { "task" } else { "event" };
    let name = crate::domain::categories::checked_name(&c.name)?;
    if crate::domain::catrules::find(&crate::domain::catrules::stored(&state.db, &user.id, scope).await?, name).is_none() {
        crate::domain::catrules::placeholder(&state.db, &user.id, scope, name).await?;
    }
    Ok(Json(Created { id: name.to_string() }))
}
