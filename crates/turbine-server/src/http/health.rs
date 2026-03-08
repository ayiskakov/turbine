//! Health check endpoint — `GET /healthz` returns `"ok"`.

use axum::Router;
use axum::routing::get;

/// Register the `/healthz` route.
pub fn routes() -> Router<crate::app::AppState> {
    Router::new().route("/healthz", get(|| async { "ok" }))
}