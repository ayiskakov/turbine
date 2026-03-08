//! Server → Client push messages (unsolicited, no request ID).

use bytes::Bytes;
use serde_json::json;

/// Build a publication push message:
/// `{ "method": "publication", "params": { "channel": "...", "data": ... } }`.
///
/// The result is pre-serialized to [`Bytes`] for zero-copy fanout to subscribers.
pub fn publication(channel: &str, data: serde_json::Value) -> Bytes {
    let v = json!({
        "method": "publication",
        "params": {
            "channel": channel,
            "data": data,
        }
    });

    Bytes::from(serde_json::to_vec(&v)
        .unwrap_or_else(|_|
            b"{\"method\":\"publication\",\"params\":{\"channel\":\"\",\"data\":null}}".to_vec()
        ))
}