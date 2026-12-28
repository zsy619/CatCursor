import Foundation

/// Checks that no colour is hardcoded in the interface's own source.
///
/// The palette lives in one place, but the interface also draws by hand:
/// the sandbox stage, the mock window, the thumbnail borders. A colour
/// typed straight into one of those places does not follow the theme, and
/// the result is a white title bar sitting in the middle of a dark
/// interface.
///
/// The check reads the sources and reports every literal colour that is
/// not one of the palette's own values, so the hand-drawn parts have to
/// take their colours from the palette like everything else.
///
/// The pet's own drawings are not covered: a puff of dust or a puddle is
/// part of the character, not part of the interface, and those colours are
/// meant to stay the same in both themes.
enum UIColorCheck {
    /// A literal colour found in a source file.
    struct Literal {
        let file: String
        let line: Int
        let hex: String
        let text: String
    }

    /// The colours that are allowed to appear literally, because they are
    /// not part of the theme: the bones of the skeleton, the ball of wool,
    /// and the traffic lights of the mock window. They carry meaning rather
    /// than belonging to the theme, so they do not follow it.
    static let allowed: Set<String> = Palette.Semantic.all

    /// Finds every six-digit hex colour in the interface's sources.
    static func literals(in source: String, file: String) -> [Literal] {
        var out: [Literal] = []
        let lines = source.split(separator: "\n", omittingEmptySubsequences: false)
        for (i, line) in lines.enumerated() {
            // A hex colour inside a string literal. The pattern deliberately
            // requires the quotes, so a number in the source is not mistaken
            // for a colour.
            var rest = Substring(line)
            while let q = rest.firstIndex(of: "\""), let end = rest[rest.index(after: q)...].firstIndex(of: "\"") {
                let body = rest[rest.index(after: q)..<end]
                let hexes = matches(body)
                for h in hexes {
                    out.append(Literal(file: file, line: i + 1, hex: h, text: String(body)))
                }
                rest = rest[end...]
            }
        }
        return out
    }

    /// The hex strings inside one piece of text.
    private static func matches(_ s: Substring) -> [String] {
        var out: [String] = []
        let hex = CharacterSet(charactersIn: "0123456789ABCDEFabcdef")
        var i = s.startIndex
        while i < s.endIndex {
            let rest = s[i...]
            if let r = rest.range(of: "[0-9A-Fa-f]{6}", options: .regularExpression) {
                let v = String(rest[r])
                // Only count it if it is a whole word, so a longer number is
                // not read as a colour.
                let beforeOK = r.lowerBound == s.startIndex || !hex.contains(String(s[s.index(before: r.lowerBound)]).unicodeScalars.first!)
                let afterOK = r.upperBound == s.endIndex || !hex.contains(String(s[r.upperBound]).unicodeScalars.first!)
                if beforeOK && afterOK { out.append(v.uppercased()) }
                i = r.upperBound
            } else {
                i = s.index(after: i)
            }
        }
        return out
    }

    /// Runs the check.
    @discardableResult
    static func run() -> Bool {
        let root = FileManager.default.currentDirectoryPath
        let files = ["Sources/Studio.swift"]
        var bad: [Literal] = []
        for f in files {
            guard let s = try? String(contentsOfFile: "\(root)/\(f)", encoding: .utf8) else {
                print("FAIL colour literals: could not read \(f)")
                return false
            }
            for l in literals(in: s, file: f) {
                if allowed.contains(l.hex) { continue }
                // The palette files are where the colours are defined, so a
                // literal there is a definition, not a hardcoding.
                if f == "Sources/Palette.swift" { continue }
                bad.append(l)
            }
        }
        if bad.isEmpty {
            print("PASS colour literals: the interface takes every colour from the palette")
            return true
        }
        print("FAIL colour literals: \(bad.count) hardcoded colour(s) will not follow the theme")
        for b in bad {
            print("    \(b.file):\(b.line)  #\(b.hex)  \(b.text)")
        }
        return false
    }
}
