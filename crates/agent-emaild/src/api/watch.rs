use std::convert::Infallible;
use std::sync::Arc;

use axum::extract::State;
use axum::response::sse::{Event, Sse};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

use crate::store::Store;

/// SSE endpoint: streams new messages as they arrive in the store.
/// Designed for agent loops - each event is a JSON-serialized Message.
pub async fn handle_watch(
    State(store): State<Arc<Store>>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let rx = store.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|result| match result {
        Ok(msg) => {
            let json = serde_json::to_string(&msg).unwrap();
            Some(Ok(Event::default().event("message").data(json)))
        }
        Err(_) => None, // lagged, skip
    });

    Sse::new(stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(std::time::Duration::from_secs(30))
            .text("ping"),
    )
}
