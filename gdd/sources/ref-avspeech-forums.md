---
source: https://developer.apple.com/forums/thread/769442
date: 2026-12-08
---
# Apple Developer Forums reports on AVSpeechSynthesizer on macOS (anecdotal, not official documentation)

## Thread 769442 "AVSpeechSynthesizer - just not working on 15.1.1" (opened Nov 2024)
- Original post: "I get no speech output and this log output." Log includes "Error reading languages in for local resources."
- Apple engineer reply (Dec 2024), verbatim: "Our engineering teams need to investigate this issue, as resolution may involve changes to Apple's software. I'd greatly appreciate it if you could open a bug report, include a sysdiagnose, and post the FB number here once you do."
- Later replies: same problem on macOS 15.3 beta (identical code works on iOS); "just not working on macOS 15.2" (Jan 2025).
- No workaround reported in the thread.

## Thread 758460 (https://developer.apple.com/forums/thread/758460), opened Jun 2024
- Title: "API to get AVSpeechSynthesisVoice that are available to download (via Settings.app) but not yet downloaded to a device"
- Verbatim: "There appears to be no API for the app to know if there are enhanced or premium voices available to download (via Settings.app) but not yet downloaded to a device."
- Verbatim: "The only API I could find is AVSpeechSynthesisVoice.speechVoices() which returns all available voices on the device, but not a full list of voices available via download."
- The accepted answer's content was not visible on the fetched page.

## Not opened in full (seen only as search results on 2026-12-08)
- https://developer.apple.com/forums/thread/678287 and /683471: reports that `write` and delegate callbacks did not fire on Catalina / Big Sur.
- https://developer.apple.com/forums/thread/717207: premium voice silent in a macOS 13 beta.
These are listed for follow-up only; no claims in the findings rely on them.
