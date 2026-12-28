import AppKit
import SwiftUI
import UniformTypeIdentifiers

private struct GalleryHeightKey: PreferenceKey {
    static var defaultValue: CGFloat = 0
    static func reduce(value: inout CGFloat, nextValue: () -> CGFloat) { value = max(value, nextValue()) }
}

/// Shared state across the 4 control-center pages.
final class ControlCenterState: ObservableObject {
    @Published var tab = 0
    @Published var mechAct: Act = .walk
    @Published var mechHeading: Float = -2.3
    @Published var mechFrame: Int = 0         // 0...23
    @Published var mechPlaying: Bool = true
    @Published var mechSpeed: Float = 1.0     // 0.25, 0.5, 1.0
    @Published var mechBones: Bool = true

    @Published var sheetAct: Act = .walk
    @Published var sheetHeading: Float = -2.3
    @Published var sheetBones: Bool = false

    @Published var playgroundTrigger: (act: Act, nonce: Int) = (.idle, 0)
    @Published var playgroundYarnResetNonce: Int = 0

    func jumpToMechanism(act: Act, frame: Int, heading: Float, bones: Bool) {
        mechAct = act
        mechFrame = max(0, min(23, frame))
        mechHeading = heading
        mechBones = bones
        mechPlaying = false
        tab = 2
    }

    func triggerPlayground(_ act: Act) {
        playgroundTrigger = (act, playgroundTrigger.nonce + 1)
    }
}

/// Telegram-style control center: a left page list and a white content pane.
final class ControlCenterController: NSViewController {
    let model: Model
    let overlay: Overlay
    let state = ControlCenterState()

    init(model: Model, overlay: Overlay) {
        self.model = model
        self.overlay = overlay
        super.init(nibName: nil, bundle: nil)
    }
    required init?(coder: NSCoder) { fatalError() }

    deinit {
        if let o = appearanceObserver { NotificationCenter.default.removeObserver(o) }
    }

    /// The window's background follows the palette, so a dark interface does
    /// not sit on a white frame.
    private var appearanceObserver: NSObjectProtocol?
    /// The hosting view is rebuilt when the appearance changes, because the
    /// AppKit controls inside it do not follow a colour scheme that is
    /// applied to the view alone.
    private var hosting: NSHostingView<AnyView>?
    override func loadView() {
        hosting = NSHostingView(rootView: AnyView(ControlCenterView(model: model, overlay: overlay, state: state)
            .preferredColorScheme(model.isDarkAppearance ? .dark : .light)
            .tint(TG.accent)))
        hosting!.frame = NSRect(x: 0, y: 0, width: 1100, height: 760)
        self.view = hosting!
        appearanceObserver = NotificationCenter.default.addObserver(
            forName: .catCursorAppearanceChanged, object: nil, queue: .main
        ) { [weak self] _ in
            guard let self else { return }
            self.view.window?.backgroundColor = TG.nsBg
            self.view.needsDisplay = true
            // The colour scheme has to be pushed onto the whole hierarchy,
            // or the AppKit controls keep the old one.
            self.view.appearance = NSAppearance(named: TG.isDark ? .darkAqua : .aqua)
        }
    }
}

struct ControlCenterView: View {
    @ObservedObject var model: Model
    /// The palette bus. The colours are plain values, so this is what tells
    /// the view that it has to draw itself again after the palette moved.
    @ObservedObject private var bus = TG.bus
    let overlay: Overlay
    @ObservedObject var state: ControlCenterState

    /// The pages of the control centre.
    ///
    /// Each one has an icon, because a source list without icons is harder
    /// to scan than one with them, and Telegram's own menus use an icon
    /// beside every entry.
    private let pages: [(String, String, String)] = [
        ("游乐场", "Playground", "cat"),
        ("捏脸工坊", "Make Your Own", "wand.and.stars"),
        ("骨骼与机制", "Mechanism", "point.3.connected.trianglepath.dotted"),
        ("帧动画表", "Sprite Sheet", "square.grid.2x2"),
    ]

    /// The focus ring, which is how the keyboard shows where it is.
    @FocusState private var focus: Int?
    /// The number of pages in the source list.
    private let pageCount = 4
    /// The page the pointer is on, so the row can react to it.
    @State private var hoverPage: Int?

    var body: some View {
        HStack(spacing: 0) {
            sidebar
            Rectangle().fill(TG.separator).frame(width: 1)
            Group {
                switch state.tab {
                case 1: WorkshopTab(model: model)
                case 2: MechanismTab(model: model, state: state)
                case 3: SpriteSheetTab(model: model, state: state)
                default: PlaygroundTab(model: model, overlay: overlay, state: state)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .background(TG.bg)
        .preferredColorScheme(model.isDarkAppearance ? .dark : .light)
    }

    /// The source list on the left.
    ///
    /// The header carries the current character, which is what the user
    /// wants to see first, and the list below it carries the pages. The
    /// selected page is filled with the accent, the way Telegram fills the
    /// active entry in its own menus.
    private var sidebar: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 10) {
                Image(nsImage: Thumbs.image(model.current)).resizable()
                    .frame(width: 36, height: 36)
                    .clipShape(RoundedRectangle(cornerRadius: TG.radiusSmall, style: .continuous))
                VStack(alignment: .leading, spacing: 1) {
                    Text("喵趣光标").font(.system(size: 14, weight: .semibold)).foregroundStyle(TG.text)
                    Text(model.current.displayName).font(.system(size: 11)).foregroundStyle(TG.secondary).lineLimit(1)
                }
            }
            .padding(.horizontal, 12)
            .padding(.top, 12)
            .padding(.bottom, 10)

            // A hairline, the way Telegram separates the header of a list
            // from the list itself.
            Rectangle().fill(TG.separator).frame(height: 1)
                .padding(.horizontal, 12)

            VStack(spacing: 2) {
                ForEach(pages.indices, id: \.self) { i in
                    Button { state.tab = i } label: {
                        HStack(spacing: 10) {
                            Image(systemName: pages[i].2)
                                .font(.system(size: 13))
                                .frame(width: 18)
                                .foregroundStyle(state.tab == i ? TG.onAccent : TG.secondary)
                            VStack(alignment: .leading, spacing: 1) {
                                Text(pages[i].0).font(.system(size: 13, weight: state.tab == i ? .semibold : .regular))
                                Text(pages[i].1).font(.system(size: 11))
                                    .foregroundStyle(state.tab == i ? TG.onAccent.opacity(0.8) : TG.secondary)
                            }
                            .foregroundStyle(state.tab == i ? TG.onAccent : TG.text)
                            Spacer(minLength: 0)
                        }
                        .padding(.horizontal, 10)
                        .frame(height: 44)
                        .background(
                            RoundedRectangle(cornerRadius: TG.radius, style: .continuous)
                                .fill(state.tab == i ? TG.accent : (hoverPage == i ? TG.bgOver : Color.clear))
                        )
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                    .onHover { hoverPage = $0 ? i : (hoverPage == i ? nil : hoverPage) }
                    .focusEffect($focus, equals: i)
                    .focused($focus, equals: i)
                    .onTapGesture { focus = i }
                    // The keyboard walks the list, and the page follows the
                    // focus, the way Telegram's own menus behave.
                    .onKeyPress(.upArrow) {
                        let next = max(0, i - 1); focus = next; state.tab = next; return .handled
                    }
                    .onKeyPress(.downArrow) {
                        let next = min(pageCount - 1, i + 1); focus = next; state.tab = next; return .handled
                    }
                }
            }
            .padding(.horizontal, 8)
            .padding(.top, 8)

            Spacer(minLength: 0)

            // The appearance lives at the foot of the list, because it is
            // the one setting that applies to the whole application rather
            // than to the pet.
            VStack(spacing: 4) {
                HStack(spacing: 8) {
                    Image(systemName: "circle.lefthalf.filled")
                        .font(.system(size: 12)).frame(width: 18).foregroundStyle(TG.secondary)
                    Text("外观").font(.system(size: 12)).foregroundStyle(TG.secondary)
                    Spacer(minLength: 0)
                    Picker("", selection: $model.appearance) {
                        ForEach(Model.Appearance.allCases, id: \.self) { Text($0.label).tag($0) }
                    }
                    .labelsHidden()
                    .controlSize(.mini)
                    .tint(TG.accent)
                }
                .padding(.horizontal, 10)
            }
            .padding(.horizontal, 8)
            .padding(.bottom, 10)
        }
        .frame(width: 196)
        .background(TG.bg)
    }
}

/// Draws the focus ring, which is how a keyboard user knows where they are.
///
/// Telegram's focus colour is `activeLineFg`, and the ring is drawn in
/// the accent colour so it reads against both the light and the dark
/// palette.
struct FocusEffect<Value: Hashable>: ViewModifier {
    @FocusState.Binding var focus: Value?
    let value: Value
    func body(content: Content) -> some View {
        content
            .overlay(
                RoundedRectangle(cornerRadius: TG.radius, style: .continuous)
                    .strokeBorder(TG.focus, lineWidth: focus == value ? 2 : 0)
                    .padding(-1)
            )
    }
}

extension View {
    /// Marks a view as focusable, so the keyboard can move between them.
    func focusEffect<Value: Hashable>(_ focus: FocusState<Value?>.Binding, equals value: Value) -> some View {
        modifier(FocusEffect(focus: focus, value: value))
    }
}

// MARK: - Shared Helpers

struct Flow: Layout {
    var gap: CGFloat = 6
    /// The action bar centres each row. Settings rows stay left-aligned.
    var centered = true
    private func place(_ w: CGFloat, _ s: Subviews) -> (CGSize, [CGRect]) {
        var rows: [[(Int, CGSize)]] = [[]], x: CGFloat = 0
        for (i, v) in s.enumerated() {
            let z = v.sizeThatFits(.unspecified)
            if x + z.width > w, x > 0 { rows.append([]); x = 0 }
            rows[rows.count - 1].append((i, z)); x += z.width + gap
        }
        var out = [CGRect](repeating: .zero, count: s.count), y: CGFloat = 0
        for r in rows {
            let total = r.reduce(0) { $0 + $1.1.width } + gap * CGFloat(max(0, r.count - 1))
            var px = centered ? (w - total) / 2 : 0
            let h = r.map(\.1.height).max() ?? 0
            for (i, z) in r { out[i] = CGRect(x: px, y: y, width: z.width, height: z.height); px += z.width + gap }
            y += h + gap
        }
        return (CGSize(width: w, height: max(0, y - gap)), out)
    }
    func sizeThatFits(proposal p: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        // An unspecified width used to fall back to 480, which is wider than the
        // settings column and pushed the labels off the right edge.
        let fallback = subviews.reduce(CGFloat(0)) { $0 + $1.sizeThatFits(.unspecified).width + gap }
        return place(p.width ?? max(0, fallback - gap), subviews).0
    }
    func placeSubviews(in b: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        for (i, r) in place(b.width, subviews).1.enumerated() {
            subviews[i].place(at: CGPoint(x: b.minX + r.minX, y: b.minY + r.minY), proposal: .init(r.size))
        }
    }
}

enum Thumbs {
    private static let lock = NSLock()
    private static var cache: [String: NSImage] = [:]
    /// Oldest keys first, so a full cache drops one thumbnail instead of all of them.
    private static var order: [String] = []
    private static let limit = 220

    static func image(_ s: Style) -> NSImage {
        let key = "\(s)"
        lock.lock()
        if let i = cache[key] { touch(key); lock.unlock(); return i }
        lock.unlock()
        let rendered = Still.image(s, heading: -2.2, scale: 1.4, crop: FramingCheck.crop(s)).map { NSImage(cgImage: $0, size: NSSize(width: 72, height: 72)) } ?? NSImage()
        lock.lock()
        if let i = cache[key] { touch(key); lock.unlock(); return i }
        store(key, rendered)
        lock.unlock()
        return rendered
    }

    /// Renders the built-in gallery and menu thumbnails off the main thread.
    /// The emoji sticker uses AppKit drawing, so that one stays on the main thread.
    static func prewarm() {
        DispatchQueue.global(qos: .utility).async {
            for s in Style.builtins where s.animal != .picture { _ = image(s) }
            DispatchQueue.main.async {
                for s in Style.builtins where s.animal == .picture { _ = image(s) }
            }
        }
    }

    private static func touch(_ key: String) {
        if let i = order.firstIndex(of: key) { order.remove(at: i) }
        order.append(key)
    }

    private static func store(_ key: String, _ image: NSImage) {
        cache[key] = image
        touch(key)
        while order.count > limit, let old = order.first {
            order.removeFirst()
            cache.removeValue(forKey: old)
        }
    }
}

// MARK: - Tab 1: Playground (游乐场)

struct PlaygroundSandboxView: NSViewRepresentable {
    let model: Model
    let state: ControlCenterState

    final class SandboxHost: NSView {
        var model: Model!
        var state: ControlCenterState!
        private let cat = CatView(frame: .zero)
        private let follower = Follower()
        private var link: CADisplayLink?
        private var last: CFTimeInterval = 0
        private var pointer = CGPoint(x: 220, y: 150)
        private var mouseDown = false
        private var pendingLeftClick = false
        private var pendingRightClick = false
        private var manualActUntil: CFTimeInterval = 0
        private var lastTriggerNonce = 0
        private var lastYarnNonce = 0
        /// The palette can change while the sandbox is on screen, and the
        /// stage is drawn by hand, so it has to be told to redraw.
        var appearanceObserver: NSObjectProtocol?

        // Mini physical yarn ball inside sandbox
        private var yarnPos = CGPoint(x: 420, y: 150)
        private var yarnVel = CGVector(dx: 0, dy: 0)
        private var yarnSpin: CGFloat = 0
        private var yarnGrabbed = false
        private let yarnR: CGFloat = 16

        // Mock macOS window inside sandbox for perching test
        private var mockWindowRect: CGRect {
            CGRect(x: max(24, bounds.width - 250), y: 26, width: 220, height: 122)
        }

        override init(frame: NSRect) {
            super.init(frame: frame)
            wantsLayer = true
            layer?.cornerRadius = TG.radius
            layer?.masksToBounds = true
            addSubview(cat)
            follower.jump(to: CGPoint(x: 200, y: 150))
        }
        required init?(coder: NSCoder) { fatalError() }
        deinit {
            if let o = appearanceObserver { NotificationCenter.default.removeObserver(o) }
        }

        override func viewDidMoveToWindow() {
            link?.invalidate(); link = nil
            if window != nil {
                let area = NSTrackingArea(rect: bounds, options: [.activeInKeyWindow, .mouseMoved, .inVisibleRect], owner: self, userInfo: nil)
                addTrackingArea(area)
                link = displayLink(target: self, selector: #selector(tick(_:)))
                link?.preferredFrameRateRange = CAFrameRateRange(minimum: 30, maximum: 60, preferred: 60)
                link?.add(to: .main, forMode: .common)
            }
        }

        override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
        override var mouseDownCanMoveWindow: Bool { false }

        override func mouseMoved(with e: NSEvent) {
            pointer = convert(e.locationInWindow, from: nil)
        }
        override func mouseDown(with e: NSEvent) {
            let p = convert(e.locationInWindow, from: nil)
            pointer = p; mouseDown = true
            if hypot(p.x - yarnPos.x, p.y - yarnPos.y) < yarnR + 8 {
                yarnGrabbed = true; yarnVel = .zero
            } else {
                pendingLeftClick = true
                manualActUntil = 0
            }
        }
        override func rightMouseDown(with e: NSEvent) {
            pointer = convert(e.locationInWindow, from: nil)
            pendingRightClick = true
            manualActUntil = 0
        }
        override func mouseDragged(with e: NSEvent) {
            let p = convert(e.locationInWindow, from: nil)
            let dt = CGFloat(1.0 / 60.0)
            if yarnGrabbed {
                yarnVel = CGVector(dx: (p.x - yarnPos.x) / dt * 0.55, dy: (p.y - yarnPos.y) / dt * 0.55)
                yarnSpin -= (p.x - yarnPos.x) / yarnR
                yarnPos = p
            }
            pointer = p
        }
        override func mouseUp(with e: NSEvent) {
            mouseDown = false
            yarnGrabbed = false
        }

        override func draw(_ dirtyRect: NSRect) {
            guard let c = NSGraphicsContext.current?.cgContext else { return }
            // Telegram stage canvas
            let bg = CGGradient(colorsSpace: CGColorSpaceCreateDeviceRGB(), colors: [NSColor(hex: TG.token.stageTop).cgColor, NSColor(hex: TG.token.stageBottom).cgColor] as CFArray, locations: [0, 1])!
            c.drawLinearGradient(bg, start: CGPoint(x: 0, y: bounds.height), end: CGPoint(x: 0, y: 0), options: [])

            // Subtle dot grid
            c.setFillColor(NSColor(white: 0, alpha: 0.06).cgColor)
            var gx: CGFloat = 20
            while gx < bounds.width {
                var gy: CGFloat = 20
                while gy < bounds.height {
                    c.fillEllipse(in: CGRect(x: gx - 1, y: gy - 1, width: 2, height: 2))
                    gy += 24
                }
                gx += 24
            }

            // Mock macOS window for window-perching test
            let wr = mockWindowRect
            c.saveGState()
            c.setShadow(offset: CGSize(width: 0, height: -4), blur: 10, color: NSColor(white: 0, alpha: 0.12).cgColor)
            let wp = CGPath(roundedRect: wr, cornerWidth: 10, cornerHeight: 10, transform: nil)
            c.addPath(wp); c.setFillColor(NSColor(hex: TG.token.bg).withAlphaComponent(0.92).cgColor); c.fillPath()
            c.restoreGState()
            c.addPath(wp); c.setStrokeColor(NSColor(white: 0, alpha: 0.12).cgColor); c.setLineWidth(1); c.strokePath()

            // Titlebar strip
            let bar = CGRect(x: wr.minX, y: wr.maxY - 24, width: wr.width, height: 24)
            c.setFillColor(NSColor(hex: TG.token.chromeBg).cgColor)
            c.fill(bar)
            let dots: [(CGFloat, String)] = [(12, Palette.Semantic.closeLight), (26, Palette.Semantic.minLight), (40, Palette.Semantic.zoomLight)]
            for (ox, hex) in dots {
                c.setFillColor(NSColor(hex: hex).cgColor)
                c.fillEllipse(in: CGRect(x: wr.minX + ox - 4, y: wr.maxY - 16, width: 8, height: 8))
            }
            let titleAttr: [NSAttributedString.Key: Any] = [.font: NSFont.systemFont(ofSize: 10.5, weight: .medium), .foregroundColor: NSColor(hex: TG.token.chromeText)]
            NSString(string: "测试窗口顶栏（悬停可攀爬）").draw(at: CGPoint(x: wr.minX + 54, y: wr.maxY - 19), withAttributes: titleAttr)

            // Draw sandbox yarn ball
            c.saveGState()
            c.setFillColor(NSColor(white: 0, alpha: 0.13).cgColor)
            c.fillEllipse(in: CGRect(x: yarnPos.x - 14, y: yarnPos.y - 18, width: 28, height: 9))
            c.translateBy(x: yarnPos.x, y: yarnPos.y)
            c.rotate(by: yarnSpin)
            let yr = CGRect(x: -yarnR, y: -yarnR, width: yarnR * 2, height: yarnR * 2)
            c.setFillColor(NSColor.white.cgColor)
            c.fillEllipse(in: yr.insetBy(dx: -1.8, dy: -1.8))
            c.addEllipse(in: yr); c.clip()
            c.setFillColor(NSColor(hex: Palette.Semantic.yarn).cgColor); c.fill(yr)
            c.setStrokeColor(NSColor(hex: Palette.Semantic.yarnShade).cgColor); c.setLineWidth(1.2)
            for g in [CGFloat(0.5), -1.0, 2.2] {
                c.saveGState(); c.rotate(by: g)
                for i in 0..<4 {
                    let y = -7 + CGFloat(i) * 4.5
                    c.move(to: CGPoint(x: -yarnR, y: y)); c.addQuadCurve(to: CGPoint(x: yarnR, y: y), control: CGPoint(x: 0, y: y + 6)); c.strokePath()
                }
                c.restoreGState()
            }
            c.restoreGState()
        }

        @objc private func tick(_ l: CADisplayLink) {
            guard let w = window, w.isVisible, !w.isMiniaturized, !isHiddenOrHasHiddenAncestor else { return }
            let now = l.timestamp
            let dt = last == 0 ? 1 / 60.0 : min(0.05, now - last); last = now

            if state.playgroundTrigger.nonce != lastTriggerNonce {
                lastTriggerNonce = state.playgroundTrigger.nonce
                let act = state.playgroundTrigger.act
                follower.anim.play(act, restart: true)
                manualActUntil = now + Double(act.duration ?? 2.2)
            }
            if state.playgroundYarnResetNonce != lastYarnNonce {
                lastYarnNonce = state.playgroundYarnResetNonce
                yarnPos = CGPoint(x: bounds.midX + 90, y: bounds.midY)
                yarnVel = CGVector(dx: -260, dy: 180)
            }

            // Yarn physics inside sandbox
            if !yarnGrabbed {
                yarnPos.x += yarnVel.dx * CGFloat(dt)
                yarnPos.y += yarnVel.dy * CGFloat(dt)
                yarnSpin -= yarnVel.dx * CGFloat(dt) / yarnR
                let damp = CGFloat(exp(-1.7 * dt))
                yarnVel.dx *= damp; yarnVel.dy *= damp
                if hypot(yarnVel.dx, yarnVel.dy) < 4 { yarnVel = .zero }
                let b = bounds.insetBy(dx: yarnR + 8, dy: yarnR + 8)
                if b.width > 20 && b.height > 20 {
                    if yarnPos.x < b.minX { yarnPos.x = b.minX; yarnVel.dx = abs(yarnVel.dx) * 0.72 }
                    if yarnPos.x > b.maxX { yarnPos.x = b.maxX; yarnVel.dx = -abs(yarnVel.dx) * 0.72 }
                    if yarnPos.y < b.minY { yarnPos.y = b.minY; yarnVel.dy = abs(yarnVel.dy) * 0.72 }
                    if yarnPos.y > b.maxY { yarnPos.y = b.maxY; yarnVel.dy = -abs(yarnVel.dy) * 0.72 }
                }
            }

            let k: CGFloat = max(0.55, min(1.05, CGFloat(model.size) / 96.0))
            follower.size = k
            follower.allowSleep = model.naps

            if now < manualActUntil {
                follower.anim.gait = follower.anim.act == .run ? 2.6 : 1.5
                follower.anim.step(Float(dt))
            } else {
                var m = MouseSample()
                m.p = yarnGrabbed || hypot(yarnVel.dx, yarnVel.dy) > 35 ? yarnPos : pointer
                m.left = mouseDown
                m.leftClicks = pendingLeftClick ? 1 : 0; pendingLeftClick = false
                m.rightClicks = pendingRightClick ? 1 : 0; pendingRightClick = false
                if model.windowPerching {
                    let wr = mockWindowRect
                    let ledge = WindowLedge(minX: wr.minX + 32, maxX: wr.maxX - 32, y: wr.maxY)
                    if pointer.x >= ledge.minX - 24 && pointer.x <= ledge.maxX + 24 && abs(pointer.y - ledge.y) < 34 {
                        m.perchLedge = ledge
                    }
                }
                follower.step(dt, m)
            }

            let sz = CGSize(width: CGFloat(canvasW) * k, height: CGFloat(canvasH) * k)
            let origin = CGPoint(x: follower.pos.x - CGFloat(originU.x) * k, y: follower.pos.y - CGFloat(originU.y) * k)
            cat.frame = CGRect(origin: origin, size: sz)
            cat.render(follower.anim, model.current, bones: model.showBones)
            needsDisplay = true
        }
    }

    func makeNSView(context: Context) -> SandboxHost {
        let h = SandboxHost(frame: .zero)
        h.model = model
        h.state = state
        h.appearanceObserver = NotificationCenter.default.addObserver(
            forName: .catCursorAppearanceChanged, object: nil, queue: .main
        ) { [weak h] _ in h?.needsDisplay = true }
        return h
    }
    func updateNSView(_ nsView: SandboxHost, context: Context) {}
    static func dismantleNSView(_ nsView: SandboxHost, coordinator: ()) {
        if let o = nsView.appearanceObserver {
            NotificationCenter.default.removeObserver(o)
            nsView.appearanceObserver = nil
        }
    }
}

struct PlaygroundTab: View {
    @ObservedObject var model: Model
    let overlay: Overlay
    @ObservedObject var state: ControlCenterState
    @State private var yarnOnDesktop = false

    var body: some View {
        VStack(spacing: 14) {
            // Header
            HStack(spacing: 10) {
                Image(nsImage: Thumbs.image(model.current)).resizable().frame(width: 28, height: 28)
                VStack(alignment: .leading, spacing: 2) {
                    Text("游乐场").font(.system(size: 16, weight: .semibold)).foregroundStyle(TG.text)
                    Text("当前角色：\(model.current.displayName) · 拖动毛线球或在右侧窗口顶栏悬停体验攀爬").font(.system(size: 13)).foregroundStyle(TG.secondary)
                }
                Spacer()
                Button(model.enabled ? "暂停桌面宠物" : "恢复桌面宠物") {
                    model.enabled.toggle()
                }.buttonStyle(Pill(on: model.enabled))
                Button(model.sounds ? "静音" : "取消静音") {
                    model.sounds.toggle()
                    if model.sounds { model.sound(.meow) }
                }.buttonStyle(Pill(on: !model.sounds))
            }

            // Interactive mini desktop sandbox
            ZStack(alignment: .topLeading) {
                PlaygroundSandboxView(model: model, state: state)
                    .frame(maxWidth: .infinity)
                    .frame(height: 310)
                    .overlay(RoundedRectangle(cornerRadius: TG.radius).stroke(TG.separator, lineWidth: 1))
                HStack(spacing: 6) {
                    Text("微缩桌面沙盒 · 移动/点击/拖拽毛线球")
                        .font(.system(size: 12, weight: .medium))
                        .foregroundStyle(TG.text)
                        .padding(.horizontal, 10).padding(.vertical, 4)
                        .background(RoundedRectangle(cornerRadius: TG.radius).fill(TG.bg.opacity(0.9)))
                    Button("抛掷沙盒毛线球") { state.playgroundYarnResetNonce += 1 }
                        .buttonStyle(Pill())
                }.padding(10)
            }

            // 12-action quick trigger grid + live controls
            HStack(alignment: .top, spacing: 14) {
                VStack(alignment: .leading, spacing: 8) {
                    TGSectionTitle("动作")
                    LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 8), count: 4), spacing: 8) {
                        ForEach(Act.quickBar) { a in
                            Button {
                                state.triggerPlayground(a)
                                model.sound(a)
                            } label: {
                                Text(a.label)
                                    .font(.system(size: 12, weight: .medium))
                                    .foregroundStyle(TG.link)
                                    .lineLimit(1)
                                    .frame(maxWidth: .infinity)
                                    .frame(height: 32)
                                    .background(RoundedRectangle(cornerRadius: TG.radius).fill(TG.bgOver))
                            }.buttonStyle(.plain)
                        }
                    }
                }
                .padding(14)
                .background(RoundedRectangle(cornerRadius: TG.radius).fill(TG.bg))
                .overlay(RoundedRectangle(cornerRadius: TG.radius).stroke(TG.separator, lineWidth: 1))
                .frame(maxWidth: .infinity)

                VStack(alignment: .leading, spacing: 10) {
                    TGSectionTitle("实时桌面控制")
                    HStack {
                        Text("宠物缩放").frame(width: 62, alignment: .leading)
                        Slider(value: $model.size, in: 40...140)
                        Text("\(Int(model.size))pt").font(.system(size: 11, design: .monospaced)).frame(width: 38, alignment: .trailing)
                    }
                    HStack {
                        Text("音效音量").frame(width: 62, alignment: .leading)
                        Slider(value: $model.soundVolume, in: 0...1) { editing in if !editing { model.sound(.meow) } }
                            .disabled(!model.sounds)
                        Text("\(Int(model.soundVolume * 100))%").font(.system(size: 11, design: .monospaced)).frame(width: 38, alignment: .trailing)
                    }
                    Divider()
                    Toggle("显示骨骼（桌面 + 预览）", isOn: $model.showBones)
                    Toggle("窗口顶栏攀爬（Window Perching）", isOn: $model.windowPerching)
                    HStack(spacing: 8) {
                        Button(yarnOnDesktop ? "收起桌面毛线球" : "抛桌面毛线球") {
                            if overlay.yarn.present { overlay.yarn.remove(); yarnOnDesktop = false }
                            else { overlay.yarn.toss(from: NSEvent.mouseLocation); yarnOnDesktop = true }
                        }.buttonStyle(Pill(on: yarnOnDesktop)).disabled(!model.enabled)
                    }
                }
                .tgControls()
                .padding(14)
                .background(RoundedRectangle(cornerRadius: TG.radius).fill(TG.bg))
                .overlay(RoundedRectangle(cornerRadius: TG.radius).stroke(TG.separator, lineWidth: 1))
                .frame(width: 310)
            }
            Spacer(minLength: 0)
        }
        .padding(16)
        .background(TG.bg)
        .onAppear { yarnOnDesktop = overlay.yarn.present }
    }
}

// MARK: - Tab 2: Make Your Own (捏脸工坊)

final class Stage: ObservableObject {
    let anim = Animator()
    @Published var act = Act.idle
    @Published var bones = false
    var gait: Float { act == .run ? 2.7 : 1.5 }
    func play(_ a: Act) { act = a; anim.play(a, restart: true) }
}

struct StageView: NSViewRepresentable {
    let stage: Stage, model: Model
    final class Host: NSView {
        let cat = CatView(frame: .zero); var link: CADisplayLink?, last: CFTimeInterval = 0, stage: Stage!, model: Model!
        override init(frame: NSRect) { super.init(frame: frame); addSubview(cat) }
        required init?(coder: NSCoder) { fatalError() }
        override func layout() { super.layout(); cat.frame = bounds }
        override func viewDidMoveToWindow() {
            link?.invalidate(); link = nil
            if window != nil {
                link = displayLink(target: self, selector: #selector(tick(_:)))
                link?.preferredFrameRateRange = CAFrameRateRange(minimum: 30, maximum: 60, preferred: 60)
                link?.add(to: .main, forMode: .common)
            }
        }
        override func mouseDragged(with e: NSEvent) { stage.anim.heading = wrapAngle(stage.anim.heading + Float(e.deltaX) * 0.014) }
        override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
        override var mouseDownCanMoveWindow: Bool { false }
        @objc func tick(_ l: CADisplayLink) {
            guard let w = window, w.isVisible, !w.isMiniaturized, !isHiddenOrHasHiddenAncestor else { return }
            let dt = last == 0 ? 1 / 60.0 : min(0.05, l.timestamp - last); last = l.timestamp
            stage.anim.gait = stage.gait
            if stage.anim.finished { stage.anim.play(stage.act, restart: true) }
            stage.anim.step(Float(dt)); cat.render(stage.anim, model.current, bones: stage.bones)
        }
    }
    func makeNSView(context: Context) -> Host { let h = Host(frame: .zero); h.stage = stage; h.model = model; return h }
    func updateNSView(_ v: Host, context: Context) {}
}

struct WorkshopTab: View {
    @ObservedObject var model: Model
    @StateObject var stage = Stage()
    @State private var subTab = 0
    /// Measured so the settings card can take the leftover height and scroll,
    /// instead of growing down over the gallery.
    @State private var galleryHeight: CGFloat = 286
    @State private var confirmDelete: Style?
    /// The gallery search text.
    @State private var search = ""
    /// The search text that is actually applied. The gallery is filtered with
    /// this one, so a keystroke does not rebuild the whole grid at once: the
    /// text settles first and the grid follows.
    @State private var appliedSearch = ""
    /// The gallery group filter; nil means every group.
    @State private var group: AnimalGroup?
    /// The group chip the pointer is on, so it can react to the pointer the
    /// way Telegram's own menus do.
    @State private var hoverGroup: AnimalGroup?
    /// Whether the pointer is on the "全部" chip.
    @State private var hoverAll = false
    /// The character tile the pointer is on.
    @State private var hoverTile: String?
    /// The pending search, so a new keystroke can replace the old wait.
    @State private var searchTask: Task<Void, Never>?
    /// Which character the keyboard is on.
    @FocusState private var gridFocus: String?
    /// The grid is seven columns wide, so the up and down arrows move by
    /// seven and the left and right by one.
    private let gridColumns = 7

    var body: some View {
        // The hosting view can propose an unbounded height. Without a measured
        // height the settings card grows with its content and covers the gallery.
        GeometryReader { geo in
        let top = max(240, geo.size.height - 32 - 10 - galleryHeight)
        // Keep the action labels above the gallery when the window is short.
        let stageH = min(CGFloat(310), max(CGFloat(180), top - 80))
        // Wrapped group chips make the gallery taller. Shorten the grid so the
        // settings card still has room for the pointer help text.
        let gridH: CGFloat = geo.size.height < 680 ? 88 : 100
        VStack(spacing: 10) {
            HStack(alignment: .top, spacing: 16) {
                VStack(spacing: 10) {
                    ZStack(alignment: .bottomTrailing) {
                        ZStack {
                            Ellipse().fill(TG.shadow).frame(width: 300, height: 120).offset(y: 72)
                            StageView(stage: stage, model: model).frame(width: 420, height: 380).offset(y: -18)
                        }.frame(maxWidth: .infinity).frame(height: stageH).clipped()
                        HStack(spacing: 6) {
                            Text("拖拽旋转朝向").font(.system(size: 12)).foregroundStyle(TG.secondary)
                            Button("显示骨骼") { stage.bones.toggle() }.buttonStyle(Pill(on: stage.bones)).disabled(model.current.animal == .picture)
                        }
                    }
                    Flow {
                        ForEach(Act.quickBar) { a in
                            Button(a.shortLabel) { stage.play(a); model.sound(a) }.buttonStyle(Pill(on: stage.act == a))
                        }
                    }
                }.frame(maxWidth: .infinity)

                VStack(spacing: 10) {
                    Picker("", selection: $subTab) {
                        Text("捏脸外观 · Style").tag(0)
                        Text("光标行为 · Cursor").tag(1)
                    }.pickerStyle(.segmented).labelsHidden()
                    // A scroll view otherwise keeps its content height, and the
                    // card then clips the lower labels instead of scrolling them.
                    ScrollView {
                        Group {
                            if subTab == 0 { StyleEditor(model: model) }
                            else { CursorSettings(model: model) }
                        }
                        .padding(14)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .tint(TG.accent)
                    }
                    .frame(maxWidth: .infinity)
                    .frame(height: max(160, top - 56))
                    .background(RoundedRectangle(cornerRadius: TG.radius).fill(TG.bg))
                    .overlay(RoundedRectangle(cornerRadius: TG.radius).stroke(TG.separator, lineWidth: 1))
                    .clipShape(RoundedRectangle(cornerRadius: TG.radius))
                    .clipped()
                }
                .frame(width: 330, height: top, alignment: .top)
                .clipped()
            }
            .frame(height: top, alignment: .top)
            .clipped()

            gallery(gridHeight: gridH)
                .frame(maxWidth: .infinity, alignment: .leading)
                .clipped()
                .background(GeometryReader { g in
                    Color.clear.preference(key: GalleryHeightKey.self, value: g.size.height)
                })
                .onPreferenceChange(GalleryHeightKey.self) { galleryHeight = $0 }
        }
        .padding(16)
        .frame(width: geo.size.width, height: geo.size.height, alignment: .top)
        .clipped()
        .background(TG.bg)
        .confirmationDialog("确定删除「\(confirmDelete?.displayName ?? "")」？", isPresented: Binding(get: { confirmDelete != nil }, set: { if !$0 { confirmDelete = nil } })) {
            Button("删除自定义样式", role: .destructive) { if let s = confirmDelete { model.remove(s) }; confirmDelete = nil }
        } message: { Text("删除后无法恢复。") }
        }
    }

    /// The gallery. With 86 characters a single scrolling strip is unusable, so the
    /// gallery is a searchable, grouped grid instead.
    private func gallery(gridHeight: CGFloat) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 8) {
                TGSectionTitle("\(Style.builtins.count) 个角色")
                Spacer()
                Button("随机惊喜") { model.add(.random()) }.buttonStyle(Pill())
                Button("复制当前角色") { model.duplicate() }.buttonStyle(Pill())
                if !model.current.isBuiltin { Button("删除") { confirmDelete = model.current }.buttonStyle(Pill(danger: true)) }
            }
            // Search: the fastest way to reach one of many characters.
            // It is Telegram's own field: a flat box with an outline that
            // turns blue while the caret is in it.
            TGSearchField(text: $search, placeholder: "搜索角色名称…")
            // The filter waits for the typing to settle, so a long name does
            // not rebuild the whole gallery on every keystroke.
            .onChange(of: search) { _, new in
                searchTask?.cancel()
                searchTask = Task {
                    try? await Task.sleep(for: .milliseconds(140))
                    guard !Task.isCancelled else { return }
                    await MainActor.run { appliedSearch = new }
                }
            }

            // Group filters wrap onto the next line, so the last chip is never
            // left half-visible in a horizontal scroller. 全部 stays first.
            Flow(gap: 5, centered: false) {
                Button { group = nil } label: {
                    Text("全部 \(galleryItems.count)").font(.system(size: 12, weight: group == nil ? .semibold : .medium))
                        .foregroundStyle(group == nil ? TG.onAccent : TG.link)
                        .padding(.horizontal, 9).frame(height: 26)
                        .background(RoundedRectangle(cornerRadius: TG.radius).fill(group == nil ? TG.accent : (hoverAll ? TG.bgRipple : TG.bgOver)))
                }.buttonStyle(.plain)
                .onHover { hoverAll = $0 }
                ForEach(AnimalGroup.allCases) { g in
                    let n = galleryItems.filter { $0.group == g }.count
                    if n > 0 {
                        Button { group = g } label: {
                            Text("\(g.label) \(n)").font(.system(size: 12, weight: group == g ? .semibold : .medium))
                                .foregroundStyle(group == g ? TG.onAccent : TG.link)
                                .padding(.horizontal, 9).frame(height: 26)
                                .background(RoundedRectangle(cornerRadius: TG.radius).fill(group == g ? TG.accent : (hoverGroup == g ? TG.bgRipple : TG.bgOver)))
                        }.buttonStyle(.plain)
                        .onHover { hoverGroup = $0 ? g : (hoverGroup == g ? nil : hoverGroup) }
                    }
                }
            }

            // The grid: a fixed column count, so every character gets the same cell
            // and the whole set can be scanned at a glance.
            let items = filteredItems
            if items.isEmpty {
                // An empty gallery has to say why it is empty and offer the
                // way out, or the user is left staring at a blank box.
                VStack(spacing: 6) {
                    Image(systemName: appliedSearch.isEmpty ? "pawprint" : "magnifyingglass")
                        .font(.system(size: 20)).foregroundStyle(TG.secondary)
                    Text(appliedSearch.isEmpty
                         ? "这个分组里还没有角色"
                         : "没有匹配「\(appliedSearch)」的角色")
                        .font(.system(size: 13)).foregroundStyle(TG.text)
                    // The way out is one click, so a search that finds
                    // nothing does not have to be undone by hand.
                    if !appliedSearch.isEmpty {
                        Button("清除搜索") { search = "" }.buttonStyle(Pill())
                    } else if group != nil {
                        Button("看全部角色") { group = nil }.buttonStyle(Pill())
                    }
                }
                .frame(maxWidth: .infinity).padding(.vertical, 14)
            } else {
                ScrollView {
                    LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 6), count: 7), spacing: 6) {
                        ForEach(items) { s in
                            Button { model.selected = s.id } label: {
                                VStack(spacing: 2) {
                                    Image(nsImage: Thumbs.image(s)).frame(width: 66, height: 58)
                                    Text(s.shortName).font(.system(size: 10, weight: s.id == model.selected ? .semibold : .regular))
                                        .foregroundStyle(s.id == model.selected ? TG.link : TG.text)
                                        .lineLimit(1).frame(width: 66)
                                }.padding(.vertical, 4).padding(.horizontal, 3)
                                .background(RoundedRectangle(cornerRadius: TG.radius).fill(s.id == model.selected ? TG.lightHover : (hoverTile == s.id ? TG.bgRipple : TG.bgOver)))
                                .overlay(RoundedRectangle(cornerRadius: TG.radius).stroke(s.id == model.selected ? TG.accent : Color.clear, lineWidth: 1.5))
                                .contentShape(Rectangle())
                            }.buttonStyle(.plain).id(s.id)
                                .onHover { hoverTile = $0 ? s.id : (hoverTile == s.id ? nil : hoverTile) }
                                .focused($gridFocus, equals: s.id)
                                .focusEffect($gridFocus, equals: s.id)
                                .onKeyPress(.leftArrow) { gridFocus = neighbour(items, from: s.id, by: -1); return .handled }
                                .onKeyPress(.rightArrow) { gridFocus = neighbour(items, from: s.id, by: 1); return .handled }
                                .onKeyPress(.upArrow) { gridFocus = neighbour(items, from: s.id, by: -gridColumns); return .handled }
                                .onKeyPress(.downArrow) { gridFocus = neighbour(items, from: s.id, by: gridColumns); return .handled }
                        }
                    }.padding(.bottom, 4)
                }
                .frame(height: gridHeight)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    /// The styles shown in the gallery: the user's own first, then the built-ins.
    private var galleryItems: [Style] { model.custom.reversed() + Style.builtins }

    /// The character next to the one the keyboard is on, or the same one if
    /// the edge has been reached.
    private func neighbour(_ items: [Style], from id: String, by step: Int) -> String {
        guard let i = items.firstIndex(where: { $0.id == id }) else { return id }
        let j = i + step
        guard j >= 0, j < items.count else { return id }
        return items[j].id
    }

    /// The gallery items after the search box and the group filter.
    private var filteredItems: [Style] {
        let q = appliedSearch.trimmingCharacters(in: .whitespaces).lowercased()
        return galleryItems.filter { s in
            if let g = group, s.group != g { return false }
            guard !q.isEmpty else { return true }
            return s.shortName.lowercased().contains(q) || s.name.lowercased().contains(q)
                || s.animal.label.lowercased().contains(q) || s.animal.rawValue.contains(q)
        }
    }
}

struct StyleEditor: View {
    @ObservedObject var model: Model
    private func bind<T>(_ k: WritableKeyPath<Style, T>) -> Binding<T> { Binding(get: { model.current[keyPath: k] }, set: { v in model.edit { $0[keyPath: k] = v } }) }
    private func color(_ t: String, _ k: WritableKeyPath<Style, String>) -> some View {
        HStack { Text(t); Spacer(); ColorPicker(t, selection: Binding(get: { Color(nsColor: NSColor(hex: model.current[keyPath: k])) }, set: { c in let h = NSColor(c).hex; model.edit { $0[keyPath: k] = h } }), supportsOpacity: false).labelsHidden() }
    }
    private func slider(_ t: String, _ k: WritableKeyPath<Style, Float>, _ r: ClosedRange<Float>) -> some View {
        HStack { Text(t).frame(width: 82, alignment: .leading); Slider(value: bind(k), in: r) }
    }
    private func title(_ t: String) -> some View { TGSectionTitle(t) }

    var body: some View {
        let s = model.current, pic = s.animal == .picture
        VStack(alignment: .leading, spacing: 8) {
            HStack { Text("名称"); TextField("角色名", text: bind(\.name)).tgField() }
            if s.isBuiltin { TGNote("修改任意参数将自动创建你的专属副本并实时应用。") }
            Picker("物种", selection: Binding(get: { s.animal }, set: { a in model.edit { let old = $0.animal; if $0.word == old.word { $0.word = a.word }; $0.animal = a; if a == .fox { $0.fluff = 2.4 } else if old == .fox { $0.fluff = 1 }; $0.tailKind = .auto; $0.crest = .auto; $0.pattern = a.profile.pattern; $0.nose = a.profilePatternNeedsNose } })) {
                ForEach(Animal.allCases) { Text($0.label).tag($0) }
            }
            if pic {
                HStack {
                    Text("Emoji")
                    TextField("🐸", text: Binding(get: { s.emoji }, set: { v in model.edit { $0.emoji = v.last.map(String.init) ?? ""; $0.imageFile = nil } })).tgField().frame(width: 60)
                    Spacer()
                    Button("打开表情面板") { NSApp.orderFrontCharacterPalette(nil) }
                }
                Button("导入自定义图片…") { model.choosePicture() }
            } else {
                title("毛色与花纹")
                Picker("花纹", selection: bind(\.pattern)) { ForEach(Pattern.allCases) { Text($0.label).tag($0) } }
                color("主毛色", \.fur)
                if s.pattern != .solid || s.animal == .bear { color(s.pattern == .panda ? "黑色斑块" : (s.pattern == .belly ? "肚皮颜色" : "副毛色"), \.fur2) }
                color("耳内色", \.inner)
                title("眼型与五官")
                color("虹膜颜色", \.eye); color("瞳孔颜色", \.pupil)
                slider("眼睛大小", \.eyeSize, 0.6...1.4); slider("瞳孔大小", \.pupilSize, 0.3...0.95)
                if s.animal != .fox && s.animal != .dog && s.animal != .picture && !s.animal.isSwimmer { Toggle("显示鼻子", isOn: bind(\.nose)) }
                if s.animal.isFish {
                    title("鱼鳍与体型")
                    slider("背鳍高度", \.ears, 0.5...1.6)
                    slider("尾鳍大小", \.tail, 0.6...1.5)
                    Text("鱼的胸鳍与尾鳍由「背鳍高度 / 尾鳍大小」控制。").font(.system(size: 13)).foregroundStyle(TG.secondary)
                } else if s.animal == .shark || s.animal == .dolphin {
                    title(s.animal == .shark ? "鲨鱼鳍与体型" : "海豚鳍与体型")
                    slider("圆润体型", \.chub, 0.85...1.3)
                    slider("背鳍与胸鳍", \.ears, 0.6...1.6)
                    slider(s.animal == .shark ? "新月尾鳍" : "水平尾鳍", \.tail, 0.7...1.5)
                    Text(s.animal == .shark ? "大白鲨的标志性三角背鳍、胸鳍与新月叉尾均支持实时调节。" : "小海豚的微笑长吻、后弯背鳍与水平新月尾鳍均支持实时调节。").font(.system(size: 13)).foregroundStyle(TG.secondary)
                } else if s.animal == .turtle {
                    title("龟甲与鳍肢")
                    slider("龟甲饱满度", \.chub, 0.9...1.35)
                    slider("桨状前鳍", \.ears, 0.6...1.5)
                    color("龟甲主色", \.accessoryColor)
                    Text("小海龟的翡翠龟甲使用「龟甲主色」，腹甲与边缘使用「副毛色」。").font(.system(size: 13)).foregroundStyle(TG.secondary)
                } else if s.animal == .seal {
                    title("鳍肢与体型")
                    slider("圆润体型", \.chub, 0.9...1.4)
                    slider("头部比例", \.head, 0.85...1.25)
                    slider("前鳍肢大小", \.ears, 0.6...1.5)
                    slider("后尾鳍大小", \.tail, 0.6...1.5)
                    Text("小海豹使用柔和斑点毛色、圆润无耳头型与前后鳍肢。").font(.system(size: 13)).foregroundStyle(TG.secondary)
                } else if s.animal.isCrab {
                    title("蟹壳与螯足")
                    slider("蟹壳宽扁度", \.chub, 0.85...1.3)
                    slider("螯足大小", \.ears, 0.6...1.5)
                    color("螯足颜色", \.accessoryColor)
                    Text("花蟹的壳与双螯使用「蟹壳宽扁度 / 螯足大小」控制，八条腿向两侧扇形张开。").font(.system(size: 13)).foregroundStyle(TG.secondary)
                } else if s.animal.isFrog {
                    title("蹲踞后腿与体型")
                    slider("圆润体型", \.chub, 0.9...1.35)
                    slider("后腿粗壮度", \.ears, 0.7...1.5)
                    color("腹肚颜色", \.accessoryColor)
                    Text("绿蛙以蹲踞姿态用巨大的后腿跳跃前进，舌头会弹出。").font(.system(size: 13)).foregroundStyle(TG.secondary)
                } else if s.animal.isSquirrel {
                    title("蓬尾与体型")
                    slider("尾巴蓬松", \.fluff, 1.6...3.4)
                    slider("头部比例", \.head, 0.9...1.25)
                    slider("耳朵比例", \.ears, 0.8...1.6)
                    Text("松鼠以蹲坐姿态抱着大蓬尾，前爪在胸前；尾巴蓬松度可实时调节。").font(.system(size: 13)).foregroundStyle(TG.secondary)
                } else if s.animal == .pig {
                    title("猪鼻与体型")
                    slider("圆润体型", \.chub, 0.9...1.4)
                    slider("头部比例", \.head, 0.9...1.25)
                    color("猪鼻颜色", \.accessoryColor)
                    Text("小猪的扁猪鼻盘与卷尾由「猪鼻颜色 / 圆润体型」控制。").font(.system(size: 13)).foregroundStyle(TG.secondary)
                } else if s.animal == .hedgehog {
                    title("背刺与体型")
                    slider("圆润体型", \.chub, 0.9...1.4)
                    slider("背刺高度", \.ears, 0.7...1.6)
                    color("背刺颜色", \.accessoryColor)
                    Text("小刺猬低伏着身子，背上簌簌的尖刺由「背刺高度」控制。").font(.system(size: 13)).foregroundStyle(TG.secondary)
                } else if s.animal.isGiraffe {
                    title("长颈与体型")
                    slider("颈部修长度", \.head, 0.85...1.35)
                    slider("长腿比例", \.ears, 0.7...1.5)
                    color("斑纹与蹄色", \.accessoryColor)
                    Text("长颈鹿的极长脖子、细长腿与头顶骨角都随「颈部修长度 / 长腿比例」实时变化。").font(.system(size: 13)).foregroundStyle(TG.secondary)
                } else if s.animal.isBird {
                    title(s.animal == .penguin ? "企鹅体型与配色" : (s.animal == .owl ? "猫头鹰羽簇与体型" : "羽冠 · 尾羽 · 体型"))
                    slider("圆润体型", \.chub, 0.9...1.35)
                    if s.animal != .penguin { slider(s.animal == .owl ? "耳羽簇高度" : "鸡冠高度", \.ears, 0.5...1.6) }
                    slider("尾羽长度", \.tail, 0.6...1.5)
                    color(s.animal == .penguin ? "颈侧金斑颜色" : (s.animal == .owl ? "翅膀与羽簇颜色" : "鸡冠与肉垂颜色"), \.accessoryColor)
                } else {
                    title("耳型 · 尾型 · 体型")
                    slider("圆润体型", \.chub, 0.8...1.35); slider("头部比例", \.head, 0.8...1.25)
                    slider("耳朵比例", \.ears, 0.5...1.5); slider("尾巴长度", \.tail, 0.4...1.3)
                    Picker("尾型", selection: bind(\.tailKind)) { ForEach(TailKind.allCases) { Text($0.label).tag($0) } }
                    if s.resolvedTail != .puff { slider("尾巴蓬松", \.fluff, 0.8...3) }
                }
                title("背饰 · 头饰")
                Picker("背刺/背板/颈盾", selection: bind(\.crest)) { ForEach(Crest.allCases) { Text($0.label).tag($0) } }
                if s.resolvedCrest != .none && s.accessory == .none { color("背饰颜色", \.accessoryColor) }
                title("配饰")
                Picker("穿戴", selection: bind(\.accessory)) { ForEach(Accessory.allCases) { Text($0.label).tag($0) } }
                if s.accessory != .none { color("配饰颜色", \.accessoryColor) }
            }
            title("贴纸描边与台词")
            color("描边颜色", \.outline); slider("描边粗细", \.outlineWidth, 0...2)
            HStack { Text("叫声气泡"); TextField("MEOW!", text: Binding(get: { s.word }, set: { v in model.edit { $0.word = String(v.prefix(10)) } })).tgField() }
            color("爱心/星星色", \.accent)
        }.tgControls().frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct CursorSettings: View {
    @ObservedObject var model: Model
    var body: some View {
        VStack(alignment: .leading, spacing: 11) {
            sliderRow("宠物尺寸", value: $model.size, range: 36...150)
            sliderRow("宠物透明度", value: $model.opacity, range: 0.3...1)
            Divider()
            TGSectionTitle("原始鼠标指针")
            HStack {
                Text("系统指针大小").lineLimit(1)
                Spacer(minLength: 8)
                Text(String(format: "%.2f×", model.pointerSize))
                    .font(.system(size: 13, design: .monospaced))
                    .foregroundStyle(TG.link)
            }
            Slider(value: $model.pointerSize, in: SystemPointerSize.minimum...SystemPointerSize.maximum) { editing in
                model.pointerEditing = editing
                if !editing { model.commitPointerSize() }
            }
            .disabled(model.followSystemPointer)
            Flow(gap: 5, centered: false) {
                ForEach(SystemPointerSize.steps, id: \.value) { s in
                    Button(s.label) { model.pointerSize = s.value }.buttonStyle(Pill(on: abs(model.pointerSize - s.value) < 0.02))
                }
            }
            .disabled(model.followSystemPointer)
            Toggle("跟随系统指针大小", isOn: $model.followSystemPointer)
            TGNote("原始鼠标大小默认 1.0，可调范围 0.5 到 10。此处修改会同步到系统指针；关闭「隐藏系统默认箭头」后即可看到效果。跟随系统时只读取系统当前大小，不改写它。")
            Divider()
            TGSectionTitle("指针颜色")
            Toggle("使用自定义指针颜色", isOn: $model.customizePointer)
            HStack(spacing: 8) {
                Text("内部颜色").lineLimit(1).fixedSize()
                Spacer(minLength: 8)
                ColorPicker("内部颜色", selection: Binding(
                    get: { Color(nsColor: NSColor(hex: model.pointerFill)) },
                    set: { c in model.pointerFill = NSColor(c).hex }
                ), supportsOpacity: false).labelsHidden()
            }
            .disabled(!model.customizePointer)
            HStack(spacing: 8) {
                Text("边框颜色").lineLimit(1).fixedSize()
                Spacer(minLength: 8)
                ColorPicker("边框颜色", selection: Binding(
                    get: { Color(nsColor: NSColor(hex: model.pointerOutline)) },
                    set: { c in model.pointerOutline = NSColor(c).hex }
                ), supportsOpacity: false).labelsHidden()
            }
            .disabled(!model.customizePointer)
            TGNote("指针颜色是 macOS 辅助功能里的同一项设置：内部颜色是箭头本身的颜色，边框颜色是描边。关闭开关即恢复系统默认的黑箭头白边。")
            Divider()
            TGSectionTitle("指针移动速度")
            Toggle("由本应用设置移动速度", isOn: $model.customizePointerSpeed)
            HStack {
                Text("跟踪速度").lineLimit(1)
                Spacer(minLength: 8)
                Text(String(format: "%.1f", model.pointerSpeed))
                    .font(.system(size: 13, design: .monospaced))
                    .foregroundStyle(TG.link)
            }
            Slider(value: $model.pointerSpeed, in: SystemPointerSpeed.minimum...SystemPointerSpeed.maximum, step: 0.5)
            .disabled(!model.customizePointerSpeed)
            TGNote("跟踪速度与「系统设置 › 鼠标 › 跟踪速度」是同一个值，范围 0 到 10。关闭开关则只读取系统当前值，不改写它。")
            Divider()
            Toggle("隐藏系统默认箭头", isOn: $model.hidePointer)
            Toggle("点击位置显示圆点", isOn: $model.showDot).disabled(!model.hidePointer)
            Toggle("打字时自动避让", isOn: $model.hideTyping)
            Toggle("空闲时自动打盹睡觉", isOn: $model.naps)
            Toggle("窗口顶栏攀爬（Window Perching）", isOn: $model.windowPerching)
            Toggle("桌面宠物显示骨骼", isOn: $model.showBones)
            Divider()
            Toggle("启用互动音效", isOn: Binding(get: { model.sounds }, set: { model.sounds = $0; model.sound(.meow) }))
            HStack(spacing: 8) {
                Text("音量").lineLimit(1).fixedSize()
                Slider(value: $model.soundVolume, in: 0...1) { if !$0 { model.sound(.meow) } }
            }.disabled(!model.sounds)
            Divider()
            Toggle("开机自动启动", isOn: Binding(get: { model.atLogin }, set: { model.atLogin = $0 }))
            if let e = model.loginError { Text(e).font(.system(size: 13)).foregroundStyle(TG.danger) }
            Divider()
            TGNote("快捷键：⌃⌥⌘C 可全局快速暂停/恢复桌面宠物。")
        }.tgControls().frame(maxWidth: .infinity, alignment: .leading)
    }

    /// A label that stays on one line, with the slider taking the rest of the row.
    private func sliderRow(_ title: String, value: Binding<Double>, range: ClosedRange<Double>) -> some View {
        HStack(spacing: 8) {
            Text(title).lineLimit(1).fixedSize()
            Slider(value: value, in: range)
        }
    }
}

// MARK: - Tab 3: Mechanism (骨骼与机制)

struct MechanismStageView: NSViewRepresentable {
    let model: Model
    let state: ControlCenterState

    final class MechHost: NSView {
        let cat = CatView(frame: .zero)
        let anim = Animator()
        var model: Model!
        var state: ControlCenterState!
        var link: CADisplayLink?
        var last: CFTimeInterval = 0
        private var playingT: Float = 0
        private var lastAct: Act = .walk

        override init(frame: NSRect) { super.init(frame: frame); addSubview(cat) }
        required init?(coder: NSCoder) { fatalError() }
        override func layout() { super.layout(); cat.frame = bounds }
        override func viewDidMoveToWindow() {
            link?.invalidate(); link = nil
            if window != nil {
                link = displayLink(target: self, selector: #selector(tick(_:)))
                link?.preferredFrameRateRange = CAFrameRateRange(minimum: 30, maximum: 60, preferred: 60)
                link?.add(to: .main, forMode: .common)
            }
        }
        override func mouseDragged(with e: NSEvent) {
            state.mechHeading = wrapAngle(state.mechHeading + Float(e.deltaX) * 0.015)
        }
        override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
        override var mouseDownCanMoveWindow: Bool { false }

        @objc func tick(_ l: CADisplayLink) {
            guard let w = window, w.isVisible, !w.isMiniaturized, !isHiddenOrHasHiddenAncestor else { return }
            let dt = last == 0 ? 1 / 60.0 : min(0.05, l.timestamp - last); last = l.timestamp
            let act = state.mechAct
            let dur = act.cycleDuration
            if act != lastAct {
                lastAct = act
                anim.play(act, restart: true)
                playingT = dur * Float(state.mechFrame) / 24.0
            }
            anim.heading = state.mechHeading
            anim.gait = act == .run ? 2.6 : 1.6
            if state.mechPlaying {
                playingT = (playingT + Float(dt) * state.mechSpeed).truncatingRemainder(dividingBy: dur)
                let frameIdx = Int((playingT / dur) * 24.0) % 24
                if frameIdx != state.mechFrame {
                    DispatchQueue.main.async { self.state.mechFrame = frameIdx }
                }
                anim.seek(playingT)
            } else {
                playingT = dur * Float(state.mechFrame) / 24.0
                anim.seek(playingT)
            }
            cat.render(anim, model.current, bones: state.mechBones)
        }
    }

    func makeNSView(context: Context) -> MechHost {
        let h = MechHost(frame: .zero); h.model = model; h.state = state; return h
    }
    func updateNSView(_ nsView: MechHost, context: Context) {}
}

struct MechanismTab: View {
    @ObservedObject var model: Model
    @ObservedObject var state: ControlCenterState

    private let compassAngles: [(String, Float)] = [
        ("↖", 2.35),  ("↑", 1.57),  ("↗", 0.78),
        ("←", 3.14),  ("●", -2.30), ("→", 0.0),
        ("↙", -2.35), ("↓", -1.57), ("↘", -0.78)
    ]

    var body: some View {
        HStack(alignment: .top, spacing: 16) {
            // Left: centered preview stage + 24-frame timeline controls
            VStack(spacing: 12) {
                ZStack(alignment: .topLeading) {
                    RoundedRectangle(cornerRadius: TG.radius).fill(TG.stage)
                        .overlay(RoundedRectangle(cornerRadius: TG.radius).stroke(TG.separator, lineWidth: 1))
                    ZStack {
                        Ellipse().fill(TG.shadow).frame(width: 280, height: 112).offset(y: 78)
                        MechanismStageView(model: model, state: state).frame(width: 440, height: 400).offset(y: -12)
                    }.frame(maxWidth: .infinity, maxHeight: .infinity).clipped()

                    HStack(spacing: 10) {
                        Text(state.mechAct.label).font(.system(size: 14, weight: .semibold)).foregroundStyle(TG.text)
                        Text("第 \(state.mechFrame + 1) / 24 帧").font(.system(size: 12, design: .monospaced)).foregroundStyle(TG.secondary)
                        Spacer()
                        HStack(spacing: 8) {
                            Label("脊柱", systemImage: "circle.fill").foregroundStyle(Color(nsColor: NSColor(hex: Palette.Semantic.spine)))
                            Label("四肢", systemImage: "circle.fill").foregroundStyle(Color(nsColor: NSColor(hex: Palette.Semantic.limb)))
                            Label("末梢", systemImage: "circle.fill").foregroundStyle(Color(nsColor: NSColor(hex: Palette.Semantic.tip)))
                        }.font(.system(size: 11))
                    }.padding(12)
                }.frame(height: 390)

                // 24-frame scrubber & playback bar
                VStack(spacing: 10) {
                    HStack(spacing: 10) {
                        Text("24 帧进度").font(.system(size: 13, weight: .medium)).foregroundStyle(TG.text)
                        Slider(value: Binding(get: { Double(state.mechFrame) }, set: {
                            state.mechPlaying = false
                            state.mechFrame = Int($0.rounded())
                        }), in: 0...23, step: 1)
                        Text("\(String(format: "%02d", state.mechFrame + 1))/24").font(.system(size: 12, design: .monospaced)).frame(width: 44)
                    }
                    HStack(spacing: 8) {
                        Button("上一帧") {
                            state.mechPlaying = false
                            state.mechFrame = (state.mechFrame + 23) % 24
                        }.buttonStyle(Pill())
                        Button(state.mechPlaying ? "暂停" : "播放") {
                            state.mechPlaying.toggle()
                        }.buttonStyle(Pill(on: state.mechPlaying))
                        Button("下一帧") {
                            state.mechPlaying = false
                            state.mechFrame = (state.mechFrame + 1) % 24
                        }.buttonStyle(Pill())
                        Divider().frame(height: 18)
                        ForEach([Float(0.25), 0.5, 1.0], id: \.self) { spd in
                            Button(spd == 1.0 ? "1x" : (spd == 0.5 ? "0.5x" : "0.25x")) { state.mechSpeed = spd }
                                .buttonStyle(Pill(on: abs(state.mechSpeed - spd) < 0.01))
                        }
                        Spacer()
                        Toggle("显示骨骼", isOn: $state.mechBones)
                    }
                }
                .tgControls()
                .padding(14)
                .background(RoundedRectangle(cornerRadius: TG.radius).fill(TG.bg))
                .overlay(RoundedRectangle(cornerRadius: TG.radius).stroke(TG.separator, lineWidth: 1))
            }.frame(maxWidth: .infinity)

            // Right: 20-action selector + 3×3 compass wheel
            VStack(alignment: .leading, spacing: 14) {
                VStack(alignment: .leading, spacing: 8) {
                    TGSectionTitle("动作")
                    LazyVGrid(columns: [GridItem(.flexible(), spacing: 6), GridItem(.flexible(), spacing: 6)], spacing: 6) {
                        ForEach(Act.featured) { a in
                            Button {
                                state.mechAct = a
                                model.sound(a)
                            } label: {
                                Text(a.label)
                                    .font(.system(size: 12, weight: state.mechAct == a ? .semibold : .regular))
                                    .foregroundStyle(state.mechAct == a ? TG.onAccent : TG.link)
                                    .lineLimit(1)
                                    .frame(maxWidth: .infinity).frame(height: 28)
                                    .background(RoundedRectangle(cornerRadius: TG.radius).fill(state.mechAct == a ? TG.accent : TG.bgOver))
                            }.buttonStyle(.plain)
                        }
                    }
                }
                .padding(12)
                .background(RoundedRectangle(cornerRadius: TG.radius).fill(TG.bg))
                .overlay(RoundedRectangle(cornerRadius: TG.radius).stroke(TG.separator, lineWidth: 1))

                VStack(alignment: .leading, spacing: 8) {
                    TGSectionTitle("朝向")
                    LazyVGrid(columns: Array(repeating: GridItem(.fixed(44), spacing: 6), count: 3), spacing: 6) {
                        ForEach(0..<9, id: \.self) { idx in
                            let item = compassAngles[idx]
                            let selected = abs(wrapAngle(state.mechHeading - item.1)) < 0.25
                            Button {
                                state.mechHeading = item.1
                            } label: {
                                Text(item.0)
                                    .font(.system(size: 15, weight: .semibold))
                                    .foregroundStyle(selected ? TG.onAccent : TG.link)
                                    .frame(width: 44, height: 34)
                                    .background(RoundedRectangle(cornerRadius: TG.radius).fill(selected ? TG.accent : TG.bgOver))
                            }.buttonStyle(.plain)
                        }
                    }
                }
                .padding(12)
                .background(RoundedRectangle(cornerRadius: TG.radius).fill(TG.bg))
                .overlay(RoundedRectangle(cornerRadius: TG.radius).stroke(TG.separator, lineWidth: 1))
            }.frame(width: 310)
        }
        .padding(16)
        .background(TG.bg)
    }
}

// MARK: - Tab 4: Sprite Sheet (帧动画表)

struct SpriteSheetTab: View {
    @ObservedObject var model: Model
    @ObservedObject var state: ControlCenterState
    @State private var renderedFrames: [NSImage] = []
    @State private var exportNotice: String?
    @State private var generating = false
    @State private var exporting = false
    @State private var generation = 0
    @State private var sheetWork: DispatchWorkItem?

    private let headingOptions: [(String, Float)] = [
        ("默认左前 (-132°)", -2.3),
        ("正右 (0°)", 0),
        ("正前 (-90°)", -1.57),
        ("正左 (180°)", 3.14),
        ("正后 (90°)", 1.57)
    ]

    var body: some View {
        VStack(spacing: 12) {
            HStack(spacing: 12) {
                Picker("动作", selection: $state.sheetAct) {
                    ForEach(Act.featured) { a in Text(a.label).tag(a) }
                }.frame(width: 240)

                Picker("朝向", selection: $state.sheetHeading) {
                    ForEach(headingOptions, id: \.1) { opt in Text(opt.0).tag(opt.1) }
                }.frame(width: 170)

                Toggle("包含骨骼层", isOn: $state.sheetBones)

                Spacer()

                Button(exporting ? "正在导出…" : "导出 24 帧透明 PNG 精灵图") {
                    exportSheet()
                }.buttonStyle(Pill(on: true)).disabled(exporting)
            }
            .tgControls()
            .padding(12)
            .background(RoundedRectangle(cornerRadius: TG.radius).fill(TG.bg))
            .overlay(RoundedRectangle(cornerRadius: TG.radius).stroke(TG.separator, lineWidth: 1))

            if let notice = exportNotice {
                HStack {
                    Image(systemName: "checkmark.circle.fill").foregroundStyle(.green)
                    Text(notice).font(.system(size: 12))
                    Spacer()
                }.padding(.horizontal, 4)
            } else if generating && renderedFrames.isEmpty {
                TGNote("正在生成 24 帧预览…")
            }

            ScrollView {
                LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 10), count: 6), spacing: 10) {
                    ForEach(0..<renderedFrames.count, id: \.self) { idx in
                        Button {
                            state.jumpToMechanism(act: state.sheetAct, frame: idx, heading: state.sheetHeading, bones: state.sheetBones)
                        } label: {
                            VStack(spacing: 4) {
                                ZStack(alignment: .topLeading) {
                                    RoundedRectangle(cornerRadius: TG.radius).fill(TG.stage)
                                        .overlay(RoundedRectangle(cornerRadius: TG.radius).stroke(TG.separator, lineWidth: 1))
                                    Image(nsImage: renderedFrames[idx])
                                        .resizable()
                                        .scaledToFit()
                                        .padding(4)
                                    Text("#\(idx + 1)")
                                        .font(.system(size: 10, weight: .semibold, design: .monospaced))
                                        .padding(.horizontal, 5).padding(.vertical, 2)
                                        .foregroundStyle(TG.link)
                                        .background(RoundedRectangle(cornerRadius: TG.radiusSmall).fill(TG.lightHover))
                                        .padding(5)
                                }.frame(height: 118)
                            }
                        }
                        .buttonStyle(.plain)
                        .help("点击跳转到「骨骼与机制」第 \(idx + 1) 帧")
                    }
                }
            }

            TGNote("点击任意帧即可跳转到「骨骼与机制」对应帧进行单帧检查；导出为 6×4 透明背景 PNG。")
        }
        .padding(16)
        .background(TG.bg)
        .onAppear { regenerate() }
        .onChange(of: state.sheetAct) { _, _ in regenerate() }
        .onChange(of: state.sheetHeading) { _, _ in regenerate() }
        .onChange(of: state.sheetBones) { _, _ in regenerate() }
        .onChange(of: model.selected) { _, _ in regenerate() }
        .onChange(of: model.custom) { _, _ in regenerate() }
        .onDisappear { sheetWork?.cancel() }
    }

    private func sheetKey(_ style: Style) -> String {
        "\(style)|\(state.sheetAct.rawValue)|\(state.sheetHeading)|\(state.sheetBones)"
    }

    private func regenerate() {
        let style = model.current
        let key = sheetKey(style)
        if let cached = SheetCache.frames(for: key) {
            sheetWork?.cancel()
            renderedFrames = cached
            generating = false
            return
        }
        generation += 1
        let token = generation
        generating = true
        sheetWork?.cancel()
        let act = state.sheetAct, heading = state.sheetHeading, bones = state.sheetBones
        let work = DispatchWorkItem {
            let imgs = Still.frames(style, act: act, heading: heading, count: 24, scale: 0.75, bones: bones)
            let frames = imgs.map { NSImage(cgImage: $0, size: NSSize(width: 140, height: 128)) }
            DispatchQueue.main.async {
                guard token == generation else { return }
                SheetCache.store(frames, for: key)
                renderedFrames = frames
                generating = false
            }
        }
        sheetWork = work
        // The emoji sticker draws with AppKit, which stays on the main thread.
        if style.animal == .picture { DispatchQueue.main.async(execute: work) }
        else { DispatchQueue.global(qos: .userInitiated).async(execute: work) }
    }

    private func exportSheet() {
        let style = model.current
        guard let url = Still.chooseSpriteSheetURL(style, act: state.sheetAct) else { return }
        exporting = true
        exportNotice = nil
        let act = state.sheetAct, heading = state.sheetHeading, bones = state.sheetBones
        let finish: (Bool) -> Void = { ok in
            exporting = false
            exportNotice = ok ? "已导出：\(url.lastPathComponent)" : "导出失败"
        }
        if style.animal == .picture {
            finish(Still.writeSpriteSheet(style, act: act, heading: heading, bones: bones, to: url))
        } else {
            DispatchQueue.global(qos: .userInitiated).async {
                let ok = Still.writeSpriteSheet(style, act: act, heading: heading, bones: bones, to: url)
                DispatchQueue.main.async { finish(ok) }
            }
        }
    }
}

/// Last sprite-sheet preview, so leaving the page and coming back does not redraw 24 frames.
private enum SheetCache {
    private static var key = ""
    private static var images: [NSImage] = []
    static func frames(for k: String) -> [NSImage]? { k == key && !images.isEmpty ? images : nil }
    static func store(_ frames: [NSImage], for k: String) { key = k; images = frames }
}
