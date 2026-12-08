---
source: https://github.com/k2-fsa/sherpa-onnx
date: 2026-12-08
---
# sherpa-onnx (k2-fsa) repository, Rust crate and Parakeet v3 export

Sources read on 2026-12-08:
- GitHub API for the repo and releases (via `gh api repos/k2-fsa/sherpa-onnx`).
- crates.io API: https://crates.io/api/v1/crates/sherpa-onnx
- `sherpa-onnx/rust/sherpa-onnx-sys/Cargo.toml`, `.../build.rs`, `rust-api-examples/README.md`, `rust-api-examples/for-advanced-users.md`, `sherpa-onnx/csrc/provider.cc` (main branch).
- Docs page: https://k2-fsa.github.io/sherpa/onnx/pretrained_models/offline-transducer/nemo-transducer-models.html
- Hugging Face: https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8

## Status
- License: Apache-2.0. Not archived. Last push 2026-12-08. ~16.5k stars.
- Latest release: v2.0.3 (2026-11-22); v2.0.2 (2026-11-19). Major version 2.0.0 published to crates.io 2026-10-23.
- Rust crates (official, in-repo): `sherpa-onnx` 2.0.3 ("Safe Rust wrapper for sherpa-onnx speech recognition toolkit", Apache-2.0) and `sherpa-onnx-sys` 2.0.3 ("Raw FFI bindings to the sherpa-onnx C API", Apache-2.0).
- README (crates.io) lists Rust among 12 APIs and a "Tauri" framework row with macOS arm64 supported ("Pre-built Tauri demo apps").
- The older community crate `thewh1teagle/sherpa-rs` is archived on GitHub (last release v0.6.8, 2025-10-05).

## Build/linking behavior (verbatim, rust-api-examples/README.md)
> The default Rust setup uses **static** linking.
> The first build may download the matching sherpa-onnx native libraries for your platform automatically. This process is usually automatic and mostly invisible to the user.

for-advanced-users.md:
> If `SHERPA_ONNX_LIB_DIR` is not set, `sherpa-onnx-sys/build.rs` downloads a matching prebuilt `-lib` archive from GitHub releases and uses its `lib` directory automatically.
> If `SHERPA_ONNX_LIB_DIR` is set, the build script uses that directory and does not auto-download another archive.

build.rs facts: `RELEASE_BASE_URL = "https://github.com/k2-fsa/sherpa-onnx/releases/download"`; macOS aarch64 static archive name `sherpa-onnx-v{version}-osx-arm64-static-lib.tar.bz2`; static libs include `onnxruntime`; env vars `SHERPA_ONNX_LIB_DIR` and `SHERPA_ONNX_ARCHIVE_DIR` (offline archive dir). Cargo build-dependencies: `ureq`, `bzip2`, `tar`, `zip`.

## Execution providers (provider.cc)
`StringToProvider` accepts "cpu", "cuda", "coreml", "xnnpack", "nnapi", "trt", "directml", "spacemit", "openvino"; otherwise:
> SHERPA_ONNX_LOGE("Unsupported string: %s. Fallback to cpu", s.c_str());

## Parakeet v3 int8 export (docs page + HF)
- Model: `sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8`, "Converted from https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3", 25 European languages.
- Download: `https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8.tar.bz2`
- Sizes (docs): encoder.int8.onnx 622M, decoder.int8.onnx 12M, joiner.int8.onnx 6.1M, tokens.txt 92K. HF API total about 671 MB. HF license tag: cc-by-4.0 (lastModified 2026-11-07).
- Example (verbatim):
```
build/bin/sherpa-onnx-offline \
  --encoder=./sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/encoder.int8.onnx \
  --decoder=./sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/decoder.int8.onnx \
  --joiner=./sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/joiner.int8.onnx \
  --tokens=./sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/tokens.txt \
  --model-type=nemo_transducer \
  ./sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/test_wavs/en.wav
```
- The page's v3 section uses offline decoding; the near-real-time path shown is VAD plus "simulated streaming" (`sherpa-onnx-vad-microphone-simulated-streaming-asr`). The docs section does not state a maximum audio length and does not mention CoreML for this model (default printed config `provider="cpu"`).
- The Rust examples list includes `nemo_parakeet` ("Non-streaming ASR with Nemo Parakeet TDT transducer (English)") and `silero_vad_remove_silence`; no Rust example specific to the v3 multilingual model was listed.
