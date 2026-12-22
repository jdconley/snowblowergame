#if DEBUG
import Foundation

/// `-record <take>` keeps a game's sound (Documents/<take>.f32, stereo at 44.1 kHz) and a list of what happened
/// when (<take>.txt), for cutting the App Store preview: `simctl recordVideo` records no sound.
final class Tape {
    private(set) var time = 0.0
    private let sound: FileHandle, notes: FileHandle

    init?() {
        guard let take = UserDefaults.standard.string(forKey: "record") else { return nil }
        let files = ["f32", "txt"].map { URL.documentsDirectory.appending(path: "\(take).\($0)") }
        files.forEach { FileManager.default.createFile(atPath: $0.path, contents: nil) }
        guard let sound = try? FileHandle(forWritingTo: files[0]), let notes = try? FileHandle(forWritingTo: files[1])
        else { return nil }
        (self.sound, self.notes) = (sound, notes)
    }

    func add(_ samples: Data, _ dt: Double) {
        try? sound.write(contentsOf: samples)
        time += dt
    }
    func note(_ text: String) {
        try? notes.write(contentsOf: Data("\(time.formatted(.number.precision(.fractionLength(2)).grouping(.never))) \(text)\n".utf8))
    }
}
#endif
