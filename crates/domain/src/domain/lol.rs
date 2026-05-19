//! LoL-flavored domain entities. Adapter crates translate their wire types
//! into these. Keep this module free of adapter-specific knowledge.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::domain::ids::{ChampId, MatchId, Patch, Puuid, SummonerId};

/// Which side of Summoner's Rift a team plays on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    /// Bottom-left base on Summoner's Rift.
    Blue,
    /// Top-right base on Summoner's Rift.
    Red,
}

/// The five canonical roles on Summoner's Rift.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    /// Solo lane, typically a tank or bruiser.
    Top,
    /// Roaming role focused on jungle camps and objectives.
    Jungle,
    /// Mid-lane carry.
    Mid,
    /// Marksman / AD carry, bottom lane.
    Adc,
    /// Vision + protection, bottom lane.
    Support,
}

/// Account (Riot ID) record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    /// Globally unique player identifier.
    pub puuid: Puuid,
    /// Game name portion of the Riot ID.
    pub game_name: String,
    /// Tag-line portion of the Riot ID.
    pub tag_line: String,
}

/// Summoner record (per-platform). Used to bridge PUUID → summonerId for LEAGUE-V4.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summoner {
    /// Per-platform encrypted id.
    pub id: SummonerId,
    /// Globally unique player identifier.
    pub puuid: Puuid,
    /// Account level.
    pub summoner_level: u32,
    /// Profile icon id (Data Dragon).
    pub profile_icon_id: i32,
}

/// One champion as it appears in Data Dragon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Champion {
    /// Stable champion id (e.g. `1` = Annie).
    pub id: ChampId,
    /// Data Dragon string key, e.g. `"Annie"`.
    pub key: String,
    /// Localised display name, e.g. `"Annie"`.
    pub name: String,
}

/// Data Dragon version string, e.g. `"14.10.1"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DdragonVersion(pub String);

impl DdragonVersion {
    /// Borrow the version string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Ranked league entry (one row from LEAGUE-V4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeagueEntry {
    /// Queue type, e.g. `"RANKED_SOLO_5x5"`.
    pub queue_type: String,
    /// Tier, e.g. `"EMERALD"`.
    pub tier: String,
    /// Division, e.g. `"II"`.
    pub rank: String,
    /// League points within the division.
    pub league_points: u32,
    /// Lifetime wins in this queue.
    pub wins: u32,
    /// Lifetime losses in this queue.
    pub losses: u32,
}

/// Champion mastery row (one entry per champion played).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mastery {
    /// Champion this mastery belongs to.
    pub champion_id: ChampId,
    /// Mastery level (1..=7).
    pub level: u32,
    /// Total mastery points.
    pub points: u64,
}

/// Snapshot of a live champ-select session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChampSelectState {
    /// Caller's slot within the friendly team (`0..=4`).
    pub local_cell: u8,
    /// Caller's assigned role for this game.
    pub local_role: Option<Role>,
    /// Caller's side.
    pub side: Side,
    /// Champ-select cells on the friendly team.
    pub my_team: Vec<ChampSelectPlayer>,
    /// Champ-select cells on the enemy team (may be partially hidden).
    pub their_team: Vec<ChampSelectPlayer>,
    /// Flat list of pick/ban actions seen so far.
    pub actions: Vec<ChampSelectAction>,
    /// Game patch (when available — may be empty before lock-in).
    pub patch: Patch,
}

/// One player slot inside champ select.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChampSelectPlayer {
    /// 0..=4 within the team.
    pub cell_id: u8,
    /// Hovered or locked-in champion (None until the player hovers something).
    pub champion: Option<ChampId>,
    /// Assigned role.
    pub assigned_role: Option<Role>,
}

/// Champ-select action (pick or ban).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChampSelectAction {
    /// Which player slot performed this action (or 0 for team-wide bans).
    pub actor_cell_id: u8,
    /// Whether this is a pick or a ban.
    pub kind: ChampSelectActionKind,
    /// Champion being picked/banned. None means "hovering nothing yet".
    pub champion: Option<ChampId>,
    /// Has the action been locked in?
    pub completed: bool,
}

/// Either a pick or a ban.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChampSelectActionKind {
    /// A champion pick.
    Pick,
    /// A champion ban.
    Ban,
}

/// LCU events as the domain understands them. Adapter crates flatten the
/// LCU's `OnJsonApiEvent_…` payloads into this enum.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LcuEvent {
    /// Lockfile appeared / client connected.
    Connected,
    /// Lockfile vanished / client closed.
    Disconnected,
    /// Caller identified themselves.
    CurrentSummoner(Summoner),
    /// Champ-select session state changed.
    ChampSelectUpdate(ChampSelectState),
    /// Champ-select session ended.
    ChampSelectClosed,
}

/// One match record, simplified for training + display purposes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchRecord {
    /// Match id.
    pub id: MatchId,
    /// Patch the match was played on.
    pub patch: Patch,
    /// Match queue id (420 = Solo/Duo, 440 = Flex).
    pub queue_id: u32,
    /// Both teams.
    pub teams: [MatchTeam; 2],
    /// All ten participants.
    pub participants: Vec<MatchParticipant>,
}

/// One team within a match.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchTeam {
    /// Which side the team played.
    pub side: Side,
    /// Did this team win the match?
    pub win: bool,
    /// Banned champions in pick-order.
    pub bans: Vec<ChampId>,
}

/// One player's participation in a match.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchParticipant {
    /// Player identifier.
    pub puuid: Puuid,
    /// Side they played on.
    pub side: Side,
    /// Champion they played.
    pub champion: ChampId,
    /// Role they played (best-effort — Riot's `role` is noisy; teamPosition is preferred).
    pub role: Option<Role>,
}

/// Per-champion score from the draft model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DraftScores {
    /// Champion → suitability score in `[0.0, 1.0]`.
    pub scores: BTreeMap<u32, f32>,
}

impl DraftScores {
    /// Top `n` champions by score, descending.
    pub fn top(&self, n: usize) -> Vec<(ChampId, f32)> {
        let mut pairs: Vec<_> = self
            .scores
            .iter()
            .map(|(k, v)| (ChampId::new(*k), *v))
            .collect();
        pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        pairs.truncate(n);
        pairs
    }
}

/// Request payload handed to the LLM port.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommentaryRequest {
    /// Snapshot of the current draft.
    pub state: ChampSelectState,
    /// Top recommendations produced by the draft model.
    pub recommendations: Vec<(ChampId, f32)>,
}

/// LLM commentary response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Commentary {
    /// Plain prose, 2-3 sentences.
    pub text: String,
    /// Wall-clock time the completion took (ms). Useful for UI + telemetry.
    pub elapsed_ms: u64,
}

/// User-controlled settings persisted to disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// Which region the user plays on (e.g. `"LA1"`).
    pub region: String,
    /// Optional Riot ID — populated after first LCU identification.
    pub riot_id: Option<String>,
    /// Whether LLM commentary is enabled.
    pub llm_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            region: "LA1".to_owned(),
            riot_id: None,
            llm_enabled: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_scores_top_returns_descending() {
        let mut scores = BTreeMap::new();
        scores.insert(1, 0.1);
        scores.insert(2, 0.9);
        scores.insert(3, 0.5);
        let d = DraftScores { scores };
        let top = d.top(2);
        assert_eq!(top[0].0, ChampId::new(2));
        assert_eq!(top[1].0, ChampId::new(3));
    }
}
