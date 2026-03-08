//! Error types for the Turbine core engine.

/// Convenience alias for `Result<T, TurbineError>`.
pub type TurbineResult<T> = Result<T, TurbineError>;

/// Errors that may occur during command processing in the engine.
#[derive(Debug)]
pub enum TurbineError {
    /// The client sent a malformed or unrecognized command.
    BadCommand(&'static str),
    /// The client tried to subscribe/unsubscribe before authenticating.
    NotConnected,
    /// JWT validation failed (expired, bad signature, etc.).
    AuthFailed,
    /// The client attempted to subscribe to a channel not in its allowlist.
    Forbidden,
    /// The client exceeded the maximum number of subscriptions per session.
    TooManySubscriptions,
    /// An unexpected internal error.
    Internal(&'static str),
}