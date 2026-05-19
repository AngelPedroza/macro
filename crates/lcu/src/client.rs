//! HTTPS REST client for the LCU.
//!
//! The League client serves its local REST API over self-signed HTTPS on
//! `https://127.0.0.1:{port}/`, authenticated with HTTP Basic (`riot:{password}`).
//! We **do not** disable certificate verification. Instead we trust Riot's
//! published root cert PEM, embedded into the binary via `include_bytes!`.
//!
//! Fetch the PEM with `scripts/fetch-riot-cert.sh` before building.

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use reqwest::{header, Certificate, Client};
use serde::Deserialize;

use crate::lockfile::LcuCreds;
use crate::LcuError;

/// Bytes of the Riot root certificate. Fetched at build time by
/// `scripts/fetch-riot-cert.sh`. Compiled into the binary so the user never
/// has to manage cert files at runtime.
const RIOT_ROOT_PEM: &[u8] = include_bytes!("../assets/riotgames.pem");

/// Authenticated HTTPS client targeting `https://127.0.0.1:{port}/`.
///
/// Cheap to clone — `reqwest::Client` is internally `Arc`d. Construct one per
/// `Connected` lifecycle and drop it on `Disconnected`.
#[derive(Clone)]
pub struct LcuRestClient {
    inner: Client,
    base: String,
}

impl LcuRestClient {
    /// Build a client from lockfile creds. Loads the embedded Riot root cert,
    /// adds it as a trusted root, and bakes in the Basic-auth header so every
    /// request is pre-authenticated.
    pub fn new(creds: &LcuCreds) -> Result<Self, LcuError> {
        let cert = Certificate::from_pem(RIOT_ROOT_PEM)
            .map_err(|e| LcuError::Transport(format!("riot cert parse: {e}")))?;

        // Pre-encode "riot:{password}" → base64. reqwest's `basic_auth` builder
        // is per-request; baking the header here saves us one allocation per call.
        let auth = format!("riot:{}", creds.password);
        let auth_value =
            header::HeaderValue::from_str(&format!("Basic {}", B64.encode(auth.as_bytes())))
                .map_err(|e| LcuError::Transport(format!("auth header: {e}")))?;

        let mut headers = header::HeaderMap::new();
        headers.insert(header::AUTHORIZATION, auth_value);
        headers.insert(
            header::ACCEPT,
            header::HeaderValue::from_static("application/json"),
        );

        let inner = Client::builder()
            .add_root_certificate(cert)
            .default_headers(headers)
            .https_only(true)
            .build()
            .map_err(|e| LcuError::Transport(format!("reqwest build: {e}")))?;

        Ok(Self {
            inner,
            base: format!("https://127.0.0.1:{}", creds.port),
        })
    }

    /// `GET /lol-summoner/v1/current-summoner`. The smoke endpoint for M0.3 —
    /// proves cert + auth + transport work end-to-end against a live client.
    pub async fn current_summoner(&self) -> Result<CurrentSummoner, LcuError> {
        let url = format!("{}/lol-summoner/v1/current-summoner", self.base);
        let resp = self
            .inner
            .get(&url)
            .send()
            .await
            .map_err(|e| LcuError::Transport(format!("GET current-summoner: {e}")))?;

        let status = resp.status();
        if !status.is_success() {
            return Err(LcuError::Transport(format!(
                "GET current-summoner: HTTP {status}"
            )));
        }

        resp.json::<CurrentSummoner>()
            .await
            .map_err(|e| LcuError::Transport(format!("decode current-summoner: {e}")))
    }
}

/// Subset of `/lol-summoner/v1/current-summoner` fields we care about. The
/// full payload has 30+ fields (XP curves, profile icon revision, etc.) —
/// we only deserialize what we need.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentSummoner {
    /// Per-platform encrypted summoner id (decimal string in LCU JSON).
    pub summoner_id: u64,
    /// Globally unique player identifier.
    pub puuid: String,
    /// Riot ID game name (e.g. `"Faker"`).
    #[serde(default)]
    pub game_name: String,
    /// Riot ID tag line (e.g. `"KR1"`).
    #[serde(default)]
    pub tag_line: String,
    /// Account level.
    pub summoner_level: u32,
    /// Profile icon id (Data Dragon).
    pub profile_icon_id: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_creds() -> LcuCreds {
        LcuCreds {
            name: "LeagueClient".into(),
            pid: 1,
            port: 54321,
            password: "test-password".into(),
            protocol: "https".into(),
        }
    }

    #[test]
    fn client_constructs_with_bundled_pem() {
        let c = LcuRestClient::new(&fake_creds()).expect("client should build");
        assert!(c.base.starts_with("https://127.0.0.1:"));
        assert!(c.base.ends_with(":54321"));
    }

    #[test]
    fn bundled_pem_parses_as_certificate() {
        // The build embeds whatever fetch-riot-cert.sh wrote. If this fails,
        // the PEM is corrupt — re-run the fetch script.
        let _ = Certificate::from_pem(RIOT_ROOT_PEM)
            .expect("bundled riotgames.pem should parse as a PEM certificate");
    }

    /// Live test: only runs when LCU_TESTS=1 and the League client is open.
    /// Validates the whole HTTPS + cert + auth path against a real LCU.
    #[tokio::test]
    #[ignore = "live LCU required; set LCU_TESTS=1 and open the League client"]
    async fn live_current_summoner() {
        if std::env::var("LCU_TESTS").ok().as_deref() != Some("1") {
            eprintln!("skip: LCU_TESTS != 1");
            return;
        }
        let path = crate::default_lockfile_path().unwrap();
        let creds = crate::lockfile::read(&path).expect("LCU not running?");
        let client = LcuRestClient::new(&creds).unwrap();
        let me = client.current_summoner().await.expect("GET failed");
        eprintln!("current summoner: {} ({})", me.game_name, me.puuid);
        assert!(!me.puuid.is_empty());
    }
}
