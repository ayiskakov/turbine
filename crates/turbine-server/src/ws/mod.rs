//! WebSocket transport layer.

use axum::Router;
use axum::routing::get;

/// WebSocket upgrade handler and command processing loop.
pub mod handler;
/// Background writer task that drains the MPSC channel to WebSocket frames.
pub mod writer;

/// Register the `/ws` WebSocket upgrade route.
pub fn routes() -> Router<crate::app::AppState> {
    Router::new().route("/ws", get(handler::ws_upgrade))
}