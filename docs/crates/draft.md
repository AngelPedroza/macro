# `macro-draft`

ONNX draft-model adapter. Implements [`macro_domain::ports::DraftModel`] using the [`ort`](https://github.com/pykeio/ort) ONNX Runtime bindings.

## Status

- **M0 (current)**: stub. `OnnxDraftModel::predict` returns `DraftError::NotLoaded`.
- **M1**: real impl. Loads `models/draft_v0.onnx` produced by the Python pipeline.

## What this crate does (target)

1. Load an ONNX model file at construction time.
2. Load a feature-schema JSON (column order) so the Rust side builds the feature vector identically to Python.
3. On `predict(state)`:
   - Build the feature vector from the `ChampSelectState`.
   - Run `ort::Session::run` with the vector.
   - Return `DraftScores { scores: BTreeMap<u32, f32> }`.

## Why ONNX (and not `candle` or pure Rust)

- We train in Python (`scikit-learn` for v0, `lightgbm` for v1). Both export to ONNX cleanly via `skl2onnx` and `onnxmltools`.
- `ort` is the most mature Rust ONNX runtime. Stable bindings to the official Microsoft ONNX Runtime.
- `candle` is improving but doesn't load gradient-boosted-tree models conveniently.

## Why predict is synchronous

ONNX inference is CPU-bound and fast (<5 ms on the v0 logistic model). Wrapping it in `async` would just be ceremony. The Coach calls into this via `tokio::task::spawn_blocking` from the async path.

## Layout (target by end of M1)

```
crates/draft/
├── Cargo.toml
└── src/
    ├── lib.rs           ← re-exports
    ├── model.rs         ← OnnxDraftModel: implements DraftModel
    ├── features.rs      ← feature-vector builder
    └── schema.rs        ← feature-schema loader (JSON)
```

`models/` directory holds `draft_v0.onnx`, `draft_v1.onnx`, `feature_schema.json`. Gitignored; the Python pipeline produces them.

## Feature schema (sketch)

```json
{
  "version": 1,
  "columns": [
    "blue_champ_1",
    "blue_champ_2",
    ...
    "red_champ_1",
    ...
    "patch_14_8",
    "patch_14_9",
    "patch_14_10"
  ]
}
```

Rust reads this on startup, fails fast if `model.input_names` don't line up.

## Adapter-native errors

```rust
pub enum DraftError {
    NotLoaded,       // M0 stub variant
    Onnx(String),    // wraps ort::Error in M1
    Features(String),// feature-vector build failure
}
```

Maps into `DomainError::Draft(_)`.

## Parity tests (M1)

Critical: Rust predictions must match Python predictions within 1e-5 absolute tolerance.

- Python script `pipeline/parity_check.py` exports 100 fixture inputs + expected outputs to `crates/draft/tests/fixtures/parity.json`.
- Rust test `cargo test -p macro-draft -- parity` loads the same model + fixtures, asserts elementwise.

If parity fails, **don't** "fix" the Rust side — fix the feature-vector code. Drift here is a bug, not an acceptable approximation.

## How to add a new feature to the model

1. Add the column to the Python feature builder.
2. Re-export `feature_schema.json`.
3. Add the matching field to `features.rs`.
4. Re-run parity tests.
5. Update [`../crates/draft.md`](./draft.md) — note the new feature.
6. Bump `feature_schema.version`.

## Related docs

- [`domain.md`](./domain.md) — `DraftModel` port + `ChampSelectState` + `DraftScores`.
- [`../glossary.md`](../glossary.md) — `ONNX`, `Patch`, `Side`, `Role`.
- `pipeline/README.md` (lands M1) — Python training pipeline.
