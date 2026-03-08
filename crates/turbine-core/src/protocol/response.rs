//! Server → Client response serialization.
//!
//! Responses are JSON objects with an `id` matching the request and either
//! a `result` or `error` field.

use bytes::Bytes;
use serde_json::json;

/// Build a success response: `{ "id": <id>, "result": <result> }`.
pub fn ok(id: u64, result: serde_json::Value) -> Bytes {
    let v = json!({ "id": id, "result": result });

    Bytes::from(serde_json::to_vec(&v)
        .unwrap_or_else(
            |_| b"{\"id\":0,\"error\":{\"code\":500,\"message\":\"encode\"}}".to_vec())
        )
}


/// Build an error response: `{ "id": <id>, "error": { "code": <code>, "message": <msg> } }`.
pub fn err(id: u64, code: u16, message: &str) -> Bytes {
    let v = json!({ "id": id, "error": { "code": code, "message": message} });

    Bytes::from(serde_json::to_vec(&v)
        .unwrap_or_else(
            |_| b"{\"id\":0,\"error\":{\"code\":500,\"message\":\"encode\"}}".to_vec())
        )
}