---
source: https://github.com/brenogonzaga/tauri-plugin-tts
date: 2026-12-08
---
# tauri-plugin-tts (community plugin) and the `tts` crate it uses on desktop

Sources read on 2026-12-08: plugin README and Cargo.toml (GitHub API), https://crates.io/api/v1/crates/tauri-plugin-tts, https://github.com/ndarilek/tts-rs README, https://crates.io/api/v1/crates/tts.

## tauri-plugin-tts
- crates.io 0.2.1 (2026-09-08), license MIT, ~26k downloads. GitHub: 22 stars, last push 2026-09-08, single maintainer. Not an official tauri-apps plugin.
- Cargo.toml: `tauri = { version = "2.10.3" }`; desktop dependency `[target.'cfg(not(any(target_os = "android", target_os = "ios")))'.dependencies] tts = "0.26"`.
- README (verbatim):
> Native Text-to-Speech for Tauri 2.x, delegating to the OS synthesiser: WinRT (Windows), AVSpeechSynthesizer (macOS/iOS), speech-dispatcher (Linux), TextToSpeech (Android).
> | Desktop | `speech:start`, `speech:finish`, `speech:cancel` |
> | | Windows | macOS | Linux | iOS | Android |
> | Engine | WinRT | AVSpeechSynthesizer | speech-dispatcher | AVSpeechSynthesizer | TextToSpeech |
> | Pause / resume | — | — | — | ✅ | — |
> | `speech:error` event | — | — | — | ✅ | ✅ |
> | `getVoices(language?)` | `Voice[]` | `Voice` is `{ id, name, language }`; filter is a locale prefix |
- Consequence read from the table: on macOS desktop there is no pause/resume, no error event and no word-boundary/range event exposed.

## tts (tts-rs)
- crates.io 0.26.3 released 2024-07-06 (license MIT); GitHub repo last push 2026-08-11, 20 open issues. No crates.io release for ~29 months at read time.
- README (verbatim): "macOS/iOS/tvOS/watchOS/visionOS via AVFoundation (macOS 10.14 and above)".
