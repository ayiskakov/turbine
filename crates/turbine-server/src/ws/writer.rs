use axum::extract::ws::{Message, Utf8Bytes};
use bytes::Bytes;
use futures_util::SinkExt;
use tokio::sync::mpsc;

/// Writer task owns the websocket sender half.
/// It receives already-serialized JSON bytes and sends them as WS text frames.
pub async fn writer_task<S>(mut sender: S, mut rx: mpsc::Receiver<Bytes>)
where
    S: SinkExt<Message> + Unpin,
{
    while let Some(msg) = rx.recv().await {
        // Our core produces JSON bytes, so this should be valid UTF-8.
        let text: Utf8Bytes = String::from_utf8_lossy(&msg).to_string().into();

        if sender.send(Message::Text(text)).await.is_err() {
            break;
        }
    }
}