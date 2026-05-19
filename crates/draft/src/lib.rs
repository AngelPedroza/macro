//! Draft model adapter (ort/ONNX). Stub in M0; real impl in M1 once the
//! Python pipeline produces an ONNX model.

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]
#![warn(missing_docs)]

use macro_domain::prelude::*;
use macro_domain::domain::ChampSelectState;
use thiserror::Error;

/// Adapter-native error type for the draft model.
#[derive(Debug, Error)]
pub enum DraftError {
    /// Model is not loaded yet (M0 stub).
    #[error("draft model not loaded (M0 stub)")]
    NotLoaded,
    /// ONNX runtime failure.
    #[error("onnx error: {0}")]
    Onnx(String),
    /// Feature vector building failed.
    #[error("feature build error: {0}")]
    Features(String),
}

impl From<DraftError> for DomainError {
    fn from(e: DraftError) -> Self {
        DomainError::Draft(e.to_string())
    }
}

/// ONNX-backed draft model. M0 returns `NotLoaded` from `predict`.
pub struct OnnxDraftModel;

impl OnnxDraftModel {
    /// Construct a stub. Real constructor will accept a model path + feature schema path.
    pub fn new() -> Self {
        Self
    }
}

impl Default for OnnxDraftModel {
    fn default() -> Self {
        Self::new()
    }
}

impl DraftModel for OnnxDraftModel {
    fn predict(&self, _state: &ChampSelectState) -> Result<DraftScores, DomainError> {
        Err(DraftError::NotLoaded.into())
    }
}
