import SwiftUI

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
        private var lastFrameIdx = 0
        private var wasPlaying = false
        private var lastPublish: CFTimeInterval = 0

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
                lastFrameIdx = frameIdx
                // the frame number is shown in the page around this view, but
                // writing it on every tick makes SwiftUI redraw the whole page
                // dozens of times a second. Fifteen updates a second is
                // enough to read, and the frame that the pet is actually
                // drawn at always comes from playingT, never from this.
                let force = !wasPlaying
                if frameIdx != state.mechFrame, force || l.timestamp - lastPublish > 0.066 {
                    lastPublish = l.timestamp
                    DispatchQueue.main.async { self.state.mechFrame = frameIdx }
                }
                anim.seek(playingT)
            } else {
                let idx = wasPlaying ? lastFrameIdx : state.mechFrame
                playingT = dur * Float(idx) / 24.0
                anim.seek(playingT)
            }
            wasPlaying = state.mechPlaying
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
                            .accessibilityLabel(a.label)
                            .accessibilityAddTraits(state.mechAct == a ? .isSelected : [])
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
                            .accessibilityLabel("朝向 \(Int((item.1 * 180 / .pi).rounded())) 度")
                            .accessibilityAddTraits(selected ? .isSelected : [])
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
