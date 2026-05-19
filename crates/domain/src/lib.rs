//! Macro domain crate — pure types, port traits, and the Coach orchestrator.
//!
//! ## Hexagonal invariant
//!
//! This crate has **zero adapter dependencies**: no `reqwest`, `irelia`, `riven`,
//! `ort`, `rusqlite`, or `eframe`. If you find yourself wanting to add one of
//! those here, the right move is to add it to an adapter crate and expose the
//! capability behind a port trait in [`ports`].
//!
//! See `docs/architecture/overview.md` and `docs/crates/domain.md` for the why.

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]
#![warn(missing_docs)]

pub mod coach;
pub mod domain;
pub mod events;
pub mod ports;

pub use crate::domain::error::DomainError;

/// Convenience re-export. Adapter crates should `use macro_domain::prelude::*;`
/// rather than reaching into submodules.
pub mod prelude {
    pub use crate::coach::Coach;
    pub use crate::domain::{
        Account, ChampId, ChampSelectState, Champion, Commentary, CommentaryRequest,
        DdragonVersion, DomainError, DraftScores, LcuEvent, MatchId, MatchRecord, Patch, Puuid,
        Settings, Summoner, SummonerId,
    };
    pub use crate::events::AppEvent;
    pub use crate::ports::{
        ChampionCatalog, DraftModel, LcuEventStream, LlmCompletion, RiotApi, SettingsStore,
    };
}
