//! `DraftModel` port — fast CPU-bound scoring of champ-select states.

use crate::domain::{ChampSelectState, DomainError, DraftScores};

/// Synchronous draft model.
///
/// Inference is fast (<5 ms on the v0 logistic model) so the trait stays sync.
/// The Coach calls this inside `tokio::task::spawn_blocking` to keep the async
/// runtime free.
pub trait DraftModel: Send + Sync {
    /// Score every champion against the supplied champ-select state.
    fn predict(&self, state: &ChampSelectState) -> Result<DraftScores, DomainError>;
}
