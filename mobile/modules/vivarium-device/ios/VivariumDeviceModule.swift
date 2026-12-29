// What the app asks of the device with what iOS brings: the words of a PDF, and an interview recorded and written on it.
import AVFoundation
import ExpoModulesCore
import PDFKit
import Speech
import UIKit

// The most pages of a PDF that are read, as the engine keeps them.
private let mostPages = 2000

public class VivariumDeviceModule: Module {
  private var recording: Recording?

  public func definition() -> ModuleDefinition {
    Name("VivariumDevice")

    // The text of each page, and nothing else of the file; nil when it cannot be read or asks for a password.
    AsyncFunction("pdfPages") { (path: String) -> [String]? in
      guard let document = PDFDocument(url: URL(fileURLWithPath: path)), !document.isLocked else { return nil }
      return (0..<min(document.pageCount, mostPages)).map { document.page(at: $0)?.string ?? "" }
    }

    // Puts on the clipboard what she asked to have copied.
    Function("copy") { (words: String) in
      UIPasteboard.general.string = words
    }

    AsyncFunction("askMicrophone") { (promise: Promise) in
      AVAudioSession.sharedInstance().requestRecordPermission { promise.resolve($0) }
    }

    AsyncFunction("askSpeech") { (promise: Promise) in
      SFSpeechRecognizer.requestAuthorization { promise.resolve($0 == .authorized) }
    }

    AsyncFunction("start") { (path: String) in
      self.recording?.stop()
      self.recording = try Recording(path: path)
    }

    Function("pause") { self.recording?.pause() }

    Function("resume") { () -> Bool in self.recording?.resume() ?? false }

    Function("status") { () -> [String: Any]? in self.recording?.status() }

    Function("stop") {
      self.recording?.stop()
      self.recording = nil
    }

    AsyncFunction("pack") { (source: String, target: String) async throws in
      try await pack(source, target)
    }

    AsyncFunction("transcribe") { (path: String, language: String, promise: Promise) in
      let writing = Writing()
      writing.write(path, language) { lines in
        withExtendedLifetime(writing) { promise.resolve(lines) }
      }
    }
  }
}
