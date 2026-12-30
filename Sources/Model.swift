import AppKit
import Combine
import ServiceManagement

extension Notification.Name {
    /// Posted when the interface's appearance changes, so that everything
    /// drawn outside SwiftUI can be repainted.
    static let catCursorAppearanceChanged = Notification.Name("CatCursorAppearanceChanged")
}

final class Model: ObservableObject {
    /// Tests set CATCURSOR_DIR and get their own settings, so they never touch the real ones.
    private let d = ProcessInfo.processInfo.environment["CATCURSOR_DIR"] == nil ? UserDefaults.standard : UserDefaults(suiteName: "local.catcursor.test")!
    private let file = Store.folder.appendingPathComponent("styles.json")
    @Published var custom: [Style] = [] { didSet { scheduleSave(); refreshCurrent() } }
    @Published var selected: String { didSet { d.set(selected, forKey: "selected"); refreshCurrent(); changed() } }
    @Published var enabled: Bool { didSet { d.set(enabled, forKey: "enabled"); onToggle?(enabled) } }
    @Published var size: Double { didSet { persist("size", size) } }
    @Published var opacity: Double { didSet { persist("opacity", opacity) } }
    @Published var hidePointer: Bool { didSet { d.set(hidePointer, forKey: "hidePointer") } }
    @Published var showDot: Bool { didSet { d.set(showDot, forKey: "showDot") } }
    @Published var hideTyping: Bool { didSet { d.set(hideTyping, forKey: "hideTyping") } }
    @Published var naps: Bool { didSet { d.set(naps, forKey: "naps") } }
    @Published var sounds: Bool { didSet { d.set(sounds, forKey: "sounds") } }
    @Published var soundVolume: Double { didSet { persist("soundVolume", soundVolume) } }
    @Published var showBones: Bool { didSet { d.set(showBones, forKey: "showBones") } }
    @Published var windowPerching: Bool { didSet { d.set(windowPerching, forKey: "windowPerching") } }
    /// The size of the real system pointer, as a multiplier of the standard arrow.
    /// Writing it changes the system's pointer, not just the pet, so the value
    /// is read back from the system and kept in step with it.
    @Published var pointerSize: Float = SystemPointerSize.standard { didSet {
        let clamped = SystemPointerSize.clamp(pointerSize)
        if clamped != pointerSize { pointerSize = clamped; return }
        d.set(Double(pointerSize), forKey: "pointerSize")
        // The value is only written to the system when the user asked for it;
        // while the pet follows the system, the system is the source of truth.
        if !followSystemPointer, ready {
            if pointerEditing { SystemPointerSize.preview(pointerSize) }
            else { SystemPointerSize.apply(pointerSize) }
        }
    } }
    /// True while the pointer-size slider is being dragged. The drag only
    /// previews the size; the cursor image is rebuilt when the drag ends.
    var pointerEditing = false
    /// Set once the model is loaded, so reading the current size does not
    /// rewrite the system preference it was read from.
    private var ready = false
    /// Whether the pet follows the system's pointer size instead of setting it.
    @Published var followSystemPointer: Bool { didSet {
        d.set(followSystemPointer, forKey: "followSystemPointer")
        // Turning follow off makes the slider the source of truth again, so
        // the size currently shown is written back to the system.
        if ready, !followSystemPointer { SystemPointerSize.apply(pointerSize) }
    } }
    /// The pointer size the system is using, read fresh from the system.
    ///
    /// This is the value the interface shows while the pet is following the
    /// system. It is a separate value from `pointerSize`, so that reading
    /// the system's size can never write anything back to the system.
    @Published var systemPointerSize: Float = SystemPointerSize.standard

    /// Rebuilds the system pointer after a slider drag, using the size the
    /// slider settled on.
    func commitPointerSize() {
        pointerEditing = false
        guard !followSystemPointer, ready else { return }
        SystemPointerSize.apply(pointerSize)
    }

    // MARK: - The pointer's own colours and speed

    /// The pointer's fill colour: the colour the arrow is drawn in.
    @Published var pointerFill: String { didSet {
        guard pointerFill != oldValue else { return }
        d.set(pointerFill, forKey: "pointerFill")
        guard ready, customizePointer else { return }
        applyPointerColors()
    } }
    /// The pointer's outline colour: the colour drawn around the arrow.
    @Published var pointerOutline: String { didSet {
        guard pointerOutline != oldValue else { return }
        d.set(pointerOutline, forKey: "pointerOutline")
        guard ready, customizePointer else { return }
        applyPointerColors()
    } }
    /// Whether the pointer has been given colours of its own.
    ///
    /// When this is off, the pointer keeps the colours the system gives it.
    @Published var customizePointer: Bool { didSet {
        d.set(customizePointer, forKey: "customizePointer")
        guard ready else { return }
        if customizePointer && !oldValue {
            saveOriginalSystemColorsIfNeeded()
            applyPointerColors()
        } else if !customizePointer && oldValue {
            restoreOriginalSystemColors()
        } else {
            applyPointerColors()
        }
    } }
    /// The mouse's tracking speed, from 0 (slowest) to 10 (fastest).
    @Published var pointerSpeed: Double { didSet {
        persist("pointerSpeed", pointerSpeed)
        guard ready, customizePointerSpeed else { return }
        SystemPointerSpeed.apply(pointerSpeed)
    } }
    /// Whether the application sets the tracking speed itself.
    ///
    /// When this is off, the speed is only shown, not changed. The speed the
    /// system had before this application took it over is kept, so turning
    /// the switch back off puts the user's own speed back instead of leaving
    /// the pointer at whatever this application last wrote.
    @Published var customizePointerSpeed: Bool { didSet {
        d.set(customizePointerSpeed, forKey: "customizePointerSpeed")
        guard ready, customizePointerSpeed != oldValue else { return }
        if customizePointerSpeed {
            if d.object(forKey: "pointerSpeedOriginal") == nil {
                d.set(SystemPointerSpeed.current, forKey: "pointerSpeedOriginal")
            }
            SystemPointerSpeed.apply(pointerSpeed)
        } else if let original = d.object(forKey: "pointerSpeedOriginal") as? Double {
            SystemPointerSpeed.restore(original)
            d.removeObject(forKey: "pointerSpeedOriginal")
        }
    } }

    /// Puts the pointer's colours over.
    ///
    /// The system keeps the pointer's colours in three preferences and
    /// redraws the pointer when they change, so that is what happens here.
    func applyPointerColors() {
        guard customizePointer else { return }
        let fill = SystemPointerColor.Color(hex: pointerFill) ?? .black
        let outline = SystemPointerColor.Color(hex: pointerOutline) ?? .white
        SystemPointerColor.apply(fill: fill, outline: outline)
    }

    /// Remembers the system's own colours the first time custom colours are
    /// switched on, so turning the switch back off restores them across launches.
    private func saveOriginalSystemColorsIfNeeded() {
        guard !d.bool(forKey: "pointerSnapshotSaved") else { return }
        let wasCustom = SystemPointerColor.isCustomized
        let fill = wasCustom ? SystemPointerColor.fill : .black
        let outline = wasCustom ? SystemPointerColor.outline : .white
        d.set(wasCustom, forKey: "pointerWasCustomizedBefore")
        d.set(fill.hex, forKey: "pointerOriginalFill")
        d.set(outline.hex, forKey: "pointerOriginalOutline")
        d.set(true, forKey: "pointerSnapshotSaved")
    }

    /// Puts back the system's own colours that were saved before custom colours were enabled.
    private func restoreOriginalSystemColors() {
        guard d.bool(forKey: "pointerSnapshotSaved") else {
            SystemPointerColor.restoreSystemColors()
            return
        }
        let wasCustom = d.bool(forKey: "pointerWasCustomizedBefore")
        if wasCustom,
           let fh = d.string(forKey: "pointerOriginalFill"),
           let oh = d.string(forKey: "pointerOriginalOutline"),
           let fill = SystemPointerColor.Color(hex: fh),
           let outline = SystemPointerColor.Color(hex: oh) {
            SystemPointerColor.apply(fill: fill, outline: outline)
        } else {
            SystemPointerColor.restoreSystemColors()
        }
        d.removeObject(forKey: "pointerSnapshotSaved")
        d.removeObject(forKey: "pointerWasCustomizedBefore")
        d.removeObject(forKey: "pointerOriginalFill")
        d.removeObject(forKey: "pointerOriginalOutline")
    }

    @Published var loginError: String?
    /// The interface's appearance.
    ///
    /// Telegram has a light and a dark theme, and they are the same design
    /// with the canvas turned dark. The user can also ask to follow the
    /// system, which is what macOS expects an application to do.
    enum Appearance: String, CaseIterable {
        case light, dark, system
        var label: String {
            switch self {
            case .light: return "浅色 · Light"
            case .dark: return "深色 · Dark"
            case .system: return "跟随系统 · System"
            }
        }
    }
    @Published var appearance: Appearance { didSet {
        d.set(appearance.rawValue, forKey: "appearance")
        applyAppearance()
    } }
    /// An appearance forced from outside, used by the snapshot and check
    /// tools. It wins over the saved setting but is never saved itself.
    var forcedAppearance: Appearance?
    /// Whether the dark palette is in use right now.
    var isDarkAppearance: Bool {
        switch forcedAppearance ?? appearance {
        case .light: return false
        case .dark: return true
        case .system: return NSApp.effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua
        }
    }
    /// Puts the whole palette over at once.
    func applyAppearance() {
        TG.apply(dark: isDarkAppearance)
        // The AppKit controls — the colour pickers, the switches, the
        // segmented picker — are not drawn by SwiftUI, so they follow the
        // application's appearance rather than the hosting view's. Without
        // this, a dark interface ends up with a row of white colour wells
        // sitting in the middle of it.
        //
        // When the user asks the application to follow the system, the
        // application's appearance is deliberately left alone. Setting it
        // here would pin the application to whichever look it was in when
        // the setting was chosen, and it would then never follow the system
        // again.
        if appearance != .system {
            NSApp.appearance = isDarkAppearance ? NSAppearance(named: .darkAqua) : NSAppearance(named: .aqua)
        } else {
            NSApp.appearance = nil
        }
        NotificationCenter.default.post(name: .catCursorAppearanceChanged, object: nil)
    }
    var onToggle: ((Bool) -> Void)?, onStyle: (() -> Void)?
    private var saving: DispatchWorkItem?

    init() {
        // A change deferred from a previous instance (for example one made just
        // before a second instance is created in a test) is written first.
        Model.flushPendingDefaults()
        // The schema version of the saved settings. This is where a one-time
        // upgrade would look when a default changes meaning between releases;
        // a saved value left over from an older version would otherwise keep
        // the old behaviour.
        let savedVersion = d.integer(forKey: "settingsVersion")
        d.register(defaults: [
            "selected": "midnight", "enabled": true, "size": 72, "opacity": 1,
            "hidePointer": true, "showDot": true, "hideTyping": true, "naps": true,
            "sounds": true, "soundVolume": 0.5, "showBones": false, "windowPerching": true,
            "followSystemPointer": false, "appearance": "light",
            "customizePointer": false,
            "customizePointerSpeed": false, "pointerSpeed": 10,
            "settingsVersion": 1
        ])
        if savedVersion < 1 { d.set(1, forKey: "settingsVersion") }
        selected = d.string(forKey: "selected") ?? "midnight"; enabled = d.bool(forKey: "enabled")
        size = d.double(forKey: "size"); opacity = d.double(forKey: "opacity")
        hidePointer = d.bool(forKey: "hidePointer"); showDot = d.bool(forKey: "showDot")
        hideTyping = d.bool(forKey: "hideTyping"); naps = d.bool(forKey: "naps")
        sounds = d.bool(forKey: "sounds"); soundVolume = d.double(forKey: "soundVolume")
        showBones = d.bool(forKey: "showBones"); windowPerching = d.bool(forKey: "windowPerching")
        // The pointer size lives in the system preferences, so the starting
        // value is whatever the system is already using.
        followSystemPointer = d.bool(forKey: "followSystemPointer")
        pointerSize = SystemPointerSize.liveScale
        appearance = Appearance(rawValue: d.string(forKey: "appearance") ?? "") ?? .light
        // The pointer's colours are read from the system, so that the
        // interface shows what the pointer actually is even when the user
        // changed it in the system's own settings, unless this application
        // has saved its own custom colours.
        pointerFill = d.string(forKey: "pointerFill") ?? SystemPointerColor.fill.hex
        pointerOutline = d.string(forKey: "pointerOutline") ?? SystemPointerColor.outline.hex
        customizePointer = d.bool(forKey: "customizePointer")
        // The tracking speed is read from the system, so the slider starts
        // where the system already is.
        pointerSpeed = SystemPointerSpeed.current
        customizePointerSpeed = d.bool(forKey: "customizePointerSpeed")
        // An environment override, so a snapshot or a check can look at the
        // dark interface without changing what the user has chosen. It is
        // not written back, so it cannot become the saved setting.
        if let forced = ProcessInfo.processInfo.environment["CATCURSOR_APPEARANCE"],
           let a = Appearance(rawValue: forced) { forcedAppearance = a }
        ready = true
        if let x = try? Data(contentsOf: file) {
            if let l = try? JSONDecoder().decode([Style].self, from: x) { custom = l }
            else {
                // The file could not be read. It is kept exactly as it is, and
                // the copy is made beside it rather than instead of it.
                stylesUnreadable = true
                try? FileManager.default.copyItem(at: file, to: Store.folder.appendingPathComponent("styles-unreadable-\(Int(Date().timeIntervalSince1970)).json"))
            }
        }
        // The character that is selected has to be worked out once, when the
        // model is built. The changes made above do not fire the observers,
        // so this is done explicitly.
        refreshCurrent()
    }
    var all: [Style] { Style.builtins + custom }
    /// The character that is selected right now.
    ///
    /// The desktop pet asks for this once per frame, so it cannot be a
    /// computed property that walks the whole list of characters every time.
    /// It is kept in step with `selected` and `custom` instead, and the
    /// lookup itself is a dictionary read.
    @Published private(set) var current: Style = Style.builtins[0]
    /// Brings `current` back in step with the selection and the custom list.
    ///
    /// Called whenever either of them changes.
    private func refreshCurrent() {
        let s = custom.first { $0.id == selected } ?? Style.builtinByID[selected] ?? Style.builtins[0]
        if s != current { current = s }
    }

    /// Changing a built-in style makes a copy first, so the originals always stay.
    func edit(_ change: (inout Style) -> Void) {
        var s = current; let old = s; change(&s)
        guard s != old else { return }
        if s.isBuiltin { s.id = UUID().uuidString; if s.name == old.name { s.name = "我的 \(old.shortName)" }; custom.append(s); selected = s.id }
        else if let i = custom.firstIndex(where: { $0.id == s.id }) { custom[i] = s; changed() }
    }
    func add(_ s: Style) { custom.append(s); selected = s.id }
    func duplicate() { var s = current; s.id = UUID().uuidString; s.name = "我的 \(s.shortName.replacingOccurrences(of: "我的 ", with: ""))"; add(s) }
    func remove(_ s: Style) {
        // A picture the user picked is copied into the store when it is
        // chosen. When the last character that used it is deleted, the copy
        // goes with it, so the folder does not fill up with pictures nothing
        // points at any more. A duplicate shares the same file, so the file
        // is only removed when nothing else still points at it.
        let stillUsed = custom.contains { $0.id != s.id && $0.imageFile == s.imageFile }
            || Style.builtins.contains { $0.imageFile == s.imageFile }
        if let f = s.imageFile, !stillUsed {
            try? FileManager.default.removeItem(at: Store.folder.appendingPathComponent(f))
        }
        custom.removeAll { $0.id == s.id }
        if selected == s.id { selected = "midnight" }
    }

    func choosePicture() {
        let p = NSOpenPanel(); p.allowedContentTypes = [.png, .jpeg, .gif, .webP, .heic, .tiff]
        p.message = "选择自定义贴纸图片（推荐使用透明背景 PNG）。"
        guard p.runModal() == .OK, let u = p.url else { return }
        let name = UUID().uuidString + "." + u.pathExtension
        do { try FileManager.default.copyItem(at: u, to: Store.folder.appendingPathComponent(name)); edit { $0.animal = .picture; $0.imageFile = name } }
        catch { NSAlert(error: error).runModal() }
    }

    /// Writes the custom characters to a JSON file the user picks.
    func exportCharacters() {
        let p = NSSavePanel(); p.allowedContentTypes = [.json]
        p.nameFieldStringValue = "CatCursor-characters.json"
        p.title = "导出自定义角色"
        guard p.runModal() == .OK, let url = p.url else { return }
        do { try JSONEncoder().encode(custom).write(to: url, options: .atomic) }
        catch { NSAlert(error: error).runModal() }
    }

    /// Reads characters from a JSON file the user picks and adds them to the
    /// custom list. A character that duplicates a built-in or an existing one
    /// gets a new id so it can be edited without touching the original.
    func importCharacters() {
        let p = NSOpenPanel(); p.allowedContentTypes = [.json]; p.allowsMultipleSelection = false
        p.title = "导入角色"
        guard p.runModal() == .OK, let url = p.url else { return }
        do {
            let list = try JSONDecoder().decode([Style].self, from: Data(contentsOf: url))
            for var s in list {
                if s.isBuiltin || custom.contains(where: { $0.id == s.id }) {
                    s.id = UUID().uuidString
                    s.name += " 导入"
                }
                custom.append(s)
            }
            if let last = custom.last { selected = last.id }
        } catch { NSAlert(error: error).runModal() }
    }

    /// Puts every user-facing setting back to its default value.
    ///
    /// The pointer colours and speed are switched back to "follow the
    /// system" first, which also puts the system's own values back.
    func resetToDefaults() {
        if customizePointer { customizePointer = false }
        d.removeObject(forKey: "pointerFill")
        d.removeObject(forKey: "pointerOutline")
        if customizePointerSpeed { customizePointerSpeed = false }
        selected = "midnight"; enabled = true; size = 72; opacity = 1
        hidePointer = true; showDot = true; hideTyping = true; naps = true
        sounds = true; soundVolume = 0.5; showBones = false; windowPerching = true
        appearance = .light
    }
    var atLogin: Bool {
        get { SMAppService.mainApp.status == .enabled }
        set {
            objectWillChange.send(); loginError = nil
            do { if newValue { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() } } catch { loginError = error.localizedDescription }
        }
    }
    func sound(_ a: Act) { if sounds && soundVolume > 0.001 { Sounds.shared.play(a, current.animal, volume: soundVolume) } }
    private func changed() { onStyle?() }
    /// Set when the saved characters could not be read.
    ///
    /// While this is set, the file is never written over, so a file that this
    /// version cannot understand is kept instead of being replaced by an
    /// empty list.
    private var stylesUnreadable = false
    private func scheduleSave() {
        saving?.cancel(); let w = DispatchWorkItem { [weak self] in self?.save() }; saving = w
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.4, execute: w)
    }
    /// Writes a continuous setting to the defaults, coalescing rapid changes.
    ///
    /// Dragging a slider fires on every tick, and writing to the defaults
    /// daemon each time is a lot of IPC for values that are changing anyway.
    /// The last value is written shortly after the drag stops, and again on
    /// quit.
    private static var pendingDefaults: [String: Any] = [:]
    private static var pendingFlush: DispatchWorkItem?
    private static var pendingTarget: UserDefaults?
    private func persist(_ key: String, _ value: Any) {
        Model.pendingTarget = d
        Model.pendingDefaults[key] = value
        Model.pendingFlush?.cancel()
        let w = DispatchWorkItem { Model.flushPendingDefaults() }
        Model.pendingFlush = w
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.25, execute: w)
    }
    static func flushPendingDefaults() {
        pendingFlush?.cancel(); pendingFlush = nil
        guard let target = pendingTarget, !pendingDefaults.isEmpty else { return }
        for (k, v) in pendingDefaults { target.set(v, forKey: k) }
        pendingDefaults.removeAll()
    }

    /// Writes the custom characters to disk.
    ///
    /// A copy of the previous file is kept first, so a write that goes wrong
    /// cannot take the characters with it. If the file could not be read when
    /// the application started, nothing is written at all: an unreadable
    /// file is kept exactly as it is rather than being replaced by an empty
    /// list.
    func save() {
        Model.flushPendingDefaults()
        if stylesUnreadable { return }
        guard let x = try? JSONEncoder().encode(custom) else { return }
        if FileManager.default.fileExists(atPath: file.path) {
            try? FileManager.default.removeItem(at: file.appendingPathExtension("bak"))
            try? FileManager.default.copyItem(at: file, to: file.appendingPathExtension("bak"))
        }
        try? x.write(to: file, options: .atomic)
    }
}
