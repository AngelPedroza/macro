//! LCU adapter — talks to the local League Client.
//!
//! M0.2: lockfile watcher emits `Connected` / `Disconnected` events.
//! M0.3: on `Connected`, fetches `/lol-summoner/v1/current-summoner` over the
//!       authenticated HTTPS client and emits `LcuEvent::CurrentSummoner`.
//! M0.4 (next): WebSocket subscribe + `LcuEvent::ChampSelectUpdate`.

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]
#![warn(missing_docs)]

pub mod client;
pub mod lockfile;
pub mod watcher;

use std::path::PathBuf;
use std::pin::Pin;

use futures_core::Stream;
use macro_domain::domain::{LcuEvent, Puuid, Summoner, SummonerId};
use macro_domain::ports::LcuEventStream;
use macro_domain::prelude::*;
use thiserror::Error;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;

pub use client::{CurrentSummoner, LcuRestClient};
pub use lockfile::{default_lockfile_path, LcuCreds};
pub use watcher::{LockfileEvent, LockfileWatcher};

/// Adapter-native error type for the LCU client.
#[derive(Debug, Error)]
pub enum LcuError {
    /// Lockfile not found at the expected macOS path.
    #[error("lockfile missing — is the League client running?")]
    LockfileMissing,

    /// Lockfile contents didn't match the expected `name:pid:port:password:protocol` format.
    #[error("lockfile parse error: {0}")]
    LockfileParse(String),

    /// HTTPS or WebSocket transport failure.
    #[error("transport error: {0}")]
    Transport(String),
}

impl From<LcuError> for DomainError {
    fn from(e: LcuError) -> Self {
        DomainError::LcuUnavailable(e.to_string())
    }
}

/// LCU event source backed by `irelia` + a lockfile watcher.
///
/// M0.2 wiring: only the lockfile half is implemented. We translate
/// `LockfileEvent::Appeared` → [`LcuEvent::Connected`] and
/// `LockfileEvent::Vanished` → [`LcuEvent::Disconnected`].
///
/// M0.3 (next): pull credentials out of `Appeared`, hit `/lol-summoner/v1/current-summoner`,
/// emit `LcuEvent::CurrentSummoner`.
///
/// M0.4 (after): subscribe to the WebSocket and emit `LcuEvent::ChampSelectUpdate`.
pub struct IreliaLcuStream {
    lockfile_path: PathBuf,
    /// Held to keep the OS watcher alive across `subscribe` calls.
    _watcher: Option<LockfileWatcher>,
}

impl IreliaLcuStream {
    /// Construct an adapter using the canonical macOS lockfile path.
    pub fn new() -> Result<Self, LcuError> {
        Ok(Self {
            lockfile_path: default_lockfile_path()?,
            _watcher: None,
        })
    }

    /// Construct an adapter with a custom lockfile path (used by integration tests).
    pub fn with_lockfile_path(path: PathBuf) -> Self {
        Self {
            lockfile_path: path,
            _watcher: None,
        }
    }
}

impl LcuEventStream for IreliaLcuStream {
    fn subscribe(&mut self) -> Pin<Box<dyn Stream<Item = LcuEvent> + Send + 'static>> {
        // Watcher → LockfileEvent channel.
        let (lf_tx, mut lf_rx) = mpsc::channel::<LockfileEvent>(16);
        match LockfileWatcher::start(self.lockfile_path.clone(), lf_tx) {
            Ok(w) => self._watcher = Some(w),
            Err(e) => {
                tracing::error!(
                    error = %e,
                    "lockfile watcher failed to start; stream will emit Disconnected and end",
                );
                let (tx, rx) = mpsc::channel::<LcuEvent>(1);
                tokio::spawn(async move {
                    let _ = tx.send(LcuEvent::Disconnected).await;
                });
                return Box::pin(ReceiverStream::new(rx));
            }
        }

        // LcuEvent channel the consumer reads.
        let (ev_tx, ev_rx) = mpsc::channel::<LcuEvent>(32);

        // Bridge task: translates each LockfileEvent into one-or-more LcuEvents.
        // On `Appeared`, also kicks off a current-summoner fetch in the
        // background — that's a separate task so a slow REST call can't block
        // the next Vanished event from being surfaced quickly.
        tokio::spawn(async move {
            while let Some(lf_ev) = lf_rx.recv().await {
                match lf_ev {
                    LockfileEvent::Appeared(creds) => {
                        if ev_tx.send(LcuEvent::Connected).await.is_err() {
                            return;
                        }
                        let ev_tx_inner = ev_tx.clone();
                        tokio::spawn(async move {
                            match fetch_summoner(&creds).await {
                                Ok(summoner) => {
                                    let _ = ev_tx_inner
                                        .send(LcuEvent::CurrentSummoner(summoner))
                                        .await;
                                }
                                Err(e) => {
                                    tracing::warn!(
                                        error = %e,
                                        "current-summoner fetch failed; UI will show Connecting"
                                    );
                                }
                            }
                        });
                    }
                    LockfileEvent::Vanished => {
                        if ev_tx.send(LcuEvent::Disconnected).await.is_err() {
                            return;
                        }
                    }
                }
            }
        });

        Box::pin(ReceiverStream::new(ev_rx))
    }
}

/// Build a REST client, hit `/lol-summoner/v1/current-summoner`, map into
/// the domain [`Summoner`] type.
async fn fetch_summoner(creds: &LcuCreds) -> Result<Summoner, LcuError> {
    let client = LcuRestClient::new(creds)?;
    let raw = client.current_summoner().await?;
    Ok(Summoner {
        id: SummonerId::new(raw.summoner_id.to_string()),
        puuid: Puuid::new(raw.puuid),
        summoner_level: raw.summoner_level,
        profile_icon_id: raw.profile_icon_id,
    })
}
