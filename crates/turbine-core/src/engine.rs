use std::sync::Arc;

use crate::protocol::{push, response};
use crate::realtime::session::SessionAuth;
use crate::realtime::{registry::Registry, session::SessionHandle};
use crate::{BrokerPublisher, SessionId, TurbineError, TurbineResult};
use bytes::Bytes;
use tokio::sync::mpsc;

/// Configuration for the Turbine engine.
#[derive(Clone)]
pub struct EngineConfig {
    /// Maximum number of channel subscriptions a single session may hold.
    pub max_subs_per_session: usize,
    /// When `true`, the engine checks each subscribe request against the
    /// per-session channel allowlist from the JWT claims.
    pub enforce_channel_allowlist: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            max_subs_per_session: 64,
            enforce_channel_allowlist: true,
        }
    }
}

/// Central entry point for all session, subscription, and publish logic.
///
/// Owns a [`Registry`] (session/channel state) and an optional broker
/// for cross-node message forwarding. All public methods are safe to call
/// concurrently from multiple tasks.
pub struct Engine {
    cfg: EngineConfig,
    reg: Registry,
    broker: Option<Arc<dyn BrokerPublisher>>,
}

impl Engine {
    /// Create a new engine with the given configuration and no broker.
    pub fn new(cfg: EngineConfig) -> Self {
        Self {
            cfg,
            reg: Registry::new(),
            broker: None,
        }
    }

    /// Attach a broker for cross-node publish (builder pattern).
    pub fn with_broker(mut self, broker: Arc<dyn BrokerPublisher>) -> Self {
        self.broker = Some(broker);
        self
    }

    /// Register a new session with the given outbound message sender.
    /// Returns a unique [`SessionId`] for the session.
    pub fn create_session(&self, tx: mpsc::Sender<Bytes>) -> SessionId {
        let sid = SessionId::next();
        self.reg.add_session(SessionHandle {
            id: sid,
            tx,
            auth: None,
        });
        sid
    }

    /// Remove a session and all its channel subscriptions from the registry.
    pub fn drop_session(&self, session_id: SessionId) {
        self.reg.remove_session(session_id);
    }

    /// Authenticate a session using pre-validated JWT claims.
    /// Stores the client identity and channel allowlist on the session handle.
    pub fn connect_with_claims(
        &self,
        sid: SessionId,
        id: u64,
        client_id: String,
        channels: Vec<String>,
    ) -> Bytes {
        let ok = self.reg.set_auth(
            sid,
            SessionAuth {
                client_id,
                channels,
            },
        );
        if !ok {
            return response::err(id, 500, "session not found");
        }

        response::ok(id, serde_json::json!({ "connected": true}))
    }

    /// Handle a connect command without JWT (unauthenticated connect).
    pub fn handle_connect(&self, id: u64) -> Bytes {
        response::ok(id, serde_json::json!({"connected": true}))
    }

    /// Subscribe a session to a channel. Enforces max subscriptions and
    /// the per-session channel allowlist (if enabled).
    pub fn handle_subscribe(
        &self,
        sid: SessionId,
        id: u64,
        channel: String,
        current_sub_count: usize,
    ) -> TurbineResult<Bytes> {
        if current_sub_count >= self.cfg.max_subs_per_session {
            return Err(TurbineError::TooManySubscriptions);
        }

        let auth = self.reg.get_auth(sid).ok_or(TurbineError::NotConnected)?;

        if self.cfg.enforce_channel_allowlist && !auth.channels.is_empty() {
            let allowed = auth.channels.iter().any(|c| c == &channel);
            if !allowed {
                return Err(TurbineError::Forbidden);
            }
        }

        self.reg.subscribe(sid, &channel);
        Ok(response::ok(
            id,
            serde_json::json!({"subscribed": true, "channel": channel }),
        ))
    }

    /// Unsubscribe a session from a channel.
    pub fn handle_unsubscribe(&self, sid: SessionId, id: u64, channel: String) -> Bytes {
        self.reg.unsubscribe(sid, &channel);
        response::ok(
            id,
            serde_json::json!({ "unsubscribed": true, "channel": channel }),
        )
    }

    /// Respond to a client ping with a pong.
    pub fn handle_ping(&self, id: u64) -> Bytes {
        response::ok(id, serde_json::json!({"pong": true}))
    }

    /// Local fanout only, use this for messages coming from NATS
    pub fn publish_local_json(&self, channel: &str, data: serde_json::Value) -> usize {
        let msg = push::publication(channel, data);
        let subs = self.reg.subscribers(channel);

        let mut sent = 0usize;

        for s in subs {
            if s.tx.try_send(msg.clone()).is_ok() {
                sent += 1;
            }
        }

        sent
    }

    /// Publish from this node: local fanout + broker publish (if configured)
    pub async fn publish_json(&self, channel: &str, data: serde_json::Value) -> usize {
        let local = self.publish_local_json(channel, data.clone());

        if let Some(b) = &self.broker {
            let _ = b.publish(channel, &data).await;
        }

        local
    }
}
