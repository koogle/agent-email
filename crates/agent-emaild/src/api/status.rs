use std::sync::Arc;

use axum::extract::State;
use axum::Json;

use agent_email_types::api::StatusResponse;

use crate::store::Store;

pub async fn handle_status(State(store): State<Arc<Store>>) -> Json<StatusResponse> {
    // TODO: Check actual connection states once IMAP/IRC subsystems are wired up
    Json(StatusResponse {
        email_connected: false,
        irc_connections: vec![],
        inbox_unread: store.unread_count(),
    })
}
