# `macro-llm`

LLM commentary adapter. Implements [`macro_domain::ports::LlmCompletion`] by talking to a [`llama.cpp`](https://github.com/ggerganov/llama.cpp) **sidecar** process over local HTTP (OpenAI-compatible API).

## Status

- **M0 (current)**: stub. `SidecarLlm::complete` returns `LlmError::SidecarDown`.
- **M2**: real impl. Spawns `llama-server`, downloads Qwen 2.5 7B Q4_K_M on first launch.

## Why sidecar (and not the `llama-cpp-2` FFI crate)

Plan-level decision; see `project_macro_stack.md` in memory if you're curious about the trade-off.

- **Swap flexibility**: any GGUF-compatible model can be loaded by changing a command-line flag, no Rust recompile.
- **Build simplicity**: `llama.cpp` has its own CMake build that is sensitive to Apple Silicon toolchain quirks. Building it as an external binary keeps that pain out of `cargo build`.
- **Process isolation**: if the model crashes (rare but real), it doesn't take our app down.

Future option: collapse the sidecar into the binary via `llama-cpp-2` if startup latency becomes a problem.

## What this crate does (target)

1. **Manage the sidecar lifecycle**: spawn `bin/llama-server -m <path> -c 4096 --port 8721 --host 127.0.0.1 -ngl 99` on app start. Health-check `GET /health`. SIGTERM-then-SIGKILL on `Drop`. Write a PID file at `~/Library/Application Support/Macro/llama.pid`; kill stale PIDs on startup.
2. **Download the model**: stream Qwen 2.5 7B Q4_K_M (~4.6 GB) from Hugging Face to `~/Library/Application Support/Macro/models/qwen2.5-7b-q4km.gguf` on first launch. Verify SHA256 against a pinned hash.
3. **Render prompts**: system message at `crates/llm/prompts/coach_system.txt`, user template fed structured JSON (your_role, your_pool, ally_picks, enemy_picks, model_top3, model_probs).
4. **POST to the sidecar**: `POST http://127.0.0.1:8721/v1/chat/completions`, temperature 0.3, `max_tokens` 180. Non-streaming in M2; stream in M3 if first-token latency is too high.

## Layout (target by end of M2)

```
crates/llm/
├── Cargo.toml
├── prompts/
│   ├── coach_system.txt        ← system prompt + LoL glossary cues
│   └── coach_user.tera         ← Tera/handlebars template for the user message
├── src/
│   ├── lib.rs                  ← re-exports
│   ├── sidecar.rs              ← spawn/health/drop
│   ├── download.rs             ← model download with progress callback
│   ├── client.rs               ← reqwest HTTP client to the sidecar
│   └── completion.rs           ← SidecarLlm: implements LlmCompletion
└── tests/
    └── snapshot/
        └── prompts/            ← insta snapshots
```

## Sidecar process lifecycle

```
app start
  │
  ▼
Sidecar::spawn(model_path)
  │  ├── check PID file → kill stale process if running
  │  ├── fork llama-server
  │  ├── poll GET /health (max 30s)
  │  └── write new PID file
  │
  ▼
[serve requests]
  │
  ▼
Sidecar::drop()
  │  ├── SIGTERM
  │  ├── wait 3s
  │  ├── SIGKILL if still alive
  │  └── delete PID file
```

## Cancellation safety

`SidecarLlm::complete` must be cancellation-safe. If the Coach drops the future (because a new champ-select event arrived), the in-flight request must cancel without corrupting the connection. `reqwest`'s futures meet this — just don't hold a connection across `await` points outside the request.

## Adapter-native errors

```rust
pub enum LlmError {
    SidecarDown,       // M0 stub variant
    Http(String),      // reqwest failures (in M2)
    Decode(String),    // response-shape mismatch (in M2)
}
```

Maps into `DomainError::Llm(_)`.

## Latency budget

Total pipeline (LCU event → draft → LLM → UI) should land under 2 seconds. Draft inference is <5 ms; the LLM is the slow part.

Qwen 2.5 7B Q4_K_M on M-series Mac with Metal backend: ~20-40 tokens/sec. At 180 max tokens, completions land in 4-9 seconds without streaming — too slow.

Mitigations:
- Keep prompts short (under 200 tokens of system + 100 of user).
- Cap `max_tokens` to 120 once we measure real outputs.
- Switch to streaming completions in M3 if first-token latency > 600 ms.
- Show recommendations to the UI **before** waiting for the LLM (already designed: `RecommendationReady` is emitted before `CommentaryReady`).

## Prompt design (M2 draft)

System prompt establishes role + glossary. User prompt is structured JSON describing the draft + recommendations. Output: 2–3 sentences of plain coaching prose, no Markdown, no lists, no preamble.

`insta` snapshot tests pin the rendered prompt so prompt edits show up clearly in diffs.

## How to swap the model

1. Pick a GGUF-compatible model (Llama 3.1 8B, Mistral 7B, Qwen 2.5 14B if you have RAM).
2. Update the download URL + SHA256 in `download.rs`.
3. Update the prompt if the new model is more or less verbose.
4. No Rust code changes beyond the constants. That's the sidecar dividend.

## Related docs

- [`domain.md`](./domain.md) — `LlmCompletion` port + `CommentaryRequest` + `Commentary`.
- [`../glossary.md`](../glossary.md) — `Sidecar`.
- [`../architecture/overview.md`](../architecture/overview.md) — where Coach calls into this.
