---
source: https://github.com/FluidInference/FluidAudio
date: 2026-12-08
---
# FluidAudio (Swift / Core ML), its Parakeet v3 Core ML model, and the fluidaudio-rs wrapper

Sources read on 2026-12-08:
- Repo README and `Package.swift` (main) via GitHub API.
- Model card: https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml (raw README + Hub API)
- Wrapper: https://github.com/FluidInference/fluidaudio-rs (README) and https://crates.io/api/v1/crates/fluidaudio-rs

## Status
- FluidAudio license: Apache-2.0 (README: "Apache 2.0 — see `LICENSE` for details."). Not archived; last push 2026-12-08; ~3.4k stars.
- Latest release v0.18.6 (2026-12-08); v0.18.5 (2026-11-29); v0.18.4 (2026-11-19). Pre-1.0: frequent releases.
- Package.swift: `swift-tools-version: 6.0`; `platforms: [.macOS(.v14), .iOS(.v17), ...]`.

## README excerpts (verbatim)
> FluidAudio is a Swift SDK for fully local, low-latency audio AI on Apple devices, with inference offloaded to the Apple Neural Engine (ANE), resulting in less memory and generally faster inference.

> **Automatic Speech Recognition (ASR)**: Parakeet TDT v3 (0.6b) and other TDT/CTC models for batch transcription supporting 25 European languages and Japanese, ... Parakeet EOU (120m) for streaming ASR with end-of-utterance detection (English only).

> By default, FluidAudio downloads models from HuggingFace. You can override this to use a mirror, local server, or air-gapped environment.

Other frameworks table:
> | **Rust / Tauri** | fluidaudio-rs | `cargo add fluidaudio-rs` |

Listed users include open-source Mac dictation apps using Parakeet v3 (e.g. Presspeech, VoiceTypr, Hex) and a Tauri app ("oats ... built with Tauri and Vue ... Uses FluidAudio on the Apple Neural Engine for macOS transcription").

## Core ML model card (FluidInference/parakeet-tdt-0.6b-v3-coreml)
- license: cc-by-4.0; base_model: nvidia/parakeet-tdt-0.6b-v3; createdAt 2025-08-17; lastModified 2026-08-19.
- Repo holds several encoder variants (Encoder ~445 MB, EncoderInt4 ~298 MB, Encoder_v2 ~594 MB, MelEncoder ~595 MB ...); total repo ~3.6 GB, but an app needs only one variant set.
> **Core ML**: Runs fully on‑device (ANE/CPU) on Apple Silicon.
> **Performance**: ~110× RTF on M4 Pro for batch ASR (1 min audio ≈ 0.5 s).
> **Privacy**: No network calls required once models are downloaded.
> **Batch transcription** of complete audio files on macOS/iOS.
> **Local dictation** and note‑taking apps where privacy and latency matter.
> ## Supported Platforms - macOS 14+ (Apple Silicon recommended) - iOS 17+
> **Input audio**: 16 kHz, mono, Float32 PCM in range [-1, 1]
> **Limitations** - Primary coverage is European languages; performance may degrade for non‑European languages.

## fluidaudio-rs (Rust bindings)
- crates.io: 0.14.8 (2026-10-27), license MIT; ~2.1k downloads total. GitHub repo: 23 stars, last push 2026-11-11, GitHub shows no SPDX license detected.
- README:
> Rust bindings for FluidAudio - a Swift library for ASR, VAD, Speaker Diarization, and TTS on Apple platforms.
> ## Requirements - macOS 14+ or iOS 17+ ... Swift 5.10+
> // Initialize ASR (downloads models on first run)
> audio.init_asr()?;
> Streaming ASR uses **99.5% less memory** than regular ASR by processing audio in chunks
