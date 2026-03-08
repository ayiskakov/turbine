//! JWT authentication claims for Turbine client connections.

use serde::{Deserialize, Serialize};

/// JWT claims embedded in the client authentication token (HS256).
///
/// Clients must present a signed JWT containing these claims when sending
/// a `connect` command over the WebSocket.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// Client identifier (JWT standard `sub` field).
    pub sub: String,
    /// Token expiration as a Unix timestamp in seconds.
    pub exp: usize,

    /// Channel allowlist. When non-empty, the client may only subscribe
    /// to channels listed here. An empty list disables channel restrictions.
    #[serde(default)]
    pub channels: Vec<String>,
}