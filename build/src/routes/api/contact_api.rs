//! /api/contacts: read (JSON, .vcf), create, update, delete.

use super::*;

pub(super) async fn get_contact(State(state): State<SharedState>, user: Principal, Path((p, a, id)): Path<(String, String, String)>) -> AppResult<Json<Contact>> {
    Ok(Json(contacts::get_contact(&state, &user, &p, &a, &id).await?))
}

pub(super) async fn contact_vcf(State(state): State<SharedState>, user: Principal, Path((p, a, id)): Path<(String, String, String)>) -> AppResult<axum::response::Response> {
    use axum::response::IntoResponse;
    let vcf = contacts::get_vcf(&state, &user, &p, &a, &id).await?;
    Ok(([(axum::http::header::CONTENT_TYPE, "text/vcard; charset=utf-8".to_string()), (axum::http::header::CONTENT_DISPOSITION, crate::routes::attachment(&format!("{id}.vcf")))], vcf).into_response())
}

pub(super) async fn create_contact(State(state): State<SharedState>, user: Principal, _: csrf::TokenOrBasic, Json(input): Json<ContactInput>) -> AppResult<Json<Created>> {
    let (p, a) = (input.principal.clone(), input.ab_id.clone());
    create_object(&state, &user, Store::Ab, &p, &a, contacts::create_contact(&state, &user, input)).await
}

#[derive(Deserialize)]
pub(super) struct ContactUpdate {
    #[serde(flatten)]
    pub(super) input: ContactInput,
    #[serde(default)]
    pub(super) etag: Option<String>,
}

pub(super) async fn update_contact(State(state): State<SharedState>, user: Principal, headers: HeaderMap, Path((p, a, id)): Path<(String, String, String)>, _: csrf::TokenOrBasic, Json(u): Json<ContactUpdate>) -> AppResult<Json<Created>> {
    let etag = precondition(u.etag.as_deref(), &headers)?;
    let mut g = history::begin(&state, Actor::ui(&user)).await;
    g.object(Store::Ab, &p, &a, &id);
    let (tp, ta, new_id) = contacts::save_contact(&state, &user, (&p, &a, &id), u.input, &etag).await?;
    g.object(Store::Ab, &tp, &ta, &new_id);
    g.commit().await;
    Ok(Json(Created { id: new_id }))
}

/// `?etag=` (or If-Match): the version the editor showed; another one stored → 409 (`version`).
pub(super) async fn delete_contact(State(state): State<SharedState>, user: Principal, headers: HeaderMap, Path((p, a, id)): Path<(String, String, String)>, Query(q): Query<VersionQ>, _: csrf::TokenOrBasic) -> AppResult<Json<Created>> {
    delete_object(&state, &user, Store::Ab, &p, &a, id, version(q.etag.as_deref(), &headers).as_deref()).await
}
