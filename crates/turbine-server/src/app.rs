//! Application state and router construction.

use std::sync::Arc;
use axum::Router;
use turbine_core::{Engine, EngineConfig};
use crate::{http, nats, ws};

/// Shared application state passed to all Axum handlers via `State`.
#[derive(Clone)]
pub struct AppState {
    /// The Turbine engine (session/subscription/publish logic).
    pub engine: Arc<Engine>,
    /// API key required for the `POST /api/publish` endpoint.
    pub publish_key: Arc<String>,
    /// HS256 secret used to verify client JWT tokens.
    pub jwt_hs256_secret: Arc<String>,
}

/// Build the Axum router with all HTTP and WebSocket routes.
pub fn build_app(state: AppState) -> Router {
    Router::new()
        .merge(http::routes())
        .merge(ws::routes())
        .with_state(state)
}
