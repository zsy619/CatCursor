import SwiftUI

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
                    Image(systemName: "checkmark.circle.fill").foregroundStyle(TG.link)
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
        .onChange(of: model.custom) { _, _ in scheduleRegenerate() }
        .onDisappear { sheetWork?.cancel() }
    }

    private func sheetKey(_ style: Style) -> String {
        "\(style.visualSignature)|\(state.sheetAct.rawValue)|\(state.sheetHeading)|\(state.sheetBones)"
    }

    /// Re-draws the sheet after the character has been edited, once the
    /// edits have stopped.
    ///
    /// Dragging a slider changes the character on every tick, and each
    /// change used to start another 24-frame render. Waiting a moment means
    /// a drag pays for one render instead of dozens. The signature key also
    /// means a rename, which changes nothing about how the character looks,
    /// does not render anything at all.
    private func scheduleRegenerate() {
        sheetWork?.cancel()
        let work = DispatchWorkItem { [self] in regenerate() }
        sheetWork = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.22, execute: work)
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

/// A few recent sprite-sheet previews, so switching actions, headings or
/// characters back and forth does not redraw 24 frames every time.
private enum SheetCache {
    private static var order: [String] = []
    private static var store: [String: [NSImage]] = [:]
    private static let limit = 4
    static func frames(for k: String) -> [NSImage]? {
        guard let f = store[k], !f.isEmpty else { return nil }
        if let i = order.firstIndex(of: k) { order.remove(at: i) }
        order.append(k)
        return f
    }
    static func store(_ frames: [NSImage], for k: String) {
        store[k] = frames
        if let i = order.firstIndex(of: k) { order.remove(at: i) }
        order.append(k)
        while order.count > limit, let old = order.first {
            order.removeFirst()
            store.removeValue(forKey: old)
        }
    }
}
