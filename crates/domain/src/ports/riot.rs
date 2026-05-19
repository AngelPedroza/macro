//! `RiotApi` port — request/response access to the public Riot REST APIs.

use async_trait::async_trait;

use crate::domain::{
    Account, DomainError, LeagueEntry, MatchId, MatchRecord, Mastery, Puuid, Summoner, SummonerId,
};

/// Read-only access to Riot's public REST APIs.
///
/// `riot` crate ships the canonical `RivenRiotApi` impl. Tests may use a fake.
/// All methods must respect Riot rate limits internally — the Coach assumes
/// it can call them freely without worrying about 429s.
#[async_trait]
pub trait RiotApi: Send + Sync {
    /// Resolve a Riot ID (gameName#tagLine) to an account record.
    async fn account_by_riot_id(
        &self,
        game_name: &str,
        tag_line: &str,
    ) -> Result<Account, DomainError>;

    /// Lookup a summoner record (per-platform) by PUUID.
    async fn summoner_by_puuid(&self, puuid: &Puuid) -> Result<Summoner, DomainError>;

    /// Ranked league entries for a summoner across all queues.
    async fn league_entries_by_summoner(
        &self,
        id: &SummonerId,
    ) -> Result<Vec<LeagueEntry>, DomainError>;

    /// Champion masteries for a player.
    async fn champion_mastery_by_puuid(&self, puuid: &Puuid) -> Result<Vec<Mastery>, DomainError>;

    /// Match ids by PUUID. `count` is bounded `[1, 100]`.
    async fn match_ids_by_puuid(
        &self,
        puuid: &Puuid,
        count: u8,
    ) -> Result<Vec<MatchId>, DomainError>;

    /// Full match record by id.
    async fn match_by_id(&self, id: &MatchId) -> Result<MatchRecord, DomainError>;
}
