//! Riot REST adapter (riven-backed). Stub in M0; first real use in v2.
//!
//! Why the stub now? See `docs/crates/riot.md` — locking the architecture
//! seam early means v2 personalization is wiring work, not refactor work.

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]
#![warn(missing_docs)]

use async_trait::async_trait;
use macro_domain::prelude::*;
use macro_domain::domain::{LeagueEntry, MatchRecord, Mastery};
use thiserror::Error;

/// Adapter-native error type for Riot REST calls.
#[derive(Debug, Error)]
pub enum RiotError {
    /// Adapter not yet implemented for this call.
    #[error("riot adapter not implemented yet (M0 stub)")]
    NotImplemented,
    /// Underlying HTTP / rate-limit / decode failure (placeholder).
    #[error("riven error: {0}")]
    Riven(String),
}

impl From<RiotError> for DomainError {
    fn from(e: RiotError) -> Self {
        DomainError::Riot(e.to_string())
    }
}

/// Riven-backed Riot REST client. M0 returns `NotImplemented` everywhere.
pub struct RivenRiotApi;

impl RivenRiotApi {
    /// Construct a stub. Real constructor will accept the API key + region routing.
    pub fn new() -> Self {
        Self
    }
}

impl Default for RivenRiotApi {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl RiotApi for RivenRiotApi {
    async fn account_by_riot_id(
        &self,
        _game_name: &str,
        _tag_line: &str,
    ) -> Result<Account, DomainError> {
        Err(RiotError::NotImplemented.into())
    }

    async fn summoner_by_puuid(&self, _puuid: &Puuid) -> Result<Summoner, DomainError> {
        Err(RiotError::NotImplemented.into())
    }

    async fn league_entries_by_summoner(
        &self,
        _id: &SummonerId,
    ) -> Result<Vec<LeagueEntry>, DomainError> {
        Err(RiotError::NotImplemented.into())
    }

    async fn champion_mastery_by_puuid(
        &self,
        _puuid: &Puuid,
    ) -> Result<Vec<Mastery>, DomainError> {
        Err(RiotError::NotImplemented.into())
    }

    async fn match_ids_by_puuid(
        &self,
        _puuid: &Puuid,
        _count: u8,
    ) -> Result<Vec<MatchId>, DomainError> {
        Err(RiotError::NotImplemented.into())
    }

    async fn match_by_id(&self, _id: &MatchId) -> Result<MatchRecord, DomainError> {
        Err(RiotError::NotImplemented.into())
    }
}
