//! Session handle and authentication state for connected WebSocket clients.

use bytes::Bytes;
use tokio::sync::mpsc;
use crate::{ClientId, SessionId};

/// A handle to a connected WebSocket session.
///
/// Contains the MPSC sender used to push messages to the client
/// and optional authentication state (populated after a successful `connect`).
#[derive(Clone)]
pub struct SessionHandle {
    /// Unique session identifier.
    pub id: SessionId,
    /// Sender half of the outbound message channel (256-message buffer).
    pub tx: mpsc::Sender<Bytes>,
    /// Authentication state; `None` until the client sends a valid `connect` command.
    pub auth: Option<SessionAuth>,
}

/// Per-session authentication data extracted from the JWT.
#[derive(Clone, Debug)]
pub struct SessionAuth {
    /// Client identifier from the JWT `sub` claim.
    pub client_id: String,
    /// Channel allowlist from the JWT. Empty means unrestricted.
    pub channels: Vec<String>,
}