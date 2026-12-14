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
    if u.input.principal != p || u.input.ab_id != a {
        let source = crate::domain::collections::ensure_addressbook(&state, &user, &p, &a, crate::state::Need::Read).await?;
        crate::domain::collections::ensure_ab_writable(&source)?;
        let (tp, ta) = (u.input.principal.clone(), u.input.ab_id.clone());
        let (old, old_etag) = contacts::stored_card(&state, &source, &id).await?;
        if old_etag != etag {
            return Err(AppError::conflict("err-changed-contact"));
        }
        let uid = contacts::parse_vcf(&old)?.get_uid().unwrap_or(&id).to_string();
        // every refusal the target can be known for comes before anything is deleted: a refusal after the deletion
        // would delete and restore the source, and a sync round between the two would delete it remotely
        let target = crate::domain::collections::ensure_addressbook(&state, &user, &tp, &ta, crate::state::Need::Read).await?;
        crate::domain::collections::ensure_ab_writable(&target)?;
        // the same address book under another path (a share's copy and the owner's own): nothing moves, the card is saved
        // where it is, through the path the editor read it from (test `it::sharing::a_move_within_one_book_or_calendar_saves_in_place`)
        if (source.owner(), source.id()) == (target.owner(), target.id()) {
            let input = ContactInput { principal: p.clone(), ab_id: a.clone(), ..u.input };
            contacts::update_contact(&state, &user, &id, input, Some(&etag)).await?;
            g.commit().await;
            return Ok(Json(Created { id }));
        }
        let name = contacts::move_name(&state, &target, &uid).await?;
        // the source goes first, in the version the editor showed (checked in the deletion's transaction): changed
        // meanwhile, the move is refused with nothing written (as `events::move_to_calendar`; test
        // `it::api_more::a_contact_move_refused_after_its_source_changed_writes_nothing`)
        crate::domain::collections::delete_object(&state, &user, Store::Ab, &p, &a, &id, Some(&etag)).await?;
        // the card goes along whole: photo and every line the form does not model (`create_contact_from`)
        let new_id = match contacts::create_contact_from(&state, &user, u.input, Some(&name), Some(&old)).await {
            Ok(n) => n,
            // the copy refused (only a race is left after the checks above): the source back from the trash as it was
            Err(e) => return Err(events::restore_or_say(&state, &source, &id, (&target, e), true).await),
        };
        g.object(Store::Ab, &tp, &ta, &new_id);
        g.commit().await;
        return Ok(Json(Created { id: new_id }));
    }
    contacts::update_contact(&state, &user, &id, u.input, Some(&etag)).await?;
    g.commit().await;
    Ok(Json(Created { id }))
}

/// `?etag=` (or If-Match): the version the editor showed; another one stored → 409 (`version`).
pub(super) async fn delete_contact(State(state): State<SharedState>, user: Principal, headers: HeaderMap, Path((p, a, id)): Path<(String, String, String)>, Query(q): Query<VersionQ>, _: csrf::TokenOrBasic) -> AppResult<Json<Created>> {
    delete_object(&state, &user, Store::Ab, &p, &a, id, version(q.etag.as_deref(), &headers).as_deref()).await
}
