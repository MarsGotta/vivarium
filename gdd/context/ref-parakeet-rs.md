---
source: https://github.com/altunenes/parakeet-rs
date: 2026-12-08
---
# parakeet-rs (pure Rust wrapper over ONNX Runtime or burn), plus transcribe-rs

Sources read on 2026-12-08: parakeet-rs README and Cargo.toml (GitHub API), https://crates.io/api/v1/crates/parakeet-rs, transcribe-rs README (https://github.com/cjpais/transcribe-rs) and https://crates.io/api/v1/crates/transcribe-rs.

## parakeet-rs
- crates.io 0.4.4 (2026-10-31), license `MIT OR Apache-2.0`, ~233k downloads. GitHub: last push 2026-12-08, ~420 stars, single main maintainer.
- Cargo.toml: `ort = { version = "=2.0.0-rc.15", ... optional = true }` (pinned pre-release of the `ort` crate); feature `coreml = ["ort", "ort/coreml"]`; burn backend features `metal`, `wgpu`, `burn`, `apple-amx`.
- README model table (verbatim row):
> | TDT | Offline, auto language | 25 | parakeet-tdt-0.6b-v3 | `raw` |
- README notes (verbatim):
> - CTC and TDT take up to about 4 to 5 minutes of audio. For longer files use a streaming model, Multitalker TDT, or split it
> - Token timestamps: CTC, TDT
> Code: MIT OR Apache-2.0
> FYI: The Parakeet ONNX models (downloaded separately from HuggingFace) by NVIDIA. This library does not distribute the models.
- README also lists newer NVIDIA multilingual models it runs: `nemotron-3.5-asr-streaming-0.6b` ("Streaming", 40 languages, `set_target_lang("es-ES")`) and `nemotron-labs-unified-asr-0.6b` ("Offline + streaming", 25). Hub API on 2026-12-08: both are licensed `other` / `openmdw-1.1` (not CC BY 4.0); the 3.5 streaming model's language tags include `es`.

## transcribe-rs
- crates.io 0.3.12 (2026-10-02), license MIT, ~394k downloads; GitHub last push 2026-11-29.
> Multi-engine speech-to-text library for Rust. Supports Parakeet, Canary, Cohere, Moonshine, SenseVoice, GigaAM, Whisper, Whisperfile, and OpenAI.
> **Note:** 0.3.0 is a large migration. We believe correctness is preserved for all engines, but expect potential issues as this stabilizes.
> | `onnx` | Parakeet, Canary, Cohere, Moonshine, SenseVoice, GigaAM, GigaAM Multilingual-v2 (via ONNX Runtime) |
> | `ort-coreml` | Apple CoreML (macOS/iOS) |
