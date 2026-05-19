//! Port traits — the hexagonal boundary. Adapter crates implement these; the
//! Coach orchestrator and any UI talks only to these traits.
//!
//! Every port returns [`DomainError`] (or a future that resolves to one), so
//! Coach + UI never depend on adapter-specific error types.

mod draft;
mod lcu;
mod llm;
mod riot;
mod storage;

pub use draft::DraftModel;
pub use lcu::LcuEventStream;
pub use llm::LlmCompletion;
pub use riot::RiotApi;
pub use storage::{ChampionCatalog, SettingsStore};
