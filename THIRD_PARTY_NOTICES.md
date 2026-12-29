# Third-party notices

Vivarium is distributed under the Apache-2.0 license (see `LICENSE`). The app ships with, or offers to download, the third-party works below. The agent skills under `.agents/skills/` are not part of the app; their notices are in `.agents/THIRD_PARTY_NOTICES.md`.

## Dictation model: NVIDIA Parakeet TDT 0.6B v3 (CC BY 4.0)

Dictation recognizes speech on the author's Mac with a model the author downloads when they ask. The model is not part of the app's files.

- Model: [Parakeet TDT 0.6B v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3), by NVIDIA.
- License: [Creative Commons Attribution 4.0 International (CC BY 4.0)](https://creativecommons.org/licenses/by/4.0/).
- Modification: the app downloads the int8-quantized ONNX export that sherpa-onnx publishes, [sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8](https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8), not the original checkpoint. It is a modified version of NVIDIA's model. Neither NVIDIA nor the publisher of the export endorses Vivarium.
- The download is pinned to one revision of that repository, and every file is checked against its SHA-256 when it arrives and again before the first dictation of each run.

The app shows this attribution on the dictation card once the model is downloaded.

## Statically linked into the app

The Rust crate `sherpa-onnx` (Apache-2.0) links the prebuilt libraries of [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) into the app's binary. They include:

- sherpa-onnx, Copyright the k2-fsa authors, Apache-2.0.
- [ONNX Runtime](https://github.com/microsoft/onnxruntime), Copyright (c) Microsoft Corporation, MIT License.
- The Kaldi-derived libraries (kaldi-native-fbank, kaldi-native-io, kaldi-decoder, kaldifst) and OpenFst, Apache-2.0.
- KISS FFT, BSD-3-Clause, and utf8proc, MIT License.

The full texts of ONNX Runtime's own notices, utf8proc and KISS FFT are in `release/licenses/`.

The MIT License of ONNX Runtime requires its copyright notice and permission notice to travel with copies of the software:

```text
MIT License

Copyright (c) Microsoft Corporation

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## libgit2, in the iPhone and iPad app

The phone and tablet app keeps its versions with [libgit2](https://libgit2.org), Copyright the libgit2 contributors, built from the source inside the Rust crate `libgit2-sys` and linked into the app, through the crate `git2` (both crates MIT or Apache-2.0). libgit2 itself is licensed under the GNU General Public License version 2 **with a linking exception**, which allows linking the compiled library into a program under another license; a change to libgit2's own files stays under the GPL. Vivarium does not change them. The full text is the `COPYING` file of [libgit2](https://github.com/libgit2/libgit2/blob/main/COPYING). The desktop app does not include it: it runs the computer's `git`.

## Rust crates

Every crate in the app's dependency tree is checked against the licenses allowed in `gdd/checks/deny-app.toml` (permissive licenses and file-level MPL-2.0). A crate under any other license fails the form gate until someone has read it.

## Known risk: the prebuilt ONNX Runtime archive is not pinned by hash

`sherpa-onnx-sys`'s build script downloads a prebuilt archive of the sherpa-onnx libraries (ONNX Runtime included) from the project's GitHub releases over HTTPS, at the release tag that matches the crate's version, and does not verify a digest. The crate lets a build use an archive from a local folder (`SHERPA_ONNX_ARCHIVE_DIR`) instead, but it does not check that archive either. Until a build step downloads the archive, compares its SHA-256 with a value kept in this repository and then points `SHERPA_ONNX_ARCHIVE_DIR` at it, the integrity of that archive rests on GitHub's release hosting and TLS. Release builds are made by the author from `main` on their own Mac.

## Fonts: Literata and Inter (SIL Open Font License 1.1)

Both apps draw prose in [Literata](https://github.com/googlefonts/literata), Copyright 2017 The Literata Project Authors, licensed under the [SIL Open Font License 1.1](https://openfontlicense.org). The desktop app ships the variable font through `@fontsource-variable/literata`; the phone and tablet app carries faces cut from that same font (`mobile/scripts/literata.py`), with its license beside them in `mobile/assets/fonts/OFL.txt`. The desktop app draws its interface in [Inter](https://github.com/rsms/inter), Copyright 2016 The Inter Project Authors, under the same license, through `@fontsource-variable/inter`; the phone and tablet app uses the system font there.

## Full texts

The app people download carries the full text of every license it needs, of these works, of each package of the interface and of each Rust crate, in `Vivarium.app/Contents/Resources/LICENSES.txt`. `release/licenses.mjs` gathers it when a version is built.
