import AppKit
import simd

// Measures how fast the renderer draws, so a change to the pipeline can be
// judged by numbers rather than by feel.
//
// The pet is a small window that has to redraw at sixty frames a second for
// as long as the pointer is moving, so the cost of one frame is the number
// that matters. The bench renders the same character over and over, exactly
// as the overlay does, and reports the time per frame.
//
// It also reports how many primitives the character draws, because the cost
// of a frame grows with the number of bones the shader has to test.
//
// Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --bench [frames]

enum RenderBench {
    static func run(_ frames: Int) -> Bool {
        guard Renderer.shared.isAvailable else {
            print("FAIL Metal is not available on this Mac, so nothing can be drawn")
            return false
        }
        setvbuf(stdout, nil, _IOFBF, 1 << 16)
        let n = max(10, frames)
        var rows: [(String, Double, Int)] = []
        var worst: Double = 0
        for s in Style.builtins where s.animal != .picture {
            // The rig is built once, so the number of primitives is the
            // shader's work per pixel.
            let a = Animator()
            AnimMeasure.configure(a, s)
            a.play(.walk, restart: true); a.seek(0.2)
            let rig = buildRig(a.pose, style: s, heading: -2.3, eyes: .open, spinner: -1, time: 0.2, shadow: 1)
            let prims = rig.prims.count

            // The picture is rendered at the size the overlay uses.
            // The first render of a character pays for the pipeline's own
            // warm-up, so it is done once and thrown away: the number that
            // matters is the steady cost of a frame.
            _ = Still.image(s, act: .walk, t: 0.2, heading: -2.3, scale: 1, shadow: 1)
            let t0 = CFAbsoluteTimeGetCurrent()
            for _ in 0..<n {
                guard let img = Still.image(s, act: .walk, t: 0.2, heading: -2.3, scale: 1, shadow: 1) else { break }
                _ = img
            }
            let dt = CFAbsoluteTimeGetCurrent() - t0
            let per = dt / Double(n) * 1000
            worst = max(worst, per)
            rows.append((s.id, per, prims))
        }
        rows.sort { $0.1 > $1.1 }
        print("character           ms/frame  prims")
        for r in rows.prefix(12) {
            print(String(format: "%-18@ %8.3f  %5d", r.0 as NSString, r.1, r.2))
        }
        let all = rows.map { $0.1 }.sorted()
        let med = all[all.count / 2]
        print(String(format: "\n%d characters, median %.3f ms/frame, slowest %.3f ms/frame", rows.count, med, worst))
        // A frame has to fit inside a sixtieth of a second, and the pet is
        // only one of the things the machine is doing.
        let budget = 16.6
        if worst > budget {
            print(String(format: "FAIL the slowest character takes %.3f ms, which is over the %.1f ms of a frame", worst, budget))
            return false
        }
        print(String(format: "PASS every character draws inside a frame (%.1f ms)", budget))
        return true
    }

    /// Measures the live path separately from the offscreen still path.
    ///
    /// `run` above renders to an image with a synchronous GPU wait and a
    /// readback, which overstates what a live frame costs. This one times the
    /// geometry build on its own and reports it beside the offscreen figure,
    /// so a change can be judged against the right number.
    static func live(_ frames: Int) -> Bool {
        guard Renderer.shared.isAvailable else {
            print("FAIL Metal is not available on this Mac, so nothing can be drawn")
            return false
        }
        let n = max(10, frames)
        let s = Style.builtins[0]
        let a = Animator()
        AnimMeasure.configure(a, s)
        a.play(.walk, restart: true); a.seek(0.2)
        // Geometry build only (what the CPU does before handing anything to the GPU).
        var primTotal = 0
        let t0 = CFAbsoluteTimeGetCurrent()
        for _ in 0..<n {
            let rig = buildRig(a.pose, style: s, heading: -2.3, eyes: .open, spinner: -1, time: 0.2)
            primTotal += rig.prims.count
        }
        let geom = (CFAbsoluteTimeGetCurrent() - t0) / Double(n) * 1000
        _ = Still.image(s, act: .walk, t: 0.2, heading: -2.3, scale: 1, shadow: 1)
        let t1 = CFAbsoluteTimeGetCurrent()
        for _ in 0..<n { _ = Still.image(s, act: .walk, t: 0.2, heading: -2.3, scale: 1, shadow: 1) }
        let still = (CFAbsoluteTimeGetCurrent() - t1) / Double(n) * 1000
        print(String(format: "live bench (%@, %d frames, %d prims): geometry %.3f ms/frame, offscreen draw %.3f ms/frame", s.id, n, primTotal / n, geom, still))
        let ok = still <= 16.6
        print(ok ? "PASS live frame fits in 16.6 ms" : String(format: "FAIL offscreen draw %.3f ms is over 16.6 ms", still))
        return ok
    }
}
