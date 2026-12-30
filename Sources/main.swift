import AppKit
import Carbon.HIToolbox
import SwiftUI

final class App: NSObject, NSApplicationDelegate, NSWindowDelegate, NSMenuDelegate {
    let model = Model()
    var overlay: Overlay!, item: NSStatusItem!, window: NSWindow?
    private var hotKey: EventHotKeyRef?, iconWork: DispatchWorkItem?
    private var hotKeyHandler: EventHandlerRef?
    /// Whether the global shortcut was actually taken.
    ///
    /// Another application may already own the same combination. The call
    /// reports that, and until now the answer was thrown away, so the menu
    /// went on promising a shortcut that did nothing. It is kept now and
    /// shown in the menu.
    private(set) var hotKeyRegistered = true
    /// Held open for the life of the process. A second launch cannot take the
    /// same lock, which is a more reliable single-instance check than
    /// counting running applications: two launches at the same moment both
    /// saw one process and both stayed open, and a leftover entry could
    /// make the only real instance quit itself.
    private var instanceLock: Int32 = -1
    private let iconQueue = DispatchQueue(label: "local.catcursor.icons", qos: .utility)
    private var iconsReady = false

    func applicationDidFinishLaunching(_ n: Notification) {
        // A previous run that was killed outright never put the pointer back,
        // so it is put back now. Otherwise the user would have no pointer.
        SystemPointer.recoverIfLeftHidden()
        let me = Bundle.main.bundleIdentifier ?? ""
        let lockURL = Store.folder.appendingPathComponent("catcursor.lock")
        let fd = open(lockURL.path, O_CREAT | O_RDWR, 0o600)
        if fd >= 0 {
            if flock(fd, LOCK_EX | LOCK_NB) != 0 {
                close(fd)
                if !me.isEmpty {
                    NSRunningApplication.runningApplications(withBundleIdentifier: me).first?.activate(options: [.activateAllWindows])
                }
                NSApp.terminate(nil); return
            }
            instanceLock = fd
        }
        overlay = Overlay(); overlay.model = model
        item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        let menu = NSMenu(); menu.delegate = self; item.menu = menu
        model.onToggle = { [weak self] on in on ? self?.overlay.start() : self?.overlay.stop() }
        model.onStyle = { [weak self] in self?.refreshIcons() }
        refreshIcons(); registerHotKey(); buildMainMenu()
        // The palette is put in place before anything is drawn, so the
        // first frame is already in the right colours.
        model.applyAppearance()
        // Anything that is not caught anywhere else is caught here, so the
        // pet and its control centre survive a fault.
        Safety.installGlobalHandler()
        // The sounds are loaded in the background, so the very first click
        // does not have to wait for a file to be decoded.
        Sounds.preload(model.current.animal)
        // Warming the gallery thumbnails waits a moment so the very first
        // frames of the pet do not have to share the GPU with 87 renders.
        DispatchQueue.main.asyncAfter(deadline: .now() + 1.0) { Thumbs.prewarm() }
        if CommandLine.arguments.contains("--selftest") { SelfTest.run(overlay, model); return }
        if model.customizePointer { model.applyPointerColors() }
        if model.enabled { overlay.start() }
        let login = NSAppleEventManager.shared().currentAppleEvent?.paramDescriptor(forKeyword: keyAEPropData)?.enumCodeValue == keyAELaunchedAsLogInItem
        if !login, !CommandLine.arguments.contains("--background") { openStudio() }
        if let i = CommandLine.arguments.firstIndex(of: "--snapstudio"), CommandLine.arguments.count > i + 1 {
            let p = CommandLine.arguments[i + 1]
            DispatchQueue.main.asyncAfter(deadline: .now() + 2.5) { SelfTest.snap(self.window!.windowNumber, p); print("arrow visible:", SystemPointer.visible); NSApp.terminate(nil) }
        }
    }
    func applicationWillTerminate(_ n: Notification) {
        model.save(); overlay?.stop()
        if let h = hotKey { UnregisterEventHotKey(h); hotKey = nil }
        if let e = hotKeyHandler { RemoveEventHandler(e); hotKeyHandler = nil }
    }
    func applicationShouldHandleReopen(_ a: NSApplication, hasVisibleWindows f: Bool) -> Bool { openStudio(); return true }

    /// The menu bar and Dock icons follow the chosen style.
    private func refreshIcons() {
        iconWork?.cancel()
        let w = DispatchWorkItem { [weak self] in
            guard let self else { return }
            let s = self.model.current
            let apply: (CGImage?, CGImage?) -> Void = { [weak self] headImg, appImg in
                guard let self else { return }
                if let i = headImg {
                    let g = NSImage(cgImage: i, size: NSSize(width: 22, height: 22))
                    g.accessibilityDescription = "CatCursor"
                    self.item.button?.image = g
                }
                if let i = appImg { NSApp.applicationIconImage = NSImage(cgImage: i, size: NSSize(width: 256, height: 256)) }
            }
            if s.animal == .picture {
                apply(Still.head(s, px: 66), Still.appIcon(s, px: 512))
            } else {
                self.iconQueue.async {
                    let h = Still.head(s, px: 66)
                    let a = Still.appIcon(s, px: 512)
                    DispatchQueue.main.async { apply(h, a) }
                }
            }
        }
        iconWork = w
        // The very first icon is drawn at once, so the menu bar does not show
        // an empty space for the first tenth of a second. Later changes are
        // coalesced, because dragging a slider fires them on every tick.
        if !iconsReady {
            iconsReady = true
            DispatchQueue.main.async(execute: w)
        } else {
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.1, execute: w)
        }
    }

    func menuNeedsUpdate(_ m: NSMenu) {
        m.removeAllItems()
        func add(_ t: String, _ a: Selector, _ on: Bool = false, key: String = "") {
            let i = NSMenuItem(title: t, action: a, keyEquivalent: key)
            i.target = self; i.state = on ? .on : .off; m.addItem(i)
        }

        add("打开控制中心…", #selector(openStudio), key: ",")
        let toggleTitle = model.enabled ? "暂停桌面宠物" : "恢复桌面宠物"
        let t = NSMenuItem(title: hotKeyRegistered ? toggleTitle : "\(toggleTitle)（快捷键已被占用）", action: #selector(toggle), keyEquivalent: "c")
        t.keyEquivalentModifierMask = [.control, .option, .command]; t.target = self; m.addItem(t)
        m.addItem(.separator())

        // Characters submenu (all presets + custom), ordered by category
        let styles = NSMenuItem(title: "切换角色（\(Style.builtins.count) 预设 + 自定义）", action: nil, keyEquivalent: ""), sub = NSMenu()
        func header(_ t: String) { let h = NSMenuItem(title: t, action: nil, keyEquivalent: ""); h.isEnabled = false; sub.addItem(h) }
        // The groups come straight from the species catalogue, so the menu and the
        // gallery always agree on what is in each group.
        let order = AnimalGroup.allCases.sorted { $0.order < $1.order }
        var firstGroup = true
        for grp in order {
            let items = model.all.filter { $0.group == grp }
            guard !items.isEmpty else { continue }
            if !firstGroup { sub.addItem(.separator()) }
            firstGroup = false
            header(grp.label)
            for s in items {
                let i = NSMenuItem(title: s.displayName, action: #selector(pick(_:)), keyEquivalent: "")
                i.target = self; i.representedObject = s.id; i.state = s.id == model.selected ? .on : .off
                let g = Thumbs.menuImage(s); i.image = g
                sub.addItem(i)
            }
        }
        styles.submenu = sub; m.addItem(styles)
        add("导出角色…", #selector(exportCharacters))
        add("导入角色…", #selector(importCharacters))

        // Pet size submenu (S / M / L)
        let sizeMenu = NSMenuItem(title: "宠物大小", action: nil, keyEquivalent: ""), sizeSub = NSMenu()
        for (label, val) in [("小 · S (52pt)", 52.0), ("中 · M (72pt)", 72.0), ("大 · L (108pt)", 108.0)] {
            let i = NSMenuItem(title: label, action: #selector(pickSize(_:)), keyEquivalent: "")
            i.target = self; i.representedObject = val; i.state = abs(model.size - val) < 8 ? .on : .off
            sizeSub.addItem(i)
        }
        sizeMenu.submenu = sizeSub; m.addItem(sizeMenu)

        m.addItem(.separator())
        add(overlay.yarn.present ? "收起毛线球" : "抛毛线球", #selector(yarn))
        m.items.last?.isEnabled = model.enabled
        add("窗口顶栏攀爬", #selector(togglePerch), model.windowPerching)
        add("显示骨骼", #selector(toggleBones), model.showBones)
        add(model.sounds ? "互动音效（音量 \(Int(model.soundVolume * 100))%）" : "互动音效（已静音）", #selector(toggleSounds), model.sounds)
        m.addItem(.separator())
        add("退出 CatCursor", #selector(quit), key: "q")
        m.autoenablesItems = false
    }

    @objc func toggle() { model.enabled.toggle() }
    @objc func toggleSounds() { model.sounds.toggle(); if model.sounds { model.sound(.meow) } }
    @objc func toggleBones() { model.showBones.toggle() }
    @objc func togglePerch() { model.windowPerching.toggle() }
    @objc func pick(_ i: NSMenuItem) { if let s = i.representedObject as? String { model.selected = s } }
    @objc func exportCharacters() { model.exportCharacters() }
    @objc func importCharacters() { model.importCharacters() }
    @objc func pickSize(_ i: NSMenuItem) { if let v = i.representedObject as? Double { model.size = v } }
    @objc func yarn() { overlay.yarn.present ? overlay.yarn.remove() : overlay.yarn.toss(from: NSEvent.mouseLocation) }
    @objc func quit() { NSApp.terminate(nil) }

    @objc func openStudio() {
        if window == nil {
            let w = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 1100, height: 760), styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
            w.title = "喵趣光标 · CatCursor 控制中心"
            w.minSize = NSSize(width: 980, height: 700)
            w.isReleasedWhenClosed = false
            w.delegate = self
            w.backgroundColor = TG.nsBg
            w.contentViewController = ControlCenterController(model: model, overlay: overlay)
            w.setFrameAutosaveName("CatCursorStudio")
            if UserDefaults.standard.string(forKey: "NSWindow Frame CatCursorStudio") == nil { w.center() }
            window = w
        }
        NSApp.setActivationPolicy(.regular)
        window?.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }
    func windowWillClose(_ n: Notification) { model.save(); window?.contentViewController = nil; window = nil; NSApp.setActivationPolicy(.accessory) }

    private func buildMainMenu() {
        let main = NSMenu(), a = NSMenuItem(), e = NSMenuItem(), w = NSMenuItem(); main.items = [a, e, w]
        let am = NSMenu(); am.addItem(withTitle: "隐藏 CatCursor", action: #selector(NSApplication.hide(_:)), keyEquivalent: "h"); am.addItem(withTitle: "退出 CatCursor", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q"); a.submenu = am
        let em = NSMenu(title: "编辑"); for (t, s, k) in [("撤销", "undo:", "z"), ("剪切", "cut:", "x"), ("拷贝", "copy:", "c"), ("粘贴", "paste:", "v"), ("全选", "selectAll:", "a")] { em.addItem(withTitle: t, action: Selector(s), keyEquivalent: k) }; e.submenu = em
        let wm = NSMenu(title: "窗口"); wm.addItem(withTitle: "关闭", action: #selector(NSWindow.performClose(_:)), keyEquivalent: "w"); wm.addItem(withTitle: "最小化", action: #selector(NSWindow.performMiniaturize(_:)), keyEquivalent: "m"); w.submenu = wm
        NSApp.mainMenu = main
    }
    private func registerHotKey() {
        var spec = EventTypeSpec(eventClass: OSType(kEventClassKeyboard), eventKind: UInt32(kEventHotKeyPressed))
        InstallEventHandler(GetApplicationEventTarget(), { _, _, p in Unmanaged<App>.fromOpaque(p!).takeUnretainedValue().toggle(); return noErr }, 1, &spec, Unmanaged.passUnretained(self).toOpaque(), &hotKeyHandler)
        let status = RegisterEventHotKey(UInt32(kVK_ANSI_C), UInt32(controlKey | optionKey | cmdKey), EventHotKeyID(signature: 0x43415443, id: 1), GetApplicationEventTarget(), 0, &hotKey)
        hotKeyRegistered = status == noErr
        if status != noErr { NSLog("CatCursor: global shortcut ⌃⌥⌘C is already taken (OSStatus %d)", status) }
    }
}

let args = CommandLine.arguments
if let i = args.firstIndex(of: "--sheet"), args.count > i + 1 { Still.sheet(args[i + 1]); exit(0) }
if let i = args.firstIndex(of: "--chars"), args.count > i + 1 { Still.chars(args[i + 1]); exit(0) }
if let i = args.firstIndex(of: "--thumb"), args.count > i + 2 { Still.thumb(args[i + 1], args[i + 2]); exit(0) }
if let i = args.firstIndex(of: "--views"), args.count > i + 2 { Still.views(args[i + 1], args[i + 2]); exit(0) }
if let i = args.firstIndex(of: "--char"), args.count > i + 2 { Still.char(args[i + 1], args[i + 2]); exit(0) }
if let i = args.firstIndex(of: "--measure"), args.count > i + 1 { AnimMeasure.run(args[i + 1]); exit(0) }
if args.contains("--pointersize") { PointerSizeCheck.run(); exit(0) }
if args.contains("--layoutcheck") { exit(LayoutCheck.run() ? 0 : 1) }
if args.contains("--framingcheck") { exit(FramingCheck.run() ? 0 : 1) }
if args.contains("--anatomy") { exit(AnatomyCheck.check() ? 0 : 1) }
if args.contains("--undulate") { exit(UndulateCheck.check() ? 0 : 1) }
if args.contains("--multileg") { exit(MultiLegCheck.check() ? 0 : 1) }
if args.contains("--stance") { exit(StanceCheck.check() ? 0 : 1) }
if args.contains("--hooves") { exit(HoofCheck.check() ? 0 : 1) }
if args.contains("--features") { exit(FeatureCheck.check() ? 0 : 1) }
if args.contains("--air") { exit(AirCheck.check() ? 0 : 1) }
if args.contains("--uicheck") { exit(UICheck.run() ? 0 : 1) }
if args.contains("--uicolors") { exit(UIColorCheck.run() ? 0 : 1) }
if args.contains("--pointercolor") { exit(PointerColorCheck.run() ? 0 : 1) }
if args.contains("--cursornotifwitness") { exit(PointerColorCheck.witness() ? 0 : 1) }
if args.contains("--pointerspeed") { exit(PointerSpeedCheck.run() ? 0 : 1) }
if args.contains("--cursorimage") { exit(CursorImageProbe.run() ? 0 : 1) }
if let i = args.firstIndex(of: "--bench"), args.count > i + 1 {
    exit(RenderBench.run(Int(args[i + 1]) ?? 40) ? 0 : 1)
}
if let i = args.firstIndex(of: "--bench-live"), args.count > i + 1 {
    exit(RenderBench.live(Int(args[i + 1]) ?? 60) ? 0 : 1)
}
// Captures the desktop pet's own overlay window, so the way it really looks
// on the screen can be looked at rather than guessed at.
//
// The normal application is started and the picture is taken once it has
// settled, so what is captured is exactly what a user sees.
if let i = args.firstIndex(of: "--snappet"), args.count > i + 2 {
    let path = args[i + 1], styleID = args[i + 2]
    let act = args.count > i + 3 ? Act(rawValue: args[i + 3]) ?? .idle : .idle
    let app = NSApplication.shared, delegate = App()
    app.delegate = delegate
    app.setActivationPolicy(.accessory)
    delegate.model.selected = styleID
    DispatchQueue.main.asyncAfter(deadline: .now() + 1.2) {
        delegate.overlay.follower.anim.play(act, restart: true)
        for _ in 0..<30 { delegate.overlay.follower.anim.step(1.0 / 60.0) }
        delegate.overlay.start()
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) {
            SelfTest.snap(delegate.overlay.windowNumber, path)
            print("wrote \(path)")
            NSApp.terminate(nil)
        }
    }
    app.run()
    exit(0)
}
if let i = args.firstIndex(of: "--icon"), args.count > i + 2 { if let g = Still.appIcon(Style.builtins[0], px: Int(args[i + 1])!) { Still.png(g, args[i + 2]) }; exit(0) }
if args.contains("--logictest") { exit(SelfTest.logic() ? 0 : 1) }
let app = NSApplication.shared, delegate = App()
app.delegate = delegate
app.setActivationPolicy(.accessory)
app.run()
