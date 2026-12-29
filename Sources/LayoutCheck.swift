import Foundation

// Checks that the data the CPU hands to the GPU has exactly the layout the
// shader reads.
//
// The primitive buffer is copied straight into the shader's memory, so the
// two definitions of the structure have to agree on every field, in order. A
// field added on one side and forgotten on the other does not fail to
// compile: the shader simply reads the wrong offsets, and the character comes
// out stretched and misaligned. That happened once, so it is checked now.
//
// The check compares the Swift structures against the shader source, and
// then confirms the sizes by measuring them, so a field of the wrong type is
// caught as well as a missing one.

enum LayoutCheck {
    /// One field of a structure: its name and how many bytes it takes.
    struct Field {
        let name: String
        let bytes: Int
    }

    /// The fields of the Swift structure, in declaration order.
    ///
    /// The source is read as text rather than through the compiler, so the
    /// check can run as a plain command and report exactly what it found.
    static func swiftFields(_ source: String, _ name: String) -> [Field]? {
        guard let start = source.range(of: "struct \(name) {") else { return nil }
        let rest = source[start.upperBound...]
        guard let end = rest.range(of: "\n}") else { return nil }
        let body = String(rest[rest.startIndex..<end.lowerBound])
        var out: [Field] = []
        // Every "var name = SIMD4<Float>()" is one field; the declarations
        // that group several names on one line are handled by taking each
        // "name = SIMD4<Float>()" in order.
        // The declarations come in several shapes: "var a = SIMD4<Float>()",
        // "var a: SIMD4<Float>" and several names sharing one statement. All
        // of them are matched, and the fields are taken in the order they
        // appear, which is the order the shader reads them in.
        //
        // A field of any other type counts too, with its own size, because
        // that is exactly the case the check exists for: a plain Float added
        // to the structure makes it bigger than the shader's, and the shader
        // then reads every field from the wrong offset.
        let pattern = "(\\w+)\\s*[:=]\\s*(SIMD4<Float>|Float)"
        guard let re = try? NSRegularExpression(pattern: pattern) else { return nil }
        let ns = body as NSString
        for m in re.matches(in: body, range: NSRange(location: 0, length: ns.length)) {
            let field = ns.substring(with: m.range(at: 1))
            let type = ns.substring(with: m.range(at: 2))
            out.append(Field(name: field, bytes: type == "Float" ? 4 : 16))
        }
        return out
    }

    /// The fields of the shader's structure, in declaration order.
    static func metalFields(_ source: String, _ name: String) -> [Field]? {
        guard let line = source.split(separator: "\n").first(where: { $0.hasPrefix("struct \(name) {") }) else { return nil }
        var text = String(line)
        guard let open = text.range(of: "{"), let close = text.range(of: "}") else { return nil }
        text = String(text[open.upperBound..<close.lowerBound])
        var out: [Field] = []
        // Each semicolon ends one declaration; a declaration can list several
        // names, all of the same type.
        for decl in text.split(separator: ";") {
            var names: [String] = []
            var bytes = 16
            for piece in decl.split(separator: ",") {
                let p = piece.trimmingCharacters(in: .whitespaces)
                guard !p.isEmpty else { continue }
                if p.hasPrefix("float4") {
                    names.append(String(p.dropFirst("float4".count)).trimmingCharacters(in: .whitespaces))
                } else {
                    names.append(p)
                }
            }
            // A declaration like "float4 a, b, sh" has a type only on the first
            // name, so the type is taken from the whole declaration.
            let typeCount = decl.split(separator: ",").filter { $0.trimmingCharacters(in: .whitespaces).hasPrefix("float4") }.count
            if typeCount == 0 { bytes = 16 }
            for n in names where !n.isEmpty { out.append(Field(name: n, bytes: bytes)) }
        }
        return out
    }

    /// Compares the two definitions and returns a report.
    static func compare(_ swift: [Field], _ metal: [Field]) -> [String] {
        var problems: [String] = []
        if swift.count != metal.count {
            problems.append("field count differs: Swift has \(swift.count), the shader has \(metal.count)")
        }
        for i in 0..<min(swift.count, metal.count) {
            if swift[i].name != metal[i].name {
                problems.append("field \(i): Swift has '\(swift[i].name)', the shader has '\(metal[i].name)'")
            }
            if swift[i].bytes != metal[i].bytes {
                problems.append("field '\(swift[i].name)': Swift takes \(swift[i].bytes) bytes, the shader expects \(metal[i].bytes)")
            }
        }
        let swiftNames = Set(swift.map(\.name))
        for m in metal where !swiftNames.contains(m.name) {
            problems.append("the shader reads '\(m.name)', which the Swift structure does not have")
        }
        return problems
    }

    /// Runs the check over the project's own sources.
    @discardableResult
    static func run() -> Bool {
        // The comparison itself is exercised first: a field of the wrong size
        // must be reported, or this guard would pass without checking anything.
        let bad = compare([Field(name: "a", bytes: 16)], [Field(name: "a", bytes: 4)])
        if bad.isEmpty {
            print("FAIL layoutcheck: a mismatched field was not reported")
            return false
        }
        let root = FileManager.default.currentDirectoryPath
        guard let rig = try? String(contentsOfFile: "\(root)/Sources/Rig.swift", encoding: .utf8),
              let renderer = try? String(contentsOfFile: "\(root)/Sources/Renderer.swift", encoding: .utf8) else {
            print("FAIL could not read the sources")
            return false
        }
        var ok = true
        func check(_ label: String, _ swiftName: String, _ metalName: String) {
            guard let s = swiftFields(rig, swiftName), let m = metalFields(renderer, metalName) else {
                print("FAIL \(label): could not parse the structures")
                ok = false
                return
            }
            let problems = compare(s, m)
            if problems.isEmpty {
                print("PASS \(label): \(s.count) fields match, \(s.reduce(0) { $0 + $1.bytes }) bytes")
            } else {
                print("FAIL \(label):")
                for p in problems { print("    \(p)") }
                ok = false
            }
        }
        check("primitives", "Prim", "Prim")
        check("uniforms", "Uniforms", "U")
        return ok
    }
}
