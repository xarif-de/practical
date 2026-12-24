//! /api/search, /api/search/values, /api/search/objects, /api/events/suggest, /api/search/history.

use super::*;

#[derive(Deserialize)]
pub(super) struct SearchQuery {
    #[serde(deserialize_with = "crate::extract::text")]
    pub(super) q: String,
    /// "1": the "all results" dialog (200 per kind, 2000 for a category or source filter) instead of the drop-down's 5;
    /// "max": 2000 whatever the query ("select all" beyond the 200)
    #[serde(default)]
    all: Option<String>,
    /// "all": events of every year, not only ±2 years around today (the dialog's switch)
    #[serde(default)]
    span: Option<String>,
}

pub(super) async fn api_search(State(state): State<SharedState>, user: Principal, PageView(ctx, vc): PageView, Query(q): Query<SearchQuery>) -> AppResult<Json<search::SearchResult>> {
    // a category's hits are listed whole in the dialog (the settings page links its count there)
    let limit = match q.all.as_deref() {
        Some("max") => crate::domain::bulk::MAX,
        Some("1") if { let f = search::split_filters(&q.q); !f.cats.is_empty() || !f.sources.is_empty() } => crate::domain::bulk::MAX,
        Some("1") => 200,
        _ => 5,
    };
    let mut r = search::search(&state, &user, &q.q, vc.today, vc.tz, &ctx.lang, limit, q.span.as_deref() == Some("all")).await?;
    if q.all.is_some() {
        search::mark_read_only(&state, &user, &mut r).await?;
    }
    Ok(Json(r))
}

/// The values the search field offers after `category:` and `source:` (`search::values`).
pub(super) async fn search_values(State(state): State<SharedState>, user: Principal) -> AppResult<Json<search::Values>> {
    Ok(Json(search::values(&state, &user).await?))
}

#[derive(Deserialize)]
pub(super) struct ObjectKeys {
    pub(super) keys: Vec<String>,
}

/// Exactly these events and tasks ("principal/calendar/object") as search results, of all years: what a colours-page row
/// counts. A text search could not tell them from others of the same title. Only what the user sees is found.
pub(super) async fn search_objects(State(state): State<SharedState>, user: Principal, PageView(ctx, vc): PageView, _: csrf::TokenOrBasic, Json(b): Json<ObjectKeys>) -> AppResult<Json<search::SearchResult>> {
    if b.keys.len() > 5000 {
        return Err(AppError::bad("err-too-many-changes"));
    }
    let mut r = search::objects(&state, &user, &b.keys.into_iter().collect(), vc.today, vc.tz, &ctx.lang).await?;
    search::mark_read_only(&state, &user, &mut r).await?;
    Ok(Json(r))
}

#[derive(Deserialize)]
pub(super) struct SuggestQuery {
    #[serde(deserialize_with = "crate::extract::text")]
    pub(super) q: String,
}

/// The event editor's title suggestions for a new event (`search::suggest`): three past events.
pub(super) async fn event_suggest(State(state): State<SharedState>, user: Principal, PageView(ctx, vc): PageView, Query(q): Query<SuggestQuery>) -> AppResult<Json<Vec<search::Suggestion>>> {
    let now = crate::clock::now().with_timezone(&vc.tz).naive_local();
    Ok(Json(search::suggest(&state, &user, &q.q, now, vc.tz, &ctx.lang, 3).await?))
}

/// The user's search history; a result kept with an entry (`target`: its key "home/collection/…" and title) whose
/// collection the user no longer sees (a share ended, a group left) goes from the answer: its title stays private and
/// it could not be opened. The query itself stays.
pub(super) async fn history_get(State(state): State<SharedState>, user: Principal) -> AppResult<Json<Vec<crate::domain::search_history::Entry>>> {
    let days = prefs::get(&state.db, &user.id).await?.history_days();
    let mut list = crate::domain::search_history::list(&state.db, &user.id, days).await?;
    let cals = crate::domain::collections::calendars_for(&state, &user, false).await?;
    let abs = crate::domain::collections::addressbooks_for(&state, &user, false).await?;
    let seen: std::collections::HashSet<String> = cals.iter().map(|c| format!("{}/{}", c.principal, c.id)).chain(abs.iter().map(|a| format!("{}/{}", a.principal, a.id))).collect();
    for e in &mut list {
        let gone = e.target.as_ref().and_then(|t| t.get("key")).and_then(|k| k.as_str()).is_some_and(|k| {
            let mut p = k.splitn(3, '/');
            match (p.next(), p.next()) {
                (Some(h), Some(c)) => !seen.contains(&format!("{h}/{c}")),
                _ => false,
            }
        });
        if gone {
            e.target = None;
        }
    }
    Ok(Json(list))
}

#[derive(Deserialize)]
pub(super) struct HistoryIn {
    pub(super) q: String,
    #[serde(default)]
    pub(super) target: Option<serde_json::Value>,
}

pub(super) async fn history_post(State(state): State<SharedState>, user: Principal, _: csrf::TokenOrBasic, Json(b): Json<HistoryIn>) -> AppResult<Json<bool>> {
    if b.q.chars().count() > 200 || b.target.as_ref().is_some_and(|t| t.to_string().len() > 2000) {
        return Err(AppError::bad("err-too-long"));
    }
    let days = prefs::get(&state.db, &user.id).await?.history_days();
    crate::domain::search_history::record(&state.db, &user.id, &b.q, b.target.as_ref(), days).await?;
    Ok(Json(days != 0))
}

pub(super) async fn history_clear(State(state): State<SharedState>, user: Principal, _: csrf::TokenOrBasic) -> AppResult<Json<bool>> {
    crate::domain::search_history::clear(&state.db, &user.id).await?;
    Ok(Json(true))
}

pub(super) async fn history_delete(State(state): State<SharedState>, user: Principal, Path(id): Path<i64>, _: csrf::TokenOrBasic) -> AppResult<Json<bool>> {
    crate::domain::search_history::remove(&state.db, &user.id, id).await?;
    Ok(Json(true))
}
