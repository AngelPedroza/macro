//! `LlmCompletion` port — generates short natural-language coaching prose.

use async_trait::async_trait;

use crate::domain::{Commentary, CommentaryRequest, DomainError};

/// Sidecar-backed (or otherwise) text completion provider.
///
/// Implementations should be cancellation-safe: dropping the future cancels
/// the in-flight request without corrupting the underlying connection.
#[async_trait]
pub trait LlmCompletion: Send + Sync {
    /// Produce a 2-3 sentence explanation of the supplied recommendation set.
    async fn complete(&self, req: CommentaryRequest) -> Result<Commentary, DomainError>;
}
