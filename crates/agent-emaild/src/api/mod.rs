mod inbox;
mod send;
mod status;
mod watch;

use std::sync::Arc;

use axum::routing::{get, post};
use axum::Router;

use crate::store::Store;

pub fn router(store: Arc<Store>) -> Router {
    Router::new()
        .route("/v1/send", post(send::handle_send))
        .route("/v1/inbox", get(inbox::handle_list))
        .route("/v1/inbox/{id}", get(inbox::handle_get))
        .route("/v1/inbox/{id}/read", post(inbox::handle_mark_read))
        .route("/v1/inbox/{id}/archive", post(inbox::handle_archive))
        .route("/v1/reply", post(send::handle_reply))
        .route("/v1/status", get(status::handle_status))
        .route("/v1/watch", get(watch::handle_watch))
        .with_state(store)
}
