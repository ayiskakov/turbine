//! NATS-backed message broker for cross-node pub/sub.
//!
//! Maps Turbine channels to NATS subjects using a configurable prefix
//! (e.g. channel `chat:lobby` → NATS subject `turbine.chat.lobby`).

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::Value;
use turbine_core::BrokerPublisher;
use futures_util::{StreamExt};
use async_nats::{Subscriber};

/// NATS broker adapter. Publishes messages to NATS and subscribes to
/// incoming messages from other Turbine nodes.
#[derive(Clone)]
pub struct NatsBroker {
    client: async_nats::Client,
    /// Subject prefix (e.g. `"turbine"`). Channels are appended after a dot.
    prefix: Arc<String>,
}

impl NatsBroker {
    /// Connect to a NATS server at the given URL with the given subject prefix.
    pub async fn connect(url: &str, prefix: &str) -> Result<Self, String> {
        let client = async_nats::connect(url).await.map_err(|e| e.to_string())?;

        Ok(Self {
            client,
            prefix: Arc::new(prefix.to_string()),
        })
    }

    /// Convert a Turbine channel name to a NATS subject.
    /// MVP encoding: colons become dots (e.g. `chat:lobby` → `turbine.chat.lobby`).
    fn subject(&self, channel: &str) -> String {
        let tail = channel.replace(':', ".");
        format!("{}.{}", self.prefix, tail)
    }

    /// Reverse-map a NATS subject back to a Turbine channel name.
    fn channel_from_subject(&self, subject: &str) -> Option<String> {
        let p = self.prefix.as_str();
        let with_dot = format!("{}.", p);
        let tail = subject.strip_prefix(&with_dot)?;
        Some(tail.replace('.', ":"))
    }

    /// Long-running loop that receives messages from NATS and fans them out
    /// locally via `engine.publish_local_json` (avoids re-publishing to NATS).
    pub async fn subscribe_loop(&self, engine: Arc<turbine_core::Engine>) -> Result<(), String> {
        let sub = self
            .client
            .subscribe(format!("{}.>", self.prefix))
            .await
            .map_err(|e| e.to_string())?;

        let mut sub = sub;

        while let Some(msg) = sub.next().await {
            let subject = msg.subject.as_str();

            let Some(channel) = self.channel_from_subject(subject) else {
                continue;
            };

            let data: Value = match serde_json::from_slice(&msg.payload) {
                Ok(v) => v,
                Err(_) => continue,
            };

            // local only to avoid loops
            engine.publish_local_json(&channel, data);
        }

        Ok(())
    }
}

#[async_trait]
impl BrokerPublisher for NatsBroker {
    async fn publish(&self, channel: &str, data: &Value) -> Result<(), String> {
        let subject = self.subject(channel);

        let payload = serde_json::to_vec(data).map_err(|e| e.to_string())?;

        self.client
            .publish(subject, payload.into())
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }
}
