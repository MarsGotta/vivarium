---
source: https://github.com/senstella/parakeet-mlx
date: 2026-12-08
---
# parakeet-mlx (Python, Apple MLX)

Sources read on 2026-12-08: repo README (GitHub API), repo metadata, PyPI JSON (https://pypi.org/pypi/parakeet-mlx/json), Hub API for https://huggingface.co/mlx-community/parakeet-tdt-0.6b-v3.

## Status
- License: Apache-2.0 (GitHub and PyPI `license_expression`). Not archived; last push 2026-11-28; ~1k stars.
- PyPI latest 0.8.0 (2026-11-28); 0.7.0 (2026-11-04); 0.6.0 (2026-11-02). `requires_python >=3.10`.
- Default weights `mlx-community/parakeet-tdt-0.6b-v3`: license cc-by-4.0, single `model.safetensors` ~2.5 GB (not quantized).

## README excerpts (verbatim)
> An implementation of the Parakeet models - Nvidia's ASR(Automatic Speech Recognition) models - for Apple Silicon using MLX.
> Make sure you have `ffmpeg` installed on your system first, otherwise CLI won't work properly.
> `--model` (default: `mlx-community/parakeet-tdt-0.6b-v3`, env: `PARAKEET_MODEL`)
> `--chunk-duration` (default: 120 seconds, env: `PARAKEET_CHUNK_DURATION`) - Chunking duration in seconds for long audio, `0` to disable chunking

Installation is `uv add parakeet-mlx` / `pip install parakeet-mlx`: there is no Rust or C API; use from Tauri means shipping or requiring a Python 3.10+ runtime (sidecar) plus ffmpeg for the CLI.
