use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

use agent_email_types::api::{ErrorResponse, ReplyRequest, SendRequest, SendResponse};
use agent_email_types::message::{Message, MessageStatus};

use crate::store::Store;

pub async fn handle_send(
    State(store): State<Arc<Store>>,
    Json(req): Json<SendRequest>,
) -> Result<Json<SendResponse>, (StatusCode, Json<ErrorResponse>)> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    // TODO: Actually send via SMTP or IRC
    // For now, we record the outbound message in the store for tracking
    tracing::info!(
        channel = ?req.channel,
        to = %req.to,
        "Sending message (stub)"
    );

    let msg = Message {
        id: id.clone(),
        source: req.channel,
        status: MessageStatus::Read, // outbound messages are "read"
        from: "self".to_string(),
        to: req.to,
        subject: req.subject,
        body: req.body,
        timestamp: now,
        channel: None,
        thread_id: None,
    };

    store.insert(msg);

    Ok(Json(SendResponse {
        id,
        status: "queued".to_string(),
    }))
}

pub async fn handle_reply(
    State(store): State<Arc<Store>>,
    Json(req): Json<ReplyRequest>,
) -> Result<Json<SendResponse>, (StatusCode, Json<ErrorResponse>)> {
    let original = store.get(&req.message_id).ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: format!("Message {} not found", req.message_id),
            }),
        )
    })?;

    let send_req = SendRequest {
        channel: original.source,
        to: original.from.clone(),
        subject: original
            .subject
            .as_ref()
            .map(|s| format!("Re: {}", s)),
        body: req.body,
    };

    handle_send(State(store), Json(send_req)).await
}
