//! Shared type aliases and identifiers used throughout turbine-core.

use std::sync::atomic::{AtomicU64, Ordering};

/// A channel name (e.g. `"chat:lobby"`).
pub type Channel = String;

/// A client identifier extracted from the JWT `sub` claim.
pub type ClientId = String;

/// Unique identifier for a WebSocket session, monotonically increasing.
#[derive(Clone, Debug, Copy, PartialEq, Eq, Hash)]
pub struct SessionId(pub u64);

/// Global atomic counter for generating unique session IDs.
static SESSION_SEQ: AtomicU64 = AtomicU64::new(1);

impl SessionId {
    /// Generate the next unique session ID (lock-free, thread-safe).
    pub fn next() -> Self {
        SessionId(SESSION_SEQ.fetch_add(1, Ordering::Relaxed))
    }
}