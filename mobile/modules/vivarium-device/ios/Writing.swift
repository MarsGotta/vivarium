// What is said in a recording, written by the speech recognition of the device and nowhere else: a language the device cannot
// recognise by itself is not written at all.
import Speech

final class Writing: NSObject, SFSpeechRecognitionTaskDelegate {
  private var lines: [[String: Any]] = []
  private var done: (([[String: Any]]?) -> Void)?
  private var recognizer: SFSpeechRecognizer?
  private var task: SFSpeechRecognitionTask?

  // Answers the lines with the second each begins at, or nil when this device cannot write them.
  func write(_ path: String, _ language: String, done: @escaping ([[String: Any]]?) -> Void) {
    guard
      SFSpeechRecognizer.authorizationStatus() == .authorized,
      let recognizer = SFSpeechRecognizer(locale: Locale(identifier: language)),
      recognizer.supportsOnDeviceRecognition
    else { return done(nil) }
    let request = SFSpeechURLRecognitionRequest(url: URL(fileURLWithPath: path))
    request.requiresOnDeviceRecognition = true
    request.shouldReportPartialResults = false
    request.addsPunctuation = true
    self.done = done
    self.recognizer = recognizer
    task = recognizer.recognitionTask(with: request, delegate: self)
  }

  // A file is recognised one stretch of speech at a time: each is a line.
  func speechRecognitionTask(_ task: SFSpeechRecognitionTask, didFinishRecognition result: SFSpeechRecognitionResult) {
    let said = result.bestTranscription
    if said.formattedString.isEmpty { return }
    lines.append(["second": said.segments.first?.timestamp ?? 0, "text": said.formattedString])
  }

  func speechRecognitionTask(_ task: SFSpeechRecognitionTask, didFinishSuccessfully successfully: Bool) {
    done?(successfully || !lines.isEmpty ? lines : nil)
    done = nil
  }
}
