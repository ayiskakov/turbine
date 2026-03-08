//! Lock-free channel and session registry.
//!
//! Uses [`DashMap`] for concurrent read/write access without global locks.

use dashmap::{DashMap, DashSet};
use crate::{Channel, SessionId};
use crate::realtime::session::{SessionAuth, SessionHandle};

/// Stores all active sessions and their channel subscriptions.
///
/// Two maps:
/// - `channels`: channel name → set of subscribed session IDs
/// - `sessions`: session ID → [`SessionHandle`] (sender + auth state)
pub struct Registry {
    channels: DashMap<Channel, DashSet<SessionId>>,
    sessions: DashMap<SessionId, SessionHandle>,
}

impl Registry {
    pub fn new() -> Self {
        Self {
            channels: DashMap::new(),
            sessions: DashMap::new(),
        }
    }

    /// Register a new session handle.
    pub fn add_session(&self, s: SessionHandle) {
        self.sessions.insert(s.id, s);
    }

    /// Attach authentication data to an existing session. Returns `false` if the session doesn't exist.
    pub fn set_auth(&self, sid: SessionId, auth: SessionAuth) -> bool {
        if let Some(mut s) = self.sessions.get_mut(&sid) {
            s.auth = Some(auth);
            return true;
        }

        false
    }

    /// Retrieve a clone of the session's auth state, if present.
    pub fn get_auth(&self, sid: SessionId) -> Option<SessionAuth> {
        self.sessions.get(&sid).and_then(|s| s.auth.clone())
    }

    /// Remove a session and unsubscribe it from all channels.
    pub fn remove_session(&self, sid: SessionId) {
        self.sessions.remove(&sid);
        for entry in self.channels.iter_mut() {
            entry.value().remove(&sid);
        }
    }

    /// Add a session to a channel's subscriber set (creates the set if needed).
    pub fn subscribe(&self, sid: SessionId, channel: &str) {
        let set = self.channels
            .entry(channel.to_string())
            .or_insert_with(DashSet::new);

        set.insert(sid);
    }

    /// Remove a session from a channel's subscriber set.
    pub fn unsubscribe(&self, sid: SessionId, channel: &str) {
       if  let Some(set) = self.channels.get(channel) {
           set.remove(&sid);
       }
    }

    /// Return all session handles currently subscribed to a channel.
    pub fn subscribers(&self, channel: &str) -> Vec<SessionHandle> {
        let Some(set) = self.channels.get(channel) else { return vec![]; };
        set.iter()
            .filter_map(|sid| self.sessions.get(sid.key()).map(|s| s.clone()))
            .collect()
    }
}