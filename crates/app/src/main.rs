//! Composition root.
//!
//! Wires concrete adapters (`lcu`, `riot`, `draft`, `llm`) into the
//! [`Coach`](macro_domain::coach::Coach) and bridges its event stream to a UI.
//!
//! M0: CLI-only. `--headless` prints AppEvents to stdout as JSON.
//! M3: switches the default mode to launch eframe + the egui UI.

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use anyhow::Result;
use clap::Parser;
use macro_domain::coach::Coach;
use macro_domain::prelude::*;
use macro_lcu::IreliaLcuStream;
use tokio::sync::mpsc;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(
    name = "macro-app",
    version,
    about = "Mac-native LoL coaching tool — composition root."
)]
struct Args {
    /// Run headless (no UI, JSON events to stdout). The only mode in M0.
    #[arg(long, default_value_t = true)]
    headless: bool,

    /// Tracing filter, e.g. `info`, `macro_domain=debug,info`.
    #[arg(long, env = "MACRO_LOG", default_value = "info")]
    log: String,
}

fn main() -> Result<()> {
    let args = Args::parse();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_new(&args.log).unwrap_or_else(|_| EnvFilter::new("info")))
        .with_writer(std::io::stderr)
        .init();

    info!(version = env!("CARGO_PKG_VERSION"), "macro-app starting");

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name("macro-tokio")
        .build()?;

    rt.block_on(async move {
        let (tx, mut rx) = mpsc::channel(64);

        // M0: only the LCU adapter is wired into Coach. Draft + LLM + Riot
        // get wired in later milestones (see IMPLEMENTATION_PLAN.md).
        let lcu = IreliaLcuStream::new()
            .map_err(|e| anyhow::anyhow!("LCU adapter init failed: {e}"))?;
        let coach = Coach::new(Box::new(lcu), tx);

        let coach_handle = tokio::spawn(coach.run());

        if args.headless {
            print_events(&mut rx).await;
        } else {
            warn!("UI mode not implemented yet — falling back to headless");
            print_events(&mut rx).await;
        }

        let _ = coach_handle.await;
        Ok::<_, anyhow::Error>(())
    })?;

    Ok(())
}

async fn print_events(rx: &mut mpsc::Receiver<AppEvent>) {
    while let Some(event) = rx.recv().await {
        match serde_json::to_string(&event) {
            Ok(json) => println!("{json}"),
            Err(e) => warn!(error = %e, "could not serialize AppEvent"),
        }
        if matches!(event, AppEvent::Disconnected) {
            break;
        }
    }
}
