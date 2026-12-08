---
source: https://docs.rs/objc2-avf-audio/latest/objc2_avf_audio/struct.AVSpeechSynthesizer.html
date: 2026-12-08
---
# objc2 framework bindings: objc2-avf-audio (AVSpeechSynthesizer) and objc2-app-kit (NSSpellChecker)

Sources read on 2026-12-08: the docs.rs page above; https://docs.rs/objc2-app-kit/latest/objc2_app_kit/struct.NSSpellChecker.html; crates.io API for objc2, objc2-avf-audio, objc2-app-kit; GitHub API for madsmtm/objc2.

## Versions and licenses
- objc2-avf-audio 0.3.2 (2025-10-04), license `Zlib OR Apache-2.0 OR MIT`, ~7.7M downloads.
- objc2-app-kit 0.3.2 (2025-10-04), license `Zlib OR Apache-2.0 OR MIT`, ~107M downloads (used by Tauri/tao/wry).
- objc2 core 0.6.5 (2026-10-05), license MIT.
- Repo madsmtm/objc2: not archived, last push 2026-11-21, ~1.1k stars. Framework crates have had no release since 2025-10-04 (14 months at read time) while the core crate was released 2026-10-05.

## Coverage (docs.rs)
- AVSpeechSynthesizer: "Available on crate feature AVSpeechSynthesis only." Methods listed include `speakUtterance`, `stopSpeakingAtBoundary`, `usesApplicationAudioSession`, `writeUtterance_toBufferCallback`, `writeUtterance_toBufferCallback_toMarkerCallback`.
- NSSpellChecker: "Available on crate feature NSSpellChecker only." Methods listed include `sharedSpellChecker`, `uniqueSpellDocumentTag`, `availableLanguages`, `automaticallyIdentifiesLanguages`, `checkSpellingOfString_startingAt_language_wrap_inSpellDocumentWithTag_wordCount`, `checkString_range_types_options_inSpellDocumentWithTag_orthography_wordCount`, `requestCheckingOfString_range_types_options_inSpellDocumentWithTag_completionHandler`, `learnWord`, `setIgnoredWords_inSpellDocumentWithTag`.
- Most generated methods are `unsafe` and many AppKit APIs require the main thread (objc2 marks main-thread-only types with `MainThreadMarker`); this was not re-read on this date, treat as general objc2 knowledge to verify.
