//! Storage ports — settings persistence + champion catalog lookup.

use async_trait::async_trait;

use crate::domain::{ChampId, Champion, DdragonVersion, DomainError, Settings};

/// Read/write the user's persisted settings.
#[async_trait]
pub trait SettingsStore: Send + Sync {
    /// Load settings. Implementations must return [`Settings::default`] on
    /// "file missing" rather than an error — first-launch is expected.
    async fn load(&self) -> Result<Settings, DomainError>;

    /// Persist settings atomically (write-tmp + rename).
    async fn save(&self, settings: &Settings) -> Result<(), DomainError>;
}

/// Lookup champion metadata from Data Dragon (or its cache).
#[async_trait]
pub trait ChampionCatalog: Send + Sync {
    /// Every champion in the current patch.
    async fn all(&self) -> Result<Vec<Champion>, DomainError>;

    /// One champion by id. `Ok(None)` if the id is unknown.
    async fn by_id(&self, id: ChampId) -> Result<Option<Champion>, DomainError>;

    /// The Data Dragon version this catalog is serving.
    async fn current_version(&self) -> Result<DdragonVersion, DomainError>;
}
