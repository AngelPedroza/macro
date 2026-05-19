//! UI-bound events produced by the Coach. The UI never inspects port traits
//! or adapter types — it only receives `AppEvent` over an `mpsc::Sender`.

use serde::{Deserialize, Serialize};

use crate::domain::{ChampId, ChampSelectState, Commentary, DraftScores, DomainError};

/// Events emitted by [`crate::coach::Coach`] toward the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AppEvent {
    /// The Coach is starting up.
    Starting,
    /// The LCU connection state changed.
    Connecting,
    /// The LCU connection succeeded; we know who the player is.
    Identified {
        /// Display name (best effort — Riot ID gameName + tagLine).
        riot_id: String,
    },
    /// The League client closed or the connection dropped.
    Disconnected,
    /// Champ-select state changed (used for the "current draft" UI panel).
    SelectionChanged(ChampSelectState),
    /// Draft model produced fresh recommendations.
    RecommendationReady {
        /// Top-N champion suggestions with scores.
        top: Vec<(ChampId, f32)>,
        /// Full scores (UI may want to render a bar chart for the player's pool).
        scores: DraftScores,
    },
    /// LLM commentary has finished generating.
    CommentaryReady(Commentary),
    /// Recoverable error surfaced to the UI.
    Error {
        /// User-visible message.
        user_message: String,
        /// Debug detail for the logs / "copy details" button.
        debug_detail: String,
    },
}

impl AppEvent {
    /// Build an `Error` variant from a domain error.
    pub fn from_error(err: &DomainError) -> Self {
        Self::Error {
            user_message: err.user_message(),
            debug_detail: err.to_string(),
        }
    }
}

/// Commands sent from the UI back toward the Coach.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UiCommand {
    /// User toggled LLM commentary on/off.
    SetLlmEnabled(bool),
    /// User asked to force-reconnect to LCU.
    ReconnectLcu,
    /// User wants to shut the app down cleanly.
    Shutdown,
}
