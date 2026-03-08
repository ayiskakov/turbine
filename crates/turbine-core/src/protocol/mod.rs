//! Wire protocol for client-server communication over WebSocket.
//!
//! - [`command`] — Parsing incoming JSON commands from clients.
//! - [`response`] — Building JSON response frames (ok / error).
//! - [`push`] — Building server-initiated push messages (publications).

/// Client → Server command parsing.
pub mod command;
/// Server → Client response serialization.
pub mod response;
/// Server → Client push message serialization (publications).
pub mod push;