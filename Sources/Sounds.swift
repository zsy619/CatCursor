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

    private let queue = DispatchQueue(label: "sounds", qos: .userInteractive)
    private var players: [String: [AVAudioPlayer]] = [:]

    func play(_ a: Act, _ animal: Animal, volume: Double) {
        let clamped = max(0, min(1, volume))
        guard clamped > 0.001, let n = Self.name(a, animal) else { return }
        queue.async { _ = self.start(n, Float(clamped)) }
    }
    /// For the tests: loads and plays every sound silently, and returns the ones that failed.
    func broken() -> [String] { queue.sync { Self.names.filter { !start($0, 0) } } }

    /// Bundled apps keep sounds in Resources/Sounds. A raw binary can still
    /// find the project's Sounds folder beside the executable or in the working directory.
    private static func url(_ n: String) -> URL? {
        if let u = Bundle.main.url(forResource: n, withExtension: "wav", subdirectory: "Sounds") { return u }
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
        guard let l = players[n], let p = l.first(where: { !$0.isPlaying }) ?? l.first else { return false }
        if p.isPlaying { if l.count == 1, p.currentTime < 0.45 { return true }; p.currentTime = 0 }
        p.volume = volume
        return p.play()
    }
}
