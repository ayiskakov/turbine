//! HTTP API routes (health check and publish endpoint).

use axum::Router;

/// Health check endpoint (`GET /healthz`).
pub mod health;
/// Publish endpoint (`POST /api/publish`).
pub mod publish;

/// Merge all HTTP routes into a single router.
pub fn routes() -> Router<crate::app::AppState> {
    Router::new()
        .merge(health::routes())
        .merge(publish::routes())
}