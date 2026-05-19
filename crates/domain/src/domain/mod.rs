//! Domain types — the language of the application. No I/O, no async, no
//! adapter concerns. Adapter crates translate their native types into these.

pub mod error;
pub mod ids;
pub mod lol;

pub use error::DomainError;
pub use ids::{ChampId, MatchId, Patch, Puuid, SummonerId};
pub use lol::{
    Account, ChampSelectAction, ChampSelectActionKind, ChampSelectPlayer, ChampSelectState,
    Champion, Commentary, CommentaryRequest, DdragonVersion, DraftScores, LcuEvent, LeagueEntry,
    MatchParticipant, MatchRecord, MatchTeam, Mastery, Role, Settings, Side, Summoner,
};
