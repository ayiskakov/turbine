//! Broker abstraction for inter-node message forwarding.

use async_trait::async_trait;
use serde_json::Value;

/// Trait for publishing messages to an external message broker (e.g. NATS).
///
/// Implementations forward published messages to other Turbine nodes so
/// that subscribers on remote instances also receive them.
#[async_trait]
pub trait BrokerPublisher: Send + Sync {
    /// Publish a JSON message to the given channel on the broker.
    async fn publish(&self, channel: &str, data: &Value) -> Result<(), String>;
}
