//! Publish endpoint — `POST /api/publish`.
//!
//! Requires `x-api-key` header. Accepts a JSON body with `channel` and `data`
//! fields. Fans the message out to all local (and broker) subscribers.

use axum::{
    extract::State,
    http::StatusCode,
    routing::post,
    Json, Router,
};
use serde::Deserialize;

/// Request body for the publish endpoint.
#[derive(Debug, Deserialize)]
pub struct PublishReq {
    /// Target channel name.
    pub channel: String,
    /// Arbitrary JSON payload to deliver to subscribers.
    pub data: serde_json::Value,
}

/// Register the `/api/publish` route.
pub fn routes() -> Router<crate::app::AppState> {
    Router::new().route("/api/publish", post(publish))
}

/// Handle a publish request: validate the API key, then fan out the message.
pub async fn publish(
    State(st): State<crate::app::AppState>,
    headers: axum::http::HeaderMap,
    Json(req): Json<PublishReq>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let key = headers
        .get("x-api-key")
        .and_then(|x| x.to_str().ok())
        .unwrap_or("");

    if key != st.publish_key.as_str() {
        return Err((StatusCode::UNAUTHORIZED, "bad api key".to_string()));
    }

    let delivered = st.engine.publish_json(&req.channel, req.data).await;
    Ok(Json(serde_json::json!({ "ok": true, "delivered": delivered })))
}
