//! Domain-level error type. Adapter crates implement `From<TheirError> for DomainError`
//! so port traits only ever return `DomainError`.

use thiserror::Error;

/// Top-level error type returned by every port trait.
#[derive(Debug, Error)]
pub enum DomainError {
    /// The League client is unreachable (lockfile missing, WS closed, etc.).
    #[error("LCU not reachable: {0}")]
    LcuUnavailable(String),

    /// A Riot REST call failed (network, auth, rate limit, 5xx, ...).
    #[error("Riot API error: {0}")]
    Riot(String),

    /// The draft model failed to load or run.
    #[error("draft model error: {0}")]
    Draft(String),

    /// The LLM sidecar failed (not running, crashed, timed out).
    #[error("LLM error: {0}")]
    Llm(String),

    /// Persistent storage (settings, cache) read/write failed.
    #[error("storage error: {0}")]
    Storage(String),

    /// Champion catalog (Data Dragon) lookup failed.
    #[error("champion catalog error: {0}")]
    Catalog(String),

    /// Generic domain-rule violation that doesn't fit a specific bucket.
    #[error("{0}")]
    Other(String),
}

impl DomainError {
    /// Short, user-visible message — what the UI shows.
    pub fn user_message(&self) -> String {
        match self {
            DomainError::LcuUnavailable(_) => "League client not detected.".into(),
            DomainError::Riot(_) => "Couldn't reach Riot's API.".into(),
            DomainError::Draft(_) => "Draft model isn't ready yet.".into(),
            DomainError::Llm(_) => "Coaching commentary unavailable.".into(),
            DomainError::Storage(_) => "Couldn't save or load your settings.".into(),
            DomainError::Catalog(_) => "Champion data missing — try restarting.".into(),
            DomainError::Other(s) => s.clone(),
        }
    }
}
