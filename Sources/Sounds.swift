import AVFoundation

/// Short sounds for what the cat does. Uses real bundled WAV files in Resources/Sounds/.
final class Sounds {
    static let shared = Sounds()
    static let names = ["tap", "tap2", "roll", "purr", "fall"] + Animal.allCases.map { "voice-\($0.rawValue)" }

    static func name(_ a: Act, _ animal: Animal) -> String? {
        switch a {
        case .leftPaw, .bothPaws, .dig: return "tap"
        case .rightPaw: return "tap2"
        case .roll, .scrollStretch: return "roll"
        case .purr, .shakeGently: return "purr"
        case .fall, .shakeHard: return "fall"
        case .meow: return "voice-\(animal.rawValue)"
        default: return nil
        }
    }

    private let queue = DispatchQueue(label: "sounds", qos: .utility)
    private var players: [String: [AVAudioPlayer]] = [:]
    /// The sounds every character uses. The per-character voices are loaded
    /// on first use instead, because there are dozens of them and decoding
    /// all of them at launch held tens of megabytes of audio in memory.
    static let shared5 = ["tap", "tap2", "roll", "purr", "fall"]

    /// Loads the sounds before they are needed.
    ///
    /// The first time a sound plays, the file has to be read from the bundle
    /// and decoded, and that takes long enough to be heard as a delay on
    /// the very first click. So the sounds the pet starts with are loaded on
    /// a background queue, and by the time the pet reacts the player is
    /// ready.
    ///
    /// A sound that cannot be loaded is simply left out: the pet still
    /// works, it just makes no noise.
    static func preload(_ voice: Animal? = nil) {
        let wanted = shared5 + (voice.map { ["voice-\($0.rawValue)"] } ?? [])
        Sounds.shared.queue.async {
            for n in wanted { _ = Sounds.shared.start(n, 0) }
        }
    }

    func play(_ a: Act, _ animal: Animal, volume: Double) {
        let clamped = max(0, min(1, volume))
        guard clamped > 0.001, let n = Self.name(a, animal) else { return }
        queue.async { _ = self.start(n, Float(clamped)) }
    }
    /// For the tests: loads and plays every sound silently, and returns the ones that failed.
    func broken() -> [String] { queue.sync { Self.names.filter { !start($0, 0) } } }

    /// Bundled apps keep sounds in Resources/Sounds. A raw binary run during
    /// development can still point at the project's Sounds folder, but only
    /// when `CATCURSOR_DEV_SOUNDS` is set: falling back silently could hide
    /// a sound that was left out of the bundle.
    private static func url(_ n: String) -> URL? {
        if let u = Bundle.main.url(forResource: n, withExtension: "wav", subdirectory: "Sounds") { return u }
        guard ProcessInfo.processInfo.environment["CATCURSOR_DEV_SOUNDS"] != nil else { return nil }
        let name = "\(n).wav"
        let exe = URL(fileURLWithPath: CommandLine.arguments[0]).standardizedFileURL.deletingLastPathComponent()
        let candidates = [
            exe.appendingPathComponent("Sounds/\(name)"),
            exe.deletingLastPathComponent().appendingPathComponent("Sounds/\(name)"),
            URL(fileURLWithPath: FileManager.default.currentDirectoryPath).appendingPathComponent("Sounds/\(name)")
        ]
        return candidates.first { FileManager.default.fileExists(atPath: $0.path) }
    }

    private func start(_ n: String, _ volume: Float) -> Bool {
        if players[n] == nil {
            guard let u = Self.url(n) else { return false }
            players[n] = (0..<(n.hasPrefix("tap") ? 4 : 1)).compactMap { _ in try? AVAudioPlayer(contentsOf: u) }
        }
        guard let l = players[n] else { return false }
        // Take a free player if there is one. When every player is busy the
        // sound is dropped rather than cutting off one that is still going:
        // a repeated tap should not click or restart mid-sound. A sound with
        // a single player (the voices) restarts only once it has been
        // playing long enough that it reads as a new action.
        if let p = l.first(where: { !$0.isPlaying }) {
            p.volume = volume
            return p.play()
        }
        if l.count == 1, let p = l.first {
            if p.currentTime < 0.45 { return true }
            p.currentTime = 0
            p.volume = volume
            return p.play()
        }
        return true
    }
}
