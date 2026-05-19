//! Strongly-typed identifiers. Newtypes keep us from mixing up `puuid` and
//! `summonerId` (a sin that has eaten developers alive on the Riot API).

use std::fmt;

use serde::{Deserialize, Serialize};

macro_rules! string_id {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            /// Create a new id from any string-like value.
            pub fn new(s: impl Into<String>) -> Self {
                Self(s.into())
            }

            /// Borrow the inner string.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl From<String> for $name {
            fn from(s: String) -> Self {
                Self(s)
            }
        }

        impl From<&str> for $name {
            fn from(s: &str) -> Self {
                Self(s.to_owned())
            }
        }
    };
}

string_id!(Puuid, "Riot's globally unique player identifier (78 chars).");
string_id!(SummonerId, "Per-platform encrypted summoner id used by LEAGUE-V4.");
string_id!(MatchId, "Match identifier returned by MATCH-V5 (e.g. `LA1_1234567890`).");

/// Champion ID as Riot defines it (small integer, stable across patches).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ChampId(pub u32);

impl ChampId {
    /// Wrap a raw integer.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }
}

impl fmt::Display for ChampId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Patch version as Riot reports it on a match (e.g. `"14.10.123.456"`).
/// We only care about the leading `MAJOR.MINOR` for grouping.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Patch(pub String);

impl Patch {
    /// Construct from a raw string.
    pub fn new(s: impl Into<String>) -> Self {
        Self(s.into())
    }

    /// Major.minor prefix, e.g. `"14.10"` from `"14.10.123.456"`.
    pub fn short(&self) -> String {
        self.0.split('.').take(2).collect::<Vec<_>>().join(".")
    }
}

impl fmt::Display for Patch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_short_takes_first_two_segments() {
        assert_eq!(Patch::new("14.10.123.456").short(), "14.10");
        assert_eq!(Patch::new("14.10").short(), "14.10");
    }

    #[test]
    fn ids_roundtrip_serde() {
        let p = Puuid::new("abc");
        let json = serde_json::to_string(&p).unwrap();
        assert_eq!(json, "\"abc\"");
        let back: Puuid = serde_json::from_str(&json).unwrap();
        assert_eq!(back, p);
    }
}
