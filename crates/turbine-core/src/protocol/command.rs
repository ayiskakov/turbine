//! Client → Server command parsing.
//!
//! Clients send JSON objects like:
//! ```json
//! { "id": 1, "method": "subscribe", "params": { "channel": "chat:lobby" } }
//! ```

use serde::Deserialize;

/// A parsed client command ready for the engine to process.
#[derive()]
pub enum Command {
    /// Authenticate with an optional JWT token.
    Connect { id: u64, token: Option<String> },
    /// Subscribe to a named channel.
    Subscribe { id: u64, channel: String },
    /// Unsubscribe from a named channel.
    Unsubscribe { id: u64, channel: String },
    /// Keep-alive ping; server replies with pong.
    Ping { id: u64 },
}

/// Internal deserialization target for raw JSON commands.
#[derive(Debug, Deserialize)]
struct RawCmd {
    id: u64,
    method: String,
    #[serde(default)]
    params: serde_json::Value,
}

/// Parse a raw JSON string into a [`Command`].
/// Returns a static error message on failure.
pub fn parse_command(input: &str) -> Result<Command, &'static str> {
    let raw: RawCmd = serde_json::from_str(input).map_err(|_| "invalid command")?;

    match raw.method.as_str() {
        "connect" => {
            let token = raw
                .params
                .get("token")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            Ok(Command::Connect { id: raw.id, token })
        }
        "subscribe" => {
            let ch = raw
                .params
                .get("channel")
                .and_then(|v| v.as_str())
                .ok_or("missing_channel")?
                .to_string();

            Ok(Command::Subscribe { id: raw.id, channel: ch })
        }
        "unsubscribe" => {
            let ch = raw
                .params
                .get("channel")
                .and_then(|v| v.as_str())
                .ok_or("missing_channel")?
                .to_string();

            Ok(Command::Unsubscribe { id: raw.id, channel: ch })
        }
        "ping" => Ok(Command::Ping { id: raw.id }),
        _ => Err("invalid command"),
    }
}