//! JSON endpoints used by app.js: SSE change stream, event/contact/task CRUD,
//! search, push subscriptions. All mutations need the CSRF header (the origin
//! guard already rejected cross-site requests before we get here).
//!
//! - `/api/changes` ([`changes`]): the SSE stream of the [`ChangeEvent`](crate::state::ChangeEvent)s the change poller broadcasts.
//! - Create and delete go through one envelope each, [`create_object`] and [`delete_object`].
//! - The body limit is 8 MiB: embedded files ride in the JSON body as base64.
//! - One sub-module per area: events (+ mentions, alarm presets; [`MentionCache`]), categories, contacts,
//!   tasks, search, bulk (one change to many entries), push, geo, and PractiCalUploader's upload (its own 32 MiB limit).

use crate::csrf;
use crate::domain::contacts::{self, Contact, ContactInput};
use crate::domain::events::{self, EventDetail, EventInput};
use crate::domain::geo;
use crate::domain::history::{self, Actor};
use crate::domain::history_text::Store;
use crate::domain::prefs;
use crate::domain::search;
use crate::domain::tasks::{self, TaskDetail, TaskInput};
use crate::error::{AppError, AppResult};
use crate::routes::calendar::PageView;
use crate::state::SharedState;
use axum::Router;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{get, post};
use crate::extract::{Json, Path, Query};
use futures_util::StreamExt;
use futures_util::stream::Stream;
use rustical_store::auth::Principal;
use serde::Deserialize;
use std::convert::Infallible;
use tower_sessions::Session;

mod event_api;
mod category_api;
mod views_api;
mod contact_api;
mod task_api;
mod search_api;
mod bulk_api;
mod push_api;
mod geo_api;
mod uploader_api;
pub use event_api::*;
pub use category_api::*;
use contact_api::*;
use task_api::*;
use search_api::*;
use bulk_api::*;
use push_api::*;
use geo_api::*;

/// Live updates: one SSE stream per browser tab; events are filtered to the collections the user can see (own
/// principal + groups). What the stream took when it opened is checked again before an event goes out, once
/// `Guards::access` says so (a logout, a membership change, or `recheck` passed: [`crate::state::StreamAccess`]): a session
/// that ended ends the stream with `auth` `login` (what `auth::require_user` answers a new one; popovers-stream.js asks
/// whether the browser holds a valid session still — a login in another tab replaces it — and reconnects, else goes to
/// the login), a membership that ended filters its group out (it/http.rs
/// `the_change_stream_follows_logout_and_membership`, `..._trash_restore_and_token_revocation`). A read that fails keeps
/// what was checked last: a database hiccup must not log anybody out. The first event is always checked: the memberships
/// came from `AuthenticationLayer` before this handler read the epoch, a change in between would otherwise go unseen.
async fn changes(State(state): State<SharedState>, user: Principal, session: Session, headers: HeaderMap, Query(q): Query<ChangesQ>, axum::Extension(store): axum::Extension<crate::sessions::DbStore>) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let rx = state.changes.subscribe();
    // signed in as another user than the page is: says so at once (`auth` `user`) and ends
    let other_user = q.user.as_deref().is_some_and(|u| u != user.id);
    // what signed the request in, checked again later: an app token (Basic wins over a session in AuthenticationLayer, if
    // it passes there), else the session (a browser)
    let sid = match session.id() {
        Some(id) if session.get::<String>(crate::ctx::SESSION_USER).await.ok().flatten().as_deref() == Some(user.id.as_str()) => Some(id),
        _ => None,
    };
    let auth = headers.get(axum::http::header::AUTHORIZATION).and_then(|v| v.to_str().ok()).map(str::to_string);
    let by = match &auth {
        None => By::from_session(sid),
        Some(a) => match basic_token(&state, a, &user.id).await {
            Ok(Some((owner, token))) => By::Token { owner, token },
            Ok(None) => By::from_session(sid),
            // not known which of the two signed it in: asked again at the next check
            Err(()) => By::Pending { auth: a.clone(), session: sid },
        },
    };
    let seen = Seen { mine: user.memberships().into_iter().map(str::to_string).collect(), epoch: None, at: tokio::time::Instant::now() };
    let st = state.clone();
    let stream = futures_util::stream::unfold((Box::pin(tokio_stream_wrapper(rx)), seen, by, false), move |(mut events, mut seen, mut by, over)| {
        let (state, store, id) = (st.clone(), store.clone(), user.id.clone());
        async move {
            if over {
                return None;
            }
            if other_user {
                return Some((Ok(Event::default().event("auth").data("user")), (events, seen, by, true)));
            }
            loop {
                let ev = match events.next().await? {
                    Ok(ev) => ev,
                    // the receiver fell behind the channel (256): changes were dropped unseen, so the page reloads its
                    // data as after a reconnect (it/http.rs `a_change_stream_that_falls_behind_asks_for_a_resync`)
                    Err(()) => return Some((Ok(Event::default().event("resync").data("lagged")), (events, seen, by, false))),
                };
                let access = &state.guards.access;
                let mine = seen.mine.iter().any(|m| m == &ev.principal);
                if seen.epoch != Some(access.epoch()) || (mine && seen.at.elapsed() >= access.recheck()) {
                    let epoch = access.epoch();
                    match still_allowed(&state, &store, &mut by, &id).await {
                        Some(None) => return Some((Ok(Event::default().event("auth").data("login")), (events, seen, by, true))),
                        Some(Some(m)) => seen = Seen { mine: m, epoch: Some(epoch), at: tokio::time::Instant::now() },
                        None => {}
                    }
                }
                if seen.mine.iter().any(|m| m == &ev.principal) {
                    return Some((Ok(Event::default().event("change").json_data(&ev).unwrap_or_else(|_| Event::default())), (events, seen, by, false)));
                }
            }
        }
    });
    // ends when the server stops: an open stream would hold the graceful shutdown until SIGKILL
    Sse::new(stream.take_until(state.guards.stopping())).keep_alive(KeepAlive::default())
}

/// `/api/changes?user=`: the user the page was made for (popovers-stream.js). A login in another tab of the browser
/// replaces the session (a new id: `auth::cycle_on_login`), and the page then reconnects with the new one; one of another
/// user is answered `auth` `user` (it/http.rs `a_change_stream_of_another_user_than_the_page_says_so`).
#[derive(Deserialize)]
struct ChangesQ {
    #[serde(default)]
    user: Option<String>,
}

/// What an open change stream last checked ([`changes`]); `epoch` `None`: not yet.
struct Seen {
    mine: Vec<String>,
    epoch: Option<u64>,
    at: tokio::time::Instant,
}

/// How a change stream's request was signed in ([`changes`]).
enum By {
    /// an app token: its owner (the Basic user name before a `$group`) and its id
    Token { owner: String, token: String },
    Session(tower_sessions::session::Id),
    /// a Basic header whose token could not be read when the stream opened (a database error): looked up again at the
    /// next check, so a revoked token is not missed and a passing error logs nobody out
    Pending { auth: String, session: Option<tower_sessions::session::Id> },
    /// nothing that signed the request in holds any more by the time the handler looked (a token deleted, or its owner
    /// out of the group, between AuthenticationLayer and here; no session of this user): ends at the first check
    Neither,
}

impl By {
    fn from_session(sid: Option<tower_sessions::session::Id>) -> Self {
        sid.map_or(By::Neither, By::Session)
    }
}

/// The app token `auth` (an Authorization header) signs `user` in with, as rustical_store's AuthenticationLayer decides
/// it (crates/store/src/auth/middleware.rs at v0.20.1-xarif.4): user name `owner` signs in as `owner`; `owner$group` as
/// the group, only if `owner` is one of its members; the password `<token id prefix>_<secret>` checked by
/// `validate_app_token`. `Ok(None)`: the header does not sign `user` in (the layer then kept the session's principal);
/// `Err`: a read failed. One password hash check, and only once the name fits.
async fn basic_token(state: &SharedState, auth: &str, user: &str) -> Result<Option<(String, String)>, ()> {
    use base64ct::Encoding;
    use rustical_store::auth::AuthenticationProvider;
    let Some((scheme, b64)) = auth.trim().split_once(' ') else { return Ok(None) };
    let Some(raw) = scheme.eq_ignore_ascii_case("basic").then(|| base64ct::Base64::decode_vec(b64.trim()).ok().and_then(|b| String::from_utf8(b).ok())).flatten() else { return Ok(None) };
    let Some((name, password)) = raw.split_once(':') else { return Ok(None) };
    let owner = match name.split_once('$') {
        None if name == user => name,
        Some((owner, group)) if group == user => {
            if !state.principals().get_principal(owner).await.map_err(|_| ())?.is_some_and(|o| o.memberships().contains(&group)) {
                return Ok(None);
            }
            owner
        }
        _ => return Ok(None),
    };
    let (prefix, secret) = password.split_once('_').unwrap_or(("", password));
    let tokens = state.principals().get_app_tokens(owner).await.map_err(|_| ())?;
    Ok(tokens.into_iter().find(|t| t.id.starts_with(prefix) && password_auth::verify_password(secret, t.token.as_ref()).is_ok()).map(|t| (owner.to_string(), t.id)))
}

/// `user`'s memberships (self included) if the stream may go on: `Some(None)` once its session ended, its app token was
/// deleted (or its owner left the group it acts for) or the principal is gone; `None` when a read failed (the caller keeps
/// what it had and asks again next time). Resolves a `By::Pending`.
async fn still_allowed(state: &SharedState, store: &crate::sessions::DbStore, by: &mut By, user: &str) -> Option<Option<Vec<String>>> {
    use rustical_store::auth::AuthenticationProvider;
    if let By::Pending { auth, session } = by {
        *by = match basic_token(state, auth, user).await.ok()? {
            Some((owner, token)) => By::Token { owner, token },
            // neither the token (gone, or its owner out of the group) nor a session of this user signs the stream in
            None if session.is_none() => return Some(None),
            None => By::from_session(*session),
        };
    }
    match by {
        By::Session(id) if store.user_of(id).await.ok()?.as_deref() != Some(user) => return Some(None),
        By::Token { owner, token } => {
            if !state.principals().get_app_tokens(owner).await.ok()?.iter().any(|t| &t.id == token) {
                return Some(None);
            }
            if owner != user && !state.principals().get_principal(owner).await.ok()?.is_some_and(|o| o.memberships().contains(&user)) {
                return Some(None);
            }
        }
        By::Neither => return Some(None),
        _ => {}
    }
    Some(state.principals().get_principal(user).await.ok()?.map(|p| p.memberships().into_iter().map(str::to_string).collect()))
}

/// Broadcast receiver as a stream. `unfold` keeps the pending `recv()` future between polls, so its
/// waker survives; a fresh `recv()` per poll would drop the waiter and the stream only moved on the
/// SSE keep-alive tick (15 s) — measured 2026-09-16 with /dev/reload.
fn tokio_stream_wrapper(rx: tokio::sync::broadcast::Receiver<crate::state::ChangeEvent>) -> impl Stream<Item = Result<crate::state::ChangeEvent, ()>> {
    futures_util::stream::unfold(rx, |mut rx| async move {
        match rx.recv().await {
            Ok(v) => Some((Ok(v), rx)),
            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => Some((Err(()), rx)),
            Err(tokio::sync::broadcast::error::RecvError::Closed) => None,
        }
    })
}

/// The version a write is based on: the body's `etag` (app.js sends the one it read), else `If-Match`.
/// None: the write would overwrite blindly — refused with 428 (a client re-reads, then writes).
fn precondition(body: Option<&str>, headers: &HeaderMap) -> AppResult<String> {
    body.filter(|e| !e.is_empty())
        .map(str::to_string)
        .or_else(|| headers.get(axum::http::header::IF_MATCH).and_then(|v| v.to_str().ok()).map(|v| v.trim().to_string()).filter(|v| !v.is_empty() && v != "*"))
        .ok_or_else(|| AppError::Rejected(axum::http::StatusCode::PRECONDITION_REQUIRED, crate::error::Msg { key: "err-etag-required", args: vec![] }))
}

/// The version a DELETE is based on: `?etag=` (the editors send the one they read), else `If-Match` (not `*`). Unlike a
/// write's [`precondition`] it may be absent: the delete then takes whatever version is stored (scripts, the seed).
fn version(query: Option<&str>, headers: &HeaderMap) -> Option<String> {
    precondition(query, headers).ok()
}

/// `?etag=` of a DELETE ([`version`]).
#[derive(Deserialize)]
struct VersionQ {
    #[serde(default)]
    etag: Option<String>,
}

/// POST of one event, task or contact: one change in the history. The history guard is taken before
/// `create` runs (a future does nothing before it is awaited), so the write is attributed to the user.
async fn create_object(state: &SharedState, user: &Principal, store: Store, p: &str, c: &str, create: impl Future<Output = AppResult<String>>) -> AppResult<Json<Created>> {
    let mut g = history::begin(state, Actor::ui(user)).await;
    let id = create.await?;
    g.object(store, p, c, &id);
    g.commit().await;
    Ok(Json(Created { id }))
}

/// DELETE of one event, task or contact: one change in the history. `etag`: the version the view showed (`version`).
async fn delete_object(state: &SharedState, user: &Principal, store: Store, p: &str, c: &str, id: String, etag: Option<&str>) -> AppResult<Json<Created>> {
    let mut g = history::begin(state, Actor::ui(user)).await;
    g.object(store, p, c, &id);
    crate::domain::collections::delete_object(state, user, store, p, c, &id, etag).await?;
    g.commit().await;
    Ok(Json(Created { id }))
}

#[derive(serde::Serialize)]
pub struct Created {
    pub id: String,
}

pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/api/alarm-presets", get(alarm_presets_get).put(alarm_presets_put))
        .route("/api/geo/search", get(geo_search))
        .route("/api/geo/reverse", get(geo_reverse))
        .route("/api/changes", get(changes))
        .route("/api/events/suggest", get(event_suggest))
        .route("/api/events/{p}/{c}/{id}", get(get_event).put(update_event).delete(delete_event))
        .route("/api/events/{p}/{c}/{id}/move", post(move_event))
        .route("/api/events/{p}/{c}/{id}/attach/{n}", get(event_attachment))
        .route("/api/contacts", post(create_contact))
        .route("/api/contacts/{p}/{a}/{id}", get(get_contact).put(update_contact).delete(delete_contact))
        .route("/api/contacts/{p}/{a}/{id}/vcf", get(contact_vcf))
        .route("/api/tasks", post(create_task))
        .route("/api/tasks/{p}/{c}/{id}", get(get_task).put(update_task).delete(delete_task))
        .route("/api/search", get(api_search))
        .route("/api/search/values", get(search_values))
        .route("/api/bulk/read", post(bulk_read))
        .route("/api/bulk/edit", post(bulk_edit))
        .route("/api/bulk/delete", post(bulk_delete))
        .route("/api/search/history", get(history_get).post(history_post).delete(history_clear))
        .route("/api/search/history/{id}", axum::routing::delete(history_delete))
        .route("/api/mentions", get(mentions))
        .route("/api/categories", get(categories))
        .route("/api/titles", get(titles))
        .route("/api/colors", get(colors_get))
        .route("/api/search/objects", post(search_objects))
        .route("/api/colors/category", post(color_category))
        .route("/api/colors/batch", post(colors_batch))
        .route("/api/colors/{kind}/{*key}", axum::routing::put(color_put))
        .route("/api/categories/edit", post(category_edit))
        .route("/api/categories/new", post(category_new))
        .route("/api/categories/where", get(category_where))
        .route("/api/categories/views", get(category_views))
        .route("/api/category-rules", get(category_rules_get))
        .route("/api/category-offers", get(category_offers))
        .route("/api/category-offers/adopt", post(category_adopt))
        .route("/api/category-sharing", get(rule_sharing_get).put(rule_sharing_put))
        .route("/api/category-rules/{name}", axum::routing::put(category_rule_put).delete(category_rule_delete))
        .route("/api/views", get(views_api::views_get).put(views_api::views_put))
        .route("/api/push/key", get(push_key))
        .route("/api/push/subscriptions", get(push_list).post(push_subscribe).delete(push_unsubscribe))
        .layer(axum::extract::DefaultBodyLimit::max(8 * 1024 * 1024)) // embedded files ride in the JSON body as base64
}

/// PractiCalUploader's `/api/uploader` (`uploader_api`): merged OUTSIDE the session-guarded routes, as its device
/// secret is no app token, so neither `auth::require_user` nor RustiCal's layer knows it; the route checks it itself.
/// A snapshot is bigger than an edit (`uploader::MAX_BODY`).
pub fn device_router() -> Router<SharedState> {
    Router::new()
        .route("/api/uploader", axum::routing::put(uploader_api::upload).get(uploader_api::info))
        .layer(axum::extract::DefaultBodyLimit::max(crate::domain::uploader::MAX_BODY))
        .route_layer(axum::middleware::from_fn(crate::error::catch_panic))
}

/// A request to [`device_router`]: authenticated by the device's Basic credentials alone, never by the cookie session,
/// so the origin check has nothing to protect (`csrf::origin_guard`).
pub fn is_device_endpoint(path: &str) -> bool {
    path == "/api/uploader"
}

#[cfg(test)]
mod stream_tests {
    use super::{By, still_allowed};

    /// A Basic stream whose token could not be read when it opened: the next check looks it up again — a read that fails
    /// again keeps the stream (and asks once more), a token found makes it a token stream, a token gone ends it.
    #[tokio::test]
    async fn an_unresolved_token_is_looked_up_again_at_the_next_check() {
        use base64ct::Encoding;
        let s = crate::it::seed::seed().await;
        let state = s.app.state.clone();
        let store = crate::sessions::DbStore::new(state.db.clone());
        let bob = s.app.principal("bob").await;
        let token = crate::domain::tokens::create(&state, &bob, "test").await.unwrap();
        let auth = format!("Basic {}", base64ct::Base64::encode_string(format!("bob:{token}").as_bytes()));
        let pending = || By::Pending { auth: auth.clone(), session: None };
        // the tokens' table unreadable: no decision, still pending
        sqlx::raw_sql("ALTER TABLE app_tokens RENAME TO app_tokens_away").execute(&state.db).await.unwrap();
        let mut by = pending();
        assert_eq!(still_allowed(&state, &store, &mut by, "bob").await, None);
        assert!(matches!(by, By::Pending { .. }));
        sqlx::raw_sql("ALTER TABLE app_tokens_away RENAME TO app_tokens").execute(&state.db).await.unwrap();
        // readable again: the token, the stream goes on as a token stream
        let m = still_allowed(&state, &store, &mut by, "bob").await.unwrap().unwrap();
        assert!(m.iter().any(|g| g == "group.familie"));
        assert!(matches!(&by, By::Token { owner, .. } if owner == "bob"));
        // revoked before it was ever resolved: ends
        let id = crate::domain::tokens::list(&state, &bob).await.unwrap().into_iter().find(|t| t.name == "test").unwrap().id;
        crate::domain::tokens::delete(&state, &bob, &id).await.unwrap();
        let mut by = pending();
        assert_eq!(still_allowed(&state, &store, &mut by, "bob").await, Some(None));
    }

    /// Fails on the code before (`Neither` went on for ever): a stream whose Basic token no longer signed the user in when
    /// the handler looked (deleted between AuthenticationLayer and the handler), with no session, ends at the first check.
    #[tokio::test]
    async fn a_stream_nothing_signs_in_any_more_ends_at_the_first_check() {
        let s = crate::it::seed::seed().await;
        let store = crate::sessions::DbStore::new(s.app.state.db.clone());
        assert_eq!(still_allowed(&s.app.state, &store, &mut By::Neither, "bob").await, Some(None));
    }
}
