import AppKit
import Carbon.HIToolbox
import SwiftUI

final class App: NSObject, NSApplicationDelegate, NSWindowDelegate, NSMenuDelegate {
    let model = Model()
    var overlay: Overlay!, item: NSStatusItem!, window: NSWindow?
    private var hotKey: EventHotKeyRef?, iconWork: DispatchWorkItem?
    private let iconQueue = DispatchQueue(label: "local.catcursor.icons", qos: .utility)

    func applicationDidFinishLaunching(_ n: Notification) {
        let me = Bundle.main.bundleIdentifier ?? ""
        if !me.isEmpty, NSRunningApplication.runningApplications(withBundleIdentifier: me).count > 1 { NSApp.terminate(nil); return }
        overlay = Overlay(); overlay.model = model
        item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        let menu = NSMenu(); menu.delegate = self; item.menu = menu
        model.onToggle = { [weak self] on in on ? self?.overlay.start() : self?.overlay.stop() }
        model.onStyle = { [weak self] in self?.refreshIcons() }
        refreshIcons(); registerHotKey(); buildMainMenu()
        if CommandLine.arguments.contains("--selftest") { SelfTest.run(overlay, model); return }
        if model.enabled { overlay.start() }
        let login = NSAppleEventManager.shared().currentAppleEvent?.paramDescriptor(forKeyword: keyAEPropData)?.enumCodeValue == keyAELaunchedAsLogInItem
        if !login, !CommandLine.arguments.contains("--background") { openStudio() }
        if let i = CommandLine.arguments.firstIndex(of: "--snapstudio"), CommandLine.arguments.count > i + 1 {
            let p = CommandLine.arguments[i + 1]
            DispatchQueue.main.asyncAfter(deadline: .now() + 2.5) { SelfTest.snap(self.window!.windowNumber, p); print("arrow visible:", SystemPointer.visible); NSApp.terminate(nil) }
        }
    }
    func applicationWillTerminate(_ n: Notification) { model.save(); overlay?.stop() }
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
        iconWork = w; DispatchQueue.main.asyncAfter(deadline: .now() + 0.1, execute: w)
    }

    func menuNeedsUpdate(_ m: NSMenu) {
        m.removeAllItems()
        func add(_ t: String, _ a: Selector, _ on: Bool = false, key: String = "") {
            let i = NSMenuItem(title: t, action: a, keyEquivalent: key)
            i.target = self; i.state = on ? .on : .off; m.addItem(i)
        }

        add("打开控制中心…", #selector(openStudio), key: ",")
        let t = NSMenuItem(title: model.enabled ? "暂停桌面宠物" : "恢复桌面宠物", action: #selector(toggle), keyEquivalent: "c")
        t.keyEquivalentModifierMask = [.control, .option, .command]; t.target = self; m.addItem(t)
        m.addItem(.separator())

        // Characters submenu (30 built-ins + custom), cleanly ordered by category
        let styles = NSMenuItem(title: "切换角色（36 预设 + 自定义）", action: nil, keyEquivalent: ""), sub = NSMenu()
        func header(_ t: String) { let h = NSMenuItem(title: t, action: nil, keyEquivalent: ""); h.isEnabled = false; sub.addItem(h) }
        func category(_ s: Style) -> String {
            if !s.isBuiltin { return "自定义 · Custom" }
            if s.animal.isPanda { return "熊猫 · Pandas" }
            if s.animal.isDino { return "恐龙 · Dinosaurs" }
            if s.animal.isOceanOrPolar { return "海洋与极地 · Ocean & Polar" }
            if s.animal.isBird { return "鸟类 · Birds" }
            if s.animal.isCrab || s.animal.isFrog || s.animal.isSquirrel || s.animal == .pig || s.animal == .hedgehog || s.animal.isGiraffe { return "新伙伴 · New Friends" }
            return "猫咪与萌宠 · Cats & Friends"
        }
        let order = ["猫咪与萌宠 · Cats & Friends", "熊猫 · Pandas", "恐龙 · Dinosaurs", "海洋与极地 · Ocean & Polar", "鸟类 · Birds", "新伙伴 · New Friends", "自定义 · Custom"]
        var firstGroup = true
        for grp in order {
            let items = model.all.filter { category($0) == grp }
            guard !items.isEmpty else { continue }
            if !firstGroup { sub.addItem(.separator()) }
            firstGroup = false
            header(grp)
            for s in items {
                let i = NSMenuItem(title: s.displayName, action: #selector(pick(_:)), keyEquivalent: "")
                i.target = self; i.representedObject = s.id; i.state = s.id == model.selected ? .on : .off
                let g = Thumbs.image(s).copy() as! NSImage; g.size = NSSize(width: 26, height: 26); i.image = g
                sub.addItem(i)
            }
        }
        styles.submenu = sub; m.addItem(styles)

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
    @objc func pickSize(_ i: NSMenuItem) { if let v = i.representedObject as? Double { model.size = v } }
    @objc func yarn() { overlay.yarn.present ? overlay.yarn.remove() : overlay.yarn.toss(from: NSEvent.mouseLocation) }
    @objc func quit() { NSApp.terminate(nil) }

    @objc func openStudio() {
        if window == nil {
            let w = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 1020, height: 760), styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
            w.title = "喵趣光标 · CatCursor 控制中心"
            w.minSize = NSSize(width: 920, height: 700)
            w.isReleasedWhenClosed = false
            w.delegate = self
            w.backgroundColor = NSColor(hex: "ECECE9")
            w.contentViewController = ControlCenterController(model: model, overlay: overlay)
            w.center()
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
        InstallEventHandler(GetApplicationEventTarget(), { _, _, p in Unmanaged<App>.fromOpaque(p!).takeUnretainedValue().toggle(); return noErr }, 1, &spec, Unmanaged.passUnretained(self).toOpaque(), nil)
        RegisterEventHotKey(UInt32(kVK_ANSI_C), UInt32(controlKey | optionKey | cmdKey), EventHotKeyID(signature: 0x43415443, id: 1), GetApplicationEventTarget(), 0, &hotKey)
    }
}

let args = CommandLine.arguments
if let i = args.firstIndex(of: "--sheet"), args.count > i + 1 { Still.sheet(args[i + 1]); exit(0) }
if let i = args.firstIndex(of: "--chars"), args.count > i + 1 { Still.chars(args[i + 1]); exit(0) }
if let i = args.firstIndex(of: "--char"), args.count > i + 2 { Still.char(args[i + 1], args[i + 2]); exit(0) }
if let i = args.firstIndex(of: "--icon"), args.count > i + 2 { if let g = Still.appIcon(Style.builtins[0], px: Int(args[i + 1])!) { Still.png(g, args[i + 2]) }; exit(0) }
if args.contains("--logictest") { exit(SelfTest.logic() ? 0 : 1) }
let app = NSApplication.shared, delegate = App()
app.delegate = delegate
app.setActivationPolicy(.accessory)
app.run()
