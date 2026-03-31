use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;

use agent_email_types::api::{
    ErrorResponse, InboxQuery, InboxResponse, MessageResponse, OkResponse,
};
use agent_email_types::message::MessageSummary;

use crate::store::Store;

pub async fn handle_list(
    State(store): State<Arc<Store>>,
    Query(query): Query<InboxQuery>,
) -> Json<InboxResponse> {
    let messages = store.list(query.source, query.all);
    let summaries: Vec<MessageSummary> = messages.iter().map(MessageSummary::from).collect();
    Json(InboxResponse {
        messages: summaries,
    })
}

pub async fn handle_get(
    State(store): State<Arc<Store>>,
    Path(id): Path<String>,
) -> Result<Json<MessageResponse>, (StatusCode, Json<ErrorResponse>)> {
    let msg = store.get(&id).ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: format!("Message {} not found", id),
            }),
        )
    })?;

    // Auto-mark as read when fetched
    store.mark_read(&id);

    Ok(Json(MessageResponse { message: msg }))
}

pub async fn handle_mark_read(
    State(store): State<Arc<Store>>,
    Path(id): Path<String>,
) -> Result<Json<OkResponse>, (StatusCode, Json<ErrorResponse>)> {
    if store.mark_read(&id) {
        Ok(Json(OkResponse { ok: true }))
    } else {
        Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: format!("Message {} not found", id),
            }),
        ))
    }
}

pub async fn handle_archive(
    State(store): State<Arc<Store>>,
    Path(id): Path<String>,
) -> Result<Json<OkResponse>, (StatusCode, Json<ErrorResponse>)> {
    if store.archive(&id) {
        Ok(Json(OkResponse { ok: true }))
    } else {
        Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: format!("Message {} not found", id),
            }),
        ))
    }
}
