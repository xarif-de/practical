//! /api/bulk/read, /edit, /delete: one change to many entries (`domain::bulk`), the "all results" dialog's selection.

use super::*;
use crate::domain::bulk::{self, Done, Form, Item, Kind, Patch};

#[derive(Deserialize)]
pub(super) struct ReadIn {
    kind: Kind,
    keys: Vec<String>,
}

pub(super) async fn bulk_read(State(state): State<SharedState>, user: Principal, PageView(_, vc): PageView, _: csrf::TokenOrBasic, Json(b): Json<ReadIn>) -> AppResult<Json<Form>> {
    if b.keys.len() > bulk::MAX {
        return Err(AppError::bad("err-too-many-changes"));
    }
    Ok(Json(bulk::read(&state, &user, b.kind, &b.keys, vc.tz).await?))
}

#[derive(Deserialize)]
pub(super) struct EditIn {
    kind: Kind,
    items: Vec<Item>,
    #[serde(flatten)]
    patch: Patch,
}

#[derive(serde::Serialize)]
pub(super) struct Refused {
    title: String,
    why: String,
}

#[derive(serde::Serialize)]
pub(super) struct Answer {
    changed: usize,
    same: usize,
    failed: Vec<Refused>,
    /// need a confirmation: sent again with `confirm`
    ask: Vec<Item>,
    /// the question is (also) about reminders a share does not keep
    ask_alarms: bool,
    /// the history's change, for the toast's undo (`/api/history/{id}/undo`)
    change: Option<i64>,
}

/// Runs `work` under one history guard and records what it touched as one change.
async fn answer(state: &SharedState, user: &Principal, kind: Kind, lang: &str, work: impl Future<Output = AppResult<Done>>) -> AppResult<Json<Answer>> {
    let mut g = history::begin(state, Actor::ui(user)).await;
    let d = work.await?;
    for (p, c, id) in &d.touched {
        g.object(kind.store(), p, c, id);
    }
    let change = g.commit().await;
    for (t, e) in &d.failed {
        tracing::debug!("bulk change of {t:?} refused: {e}");
    }
    Ok(Json(Answer {
        changed: d.changed,
        same: d.same,
        failed: d.failed.iter().map(|(t, e)| Refused { title: t.clone(), why: e.user_message(&state.i18n, lang) }).collect(),
        ask_alarms: d.ask.iter().any(|(_, e)| matches!(e, AppError::ConfirmAlarms)),
        ask: d.ask.into_iter().map(|(i, _)| i).collect(),
        change,
    }))
}

pub(super) async fn bulk_edit(State(state): State<SharedState>, user: Principal, PageView(ctx, vc): PageView, _: csrf::TokenOrBasic, Json(b): Json<EditIn>) -> AppResult<Json<Answer>> {
    if b.items.len() > bulk::MAX {
        return Err(AppError::bad("err-too-many-changes"));
    }
    answer(&state, &user, b.kind, &ctx.lang, bulk::edit(&state, &user, b.kind, &b.items, &b.patch, vc.tz)).await
}

#[derive(Deserialize)]
pub(super) struct DeleteIn {
    kind: Kind,
    items: Vec<Item>,
}

pub(super) async fn bulk_delete(State(state): State<SharedState>, user: Principal, PageView(ctx, vc): PageView, _: csrf::TokenOrBasic, Json(b): Json<DeleteIn>) -> AppResult<Json<Answer>> {
    if b.items.len() > bulk::MAX {
        return Err(AppError::bad("err-too-many-changes"));
    }
    answer(&state, &user, b.kind, &ctx.lang, async { Ok(bulk::delete(&state, &user, b.kind, &b.items, vc.tz).await) }).await
}
