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
    @Published var custom: [Style] = [] { didSet { scheduleSave() } }
    @Published var selected: String { didSet { d.set(selected, forKey: "selected"); changed() } }
    @Published var enabled: Bool { didSet { d.set(enabled, forKey: "enabled"); onToggle?(enabled) } }
    @Published var size: Double { didSet { d.set(size, forKey: "size") } }
    @Published var opacity: Double { didSet { d.set(opacity, forKey: "opacity") } }
    @Published var hidePointer: Bool { didSet { d.set(hidePointer, forKey: "hidePointer") } }
    @Published var showDot: Bool { didSet { d.set(showDot, forKey: "showDot") } }
    @Published var hideTyping: Bool { didSet { d.set(hideTyping, forKey: "hideTyping") } }
    @Published var naps: Bool { didSet { d.set(naps, forKey: "naps") } }
    @Published var sounds: Bool { didSet { d.set(sounds, forKey: "sounds") } }
    @Published var soundVolume: Double { didSet { d.set(soundVolume, forKey: "soundVolume") } }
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
        guard pointerFill != oldValue, ready else { return }
        applyPointerColors()
    } }
    /// The pointer's outline colour: the colour drawn around the arrow.
    @Published var pointerOutline: String { didSet {
        guard pointerOutline != oldValue, ready else { return }
        applyPointerColors()
    } }
    /// Whether the pointer has been given colours of its own.
    ///
    /// When this is off, the pointer keeps the colours the system gives it.
    @Published var customizePointer: Bool { didSet {
        d.set(customizePointer, forKey: "customizePointer")
        guard ready else { return }
        applyPointerColors()
    } }
    /// The mouse's tracking speed, from 0 (slowest) to 10 (fastest).
    @Published var pointerSpeed: Double { didSet {
        d.set(pointerSpeed, forKey: "pointerSpeed")
        guard ready, customizePointerSpeed else { return }
        SystemPointerSpeed.apply(pointerSpeed)
    } }
    /// Whether the application sets the tracking speed itself.
    ///
    /// When this is off, the speed is only shown, not changed.
    @Published var customizePointerSpeed: Bool { didSet {
        d.set(customizePointerSpeed, forKey: "customizePointerSpeed")
        guard ready else { return }
        if customizePointerSpeed { SystemPointerSpeed.apply(pointerSpeed) }
    } }

    /// Puts the pointer's colours over.
    ///
    /// The system keeps the pointer's colours in three preferences and
    /// redraws the pointer when they change, so that is what happens here.
    func applyPointerColors() {
        guard customizePointer else {
            SystemPointerColor.restoreSystemColors()
            return
        }
        let fill = SystemPointerColor.Color(hex: pointerFill) ?? .black
        let outline = SystemPointerColor.Color(hex: pointerOutline) ?? .white
        SystemPointerColor.apply(fill: fill, outline: outline)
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
        NSApp.appearance = isDarkAppearance ? NSAppearance(named: .darkAqua) : NSAppearance(named: .aqua)
        NotificationCenter.default.post(name: .catCursorAppearanceChanged, object: nil)
    }
    var onToggle: ((Bool) -> Void)?, onStyle: (() -> Void)?
    private var saving: DispatchWorkItem?

    init() {
        d.register(defaults: [
            "selected": "midnight", "enabled": true, "size": 72, "opacity": 1,
            "hidePointer": true, "showDot": true, "hideTyping": true, "naps": true,
            "sounds": true, "soundVolume": 0.5, "showBones": false, "windowPerching": true,
            "followSystemPointer": false, "appearance": "light",
            "customizePointer": false, "pointerFill": "000000", "pointerOutline": "FFFFFF",
            "customizePointerSpeed": false, "pointerSpeed": 10
        ])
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
        // changed it in the system's own settings.
        pointerFill = SystemPointerColor.fill.hex
        pointerOutline = SystemPointerColor.outline.hex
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
            else { try? FileManager.default.copyItem(at: file, to: Store.folder.appendingPathComponent("styles-unreadable-\(Int(Date().timeIntervalSince1970)).json")) }
        }
    }
    var all: [Style] { Style.builtins + custom }
    var current: Style { custom.first { $0.id == selected } ?? Style.builtins.first { $0.id == selected } ?? Style.builtins[0] }

    /// Changing a built-in style makes a copy first, so the originals always stay.
    func edit(_ change: (inout Style) -> Void) {
        var s = current; let old = s; change(&s)
        guard s != old else { return }
        if s.isBuiltin { s.id = UUID().uuidString; if s.name == old.name { s.name = "我的 \(old.shortName)" }; custom.append(s); selected = s.id }
        else if let i = custom.firstIndex(where: { $0.id == s.id }) { custom[i] = s; changed() }
    }
    func add(_ s: Style) { custom.append(s); selected = s.id }
    func duplicate() { var s = current; s.id = UUID().uuidString; s.name = "我的 \(s.shortName.replacingOccurrences(of: "我的 ", with: ""))"; add(s) }
    func remove(_ s: Style) { custom.removeAll { $0.id == s.id }; if selected == s.id { selected = "midnight" } }

    func choosePicture() {
        let p = NSOpenPanel(); p.allowedContentTypes = [.png, .jpeg, .gif, .webP, .heic, .tiff]
        p.message = "选择自定义贴纸图片（推荐使用透明背景 PNG）。"
        guard p.runModal() == .OK, let u = p.url else { return }
        let name = UUID().uuidString + "." + u.pathExtension
        do { try FileManager.default.copyItem(at: u, to: Store.folder.appendingPathComponent(name)); edit { $0.animal = .picture; $0.imageFile = name } }
        catch { NSAlert(error: error).runModal() }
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
    private func scheduleSave() {
        saving?.cancel(); let w = DispatchWorkItem { [weak self] in self?.save() }; saving = w
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.4, execute: w)
    }
    func save() { if let x = try? JSONEncoder().encode(custom) { try? x.write(to: file, options: .atomic) } }
}
