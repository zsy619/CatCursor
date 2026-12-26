import AppKit
import SwiftUI
import UniformTypeIdentifiers

private let gold = Color(nsColor: NSColor(hex: "E5B437"))
private let pageBg = Color(nsColor: NSColor(hex: "ECECE9"))
private let cardBg = Color(nsColor: NSColor(hex: "F7F7F5"))

struct Pill: ButtonStyle {
    var on = false
    func makeBody(configuration c: Configuration) -> some View {
        c.label.font(.system(size: 12, weight: on ? .semibold : .medium)).lineLimit(1).fixedSize()
            .padding(.horizontal, 11).frame(height: 27)
            .background(Capsule().fill(on ? gold : (c.isPressed ? Color.black.opacity(0.12) : cardBg)))
            .foregroundStyle(.black).contentShape(Capsule())
    }
}

/// Shared state across the 4 native NSTabView tabs.
final class ControlCenterState: ObservableObject {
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

    weak var tabView: NSTabView?

    func jumpToMechanism(act: Act, frame: Int, heading: Float, bones: Bool) {
        mechAct = act
        mechFrame = max(0, min(23, frame))
        mechHeading = heading
        mechBones = bones
        mechPlaying = false
        tabView?.selectTabViewItem(at: 2)
    }

    func triggerPlayground(_ act: Act) {
        playgroundTrigger = (act, playgroundTrigger.nonce + 1)
    }
}

/// Native 4-tab NSTabView controller for 「喵趣光标 · CatCursor 控制中心」.
final class ControlCenterController: NSViewController {
    let model: Model
    let overlay: Overlay
    let state = ControlCenterState()
    private let tabView = NSTabView()

    init(model: Model, overlay: Overlay) {
        self.model = model
        self.overlay = overlay
        super.init(nibName: nil, bundle: nil)
    }
    required init?(coder: NSCoder) { fatalError() }

    override func loadView() {
        let root = NSView(frame: NSRect(x: 0, y: 0, width: 1020, height: 760))
        root.wantsLayer = true
        root.layer?.backgroundColor = NSColor(hex: "ECECE9").cgColor

        tabView.translatesAutoresizingMaskIntoConstraints = false
        tabView.tabViewType = .topTabsBezelBorder
        tabView.font = .systemFont(ofSize: 13, weight: .medium)
        state.tabView = tabView

        let tabs: [(String, AnyView)] = [
            ("游乐场 · Playground", AnyView(PlaygroundTab(model: model, overlay: overlay, state: state))),
            ("捏脸工坊 · Make Your Own", AnyView(WorkshopTab(model: model))),
            ("骨骼与机制 · Mechanism", AnyView(MechanismTab(model: model, state: state))),
            ("帧动画表 · Sprite Sheet", AnyView(SpriteSheetTab(model: model, state: state)))
        ]

        for (title, view) in tabs {
            let item = NSTabViewItem(identifier: title)
            item.label = title
            let host = NSHostingView(rootView: view.preferredColorScheme(.light).tint(gold))
            item.view = host
            tabView.addTabViewItem(item)
        }

        root.addSubview(tabView)
        NSLayoutConstraint.activate([
            tabView.leadingAnchor.constraint(equalTo: root.leadingAnchor, constant: 10),
            tabView.trailingAnchor.constraint(equalTo: root.trailingAnchor, constant: -10),
            tabView.topAnchor.constraint(equalTo: root.topAnchor, constant: 8),
            tabView.bottomAnchor.constraint(equalTo: root.bottomAnchor, constant: -10),
        ])
        self.view = root
    }
}

// MARK: - Shared Helpers

struct Flow: Layout {
    var gap: CGFloat = 6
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
            var px = (w - total) / 2
            let h = r.map(\.1.height).max() ?? 0
            for (i, z) in r { out[i] = CGRect(x: px, y: y, width: z.width, height: z.height); px += z.width + gap }
            y += h + gap
        }
        return (CGSize(width: w, height: max(0, y - gap)), out)
    }
    func sizeThatFits(proposal p: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize { place(p.width ?? 480, subviews).0 }
    func placeSubviews(in b: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        for (i, r) in place(b.width, subviews).1.enumerated() {
            subviews[i].place(at: CGPoint(x: b.minX + r.minX, y: b.minY + r.minY), proposal: .init(r.size))
        }
    }
}

enum Thumbs {
    private static var cache: [String: NSImage] = [:]
    static func image(_ s: Style) -> NSImage {
        let key = "\(s)"; if let i = cache[key] { return i }
        if cache.count > 150 { cache.removeAll() }
        let crop = s.animal == .picture ? CGRect(x: 52, y: 40, width: 136, height: 136) : CGRect(x: 52, y: 38, width: 142, height: 142)
        let i = Still.image(s, heading: -2.2, scale: 1.4, crop: crop).map { NSImage(cgImage: $0, size: NSSize(width: 72, height: 72)) } ?? NSImage()
        cache[key] = i; return i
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
            layer?.cornerRadius = 14
            layer?.masksToBounds = true
            addSubview(cat)
            follower.jump(to: CGPoint(x: 200, y: 150))
        }
        required init?(coder: NSCoder) { fatalError() }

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
            // Desktop wallpaper gradient
            let bg = CGGradient(colorsSpace: CGColorSpaceCreateDeviceRGB(), colors: [NSColor(hex: "F5F3EE").cgColor, NSColor(hex: "E6E3DA").cgColor] as CFArray, locations: [0, 1])!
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
            c.addPath(wp); c.setFillColor(NSColor.white.withAlphaComponent(0.92).cgColor); c.fillPath()
            c.restoreGState()
            c.addPath(wp); c.setStrokeColor(NSColor(white: 0, alpha: 0.12).cgColor); c.setLineWidth(1); c.strokePath()

            // Titlebar strip
            let bar = CGRect(x: wr.minX, y: wr.maxY - 24, width: wr.width, height: 24)
            c.setFillColor(NSColor(hex: "EAEAE6").cgColor)
            c.fill(bar)
            let dots: [(CGFloat, String)] = [(12, "FF5F57"), (26, "FEBC2E"), (40, "28C840")]
            for (ox, hex) in dots {
                c.setFillColor(NSColor(hex: hex).cgColor)
                c.fillEllipse(in: CGRect(x: wr.minX + ox - 4, y: wr.maxY - 16, width: 8, height: 8))
            }
            let titleAttr: [NSAttributedString.Key: Any] = [.font: NSFont.systemFont(ofSize: 10.5, weight: .medium), .foregroundColor: NSColor(white: 0.35, alpha: 1)]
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
            c.setFillColor(NSColor(hex: "E5B437").cgColor); c.fill(yr)
            c.setStrokeColor(NSColor(hex: "B98A1E").cgColor); c.setLineWidth(1.2)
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
        return h
    }
    func updateNSView(_ nsView: SandboxHost, context: Context) {}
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
                    Text("游乐场 · 桌面沙盒测试").font(.system(size: 16, weight: .bold))
                    Text("当前角色：\(model.current.displayName) · 拖动毛线球或在右侧窗口顶栏悬停体验攀爬").font(.system(size: 11.5)).foregroundStyle(.secondary)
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
                    .overlay(RoundedRectangle(cornerRadius: 14).stroke(Color.black.opacity(0.08), lineWidth: 1))
                HStack(spacing: 6) {
                    Text("微缩桌面沙盒 · 移动/点击/拖拽毛线球")
                        .font(.system(size: 11, weight: .medium))
                        .padding(.horizontal, 10).padding(.vertical, 4)
                        .background(Capsule().fill(Color.white.opacity(0.82)))
                    Button("抛掷沙盒毛线球") { state.playgroundYarnResetNonce += 1 }
                        .buttonStyle(Pill())
                }.padding(10)
            }

            // 12-action quick trigger grid + live controls
            HStack(alignment: .top, spacing: 14) {
                VStack(alignment: .leading, spacing: 8) {
                    Text("12 格动作快捷触发").font(.system(size: 13, weight: .bold))
                    LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 8), count: 4), spacing: 8) {
                        ForEach(Act.quickBar) { a in
                            Button {
                                state.triggerPlayground(a)
                                model.sound(a)
                            } label: {
                                Text(a.label)
                                    .font(.system(size: 11.5, weight: .medium))
                                    .lineLimit(1)
                                    .frame(maxWidth: .infinity)
                                    .frame(height: 30)
                                    .background(RoundedRectangle(cornerRadius: 8).fill(cardBg))
                                    .overlay(RoundedRectangle(cornerRadius: 8).stroke(Color.black.opacity(0.08), lineWidth: 1))
                            }.buttonStyle(.plain)
                        }
                    }
                }
                .padding(14)
                .background(RoundedRectangle(cornerRadius: 14).fill(Color.white.opacity(0.65)))
                .frame(maxWidth: .infinity)

                VStack(alignment: .leading, spacing: 10) {
                    Text("实时桌面控制").font(.system(size: 13, weight: .bold))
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
                .font(.system(size: 12.5))
                .toggleStyle(.checkbox)
                .padding(14)
                .background(RoundedRectangle(cornerRadius: 14).fill(cardBg))
                .frame(width: 310)
            }
            Spacer(minLength: 0)
        }
        .padding(16)
        .background(pageBg)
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
    @State private var confirmDelete: Style?
    /// The gallery search text.
    @State private var search = ""
    /// The gallery group filter; nil means every group.
    @State private var group: AnimalGroup?

    var body: some View {
        VStack(spacing: 10) {
            HStack(alignment: .top, spacing: 16) {
                VStack(spacing: 10) {
                    ZStack(alignment: .bottomTrailing) {
                        ZStack {
                            Ellipse().fill(Color.black.opacity(0.055)).frame(width: 300, height: 120).offset(y: 72)
                            StageView(stage: stage, model: model).frame(width: 420, height: 380).offset(y: -18)
                        }.frame(maxWidth: .infinity).frame(height: 310).clipped()
                        HStack(spacing: 6) {
                            Text("拖拽旋转朝向").font(.system(size: 11)).foregroundStyle(.secondary)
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
                    ScrollView {
                        Group {
                            if subTab == 0 { StyleEditor(model: model) }
                            else { CursorSettings(model: model) }
                        }.padding(14)
                    }
                    .background(RoundedRectangle(cornerRadius: 14).fill(cardBg))
                }.frame(width: 330)
            }

            gallery
        }
        .padding(16)
        .background(pageBg)
        .confirmationDialog("确定删除「\(confirmDelete?.displayName ?? "")」？", isPresented: Binding(get: { confirmDelete != nil }, set: { if !$0 { confirmDelete = nil } })) {
            Button("删除自定义样式", role: .destructive) { if let s = confirmDelete { model.remove(s) }; confirmDelete = nil }
        } message: { Text("删除后无法恢复。") }
    }

    /// The gallery. With 86 characters a single scrolling strip is unusable, so the
    /// gallery is a searchable, grouped grid instead.
    private var gallery: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 8) {
                Text("\(Style.builtins.count) 个内置预设 & 自定义角色").font(.system(size: 12.5, weight: .bold))
                Spacer()
                Button("随机惊喜") { model.add(.random()) }.buttonStyle(Pill())
                Button("复制当前角色") { model.duplicate() }.buttonStyle(Pill())
                if !model.current.isBuiltin { Button("删除") { confirmDelete = model.current }.buttonStyle(Pill()) }
            }
            // Search: the fastest way to reach one of many characters.
            HStack(spacing: 6) {
                Image(nsImage: NSImage(systemSymbolName: "magnifyingglass", accessibilityDescription: "") ?? NSImage())
                    .resizable().frame(width: 13, height: 13).foregroundStyle(.secondary)
                TextField("搜索角色名称…", text: $search)
                    .textFieldStyle(.plain)
                    .frame(height: 24)
                if !search.isEmpty { Button("清除") { search = "" }.buttonStyle(Pill()) }
            }
            .padding(.horizontal, 8).padding(.vertical, 2)
            .background(RoundedRectangle(cornerRadius: 8).fill(cardBg))

            // Group filters. The counts keep the tabs honest about what is inside.
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 5) {
                    ForEach(AnimalGroup.allCases) { g in
                        let n = galleryItems.filter { $0.group == g }.count
                        if n > 0 {
                            Button { group = g } label: {
                                Text("\(g.label) \(n)").font(.system(size: 11.5, weight: group == g ? .bold : .medium))
                                    .padding(.horizontal, 9).frame(height: 24)
                                    .background(Capsule().fill(group == g ? gold : cardBg))
                            }.buttonStyle(.plain)
                        }
                    }
                    Button { group = nil } label: {
                        Text("全部 \(galleryItems.count)").font(.system(size: 11.5, weight: group == nil ? .bold : .medium))
                            .padding(.horizontal, 9).frame(height: 24)
                            .background(Capsule().fill(group == nil ? gold : cardBg))
                    }.buttonStyle(.plain)
                }
            }

            // The grid: a fixed column count, so every character gets the same cell
            // and the whole set can be scanned at a glance.
            let items = filteredItems
            if items.isEmpty {
                Text("没有匹配「\(search)」的角色").font(.system(size: 12)).foregroundStyle(.secondary).padding(.vertical, 12)
            } else {
                ScrollView {
                    LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 6), count: 7), spacing: 6) {
                        ForEach(items) { s in
                            Button { model.selected = s.id } label: {
                                VStack(spacing: 2) {
                                    Image(nsImage: Thumbs.image(s)).frame(width: 66, height: 58)
                                    Text(s.shortName).font(.system(size: 10, weight: s.id == model.selected ? .bold : .regular)).lineLimit(1).frame(width: 66)
                                }.padding(.vertical, 4).padding(.horizontal, 3)
                                .background(RoundedRectangle(cornerRadius: 10).fill(s.id == model.selected ? gold.opacity(0.45) : cardBg)).contentShape(Rectangle())
                            }.buttonStyle(.plain).id(s.id)
                        }
                    }.padding(.bottom, 4)
                }
                .frame(height: 178)
            }
        }
    }

    /// The styles shown in the gallery: the user's own first, then the built-ins.
    private var galleryItems: [Style] { model.custom.reversed() + Style.builtins }

    /// The gallery items after the search box and the group filter.
    private var filteredItems: [Style] {
        let q = search.trimmingCharacters(in: .whitespaces).lowercased()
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
    private func title(_ t: String) -> some View { Text(t).font(.system(size: 12, weight: .bold)).padding(.top, 6) }

    var body: some View {
        let s = model.current, pic = s.animal == .picture
        VStack(alignment: .leading, spacing: 8) {
            HStack { Text("名称"); TextField("角色名", text: bind(\.name)).textFieldStyle(.roundedBorder) }
            if s.isBuiltin { Text("修改任意参数将自动创建你的专属副本并实时应用。").font(.system(size: 11)).foregroundStyle(.secondary) }
            Picker("物种", selection: Binding(get: { s.animal }, set: { a in model.edit { let old = $0.animal; if $0.word == old.word { $0.word = a.word }; $0.animal = a; if a == .fox { $0.fluff = 2.4 } else if old == .fox { $0.fluff = 1 }; $0.tailKind = .auto; $0.crest = .auto; $0.pattern = a.profile.pattern; $0.nose = a.profilePatternNeedsNose } })) {
                ForEach(Animal.allCases) { Text($0.label).tag($0) }
            }
            if pic {
                HStack {
                    Text("Emoji")
                    TextField("🐸", text: Binding(get: { s.emoji }, set: { v in model.edit { $0.emoji = v.last.map(String.init) ?? ""; $0.imageFile = nil } })).textFieldStyle(.roundedBorder).frame(width: 60)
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
                    Text("鱼的胸鳍与尾鳍由「背鳍高度 / 尾鳍大小」控制。").font(.system(size: 11)).foregroundStyle(.secondary)
                } else if s.animal == .shark || s.animal == .dolphin {
                    title(s.animal == .shark ? "鲨鱼鳍与体型" : "海豚鳍与体型")
                    slider("圆润体型", \.chub, 0.85...1.3)
                    slider("背鳍与胸鳍", \.ears, 0.6...1.6)
                    slider(s.animal == .shark ? "新月尾鳍" : "水平尾鳍", \.tail, 0.7...1.5)
                    Text(s.animal == .shark ? "大白鲨的标志性三角背鳍、胸鳍与新月叉尾均支持实时调节。" : "小海豚的微笑长吻、后弯背鳍与水平新月尾鳍均支持实时调节。").font(.system(size: 11)).foregroundStyle(.secondary)
                } else if s.animal == .turtle {
                    title("龟甲与鳍肢")
                    slider("龟甲饱满度", \.chub, 0.9...1.35)
                    slider("桨状前鳍", \.ears, 0.6...1.5)
                    color("龟甲主色", \.accessoryColor)
                    Text("小海龟的翡翠龟甲使用「龟甲主色」，腹甲与边缘使用「副毛色」。").font(.system(size: 11)).foregroundStyle(.secondary)
                } else if s.animal == .seal {
                    title("鳍肢与体型")
                    slider("圆润体型", \.chub, 0.9...1.4)
                    slider("头部比例", \.head, 0.85...1.25)
                    slider("前鳍肢大小", \.ears, 0.6...1.5)
                    slider("后尾鳍大小", \.tail, 0.6...1.5)
                    Text("小海豹使用柔和斑点毛色、圆润无耳头型与前后鳍肢。").font(.system(size: 11)).foregroundStyle(.secondary)
                } else if s.animal.isCrab {
                    title("蟹壳与螯足")
                    slider("蟹壳宽扁度", \.chub, 0.85...1.3)
                    slider("螯足大小", \.ears, 0.6...1.5)
                    color("螯足颜色", \.accessoryColor)
                    Text("花蟹的壳与双螯使用「蟹壳宽扁度 / 螯足大小」控制，八条腿向两侧扇形张开。").font(.system(size: 11)).foregroundStyle(.secondary)
                } else if s.animal.isFrog {
                    title("蹲踞后腿与体型")
                    slider("圆润体型", \.chub, 0.9...1.35)
                    slider("后腿粗壮度", \.ears, 0.7...1.5)
                    color("腹肚颜色", \.accessoryColor)
                    Text("绿蛙以蹲踞姿态用巨大的后腿跳跃前进，舌头会弹出。").font(.system(size: 11)).foregroundStyle(.secondary)
                } else if s.animal.isSquirrel {
                    title("蓬尾与体型")
                    slider("尾巴蓬松", \.fluff, 1.6...3.4)
                    slider("头部比例", \.head, 0.9...1.25)
                    slider("耳朵比例", \.ears, 0.8...1.6)
                    Text("松鼠以蹲坐姿态抱着大蓬尾，前爪在胸前；尾巴蓬松度可实时调节。").font(.system(size: 11)).foregroundStyle(.secondary)
                } else if s.animal == .pig {
                    title("猪鼻与体型")
                    slider("圆润体型", \.chub, 0.9...1.4)
                    slider("头部比例", \.head, 0.9...1.25)
                    color("猪鼻颜色", \.accessoryColor)
                    Text("小猪的扁猪鼻盘与卷尾由「猪鼻颜色 / 圆润体型」控制。").font(.system(size: 11)).foregroundStyle(.secondary)
                } else if s.animal == .hedgehog {
                    title("背刺与体型")
                    slider("圆润体型", \.chub, 0.9...1.4)
                    slider("背刺高度", \.ears, 0.7...1.6)
                    color("背刺颜色", \.accessoryColor)
                    Text("小刺猬低伏着身子，背上簌簌的尖刺由「背刺高度」控制。").font(.system(size: 11)).foregroundStyle(.secondary)
                } else if s.animal.isGiraffe {
                    title("长颈与体型")
                    slider("颈部修长度", \.head, 0.85...1.35)
                    slider("长腿比例", \.ears, 0.7...1.5)
                    color("斑纹与蹄色", \.accessoryColor)
                    Text("长颈鹿的极长脖子、细长腿与头顶骨角都随「颈部修长度 / 长腿比例」实时变化。").font(.system(size: 11)).foregroundStyle(.secondary)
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
            HStack { Text("叫声气泡"); TextField("MEOW!", text: Binding(get: { s.word }, set: { v in model.edit { $0.word = String(v.prefix(10)) } })).textFieldStyle(.roundedBorder) }
            color("爱心/星星色", \.accent)
        }.font(.system(size: 12.5)).frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct CursorSettings: View {
    @ObservedObject var model: Model
    var body: some View {
        VStack(alignment: .leading, spacing: 11) {
            HStack { Text("宠物尺寸").frame(width: 72, alignment: .leading); Slider(value: $model.size, in: 36...150) }
            HStack { Text("宠物透明度").frame(width: 72, alignment: .leading); Slider(value: $model.opacity, in: 0.3...1) }
            Divider()
            Text("原始鼠标指针").font(.system(size: 12.5, weight: .bold))
            HStack { Text("系统指针大小").frame(width: 72, alignment: .leading); Slider(value: $model.pointerSize, in: 1...2.65) }
            HStack(spacing: 5) {
                ForEach(SystemPointerSize.steps, id: \.value) { s in
                    Button(s.label) { model.pointerSize = s.value }.buttonStyle(Pill(on: abs(model.pointerSize - s.value) < 0.02))
                }
            }
            Toggle("跟随系统指针大小", isOn: $model.followSystemPointer)
            Text("指针大小是 macOS 的系统设置，此处修改会同步到「系统设置 › 辅助功能 › 显示器」；关闭「隐藏系统默认箭头」后即可看到效果。")
                .font(.system(size: 11)).foregroundStyle(.secondary)
            Divider()
            Toggle("隐藏系统默认箭头", isOn: $model.hidePointer)
            Toggle("点击位置显示圆点", isOn: $model.showDot).disabled(!model.hidePointer)
            Toggle("打字时自动避让", isOn: $model.hideTyping)
            Toggle("空闲时自动打盹睡觉", isOn: $model.naps)
            Toggle("窗口顶栏攀爬（Window Perching）", isOn: $model.windowPerching)
            Toggle("桌面宠物显示骨骼", isOn: $model.showBones)
            Divider()
            Toggle("启用互动音效", isOn: Binding(get: { model.sounds }, set: { model.sounds = $0; model.sound(.meow) }))
            HStack { Text("音量").frame(width: 56, alignment: .leading); Slider(value: $model.soundVolume, in: 0...1) { if !$0 { model.sound(.meow) } } }.disabled(!model.sounds)
            Divider()
            Toggle("开机自动启动", isOn: Binding(get: { model.atLogin }, set: { model.atLogin = $0 }))
            if let e = model.loginError { Text(e).font(.system(size: 11)).foregroundStyle(.red) }
            Divider()
            Text("快捷键：⌃⌥⌘C 可全局快速暂停/恢复桌面宠物。").font(.system(size: 11.5)).foregroundStyle(.secondary)
        }.font(.system(size: 12.5)).toggleStyle(.checkbox).frame(maxWidth: .infinity, alignment: .leading)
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
                    RoundedRectangle(cornerRadius: 14).fill(Color.white.opacity(0.75))
                        .overlay(RoundedRectangle(cornerRadius: 14).stroke(Color.black.opacity(0.08), lineWidth: 1))
                    ZStack {
                        Ellipse().fill(Color.black.opacity(0.06)).frame(width: 280, height: 112).offset(y: 78)
                        MechanismStageView(model: model, state: state).frame(width: 440, height: 400).offset(y: -12)
                    }.frame(maxWidth: .infinity, maxHeight: .infinity).clipped()

                    HStack(spacing: 10) {
                        Text(state.mechAct.label).font(.system(size: 13, weight: .bold))
                        Text("第 \(state.mechFrame + 1) / 24 帧").font(.system(size: 12, design: .monospaced)).foregroundStyle(.secondary)
                        Spacer()
                        HStack(spacing: 8) {
                            Label("脊柱", systemImage: "circle.fill").foregroundStyle(Color(nsColor: NSColor(hex: "F2545B")))
                            Label("四肢", systemImage: "circle.fill").foregroundStyle(Color(nsColor: NSColor(hex: "3B9EFF")))
                            Label("末梢", systemImage: "circle.fill").foregroundStyle(Color(nsColor: NSColor(hex: "F5C542")))
                        }.font(.system(size: 11))
                    }.padding(12)
                }.frame(height: 390)

                // 24-frame scrubber & playback bar
                VStack(spacing: 10) {
                    HStack(spacing: 10) {
                        Text("24 帧进度").font(.system(size: 12, weight: .medium))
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
                            Button(spd == 1.0 ? "1x" : "\(spd)x") { state.mechSpeed = spd }
                                .buttonStyle(Pill(on: abs(state.mechSpeed - spd) < 0.01))
                        }
                        Spacer()
                        Toggle("显示骨骼", isOn: $state.mechBones).toggleStyle(.checkbox).font(.system(size: 12.5, weight: .medium))
                    }
                }
                .padding(14)
                .background(RoundedRectangle(cornerRadius: 14).fill(cardBg))
            }.frame(maxWidth: .infinity)

            // Right: 20-action selector + 3×3 compass wheel
            VStack(alignment: .leading, spacing: 14) {
                VStack(alignment: .leading, spacing: 8) {
                    Text("20 种动作状态").font(.system(size: 13, weight: .bold))
                    LazyVGrid(columns: [GridItem(.flexible(), spacing: 6), GridItem(.flexible(), spacing: 6)], spacing: 6) {
                        ForEach(Act.featured) { a in
                            Button {
                                state.mechAct = a
                                model.sound(a)
                            } label: {
                                Text(a.label)
                                    .font(.system(size: 11, weight: state.mechAct == a ? .semibold : .regular))
                                    .lineLimit(1)
                                    .frame(maxWidth: .infinity).frame(height: 26)
                                    .background(RoundedRectangle(cornerRadius: 7).fill(state.mechAct == a ? gold : Color.white.opacity(0.8)))
                            }.buttonStyle(.plain)
                        }
                    }
                }
                .padding(12)
                .background(RoundedRectangle(cornerRadius: 14).fill(cardBg))

                VStack(alignment: .leading, spacing: 8) {
                    Text("3×3 朝向方向盘").font(.system(size: 13, weight: .bold))
                    LazyVGrid(columns: Array(repeating: GridItem(.fixed(44), spacing: 6), count: 3), spacing: 6) {
                        ForEach(0..<9, id: \.self) { idx in
                            let item = compassAngles[idx]
                            let selected = abs(wrapAngle(state.mechHeading - item.1)) < 0.25
                            Button {
                                state.mechHeading = item.1
                            } label: {
                                Text(item.0)
                                    .font(.system(size: 15, weight: .bold))
                                    .frame(width: 44, height: 34)
                                    .background(RoundedRectangle(cornerRadius: 8).fill(selected ? gold : Color.white))
                                    .overlay(RoundedRectangle(cornerRadius: 8).stroke(Color.black.opacity(0.1), lineWidth: 1))
                            }.buttonStyle(.plain)
                        }
                    }
                }
                .padding(12)
                .background(RoundedRectangle(cornerRadius: 14).fill(cardBg))
            }.frame(width: 310)
        }
        .padding(16)
        .background(pageBg)
    }
}

// MARK: - Tab 4: Sprite Sheet (帧动画表)

struct SpriteSheetTab: View {
    @ObservedObject var model: Model
    @ObservedObject var state: ControlCenterState
    @State private var renderedFrames: [NSImage] = []
    @State private var exportNotice: String?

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

                Toggle("包含骨骼层", isOn: $state.sheetBones).toggleStyle(.checkbox).font(.system(size: 12.5))

                Spacer()

                Button("导出 24 帧透明 PNG 精灵图") {
                    if let url = Still.exportSpriteSheet(model.current, act: state.sheetAct, heading: state.sheetHeading, bones: state.sheetBones) {
                        exportNotice = "已导出：\(url.lastPathComponent)"
                    }
                }.buttonStyle(Pill(on: true))
            }
            .padding(12)
            .background(RoundedRectangle(cornerRadius: 12).fill(cardBg))

            if let notice = exportNotice {
                HStack {
                    Image(systemName: "checkmark.circle.fill").foregroundStyle(.green)
                    Text(notice).font(.system(size: 12))
                    Spacer()
                }.padding(.horizontal, 4)
            }

            ScrollView {
                LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 10), count: 6), spacing: 10) {
                    ForEach(0..<renderedFrames.count, id: \.self) { idx in
                        Button {
                            state.jumpToMechanism(act: state.sheetAct, frame: idx, heading: state.sheetHeading, bones: state.sheetBones)
                        } label: {
                            VStack(spacing: 4) {
                                ZStack(alignment: .topLeading) {
                                    RoundedRectangle(cornerRadius: 10).fill(Color.white.opacity(0.85))
                                        .overlay(RoundedRectangle(cornerRadius: 10).stroke(Color.black.opacity(0.08), lineWidth: 1))
                                    Image(nsImage: renderedFrames[idx])
                                        .resizable()
                                        .scaledToFit()
                                        .padding(4)
                                    Text("#\(idx + 1)")
                                        .font(.system(size: 10, weight: .semibold, design: .monospaced))
                                        .padding(.horizontal, 5).padding(.vertical, 2)
                                        .background(Capsule().fill(Color.black.opacity(0.08)))
                                        .padding(5)
                                }.frame(height: 118)
                            }
                        }
                        .buttonStyle(.plain)
                        .help("点击跳转到「骨骼与机制」第 \(idx + 1) 帧")
                    }
                }
            }

            Text("提示：点击任意帧即可跳转到「骨骼与机制」对应帧进行单帧检查；导出为 6×4 透明背景 PNG。").font(.system(size: 11.5)).foregroundStyle(.secondary)
        }
        .padding(16)
        .background(pageBg)
        .onAppear { regenerate() }
        .onChange(of: state.sheetAct) { _, _ in regenerate() }
        .onChange(of: state.sheetHeading) { _, _ in regenerate() }
        .onChange(of: state.sheetBones) { _, _ in regenerate() }
        .onChange(of: model.selected) { _, _ in regenerate() }
        .onChange(of: model.custom) { _, _ in regenerate() }
    }

    private func regenerate() {
        let style = model.current
        let imgs = Still.frames(style, act: state.sheetAct, heading: state.sheetHeading, count: 24, scale: 0.75, bones: state.sheetBones)
        renderedFrames = imgs.map { NSImage(cgImage: $0, size: NSSize(width: 140, height: 128)) }
    }
}
