//! WebSocket connection handler.
//!
//! Upgrades HTTP to WebSocket, spawns a writer task, and processes
//! incoming JSON commands (connect, subscribe, unsubscribe, ping) in a loop.

use crate::ws::writer;
use axum::extract::ws::{Message, WebSocket};
use axum::extract::{State, WebSocketUpgrade};
use axum::response::IntoResponse;
use futures_util::StreamExt;
use jsonwebtoken::{DecodingKey, Validation};
use tokio::sync::mpsc;

use turbine_core::auth::Claims;
use turbine_core::protocol::command::{Command, parse_command};
use turbine_core::protocol::response;

/// Axum handler that upgrades the HTTP request to a WebSocket connection.
pub async fn ws_upgrade(
    ws: WebSocketUpgrade,
    State(st): State<crate::app::AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, st))
}

/// Main per-connection loop. Splits the socket, registers a session in the
/// engine, and processes commands until the client disconnects.
async fn handle_socket(socket: WebSocket, st: crate::app::AppState) {
    // Split the WebSocket into independent read and write halves.
    let (ws_sender, mut ws_receiver) = socket.split();

    // Create a bounded channel for outbound messages (256-message buffer).
    let (tx, rx) = mpsc::channel::<bytes::Bytes>(256);
    let tx_out = tx.clone(); // keep a copy for sending direct command replies
    let sid = st.engine.create_session(tx);

    let writer_handle = tokio::spawn(writer::writer_task(ws_sender, rx));

    let mut sub_count: usize = 0;

    while let Some(Ok(msg)) = ws_receiver.next().await {
        let text: String = match msg {
            Message::Text(t) => t.to_string(),
            Message::Binary(b) => match String::from_utf8(b.to_vec()) {
                Ok(s) => s,
                Err(_) => {
                    let _ = tx_out.send(response::err(0, 400, "bad utf8")).await;
                    continue;
                }
            },
            Message::Close(_) => break,
            _ => continue,
        };

        let cmd = match parse_command(&text) {
            Ok(c) => c,
            Err(e) => {
                let _ = tx_out.send(response::err(0, 400, e)).await;
                continue;
            }
        };

        match cmd {
            Command::Connect { id, token } => {
                let Some(token) = token else {
                    let _ = tx_out.send(response::err(0, 401, "missing token")).await;
                    continue;
                };

                let key = DecodingKey::from_secret(st.jwt_hs256_secret.as_bytes());
                let mut validation = Validation::default();
                validation.validate_exp = true;

                match jsonwebtoken::decode::<Claims>(&token, &key, &validation) {
                    Ok(data) => {
                        let claims = data.claims;
                        let bytes =
                            st.engine
                                .connect_with_claims(sid, id, claims.sub, claims.channels);
                        let _ = tx_out.send(bytes).await;
                    }
                    Err(_) => {
                        let _ = tx_out.send(response::err(id, 401, "invalid token")).await;
                    }
                }
            }
            Command::Subscribe { id, channel } => {
                match st.engine.handle_subscribe(sid, id, channel, sub_count) {
                    Ok(bytes) => {
                        sub_count += 1;
                        let _ = tx_out.send(bytes).await;
                    }
                    Err(turbine_core::TurbineError::NotConnected) => {
                        let _ = tx_out.send(response::err(id, 401, "not connected")).await;
                    }
                    Err(turbine_core::TurbineError::Forbidden) => {
                        let _ = tx_out.send(response::err(id, 403, "forbidden")).await;
                    }
                    Err(turbine_core::TurbineError::TooManySubscriptions) => {
                        let _ = tx_out
                            .send(response::err(id, 429, "too many subscriptions"))
                            .await;
                    }
                    Err(_) => {
                        let _ = tx_out.send(response::err(id, 500, "internal")).await;
                    }
                }
            }
            Command::Unsubscribe { id, channel } => {
                let bytes = st.engine.handle_unsubscribe(sid, id, channel);
                if sub_count > 0 {
                    sub_count -= 1;
                }
                let _ = tx_out.send(bytes).await;
            }
            Command::Ping { id } => {
                let bytes = st.engine.handle_ping(id);
                let _ = tx_out.send(bytes).await;
            }
        }
    }

    st.engine.drop_session(sid);
    writer_handle.abort();
}

