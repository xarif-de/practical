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

/// An entry that waits for an answer: `q` names the flag to send it again with.
#[derive(serde::Serialize)]
pub(super) struct Question {
    #[serde(flatten)]
    item: Item,
    q: &'static str,
    /// `confirm_series`: occurrences changed on their own that would be lost
    lost: usize,
}

#[derive(serde::Serialize)]
pub(super) struct Answer {
    changed: usize,
    same: usize,
    failed: Vec<Refused>,
    /// need a confirmation: sent again with the question's flag (`events::Confirmed`)
    ask: Vec<Question>,
    /// the history's change, for the toast's undo (`/api/history/{id}/undo`)
    change: Option<i64>,
    /// old key → new key of the entries that went to another collection: the page follows the open one (js/bulk.js)
    moved: std::collections::BTreeMap<String, String>,
}

/// What a request asks for ([`run`]).
enum Work {
    Edit(Patch),
    Delete,
}

/// Runs the work under one history guard and records what it touched as one change. In a task of its own: a browser that
/// goes away drops the request's future, which would stop between two entries, or between the two halves of a move, and
/// leave the written ones without their change.
async fn run(state: SharedState, user: Principal, kind: Kind, items: Vec<Item>, work: Work, tz: chrono_tz::Tz, lang: String) -> AppResult<Json<Answer>> {
    if items.len() > bulk::MAX {
        return Err(AppError::bad("err-too-many-changes"));
    }
    tokio::spawn(async move {
        let mut g = history::begin(&state, Actor::ui(&user)).await;
        let d: Done = match work {
            Work::Edit(p) => bulk::edit(&state, &user, kind, &items, &p, tz).await?,
            Work::Delete => bulk::delete(&state, &user, kind, &items, tz).await,
        };
        for (p, c, id) in &d.touched {
            g.object(kind.store(), p, c, id);
        }
        let change = g.commit().await;
        for (t, e) in &d.failed {
            tracing::debug!("bulk change of {t:?} refused: {e}");
        }
        let question = |(item, e): (Item, AppError)| match e {
            AppError::ConfirmSeries(lost) => Question { item, q: "confirm_series", lost },
            AppError::ConfirmAlarms => Question { item, q: "confirm_alarms", lost: 0 },
            _ => Question { item, q: "confirm_visibility", lost: 0 },
        };
        Ok(Json(Answer {
            changed: d.changed,
            same: d.same,
            failed: d.failed.iter().map(|(t, e)| Refused { title: t.clone(), why: e.user_message(&state.i18n, &lang) }).collect(),
            ask: d.ask.into_iter().map(question).collect(),
            change,
            moved: d.moved,
        }))
    })
    .await
    .map_err(|e| AppError::Internal(format!("bulk change: {e}")))?
}

pub(super) async fn bulk_edit(State(state): State<SharedState>, user: Principal, PageView(ctx, vc): PageView, _: csrf::TokenOrBasic, Json(b): Json<EditIn>) -> AppResult<Json<Answer>> {
    run(state, user, b.kind, b.items, Work::Edit(b.patch), vc.tz, ctx.lang.clone()).await
}

#[derive(Deserialize)]
pub(super) struct DeleteIn {
    kind: Kind,
    items: Vec<Item>,
}

pub(super) async fn bulk_delete(State(state): State<SharedState>, user: Principal, PageView(ctx, vc): PageView, _: csrf::TokenOrBasic, Json(b): Json<DeleteIn>) -> AppResult<Json<Answer>> {
    run(state, user, b.kind, b.items, Work::Delete, vc.tz, ctx.lang.clone()).await
}
