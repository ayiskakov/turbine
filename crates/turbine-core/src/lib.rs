//! # turbine-core
//!
//! Core library for the Turbine real-time pub/sub messaging system.
//!
//! This crate contains all business logic with no I/O: authentication,
//! session management, channel subscriptions, message fanout, and the
//! JSON wire protocol. It is designed to be wrapped by a thin server
//! adapter (see `turbine-server`).

/// JWT authentication types (claims parsing and validation).
pub mod auth;

/// Broker trait for inter-node message forwarding (e.g. via NATS).
mod broker;

/// Central engine that orchestrates sessions, subscriptions, and publishing.
mod engine;

/// Error types used throughout the crate.
mod error;

/// Wire protocol: client commands, server responses, and push messages.
pub mod protocol;

/// Real-time subsystem: session handles, channel registry, and fanout.
mod realtime;

/// Shared type aliases and identifiers.
mod types;

/// Utility helpers (ID generation, time).
mod util;

pub use broker::BrokerPublisher;
pub use engine::{Engine, EngineConfig};
pub use error::{TurbineError, TurbineResult};
pub use types::{Channel, ClientId, SessionId};
