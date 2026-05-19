//! Lockfile watcher. Bridges the `notify` crate's blocking watcher into a
//! `tokio::sync::mpsc` channel of [`LockfileEvent`]s.
//!
//! Design constraints:
//! - The League client writes the lockfile on boot and deletes it on quit, so
//!   the watcher must handle both *file appearing* and *file disappearing*.
//! - The file's parent directory is what we actually watch — `notify` can't
//!   watch a non-existent file path on macOS.
//! - We emit at most one event per state transition. Debounce raw `notify`
//!   events with a 200 ms cooldown to suppress chatter from the LCU's
//!   rewrites during boot.

use std::path::PathBuf;
use std::sync::mpsc as std_mpsc;
use std::thread;
use std::time::{Duration, Instant};

use notify::{Config, Event, EventKind, PollWatcher, RecursiveMode, Watcher};
use tokio::sync::mpsc;
use tracing::{debug, warn};

use crate::lockfile::{self, LcuCreds};
use crate::LcuError;

/// Coarse-grained transition events emitted by [`LockfileWatcher`].
#[derive(Debug, Clone)]
pub enum LockfileEvent {
    /// Lockfile appeared and parsed cleanly. Holds the credentials.
    Appeared(LcuCreds),
    /// Lockfile disappeared (League client quit).
    Vanished,
}

/// Owns a background OS-watcher thread plus the debouncer. Drop the handle to
/// stop the watcher.
pub struct LockfileWatcher {
    /// Held to keep the OS watcher alive; dropping stops it.
    _watcher: PollWatcher,
    /// Held to keep the debouncer thread alive.
    _debouncer: thread::JoinHandle<()>,
}

impl LockfileWatcher {
    /// Start watching `lockfile_path`. The watcher emits one event per
    /// state transition into `out`. The initial state (file present /
    /// missing at startup) is also emitted, so callers don't need to do an
    /// extra read.
    ///
    /// Uses `PollWatcher` rather than the OS-native backend because macOS
    /// fsevents has latency + reliability gaps for newly-created files in
    /// directories we just brought into existence. Poll interval is 250 ms
    /// — well under the perceptible latency budget and irrelevant for a
    /// file that changes maybe twice per game session.
    pub fn start(
        lockfile_path: PathBuf,
        out: mpsc::Sender<LockfileEvent>,
    ) -> Result<Self, LcuError> {
        let parent = lockfile_path
            .parent()
            .ok_or_else(|| {
                LcuError::LockfileParse("lockfile path has no parent directory".to_owned())
            })?
            .to_path_buf();

        // Bridge: notify's blocking sender → our debouncer thread → tokio mpsc.
        let (raw_tx, raw_rx) = std_mpsc::channel::<notify::Result<Event>>();

        let config = Config::default()
            .with_poll_interval(Duration::from_millis(250))
            .with_compare_contents(false);

        let mut watcher =
            PollWatcher::new(
                move |res: notify::Result<Event>| {
                    let _ = raw_tx.send(res);
                },
                config,
            )
            .map_err(|e| LcuError::Transport(format!("notify init: {e}")))?;

        // The parent directory may not exist on a machine that has never run
        // LoL. Create it so `notify` has something to watch.
        if let Err(e) = std::fs::create_dir_all(&parent) {
            warn!(
                error = %e,
                dir = %parent.display(),
                "could not create LCU parent dir; watcher may fail",
            );
        }

        watcher
            .watch(&parent, RecursiveMode::NonRecursive)
            .map_err(|e| LcuError::Transport(format!("notify watch: {e}")))?;

        // Initial state — emit synchronously so the consumer never sees a gap.
        let initial = match lockfile::read(&lockfile_path) {
            Ok(creds) => Some(LockfileEvent::Appeared(creds)),
            Err(LcuError::LockfileMissing) => Some(LockfileEvent::Vanished),
            Err(e) => {
                warn!(error = %e, "initial lockfile read failed; treating as missing");
                Some(LockfileEvent::Vanished)
            }
        };

        let debouncer = thread::Builder::new()
            .name("macro-lcu-lockfile-watcher".into())
            .spawn(move || {
                run_debouncer(lockfile_path, raw_rx, out, initial);
            })
            .map_err(|e| LcuError::Transport(format!("watcher thread spawn: {e}")))?;

        Ok(Self {
            _watcher: watcher,
            _debouncer: debouncer,
        })
    }
}

const DEBOUNCE: Duration = Duration::from_millis(200);

/// Translates raw `notify` events into coarse `LockfileEvent`s. Suppresses
/// rapid repeats: if the file is "appearing" twice within `DEBOUNCE`, we
/// only emit once.
fn run_debouncer(
    lockfile_path: PathBuf,
    raw_rx: std_mpsc::Receiver<notify::Result<Event>>,
    out: mpsc::Sender<LockfileEvent>,
    initial: Option<LockfileEvent>,
) {
    // Send initial state first.
    let mut last_state = match &initial {
        Some(LockfileEvent::Appeared(_)) => Some(true),
        Some(LockfileEvent::Vanished) => Some(false),
        None => None,
    };
    if let Some(ev) = initial {
        if out.blocking_send(ev).is_err() {
            return;
        }
    }

    let mut last_emit = Instant::now() - DEBOUNCE;

    while let Ok(result) = raw_rx.recv() {
        let event = match result {
            Ok(ev) => ev,
            Err(e) => {
                warn!(error = %e, "notify error; continuing");
                continue;
            }
        };

        // Ignore events from the watcher backend that we don't care about.
        // PollWatcher emits a flurry of synthetic events; we only need the
        // ones that may have changed lockfile presence.
        match event.kind {
            EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_) | EventKind::Any => {}
            _ => continue,
        }

        // Always re-check the actual filesystem state. PollWatcher reports
        // parent-dir paths inconsistently; the source of truth is whether
        // the file currently exists and parses.
        let present_now = match lockfile::read(&lockfile_path) {
            Ok(_) => true,
            Err(LcuError::LockfileMissing) => false,
            Err(e) => {
                debug!(error = %e, "lockfile read failed; treating as missing");
                false
            }
        };

        // Same state as last emit? Skip.
        if last_state == Some(present_now) {
            continue;
        }

        // Debounce window?
        let now = Instant::now();
        if now.duration_since(last_emit) < DEBOUNCE {
            continue;
        }

        let outbound = if present_now {
            match lockfile::read(&lockfile_path) {
                Ok(creds) => LockfileEvent::Appeared(creds),
                Err(e) => {
                    debug!(error = %e, "appeared notify fired but read failed; skipping");
                    continue;
                }
            }
        } else {
            LockfileEvent::Vanished
        };

        last_state = Some(present_now);
        last_emit = now;

        if out.blocking_send(outbound).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::time::timeout;

    /// End-to-end: start watcher on a tmp path, write file, expect `Appeared`,
    /// delete file, expect `Vanished`.
    #[tokio::test(flavor = "multi_thread")]
    async fn detects_create_and_delete() {
        let dir = tempdir();
        let lockfile_path = dir.join("lockfile");
        let _ = std::fs::remove_file(&lockfile_path);

        let (tx, mut rx) = mpsc::channel(8);
        let _watcher = LockfileWatcher::start(lockfile_path.clone(), tx).expect("start");

        // Initial state: missing.
        let first = timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("timed out waiting for initial")
            .expect("watcher dropped sender");
        assert!(matches!(first, LockfileEvent::Vanished));

        // Now write the file.
        std::fs::write(
            &lockfile_path,
            "LeagueClient:1:2:secret:https",
        )
        .expect("write lockfile");

        let appeared = timeout(Duration::from_secs(5), rx.recv())
            .await
            .expect("timed out waiting for Appeared")
            .expect("watcher dropped sender");
        match appeared {
            LockfileEvent::Appeared(creds) => assert_eq!(creds.port, 2),
            other => panic!("expected Appeared, got {other:?}"),
        }

        // Delete the file.
        std::fs::remove_file(&lockfile_path).expect("remove lockfile");

        let vanished = timeout(Duration::from_secs(5), rx.recv())
            .await
            .expect("timed out waiting for Vanished")
            .expect("watcher dropped sender");
        assert!(matches!(vanished, LockfileEvent::Vanished));

        // Cleanup.
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Helper: per-test temp dir under `std::env::temp_dir()`.
    fn tempdir() -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("macro-lcu-watcher-test-{nanos}"));
        std::fs::create_dir_all(&dir).expect("mkdir tmp");
        dir
    }
}
