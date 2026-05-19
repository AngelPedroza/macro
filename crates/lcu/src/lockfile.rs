//! Lockfile parsing + macOS path resolution.
//!
//! The League client writes a file at
//! `~/Library/Application Support/Riot Games/League of Legends/lockfile`
//! when it boots, and deletes it when it quits. Format:
//!
//! ```text
//! name:pid:port:password:protocol
//! ```
//!
//! Example:
//!
//! ```text
//! LeagueClient:12345:54321:abcDEF123XYZ_secret:https
//! ```
//!
//! We treat the lockfile as the source of truth for "is the client up?"
//! plus the credentials we need to make Basic-auth REST + WS calls against
//! `https://127.0.0.1:{port}/`.

use std::path::{Path, PathBuf};

use crate::LcuError;

/// Credentials parsed out of a lockfile. Cloneable — adapter holds it
/// internally; domain never sees this type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LcuCreds {
    /// Process name (always `"LeagueClient"` in practice).
    pub name: String,
    /// LCU process PID.
    pub pid: u32,
    /// HTTPS port on `127.0.0.1`.
    pub port: u16,
    /// Basic-auth password. Username is always `"riot"`.
    pub password: String,
    /// Always `"https"`. Kept for completeness.
    pub protocol: String,
}

impl LcuCreds {
    /// Parse a raw lockfile string. Returns `Err(LcuError::LockfileParse)`
    /// if the input doesn't match the 5-field colon-separated shape.
    pub fn parse(raw: &str) -> Result<Self, LcuError> {
        let trimmed = raw.trim();
        let fields: Vec<&str> = trimmed.split(':').collect();
        if fields.len() != 5 {
            return Err(LcuError::LockfileParse(format!(
                "expected 5 colon-separated fields, got {}",
                fields.len()
            )));
        }
        let pid = fields[1]
            .parse::<u32>()
            .map_err(|e| LcuError::LockfileParse(format!("pid: {e}")))?;
        let port = fields[2]
            .parse::<u16>()
            .map_err(|e| LcuError::LockfileParse(format!("port: {e}")))?;
        Ok(Self {
            name: fields[0].to_owned(),
            pid,
            port,
            password: fields[3].to_owned(),
            protocol: fields[4].to_owned(),
        })
    }
}

/// Canonical macOS lockfile path: `~/Library/Application Support/Riot Games/League of Legends/lockfile`.
///
/// `HOME` is read from the environment. We deliberately avoid the `home` /
/// `dirs` crates — this is a one-liner and the LCU only exists on macOS for us.
pub fn default_lockfile_path() -> Result<PathBuf, LcuError> {
    let home = std::env::var_os("HOME").ok_or_else(|| {
        LcuError::LockfileParse("HOME env var not set; cannot resolve lockfile path".to_owned())
    })?;
    Ok(Path::new(&home)
        .join("Library")
        .join("Application Support")
        .join("Riot Games")
        .join("League of Legends")
        .join("lockfile"))
}

/// Read + parse the lockfile at `path`. Returns `Err(LcuError::LockfileMissing)`
/// if the file does not exist.
pub fn read(path: &Path) -> Result<LcuCreds, LcuError> {
    let raw = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(LcuError::LockfileMissing);
        }
        Err(e) => {
            return Err(LcuError::LockfileParse(format!("read error: {e}")));
        }
    };
    LcuCreds::parse(&raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = "LeagueClient:12345:54321:abcDEF123XYZ_secret:https";

    #[test]
    fn parses_canonical_example() {
        let c = LcuCreds::parse(FIXTURE).expect("should parse");
        assert_eq!(c.name, "LeagueClient");
        assert_eq!(c.pid, 12345);
        assert_eq!(c.port, 54321);
        assert_eq!(c.password, "abcDEF123XYZ_secret");
        assert_eq!(c.protocol, "https");
    }

    #[test]
    fn ignores_trailing_newline() {
        let c = LcuCreds::parse(&format!("{FIXTURE}\n")).expect("should parse");
        assert_eq!(c.port, 54321);
    }

    #[test]
    fn rejects_wrong_field_count() {
        let err = LcuCreds::parse("a:b:c:d").unwrap_err();
        assert!(matches!(err, LcuError::LockfileParse(_)));
    }

    #[test]
    fn rejects_non_numeric_pid() {
        let err = LcuCreds::parse("LeagueClient:notapid:54321:p:https").unwrap_err();
        match err {
            LcuError::LockfileParse(msg) => assert!(msg.contains("pid")),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn rejects_port_above_u16() {
        let err = LcuCreds::parse("LeagueClient:12345:70000:p:https").unwrap_err();
        match err {
            LcuError::LockfileParse(msg) => assert!(msg.contains("port")),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn default_path_ends_with_lockfile() {
        // Always succeeds: HOME is set in any unix test env.
        let p = default_lockfile_path().expect("HOME should be set");
        assert!(p.ends_with("lockfile"));
        assert!(p.to_string_lossy().contains("Riot Games"));
    }

    #[test]
    fn read_missing_returns_lockfile_missing() {
        let p = std::env::temp_dir().join("macro-test-nonexistent-lockfile-xyz");
        let _ = std::fs::remove_file(&p);
        let err = read(&p).unwrap_err();
        assert!(matches!(err, LcuError::LockfileMissing));
    }

    #[test]
    fn read_fixture_via_disk() {
        let p = std::env::temp_dir().join("macro-test-lockfile.txt");
        std::fs::write(&p, FIXTURE).expect("write tmp lockfile");
        let creds = read(&p).expect("should read");
        assert_eq!(creds.port, 54321);
        let _ = std::fs::remove_file(&p);
    }
}
