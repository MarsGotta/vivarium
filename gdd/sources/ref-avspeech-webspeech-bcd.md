---
source: https://github.com/mdn/browser-compat-data/blob/main/api/SpeechSynthesis.json
date: 2026-12-08
---
# MDN browser-compat-data: Web Speech API `speechSynthesis` (alternative to native AVSpeechSynthesizer from the webview)

Read raw JSON on 2026-12-08 (api/SpeechSynthesis.json last changed 2025-06-12; also api/SpeechSynthesisUtterance.json).
- `SpeechSynthesis` support: safari `version_added: "7"`; safari_ios "mirror"; webview_ios "mirror"; chrome "33"; webview_android `version_added: false`.
- Sub-features listed: cancel, getVoices, pause, paused, pending, resume, speak, speaking, voiceschanged_event.
- `SpeechSynthesisUtterance` boundary_event: safari `version_added: "7"`.
- BCD has no separate row for macOS WKWebView (the engine Tauri uses on macOS). Whether `speechSynthesis` and its voices behave in a Tauri WKWebView as in Safari is not documented here and must be tested.
