//! Coach — the orchestrator. The only place that knows the sequence
//! LCU event → draft prediction → LLM commentary → UI event.

use futures_util::StreamExt;
use tokio::sync::mpsc;
use tracing::{debug, info, warn};

use crate::domain::LcuEvent;
use crate::events::AppEvent;
use crate::ports::LcuEventStream;

/// Single-task orchestrator. Owns nothing async-unfriendly; CPU work is
/// dispatched to `spawn_blocking` at call sites (not here).
pub struct Coach {
    lcu: Box<dyn LcuEventStream + Send>,
    out: mpsc::Sender<AppEvent>,
}

impl Coach {
    /// Build a Coach. M0 wiring is intentionally minimal — DraftModel /
    /// LlmCompletion / RiotApi will plug in over M1-M2.
    pub fn new(lcu: Box<dyn LcuEventStream + Send>, out: mpsc::Sender<AppEvent>) -> Self {
        Self { lcu, out }
    }

    /// Run forever. Returns when the LCU stream ends and no reconnect is
    /// possible, or when the output channel is dropped.
    pub async fn run(mut self) {
        info!("coach starting");
        let _ = self.out.send(AppEvent::Starting).await;
        let _ = self.out.send(AppEvent::Connecting).await;

        let mut events = self.lcu.subscribe();
        while let Some(event) = events.next().await {
            debug!(?event, "lcu event");
            match event {
                LcuEvent::Connected => {
                    let _ = self.out.send(AppEvent::Connecting).await;
                }
                LcuEvent::Disconnected => {
                    let _ = self.out.send(AppEvent::Disconnected).await;
                }
                LcuEvent::CurrentSummoner(s) => {
                    let _ = self
                        .out
                        .send(AppEvent::Identified {
                            riot_id: s.puuid.to_string(),
                        })
                        .await;
                }
                LcuEvent::ChampSelectUpdate(state) => {
                    if self
                        .out
                        .send(AppEvent::SelectionChanged(state.clone()))
                        .await
                        .is_err()
                    {
                        warn!("output channel closed; coach exiting");
                        break;
                    }
                    // M1: hand off to DraftModel + emit RecommendationReady
                    // M2: hand off to LlmCompletion + emit CommentaryReady
                }
                LcuEvent::ChampSelectClosed => {
                    debug!("champ select closed");
                }
            }
        }
        info!("coach stopping (lcu stream ended)");
        let _ = self.out.send(AppEvent::Disconnected).await;
    }
}

#[cfg(test)]
mod tests {
    use std::pin::Pin;

    use futures_core::Stream;
    use futures_util::stream;

    use super::*;
    use crate::domain::LcuEvent;
    use crate::ports::LcuEventStream;

    struct FakeLcu(Vec<LcuEvent>);
    impl LcuEventStream for FakeLcu {
        fn subscribe(&mut self) -> Pin<Box<dyn Stream<Item = LcuEvent> + Send + 'static>> {
            Box::pin(stream::iter(std::mem::take(&mut self.0)))
        }
    }

    #[tokio::test]
    async fn coach_emits_starting_then_disconnected_on_empty_stream() {
        let (tx, mut rx) = mpsc::channel(8);
        let coach = Coach::new(Box::new(FakeLcu(vec![])), tx);
        tokio::spawn(coach.run());

        let mut seen = vec![];
        while let Some(ev) = rx.recv().await {
            seen.push(matches!(ev, AppEvent::Starting));
            if matches!(ev, AppEvent::Disconnected) {
                break;
            }
        }
        assert!(!seen.is_empty(), "expected at least one event");
    }

    #[tokio::test]
    async fn coach_forwards_selection_changed() {
        use crate::domain::{ChampSelectState, Patch, Side};

        let state = ChampSelectState {
            local_cell: 0,
            local_role: None,
            side: Side::Blue,
            my_team: vec![],
            their_team: vec![],
            actions: vec![],
            patch: Patch::new("14.10"),
        };

        let (tx, mut rx) = mpsc::channel(8);
        let coach = Coach::new(
            Box::new(FakeLcu(vec![LcuEvent::ChampSelectUpdate(state.clone())])),
            tx,
        );
        tokio::spawn(coach.run());

        let mut saw_selection = false;
        while let Some(ev) = rx.recv().await {
            if let AppEvent::SelectionChanged(ref s) = ev {
                assert_eq!(s, &state);
                saw_selection = true;
            }
            if matches!(ev, AppEvent::Disconnected) {
                break;
            }
        }
        assert!(saw_selection);
    }
}
