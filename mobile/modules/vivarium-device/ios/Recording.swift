// The sound of an interview, written to a file of the phone's own while it is recorded. It is plain sound in a CAF container,
// which stays readable when nothing closes it: a call, a full disk or a crash leaves what there is. It is packed for keeping
// once she finishes.
import AVFoundation

private let sound: [String: Any] = [
  AVFormatIDKey: kAudioFormatLinearPCM,
  AVSampleRateKey: 16000,
  AVNumberOfChannelsKey: 1,
  AVLinearPCMBitDepthKey: 16,
  AVLinearPCMIsFloatKey: false,
  AVLinearPCMIsBigEndianKey: false,
]

enum RecordingError: Error {
  case notStarted
  case notPacked
}

final class Recording {
  private let recorder: AVAudioRecorder

  init(path: String) throws {
    let session = AVAudioSession.sharedInstance()
    try session.setCategory(.record, mode: .default)
    try session.setActive(true)
    recorder = try AVAudioRecorder(url: URL(fileURLWithPath: path), settings: sound)
    recorder.isMeteringEnabled = true
    guard recorder.record() else { throw RecordingError.notStarted }
  }

  func pause() {
    recorder.pause()
  }

  func resume() -> Bool {
    try? AVAudioSession.sharedInstance().setActive(true)
    return recorder.record()
  }

  func stop() {
    recorder.stop()
    try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
  }

  // How long it has recorded, how loud it is now from 0 to 1, and whether it goes on: a call or a full disk stops it.
  func status() -> [String: Any] {
    recorder.updateMeters()
    let level = recorder.isRecording ? pow(10, Double(recorder.averagePower(forChannel: 0)) / 20) : 0
    return ["seconds": recorder.currentTime, "level": level, "recording": recorder.isRecording]
  }
}

// The recorded sound as an m4a, which is what the work keeps.
func pack(_ source: String, _ target: String) async throws {
  let asset = AVURLAsset(url: URL(fileURLWithPath: source))
  guard let export = AVAssetExportSession(asset: asset, presetName: AVAssetExportPresetAppleM4A) else {
    throw RecordingError.notPacked
  }
  try? FileManager.default.removeItem(atPath: target)
  export.outputURL = URL(fileURLWithPath: target)
  export.outputFileType = .m4a
  await export.export()
  guard export.status == .completed else { throw RecordingError.notPacked }
}
