---
source: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer
date: 2026-12-08
---
# Apple developer documentation: AVSpeechSynthesizer, AVSpeechSynthesisVoice, NSSpeechSynthesizer

Read on 2026-12-08 through the documentation JSON endpoints (https://developer.apple.com/tutorials/data/documentation/<path>.json) for:
- avfaudio/avspeechsynthesizer
- avfaudio/avspeechsynthesizer/write(_:tobuffercallback:)
- avfaudio/avspeechsynthesisvoice and avfaudio/avspeechsynthesisvoice/speechvoices()
- avfaudio/avspeechsynthesisvoicequality
- appkit/nsspeechsynthesizer

## AVSpeechSynthesizer
- Availability metadata: macOS 10.14+, Mac Catalyst 13.1+, iOS 7.0+. No deprecation.
- Abstract (verbatim): "An object that produces synthesized speech from text utterances and enables monitoring or controlling of ongoing speech."
- Overview (verbatim excerpts):
> To speak some text, create an AVSpeechUtterance instance that contains the text and pass it to speak(_:) on a speech synthesizer instance. You can optionally also retrieve an AVSpeechSynthesisVoice and set it on the utterance's voice property to have the speech synthesizer use that voice when speaking the utterance's text.
> The speech synthesizer maintains a queue of utterances that it speaks. ... If the synthesizer is speaking, the synthesizer adds utterances to a queue and speaks them in the order it receives them.
> After speech begins, you can use the synthesizer object to pause or stop speech.
> You can monitor the speech synthesizer by examining its isSpeaking and isPaused properties, or by setting a delegate that conforms to AVSpeechSynthesizerDelegate.
> [note] The system doesn't automatically retain the speech synthesizer, so you need to manually retain it until speech concludes.
- Members listed (abstracts verbatim): `pauseSpeaking(at:)`, `stopSpeaking(at:)`, `continueSpeaking()`; `availableVoicesDidChangeNotification` "A notification that indicates a change in available voices for speech synthesis."; `personalVoiceAuthorizationStatus` "Your app's authorization to use personal voices."; `requestPersonalVoiceAuthorization(completionHandler:)` "Prompts the user to authorize your app to use personal voices."; `write(_:toBufferCallback:toMarkerCallback:)` "Generates audio buffers and associated metadata for storage or further speech synthesis processing."

## write(_:toBufferCallback:)
- macOS 10.15+.
> Generates speech for the utterance and invokes the callback with the audio buffer.
> Call this method to receive audio buffers to store or further process synthesized speech.

## AVSpeechSynthesisVoice
- macOS 10.14+.
> The primary factors that distinguish a voice in speech synthesis are language, locale, and quality. ... The voice may optionally reflect a local variant of the language, such as Australian or South African English.
- `speechVoices()`: "Retrieves all available voices on the device." / "Use the language property to identify each voice by its language and locale."
- Members: `init(language:)` "Retrieves a voice for the BCP 47 code language code you specify."; `init(identifier:)`; `identifier`, `name`, `language`, `quality`, `gender`, `voiceTraits`.

## AVSpeechSynthesisVoiceQuality (macOS 10.14+)
- `.default`: "A basic quality voice that's available on the device by default."
- `.enhanced`: "An enhanced quality voice that you must download to use."
- `.premium`: "A premium quality voice that you must download to use."

## NSSpeechSynthesizer (AppKit)
- Availability metadata: macOS 10.3, deprecated at macOS 14.0.
- Deprecation summary (verbatim): "Use AVSpeechSynthesizer in AVFoundation instead"
