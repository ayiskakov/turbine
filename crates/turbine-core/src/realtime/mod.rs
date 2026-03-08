//! Real-time subsystem: session management, channel registry, and fanout.

/// Lock-free channel/session registry backed by `DashMap`.
pub mod registry;
/// Session handle and authentication state.
pub mod session;
/// Message fanout logic (placeholder).
mod fanout;
