---
source: https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3
date: 2026-12-08
---
# NVIDIA parakeet-tdt-0.6b-v3 model card (Hugging Face)

Read from the raw model card (https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3/raw/main/README.md) and the Hub API (https://huggingface.co/api/models/nvidia/parakeet-tdt-0.6b-v3) on 2026-12-08.

## Hub metadata (API)
- createdAt: 2025-08-04; lastModified: 2026-08-05 (card states "Release Date: Huggingface 08/14/2025").
- license tag: `cc-by-4.0`.
- languages tag: en, es, fr, de, bg, hr, cs, da, nl, et, fi, el, hu, it, lv, lt, mt, pl, pt, ro, sk, sl, sv, ru, uk.
- safetensors parameters: F32 627,057,286.
- Files include `model.safetensors`, `parakeet-tdt-0.6b-v3.nemo` (2,509,332,480 bytes, about 2.5 GB, FP32), `parakeet-tdt-0.6b-v3.q8_0.gguf`.
- No newer multilingual model named "parakeet" by NVIDIA was listed on the Hub on 2026-12-08 (search `author=nvidia&search=parakeet`, sorted by lastModified). Newest Parakeet-family entries: parakeet-unified-en-0.6b (English only, 2026-04), multitalker-parakeet-streaming-0.6b-v1 (English).

## Verbatim excerpts
Description:
> `parakeet-tdt-0.6b-v3` is a 600-million-parameter multilingual automatic speech recognition (ASR) model designed for high-throughput speech-to-text transcription. It extends the parakeet-tdt-0.6b-v2 model by expanding language support from English to 25 European languages. The model automatically detects the language of the audio and transcribes it without requiring additional prompting.

> **Supported Languages:** Bulgarian (**bg**), Croatian (**hr**), Czech (**cs**), Danish (**da**), Dutch (**nl**), English (**en**), Estonian (**et**), Finnish (**fi**), French (**fr**), German (**de**), Greek (**el**), Hungarian (**hu**), Italian (**it**), Latvian (**lv**), Lithuanian (**lt**), Maltese (**mt**), Polish (**pl**), Portuguese (**pt**), Romanian (**ro**), Slovak (**sk**), Slovenian (**sl**), Spanish (**es**), Swedish (**sv**), Russian (**ru**), Ukrainian (**uk**)

> This model is ready for commercial/non-commercial use.

Key features:
> * Automatic **punctuation** and **capitalization**
> * Accurate **word-level** and **segment-level** timestamps
> * **Long audio** transcription, supporting audio **up to 24 minutes** long with full attention (on A100 80GB) or up to 3 hours with local attention.
> * Released under a **permissive CC BY 4.0 license**

License:
> GOVERNING TERMS: Use of this model is governed by the [CC-BY-4.0](https://creativecommons.org/licenses/by/4.0/legalcode.en) license.

Input / output:
> **Input Type(s):** 16kHz Audio
> **Input Format(s):** `.wav` and `.flac` audio formats
> **Other Properties Related to Input:** Monochannel audio
> **Other Properties Related to Output:** Punctuations and Capitalizations included.

Software integration (official support matrix):
> **Runtime Engine(s):** NeMo 2.4
> **Supported Hardware Microarchitecture Compatibility:** NVIDIA Ampere, NVIDIA Blackwell, NVIDIA Hopper, NVIDIA Volta
> **[Preferred/Supported] Operating System(s):** Linux

Streaming: the card offers streaming only through a NeMo chunked-inference script:
> To use parakeet models in streaming mode use this script ... `chunk_secs=2` ... `right_context_secs=2.0` ... `left_context_secs=10.0`

Long-form: `asr_model.change_attention_model(self_attention_model="rel_pos_local_attn", att_context_size=[256, 256])`.

## Spanish accuracy reported on the card (WER, unverified by the Hub)
- FLEURS es_419: 3.45
- Multilingual LibriSpeech spanish: 4.39
- CoVoST2 es: 3.41
- Card note: "ASR WER comparison across different models. This does not include Punctuation and Capitalisation errors."

## Observations (not from the card text)
- Apple Silicon / macOS is not in NVIDIA's supported OS/hardware list; all Mac runtimes are third-party conversions (see ref-sherpa-onnx.md, ref-fluidaudio.md, ref-mlx-parakeet.md, ref-parakeet-rs.md).
- The card offers no option to force a language; auto-detection is the only documented mode.
