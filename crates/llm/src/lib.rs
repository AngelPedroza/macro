//! LLM adapter (llama.cpp sidecar over local HTTP). Stub in M0; real impl in M2.

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]
#![warn(missing_docs)]

use async_trait::async_trait;
use macro_domain::prelude::*;
use thiserror::Error;

/// Adapter-native error type for LLM calls.
#[derive(Debug, Error)]
pub enum LlmError {
    /// Sidecar process isn't running (M0 stub).
    #[error("llm sidecar not running (M0 stub)")]
    SidecarDown,
    /// Sidecar HTTP call failed.
    #[error("sidecar http error: {0}")]
    Http(String),
    /// Sidecar response could not be decoded.
    #[error("decode error: {0}")]
    Decode(String),
}

impl From<LlmError> for DomainError {
    fn from(e: LlmError) -> Self {
        DomainError::Llm(e.to_string())
    }
}

/// Llama.cpp sidecar-backed completion. M0 stub.
pub struct SidecarLlm;

impl SidecarLlm {
    /// Construct a stub. Real constructor will accept sidecar URL + model path + prompt template.
    pub fn new() -> Self {
        Self
    }
}

impl Default for SidecarLlm {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl LlmCompletion for SidecarLlm {
    async fn complete(&self, _req: CommentaryRequest) -> Result<Commentary, DomainError> {
        Err(LlmError::SidecarDown.into())
    }
}
