//! The control centre: playground, workshop, mechanism and sprite sheet.
//!
//! Ported from `Sources/Studio.swift`, `Sources/SidebarView.swift`,
//! `Sources/MechanismTab.swift` and `Sources/SpriteSheetTab.swift`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{define_class, msg_send, sel, AnyThread, DefinedClass, MainThreadOnly, Message};
use objc2_app_kit::{
    NSAlert, NSAlertFirstButtonReturn, NSAppearanceCustomization, NSApplication, NSBackingStoreType,
    NSAttributedStringNSStringDrawing, NSButton, NSColor, NSColorSpace, NSColorWell, NSColorWellStyle,
    NSControl, NSEvent, NSEventMask, NSEventModifierFlags, NSFont, NSGraphicsContext, NSImage, NSPopUpButton,
    NSBorderType, NSScrollView, NSSlider, NSSwitch, NSTextField, NSControlTextEditingDelegate, NSTextFieldDelegate,
    NSTrackingArea, NSTrackingAreaOptions, NSView, NSWindow, NSWindowStyleMask,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize, CFRetained};
use objc2_core_graphics::CGImage;
use objc2_core_graphics::{
    CGContext, CGGradient, CGMutablePath, CGPath,
};
use objc2_foundation::{
    MainThreadMarker, NSNotification, NSObject, NSObjectProtocol, NSPoint, NSRect, NSRunLoop,
    NSMutableAttributedString, NSRunLoopCommonModes, NSSize, NSString, NSTimer, NSRange,
};
use objc2_quartz_core::{CADisplayLink, CAFrameRateRange, CATransaction};

use crate::cat_view::CatView;
use crate::checks::framingcheck;
use crate::follower::{Follower, MouseSample, WindowLedge};
use crate::kernel::{content, registry};
use crate::model::{ns_color, Appearance, ModelRef};
use crate::overlay::Overlay;
use crate::palette::{Palette, Semantic};
use crate::pose::{wrapAngle, Act, Animator};
use crate::rig::{canvasH, canvasW, originU};
use crate::species::AnimalGroup;
use crate::still::Still;
use crate::studio_ux::{self, GalleryFilter};
use crate::style::{
    builtins, Accessory, Animal, Crest, Pattern, Power, Style, TailKind,
};
use crate::system_pointer_size::SystemPointerSize;
use crate::system_pointer_speed::SystemPointerSpeed;
use crate::theme::TG;

fn mtm() -> MainThreadMarker {
    unsafe { MainThreadMarker::new_unchecked() }
}

fn rgb(c: (f64, f64, f64)) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(c.0, c.1, c.2, 1.0)
}

fn hex_ns(h: &str) -> Retained<NSColor> {
    ns_color(h)
}

fn ns_hex(c: &NSColor) -> String {
    let space = NSColorSpace::sRGBColorSpace();
    let c = c.colorUsingColorSpace(&space).unwrap_or_else(|| c.retain());
    format!(
        "{:02X}{:02X}{:02X}",
        (c.redComponent() * 255.0).round() as i32,
        (c.greenComponent() * 255.0).round() as i32,
        (c.blueComponent() * 255.0).round() as i32
    )
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
}

fn cgrect(x: f64, y: f64, w: f64, h: f64) -> CGRect {
    CGRect::new(CGPoint::new(x, y), CGSize::new(w, h))
}

fn tag_view(view: &NSView, role: &str) {
    unsafe {
        let _: () = msg_send![view, setIdentifier: &*NSString::from_str(role)];
    }
}

fn view_role(view: &NSView) -> String {
    let id: Option<Retained<NSString>> = unsafe { msg_send![view, identifier] };
    id.map(|s| s.to_string()).unwrap_or_default()
}

fn label(text: &str, size: f64, color: (f64, f64, f64), bold: bool) -> Retained<NSTextField> {
    let f = NSTextField::labelWithString(&NSString::from_str(text), mtm());
    let font = if bold {
        NSFont::boldSystemFontOfSize(size)
    } else {
        NSFont::systemFontOfSize(size)
    };
    f.setFont(Some(&font));
    f.setTextColor(Some(&rgb(color)));
    let role = if color == TG::secondary() {
        "tg-secondary"
    } else if color == TG::link() {
        "tg-link"
    } else if color == TG::danger() {
        "tg-danger"
    } else {
        "tg-text"
    };
    tag_view(&f, role);
    f
}

fn field(placeholder: &str) -> Retained<NSTextField> {
    let f = NSTextField::textFieldWithString(&NSString::from_str(""), mtm());
    f.setPlaceholderString(Some(&NSString::from_str(placeholder)));
    let font = NSFont::systemFontOfSize(TG::fontSize);
    f.setFont(Some(&font));
    f.setBezeled(false);
    f.setDrawsBackground(true);
    f.setBackgroundColor(Some(&rgb(TG::bgOver())));
    f.setTextColor(Some(&rgb(TG::body())));
    f.setWantsLayer(true);
    if let Some(layer) = f.layer() {
        layer.setCornerRadius(TG::radius);
        layer.setMasksToBounds(true);
        layer.setBackgroundColor(Some(&rgb(TG::bgOver()).CGColor()));
    }
    tag_view(&f, "tg-field");
    f
}

struct PillIvars {
    on: Cell<bool>,
    danger: Cell<bool>,
    hover: Cell<bool>,
    pressed: Cell<bool>,
    nav: Cell<bool>,
}

define_class!(
    #[unsafe(super(NSButton))]
    #[thread_kind = MainThreadOnly]
    #[ivars = PillIvars]
    struct PillButton;

    unsafe impl NSObjectProtocol for PillButton {}

    impl PillButton {
        #[unsafe(method(updateTrackingAreas))]
        fn updateTrackingAreas(&self) {
            let _: () = unsafe { msg_send![super(self), updateTrackingAreas] };
            for area in self.trackingAreas().to_vec() {
                self.removeTrackingArea(&area);
            }
            let area = unsafe {
                NSTrackingArea::initWithRect_options_owner_userInfo(
                    NSTrackingArea::alloc(),
                    self.bounds(),
                    NSTrackingAreaOptions::ActiveInKeyWindow
                        | NSTrackingAreaOptions::MouseEnteredAndExited
                        | NSTrackingAreaOptions::InVisibleRect,
                    Some(self as &PillButton as &AnyObject),
                    None,
                )
            };
            self.addTrackingArea(&area);
        }

        #[unsafe(method(mouseEntered:))]
        fn mouseEntered(&self, _e: &NSEvent) {
            self.ivars().hover.set(true);
            self.repaint();
            self.enlarge_sheet_cell(true);
        }

        #[unsafe(method(mouseExited:))]
        fn mouseExited(&self, _e: &NSEvent) {
            self.ivars().hover.set(false);
            self.ivars().pressed.set(false);
            self.repaint();
            self.enlarge_sheet_cell(false);
        }

        #[unsafe(method(mouseDown:))]
        fn mouseDown(&self, e: &NSEvent) {
            self.ivars().pressed.set(true);
            self.repaint();
            let _: () = unsafe { msg_send![super(self), mouseDown: e] };
            self.ivars().pressed.set(false);
            self.repaint();
        }

        #[unsafe(method(drawRect:))]
        fn drawRect(&self, dirty: NSRect) {
            if !self.ivars().nav.get() {
                let _: () = unsafe { msg_send![super(self), drawRect: dirty] };
                return;
            }
            self.draw_nav();
        }
    }
);

impl PillButton {
    fn repaint(&self) {
        paint_pill_state(
            self,
            self.ivars().on.get(),
            self.ivars().danger.get(),
            self.ivars().hover.get(),
            self.ivars().pressed.get(),
        );
        if self.ivars().nav.get() {
            self.setNeedsDisplay();
        }
    }

    fn enlarge_sheet_cell(&self, on: bool) {
        let tip = self.toolTip().map(|s| s.to_string()).unwrap_or_default();
        if !tip.contains("点击后进入") {
            return;
        }
        if let Some(img) = self.image() {
            let b = self.bounds();
            let scale = if on { 1.12 } else { 1.0 };
            img.setSize(NSSize::new((b.size.width - 16.0).max(40.0) * scale, (b.size.height - 32.0).max(40.0) * scale));
        }
    }

    fn draw_nav(&self) {
        let bounds = self.bounds();
        let on = self.ivars().on.get();
        let hover = self.ivars().hover.get();
        let pressed = self.ivars().pressed.get();
        let tone = crate::theme::Pill { on, danger: false }.labelColor(hover || pressed);
        let color = rgb(tone);
        let icon_side = 18.0;
        // Buttons sit 8pt in from the sidebar. The symbol box starts 5pt into
        // the button so the visible glyph lands 15pt from the sidebar edge.
        let icon_x = 5.0;
        let icon_y = ((bounds.size.height - icon_side) * 0.5).round();
        if let Some(img) = self.image() {
            let drawn = tint_symbol(&img, &color);
            drawn.drawInRect(rect(icon_x, icon_y, icon_side, icon_side));
        }
        let title = self.title().to_string();
        let mut lines = title.split('\n');
        let primary = lines.next().unwrap_or("");
        let secondary = lines.next().unwrap_or("");
        let text_x = icon_x + icon_side + 10.0;
        let primary_font = if on {
            NSFont::boldSystemFontOfSize(13.0)
        } else {
            NSFont::systemFontOfSize(13.0)
        };
        let secondary_font = NSFont::systemFontOfSize(11.0);
        let block_h = if secondary.is_empty() { 16.0 } else { 16.0 + 14.0 };
        // Button drawing is flipped, so the smaller y sits toward the top.
        let top = (bounds.size.height - block_h) * 0.5;
        draw_nav_line(primary, &primary_font, &color, text_x, top);
        if !secondary.is_empty() {
            draw_nav_line(secondary, &secondary_font, &color, text_x, top + 16.0);
        }
    }
}

fn draw_nav_line(text: &str, font: &NSFont, color: &NSColor, x: f64, y: f64) {
    let attrs = unsafe {
        objc2_foundation::NSDictionary::from_retained_objects(
            &[
                objc2_app_kit::NSFontAttributeName,
                objc2_app_kit::NSForegroundColorAttributeName,
            ],
            &[
                Retained::cast_unchecked::<AnyObject>(font.retain()),
                Retained::cast_unchecked::<AnyObject>(color.retain()),
            ],
        )
    };
    let line = unsafe {
        objc2_foundation::NSAttributedString::new_with_attributes(&NSString::from_str(text), &attrs)
    };
    line.drawAtPoint(CGPoint::new(x, y));
}

fn tint_symbol(img: &NSImage, color: &NSColor) -> Retained<NSImage> {
    let colors = objc2_foundation::NSArray::from_slice(&[color]);
    let config = objc2_app_kit::NSImageSymbolConfiguration::configurationWithPaletteColors(&colors);
    img.imageWithSymbolConfiguration(&config).unwrap_or_else(|| img.retain())
}

fn pill(title: &str, tag: isize, target: &AnyObject, action: Sel) -> Retained<NSButton> {
    let this = PillButton::alloc(mtm()).set_ivars(PillIvars {
        on: Cell::new(false),
        danger: Cell::new(false),
        hover: Cell::new(false),
        pressed: Cell::new(false),
        nav: Cell::new(false),
    });
    let this: Retained<PillButton> = unsafe { msg_send![super(this), init] };
    this.setTitle(&NSString::from_str(title));
    unsafe {
        this.setTarget(Some(target));
        this.setAction(Some(action));
    }
    this.setTag(tag);
    studio_ux::ax(&this, title);
    this.setBordered(false);
    this.setWantsLayer(true);
    if let Some(layer) = this.layer() {
        layer.setCornerRadius(TG::radius);
    }
    paint_pill(&this, false, false);
    Retained::into_super(this)
}

fn paint_pill(b: &NSButton, on: bool, danger: bool) {
    if let Some(pill) = b.downcast_ref::<PillButton>() {
        pill.ivars().on.set(on);
        pill.ivars().danger.set(danger);
        pill.repaint();
        return;
    }
    paint_pill_state(b, on, danger, false, false);
}

fn paint_pill_state(b: &NSButton, on: bool, danger: bool, hover: bool, pressed: bool) {
    let p = crate::theme::Pill { on, danger };
    let fill = p.fill(pressed, hover);
    let text = p.labelColor(hover);
    if let Some(layer) = b.layer() {
        layer.setBackgroundColor(Some(&rgb(fill).CGColor()));
        layer.setCornerRadius(TG::radius);
        if on {
            layer.setBorderWidth(2.0);
            layer.setBorderColor(Some(&rgb(TG::focus()).CGColor()));
        } else {
            layer.setBorderWidth(0.0);
        }
    }
    // Chip counts use an attributed title. A content tint would paint the
    // whole chip one colour and hide the weaker number.
    let title = b.title().to_string();
    let chip_count = title
        .rsplit_once(' ')
        .map(|(_, count)| !count.is_empty() && count.chars().all(|c| c.is_ascii_digit()))
        .unwrap_or(false);
    if !chip_count {
        b.setContentTintColor(Some(&rgb(text)));
    }
}

fn restyle_tree(view: &NSView) {
    let role = view_role(view);
    if let Some(field) = view.downcast_ref::<NSTextField>() {
        let color = match role.as_str() {
            "tg-secondary" => TG::secondary(),
            "tg-link" => TG::link(),
            "tg-danger" => TG::danger(),
            "tg-body" | "tg-field" => TG::body(),
            "tg-text" => TG::text(),
            _ => {
                for sub in view.subviews().to_vec() {
                    restyle_tree(&sub);
                }
                return;
            }
        };
        field.setTextColor(Some(&rgb(color)));
    }
    if role == "tg-field" {
        if let Some(field) = view.downcast_ref::<NSTextField>() {
            field.setBackgroundColor(Some(&rgb(TG::bgOver())));
            field.setTextColor(Some(&rgb(TG::body())));
            if let Some(layer) = field.layer() {
                layer.setBackgroundColor(Some(&rgb(TG::bgOver()).CGColor()));
                layer.setCornerRadius(TG::radius);
            }
        }
    }
    if let Some(slider) = view.downcast_ref::<NSSlider>() {
        slider.setTrackFillColor(Some(&rgb(TG::accent())));
    tag_view(&slider, "tg-slider");
    }
    if role == "tg-bg" || role == "tg-separator" || role == "tg-stage" || role == "tg-search" || role == "tg-row" {
        view.setWantsLayer(true);
        if let Some(layer) = view.layer() {
            let c = match role.as_str() {
                "tg-separator" => TG::separator(),
                "tg-stage" => TG::stage(),
                "tg-search" => TG::bg(),
                "tg-row" => TG::bg(),
                _ => TG::bg(),
            };
            layer.setBackgroundColor(Some(&rgb(c).CGColor()));
            if role == "tg-search" {
                layer.setBorderWidth(1.0);
                layer.setCornerRadius(TG::radius);
                let focused = view.window().and_then(|w| w.firstResponder()).map(|r| {
                    let rp = Retained::as_ptr(&r) as *const ();
                    view.subviews().iter().any(|s| Retained::as_ptr(&s) as *const () == rp)
                }).unwrap_or(false);
                let border = if focused { TG::accent() } else { TG::separator() };
                layer.setBorderColor(Some(&rgb(border).CGColor()));
            }
        }
    }
        if let Some(btn) = view.downcast_ref::<NSButton>() {
        if let Some(pill) = btn.downcast_ref::<PillButton>() {
            pill.repaint();
        }
    }
    if let Some(pop) = view.downcast_ref::<NSPopUpButton>() {
        if let Some(a) = TG::nsAppearance() {
            pop.setAppearance(Some(&a));
        }
    }
    if let Some(well) = view.downcast_ref::<NSColorWell>() {
        if let Some(a) = TG::nsAppearance() {
            well.setAppearance(Some(&a));
        }
    }
    for sub in view.subviews().to_vec() {
        restyle_tree(&sub);
    }
}

struct RowIvars {
    hover: Cell<bool>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = RowIvars]
    struct SettingsRow;

    unsafe impl NSObjectProtocol for SettingsRow {}

    impl SettingsRow {
        #[unsafe(method(updateTrackingAreas))]
        fn updateTrackingAreas(&self) {
            let _: () = unsafe { msg_send![super(self), updateTrackingAreas] };
            for area in self.trackingAreas().to_vec() {
                self.removeTrackingArea(&area);
            }
            let area = unsafe {
                NSTrackingArea::initWithRect_options_owner_userInfo(
                    NSTrackingArea::alloc(),
                    self.bounds(),
                    NSTrackingAreaOptions::ActiveInKeyWindow
                        | NSTrackingAreaOptions::MouseEnteredAndExited
                        | NSTrackingAreaOptions::InVisibleRect,
                    Some(self as &SettingsRow as &AnyObject),
                    None,
                )
            };
            self.addTrackingArea(&area);
        }

        #[unsafe(method(mouseEntered:))]
        fn mouseEntered(&self, _e: &NSEvent) {
            self.ivars().hover.set(true);
            self.paint();
        }

        #[unsafe(method(mouseExited:))]
        fn mouseExited(&self, _e: &NSEvent) {
            self.ivars().hover.set(false);
            self.paint();
        }

        #[unsafe(method(mouseDown:))]
        fn mouseDown(&self, e: &NSEvent) {
            let p = self.convertPoint_fromView(e.locationInWindow(), None);
            for sub in self.subviews().to_vec() {
                if let Some(sw) = sub.downcast_ref::<NSSwitch>() {
                    let f = sw.frame();
                    if p.x >= f.origin.x && p.x <= f.origin.x + f.size.width && p.y >= f.origin.y && p.y <= f.origin.y + f.size.height {
                        return;
                    }
                    if sw.isEnabled() {
                        unsafe { sw.performClick(None) };
                    }
                    return;
                }
            }
        }
    }
);

impl SettingsRow {
    fn paint(&self) {
        self.setWantsLayer(true);
        if let Some(layer) = self.layer() {
            let fill = if self.ivars().hover.get() { TG::bgOver() } else { TG::bg() };
            layer.setBackgroundColor(Some(&rgb(fill).CGColor()));
            layer.setCornerRadius(TG::radiusSmall);
        }
    }
}

fn switch_row(title: &str, tag: isize, target: &AnyObject, action: Sel) -> (Retained<NSView>, Retained<NSSwitch>) {
    let this = SettingsRow::alloc(mtm()).set_ivars(RowIvars { hover: Cell::new(false) });
    let this: Retained<SettingsRow> = unsafe { msg_send![super(this), initWithFrame: rect(0.0, 0.0, 300.0, 28.0)] };
    tag_view(&this, "tg-row");
    this.paint();
    let lab = label(title, 13.0, TG::text(), false);
    lab.setFrame(rect(8.0, 4.0, 228.0, 20.0));
    let sw = NSSwitch::initWithFrame(NSSwitch::alloc(mtm()), rect(244.0, 2.0, 40.0, 24.0));
    unsafe {
        sw.setTarget(Some(target));
        sw.setAction(Some(action));
    }
    sw.setTag(tag);
    this.addSubview(&lab);
    this.addSubview(&sw);
    let hair = NSView::initWithFrame(NSView::alloc(mtm()), rect(8.0, 0.0, 284.0, 1.0));
    hair.setWantsLayer(true);
    tag_view(&hair, "tg-separator");
    if let Some(layer) = hair.layer() {
        layer.setBackgroundColor(Some(&rgb(TG::separator()).CGColor()));
    }
    this.addSubview(&hair);
    (Retained::into_super(this), sw)
}

fn slider(min: f64, max: f64, tag: isize, target: &AnyObject, action: Sel) -> Retained<NSSlider> {
    let s = NSSlider::initWithFrame(NSSlider::alloc(mtm()), rect(0.0, 0.0, 160.0, 20.0));
    s.setMinValue(min);
    s.setMaxValue(max);
    s.setContinuous(true);
    s.setTrackFillColor(Some(&rgb(TG::accent())));
    unsafe {
        s.setTarget(Some(target));
        s.setAction(Some(action));
    }
    s.setTag(tag);
    s
}

fn image_from_cg(img: &objc2_core_graphics::CGImage, side: f64) -> Retained<NSImage> {
    NSImage::initWithCGImage_size(NSImage::alloc(), img, NSSize::new(side, side))
}

fn retarget_tree(view: &NSView, target: &AnyObject) {
    unsafe {
        if view.respondsToSelector(sel!(setTarget:)) {
            let _: () = msg_send![view, setTarget: target];
        }
    }
    for sub in view.subviews().to_vec() {
        retarget_tree(&sub, target);
    }
}

fn wrapped_text_height(field: &NSTextField, width: f64) -> f64 {
    let width = width.max(40.0);
    if let Some(cell) = field.cell() {
        let size = cell.cellSizeForBounds(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(width, 400.0),
        ));
        return size.height.ceil().max(16.0);
    }
    18.0
}

fn hidden_chain(view: &NSView) -> bool {
    let mut current = Some(view.retain());
    while let Some(node) = current {
        if node.isHidden() {
            return true;
        }
        current = unsafe { node.superview() };
    }
    false
}

fn collect_visible_text(view: &NSView, root: &NSView, out: &mut Vec<(String, NSRect)>) {
    if view.isHidden() {
        return;
    }
    if let Some(field) = view.downcast_ref::<NSTextField>() {
        let text = field.stringValue().to_string();
        if !text.trim().is_empty() && !hidden_chain(view) {
            if let Some(frame) = visible_text_frame(view, root) {
                out.push((text, frame));
            }
        }
    }
    for sub in view.subviews().to_vec() {
        collect_visible_text(&sub, root, out);
    }
}

fn intersect_rect(a: NSRect, b: NSRect) -> Option<NSRect> {
    let x1 = a.origin.x.max(b.origin.x);
    let y1 = a.origin.y.max(b.origin.y);
    let x2 = (a.origin.x + a.size.width).min(b.origin.x + b.size.width);
    let y2 = (a.origin.y + a.size.height).min(b.origin.y + b.size.height);
    if x2 - x1 > 2.0 && y2 - y1 > 2.0 {
        Some(NSRect::new(NSPoint::new(x1, y1), NSSize::new(x2 - x1, y2 - y1)))
    } else {
        None
    }
}

fn visible_text_frame(view: &NSView, root: &NSView) -> Option<NSRect> {
    let mut frame = view.convertRect_toView(view.bounds(), Some(root));
    if let Some(scroll) = view.enclosingScrollView() {
        let clip = scroll.contentView();
        let vis = clip.convertRect_toView(clip.bounds(), Some(root));
        frame = intersect_rect(frame, vis)?;
    }
    let root_bounds = root.bounds();
    frame = intersect_rect(frame, root_bounds)?;
    if frame.size.width > 2.0 && frame.size.height > 2.0 {
        Some(frame)
    } else {
        None
    }
}

fn rects_overlap(a: NSRect, b: NSRect) -> bool {
    let x1 = a.origin.x.max(b.origin.x);
    let y1 = a.origin.y.max(b.origin.y);
    let x2 = (a.origin.x + a.size.width).min(b.origin.x + b.size.width);
    let y2 = (a.origin.y + a.size.height).min(b.origin.y + b.size.height);
    x2 - x1 > 1.5 && y2 - y1 > 1.5
}

/// Walks every control-centre page and reports overlapping text.
pub fn audit_layout() -> bool {
    let mut ok = true;
    OPEN_HUB.with(|h| {
        let Some(hub) = h.borrow().as_ref().cloned() else {
            println!("FAIL layout: the control centre is not open");
            ok = false;
            return;
        };
        let pages = [(0, 0, "playground"), (1, 0, "workshop-style"), (1, 1, "workshop-cursor"), (2, 0, "mechanism"), (3, 0, "sheet")];
        let sizes = [(1100.0, 760.0, ""), (980.0, 700.0, " min")];
        for (width, height, suffix) in sizes {
            hub.ivars().window.setFrame_display(rect(80.0, 80.0, width, height), true);
            for (tab, sub, name) in pages {
                hub.ivars().state.borrow_mut().tab = tab;
                hub.ivars().state.borrow_mut().subTab = sub;
                hub.refresh();
                hub.layout();
                let root = hub.ivars().root.clone();
                let mut fields = Vec::new();
                collect_visible_text(&root, &root, &mut fields);
                let mut page_ok = true;
                for i in 0..fields.len() {
                    for j in (i + 1)..fields.len() {
                        if rects_overlap(fields[i].1, fields[j].1) {
                            println!(
                                "FAIL layout {name}{suffix}: \"{}\" overlaps \"{}\"",
                                fields[i].0, fields[j].0
                            );
                            page_ok = false;
                            ok = false;
                        }
                    }
                }
                if page_ok {
                    println!("PASS layout {name}{suffix}: {} text fields stay apart", fields.len());
                }
                // M6: the style editor is taller than its scroll view, so
                // also audit the bottom of the editor (species trait chips +
                // genome sliders) where those controls are visible.
                if name == "workshop-style" {
                    let doc_h = hub.ivars().styleDoc.frame().size.height;
                    let clip_h = hub.ivars().styleScroll.contentSize().height;
                    if doc_h > clip_h + 4.0 {
                        hub.ivars().styleDoc.scrollPoint(NSPoint::new(0.0, 0.0));
                        let mut bottom = Vec::new();
                        collect_visible_text(&root, &root, &mut bottom);
                        let mut bottom_ok = true;
                        for i in 0..bottom.len() {
                            for j in (i + 1)..bottom.len() {
                                if rects_overlap(bottom[i].1, bottom[j].1) {
                                    println!(
                                        "FAIL layout {name}{suffix} bottom: \"{}\" overlaps \"{}\"",
                                        bottom[i].0, bottom[j].0
                                    );
                                    bottom_ok = false;
                                    ok = false;
                                }
                            }
                        }
                        if bottom_ok {
                            println!(
                                "PASS layout {name}{suffix} bottom: {} text fields stay apart",
                                bottom.len()
                            );
                        }
                        scroll_doc_to_top(&hub.ivars().styleScroll);
                    }
                    // M6: expanded action picker (all 21 acts) plus the
                    // declared reaction preview row must stay on-screen and
                    // not overlap each other or the tool buttons.
                    hub.ivars().state.borrow_mut().moreActs = true;
                    hub.refresh();
                    hub.layout();
                    let root = hub.ivars().root.clone();
                    let rb = root.bounds();
                    let mut rects: Vec<(String, NSRect)> = Vec::new();
                    for (i, b) in hub
                        .ivars()
                        .workshopActButtons
                        .iter()
                        .chain(hub.ivars().reactionButtons.iter())
                        .enumerate()
                    {
                        if b.isHidden() {
                            continue;
                        }
                        let r = b.convertRect_toView(b.bounds(), Some(&root));
                        if intersect_rect(r, rb).is_none() {
                            println!("FAIL layout {name}{suffix} expanded: button {i} is off-screen");
                            ok = false;
                        }
                        rects.push((format!("button{i}"), r));
                    }
                    for (i, b) in hub.ivars().reactionButtons.iter().enumerate() {
                        if b.isHidden() {
                            println!("FAIL layout {name}{suffix} expanded: reaction button {i} hidden");
                            ok = false;
                        }
                    }
                    let extra_btns: [(&str, &Retained<NSButton>); 4] = [
                        ("moreActs", &hub.ivars().ux.moreActs),
                        ("workshopBones", &hub.ivars().workshopBones),
                        ("styleTab", &hub.ivars().styleTab),
                        ("cursorTab", &hub.ivars().cursorTab),
                    ];
                    for (label, b) in extra_btns {
                        let r = b.convertRect_toView(b.bounds(), Some(&root));
                        rects.push((label.to_string(), r));
                    }
                    let mut overlap = false;
                    for i in 0..rects.len() {
                        for j in (i + 1)..rects.len() {
                            if rects_overlap(rects[i].1, rects[j].1) {
                                println!(
                                    "FAIL layout {name}{suffix} expanded: {} overlaps {}",
                                    rects[i].0, rects[j].0
                                );
                                overlap = true;
                                ok = false;
                            }
                        }
                    }
                    if !overlap {
                        println!(
                            "PASS layout {name}{suffix} expanded: {} buttons/reactions stay apart",
                            rects.len()
                        );
                    }
                    hub.ivars().state.borrow_mut().moreActs = false;
                    hub.refresh();
                    hub.layout();
                }
            }
        }
    });
    ok
}

fn note(text: &str) -> Retained<NSTextField> {
    // Helper copy uses body colour so it stays readable on light and dark canvases.
    let f = label(text, 12.0, TG::body(), false);
    f.setMaximumNumberOfLines(0);
    f.setUsesSingleLineMode(false);
    if let Some(cell) = f.cell() {
        cell.setWraps(true);
        cell.setUsesSingleLineMode(false);
    }
    tag_view(&f, "tg-note");
    f
}

/// Gallery and menu thumbnails.
pub enum Thumbs {}

struct ThumbCache {
    cache: HashMap<String, (Retained<NSImage>, u64)>,
    tick: u64,
}

thread_local! {
    static THUMBS: RefCell<ThumbCache> = RefCell::new(ThumbCache {
        cache: HashMap::new(),
        tick: 0,
    });
}

impl Thumbs {
    pub fn image(s: &Style) -> Retained<NSImage> {
        Self::cached(s, "", 72.0)
    }
    pub fn menuImage(s: &Style) -> Retained<NSImage> {
        Self::cached(s, "|menu26", 26.0)
    }
    fn cached(s: &Style, suffix: &str, side: f64) -> Retained<NSImage> {
        let key = format!("{}{}", s.visual_signature(), suffix);
        if let Some(img) = THUMBS.with(|c| {
            let mut c = c.borrow_mut();
            if let Some(e) = c.cache.get(&key).cloned() {
                c.tick += 1;
                let tick = c.tick;
                c.cache.insert(key.clone(), (e.0.clone(), tick));
                Some(e.0)
            } else {
                None
            }
        }) {
            return img;
        }
        let rendered = Still::image(
            s,
            Act::Idle,
            0.0,
            -2.2,
            1.4,
            framingcheck::crop(s),
            1.0,
            false,
        )
        .map(|g| image_from_cg(&g, side))
        .unwrap_or_else(|| NSImage::init(NSImage::alloc()));
        THUMBS.with(|c| {
            let mut c = c.borrow_mut();
            c.tick += 1;
            let tick = c.tick;
            c.cache.insert(key, (rendered.clone(), tick));
            if c.cache.len() > 220 {
                if let Some(old) = c
                    .cache
                    .iter()
                    .min_by_key(|(_, v)| v.1)
                    .map(|(k, _)| k.clone())
                {
                    c.cache.remove(&old);
                }
            }
        });
        rendered
    }
    pub fn prewarm() {
        // The gallery draws a thumbnail when its cell appears. Warming every
        // character at launch used to stall the first frame for no visible gain.
    }
}

/// Shared control-centre state.
pub struct StudioState {
    pub tab: i32,
    pub mechAct: Act,
    pub mechHeading: f32,
    pub mechFrame: i32,
    pub mechPlaying: bool,
    pub mechSpeed: f32,
    pub mechBones: bool,
    pub sheetAct: Act,
    pub sheetHeading: f32,
    pub sheetBones: bool,
    pub playgroundAct: Act,
    pub playgroundNonce: i32,
    pub yarnNonce: i32,
    pub workshopAct: Act,
    pub workshopBones: bool,
    pub subTab: i32,
    pub search: String,
    pub appliedSearch: String,
    pub group: Option<AnimalGroup>,
    pub filter: GalleryFilter,
    pub sheetCols: usize,
    pub sheetKeys: bool,
    pub perchOpen: bool,
    pub compare: bool,
    pub baseline: Option<Style>,
    pub undoDelete: Option<Style>,
    pub undoEdit: Option<Style>,
    pub mechQuery: String,
    pub moreActs: bool,
    pub fromSheetFrame: Option<i32>,
    pub toastUntil: f64,
    pub pendingScroll: Option<f64>,
    pub animalQuery: String,
    pub animalChoices: Vec<Animal>,
}

impl Default for StudioState {
    fn default() -> Self {
        Self {
            tab: 0,
            mechAct: Act::Walk,
            mechHeading: -2.3,
            mechFrame: 0,
            mechPlaying: true,
            mechSpeed: 1.0,
            mechBones: true,
            sheetAct: Act::Walk,
            sheetHeading: -2.3,
            sheetBones: true,
            playgroundAct: Act::Idle,
            playgroundNonce: 0,
            yarnNonce: 0,
            workshopAct: Act::Idle,
            workshopBones: true,
            subTab: 0,
            search: String::new(),
            appliedSearch: String::new(),
            group: None,
            filter: GalleryFilter::All,
            sheetCols: 4,
            sheetKeys: false,
            perchOpen: true,
            compare: false,
            baseline: None,
            undoDelete: None,
            undoEdit: None,
            mechQuery: String::new(),
            moreActs: false,
            fromSheetFrame: None,
            toastUntil: 0.0,
            pendingScroll: None,
            animalQuery: String::new(),
            animalChoices: Vec::new(),
        }
    }
}

struct SandboxIvars {
    model: ModelRef,
    state: Rc<RefCell<StudioState>>,
    cat: CatView,
    follower: RefCell<Follower>,
    last: Cell<f64>,
    pointer: Cell<(f64, f64)>,
    manualUntil: Cell<f64>,
    lastTrigger: Cell<i32>,
    lastYarn: Cell<i32>,
    yarnPos: Cell<(f64, f64)>,
    yarnVel: Cell<(f64, f64)>,
    yarnSpin: Cell<f64>,
    yarnGrabbed: Cell<bool>,
    placed: Cell<bool>,
    perchDemoUntil: Cell<f64>,
    link: RefCell<Option<Retained<CADisplayLink>>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = SandboxIvars]
    struct SandboxHost;

    unsafe impl NSObjectProtocol for SandboxHost {}

    impl SandboxHost {
        #[unsafe(method(acceptsFirstMouse:))]
        fn acceptsFirstMouse(&self, _e: Option<&NSEvent>) -> bool { true }

        #[unsafe(method(mouseDownCanMoveWindow))]
        fn mouseDownCanMoveWindow(&self) -> bool { false }

        #[unsafe(method(viewDidMoveToWindow))]
        fn viewDidMoveToWindow(&self) {
            install_tracking(self);
        }

        #[unsafe(method(mouseMoved:))]
        fn mouseMoved(&self, e: &NSEvent) {
            let p = self.convertPoint_fromView(e.locationInWindow(), None);
            self.ivars().pointer.set((p.x, p.y));
        }

        #[unsafe(method(mouseDown:))]
        fn mouseDown(&self, e: &NSEvent) {
            let p = self.convertPoint_fromView(e.locationInWindow(), None);
            self.ivars().pointer.set((p.x, p.y));
            let y = self.ivars().yarnPos.get();
            if (p.x - y.0).hypot(p.y - y.1) < 24.0 {
                self.ivars().yarnGrabbed.set(true);
                self.ivars().yarnVel.set((0.0, 0.0));
            }
        }

        #[unsafe(method(mouseDragged:))]
        fn mouseDragged(&self, e: &NSEvent) {
            let p = self.convertPoint_fromView(e.locationInWindow(), None);
            if self.ivars().yarnGrabbed.get() {
                let y = self.ivars().yarnPos.get();
                let dt = 1.0 / 60.0;
                self.ivars().yarnVel.set(((p.x - y.0) / dt * 0.55, (p.y - y.1) / dt * 0.55));
                self.ivars().yarnSpin.set(self.ivars().yarnSpin.get() - (p.x - y.0) / 16.0);
                self.ivars().yarnPos.set((p.x, p.y));
            }
            self.ivars().pointer.set((p.x, p.y));
        }

        #[unsafe(method(mouseUp:))]
        fn mouseUp(&self, _e: &NSEvent) {
            self.ivars().yarnGrabbed.set(false);
        }

        #[unsafe(method(drawRect:))]
        fn drawRect(&self, _dirty: NSRect) {
            let Some(gc) = NSGraphicsContext::currentContext() else { return };
            let c = gc.CGContext();
            let b = self.bounds();
            // The window hands this view a clip as large as the whole
            // content view, so the stage gradient would otherwise paint
            // over the sidebar. Keep every stroke inside the sandbox.
            CGContext::save_g_state(Some(&c));
            CGContext::clip_to_rect(Some(&c), b);
            let tok = TG::token();
            let top = hex_ns(&tok.stageTop);
            let bot = hex_ns(&tok.stageBottom);
            let colors = objc2_core_foundation::CFArray::from_objects(&[&*top.CGColor(), &*bot.CGColor()]);
            if let Some(g) = unsafe { CGGradient::with_colors(None, Some(colors.as_opaque()), std::ptr::null()) } {
                CGContext::draw_linear_gradient(
                    Some(&c),
                    Some(&g),
                    CGPoint::new(0.0, b.size.height),
                    CGPoint::new(0.0, 0.0),
                    objc2_core_graphics::CGGradientDrawingOptions(0),
                );
            }
            let grid = TG::secondary();
            CGContext::set_fill_color_with_color(
                Some(&c),
                Some(&NSColor::colorWithSRGBRed_green_blue_alpha(grid.0, grid.1, grid.2, 0.22).CGColor()),
            );
            let mut gx = 20.0;
            while gx < b.size.width {
                let mut gy = 20.0;
                while gy < b.size.height {
                    CGContext::fill_ellipse_in_rect(Some(&c), cgrect(gx - 1.0, gy - 1.0, 2.0, 2.0));
                    gy += 24.0;
                }
                gx += 24.0;
            }
            let wr = mock_window_in(b.size.width, b.size.height);
            let show_demo = self.ivars().state.borrow().perchOpen;
            let path = unsafe { CGPath::with_rounded_rect(wr, 10.0, 10.0, std::ptr::null()) };
            if show_demo {
            CGContext::save_g_state(Some(&c));
            let shade = TG::shadow();
            CGContext::set_shadow_with_color(
                Some(&c),
                CGSize::new(0.0, -4.0),
                10.0,
                Some(&NSColor::colorWithSRGBRed_green_blue_alpha(shade.0, shade.1, shade.2, 0.12).CGColor()),
            );
            CGContext::add_path(Some(&c), Some(&path));
            CGContext::set_fill_color_with_color(Some(&c), Some(&hex_ns(&tok.bg).colorWithAlphaComponent(0.92).CGColor()));
            CGContext::fill_path(Some(&c));
            CGContext::restore_g_state(Some(&c));
            CGContext::add_path(Some(&c), Some(&path));
            let stroke = TG::separator();
            CGContext::set_stroke_color_with_color(Some(&c), Some(&rgb(stroke).CGColor()));
            CGContext::set_line_width(Some(&c), 1.0);
            CGContext::stroke_path(Some(&c));
            CGContext::set_fill_color_with_color(Some(&c), Some(&hex_ns(&tok.chromeBg).CGColor()));
            CGContext::fill_rect(Some(&c), cgrect(wr.origin.x, wr.origin.y + wr.size.height - 24.0, wr.size.width, 24.0));
            for (ox, hex) in [(12.0, Semantic::closeLight), (26.0, Semantic::minLight), (40.0, Semantic::zoomLight)] {
                CGContext::set_fill_color_with_color(Some(&c), Some(&hex_ns(hex).CGColor()));
                CGContext::fill_ellipse_in_rect(Some(&c), cgrect(wr.origin.x + ox - 4.0, wr.origin.y + wr.size.height - 16.0, 8.0, 8.0));
            }
            let font = NSFont::systemFontOfSize(10.5);
            let color = hex_ns(&tok.chromeText);
            let attrs = unsafe {
                objc2_foundation::NSDictionary::from_retained_objects(
                    &[
                        objc2_app_kit::NSFontAttributeName,
                        objc2_app_kit::NSForegroundColorAttributeName,
                    ],
                    &[
                        Retained::cast_unchecked::<AnyObject>(font.retain()),
                        Retained::cast_unchecked::<AnyObject>(color.retain()),
                    ],
                )
            };
            let title = unsafe {
                objc2_foundation::NSAttributedString::new_with_attributes(
                    &NSString::from_str("悬停可攀爬"),
                    &attrs,
                )
            };
            title.drawAtPoint(CGPoint::new(wr.origin.x + 54.0, wr.origin.y + wr.size.height - 19.0));
            }
            let yarn = self.ivars().yarnPos.get();
            let spin = self.ivars().yarnSpin.get();
            CGContext::save_g_state(Some(&c));
            let yarnShade = TG::shadow();
            CGContext::set_fill_color_with_color(
                Some(&c),
                Some(&NSColor::colorWithSRGBRed_green_blue_alpha(yarnShade.0, yarnShade.1, yarnShade.2, 0.13).CGColor()),
            );
            CGContext::fill_ellipse_in_rect(Some(&c), cgrect(yarn.0 - 14.0, yarn.1 - 18.0, 28.0, 9.0));
            CGContext::translate_ctm(Some(&c), yarn.0, yarn.1);
            CGContext::rotate_ctm(Some(&c), spin);
            let yr = cgrect(-16.0, -16.0, 32.0, 32.0);
            CGContext::set_fill_color_with_color(Some(&c), Some(&rgb(TG::onAccent()).CGColor()));
            CGContext::fill_ellipse_in_rect(Some(&c), cgrect(-17.8, -17.8, 35.6, 35.6));
            CGContext::add_ellipse_in_rect(Some(&c), yr);
            CGContext::clip(Some(&c));
            CGContext::set_fill_color_with_color(Some(&c), Some(&hex_ns(Semantic::yarn).CGColor()));
            CGContext::fill_rect(Some(&c), yr);
            CGContext::set_stroke_color_with_color(Some(&c), Some(&hex_ns(Semantic::yarnShade).CGColor()));
            CGContext::set_line_width(Some(&c), 1.2);
            for g in [0.5, -1.0, 2.2] {
                CGContext::save_g_state(Some(&c));
                CGContext::rotate_ctm(Some(&c), g);
                for i in 0..4 {
                    let y = -7.0 + i as f64 * 4.5;
                    let p = CGMutablePath::new();
                    unsafe {
                        CGMutablePath::move_to_point(Some(&p), std::ptr::null(), -16.0, y);
                        CGMutablePath::add_quad_curve_to_point(Some(&p), std::ptr::null(), 0.0, y + 6.0, 16.0, y);
                    }
                    CGContext::add_path(Some(&c), Some(&p));
                    CGContext::stroke_path(Some(&c));
                }
                CGContext::restore_g_state(Some(&c));
            }
            CGContext::restore_g_state(Some(&c));
            CGContext::restore_g_state(Some(&c));
        }

        #[unsafe(method(tick:))]
        fn tick(&self, l: &CADisplayLink) {
            let Some(w) = self.window() else { return };
            let hidden = !w.isVisible() || w.isMiniaturized() || self.isHiddenOrHasHiddenAncestor();
            pace_link(l, hidden, !self.ivars().model.borrow().enabled);
            if hidden {
                return;
            }
            let now = l.timestamp();
            let last = self.ivars().last.get();
            let dt = if last == 0.0 { 1.0 / 60.0 } else { (now - last).min(0.05) };
            self.ivars().last.set(now);
            let b0 = self.bounds();
            if !self.ivars().placed.get() && b0.size.width > 80.0 {
                self.ivars().placed.set(true);
                self.ivars().follower.borrow_mut().jump(CGPoint::new(b0.size.width * 0.28, b0.size.height * 0.42));
                self.ivars().yarnPos.set((b0.size.width * 0.70, b0.size.height * 0.36));
                self.ivars().pointer.set((b0.size.width * 0.42, b0.size.height * 0.40));
            }
            if now < self.ivars().perchDemoUntil.get() {
                let wr = mock_window_in(b0.size.width, b0.size.height);
                self.ivars().pointer.set((wr.origin.x + wr.size.width * 0.5, wr.origin.y + wr.size.height));
            }
            let st = self.ivars().state.borrow();
            if st.playgroundNonce != self.ivars().lastTrigger.get() {
                self.ivars().lastTrigger.set(st.playgroundNonce);
                let act = st.playgroundAct;
                self.ivars().follower.borrow_mut().anim.play(act, true);
                self.ivars().manualUntil.set(now + act.duration().unwrap_or(2.2) as f64);
            }
            if st.yarnNonce != self.ivars().lastYarn.get() {
                self.ivars().lastYarn.set(st.yarnNonce);
                let b = self.bounds();
                self.ivars().yarnPos.set((b.size.width * 0.70, b.size.height * 0.36));
                self.ivars().yarnVel.set((-260.0, 180.0));
            }
            drop(st);
            let paused = !self.ivars().model.borrow().enabled;
            let reduce = studio_ux::reduce_motion();
            if paused {
                let model = self.ivars().model.borrow();
                let k = (model.size / 96.0).clamp(0.55, 1.05);
                let bones = model.showBones;
                let style = model.current.clone();
                drop(model);
                let mut f = self.ivars().follower.borrow_mut();
                let sz = CGSize::new(canvasW as f64 * k, canvasH as f64 * k);
                let origin = CGPoint::new(f.pos.x - originU.x as f64 * k, f.pos.y - originU.y as f64 * k);
                self.ivars().cat.setFrame(CGRect::new(origin, sz));
                self.ivars().cat.render(&mut f.anim, &style, bones);
                drop(f);
                self.setNeedsDisplay(true);
                return;
            }
            let dt = if reduce { dt * 0.35 } else { dt };
            if !self.ivars().yarnGrabbed.get() {
                let mut p = self.ivars().yarnPos.get();
                let mut v = self.ivars().yarnVel.get();
                p.0 += v.0 * dt;
                p.1 += v.1 * dt;
                self.ivars().yarnSpin.set(self.ivars().yarnSpin.get() - v.0 * dt / 16.0);
                let damp = (-1.7 * dt).exp();
                v.0 *= damp;
                v.1 *= damp;
                if v.0.hypot(v.1) < 4.0 { v = (0.0, 0.0); }
                let b = self.bounds();
                let minx = 24.0;
                let maxx = (b.size.width - 24.0).max(minx);
                let miny = 24.0;
                let maxy = (b.size.height - 24.0).max(miny);
                if p.0 < minx { p.0 = minx; v.0 = v.0.abs() * 0.72; }
                if p.0 > maxx { p.0 = maxx; v.0 = -v.0.abs() * 0.72; }
                if p.1 < miny { p.1 = miny; v.1 = v.1.abs() * 0.72; }
                if p.1 > maxy { p.1 = maxy; v.1 = -v.1.abs() * 0.72; }
                self.ivars().yarnPos.set(p);
                self.ivars().yarnVel.set(v);
            }
            let model = self.ivars().model.borrow();
            let k = (model.size / 96.0).clamp(0.55, 1.05);
            {
                let mut f = self.ivars().follower.borrow_mut();
                f.size = k;
                f.allowSleep = model.naps;
                if now < self.ivars().manualUntil.get() {
                    f.anim.gait = if f.anim.act == Act::Run { 2.6 } else { 1.5 };
                    f.anim.step(dt as f32);
                } else {
                    let mut m = MouseSample::default();
                    let yarn = self.ivars().yarnPos.get();
                    let vel = self.ivars().yarnVel.get();
                    let ptr = self.ivars().pointer.get();
                    m.p = if self.ivars().yarnGrabbed.get() || vel.0.hypot(vel.1) > 35.0 {
                        CGPoint::new(yarn.0, yarn.1)
                    } else {
                        CGPoint::new(ptr.0, ptr.1)
                    };
                    m.left = false;
                    m.leftClicks = 0;
                    m.rightClicks = 0;
                    if model.windowPerching && self.ivars().state.borrow().perchOpen {
                        let b = self.bounds();
                        let wr = mock_window_in(b.size.width, b.size.height);
                        let ledge = WindowLedge::bar(
                            wr.origin.x + 32.0,
                            wr.origin.x + wr.size.width - 32.0,
                            wr.origin.y + wr.size.height,
                        );
                        if ptr.0 >= ledge.minX - 24.0 && ptr.0 <= ledge.maxX + 24.0 && (ptr.1 - ledge.y).abs() < 34.0 {
                            m.perchLedge = Some(ledge);
                        }
                    }
                    f.step(dt, &m);
                }
                let sz = CGSize::new(canvasW as f64 * k, canvasH as f64 * k);
                let origin = CGPoint::new(f.pos.x - originU.x as f64 * k, f.pos.y - originU.y as f64 * k);
                self.ivars().cat.setFrame(CGRect::new(origin, sz));
                let bones = model.showBones;
                let style = model.current.clone();
                drop(model);
                self.ivars().cat.render(&mut f.anim, &style, bones);
            }
            self.setNeedsDisplay(true);
        }
    }
);

fn mock_window(width: f64) -> CGRect {
    mock_window_in(width, 310.0)
}

fn mock_window_in(width: f64, height: f64) -> CGRect {
    // Top-right demo strip; the pet and yarn keep the open floor.
    cgrect((width - 236.0).max(24.0), (height - 104.0).max(18.0), 212.0, 86.0)
}

struct StageIvars {
    model: ModelRef,
    state: Rc<RefCell<StudioState>>,
    cat: CatView,
    anim: RefCell<Animator>,
    last: Cell<f64>,
    link: RefCell<Option<Retained<CADisplayLink>>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = StageIvars]
    struct StageHost;

    unsafe impl NSObjectProtocol for StageHost {}

    impl StageHost {
        #[unsafe(method(acceptsFirstMouse:))]
        fn acceptsFirstMouse(&self, _e: Option<&NSEvent>) -> bool { true }

        #[unsafe(method(mouseDownCanMoveWindow))]
        fn mouseDownCanMoveWindow(&self) -> bool { false }

        #[unsafe(method(mouseDragged:))]
        fn mouseDragged(&self, e: &NSEvent) {
            let mut a = self.ivars().anim.borrow_mut();
            a.heading = wrapAngle(a.heading + e.deltaX() as f32 * 0.014);
        }

        #[unsafe(method(layout))]
        fn layout(&self) {
            self.ivars().cat.setFrame(fit_canvas(self));
        }

        #[unsafe(method(tick:))]
        fn tick(&self, l: &CADisplayLink) {
            let Some(w) = self.window() else { return };
            let hidden = !w.isVisible() || w.isMiniaturized() || self.isHiddenOrHasHiddenAncestor();
            pace_link(l, hidden, !self.ivars().model.borrow().enabled);
            if hidden { return; }
            let paused = !self.ivars().model.borrow().enabled;
            self.ivars().cat.setFrame(fit_canvas(self));
            let now = l.timestamp();
            let last = self.ivars().last.get();
            let dt = if last == 0.0 { 1.0 / 60.0 } else { (now - last).min(0.05) };
            self.ivars().last.set(now);
            let st = self.ivars().state.borrow();
            let act = st.workshopAct;
            let bones = st.workshopBones;
            drop(st);
            let mut a = self.ivars().anim.borrow_mut();
            a.gait = if act == Act::Run { 2.7 } else { 1.5 };
            if a.finished() { a.play(act, true); }
            if !paused {
                let dt = if studio_ux::reduce_motion() { dt * 0.35 } else { dt };
                a.step(dt as f32);
            }
            let mut style = {
                let st = self.ivars().state.borrow();
                if st.compare {
                    st.baseline.clone().unwrap_or_else(|| self.ivars().model.borrow().current.clone())
                } else {
                    self.ivars().model.borrow().current.clone()
                }
            };
            style.apply_genome_preview();
            self.ivars().cat.render(&mut a, &style, bones);
        }
    }
);

struct MechIvars {
    model: ModelRef,
    state: Rc<RefCell<StudioState>>,
    cat: CatView,
    anim: RefCell<Animator>,
    last: Cell<f64>,
    playingT: Cell<f32>,
    lastAct: Cell<Act>,
    lastFrame: Cell<i32>,
    wasPlaying: Cell<bool>,
    lastPublish: Cell<f64>,
    link: RefCell<Option<Retained<CADisplayLink>>>,
    frameLabel: RefCell<Option<Retained<NSTextField>>>,
    frameSlider: RefCell<Option<Retained<NSSlider>>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = MechIvars]
    struct MechHost;

    unsafe impl NSObjectProtocol for MechHost {}

    impl MechHost {
        #[unsafe(method(acceptsFirstMouse:))]
        fn acceptsFirstMouse(&self, _e: Option<&NSEvent>) -> bool { true }

        #[unsafe(method(mouseDownCanMoveWindow))]
        fn mouseDownCanMoveWindow(&self) -> bool { false }

        #[unsafe(method(mouseDragged:))]
        fn mouseDragged(&self, e: &NSEvent) {
            let mut st = self.ivars().state.borrow_mut();
            st.mechHeading = wrapAngle(st.mechHeading + e.deltaX() as f32 * 0.015);
        }

        #[unsafe(method(layout))]
        fn layout(&self) {
            self.ivars().cat.setFrame(fit_canvas(self));
        }

        #[unsafe(method(tick:))]
        fn tick(&self, l: &CADisplayLink) {
            let Some(w) = self.window() else { return };
            let hidden = !w.isVisible() || w.isMiniaturized() || self.isHiddenOrHasHiddenAncestor();
            pace_link(l, hidden, !self.ivars().model.borrow().enabled);
            if hidden { return; }
            let paused = !self.ivars().model.borrow().enabled;
            self.ivars().cat.setFrame(fit_canvas(self));
            let now = l.timestamp();
            let last = self.ivars().last.get();
            let dt = if last == 0.0 { 1.0 / 60.0 } else { (now - last).min(0.05) };
            self.ivars().last.set(now);
            let mut st = self.ivars().state.borrow_mut();
            let act = st.mechAct;
            let dur = act.cycleDuration();
            if act != self.ivars().lastAct.get() {
                self.ivars().lastAct.set(act);
                self.ivars().anim.borrow_mut().play(act, true);
                self.ivars().playingT.set(dur * st.mechFrame as f32 / 24.0);
            }
            let mut a = self.ivars().anim.borrow_mut();
            a.heading = st.mechHeading;
            a.gait = if act == Act::Run { 2.6 } else { 1.6 };
            if st.mechPlaying && !paused {
                let speed = if studio_ux::reduce_motion() { st.mechSpeed * 0.35 } else { st.mechSpeed };
                let t = (self.ivars().playingT.get() + dt as f32 * speed) % dur;
                self.ivars().playingT.set(t);
                let frameIdx = ((t / dur) * 24.0) as i32 % 24;
                self.ivars().lastFrame.set(frameIdx);
                let force = !self.ivars().wasPlaying.get();
                if frameIdx != st.mechFrame && (force || now - self.ivars().lastPublish.get() > 0.066) {
                    self.ivars().lastPublish.set(now);
                    st.mechFrame = frameIdx;
                    if let Some(label) = self.ivars().frameLabel.borrow().as_ref() {
                        label.setStringValue(&NSString::from_str(&format!("第 {} / 24 帧", frameIdx + 1)));
                    }
                    if let Some(slider) = self.ivars().frameSlider.borrow().as_ref() {
                        slider.setDoubleValue(frameIdx as f64);
                    }
                }
                a.seek(t);
            } else {
                let idx = if self.ivars().wasPlaying.get() { self.ivars().lastFrame.get() } else { st.mechFrame };
                let t = dur * idx as f32 / 24.0;
                self.ivars().playingT.set(t);
                a.seek(t);
            }
            self.ivars().wasPlaying.set(st.mechPlaying);
            let bones = st.mechBones;
            drop(st);
            let style = self.ivars().model.borrow().current.clone();
            self.ivars().cat.render(&mut a, &style, bones);
        }
    }
);

fn start_link(view: &NSView, target: &AnyObject) -> Retained<CADisplayLink> {
    let link = unsafe { view.displayLinkWithTarget_selector(target, sel!(tick:)) };
    link.setPreferredFrameRateRange(CAFrameRateRange { minimum: 15.0, maximum: 60.0, preferred: 60.0 });
    unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
    link
}

fn pace_link(link: &CADisplayLink, hidden: bool, paused: bool) {
    let want = if hidden { 1.0 } else if paused { 15.0 } else { 60.0 };
    if link.preferredFrameRateRange().preferred != want {
        link.setPreferredFrameRateRange(CAFrameRateRange {
            minimum: want.min(15.0),
            maximum: want.max(15.0),
            preferred: want,
        });
    }
}

struct HubIvars {
    model: ModelRef,
    overlay: Rc<Overlay>,
    state: Rc<RefCell<StudioState>>,
    window: Retained<NSWindow>,
    root: Retained<NSView>,
    pages: Vec<Retained<NSView>>,
    sidebarButtons: Vec<Retained<NSButton>>,
    sandbox: Retained<SandboxHost>,
    stage: Retained<StageHost>,
    mech: Retained<MechHost>,
    headerName: Retained<NSTextField>,
    headerThumb: Retained<NSView>,
    playEnable: Retained<NSButton>,
    playMute: Retained<NSButton>,
    yarnDesk: Retained<NSButton>,
    sizeSlider: Retained<NSSlider>,
    volSlider: Retained<NSSlider>,
    bonesSw: Retained<NSSwitch>,
    perchSw: Retained<NSSwitch>,
    searchField: Retained<NSTextField>,
    galleryHost: Retained<NSView>,
    sheetHost: Retained<NSView>,
    sheetNotice: Retained<NSTextField>,
    appearance: Retained<NSPopUpButton>,
    styleScroll: Retained<NSScrollView>,
    cursorScroll: Retained<NSScrollView>,
    nameField: Retained<NSTextField>,
    wordField: Retained<NSTextField>,
    emojiField: Retained<NSTextField>,
    animalPop: Retained<NSPopUpButton>,
    styleDoc: Retained<NSView>,
    styleDynamic: Retained<NSView>,
    builtinNote: Retained<NSTextField>,
    pictureRow: Retained<NSView>,
    deleteBtn: Retained<NSButton>,
    workshopBones: Retained<NSButton>,
    cursorSwitches: Vec<Retained<NSSwitch>>,
    pointerSizeSlider: Retained<NSSlider>,
    pointerSizeLabel: Retained<NSTextField>,
    pointerSpeedSlider: Retained<NSSlider>,
    pointerFillWell: Retained<NSColorWell>,
    pointerOutlineWell: Retained<NSColorWell>,
    loginError: Retained<NSTextField>,
    mechPlay: Retained<NSButton>,
    mechFrameLabel: Retained<NSTextField>,
    mechFrameSlider: Retained<NSSlider>,
    mechBonesSw: Retained<NSSwitch>,
    sheetBonesSw: Retained<NSSwitch>,
    sheetActPop: Retained<NSPopUpButton>,
    sheetHeadingPop: Retained<NSPopUpButton>,
    groupButtons: Vec<Retained<NSButton>>,
    mechActButtons: Vec<Retained<NSButton>>,
    mechHeadingButtons: Vec<Retained<NSButton>>,
    mechSpeedButtons: Vec<Retained<NSButton>>,
    editorSig: RefCell<String>,
    filtered: RefCell<Vec<Style>>,
    playSub: Retained<NSTextField>,
    playSizeLabel: Retained<NSTextField>,
    playVolLabel: Retained<NSTextField>,
    pointerSpeedLabel: Retained<NSTextField>,
    cursorVolSlider: Retained<NSSlider>,
    workshopActButtons: Vec<Retained<NSButton>>,
    reactionButtons: Vec<Retained<NSButton>>,
    styleTab: Retained<NSButton>,
    cursorTab: Retained<NSButton>,
    pointerStepButtons: Vec<Retained<NSButton>>,
    searchStamp: Cell<f64>,
    galleryScrollKey: RefCell<String>,
    editorPageKey: RefCell<String>,
    sheetCache: RefCell<Vec<(String, Vec<Retained<NSImage>>)>>,
    sheetNoticeLocked: Cell<bool>,
    sheetGen: Cell<u32>,
    sheetBusy: Cell<bool>,
    sheetOut: Arc<Mutex<Option<(u32, String, Vec<CFRetained<CGImage>>)>>>,
    exportOut: Arc<Mutex<Option<(bool, String)>>>,
    searchClear: Retained<NSButton>,
    sidebar: Retained<NSView>,
    playTitle: Retained<NSTextField>,
    playActsTitle: Retained<NSTextField>,
    playLiveTitle: Retained<NSTextField>,
    toss: Retained<NSButton>,
    playActButtons: Vec<Retained<NSButton>>,
    bonesRow: Retained<NSView>,
    perchRow: Retained<NSView>,
    playSizeCaption: Retained<NSTextField>,
    playVolCaption: Retained<NSTextField>,
    searchBox: Retained<NSView>,
    randBtn: Retained<NSButton>,
    dupBtn: Retained<NSButton>,
    galleryTitle: Retained<NSTextField>,
    galleryScroll: Retained<NSScrollView>,
    rotateHint: Retained<NSTextField>,
    mechActLabel: Retained<NSTextField>,
    boneLegend: Retained<NSTextField>,
    mechPrev: Retained<NSButton>,
    mechNext: Retained<NSButton>,
    mechBonesRow: Retained<NSView>,
    sheetActLabel: Retained<NSTextField>,
    sheetBonesRow: Retained<NSView>,
    exportBtn: Retained<NSButton>,
    sheetScroll: Retained<NSScrollView>,
    hairline: Retained<NSView>,
    sideTitle: Retained<NSTextField>,
    appearanceLabel: Retained<NSTextField>,
    ux: UxChrome,
}

/// Extra chrome added for the 100 interface revisions.
struct UxChrome {
    status: Retained<NSTextField>,
    toast: Retained<NSTextField>,
    undoBtn: Retained<NSButton>,
    favBtn: Retained<NSButton>,
    compareBtn: Retained<NSButton>,
    headingLabel: Retained<NSTextField>,
    resetHeading: Retained<NSButton>,
    moreActs: Retained<NSButton>,
    hideBanner: Retained<NSTextField>,
    playStatus: Retained<NSTextField>,
    sandboxHint: Retained<NSTextField>,
    perchToggle: Retained<NSButton>,
    sheetTitle: Retained<NSTextField>,
    sheetCols: Retained<NSPopUpButton>,
    sheetKeys: Retained<NSButton>,
    openFolder: Retained<NSButton>,
    loginHelp: Retained<NSButton>,
    mechSearch: Retained<NSTextField>,
    mechHint: Retained<NSTextField>,
    headingReadout: Retained<NSTextField>,
    resetMechHeading: Retained<NSButton>,
    speedNote: Retained<NSTextField>,
    intro: Retained<NSView>,
    nameError: Retained<NSTextField>,
    hiddenReason: Retained<NSTextField>,
    groupScroll: Retained<NSScrollView>,
    chipHost: Retained<NSView>,
    exportPath: RefCell<String>,
    animalFilter: Retained<NSTextField>,
    imageError: Retained<NSTextField>,
    petSizeReadout: Retained<NSTextField>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = HubIvars]
    struct Hub;

    unsafe impl NSObjectProtocol for Hub {}

    unsafe impl NSControlTextEditingDelegate for Hub {}

    unsafe impl NSTextFieldDelegate for Hub {}

    impl Hub {
        #[unsafe(method(pickTab:))]
        fn pickTab(&self, sender: &NSButton) {
            self.ivars().state.borrow_mut().tab = sender.tag() as i32;
            self.persist_ui();
            self.refresh();
        }

        #[unsafe(method(jumpPlaySize:))]
        fn jumpPlaySize(&self, _s: Option<&AnyObject>) {
            self.ivars().state.borrow_mut().tab = 0;
            self.persist_ui();
            self.refresh();
        }

        #[unsafe(method(toggleEnabled:))]
        fn toggleEnabled(&self, _s: Option<&AnyObject>) {
            let mut m = self.ivars().model.borrow_mut();
            let on = !m.enabled;
            m.set_enabled(on);
            self.refresh();
        }

        #[unsafe(method(toggleSounds:))]
        fn toggleSounds(&self, _s: Option<&AnyObject>) {
            let mut m = self.ivars().model.borrow_mut();
            let on = !m.sounds;
            m.set_sounds(on);
            if on { m.sound(Act::Meow); }
            self.refresh();
        }

        #[unsafe(method(playAct:))]
        fn playAct(&self, sender: &NSButton) {
            let i = sender.tag() as usize;
            if let Some(act) = Act::QUICK_BAR.get(i).copied() {
                {
                    let mut st = self.ivars().state.borrow_mut();
                    st.playgroundAct = act;
                    st.playgroundNonce += 1;
                }
                self.ivars().model.borrow().sound(act);
                self.ivars().overlay.play_act(act);
            }
        }

        #[unsafe(method(tossSandboxYarn:))]
        fn tossSandboxYarn(&self, _s: Option<&AnyObject>) {
            self.ivars().state.borrow_mut().yarnNonce += 1;
        }

        #[unsafe(method(sizeChanged:))]
        fn sizeChanged(&self, sender: &NSSlider) {
            self.ivars().model.borrow_mut().set_size(sender.doubleValue());
            self.ivars().playSizeLabel.setStringValue(&NSString::from_str(&format!("{}pt", sender.doubleValue().round() as i32)));
        }

        #[unsafe(method(volChanged:))]
        fn volChanged(&self, sender: &NSSlider) {
            self.ivars().model.borrow_mut().set_soundVolume(sender.doubleValue());
            self.ivars().playVolLabel.setStringValue(&NSString::from_str(&format!("{}%", (sender.doubleValue() * 100.0).round() as i32)));
            if NSEvent::pressedMouseButtons() == 0 {
                self.ivars().model.borrow().sound(Act::Meow);
            }
        }

        #[unsafe(method(toggleBones:))]
        fn toggleBones(&self, sender: &NSSwitch) {
            let on = sender.state() == unsafe { objc2_app_kit::NSControlStateValueOn };
            self.ivars().model.borrow_mut().set_showBones(on);
        }

        #[unsafe(method(togglePerch:))]
        fn togglePerch(&self, sender: &NSSwitch) {
            let on = sender.state() == unsafe { objc2_app_kit::NSControlStateValueOn };
            self.ivars().model.borrow_mut().set_windowPerching(on);
            if on {
                self.ivars().state.borrow_mut().perchOpen = true;
                let now = unsafe { objc2_quartz_core::CACurrentMediaTime() };
                self.ivars().sandbox.ivars().perchDemoUntil.set(now + 1.8);
                self.toast("把指针移到测试窗口顶栏，宠物会爬上去");
            }
        }

        #[unsafe(method(toggleDeskYarn:))]
        fn toggleDeskYarn(&self, _s: Option<&AnyObject>) {
            if self.ivars().overlay.yarnPresent() {
                self.ivars().overlay.yarnRemove();
            } else {
                let loc = NSEvent::mouseLocation();
                self.ivars().overlay.yarnToss(CGPoint::new(loc.x, loc.y));
            }
            self.refresh();
        }

        #[unsafe(method(workshopAct:))]
        fn workshopAct(&self, sender: &NSButton) {
            let i = sender.tag() as usize;
            if let Some(act) = Act::QUICK_BAR.get(i).copied() {
                self.ivars().state.borrow_mut().workshopAct = act;
                self.ivars().stage.ivars().anim.borrow_mut().play(act, true);
                self.ivars().model.borrow().sound(act);
                self.refresh();
            }
        }

        #[unsafe(method(toggleWorkshopBones:))]
        fn toggleWorkshopBones(&self, _s: Option<&AnyObject>) {
            // Preview bones are written on the mechanism page. This button
            // only shows the current inspection state.
        }

        #[unsafe(method(pickSub:))]
        fn pickSub(&self, sender: &NSButton) {
            self.ivars().state.borrow_mut().subTab = sender.tag() as i32;
            self.refresh();
        }

        #[unsafe(method(searchChanged:))]
        fn searchChanged(&self, sender: &NSTextField) {
            self.ivars().state.borrow_mut().search = sender.stringValue().to_string();
            self.schedule_search();
        }

        #[unsafe(method(applySearch:))]
        fn applySearch(&self, _t: &NSTimer) {
            let stamp = self.ivars().searchStamp.get();
            let now = unsafe { objc2_quartz_core::CACurrentMediaTime() };
            if now - stamp < 0.13 {
                return;
            }
            let q = self.ivars().state.borrow().search.clone();
            self.ivars().state.borrow_mut().appliedSearch = q;
            self.rebuild_gallery();
        }

        #[unsafe(method(clearSearch:))]
        fn clearSearch(&self, _s: Option<&AnyObject>) {
            self.ivars().state.borrow_mut().search.clear();
            self.ivars().state.borrow_mut().appliedSearch.clear();
            self.ivars().searchField.setStringValue(&NSString::from_str(""));
            self.ivars().searchClear.setHidden(true);
            self.rebuild_gallery();
        }

        #[unsafe(method(showAllChars:))]
        fn showAllChars(&self, _s: Option<&AnyObject>) {
            {
                let mut st = self.ivars().state.borrow_mut();
                st.group = None;
                st.filter = GalleryFilter::All;
                st.search.clear();
                st.appliedSearch.clear();
            }
            self.ivars().searchField.setStringValue(&NSString::from_str(""));
            self.rebuild_gallery();
        }

        #[unsafe(method(controlTextDidBeginEditing:))]
        fn controlTextDidBeginEditing(&self, n: &NSNotification) {
            self.paint_search_focus(n, true);
        }

        #[unsafe(method(controlTextDidEndEditing:))]
        fn controlTextDidEndEditing(&self, n: &NSNotification) {
            self.paint_search_focus(n, false);
        }

        #[unsafe(method(controlTextDidChange:))]
        fn controlTextDidChange(&self, n: &NSNotification) {
            let Some(obj) = n.object() else { return };
            let field: Retained<NSTextField> = unsafe { Retained::cast_unchecked(obj) };
            if std::ptr::eq(&*field, &*self.ivars().searchField) {
                self.ivars().state.borrow_mut().search = field.stringValue().to_string();
                self.ivars().searchClear.setHidden(field.stringValue().to_string().is_empty());
                self.schedule_search();
                return;
            }
            if std::ptr::eq(&*field, &*self.ivars().ux.animalFilter) {
                self.ivars().state.borrow_mut().animalQuery = field.stringValue().to_string();
                self.rebuild_animal_menu();
                return;
            }
            if std::ptr::eq(&*field, &*self.ivars().nameField) {
                let v = field.stringValue().to_string();
                if v.chars().count() > 24 {
                    self.ivars().ux.nameError.setHidden(false);
                    self.ivars().ux.nameError.setStringValue(&NSString::from_str("名称最多 24 个字"));
                    return;
                }
                self.ivars().ux.nameError.setHidden(true);
                let Ok(mut model) = self.ivars().model.try_borrow_mut() else { return };
                model.edit(|s| s.name = v);
                let short = model.current.short_name();
                drop(model);
                self.ivars().headerName.setStringValue(&NSString::from_str(&short));
                self.refresh_thumbs();
                return;
            }
            if std::ptr::eq(&*field, &*self.ivars().wordField) {
                let v: String = field.stringValue().to_string().chars().take(10).collect();
                if let Ok(mut model) = self.ivars().model.try_borrow_mut() {
                    model.edit(|s| s.word = v);
                }
                return;
            }
            if std::ptr::eq(&*field, &*self.ivars().emojiField) {
                let v = field.stringValue().to_string();
                let last = v.chars().last().map(|c| c.to_string()).unwrap_or_default();
                if let Ok(mut model) = self.ivars().model.try_borrow_mut() {
                    model.edit(|s| { s.emoji = last; s.image_file = None; });
                    drop(model);
                    self.refresh_thumbs();
                }
                return;
            }
            if field.tag() == 90 {
                let v: String = field.stringValue().to_string().chars().take(16).collect();
                if let Ok(mut model) = self.ivars().model.try_borrow_mut() {
                    model.set_petName(v);
                }
            }
            if field.tag() == 94 {
                let v: String = field.stringValue().to_string().chars().take(16).collect();
                if let Ok(mut model) = self.ivars().model.try_borrow_mut() {
                    model.set_extraPetName(v);
                }
            }
        }

        #[unsafe(method(pickGroup:))]
        fn pickGroup(&self, sender: &NSButton) {
            let filter = GalleryFilter::from_tag(sender.tag());
            {
                let mut st = self.ivars().state.borrow_mut();
                st.filter = filter;
                st.group = match filter {
                    GalleryFilter::Group(g) => Some(g),
                    _ => None,
                };
            }
            self.persist_ui();
            self.refresh();
        }

        #[unsafe(method(pickChar:))]
        fn pickChar(&self, sender: &NSButton) {
            let i = sender.tag() as usize;
            let Some(s) = self.ivars().filtered.borrow().get(i).cloned() else { return };
            if !self.confirm_leave() {
                return;
            }
            self.ivars().model.borrow_mut().set_selected(s.id.clone());
            studio_ux::remember_recent(&s.id);
            self.capture_baseline();
            self.refresh();
        }

        #[unsafe(method(randomChar:))]
        fn randomChar(&self, _s: Option<&AnyObject>) {
            if !self.confirm_overwrite("随机惊喜会新建一个随机角色，并切换过去。当前未保存的外观修改会留在原角色上。") {
                return;
            }
            self.ivars().model.borrow_mut().add(Style::random());
            let id = self.ivars().model.borrow().selected.clone();
            studio_ux::remember_recent(&id);
            self.capture_baseline();
            self.toast("已创建随机角色");
            self.refresh();
        }

        #[unsafe(method(dupChar:))]
        fn dupChar(&self, _s: Option<&AnyObject>) {
            self.ivars().model.borrow_mut().duplicate();
            let id = self.ivars().model.borrow().selected.clone();
            studio_ux::remember_recent(&id);
            self.capture_baseline();
            self.toast("已复制当前角色，请给副本起名");
            self.refresh();
            unsafe {
                self.ivars().window.makeFirstResponder(Some(&*self.ivars().nameField));
            }
        }

        #[unsafe(method(deleteChar:))]
        fn deleteChar(&self, _s: Option<&AnyObject>) {
            let cur = self.ivars().model.borrow().current.clone();
            if cur.is_builtin() { return; }
            if !studio_ux::confirm(
                &format!("确定删除「{}」？", cur.short_name()),
                "删除后可用「撤销删除」在短时间内找回。",
                "删除自定义角色",
            ) {
                return;
            }
            self.ivars().state.borrow_mut().undoDelete = Some(cur.clone());
            self.ivars().model.borrow_mut().remove(&cur);
            self.capture_baseline();
            self.toast("已删除，可点撤销删除");
            self.refresh();
        }

        #[unsafe(method(undoDelete:))]
        fn undoDelete(&self, _s: Option<&AnyObject>) {
            if let Some(s) = self.ivars().state.borrow_mut().undoDelete.take() {
                self.ivars().model.borrow_mut().add(s);
                self.capture_baseline();
                self.toast("已恢复刚删除的角色");
                self.refresh();
                return;
            }
            if let Some(prev) = self.ivars().state.borrow_mut().undoEdit.take() {
                self.ivars().model.borrow_mut().restore_style(prev);
                self.capture_baseline();
                self.toast("已撤销刚才的外形修改");
                self.refresh();
                return;
            }
            let Some(backup) = self.ivars().model.borrow_mut().importBackup.take() else { return };
            {
                let mut model = self.ivars().model.borrow_mut();
                model.custom = backup;
                model.scheduleSave();
                let id = model.selected.clone();
                model.set_selected(id);
            }
            self.capture_baseline();
            self.toast("已撤销刚才的导入");
            self.refresh();
        }

        #[unsafe(method(toggleFav:))]
        fn toggleFav(&self, _s: Option<&AnyObject>) {
            let id = self.ivars().model.borrow().selected.clone();
            let on = studio_ux::toggle_favorite(&id);
            self.toast(if on { "已加入收藏" } else { "已取消收藏" });
            self.refresh();
        }

        #[unsafe(method(toggleCompare:))]
        fn toggleCompare(&self, _s: Option<&AnyObject>) {
            let mut st = self.ivars().state.borrow_mut();
            st.compare = !st.compare;
            drop(st);
            self.refresh();
        }

        #[unsafe(method(resetHeading:))]
        fn resetHeading(&self, _s: Option<&AnyObject>) {
            self.ivars().stage.ivars().anim.borrow_mut().heading = -2.3;
            self.refresh();
        }

        #[unsafe(method(moreActs:))]
        fn moreActs(&self, _s: Option<&AnyObject>) {
            let mut st = self.ivars().state.borrow_mut();
            st.moreActs = !st.moreActs;
            drop(st);
            self.refresh();
        }

        #[unsafe(method(togglePerchDemo:))]
        fn togglePerchDemo(&self, _s: Option<&AnyObject>) {
            let mut st = self.ivars().state.borrow_mut();
            st.perchOpen = !st.perchOpen;
            drop(st);
            self.persist_ui();
            self.refresh();
        }

        #[unsafe(method(sheetDensity:))]
        fn sheetDensity(&self, sender: &NSPopUpButton) {
            let cols = match sender.indexOfSelectedItem() {
                0 => 4,
                2 => 8,
                _ => 6,
            };
            self.ivars().state.borrow_mut().sheetCols = cols;
            self.persist_ui();
            self.rebuild_sheet();
        }

        #[unsafe(method(toggleKeyframes:))]
        fn toggleKeyframes(&self, _s: Option<&AnyObject>) {
            let mut st = self.ivars().state.borrow_mut();
            st.sheetKeys = !st.sheetKeys;
            drop(st);
            self.persist_ui();
            self.rebuild_sheet();
        }

        #[unsafe(method(openExportFolder:))]
        fn openExportFolder(&self, _s: Option<&AnyObject>) {
            let path = self.ivars().ux.exportPath.borrow().clone();
            if !path.is_empty() {
                studio_ux::reveal_path(&path);
            }
        }

        #[unsafe(method(openLoginSettings:))]
        fn openLoginSettings(&self, _s: Option<&AnyObject>) {
            studio_ux::open_login_settings();
        }

        #[unsafe(method(dismissIntro:))]
        fn dismissIntro(&self, _s: Option<&AnyObject>) {
            studio_ux::mark_intro_seen();
            self.ivars().ux.intro.setHidden(true);
        }

        #[unsafe(method(mechSearchChanged:))]
        fn mechSearchChanged(&self, sender: &NSTextField) {
            self.ivars().state.borrow_mut().mechQuery = sender.stringValue().to_string();
            self.layout();
        }

        #[unsafe(method(resetMechHeading:))]
        fn resetMechHeading(&self, _s: Option<&AnyObject>) {
            self.ivars().state.borrow_mut().mechHeading = -2.3;
            self.refresh();
        }

        #[unsafe(method(workshopFeatured:))]
        fn workshopFeatured(&self, sender: &NSButton) {
            if let Some(act) = Act::FEATURED.get(sender.tag() as usize).copied() {
                self.ivars().state.borrow_mut().workshopAct = act;
                self.ivars().stage.ivars().anim.borrow_mut().play(act, true);
                self.ivars().model.borrow().sound(act);
                self.refresh();
            }
        }

        #[unsafe(method(workshopReaction:))]
        fn workshopReaction(&self, sender: &NSButton) {
            let idx = sender.tag() as usize;
            let animal = self.ivars().model.borrow().current.animal;
            let Some(def) = registry::lookup(animal) else { return };
            let Some(r) = def.motion.reactions.get(idx).copied() else { return };
            // Run the reaction through the kernel motion stack so the preview
            // always reflects the declared reaction entry.
            let mut stack = crate::kernel::motion_stack::MotionStack::new(def);
            let fired = stack.react(r.trigger, 1.0).unwrap_or(r.name);
            let act = match r.trigger {
                "click" => Act::LeftPaw,
                "scroll" => Act::ScrollStretch,
                "toy" => Act::BothPaws,
                "ledge" => Act::Stretch,
                _ => Act::Idle,
            };
            self.ivars().state.borrow_mut().workshopAct = act;
            self.ivars().stage.ivars().anim.borrow_mut().play(act, true);
            self.ivars().model.borrow().sound(act);
            self.toast(&format!("已预览反应 {} · 触发 {}", fired, r.trigger));
            self.refresh();
        }

        #[unsafe(method(nameChanged:))]
        fn nameChanged(&self, sender: &NSTextField) {
            let v = sender.stringValue().to_string();
            let Ok(mut model) = self.ivars().model.try_borrow_mut() else { return };
            model.edit(|s| s.name = v);
            drop(model);
            self.refresh();
        }

        #[unsafe(method(wordChanged:))]
        fn wordChanged(&self, sender: &NSTextField) {
            let v: String = sender.stringValue().to_string().chars().take(10).collect();
            if let Ok(mut model) = self.ivars().model.try_borrow_mut() {
                model.edit(|s| s.word = v);
            }
        }

        #[unsafe(method(emojiChanged:))]
        fn emojiChanged(&self, sender: &NSTextField) {
            let v = sender.stringValue().to_string();
            let last = v.chars().last().map(|c| c.to_string()).unwrap_or_default();
            if let Ok(mut model) = self.ivars().model.try_borrow_mut() {
                model.edit(|s| { s.emoji = last; s.image_file = None; });
            }
        }

        #[unsafe(method(pickAnimal:))]
        fn pickAnimal(&self, sender: &NSPopUpButton) {
            let i = sender.indexOfSelectedItem() as usize;
            let chosen = self.ivars().state.borrow().animalChoices.get(i).copied();
            if let Some(a) = chosen {
                if !self.confirm_overwrite("切换物种会改掉当前外形。若这是内置角色，会先创建专属副本。") {
                    self.refresh();
                    return;
                }
                self.ivars().state.borrow_mut().undoEdit = Some(self.ivars().model.borrow().current.clone());
                let lang = self.ivars().model.borrow().language.clone();
                self.ivars().model.borrow_mut().edit(|s| {
                    let old = s.animal;
                    if s.word == old.word() || s.word == old.call_in(&lang) {
                        s.word = a.call_in(&lang);
                    }
                    s.animal = a;
                    if old != a {
                        s.genome.clear();
                    }
                    if a == Animal::Fox { s.fluff = 2.4; } else if old == Animal::Fox { s.fluff = 1.0; }
                    s.tail_kind = TailKind::Auto;
                    s.crest = Crest::Auto;
                    s.pattern = a.profile_pattern();
                    s.nose = a.profile_pattern_needs_nose();
                });
                self.toast("已切换物种");
                self.refresh();
            }
        }

        #[unsafe(method(pickPattern:))]
        fn pickPattern(&self, sender: &NSPopUpButton) {
            let i = sender.indexOfSelectedItem() as usize;
            if let Some(p) = Pattern::ALL.get(i).copied() {
                self.ivars().model.borrow_mut().edit(|s| s.pattern = p);
                self.refresh();
            }
        }

        #[unsafe(method(pickTail:))]
        fn pickTail(&self, sender: &NSPopUpButton) {
            let i = sender.indexOfSelectedItem() as usize;
            if let Some(p) = TailKind::ALL.get(i).copied() {
                self.ivars().model.borrow_mut().edit(|s| s.tail_kind = p);
                self.refresh();
            }
        }

        #[unsafe(method(pickCrest:))]
        fn pickCrest(&self, sender: &NSPopUpButton) {
            let i = sender.indexOfSelectedItem() as usize;
            if let Some(p) = Crest::ALL.get(i).copied() {
                self.ivars().model.borrow_mut().edit(|s| s.crest = p);
                self.refresh();
            }
        }

        #[unsafe(method(pickAcc:))]
        fn pickAcc(&self, sender: &NSPopUpButton) {
            let i = sender.indexOfSelectedItem() as usize;
            if let Some(p) = Accessory::ALL.get(i).copied() {
                self.ivars().model.borrow_mut().edit(|s| s.accessory = p);
                self.refresh();
            }
        }

        #[unsafe(method(pickPower:))]
        fn pickPower(&self, sender: &NSPopUpButton) {
            let i = sender.indexOfSelectedItem() as usize;
            if let Some(p) = Power::ALL.get(i).copied() {
                self.ivars().model.borrow_mut().edit(|s| s.hero = p);
                self.refresh();
            }
        }

        #[unsafe(method(styleSlider:))]
        fn styleSlider(&self, sender: &NSSlider) {
            let mut v = sender.doubleValue() as f32;
            if sender.tag() >= 100 {
                let idx = (sender.tag() - 100) as usize;
                let animal = self.ivars().model.borrow().current.animal;
                if let Some(p) = registry::lookup(animal)
                    .and_then(|d| d.morphology.genome.get(idx))
                    .copied()
                {
                    v = v.clamp(p.min, p.max);
                    self.ivars().model.borrow_mut().edit(|s| s.set_genome_value(p.name, v));
                    sender.setDoubleValue(v as f64);
                }
            }
            match sender.tag() {
                1 => self.ivars().model.borrow_mut().edit(|s| s.eye_size = v),
                2 => self.ivars().model.borrow_mut().edit(|s| s.pupil_size = v),
                3 => self.ivars().model.borrow_mut().edit(|s| s.chub = v),
                4 => self.ivars().model.borrow_mut().edit(|s| s.head = v),
                5 => self.ivars().model.borrow_mut().edit(|s| s.ears = v),
                6 => self.ivars().model.borrow_mut().edit(|s| s.tail = v),
                7 => self.ivars().model.borrow_mut().edit(|s| s.fluff = v),
                8 => self.ivars().model.borrow_mut().edit(|s| s.outline_width = v),
                _ => {}
            }
            if let Some(host) = unsafe { sender.superview() } {
                for sub in host.subviews().to_vec() {
                    if view_role(&sub) == "tg-val" {
                        if let Some(field) = sub.downcast_ref::<NSTextField>() {
                            if field.tag() == sender.tag() {
                                field.setStringValue(&NSString::from_str(&format!("{:.2}", sender.doubleValue())));
                            }
                        }
                    }
                }
            }
            self.refresh_thumbs();
        }

        #[unsafe(method(styleColor:))]
        fn styleColor(&self, sender: &NSColorWell) {
            let hex = ns_hex(&sender.color());
            match sender.tag() {
                1 => self.ivars().model.borrow_mut().edit(|s| s.fur = hex),
                2 => self.ivars().model.borrow_mut().edit(|s| s.fur2 = hex),
                3 => self.ivars().model.borrow_mut().edit(|s| s.inner = hex),
                4 => self.ivars().model.borrow_mut().edit(|s| s.eye = hex),
                5 => self.ivars().model.borrow_mut().edit(|s| s.pupil = hex),
                6 => self.ivars().model.borrow_mut().edit(|s| s.accessory_color = hex),
                7 => self.ivars().model.borrow_mut().edit(|s| s.outline = hex),
                8 => self.ivars().model.borrow_mut().edit(|s| s.accent = hex),
                _ => {}
            }
            self.refresh_thumbs();
        }

        #[unsafe(method(toggleNose:))]
        fn toggleNose(&self, sender: &NSSwitch) {
            let on = sender.state() == unsafe { objc2_app_kit::NSControlStateValueOn };
            self.ivars().model.borrow_mut().edit(|s| s.nose = on);
            self.refresh();
        }

        #[unsafe(method(openEmoji:))]
        fn openEmoji(&self, _s: Option<&AnyObject>) {
            NSApplication::sharedApplication(mtm()).orderFrontCharacterPalette(None);
        }

        #[unsafe(method(importPicture:))]
        fn importPicture(&self, _s: Option<&AnyObject>) {
            match self.ivars().model.borrow_mut().choosePicture() {
                Ok(true) => {
                    self.ivars().ux.imageError.setHidden(true);
                    self.toast("已导入图片，预览已换成该形象");
                }
                Ok(false) => {}
                Err(err) => {
                    self.ivars().ux.imageError.setStringValue(&NSString::from_str(&err));
                    self.ivars().ux.imageError.setHidden(false);
                }
            }
            self.refresh();
        }

        #[unsafe(method(importOneko:))]
        fn importOneko(&self, _s: Option<&AnyObject>) {
            match self.ivars().model.borrow_mut().chooseOnekoSheet() {
                Ok(true) => {
                    self.ivars().ux.imageError.setHidden(true);
                    self.toast("已导入精灵表，预览用的是其中一格");
                }
                Ok(false) => {}
                Err(err) => {
                    self.ivars().ux.imageError.setStringValue(&NSString::from_str(&err));
                    self.ivars().ux.imageError.setHidden(false);
                }
            }
            self.refresh();
        }

        #[unsafe(method(cursorSlider:))]
        fn cursorSlider(&self, sender: &NSSlider) {
            match sender.tag() {
                1 => self.ivars().model.borrow_mut().set_size(sender.doubleValue()),
                2 => self.ivars().model.borrow_mut().set_opacity(sender.doubleValue()),
                3 => {
                    let mut m = self.ivars().model.borrow_mut();
                    m.pointerEditing = true;
                    m.set_pointerSize(sender.doubleValue() as f32);
                    let shown = m.pointerSize;
                    drop(m);
                    self.ivars().pointerSizeLabel.setStringValue(&NSString::from_str(&format!("{:.2}×", shown)));
                    if NSEvent::pressedMouseButtons() == 0 {
                        let mut m = self.ivars().model.borrow_mut();
                        m.pointerEditing = false;
                        m.commitPointerSize();
                    }
                }
                4 => {
                    let v = (sender.doubleValue() * 2.0).round() / 2.0;
                    sender.setDoubleValue(v);
                    self.ivars().model.borrow_mut().set_pointerSpeed(v);
                    self.ivars().pointerSpeedLabel.setStringValue(&NSString::from_str(&format!("{:.1}", v)));
                }
                5 => {
                    self.ivars().model.borrow_mut().set_soundVolume(sender.doubleValue());
                    if NSEvent::pressedMouseButtons() == 0 {
                        self.ivars().model.borrow().sound(Act::Meow);
                    }
                }
                6 => self.ivars().model.borrow_mut().set_followGap(sender.doubleValue()),
                7 => self.ivars().model.borrow_mut().set_followSmooth(sender.doubleValue()),
                8 => self.ivars().model.borrow_mut().set_chaseSpeed(sender.doubleValue()),
                9 => self.ivars().model.borrow_mut().set_sleepDelay(sender.doubleValue()),
                1 => {
                    self.ivars().model.borrow_mut().set_size(sender.doubleValue());
                    self.ivars().playSizeLabel.setStringValue(&NSString::from_str(&format!("{}pt", sender.doubleValue().round() as i32)));
                }
                2 => self.ivars().model.borrow_mut().set_opacity(sender.doubleValue()),
                _ => {}
            }
            self.paint_cursor_vals();
        }

        #[unsafe(method(pointerSizeDone:))]
        fn pointerSizeDone(&self, sender: &NSSlider) {
            let mut m = self.ivars().model.borrow_mut();
            m.set_pointerSize(sender.doubleValue() as f32);
            m.pointerEditing = false;
            m.commitPointerSize();
        }

        #[unsafe(method(pointerStep:))]
        fn pointerStep(&self, sender: &NSButton) {
            if let Some(step) = SystemPointerSize::steps().get(sender.tag() as usize) {
                self.ivars().model.borrow_mut().set_pointerSize(step.1);
                self.refresh();
            }
        }

        #[unsafe(method(cursorSwitch:))]
        fn cursorSwitch(&self, sender: &NSSwitch) {
            let on = sender.state() == unsafe { objc2_app_kit::NSControlStateValueOn };
            match sender.tag() {
                2 if on => {
                    if !studio_ux::confirm(
                        "改指针颜色会写入系统辅助功能",
                        "内部颜色和边框颜色与「系统设置 › 辅助功能 › 显示 › 指针」是同一项。关闭开关可恢复系统默认。",
                        "继续修改",
                    ) {
                        unsafe { sender.setState(0) };
                        return;
                    }
                    self.ivars().model.borrow_mut().set_customizePointer(on);
                }
                3 if on => {
                    if !studio_ux::confirm(
                        "改跟踪速度会写入系统鼠标速度",
                        "这与「系统设置 › 鼠标 › 跟踪速度」是同一个值。关闭开关则只读取系统当前值。",
                        "继续修改",
                    ) {
                        unsafe { sender.setState(0) };
                        return;
                    }
                    self.ivars().model.borrow_mut().set_customizePointerSpeed(on);
                }
                4 if on => {
                    if !studio_ux::confirm(
                        "隐藏系统箭头后如何找回指针",
                        "隐藏后可用 ⌃⌥⌘C 暂停桌面宠物，系统箭头会重新出现。也可在本页关闭「隐藏系统默认箭头」。",
                        "隐藏箭头",
                    ) {
                        unsafe { sender.setState(0) };
                        return;
                    }
                    self.ivars().model.borrow_mut().set_hidePointer(on);
                }
                1 => self.ivars().model.borrow_mut().set_followSystemPointer(on),
                2 => self.ivars().model.borrow_mut().set_customizePointer(on),
                3 => self.ivars().model.borrow_mut().set_customizePointerSpeed(on),
                4 => self.ivars().model.borrow_mut().set_hidePointer(on),
                5 => self.ivars().model.borrow_mut().set_showDot(on),
                6 => self.ivars().model.borrow_mut().set_hideTyping(on),
                7 => self.ivars().model.borrow_mut().set_naps(on),
                8 => self.ivars().model.borrow_mut().set_windowPerching(on),
                9 => self.ivars().model.borrow_mut().set_showBones(on),
                10 => {
                    self.ivars().model.borrow_mut().set_sounds(on);
                    if on { self.ivars().model.borrow().sound(Act::Meow); }
                }
                11 => self.ivars().model.borrow_mut().setAtLogin(on),
                12 => self.ivars().model.borrow_mut().set_fidgetEnabled(on),
                13 => self.ivars().model.borrow_mut().set_hideOnHover(on),
                14 => self.ivars().model.borrow_mut().set_hideWhenIdle(on),
                15 => self.ivars().model.borrow_mut().set_hideFullscreen(on),
                16 => self.ivars().model.borrow_mut().set_extraPet(on),
                _ => {}
            }
            self.refresh();
        }

        #[unsafe(method(pointerColor:))]
        fn pointerColor(&self, sender: &NSColorWell) {
            let hex = ns_hex(&sender.color());
            if sender.tag() == 1 {
                self.ivars().model.borrow_mut().set_pointerFill(hex);
            } else {
                self.ivars().model.borrow_mut().set_pointerOutline(hex);
            }
        }

        #[unsafe(method(resetDefaults:))]
        fn resetDefaults(&self, _s: Option<&AnyObject>) {
            if !studio_ux::confirm(
                "恢复默认设置？",
                "将重置：宠物大小与透明度、隐藏箭头、点击圆点、打字避让、打盹、攀爬、骨骼、音效与音量、指针大小/颜色/速度、开机启动。自定义角色会保留。",
                "恢复默认",
            ) {
                return;
            }
            self.ivars().model.borrow_mut().resetToDefaults();
            self.toast("已恢复默认设置");
            self.refresh();
        }

        #[unsafe(method(mechAct:))]
        fn mechAct(&self, sender: &NSButton) {
            if let Some(act) = Act::FEATURED.get(sender.tag() as usize).copied() {
                self.ivars().state.borrow_mut().mechAct = act;
                self.ivars().model.borrow().sound(act);
                self.refresh();
            }
        }

        #[unsafe(method(mechFrame:))]
        fn mechFrame(&self, sender: &NSSlider) {
            let mut st = self.ivars().state.borrow_mut();
            st.mechPlaying = false;
            st.mechFrame = sender.doubleValue().round() as i32;
            let frame = st.mechFrame;
            drop(st);
            self.ivars().mechPlay.setTitle(&NSString::from_str("播放"));
            paint_pill(&self.ivars().mechPlay, false, false);
            self.ivars().mechFrameLabel.setStringValue(&NSString::from_str(&format!("第 {} / 24 帧", frame + 1)));
        }

        #[unsafe(method(mechPrev:))]
        fn mechPrev(&self, _s: Option<&AnyObject>) {
            let mut st = self.ivars().state.borrow_mut();
            st.mechPlaying = false;
            st.mechFrame = (st.mechFrame + 23) % 24;
            drop(st);
            self.refresh();
        }

        #[unsafe(method(mechNext:))]
        fn mechNext(&self, _s: Option<&AnyObject>) {
            let mut st = self.ivars().state.borrow_mut();
            st.mechPlaying = false;
            st.mechFrame = (st.mechFrame + 1) % 24;
            drop(st);
            self.refresh();
        }

        #[unsafe(method(mechPlay:))]
        fn mechPlay(&self, _s: Option<&AnyObject>) {
            let mut st = self.ivars().state.borrow_mut();
            st.mechPlaying = !st.mechPlaying;
            drop(st);
            self.refresh();
        }

        #[unsafe(method(mechSpeed:))]
        fn mechSpeed(&self, sender: &NSButton) {
            let spd = match sender.tag() { 0 => 0.25, 1 => 0.5, _ => 1.0 };
            self.ivars().state.borrow_mut().mechSpeed = spd;
            self.refresh();
        }

        #[unsafe(method(mechBones:))]
        fn mechBones(&self, sender: &NSSwitch) {
            let on = sender.state() == unsafe { objc2_app_kit::NSControlStateValueOn };
            let mut st = self.ivars().state.borrow_mut();
            st.mechBones = on;
            st.workshopBones = on;
            st.sheetBones = on;
            drop(st);
            self.refresh();
        }

        #[unsafe(method(mechHeading:))]
        fn mechHeading(&self, sender: &NSButton) {
            const ANG: [f32; 9] = [2.35, 1.57, 0.78, 3.14, -2.30, 0.0, -2.35, -1.57, -0.78];
            if let Some(a) = ANG.get(sender.tag() as usize) {
                self.ivars().state.borrow_mut().mechHeading = *a;
                self.refresh();
            }
        }

        #[unsafe(method(sheetAct:))]
        fn sheetAct(&self, sender: &NSPopUpButton) {
            if let Some(act) = Act::FEATURED.get(sender.indexOfSelectedItem() as usize).copied() {
                self.ivars().state.borrow_mut().sheetAct = act;
                self.rebuild_sheet();
            }
        }

        #[unsafe(method(sheetHeading:))]
        fn sheetHeading(&self, sender: &NSPopUpButton) {
            const H: [f32; 5] = [-2.3, 0.0, -1.57, 3.14, 1.57];
            if let Some(h) = H.get(sender.indexOfSelectedItem() as usize) {
                self.ivars().state.borrow_mut().sheetHeading = *h;
                self.rebuild_sheet();
            }
        }

        #[unsafe(method(sheetBones:))]
        fn sheetBones(&self, _sender: &NSSwitch) {
            // Frame-sheet bones follow the mechanism-page inspection switch.
        }

        #[unsafe(method(exportSheet:))]
        fn exportSheet(&self, _s: Option<&AnyObject>) {
            let style = self.ivars().model.borrow().current.clone();
            let st = self.ivars().state.borrow();
            let Some(url) = Still::chooseSpriteSheetURL(&style, st.sheetAct) else { return };
            *self.ivars().ux.exportPath.borrow_mut() = url.to_string_lossy().to_string();
            self.ivars().ux.openFolder.setHidden(false);
            let act = st.sheetAct;
            let heading = st.sheetHeading;
            let bones = st.sheetBones;
            drop(st);
            let name = url
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            if style.animal == crate::style::Animal::Picture {
                let ok = Still::writeSpriteSheet(&style, act, heading, bones, &url);
                let notice = if ok {
                    format!("已导出：{}", name)
                } else {
                    "导出失败".to_string()
                };
                self.ivars()
                    .sheetNotice
                    .setStringValue(&NSString::from_str(&notice));
                self.ivars().sheetNoticeLocked.set(true);
                return;
            }
            self.ivars()
                .sheetNotice
                .setStringValue(&NSString::from_str("正在导出…"));
            self.ivars().sheetNoticeLocked.set(true);
            let out = self.ivars().exportOut.clone();
            std::thread::spawn(move || {
                let ok = Still::writeSpriteSheet(&style, act, heading, bones, &url);
                if let Ok(mut slot) = out.lock() {
                    *slot = Some((ok, name));
                }
            });
            unsafe {
                NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                    0.05,
                    self as &Hub as &AnyObject,
                    sel!(exportReady:),
                    None,
                    false,
                );
            }
        }

        #[unsafe(method(exportReady:))]
        fn exportReady(&self, _t: &NSTimer) {
            let done = self.ivars().exportOut.lock().ok().and_then(|mut s| s.take());
            if let Some((ok, name)) = done {
                let notice = if ok {
                    format!("已导出：{}", name)
                } else {
                    "导出失败".to_string()
                };
                self.ivars()
                    .sheetNotice
                    .setStringValue(&NSString::from_str(&notice));
                self.ivars().sheetNoticeLocked.set(true);
                if ok {
                    self.toast("精灵图已保存，可打开文件夹查看");
                }
            } else {
                unsafe {
                    NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                        0.05,
                        self as &Hub as &AnyObject,
                        sel!(exportReady:),
                        None,
                        false,
                    );
                }
            }
        }

        #[unsafe(method(sheetReady:))]
        fn sheetReady(&self, _t: &NSTimer) {
            let done = self.ivars().sheetOut.lock().ok().and_then(|mut s| s.take());
            if let Some((gen, key, frames)) = done {
                if gen != self.ivars().sheetGen.get() {
                    return;
                }
                let imgs: Vec<Retained<NSImage>> = frames
                    .iter()
                    .map(|img| NSImage::initWithCGImage_size(NSImage::alloc(), img, NSSize::new(140.0, 128.0)))
                    .collect();
                let mut cache = self.ivars().sheetCache.borrow_mut();
                cache.push((key, imgs));
                if cache.len() > 4 {
                    cache.remove(0);
                }
                drop(cache);
                self.ivars().sheetBusy.set(false);
                self.rebuild_sheet();
            } else if self.ivars().sheetBusy.get() {
                unsafe {
                    NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                        0.05,
                        self as &Hub as &AnyObject,
                        sel!(sheetReady:),
                        None,
                        false,
                    );
                }
            }
        }

        #[unsafe(method(jumpFrame:))]
        fn jumpFrame(&self, sender: &NSButton) {
            let mut st = self.ivars().state.borrow_mut();
            st.mechAct = st.sheetAct;
            st.mechFrame = sender.tag() as i32;
            st.mechHeading = st.sheetHeading;
            st.mechPlaying = false;
            st.tab = 2;
            st.fromSheetFrame = Some(sender.tag() as i32);
            drop(st);
            self.refresh();
        }

        #[unsafe(method(pickLanguage:))]
        fn pickLanguage(&self, sender: &NSPopUpButton) {
            let lang = match sender.indexOfSelectedItem() {
                1 => "en",
                2 => "fr",
                3 => "ja",
                4 => "es",
                5 => "custom",
                _ => "zh",
            };
            {
                let mut m = self.ivars().model.borrow_mut();
                let animal = m.current.animal;
                let prev = m.language.clone();
                let word = m.current.word.clone();
                if word == animal.call_in(&prev) || word == animal.word() {
                    let next = animal.call_in(lang);
                    m.edit(|s| s.word = next);
                }
                m.set_language(lang.to_string());
            }
            self.refresh();
        }

        #[unsafe(method(pickHotkey:))]
        fn pickHotkey(&self, sender: &NSPopUpButton) {
            let (code, mods) = match sender.indexOfSelectedItem() {
                1 => (0x23, (1 << 12) | (1 << 11) | (1 << 8)),
                2 => (0x08, (1 << 12) | (1 << 9) | (1 << 8)),
                _ => (0x08, (1 << 12) | (1 << 11) | (1 << 8)),
            };
            self.ivars().model.borrow_mut().set_hotKey(code, mods);
            crate::app::reregister_hotkey();
            self.refresh();
        }

        #[unsafe(method(pickHerd:))]
        fn pickHerd(&self, sender: &NSPopUpButton) {
            let cap = (sender.indexOfSelectedItem() + 1).max(1).min(4);
            self.ivars().model.borrow_mut().set_herdCap(cap);
            self.refresh();
        }

        #[unsafe(method(pickAppearance:))]
        fn pickAppearance(&self, sender: &NSPopUpButton) {
            if let Some(a) = Appearance::ALL.get(sender.indexOfSelectedItem() as usize).copied() {
                self.ivars().model.borrow_mut().set_appearance(a);
                self.refresh();
            }
        }

        #[unsafe(method(deferredRefresh:))]
        fn deferredRefresh(&self, _t: &NSTimer) {
            if self.ivars().model.try_borrow().is_ok() {
                self.refresh();
            } else {
                unsafe {
                    NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                        0.0,
                        self as &Hub as &AnyObject,
                        sel!(deferredRefresh:),
                        None,
                        false,
                    );
                }
            }
        }
    }
);

impl Hub {
    fn persist_ui(&self) {
        let st = self.ivars().state.borrow();
        let scroll = self
            .ivars()
            .galleryScroll
            .contentView()
            .bounds()
            .origin
            .y;
        studio_ux::UiMemory::save(
            st.tab,
            st.subTab,
            st.filter,
            &st.appliedSearch,
            scroll,
            st.sheetCols,
            st.sheetKeys,
            st.perchOpen,
        );
    }

    fn capture_baseline(&self) {
        let cur = self.ivars().model.borrow().current.clone();
        self.ivars().state.borrow_mut().baseline = Some(cur);
    }

    fn is_dirty(&self) -> bool {
        let cur = self.ivars().model.borrow().current.clone();
        self.ivars()
            .state
            .borrow()
            .baseline
            .as_ref()
            .map(|b| studio_ux::style_dirty(&cur, b))
            .unwrap_or(false)
    }

    fn confirm_leave(&self) -> bool {
        if !self.is_dirty() {
            return true;
        }
        studio_ux::confirm(
            "离开当前修改？",
            "当前角色还有未确认的外观改动。切换后这些改动会留在原角色上。",
            "继续切换",
        )
    }

    fn rebuild_animal_menu(&self) {
        let q = self.ivars().state.borrow().animalQuery.trim().to_lowercase();
        let mut choices = studio_ux::animals_by_group();
        if !q.is_empty() {
            choices.retain(|a| {
                studio_ux::animal_zh(*a).to_lowercase().contains(&q) || a.label().to_lowercase().contains(&q)
            });
        }
        if choices.is_empty() {
            choices = studio_ux::animals_by_group();
        }
        let pop = &self.ivars().animalPop;
        pop.removeAllItems();
        for a in &choices {
            pop.addItemWithTitle(&NSString::from_str(&studio_ux::animal_zh(*a)));
        }
        let current = self.ivars().model.borrow().current.animal;
        self.ivars().state.borrow_mut().animalChoices = choices;
        if let Some(i) = self.ivars().state.borrow().animalChoices.iter().position(|a| *a == current) {
            pop.selectItemAtIndex(i as isize);
        }
    }

    fn sync_accessibility(&self) {
        let m = self.ivars().model.borrow();
        studio_ux::ax_value(
            &self.ivars().sizeSlider,
            "宠物缩放",
            &format!("{}pt", m.size.round() as i32),
        );
        studio_ux::ax_value(
            &self.ivars().volSlider,
            "音效音量",
            &format!("{}%", (m.soundVolume * 100.0).round() as i32),
        );
        studio_ux::ax_value(
            &self.ivars().pointerSizeSlider,
            "系统指针大小",
            &format!("{:.2}×", if m.followSystemPointer { m.systemPointerSize } else { m.pointerSize }),
        );
        studio_ux::ax_value(
            &self.ivars().pointerSpeedSlider,
            "跟踪速度",
            &format!("{:.1}", m.pointerSpeed),
        );
        studio_ux::ax(&self.ivars().searchField, "搜索角色名称、物种或分组");
        studio_ux::ax(&self.ivars().nameField, "角色名称");
        studio_ux::ax(&self.ivars().ux.animalFilter, "筛选物种");
        studio_ux::ax(&self.ivars().wordField, "叫声气泡文字");
        studio_ux::ax_value(
            &self.ivars().mechFrameSlider,
            "24 帧进度",
            &format!("第 {} 帧", self.ivars().state.borrow().mechFrame + 1),
        );
        for (i, b) in self.ivars().sidebarButtons.iter().enumerate() {
            let (name, sub) = [
                ("游乐场", "Playground"),
                ("捏脸工坊", "Make Your Own"),
                ("骨骼与机制", "Mechanism"),
                ("帧动画表", "Sprite Sheet"),
            ]
            .get(i)
            .copied()
            .unwrap_or(("分页", ""));
            studio_ux::ax(b, &format!("{name} {sub}"));
        }
        for sw in &self.ivars().cursorSwitches {
            if let Some(row) = unsafe { sw.superview() } {
                for sub in row.subviews().to_vec() {
                    if let Some(lab) = sub.downcast_ref::<NSTextField>() {
                        studio_ux::ax(sw, &lab.stringValue().to_string());
                        break;
                    }
                }
            }
        }
        if let Some(doc) = self.ivars().cursorScroll.documentView() {
            for sl in cursor_sliders(&doc) {
                let name = match sl.tag() {
                    2 => "宠物透明度",
                    5 => "音量",
                    6 => "跟随停靠距离",
                    7 => "跟随平滑度",
                    8 => "追逐速度",
                    9 => "入睡等待",
                    _ => "光标滑条",
                };
                studio_ux::ax_value(sl.as_ref() as &NSView, name, &format!("{:.2}", sl.doubleValue()));
            }
        }
        drop(m);
        if let Some(doc) = self.ivars().styleScroll.documentView() {
            for sub in doc.subviews().to_vec() {
                if let Some(sl) = sub.downcast_ref::<NSSlider>() {
                    studio_ux::ax_value(sl, "外观滑条", &format!("{:.2}", sl.doubleValue()));
                }
            }
        }
        for sub in self.ivars().styleDynamic.subviews().to_vec() {
            if let Some(sl) = sub.downcast_ref::<NSSlider>() {
                studio_ux::ax_value(sl, "外观滑条", &format!("{:.2}", sl.doubleValue()));
            }
        }
    }

    fn paint_cursor_vals(&self) {
        let Some(doc) = self.ivars().cursorScroll.documentView() else { return };
        let m = self.ivars().model.borrow();
        for sl in cursor_sliders(&doc) {
            let tag = sl.tag();
            if let Some(view) = find_role(&doc, &format!("val-{tag}")) {
                if let Some(field) = view.downcast_ref::<NSTextField>() {
                    let text = match tag {
                        2 => format!("{}%", (m.opacity * 100.0).round() as i32),
                        5 => format!("{}%", (m.soundVolume * 100.0).round() as i32),
                        6 | 7 | 8 => format!("{:.0}", sl.doubleValue()),
                        9 => format!("{:.0}s", m.sleepDelay),
                        _ => continue,
                    };
                    field.setStringValue(&NSString::from_str(&text));
                }
            }
        }
    }

    fn confirm_overwrite(&self, info: &str) -> bool {
        if !self.is_dirty() {
            return true;
        }
        studio_ux::confirm("覆盖当前外观？", info, "继续")
    }

    fn toast(&self, text: &str) {
        self.ivars().ux.toast.setStringValue(&NSString::from_str(text));
        self.ivars().ux.toast.setHidden(false);
        let now = unsafe { objc2_quartz_core::CACurrentMediaTime() };
        self.ivars().state.borrow_mut().toastUntil = now + 2.4;
    }

    fn chain_tab_order(&self) {
        let tab = self.ivars().state.borrow().tab;
        let sub = self.ivars().state.borrow().subTab;
        let mut owned: Vec<Retained<NSView>> = Vec::new();
        for b in &self.ivars().sidebarButtons {
            push_view(&mut owned, b);
        }
        match tab {
            0 => {
                push_view(&mut owned, &self.ivars().toss);
                push_view(&mut owned, &self.ivars().playEnable);
                push_view(&mut owned, &self.ivars().playMute);
                push_view(&mut owned, &self.ivars().ux.perchToggle);
                for b in &self.ivars().playActButtons {
                    push_view(&mut owned, b);
                }
                push_view(&mut owned, &self.ivars().sizeSlider);
                push_view(&mut owned, &self.ivars().volSlider);
                push_view(&mut owned, &self.ivars().bonesSw);
                push_view(&mut owned, &self.ivars().perchSw);
                push_view(&mut owned, &self.ivars().yarnDesk);
            }
            1 => {
                push_view(&mut owned, &self.ivars().ux.resetHeading);
                push_view(&mut owned, &self.ivars().ux.compareBtn);
                push_view(&mut owned, &self.ivars().ux.moreActs);
                push_view(&mut owned, &self.ivars().workshopBones);
                for b in &self.ivars().workshopActButtons {
                    if !b.isHidden() {
                        push_view(&mut owned, b);
                    }
                }
                for b in &self.ivars().reactionButtons {
                    if !b.isHidden() {
                        push_view(&mut owned, b);
                    }
                }
                push_view(&mut owned, &self.ivars().styleTab);
                push_view(&mut owned, &self.ivars().cursorTab);
                if sub == 0 {
                    push_view(&mut owned, &self.ivars().nameField);
                    push_view(&mut owned, &self.ivars().ux.animalFilter);
                    push_view(&mut owned, &self.ivars().animalPop);
                    push_view(&mut owned, &self.ivars().wordField);
                    collect_focusable(&self.ivars().styleDynamic, &mut owned);
                } else if let Some(doc) = self.ivars().cursorScroll.documentView() {
                    collect_focusable(&doc, &mut owned);
                }
                push_view(&mut owned, &self.ivars().searchField);
                push_view(&mut owned, &self.ivars().ux.favBtn);
                push_view(&mut owned, &self.ivars().randBtn);
                push_view(&mut owned, &self.ivars().dupBtn);
                push_view(&mut owned, &self.ivars().ux.undoBtn);
                push_view(&mut owned, &self.ivars().deleteBtn);
                for b in &self.ivars().groupButtons {
                    if !b.isHidden() {
                        push_view(&mut owned, b);
                    }
                }
                for subview in self.ivars().galleryHost.subviews().to_vec() {
                    if subview.downcast_ref::<NSButton>().is_some() {
                        owned.push(subview);
                    }
                }
            }
            2 => {
                push_view(&mut owned, &self.ivars().ux.mechSearch);
                for b in &self.ivars().mechActButtons {
                    if !b.isHidden() {
                        push_view(&mut owned, b);
                    }
                }
                for b in &self.ivars().mechHeadingButtons {
                    push_view(&mut owned, b);
                }
                push_view(&mut owned, &self.ivars().ux.resetMechHeading);
                push_view(&mut owned, &self.ivars().mechFrameSlider);
                push_view(&mut owned, &self.ivars().mechPrev);
                push_view(&mut owned, &self.ivars().mechPlay);
                push_view(&mut owned, &self.ivars().mechNext);
                for b in &self.ivars().mechSpeedButtons {
                    push_view(&mut owned, b);
                }
                push_view(&mut owned, &self.ivars().mechBonesSw);
            }
            _ => {
                push_view(&mut owned, &self.ivars().sheetActPop);
                push_view(&mut owned, &self.ivars().sheetHeadingPop);
                push_view(&mut owned, &self.ivars().sheetBonesSw);
                push_view(&mut owned, &self.ivars().ux.sheetCols);
                push_view(&mut owned, &self.ivars().ux.sheetKeys);
                push_view(&mut owned, &self.ivars().exportBtn);
                push_view(&mut owned, &self.ivars().ux.openFolder);
                for subview in self.ivars().sheetHost.subviews().to_vec() {
                    if subview.downcast_ref::<NSButton>().is_some() {
                        owned.push(subview);
                    }
                }
            }
        }
        for pair in owned.windows(2) {
            unsafe { pair[0].setNextKeyView(Some(&pair[1])) };
        }
        if let (Some(first), Some(last)) = (owned.first(), owned.last()) {
            unsafe { last.setNextKeyView(Some(first)) };
        }
    }

    fn reset_style_slider(&self, slider: &NSSlider) {
        let tag = slider.tag();
        let animal = self.ivars().model.borrow().current.animal;
        let base = builtins()
            .iter()
            .find(|s| s.animal == animal)
            .cloned()
            .unwrap_or_default();
        let value = match tag {
            1 => base.eye_size,
            2 => base.pupil_size,
            3 => base.chub,
            4 => base.head,
            5 => base.ears,
            6 => base.tail,
            7 => base.fluff,
            8 => base.outline_width,
            _ => return,
        };
        slider.setDoubleValue(value as f64);
        unsafe {
            let _: () = msg_send![self, styleSlider: slider];
        }
        self.toast("已回到该物种默认值");
    }

    fn sample_into_well(&self, well: &NSColorWell) {
        if studio_ux::tool_mode() {
            return;
        }
        let tag = well.tag();
        let pointer = well == &*self.ivars().pointerFillWell || well == &*self.ivars().pointerOutlineWell;
        studio_ux::sample_screen_color(move |hex| {
            OPEN_HUB.with(|h| {
                if let Some(hub) = h.borrow().as_ref() {
                    if pointer {
                        if tag == 1 {
                            hub.ivars().model.borrow_mut().set_pointerFill(hex.clone());
                        } else {
                            hub.ivars().model.borrow_mut().set_pointerOutline(hex.clone());
                        }
                    } else {
                        hub.ivars().model.borrow_mut().edit(|s| match tag {
                            1 => s.fur = hex.clone(),
                            2 => s.fur2 = hex.clone(),
                            3 => s.inner = hex.clone(),
                            4 => s.eye = hex.clone(),
                            5 => s.pupil = hex.clone(),
                            6 => s.accessory_color = hex.clone(),
                            7 => s.outline = hex.clone(),
                            8 => s.accent = hex.clone(),
                            _ => {}
                        });
                    }
                    hub.toast("已吸取颜色");
                    hub.refresh();
                }
            });
        });
    }

    fn refresh(&self) {
        crate::model::Model::flushPendingDefaults();
        restyle_tree(&self.ivars().root);
        self.refresh_group_counts();
        self.layout();
        let tab = self.ivars().state.borrow().tab;
        for (i, p) in self.ivars().pages.iter().enumerate() {
            p.setHidden(i as i32 != tab);
        }
        for (i, b) in self.ivars().sidebarButtons.iter().enumerate() {
            paint_pill(b, i as i32 == tab, false);
        }
        let m = self.ivars().model.borrow();
        self.ivars().headerName.setStringValue(&NSString::from_str(&m.current.short_name()));
        self.ivars().headerName.setToolTip(Some(&NSString::from_str(&m.current.display_name())));
        if let Some(layer) = self.ivars().headerThumb.layer() {
            let img = Thumbs::image(&m.current);
            unsafe { layer.setContents(Some(img.as_ref() as &AnyObject)) };
        }
        self.ivars().playEnable.setTitle(&NSString::from_str(if m.enabled { "暂停桌面宠物" } else { "恢复桌面宠物" }));
        paint_pill(&self.ivars().playEnable, !m.enabled, false);
        self.ivars().playMute.setTitle(&NSString::from_str(if m.sounds { "静音" } else { "取消静音" }));
        paint_pill(&self.ivars().playMute, !m.sounds, false);
        self.ivars().sizeSlider.setDoubleValue(m.size);
        self.ivars().volSlider.setDoubleValue(m.soundVolume);
        self.ivars().volSlider.setEnabled(m.sounds);
        self.ivars().cursorVolSlider.setDoubleValue(m.soundVolume);
        self.ivars().cursorVolSlider.setEnabled(m.sounds);
        if let Some(doc) = self.ivars().cursorScroll.documentView() {
            for sl in cursor_sliders(&doc) {
                match sl.tag() {
                    2 => sl.setDoubleValue(m.opacity),
                    5 => sl.setDoubleValue(m.soundVolume),
                    6 => sl.setDoubleValue(m.followGap),
                    7 => sl.setDoubleValue(m.followSmooth),
                    8 => sl.setDoubleValue(m.chaseSpeed),
                    9 => sl.setDoubleValue(m.sleepDelay),
                    _ => {}
                }
            }
            self.paint_cursor_vals();
            if let Some(field) = find_tagged_field(&doc, 90) {
                field.setStringValue(&NSString::from_str(&m.petName));
            }
            if let Some(field) = find_tagged_field(&doc, 94) {
                field.setStringValue(&NSString::from_str(&m.extraPetName));
            }
            if let Some(pop) = find_tagged_popup(&doc, 91) {
                let i = match m.language.as_str() {
                    "en" => 1,
                    "fr" => 2,
                    "ja" => 3,
                    "es" => 4,
                    "custom" => 5,
                    _ => 0,
                };
                pop.selectItemAtIndex(i);
            }
            if let Some(pop) = find_tagged_popup(&doc, 92) {
                let i = if m.hotKeyCode == 0x23 {
                    1
                } else if m.hotKeyMods & (1 << 9) != 0 {
                    2
                } else {
                    0
                };
                pop.selectItemAtIndex(i);
            }
            if let Some(pop) = find_tagged_popup(&doc, 93) {
                pop.selectItemAtIndex((m.herdCap - 1).max(0));
            }
            if let Some(note) = find_note_prefix(&doc, "快捷键") {
                let label = hotkey_caption(m.hotKeyCode, m.hotKeyMods);
                let text = if studio_ux::hotkey_taken() {
                    format!("快捷键 {} 已被其他应用占用，请改选另一组，或用菜单栏暂停。", label)
                } else {
                    format!("快捷键：{} 可全局快速暂停/恢复桌面宠物。空格暂停，Y 抛玩具，B 开关骨骼。", label)
                };
                note.setStringValue(&NSString::from_str(&text));
            }
        }
        let fps = if m.enabled { 60.0 } else { 15.0 };
        let tab = self.ivars().state.borrow().tab;
        let links = [
            (0, self.ivars().sandbox.ivars().link.borrow().clone()),
            (1, self.ivars().stage.ivars().link.borrow().clone()),
            (2, self.ivars().mech.ivars().link.borrow().clone()),
        ];
        for (page, host) in links {
            if let Some(link) = host {
                link.setPaused(page != tab);
                link.setPreferredFrameRateRange(CAFrameRateRange { minimum: 15.0, maximum: fps, preferred: fps });
            }
        }
        if studio_ux::reduce_transparency() {
            self.ivars().window.setOpaque(true);
        }
        self.ivars().playSizeLabel.setStringValue(&NSString::from_str(&format!("{}pt", m.size.round() as i32)));
        self.ivars().playVolLabel.setStringValue(&NSString::from_str(&format!("{}%", (m.soundVolume * 100.0).round() as i32)));
        let paused = if m.enabled { "运行中" } else { "已暂停" };
        let muted = if m.sounds { "有声" } else { "已静音" };
        self.ivars().playSub.setStringValue(&NSString::from_str(&format!(
            "沙盒试动作 · {} · 菜单栏也可暂停和调大小",
            m.current.short_name()
        )));
        let pet = self.ivars().overlay.pet_pos();
        let screen = studio_ux::screen_label(pet);
        let act = self.ivars().overlay.pet_act().shortLabel();
        self.ivars().ux.playStatus.setStringValue(&NSString::from_str(&format!(
            "{} · {} · 桌面 {} · {}",
            paused, muted, act, screen
        )));
        self.ivars().ux.status.setStringValue(&NSString::from_str(&format!(
            "{} · {} · {}",
            m.current.short_name(),
            paused,
            muted
        )));
        let now = unsafe { objc2_quartz_core::CACurrentMediaTime() };
        if now > self.ivars().state.borrow().toastUntil {
            self.ivars().ux.toast.setHidden(true);
        }
        self.ivars().ux.hideBanner.setHidden(
            !m.hidePointer
                && !m.hidePointerFailed
                && !m.stylesUnreadable
                && !self.ivars().overlay.windowListFailed()
                && !self.ivars().overlay.scrollMonitorFailed(),
        );
        let st = self.ivars().state.borrow();
        self.ivars().ux.undoBtn.setHidden(
            st.undoDelete.is_none() && st.undoEdit.is_none() && m.importBackup.is_none(),
        );
        drop(st);
        paint_pill(&self.ivars().ux.favBtn, studio_ux::is_favorite(&m.selected), false);
        let comparing = self.ivars().state.borrow().compare;
        self.ivars().ux.compareBtn.setTitle(&NSString::from_str(if comparing { "看现在" } else { "对照" }));
        paint_pill(&self.ivars().ux.compareBtn, comparing, false);
        self.ivars().ux.sandboxHint.setHidden(!studio_ux::needs_sandbox_hint() || self.ivars().state.borrow().tab != 0);
        if m.stylesUnreadable {
            self.ivars().ux.hideBanner.setStringValue(&NSString::from_str(
                "自定义角色文件读不出来，已保留原文件，本次不会覆盖写入。",
            ));
        } else if m.hidePointerFailed {
            self.ivars().ux.hideBanner.setStringValue(&NSString::from_str(
                "没能隐藏系统箭头。可到系统设置检查，或关闭「隐藏系统默认箭头」。",
            ));
        } else if self.ivars().overlay.windowListFailed() {
            self.ivars().ux.hideBanner.setStringValue(&NSString::from_str(
                "读不到窗口列表，顶栏攀爬暂时不可用。",
            ));
        } else if self.ivars().overlay.scrollMonitorFailed() {
            self.ivars().ux.hideBanner.setStringValue(&NSString::from_str(
                "读不到全局滚动，滚轮动作暂时不可用。",
            ));
        } else if m.hidePointer {
            self.ivars().ux.hideBanner.setStringValue(&NSString::from_str(
                "箭头已隐藏。⌃⌥⌘C 暂停后可找回。",
            ));
        }
        unsafe {
            self.ivars().bonesSw.setState(if m.showBones { objc2_app_kit::NSControlStateValueOn } else { 0 });
            self.ivars().perchSw.setState(if m.windowPerching { objc2_app_kit::NSControlStateValueOn } else { 0 });
        }
        let yarn = self.ivars().overlay.yarnPresent();
        self.ivars().yarnDesk.setTitle(&NSString::from_str(if yarn { "收起桌面毛线球" } else { "抛桌面毛线球" }));
        self.ivars().yarnDesk.setToolTip(Some(&NSString::from_str("这颗毛线球在桌面上，沙盒里的毛线球用上方「抛沙盒毛线球」。")));
        paint_pill(&self.ivars().yarnDesk, yarn, false);
        self.ivars().yarnDesk.setEnabled(m.enabled);
        let animal_i = self.ivars().state.borrow().animalChoices.iter().position(|a| *a == m.current.animal).unwrap_or(0);
        self.ivars().animalPop.selectItemAtIndex(animal_i as isize);
        self.ivars().builtinNote.setHidden(!m.current.is_builtin());
        self.ivars().pictureRow.setHidden(m.current.animal != Animal::Picture);
        self.ivars().deleteBtn.setHidden(m.current.is_builtin());
        self.ivars().workshopBones.setEnabled(false);
        self.ivars().workshopBones.setToolTip(Some(&NSString::from_str("预览骨骼请在骨骼与机制页开关")));
        self.ivars().sheetBonesSw.setEnabled(false);
        self.ivars().sheetBonesSw.setToolTip(Some(&NSString::from_str("预览骨骼请在骨骼与机制页开关")));
        self.ivars().sheetBonesRow.setAlphaValue(1.0);
        let pointer_shown = if m.followSystemPointer { m.systemPointerSize } else { m.pointerSize };
        self.ivars().pointerSizeLabel.setStringValue(&NSString::from_str(&format!("{:.2}×", pointer_shown)));
        self.ivars().pointerSizeSlider.setDoubleValue(m.pointerSize as f64);
        self.ivars().pointerSizeSlider.setEnabled(!m.followSystemPointer);
        self.ivars().pointerSpeedSlider.setDoubleValue(m.pointerSpeed);
        self.ivars().pointerSpeedSlider.setEnabled(m.customizePointerSpeed);
        self.ivars().pointerSpeedLabel.setStringValue(&NSString::from_str(&format!("{:.1}", m.pointerSpeed)));
        for (i, b) in self.ivars().pointerStepButtons.iter().enumerate() {
            b.setEnabled(!m.followSystemPointer);
            let on = SystemPointerSize::steps()
                .get(i)
                .map(|step| (step.1 - pointer_shown).abs() < 0.03)
                .unwrap_or(false);
            paint_pill(b, on && !m.followSystemPointer, false);
        }
        let sub = self.ivars().state.borrow().subTab;
        paint_pill(&self.ivars().styleTab, sub == 0, false);
        paint_pill(&self.ivars().cursorTab, sub == 1, false);
        paint_pill(&self.ivars().ux.resetHeading, false, false);
        paint_pill(&self.ivars().ux.resetMechHeading, false, false);
        self.ivars().pointerFillWell.setEnabled(m.customizePointer);
        self.ivars().pointerOutlineWell.setEnabled(m.customizePointer);
        self.ivars().pointerFillWell.setColor(&hex_ns(&m.pointerFill));
        self.ivars().pointerOutlineWell.setColor(&hex_ns(&m.pointerOutline));
        let switches = [
            m.followSystemPointer,
            m.customizePointer,
            m.customizePointerSpeed,
            m.hidePointer,
            m.showDot,
            m.hideTyping,
            m.naps,
            m.windowPerching,
            m.showBones,
            m.sounds,
            m.atLogin(),
            m.fidgetEnabled,
            m.hideOnHover,
            m.hideWhenIdle,
            m.hideFullscreen,
            m.extraPet,
        ];
        for (i, sw) in self.ivars().cursorSwitches.iter().enumerate() {
            if let Some(on) = switches.get(i) {
                unsafe {
                    sw.setState(if *on { objc2_app_kit::NSControlStateValueOn } else { 0 });
                }
            }
        }
        if let Some(sw) = self.ivars().cursorSwitches.get(4) {
            sw.setEnabled(true);
        }
        self.ivars().ux.hiddenReason.setHidden(true);
        if let Some(sw) = self.ivars().cursorSwitches.get(8) {
            sw.setEnabled(false);
        }
        self.ivars().sizeSlider.setEnabled(true);
        // Cursor-page pet size stays in sync but is not a second authority.
        if let Some(doc) = self.ivars().cursorScroll.documentView() {
            for sl in cursor_sliders(&doc) {
                if sl.tag() == 1 {
                    sl.setEnabled(false);
                    sl.setDoubleValue(m.size);
                    sl.setToolTip(Some(&NSString::from_str("宠物尺寸请在游乐场调节")));
                }
            }
            self.ivars().ux.petSizeReadout.setStringValue(&NSString::from_str(&format!(
                "宠物尺寸 {}pt · 请在游乐场或菜单栏调节",
                m.size.round() as i32
            )));
        }
        if let Some(err) = &m.loginError {
            self.ivars().loginError.setStringValue(&NSString::from_str(err));
            self.ivars().loginError.setHidden(false);
        } else {
            self.ivars().loginError.setHidden(true);
        }
        let app_i = Appearance::ALL.iter().position(|a| *a == m.appearance).unwrap_or(0);
        self.ivars().appearance.selectItemAtIndex(app_i as isize);
        {
            let mut st = self.ivars().state.borrow_mut();
            st.workshopBones = st.mechBones;
            st.sheetBones = st.mechBones;
        }
        let st = self.ivars().state.borrow();
        let mech_live = st.mechPlaying && m.enabled;
        self.ivars().mechPlay.setTitle(&NSString::from_str(if mech_live { "暂停" } else { "播放" }));
        paint_pill(&self.ivars().mechPlay, mech_live, false);
        self.ivars().mechFrameLabel.setStringValue(&NSString::from_str(&format!("第 {} / 24 帧", st.mechFrame + 1)));
        self.ivars().mechFrameSlider.setDoubleValue(st.mechFrame as f64);
        unsafe {
            self.ivars().mechBonesSw.setState(if st.mechBones { objc2_app_kit::NSControlStateValueOn } else { 0 });
            self.ivars().sheetBonesSw.setState(if st.sheetBones { objc2_app_kit::NSControlStateValueOn } else { 0 });
        }
        if let Some(i) = Act::FEATURED.iter().position(|a| *a == st.sheetAct) {
            self.ivars().sheetActPop.selectItemAtIndex(i as isize);
        }
        const SHEET_H: [f32; 5] = [-2.3, 0.0, -1.57, 3.14, 1.57];
        if let Some(i) = SHEET_H.iter().position(|h| (*h - st.sheetHeading).abs() < 0.01) {
            self.ivars().sheetHeadingPop.selectItemAtIndex(i as isize);
        }
        let filter = st.filter;
        for b in &self.ivars().groupButtons {
            paint_pill(b, b.tag() == filter.tag(), false);
        }
        let heading = self.ivars().stage.ivars().anim.borrow().heading;
        self.ivars().ux.headingLabel.setStringValue(&NSString::from_str(&format!(
            "朝向 {}°",
            studio_ux::heading_degrees(heading)
        )));
        self.ivars().ux.headingReadout.setStringValue(&NSString::from_str(&format!(
            "{}° · 只影响本页预览",
            studio_ux::heading_degrees(st.mechHeading)
        )));
        self.ivars().ux.speedNote.setStringValue(&NSString::from_str(&format!(
            "{} · {:.2}x · 循环播放",
            if st.mechPlaying && m.enabled { "播放中" } else { "已暂停" },
            st.mechSpeed
        )));
        if let Some(frame) = st.fromSheetFrame {
            self.ivars().mechActLabel.setStringValue(&NSString::from_str(&format!(
                "{} · {} · 来自帧表第 {} 帧",
                m.current.short_name(),
                st.mechAct.shortLabel(),
                frame + 1
            )));
        } else {
            self.ivars().mechActLabel.setStringValue(&NSString::from_str(&format!(
                "{} · {}",
                m.current.short_name(),
                st.mechAct.shortLabel()
            )));
        }
        self.ivars().ux.sheetTitle.setStringValue(&NSString::from_str(&format!(
            "{} · {} · {}°",
            m.current.short_name(),
            st.sheetAct.shortLabel(),
            studio_ux::heading_degrees(st.sheetHeading)
        )));
        paint_pill(&self.ivars().ux.sheetKeys, st.sheetKeys, false);
        self.ivars().ux.perchToggle.setTitle(&NSString::from_str(if st.perchOpen { "收起攀爬示范" } else { "展开攀爬示范" }));
        self.ivars().ux.moreActs.setTitle(&NSString::from_str(if st.moreActs { "收起其余动作" } else { "更多动作" }));
        self.ivars().ux.mechHint.setHidden(!studio_ux::needs_mech_hint() || st.tab != 2);
        if st.tab == 2 {
            studio_ux::mark_mech_hint_seen();
        }
        if st.tab == 0 {
            studio_ux::mark_sandbox_hint_seen();
        }
        for (i, b) in self.ivars().playActButtons.iter().enumerate() {
            paint_pill(b, Act::QUICK_BAR.get(i).copied() == Some(st.playgroundAct), false);
            if let Some(act) = Act::QUICK_BAR.get(i) {
                studio_ux::ax(b, act.label());
            }
        }
        for (i, b) in self.ivars().mechActButtons.iter().enumerate() {
            paint_pill(b, Act::FEATURED.get(i).copied() == Some(st.mechAct), false);
            if let Some(act) = Act::FEATURED.get(i) {
                studio_ux::ax(b, act.label());
            }
        }
        const ANG: [f32; 9] = [2.35, 1.57, 0.78, 3.14, -2.30, 0.0, -2.35, -1.57, -0.78];
        for (i, b) in self.ivars().mechHeadingButtons.iter().enumerate() {
            let on = ANG.get(i).map(|a| wrapAngle(st.mechHeading - *a).abs() < 0.25).unwrap_or(false);
            paint_pill(b, on, false);
        }
        for (i, b) in self.ivars().mechSpeedButtons.iter().enumerate() {
            let spd = match i { 0 => 0.25, 1 => 0.5, _ => 1.0 };
            paint_pill(b, (st.mechSpeed - spd).abs() < 0.01, false);
        }
        let compact_bones = self.ivars().root.bounds().size.width - 176.0 < 820.0;
        self.ivars().workshopBones.setTitle(&NSString::from_str(if compact_bones {
            "骨骼在机制页"
        } else {
            "骨骼请到机制页"
        }));
        paint_pill(&self.ivars().workshopBones, false, false);
        self.ivars().workshopBones.setEnabled(false);
        for (i, b) in self.ivars().workshopActButtons.iter().enumerate() {
            let act = if i < 12 {
                Act::QUICK_BAR.get(i).copied()
            } else {
                Act::FEATURED.get(b.tag() as usize).copied()
            };
            paint_pill(b, act == Some(st.workshopAct), false);
        }
        let reactions: &'static [crate::kernel::motion::ReactionDef] = registry::lookup(m.current.animal)
            .map(|d| d.motion.reactions)
            .unwrap_or(&[]);
        for (i, b) in self.ivars().reactionButtons.iter().enumerate() {
            if let Some(r) = reactions.get(i) {
                b.setTitle(&NSString::from_str(&format!("{}反应", studio_ux::trigger_zh(r.trigger))));
                b.setToolTip(Some(&NSString::from_str(&format!(
                    "{} · {} · {:.2}s · 强度 {:.1}",
                    r.name, r.trigger, r.duration, r.strength
                ))));
                paint_pill(b, false, false);
                b.setHidden(!st.moreActs);
            } else {
                b.setHidden(true);
            }
        }
        drop(st);
        drop(m);
        // Hiding the style page ends editing on a focused field. Do that
        // after the model borrow is released so wordChanged can write.
        let sub = self.ivars().state.borrow().subTab;
        self.ivars().styleScroll.setHidden(sub != 0);
        self.ivars().cursorScroll.setHidden(sub != 1);
        let (name, word, emoji) = {
            let m = self.ivars().model.borrow();
            (m.current.short_name(), m.current.word.clone(), m.current.emoji.clone())
        };
        set_field_text(&self.ivars().nameField, &name);
        set_field_text(&self.ivars().wordField, &word);
        set_field_text(&self.ivars().emojiField, &emoji);
        self.refresh_group_counts();
        self.layout();
        self.rebuild_style_editor();
        self.fit_editors();
        self.pack_style_doc();
        self.sync_editor_scroll();
        self.rebuild_gallery();
        if tab == 3 {
            self.rebuild_sheet();
        }
        self.chain_tab_order();
        self.ivars().window.setBackgroundColor(Some(&TG::nsBgColor()));
        if let Some(a) = TG::nsAppearance() {
            self.ivars().window.setAppearance(Some(&a));
        }
        self.rebuild_animal_menu();
        self.sync_accessibility();
        focus_tree(&self.ivars().root);
        let searching = !self.ivars().searchField.stringValue().to_string().is_empty();
        self.ivars().searchClear.setHidden(!searching);
    }

    fn rebuild_gallery(&self) {
        let host = &self.ivars().galleryHost;
        for v in host.subviews().to_vec() {
            v.removeFromSuperview();
        }
        let m = self.ivars().model.borrow();
        let st = self.ivars().state.borrow();
        let mut items: Vec<Style> = m.custom.iter().rev().cloned().collect();
        items.extend(builtins().iter().cloned());
        let q = st.appliedSearch.trim().to_lowercase();
        let recent = studio_ux::id_list(studio_ux::KEY_RECENT);
        let favs = studio_ux::id_list(studio_ux::KEY_FAV);
        match st.filter {
            GalleryFilter::Recent => {
                items.retain(|s| recent.iter().any(|id| id == &s.id));
                items.sort_by_key(|s| recent.iter().position(|id| id == &s.id).unwrap_or(999));
            }
            GalleryFilter::Favorites => items.retain(|s| favs.iter().any(|id| id == &s.id)),
            GalleryFilter::Custom => items.retain(|s| !s.is_builtin()),
            GalleryFilter::Group(g) => items.retain(|s| s.group() == g),
            GalleryFilter::All => {
                items.sort_by_key(|s| if s.is_builtin() { 1 } else { 0 });
            }
        }
        items.retain(|s| {
            if q.is_empty() { return true; }
            s.short_name().to_lowercase().contains(&q)
                || s.name.to_lowercase().contains(&q)
                || s.animal.label().to_lowercase().contains(&q)
                || s.animal.raw_value().contains(&q)
                || studio_ux::group_zh(s.group()).to_lowercase().contains(&q)
                || s.group().label().to_lowercase().contains(&q)
        });
        *self.ivars().filtered.borrow_mut() = items.clone();
        self.ivars().galleryTitle.setStringValue(&NSString::from_str(&format!("{} 个角色", items.len())));
        drop(st);
        let selected = m.selected.clone();
        drop(m);
        let target = self as &Hub as &AnyObject;
        if items.is_empty() {
            let st = self.ivars().state.borrow();
            let group_name = match st.filter {
                GalleryFilter::All => "全部".to_string(),
                GalleryFilter::Recent => "最近使用".to_string(),
                GalleryFilter::Favorites => "收藏".to_string(),
                GalleryFilter::Custom => "自定义".to_string(),
                GalleryFilter::Group(g) => studio_ux::group_zh(g),
            };
            let msg = if st.appliedSearch.trim().is_empty() {
                format!("「{}」里还没有角色", group_name)
            } else {
                format!("「{}」中没有匹配「{}」的角色", group_name, st.appliedSearch.trim())
            };
            let empty = label(&msg, 13.0, TG::text(), false);
            empty.setFrame(rect(8.0, 48.0, 360.0, 20.0));
            host.addSubview(&empty);
            let st = self.ivars().state.borrow();
            if !st.appliedSearch.trim().is_empty() {
                let b = pill("清除搜索", 0, self as &Hub as &AnyObject, sel!(clearSearch:));
                b.setFrame(rect(8.0, 16.0, 90.0, 26.0));
                paint_pill(&b, false, false);
                host.addSubview(&b);
                let all = pill("看全部角色", 0, self as &Hub as &AnyObject, sel!(showAllChars:));
                all.setFrame(rect(106.0, 16.0, 100.0, 26.0));
                paint_pill(&all, false, false);
                host.addSubview(&all);
            } else if st.filter != GalleryFilter::All {
                let b = pill("看全部角色", 0, self as &Hub as &AnyObject, sel!(showAllChars:));
                b.setFrame(rect(8.0, 16.0, 100.0, 26.0));
                paint_pill(&b, false, false);
                host.addSubview(&b);
            }
            let empty_w = host.enclosingScrollView().map(|s| s.contentSize().width).unwrap_or(546.0);
            let clip_h = host.enclosingScrollView().map(|s| s.contentSize().height).unwrap_or(80.0);
            let host_h = 80.0_f64.max(clip_h);
            host.setFrame(rect(0.0, 0.0, empty_w.max(200.0), host_h));
            empty.setFrame(rect(8.0, host_h - 28.0, 360.0, 20.0));
            for sub in host.subviews().to_vec() {
                if sub.downcast_ref::<NSButton>().is_some() {
                    let f = sub.frame();
                    sub.setFrame(rect(f.origin.x, host_h - 60.0, f.size.width, f.size.height));
                }
            }
            if let Some(scroll) = host.enclosingScrollView() {
                scroll_doc_to_top(&scroll);
            }
            return;
        }
        let scroll_w = host.enclosingScrollView().map(|s| s.contentSize().width).unwrap_or(546.0);
        let cols = gallery_columns(scroll_w);
        let cell_w = (scroll_w / cols as f64).max(96.0);
        let clip_h = host
            .enclosingScrollView()
            .map(|s| s.contentSize().height)
            .unwrap_or(96.0);
        let mut thumb = (cell_w - 36.0).clamp(40.0, 52.0);
        if clip_h < (thumb + 22.0) * 2.0 + 4.0 {
            thumb = ((clip_h / 2.0) - 22.0).clamp(32.0, thumb);
        }
        let cell_h = thumb + 22.0;
        let rows = ((items.len() + cols - 1) / cols) as f64;
        // A short document sits on the bottom of an AppKit clip view. Keep the
        // host at least as tall as the visible gallery so the first row stays
        // against the top edge.
        let host_h = (rows * cell_h).max(cell_h).max(clip_h);
        host.setFrame(rect(0.0, 0.0, scroll_w.max(cols as f64 * cell_w), host_h));
        let font = NSFont::systemFontOfSize(11.0);
        for (i, s) in items.iter().enumerate() {
            let col = (i % cols) as f64;
            let row = (i / cols) as f64;
            let title = gallery_cell_title(&s.short_name(), cell_w);
            let b = pill(&title, i as isize, target, sel!(pickChar:));
            b.setFrame(rect(col * cell_w + 3.0, host_h - (row + 1.0) * cell_h + 3.0, cell_w - 6.0, cell_h - 6.0));
            let img = Thumbs::image(s);
            let shown: Retained<NSImage> = unsafe { msg_send![&*img, copy] };
            shown.setSize(NSSize::new(thumb, thumb));
            b.setImage(Some(&shown));
            b.setImagePosition(objc2_app_kit::NSCellImagePosition::ImageAbove);
            b.setFont(Some(&font));
            b.setToolTip(Some(&NSString::from_str(&s.display_name())));
            studio_ux::ax(&b, &format!("{}{}", s.short_name(), if s.id == selected { "，已选中" } else { "" }));
            studio_ux::focusable(&b);
            paint_pill(&b, s.id == selected, false);
            host.addSubview(&b);
        }
        let key = format!("{}|{:?}|{}", self.ivars().state.borrow().appliedSearch, self.ivars().state.borrow().filter, self.ivars().state.borrow().appliedSearch);
        let changed = *self.ivars().galleryScrollKey.borrow() != key;
        *self.ivars().galleryScrollKey.borrow_mut() = key;
        if changed {
            if let Some(scroll) = host.enclosingScrollView() {
                scroll_doc_to_top(&scroll);
            }
        }
        if let Some(y) = self.ivars().state.borrow_mut().pendingScroll.take() {
            let clip = self.ivars().galleryScroll.contentView();
            clip.scrollToPoint(NSPoint::new(0.0, y));
            self.ivars().galleryScroll.reflectScrolledClipView(&clip);
        }
    }

    fn rebuild_sheet(&self) {
        let host = &self.ivars().sheetHost;
        for v in host.subviews().to_vec() {
            v.removeFromSuperview();
        }
        let style = self.ivars().model.borrow().current.clone();
        let st = self.ivars().state.borrow();
        let key = format!("{}|{:?}|{:.3}|{}", style.visual_signature(), st.sheetAct, st.sheetHeading, st.sheetBones);
        drop(st);
        let images = {
            let mut cache = self.ivars().sheetCache.borrow_mut();
            if let Some((_, imgs)) = cache.iter().find(|(k, _)| k == &key) {
                imgs.clone()
            } else {
                drop(cache);
                if style.animal == crate::style::Animal::Picture {
                    let st = self.ivars().state.borrow();
                    let frames = Still::frames(&style, st.sheetAct, st.sheetHeading, 24, 0.75, st.sheetBones);
                    drop(st);
                    let imgs: Vec<Retained<NSImage>> = frames
                        .iter()
                        .map(|img| NSImage::initWithCGImage_size(NSImage::alloc(), img, NSSize::new(140.0, 128.0)))
                        .collect();
                    let mut cache = self.ivars().sheetCache.borrow_mut();
                    cache.push((key, imgs.clone()));
                    if cache.len() > 4 {
                        cache.remove(0);
                    }
                    imgs
                } else {
                    if !self.ivars().sheetBusy.get() {
                        self.ivars().sheetBusy.set(true);
                        let gen = self.ivars().sheetGen.get() + 1;
                        self.ivars().sheetGen.set(gen);
                        let st = self.ivars().state.borrow();
                        let act = st.sheetAct;
                        let heading = st.sheetHeading;
                        let bones = st.sheetBones;
                        drop(st);
                        let out = self.ivars().sheetOut.clone();
                        let style_bg = style.clone();
                        let key_bg = key.clone();
                        std::thread::spawn(move || {
                            let frames = Still::frames(&style_bg, act, heading, 24, 0.75, bones);
                            if let Ok(mut slot) = out.lock() {
                                *slot = Some((gen, key_bg, frames));
                            }
                        });
                        unsafe {
                            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                                0.05,
                                self as &Hub as &AnyObject,
                                sel!(sheetReady:),
                                None,
                                false,
                            );
                        }
                    }
                    self.ivars().sheetNotice.setStringValue(&NSString::from_str("正在生成 24 帧预览…"));
                    return;
                }
            }
        };
        let target = self as &Hub as &AnyObject;
        let scroll_w = host.enclosingScrollView().map(|s| s.contentSize().width).unwrap_or(860.0);
        let cols = self.ivars().state.borrow().sheetCols.max(4);
        let keys_only = self.ivars().state.borrow().sheetKeys;
        let act = self.ivars().state.borrow().sheetAct;
        let gap = 8.0;
        let cell_w = ((scroll_w - gap) / cols as f64).max(108.0);
        let clip_h = host
            .enclosingScrollView()
            .map(|s| s.contentSize().height)
            .unwrap_or(480.0);
        let mut img_h = (cell_w * 0.98).clamp(120.0, 196.0);
        let mut cell_h = img_h + 28.0;
        if clip_h < cell_h * 3.0 {
            cell_h = (clip_h / 3.0).max(96.0);
            img_h = (cell_h - 28.0).max(68.0);
        }
        let shown_idx: Vec<usize> = (0..images.len())
            .filter(|i| !keys_only || studio_ux::is_keyframe(*i))
            .collect();
        let rows = ((shown_idx.len() + cols - 1) / cols).max(1) as f64;
        let host_h = rows * cell_h;
        host.setFrame(rect(0.0, 0.0, scroll_w.max(cols as f64 * cell_w), host_h));
        let font = NSFont::systemFontOfSize(11.0);
        for (slot, i) in shown_idx.iter().copied().enumerate() {
            let img = &images[i];
            let col = (slot % cols) as f64;
            let row = (slot / cols) as f64;
            let phase = studio_ux::frame_phase(act, i);
            let b = pill(&format!("#{} {}", i + 1, phase), i as isize, target, sel!(jumpFrame:));
            b.setFrame(rect(
                col * cell_w + 4.0,
                host_h - (row + 1.0) * cell_h + 4.0,
                cell_w - 8.0,
                cell_h - 8.0,
            ));
            let shown: Retained<NSImage> = unsafe { msg_send![img, copy] };
            shown.setSize(NSSize::new(cell_w - 16.0, img_h - 4.0));
            b.setImage(Some(&shown));
            b.setImagePosition(objc2_app_kit::NSCellImagePosition::ImageAbove);
            b.setFont(Some(&font));
            b.setToolTip(Some(&NSString::from_str(&format!(
                "第 {} 帧 · {}。点击后进入「骨骼与机制」同一帧",
                i + 1,
                phase
            ))));
            studio_ux::ax(&b, &format!("第 {} 帧，{}，点击进入机制页", i + 1, phase));
            let current = self.ivars().state.borrow().mechAct == act
                && self.ivars().state.borrow().mechFrame == i as i32;
            paint_pill(&b, current, false);
            host.addSubview(&b);
        }
        if let Some(scroll) = host.enclosingScrollView() {
            scroll_doc_to_top(&scroll);
        }
        if !self.ivars().sheetNoticeLocked.get() {
            self.ivars().sheetNotice.setStringValue(&NSString::from_str("点任意帧可跳到机制页同一帧。骨骼请到机制页开关。导出为透明 PNG。"));
        }
    }

    fn schedule_search(&self) {
        self.ivars().searchStamp.set(unsafe { objc2_quartz_core::CACurrentMediaTime() });
        unsafe {
            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                0.14,
                self as &Hub as &AnyObject,
                sel!(applySearch:),
                None,
                false,
            );
        }
    }

    fn refresh_thumbs(&self) {
        let m = self.ivars().model.borrow();
        self.ivars().headerName.setStringValue(&NSString::from_str(&m.current.short_name()));
        if let Some(layer) = self.ivars().headerThumb.layer() {
            let img = Thumbs::image(&m.current);
            unsafe { layer.setContents(Some(img.as_ref() as &AnyObject)) };
        }
        drop(m);
        let selected = self.ivars().model.borrow().selected.clone();
        let style = self.ivars().model.borrow().current.clone();
        let items = self.ivars().filtered.borrow();
        if let Some(i) = items.iter().position(|s| s.id == selected) {
            if let Some(btn) = self.ivars().galleryHost.subviews().iter().find(|v| {
                v.downcast_ref::<NSButton>().map(|b| b.tag() as usize == i).unwrap_or(false)
            }) {
                if let Some(b) = btn.downcast_ref::<NSButton>() {
                    b.setImage(Some(&Thumbs::image(&style)));
                    let cell_w = b.frame().size.width + 6.0;
                    b.setTitle(&NSString::from_str(&gallery_cell_title(&style.short_name(), cell_w)));
                }
            } else {
                drop(items);
                self.rebuild_gallery();
            }
        } else {
            drop(items);
            self.rebuild_gallery();
        }
    }

    fn handle_editor_click(&self, event: &NSEvent) {
        let Some(content) = self.ivars().window.contentView() else { return };
        let p = event.locationInWindow();
        let Some(hit) = content.hitTest(p) else { return };
        let mut view: Retained<NSView> = hit;
        loop {
            if event.clickCount() >= 2 {
                if let Some(slider) = view.downcast_ref::<NSSlider>() {
                    if slider.action() == Some(sel!(styleSlider:)) {
                        self.reset_style_slider(slider);
                        return;
                    }
                }
            }
            let option = event.modifierFlags().contains(NSEventModifierFlags::Option);
            if option {
                if let Some(well) = view.downcast_ref::<NSColorWell>() {
                    self.sample_into_well(well);
                    return;
                }
            }
            let Some(parent) = (unsafe { view.superview() }) else { break };
            view = parent;
        }
    }

    fn handle_arrow(&self, code: u16) {
        // 49 space, 16 Y, 11 B, 123 left, 124 right, 125 down, 126 up
        if code == 49 {
            let mut m = self.ivars().model.borrow_mut();
            let on = !m.enabled;
            m.set_enabled(on);
            drop(m);
            self.refresh();
            return;
        }
        if code == 16 {
            if self.ivars().overlay.yarnPresent() {
                self.ivars().overlay.yarnRemove();
            } else if self.ivars().model.borrow().enabled {
                let loc = NSEvent::mouseLocation();
                self.ivars().overlay.yarnToss(CGPoint::new(loc.x, loc.y));
            }
            return;
        }
        if code == 11 {
            let mut m = self.ivars().model.borrow_mut();
            let on = !m.showBones;
            m.set_showBones(on);
            drop(m);
            self.refresh();
            return;
        }
        if code == 36 {
            // Return confirms the highlighted gallery character.
            if self.ivars().state.borrow().tab == 1 {
                self.capture_baseline();
            }
            return;
        }
        if ![123, 124, 125, 126].contains(&code) {
            return;
        }
        let tab = self.ivars().state.borrow().tab;
        if tab != 1 && (code == 123 || code == 124) {
            return;
        }
        if code == 126 || code == 125 {
            if tab != 1 {
                let next = if code == 126 { (tab - 1).max(0) } else { (tab + 1).min(3) };
                self.ivars().state.borrow_mut().tab = next;
                self.refresh();
                return;
            }
        }
        if tab != 1 {
            return;
        }
        let items = self.ivars().filtered.borrow();
        if items.is_empty() {
            return;
        }
        let selected = self.ivars().model.borrow().selected.clone();
        let i = items.iter().position(|s| s.id == selected).unwrap_or(0) as i32;
        let scroll_w = self.ivars().galleryHost.enclosingScrollView().map(|s| s.contentSize().width).unwrap_or(546.0);
        let cols = gallery_columns(scroll_w) as i32;
        let next = match code {
            123 => (i - 1).max(0),
            124 => (i + 1).min(items.len() as i32 - 1),
            126 => (i - cols).max(0),
            _ => (i + cols).min(items.len() as i32 - 1),
        };
        if let Some(s) = items.get(next as usize) {
            let id = s.id.clone();
            drop(items);
            if !self.confirm_leave() {
                return;
            }
            self.ivars().model.borrow_mut().set_selected(id.clone());
            studio_ux::remember_recent(&id);
            self.capture_baseline();
            self.refresh();
        }
    }

    fn refresh_group_counts(&self) {
        let m = self.ivars().model.borrow();
        let mut items: Vec<Style> = m.custom.iter().cloned().collect();
        items.extend(builtins().iter().cloned());
        drop(m);
        let recent_n = studio_ux::id_list(studio_ux::KEY_RECENT)
            .iter()
            .filter(|id| items.iter().any(|s| s.id == **id))
            .count();
        let fav_n = studio_ux::id_list(studio_ux::KEY_FAV)
            .iter()
            .filter(|id| items.iter().any(|s| s.id == **id))
            .count();
        let custom_n = items.iter().filter(|s| !s.is_builtin()).count();
        for b in &self.ivars().groupButtons {
            let (title, hide) = match b.tag() {
                -1 => (format!("全部 {}", items.len()), false),
                -2 => (format!("最近 {}", recent_n), recent_n == 0),
                -3 => (format!("收藏 {}", fav_n), fav_n == 0),
                -4 => (format!("自定义 {}", custom_n), custom_n == 0),
                t if t >= 0 => {
                    if let Some(g) = AnimalGroup::ALL.get(t as usize) {
                        let n = items.iter().filter(|s| s.group() == *g).count();
                        (format!("{} {}", studio_ux::group_zh(*g), n), n == 0)
                    } else {
                        (b.title().to_string(), false)
                    }
                }
                _ => (b.title().to_string(), false),
            };
            paint_chip_title(b, &title);
            b.setHidden(hide);
        }
    }

    fn paint_search_focus(&self, n: &NSNotification, focused: bool) {
        let Some(obj) = n.object() else { return };
        let field: Retained<NSTextField> = unsafe { Retained::cast_unchecked(obj) };
        if !std::ptr::eq(&*field, &*self.ivars().searchField) {
            return;
        }
        if let Some(layer) = self.ivars().searchBox.layer() {
            let border = if focused { TG::accent() } else { TG::separator() };
            layer.setBorderColor(Some(&rgb(border).CGColor()));
            layer.setBorderWidth(if focused { 2.0 } else { 1.0 });
        }
    }

    fn layout(&self) {
        let bounds = self.ivars().root.bounds();
        let w = bounds.size.width.max(1.0);
        let h = bounds.size.height.max(1.0);
        let side = 176.0;
        let page_w = (w - side).max(1.0);
        self.ivars().root.setFrame(rect(0.0, 0.0, w, h));
        self.ivars().sidebar.setFrame(rect(0.0, 0.0, side, h));
        clip_view(&self.ivars().sidebar);
        let name_w = (side - 69.0).max(80.0);
        self.ivars().sideTitle.setFrame(rect(61.0, h - 44.0, name_w, 20.0));
        self.ivars().headerName.setUsesSingleLineMode(true);
        if let Some(cell) = self.ivars().headerName.cell() {
            cell.setWraps(false);
            cell.setLineBreakMode(objc2_app_kit::NSLineBreakMode::ByTruncatingTail);
        }
        self.ivars().headerName.setFrame(rect(61.0, h - 62.0, name_w, 16.0));
        self.ivars().headerThumb.setFrame(rect(15.0, h - 60.0, 36.0, 36.0));
        self.ivars().hairline.setFrame(rect(15.0, h - 80.0, side - 30.0, 1.0));
        for (i, b) in self.ivars().sidebarButtons.iter().enumerate() {
            b.setFrame(rect(8.0, h - 132.0 - i as f64 * 48.0, side - 16.0, 44.0));
        }
        self.ivars().appearanceLabel.setFrame(rect(15.0, 18.0, 40.0, 18.0));
        self.ivars().appearance.setFrame(rect(56.0, 14.0, 108.0, 24.0));
        self.ivars().ux.status.setFrame(rect(15.0, 48.0, side - 30.0, 32.0));
        self.ivars().ux.status.setUsesSingleLineMode(false);
        if let Some(cell) = self.ivars().ux.status.cell() {
            cell.setWraps(true);
        }
        self.ivars().ux.hideBanner.setFrame(rect(15.0, 84.0, side - 30.0, 72.0));
        self.ivars().ux.hideBanner.setMaximumNumberOfLines(4);
        self.ivars().ux.toast.setFrame(rect(side + 16.0, h - 28.0, page_w - 32.0, 18.0));
        for p in &self.ivars().pages {
            p.setFrame(rect(side, 0.0, page_w, h));
            clip_view(p);
            // Pages sit above the first-run card unless that card is ordered
            // to the front. An opaque page also stops any view behind it from
            // showing through the gaps between buttons.
            p.setWantsLayer(true);
            if let Some(layer) = p.layer() {
                layer.setBackgroundColor(Some(&TG::nsBgColor().CGColor()));
            }
        }
        self.layout_intro(side, page_w, h);
        clip_view(&self.ivars().stage);
        clip_view(&self.ivars().mech);
        clip_view(&self.ivars().styleScroll);
        clip_view(&self.ivars().cursorScroll);
        clip_view(&self.ivars().galleryScroll);
        clip_view(&self.ivars().sheetScroll);
        self.layout_play(page_w, h);
        self.layout_workshop(page_w, h);
        self.layout_mech(page_w, h);
        self.layout_sheet(page_w, h);
        self.ivars().stage.ivars().cat.setFrame(fit_canvas(&self.ivars().stage));
        self.ivars().mech.ivars().cat.setFrame(fit_canvas(&self.ivars().mech));
        self.fit_editors();
        self.pack_style_doc();
        self.sync_editor_scroll();
        self.ivars().styleScroll.flashScrollers();
        self.ivars().cursorScroll.flashScrollers();
        self.ivars().galleryScroll.flashScrollers();
        self.ivars().sheetScroll.flashScrollers();
        // Keep the gallery where the user left it when the window is resized.
    }

    fn layout_play(&self, page_w: f64, h: f64) {
        let pad = 16.0;
        let mute_w = 88.0;
        let enable_w = 136.0;
        let toss_w = 140.0;
        let mute_x = page_w - pad - mute_w;
        let enable_x = mute_x - 8.0 - enable_w;
        let toss_x = enable_x - 8.0 - toss_w;
        self.ivars().playMute.setFrame(rect(mute_x, h - 42.0, mute_w, 28.0));
        self.ivars().playEnable.setFrame(rect(enable_x, h - 42.0, enable_w, 28.0));
        self.ivars().toss.setFrame(rect(toss_x, h - 42.0, toss_w, 28.0));
        self.ivars().playTitle.setFrame(rect(pad, h - 40.0, 160.0, 22.0));
        self.ivars().playSub.setUsesSingleLineMode(true);
        if let Some(cell) = self.ivars().playSub.cell() {
            cell.setWraps(false);
            cell.setLineBreakMode(objc2_app_kit::NSLineBreakMode::ByTruncatingTail);
        }
        self.ivars().playSub.setFrame(rect(pad, h - 64.0, (toss_x - pad - 12.0).max(180.0), 18.0));
        self.ivars().ux.playStatus.setFrame(rect(pad, h - 84.0, page_w - pad * 2.0, 16.0));
        self.ivars().ux.sandboxHint.setFrame(rect(pad + 12.0, h - 118.0, 360.0, 18.0));

        let live_w = 292.0;
        let band_h = 188.0;
        let sand_y = pad + band_h + 12.0;
        let sand_h = (h - 124.0 - sand_y).max(200.0);
        self.ivars().sandbox.setFrame(rect(pad, sand_y, page_w - pad * 2.0, sand_h));
        self.ivars().ux.perchToggle.setFrame(rect(page_w - pad - 360.0, sand_y + sand_h - 32.0, 132.0, 24.0));

        let live_x = page_w - pad - live_w;
        let acts_w = (live_x - pad - 16.0).max(280.0);
        let title_y = pad + band_h - 22.0;
        self.ivars().playActsTitle.setFrame(rect(pad, title_y, 80.0, 18.0));
        self.ivars().playLiveTitle.setFrame(rect(live_x, title_y, 160.0, 18.0));

        let cols = 4.0;
        let cell_w = acts_w / cols;
        let font = NSFont::systemFontOfSize(12.0);
        for (i, b) in self.ivars().playActButtons.iter().enumerate() {
            let col = (i % 4) as f64;
            let row = (i / 4) as f64;
            let act = Act::QUICK_BAR[i];
            let title = act.shortLabel();
            b.setTitle(&NSString::from_str(title));
            b.setToolTip(Some(&NSString::from_str(act.label())));
            b.setFont(Some(&font));
            b.setFrame(rect(
                pad + col * cell_w,
                title_y - 40.0 - row * 36.0,
                cell_w - 8.0,
                32.0,
            ));
        }

        let cap_w = 72.0;
        let val_w = 44.0;
        let size_y = title_y - 32.0;
        let vol_y = size_y - 28.0;
        self.ivars().playSizeCaption.setFrame(rect(live_x, size_y, cap_w, 18.0));
        self.ivars().sizeSlider.setFrame(rect(live_x + cap_w, size_y, live_w - cap_w - val_w, 20.0));
        self.ivars().playSizeLabel.setFrame(rect(live_x + live_w - val_w, size_y, val_w, 18.0));
        self.ivars().playVolCaption.setFrame(rect(live_x, vol_y, cap_w, 18.0));
        self.ivars().volSlider.setFrame(rect(live_x + cap_w, vol_y, live_w - cap_w - val_w, 20.0));
        self.ivars().playVolLabel.setFrame(rect(live_x + live_w - val_w, vol_y, val_w, 18.0));
        self.ivars().bonesRow.setFrame(rect(live_x, vol_y - 32.0, live_w, 28.0));
        fit_switch_row(&self.ivars().bonesRow, live_w);
        self.ivars().perchRow.setFrame(rect(live_x, vol_y - 62.0, live_w, 28.0));
        fit_switch_row(&self.ivars().perchRow, live_w);
        self.ivars().yarnDesk.setFrame(rect(pad, title_y - 40.0 - 3.0 * 36.0, 148.0, 28.0));
    }

    fn chip_block_height(&self, _wrap_w: f64) -> f64 {
        30.0
    }

    fn place_group_chips(&self, x0: f64, top: f64, wrap_w: f64) -> f64 {
        let mut x = 0.0;
        let y = 4.0;
        for b in &self.ivars().groupButtons {
            if b.isHidden() {
                continue;
            }
            let mut title = b.attributedTitle().string().to_string();
            if title.is_empty() {
                title = b.title().to_string();
            }
            let w = chip_width(&title);
            b.setFrame(rect(x, y, w, 24.0));
            x += w + 4.0;
        }
        let _overflow = x > wrap_w + 1.0;
        let chip_row_h = 32.0;
        self.ivars().ux.chipHost.setFrame(rect(0.0, 0.0, (x + 12.0).max(wrap_w), chip_row_h));
        self.ivars().ux.groupScroll.setFrame(rect(x0, top - chip_row_h, wrap_w, chip_row_h));
        top - chip_row_h
    }

    fn layout_workshop(&self, page_w: f64, h: f64) {
        let pad = 16.0;
        let gap = 12.0;
        let stacked = page_w < 820.0;
        let editor_w = if stacked {
            page_w - pad * 2.0
        } else {
            (page_w * 0.42).clamp(380.0, 500.0).min((page_w - 320.0 - pad * 3.0).max(320.0))
        };
        let stage_w = if stacked {
            page_w - pad * 2.0
        } else {
            (page_w - editor_w - pad * 2.0 - gap).max(280.0)
        };
        let inner_w = page_w - pad * 2.0;
        let chip_h = 36.0;
        let gallery_h = if stacked && self.ivars().state.borrow().subTab == 1 {
            (h * 0.16).clamp(108.0, 120.0)
        } else if stacked {
            (h * 0.16).clamp(104.0, 116.0)
        } else {
            (h * 0.28).clamp(200.0, 216.0)
        };
        let gallery_top = pad + gallery_h + 8.0 + chip_h + 8.0 + 30.0 + 8.0 + 22.0;
        let top = h - pad;
        let more = self.ivars().state.borrow().moreActs;
        let act_count = if more {
            self.ivars().workshopActButtons.len() as f64
        } else {
            12.0
        };
        let act_cols_n = if stage_w >= 408.0 {
            6.0
        } else if stage_w >= 272.0 {
            4.0
        } else {
            3.0
        };
        let act_rows = f64::ceil(act_count / act_cols_n);
        let hint_w = 88.0;
        let heading_w = 74.0;
        let reset_w = 52.0;
        let compare_w = 56.0;
        let bones_w = if stacked || stage_w < 500.0 { 96.0 } else { 120.0 };
        let more_w = if more { 112.0 } else { 80.0 };
        let left_need = hint_w + 8.0 + heading_w + 8.0 + reset_w + 6.0 + compare_w;
        let right_need = more_w + 8.0 + bones_w;
        let hint_rows = if stage_w >= left_need + 12.0 + right_need { 1.0 } else { 2.0 };
        let react_rows = if more { 1.0 } else { 0.0 };
        let footer_h = hint_rows * 30.0 + 8.0 + (act_rows + react_rows) * 30.0;
        // Stacked pages share one column. Budget preview, actions and editor
        // from the space above the gallery so the stage cannot climb off the
        // top of a minimum-size window.
        let (stage_bottom, stage_h, stacked_ed_top, stacked_scroll_bottom, stacked_scroll_h) = if stacked {
            let editor_min = if self.ivars().state.borrow().subTab == 1 { 232.0 } else { 236.0 };
            let budget = stacked_workshop_layout(top, gallery_top + gap, footer_h, editor_min);
            (budget.0, budget.1, budget.2, budget.3, budget.4)
        } else {
            let stage_bottom = gallery_top + gap + footer_h;
            let stage_h = (top - stage_bottom).max(180.0);
            (stage_bottom, stage_h, top, gallery_top + gap + 8.0, 0.0)
        };

        self.ivars().stage.setFrame(rect(pad, stage_bottom, stage_w, stage_h));
        let hint_y = stage_bottom - 28.0;
        self.ivars().rotateHint.setFrame(rect(pad, hint_y + 5.0, hint_w, 16.0));
        self.ivars().ux.headingLabel.setFrame(rect(pad + hint_w + 8.0, hint_y + 5.0, heading_w, 16.0));
        let reset_x = pad + hint_w + 8.0 + heading_w + 8.0;
        self.ivars().ux.resetHeading.setFrame(rect(reset_x, hint_y, reset_w, 24.0));
        self.ivars().ux.compareBtn.setFrame(rect(reset_x + reset_w + 6.0, hint_y, compare_w, 24.0));
        let tool_y = if hint_rows > 1.0 { hint_y - 30.0 } else { hint_y };
        let bones_x = pad + stage_w - bones_w;
        self.ivars().workshopBones.setFrame(rect(bones_x, tool_y, bones_w, 26.0));
        self.ivars().ux.moreActs.setFrame(rect(bones_x - 8.0 - more_w, tool_y, more_w, 24.0));
        let act_cols = act_cols_n;
        let act_w = stage_w / act_cols;
        let act_top = tool_y - 8.0;
        let act_font = NSFont::systemFontOfSize(12.0);
        for (i, b) in self.ivars().workshopActButtons.iter().enumerate() {
            if !more && i >= 12 {
                b.setHidden(true);
                continue;
            }
            b.setHidden(false);
            b.setFont(Some(&act_font));
            if let Some(cell) = b.cell() {
                cell.setWraps(false);
                cell.setUsesSingleLineMode(true);
            }
            let col = (i as f64) % act_cols;
            let row = (i as f64 / act_cols).floor();
            b.setFrame(rect(
                pad + col * act_w,
                act_top - (row + 1.0) * 30.0,
                (act_w - 6.0).max(52.0),
                26.0,
            ));
        }
        let react_font = NSFont::systemFontOfSize(11.0);
        for (i, b) in self.ivars().reactionButtons.iter().enumerate() {
            if !more || b.isHidden() {
                b.setHidden(true);
                continue;
            }
            b.setHidden(false);
            b.setFont(Some(&react_font));
            if let Some(cell) = b.cell() {
                cell.setWraps(false);
                cell.setUsesSingleLineMode(true);
            }
            let col = (i as f64) % act_cols;
            b.setFrame(rect(
                pad + col * act_w,
                act_top - (act_rows + 1.0) * 30.0,
                (act_w - 6.0).max(52.0),
                26.0,
            ));
        }

        let ed_x = if stacked { pad } else { pad + stage_w + gap };
        let ed_top = if stacked { stacked_ed_top } else { top };
        let tab_w = ((editor_w - 8.0) / 2.0).max(120.0);
        self.ivars().styleTab.setFrame(rect(ed_x, ed_top - 26.0, tab_w, 26.0));
        self.ivars().cursorTab.setFrame(rect(ed_x + tab_w + 8.0, ed_top - 26.0, tab_w, 26.0));
        let scroll_top = ed_top - 36.0;
        let scroll_bottom = if stacked { stacked_scroll_bottom } else { gallery_top + gap + 8.0 };
        let scroll_h = if stacked {
            stacked_scroll_h
        } else {
            (scroll_top - scroll_bottom).max(160.0)
        };
        self.ivars().styleScroll.setFrame(rect(ed_x, scroll_bottom, editor_w, scroll_h));
        self.ivars().cursorScroll.setFrame(rect(ed_x, scroll_bottom, editor_w, scroll_h));

        let title_y = gallery_top - 22.0;
        self.ivars().galleryTitle.setFrame(rect(pad, title_y, 180.0, 18.0));
        let del_w = 64.0;
        let dup_w = if stacked { 88.0 } else { 112.0 };
        let rand_w = if stacked { 72.0 } else { 88.0 };
        let fav_w = 64.0;
        let undo_w = 80.0;
        if stacked {
            self.ivars().dupBtn.setTitle(&NSString::from_str("复制角色"));
            self.ivars().randBtn.setTitle(&NSString::from_str("随机"));
        } else {
            self.ivars().dupBtn.setTitle(&NSString::from_str("复制当前角色"));
            self.ivars().randBtn.setTitle(&NSString::from_str("随机惊喜"));
        }
        let del_x = page_w - pad - del_w;
        let dup_x = del_x - 8.0 - dup_w;
        let rand_x = dup_x - 8.0 - rand_w;
        let fav_x = rand_x - 8.0 - fav_w;
        let undo_x = fav_x - 8.0 - undo_w;
        self.ivars().deleteBtn.setFrame(rect(del_x, title_y - 4.0, del_w, 26.0));
        self.ivars().dupBtn.setFrame(rect(dup_x, title_y - 4.0, dup_w, 26.0));
        self.ivars().randBtn.setFrame(rect(rand_x, title_y - 4.0, rand_w, 26.0));
        self.ivars().ux.favBtn.setFrame(rect(fav_x, title_y - 4.0, fav_w, 26.0));
        self.ivars().ux.undoBtn.setFrame(rect(undo_x, title_y - 4.0, undo_w, 26.0));

        let search_y = title_y - 8.0 - 30.0;
        let search_w = inner_w;
        self.ivars().searchBox.setFrame(rect(pad, search_y, search_w, 28.0));
        self.ivars().searchField.setFrame(rect(26.0, 3.0, (search_w - 56.0).max(80.0), 22.0));
        self.ivars().searchClear.setFrame(rect(search_w - 26.0, 4.0, 22.0, 20.0));

        let chip_top = search_y - 8.0;
        let chip_bottom = self.place_group_chips(pad, chip_top, inner_w);
        let grid_top = chip_bottom - 8.0;
        let grid_h = (grid_top - pad).max(72.0);
        self.ivars().galleryScroll.setFrame(rect(pad, pad, inner_w, grid_h));
        self.ivars().ux.nameError.setFrame(rect(ed_x, scroll_bottom - 18.0, editor_w, 16.0));
    }

    /// Places the first-run card above the page and lays out its own contents.
    ///
    /// The card used to be added before the pages, so the page covered its
    /// background and the title leaked through the gaps between workshop
    /// buttons. Its inner labels also kept the size they were born with.
    fn layout_intro(&self, side: f64, page_w: f64, h: f64) {
        let card_w = 420.0_f64.min((page_w - 48.0).max(280.0));
        let card_h = 188.0;
        let x = side + ((page_w - card_w) * 0.5).max(16.0);
        // Sit over the preview, above the workshop action row, so the card
        // edge does not cut through those buttons.
        let y = (h - card_h - 88.0).max(24.0);
        let intro = &self.ivars().ux.intro;
        intro.setFrame(rect(x, y, card_w, card_h));
        intro.setWantsLayer(true);
        if let Some(layer) = intro.layer() {
            layer.setBackgroundColor(Some(&TG::nsBgColor().CGColor()));
            layer.setCornerRadius(TG::radius);
            layer.setBorderWidth(1.0);
            layer.setBorderColor(Some(&rgb(TG::separator()).CGColor()));
            layer.setMasksToBounds(false);
            layer.setShadowOpacity(0.18);
            layer.setShadowRadius(12.0);
            layer.setShadowOffset(objc2_core_foundation::CGSize::new(0.0, -2.0));
        }
        for sub in intro.subviews().to_vec() {
            if let Some(field) = sub.downcast_ref::<NSTextField>() {
                field.setDrawsBackground(false);
                if field.stringValue().to_string() == "三步开始" {
                    field.setFrame(rect(16.0, card_h - 40.0, card_w - 32.0, 22.0));
                } else {
                    field.setFrame(rect(16.0, 56.0, card_w - 32.0, 84.0));
                }
            } else if sub.downcast_ref::<NSButton>().is_some() {
                sub.setFrame(rect(16.0, 16.0, 100.0, 28.0));
            }
        }
        // Keep the card and the toast above the page. Reordering on every
        // layout can make a text field send its action while state is borrowed.
        let root = &self.ivars().root;
        let views = root.subviews().to_vec();
        let top = views.last().map(|v| Retained::as_ptr(v) as usize);
        if top != Some(Retained::as_ptr(intro) as usize) {
            root.addSubview(&self.ivars().ux.toast);
            root.addSubview(intro);
        }
    }

    fn layout_mech(&self, page_w: f64, h: f64) {
        let pad = 16.0;
        let rail_w = 280.0;
        let host_w = (page_w - rail_w - pad * 3.0).max(320.0);
        let wrap = host_w < 468.0;
        // Wrapped footer: slider, speed note, bones, then buttons. Each row
        // stays on its own line so the switch cannot cover the playback note.
        let controls_h = if wrap { 136.0 } else { 96.0 };
        let host_h = (h - pad - controls_h - 8.0).max(240.0);
        let host_y = pad + controls_h;
        self.ivars().mech.setFrame(rect(pad, host_y, host_w, host_h));
        self.ivars().mechActLabel.setFrame(rect(pad + 10.0, host_y + host_h - 26.0, (host_w - 20.0).max(180.0), 18.0));
        self.ivars().boneLegend.setFrame(rect(pad + 10.0, host_y + 8.0, 160.0, 16.0));
        self.ivars().ux.mechHint.setFrame(rect(pad + 10.0, host_y + host_h - 46.0, host_w - 20.0, 16.0));
        let reset_x = pad + host_w - 156.0;
        let readout_w = (reset_x - pad - 184.0).clamp(96.0, 188.0);
        self.ivars().ux.headingReadout.setFrame(rect(pad + 176.0, host_y + 8.0, readout_w, 16.0));

        let slider_y = if wrap { pad + 84.0 } else { pad + 56.0 };
        if let Some(page) = self.ivars().pages.get(2) {
            for sub in page.subviews().to_vec() {
                if let Some(field) = sub.downcast_ref::<NSTextField>() {
                    if field.stringValue().to_string() == "24 帧进度" {
                        field.setFrame(rect(pad, slider_y, 72.0, 18.0));
                    }
                }
            }
        }
        self.ivars().mechFrameSlider.setFrame(rect(pad + 76.0, slider_y, (host_w - 200.0).max(120.0), 20.0));
        self.ivars().mechFrameLabel.setFrame(rect(pad + host_w - 116.0, slider_y, 116.0, 18.0));
        let note_y = if wrap { pad + 62.0 } else { pad + 36.0 };
        self.ivars().ux.speedNote.setFrame(rect(pad, note_y, host_w, 16.0));
        let row_y = pad + 8.0;
        self.ivars().mechPrev.setFrame(rect(pad, row_y, 70.0, 26.0));
        self.ivars().mechPlay.setFrame(rect(pad + 76.0, row_y, 70.0, 26.0));
        self.ivars().mechNext.setFrame(rect(pad + 152.0, row_y, 70.0, 26.0));
        for (i, b) in self.ivars().mechSpeedButtons.iter().enumerate() {
            b.setFrame(rect(pad + 232.0 + i as f64 * 56.0, row_y, 52.0, 26.0));
        }
        let bones_x = if wrap { pad } else { pad + 408.0 };
        let bones_y = if wrap { pad + 32.0 } else { row_y };
        let bones_w = 180.0;
        self.ivars().mechBonesRow.setFrame(rect(bones_x, bones_y, bones_w, 28.0));
        fit_switch_row(&self.ivars().mechBonesRow, bones_w);

        let ax = page_w - pad - rail_w;
        self.ivars().ux.mechSearch.setFrame(rect(ax, h - pad - 26.0, rail_w, 24.0));
        let q = self.ivars().state.borrow().mechQuery.trim().to_lowercase();
        let mut visible = 0usize;
        let font = NSFont::systemFontOfSize(12.0);
        for (i, b) in self.ivars().mechActButtons.iter().enumerate() {
            let act = Act::FEATURED[i];
            let name = act.shortLabel();
            let show = q.is_empty() || name.contains(&q) || act.label().to_lowercase().contains(&q);
            b.setHidden(!show);
            b.setTitle(&NSString::from_str(name));
            b.setToolTip(Some(&NSString::from_str(name)));
            b.setFont(Some(&font));
            if show {
                let y = h - pad - 54.0 - visible as f64 * 24.0;
                if y < pad {
                    b.setHidden(true);
                } else {
                    b.setFrame(rect(ax, y, rail_w, 22.0));
                    visible += 1;
                }
            }
        }
        if find_role(self.ivars().pages.get(2).map(|p| p.as_ref()).unwrap_or(self.ivars().root.as_ref()), "mech-empty").is_none() {
            let empty = label("没有匹配的动作", 12.0, TG::body(), false);
            tag_view(&empty, "mech-empty");
            if let Some(page) = self.ivars().pages.get(2) {
                page.addSubview(&empty);
            }
        }
        if let Some(page) = self.ivars().pages.get(2) {
            if let Some(empty) = find_role(page, "mech-empty") {
                empty.setHidden(visible > 0 || q.is_empty());
                empty.setFrame(rect(ax, h - pad - 56.0, rail_w, 18.0));
            }
        }
        let compass_top = pad + 28.0 + 3.0 * 38.0;
        for (i, b) in self.ivars().mechHeadingButtons.iter().enumerate() {
            let col = (i % 3) as f64;
            let row = (i / 3) as f64;
            b.setFrame(rect(pad + host_w - 156.0 + col * 48.0, host_y + 36.0 + (2.0 - row) * 36.0, 44.0, 32.0));
        }
        self.ivars().ux.resetMechHeading.setFrame(rect(reset_x, host_y + 8.0, 88.0, 22.0));
        let _ = compass_top;
    }

    fn layout_sheet(&self, page_w: f64, h: f64) {
        let pad = 16.0;
        let row_y = h - pad - 28.0;
        let export_w = if page_w < 820.0 { 168.0 } else { 220.0 };
        let export_x = page_w - pad - export_w;
        self.ivars().exportBtn.setTitle(&NSString::from_str(if page_w < 820.0 { "导出 PNG" } else { "导出 24 帧透明 PNG 精灵图" }));
        self.ivars().exportBtn.setFrame(rect(export_x, row_y, export_w, 28.0));
        self.ivars().sheetActLabel.setFrame(rect(pad, row_y + 5.0, 36.0, 18.0));
        let act_x = pad + 40.0;
        let act_w = 200.0_f64.min((export_x - act_x - 360.0).max(150.0));
        self.ivars().sheetActPop.setFrame(rect(act_x, row_y + 2.0, act_w, 24.0));
        let head_x = act_x + act_w + 8.0;
        let head_w = 168.0;
        self.ivars().sheetHeadingPop.setFrame(rect(head_x, row_y + 2.0, head_w, 24.0));
        let bones_x = head_x + head_w + 8.0;
        let bones_w = (export_x - 8.0 - bones_x).clamp(140.0, 180.0);
        self.ivars().sheetBonesRow.setFrame(rect(bones_x, row_y, bones_w, 28.0));
        fit_switch_row(&self.ivars().sheetBonesRow, bones_w);
        self.ivars().ux.sheetTitle.setFrame(rect(pad, row_y - 24.0, page_w - pad * 2.0 - 230.0, 18.0));
        self.ivars().ux.sheetCols.setFrame(rect(page_w - pad - 214.0, row_y - 26.0, 88.0, 22.0));
        self.ivars().ux.sheetKeys.setFrame(rect(page_w - pad - 118.0, row_y - 26.0, 118.0, 22.0));
        self.ivars().sheetNotice.setUsesSingleLineMode(false);
        if let Some(cell) = self.ivars().sheetNotice.cell() {
            cell.setWraps(true);
        }
        let notice_w = (page_w - pad * 2.0 - 120.0).max(160.0);
        let notice_h = wrapped_text_height(&self.ivars().sheetNotice, notice_w).max(18.0);
        let notice_y = row_y - 28.0 - notice_h;
        self.ivars().sheetNotice.setFrame(rect(pad, notice_y, notice_w, notice_h));
        self.ivars().ux.openFolder.setFrame(rect(page_w - pad - 112.0, notice_y, 112.0, 22.0));
        let scroll_top = notice_y - 8.0;
        self.ivars().sheetScroll.setFrame(rect(pad, pad, page_w - pad * 2.0, (scroll_top - pad).max(160.0)));
    }

    fn fit_editors(&self) {
        let style_w = self.ivars().styleScroll.contentSize().width.max(280.0);
        let style_h = self.ivars().styleDoc.frame().size.height.max(400.0);
        self.ivars().styleDoc.setFrame(rect(0.0, 0.0, style_w, style_h));
        let field_w = (style_w - 86.0).max(120.0);
        let name = self.ivars().nameField.frame();
        self.ivars().nameField.setFrame(rect(name.origin.x, name.origin.y, field_w, name.size.height));
        let animal = self.ivars().animalPop.frame();
        self.ivars().animalPop.setFrame(rect(animal.origin.x, animal.origin.y, field_w, animal.size.height));
        let note = self.ivars().builtinNote.frame();
        self.ivars().builtinNote.setFrame(rect(8.0, note.origin.y, style_w - 16.0, note.size.height.max(18.0)));
        let pic = self.ivars().pictureRow.frame();
        self.ivars().pictureRow.setFrame(rect(0.0, pic.origin.y, style_w, pic.size.height));
        let dynf = self.ivars().styleDynamic.frame();
        self.ivars().styleDynamic.setFrame(rect(0.0, dynf.origin.y, style_w, dynf.size.height));
        let word = self.ivars().wordField.frame();
        self.ivars().wordField.setFrame(rect(word.origin.x, word.origin.y, (style_w - word.origin.x - 12.0).max(80.0), word.size.height));
        for sub in self.ivars().styleDynamic.subviews().to_vec() {
            let f = sub.frame();
            if f.origin.x + f.size.width > style_w - 8.0 {
                sub.setFrame(rect(f.origin.x, f.origin.y, (style_w - f.origin.x - 8.0).max(40.0), f.size.height));
            }
        }

        self.layout_cursor_doc();
    }

    fn pack_style_doc(&self) {
        let doc = &self.ivars().styleDoc;
        let w = self.ivars().styleScroll.contentSize().width.max(280.0);
        let dyn_h = compact_host(&self.ivars().styleDynamic, w);
        let picture = !self.ivars().pictureRow.isHidden();
        let note = !self.ivars().builtinNote.isHidden();
        let stacked = self.ivars().root.bounds().size.width - 176.0 < 820.0;
        let note_h = if stacked {
            18.0
        } else {
            wrapped_text_height(&self.ivars().builtinNote, w - 16.0).max(18.0)
        };
        let mut content = 12.0 + 30.0 + 8.0;
        if note {
            content += note_h + 4.0;
        }
        content += 28.0 + 8.0 + 32.0 + 30.0;
        if picture {
            content += 120.0;
        }
        content += dyn_h + 8.0 + 12.0;
        let h = content.max(self.ivars().styleScroll.contentSize().height);
        doc.setFrame(rect(0.0, 0.0, w, h));
        let mut top = h - 12.0;
        if let Some(name_l) = find_label(doc, "名称") {
            name_l.setFrame(rect(8.0, top - 22.0, 56.0, 18.0));
        }
        self.ivars().nameField.setFrame(rect(70.0, top - 28.0, (w - 82.0).max(120.0), 28.0));
        top -= 38.0;
        if note {
            self.ivars().builtinNote.setFrame(rect(8.0, top - note_h, w - 16.0, note_h));
            top -= note_h + 4.0;
        }
        if let Some(animal_l) = find_label(doc, "物种") {
            animal_l.setFrame(rect(8.0, top - 20.0, 56.0, 18.0));
        }
        self.ivars().animalPop.setFrame(rect(70.0, top - 24.0, (w - 82.0).max(120.0), 24.0));
        top -= 32.0;
        self.ivars().ux.animalFilter.setFrame(rect(70.0, top - 24.0, (w - 82.0).max(120.0), 24.0));
        top -= 32.0;
        if let Some(word_l) = find_label(doc, "叫声气泡") {
            word_l.setFrame(rect(8.0, top - 22.0, 72.0, 18.0));
        }
        self.ivars().wordField.setFrame(rect(84.0, top - 28.0, (w - 96.0).max(80.0), 28.0));
        top -= 30.0;
        if picture {
            self.ivars().pictureRow.setFrame(rect(0.0, top - 116.0, w, 116.0));
            layout_picture_row(&self.ivars().pictureRow, w);
            top -= 120.0;
        }
        self.ivars().styleDynamic.setFrame(rect(0.0, top - dyn_h, w, dyn_h));
    }

    fn layout_cursor_doc(&self) {
        let Some(doc) = self.ivars().cursorScroll.documentView() else { return };
        let raw_w = self.ivars().cursorScroll.contentSize().width;
        let w = if raw_w > 40.0 { raw_w } else { 280.0 };
        ensure_section(&doc, "cursor-pet", "桌面宠物");
        ensure_section(&doc, "cursor-pointer", "原始鼠标指针");
        ensure_section(&doc, "cursor-color", "指针颜色");
        ensure_section(&doc, "cursor-speed", "指针移动速度");
        ensure_section(&doc, "cursor-behavior", "桌面行为");
        ensure_section(&doc, "cursor-behavior-more", "跟随与作息");
        ensure_section(&doc, "cursor-sound", "音效");
        ensure_section(&doc, "cursor-login", "启动");
        let inner = (w - 16.0).max(200.0);
        let row_h = 28.0;
        let tall = 3000.0;
        doc.setFrame(rect(0.0, 0.0, w, tall));
        let mut top = tall - 12.0;
        let place_section = |doc: &NSView, key: &str, top: &mut f64| {
            if let Some(label) = find_role(doc, key) {
                label.setFrame(rect(8.0, *top - 18.0, inner, 18.0));
            }
            *top -= 26.0;
        };
        let sliders = cursor_sliders(&doc);
        place_section(&doc, "cursor-pet", &mut top);
        self.ivars().ux.petSizeReadout.setFrame(rect(8.0, top - 22.0, (inner - 96.0).max(120.0), 18.0));
        if find_role(&doc, "jump-play-size").is_none() {
            let b = pill("去游乐场", 0, self as &Hub as &AnyObject, sel!(jumpPlaySize:));
            tag_view(&b, "jump-play-size");
            doc.addSubview(&b);
        }
        if let Some(jump) = find_role(&doc, "jump-play-size") {
            jump.setFrame(rect(w - 88.0, top - 24.0, 80.0, 24.0));
            if let Some(btn) = jump.downcast_ref::<NSButton>() {
                paint_pill(btn, false, false);
            }
        }
        top -= row_h;
        if let Some(sl) = sliders.iter().find(|s| s.tag() == 2) {
            let val = ensure_cursor_val(&doc, 2);
            place_named_slider(&doc, "宠物透明度", sl, Some(&val), top, w);
        }
        top -= row_h + 14.0;
        if find_role(&doc, "cursor-more-hint").is_none() {
            let hint = note("向下滚动可设置音效、指针颜色、速度和开机启动。");
            tag_view(&hint, "cursor-more-hint");
            doc.addSubview(&hint);
        }
        let stacked = self.ivars().root.bounds().size.width - 176.0 < 820.0;
        if let Some(hint) = find_role(&doc, "cursor-more-hint") {
            hint.setHidden(stacked);
            hint.setFrame(rect(8.0, top - 18.0, inner, 18.0));
        }
        if !stacked {
            top -= 26.0;
        }

        place_section(&doc, "cursor-pointer", &mut top);
        if let Some(sl) = sliders.iter().find(|s| s.tag() == 3) {
            place_named_slider(&doc, "系统指针大小", sl, Some(&self.ivars().pointerSizeLabel), top, w);
        }
        top -= row_h + 6.0;
        top -= place_step_buttons(&self.ivars().pointerStepButtons, top, inner);
        top -= 6.0;
        place_switch(&self.ivars().cursorSwitches, 0, top, inner);
        top -= row_h;
        if let Some(note) = find_note_prefix(&doc, "默认可调") {
            note.setHidden(stacked);
            let note_h = wrapped_text_height(&note, inner).max(18.0);
            note.setFrame(rect(8.0, top - note_h, inner, note_h));
            if !stacked {
                top -= note_h + 8.0;
            } else {
                top -= 8.0;
            }
        } else if !stacked {
            top -= 8.0;
        } else {
            top -= 8.0;
        }

        place_section(&doc, "cursor-sound", &mut top);
        place_switch(&self.ivars().cursorSwitches, 9, top, inner);
        top -= row_h;
        if let Some(sl) = sliders.iter().find(|s| s.tag() == 5) {
            let val = ensure_cursor_val(&doc, 5);
            place_named_slider(&doc, "音量", sl, Some(&val), top, w);
        }
        top -= row_h + 14.0;

        place_section(&doc, "cursor-behavior", &mut top);
        place_switch(&self.ivars().cursorSwitches, 3, top, inner);
        if let Some(sw) = self.ivars().cursorSwitches.get(3) {
            sw.setToolTip(Some(&NSString::from_str("隐藏后可用快捷键暂停桌面宠物，系统箭头会重新出现。")));
        }
        top -= row_h;
        place_switch(&self.ivars().cursorSwitches, 4, top, inner);
        top -= row_h;
        if !self.ivars().ux.hiddenReason.isHidden() {
            self.ivars().ux.hiddenReason.setFrame(rect(8.0, top - 18.0, inner, 18.0));
            top -= 22.0;
        }
        top -= 10.0;

        place_section(&doc, "cursor-color", &mut top);
        if let Some(note) = find_note_prefix(&doc, "先看这里：指针颜色") {
            let note_h = wrapped_text_height(&note, inner).max(18.0);
            note.setFrame(rect(8.0, top - note_h, inner, note_h));
            top -= note_h + 4.0;
        } else {
            top -= 4.0;
        }
        place_switch(&self.ivars().cursorSwitches, 1, top, inner);
        top -= row_h;
        place_color_row(&doc, "内部颜色", &self.ivars().pointerFillWell, top, w);
        top -= row_h;
        place_color_row(&doc, "边框颜色", &self.ivars().pointerOutlineWell, top, w);
        top -= row_h + 14.0;

        place_section(&doc, "cursor-speed", &mut top);
        if let Some(note) = find_note_prefix(&doc, "先看这里：跟踪速度") {
            let note_h = wrapped_text_height(&note, inner).max(18.0);
            note.setFrame(rect(8.0, top - note_h, inner, note_h));
            top -= note_h + 4.0;
        } else {
            top -= 4.0;
        }
        place_switch(&self.ivars().cursorSwitches, 2, top, inner);
        top -= row_h;
        if let Some(sl) = sliders.iter().find(|s| s.tag() == 4) {
            place_named_slider(&doc, "跟踪速度", sl, Some(&self.ivars().pointerSpeedLabel), top, w);
        }
        top -= row_h + 14.0;

        place_section(&doc, "cursor-behavior-more", &mut top);
        for i in 5..9 {
            place_switch(&self.ivars().cursorSwitches, i, top, inner);
            top -= row_h;
        }
        for i in 11..16 {
            place_switch(&self.ivars().cursorSwitches, i, top, inner);
            top -= row_h;
        }
        if let Some(sl) = sliders.iter().find(|s| s.tag() == 6) {
            let val = ensure_cursor_val(&doc, 6);
            place_named_slider(&doc, "跟随停靠距离", sl, Some(&val), top, w);
        }
        top -= row_h;
        if let Some(sl) = sliders.iter().find(|s| s.tag() == 7) {
            let val = ensure_cursor_val(&doc, 7);
            place_named_slider(&doc, "跟随平滑度", sl, Some(&val), top, w);
        }
        top -= row_h;
        if let Some(sl) = sliders.iter().find(|s| s.tag() == 8) {
            let val = ensure_cursor_val(&doc, 8);
            place_named_slider(&doc, "追逐速度", sl, Some(&val), top, w);
        }
        top -= row_h;
        if let Some(sl) = sliders.iter().find(|s| s.tag() == 9) {
            let val = ensure_cursor_val(&doc, 9);
            place_named_slider(&doc, "入睡等待", sl, Some(&val), top, w);
        }
        top -= row_h + 14.0;

        place_section(&doc, "cursor-login", &mut top);
        place_switch(&self.ivars().cursorSwitches, 10, top, inner);
        top -= row_h;
        if let Some(lab) = find_label(&doc, "宠物名字") {
            lab.setFrame(rect(8.0, top - 22.0, 80.0, 18.0));
        }
        if let Some(field) = find_tagged_field(&doc, 90) {
            field.setFrame(rect(96.0, top - 26.0, 180.0, 24.0));
        }
        top -= row_h;
        if let Some(lab) = find_label(&doc, "同伴名字") {
            lab.setFrame(rect(8.0, top - 22.0, 80.0, 18.0));
        }
        if let Some(field) = find_tagged_field(&doc, 94) {
            field.setFrame(rect(96.0, top - 26.0, 180.0, 24.0));
        }
        top -= row_h;
        if let Some(lab) = find_label(&doc, "界面语言") {
            lab.setFrame(rect(8.0, top - 22.0, 80.0, 18.0));
        }
        if let Some(pop) = find_tagged_popup(&doc, 91) {
            pop.setFrame(rect(96.0, top - 26.0, 160.0, 24.0));
        }
        top -= row_h;
        if let Some(lab) = find_label(&doc, "全局快捷键") {
            lab.setFrame(rect(8.0, top - 22.0, 80.0, 18.0));
        }
        if let Some(pop) = find_tagged_popup(&doc, 92) {
            pop.setFrame(rect(96.0, top - 26.0, 180.0, 24.0));
        }
        top -= row_h;
        if let Some(lab) = find_label(&doc, "同屏宠物上限") {
            lab.setFrame(rect(8.0, top - 22.0, 100.0, 18.0));
        }
        if let Some(pop) = find_tagged_popup(&doc, 93) {
            pop.setFrame(rect(116.0, top - 26.0, 80.0, 24.0));
        }
        top -= row_h;
        if let Some(note) = find_note_prefix(&doc, "同屏超过") {
            let note_h = wrapped_text_height(&note, inner).max(18.0);
            note.setFrame(rect(8.0, top - note_h, inner, note_h));
            top -= note_h + 4.0;
        } else {
            top -= 4.0;
        }
        if !self.ivars().loginError.isHidden() {
            self.ivars().loginError.setFrame(rect(8.0, top - 18.0, inner, 18.0));
            top -= 24.0;
            self.ivars().ux.loginHelp.setHidden(false);
            self.ivars().ux.loginHelp.setFrame(rect(8.0, top - 26.0, 140.0, 24.0));
            top -= 30.0;
        } else {
            self.ivars().ux.loginHelp.setHidden(true);
        }
        if let Some(note) = find_note_prefix(&doc, "快捷键") {
            let note_h = wrapped_text_height(&note, inner).max(18.0);
            note.setFrame(rect(8.0, top - note_h, inner, note_h));
            top -= note_h + 8.0;
        } else {
            top -= 8.0;
        }
        if let Some(reset) = find_button(&doc, "恢复默认设置") {
            reset.setFrame(rect(8.0, top - 28.0, 140.0, 28.0));
        }
        top -= 40.0;
        let content = (tall - top).max(80.0);
        let h = content.max(self.ivars().cursorScroll.contentSize().height);
        let shift = h - tall;
        for sub in doc.subviews().to_vec() {
            let f = sub.frame();
            sub.setFrame(rect(f.origin.x, f.origin.y + shift, f.size.width, f.size.height));
        }
        doc.setFrame(rect(0.0, 0.0, w, h));
        self.ivars().cursorScroll.flashScrollers();
        self.paint_cursor_vals();
    }

    fn sync_editor_scroll(&self) {
        let st = self.ivars().state.borrow();
        let key = format!("{}:{}", st.tab, st.subTab);
        drop(st);
        let changed = *self.ivars().editorPageKey.borrow() != key;
        *self.ivars().editorPageKey.borrow_mut() = key;
        if changed {
            scroll_doc_to_top(&self.ivars().styleScroll);
            scroll_doc_to_top(&self.ivars().cursorScroll);
        } else {
            clamp_scroll(&self.ivars().styleScroll);
            clamp_scroll(&self.ivars().cursorScroll);
        }
    }

    fn rebuild_style_editor(&self) {
        let s = self.ivars().model.borrow().current.clone();
        let sig = format!(
            "{}|{:?}|{:?}|{:?}|{:?}|{:?}|{}|{:?}",
            s.id, s.animal, s.pattern, s.tail_kind, s.crest, s.accessory, s.image_file.clone().unwrap_or_default(), s.genome
        );
        if *self.ivars().editorSig.borrow() == sig {
            return;
        }
        *self.ivars().editorSig.borrow_mut() = sig;
        let host = &self.ivars().styleDynamic;
        for v in host.subviews().to_vec() {
            v.removeFromSuperview();
        }
        host.setHidden(false);
        let target = self as &Hub as &AnyObject;
        let mut y = 950.0;
        if s.animal == Animal::Picture {
            let add_title = |host: &NSView, text: &str, y: f64| {
                let t = label(text, 13.0, TG::link(), true);
                t.setFrame(rect(8.0, y, 280.0, 18.0));
                host.addSubview(&t);
            };
            let add_color = |host: &NSView, name: &str, tag: isize, hex: &str, y: f64| {
                host.addSubview(&label_at(&format!("{} #{}", name, hex.trim_start_matches('#')), 8.0, y));
                let well = color_well(tag, target);
                well.setFrame(rect(140.0, y, 44.0, 24.0));
                well.setColor(&hex_ns(hex));
                well.setToolTip(Some(&NSString::from_str(&format!("#{}", hex.trim_start_matches('#')))));
                host.addSubview(&well);
            };
            let add_slider = |host: &NSView, name: &str, tag: isize, min: f64, max: f64, val: f32, y: f64| {
                host.addSubview(&label_at(name, 8.0, y));
                let sl = slider(min, max, tag, target, sel!(styleSlider:));
                sl.setFrame(rect(120.0, y, 200.0, 20.0));
                sl.setDoubleValue(val as f64);
                host.addSubview(&sl);
                let readout = label(&format!("{:.2}", val), 12.0, TG::link(), false);
                readout.setTag(tag);
                tag_view(&readout, "tg-val");
                readout.setFrame(rect(328.0, y, 44.0, 18.0));
                host.addSubview(&readout);
            };
            add_title(host, "贴纸描边与台词", y);
            y -= 26.0;
            add_color(host, "描边颜色", 7, &s.outline, y);
            y -= 28.0;
            add_slider(host, "描边粗细", 8, 0.0, 2.0, s.outline_width, y);
            y -= 28.0;
            add_color(host, "爱心/星星色", 8, &s.accent, y);
            let _ = y;
            compact_host(host, host.frame().size.width.max(280.0));
            return;
        }
        let add_title = |host: &NSView, text: &str, y: f64| {
            let t = label(text, 13.0, TG::link(), true);
            t.setFrame(rect(8.0, y, 280.0, 18.0));
            host.addSubview(&t);
        };
        let add_color = |host: &NSView, name: &str, tag: isize, hex: &str, y: f64| {
            host.addSubview(&label_at(&format!("{} #{}", name, hex.trim_start_matches('#')), 8.0, y));
            let well = color_well(tag, target);
            well.setFrame(rect(140.0, y, 44.0, 24.0));
            well.setColor(&hex_ns(hex));
            well.setToolTip(Some(&NSString::from_str(&format!("#{}", hex.trim_start_matches('#')))));
            host.addSubview(&well);
        };
        let add_slider = |host: &NSView, name: &str, tag: isize, min: f64, max: f64, val: f32, y: f64| {
            host.addSubview(&label_at(name, 8.0, y));
            let sl = slider(min, max, tag, target, sel!(styleSlider:));
            sl.setFrame(rect(120.0, y, 200.0, 20.0));
            sl.setDoubleValue(val as f64);
            sl.setToolTip(Some(&NSString::from_str("拖动调节；数值会立刻反映在预览上")));
            host.addSubview(&sl);
            let readout = label(&format!("{:.2}", val), 12.0, TG::link(), false);
            readout.setTag(tag);
            tag_view(&readout, "tg-val");
            readout.setFrame(rect(328.0, y, 44.0, 18.0));
            host.addSubview(&readout);
        };

        add_title(host, "贴纸描边与台词", y);
        y -= 26.0;
        add_color(host, "描边颜色", 7, &s.outline, y);
        y -= 28.0;
        add_slider(host, "描边粗细", 8, 0.0, 2.0, s.outline_width, y);
        y -= 28.0;
        add_color(host, "爱心/星星色", 8, &s.accent, y);
        y -= 32.0;

        add_title(host, "毛色与花纹", y);
        y -= 26.0;
        host.addSubview(&label_at("花纹", 8.0, y));
        let patternPop = {
            let p = NSPopUpButton::initWithFrame_pullsDown(NSPopUpButton::alloc(mtm()), rect(70.0, y, 220.0, 24.0), false);
            for a in Pattern::ALL {
                p.addItemWithTitle(&NSString::from_str(&studio_ux::zh(a.label())));
            }
            unsafe {
                p.setTarget(Some(target));
                p.setAction(Some(sel!(pickPattern:)));
            }
            p.selectItemAtIndex(s.pattern as isize);
            p
        };
        host.addSubview(&patternPop);
        y -= 28.0;
        add_color(host, "主毛色", 1, &s.fur, y);
        y -= 28.0;
        if s.pattern != Pattern::Solid || s.animal == Animal::Bear {
            let fur2 = if s.pattern == Pattern::Panda {
                "黑色斑块"
            } else if s.pattern == Pattern::Belly {
                "肚皮颜色"
            } else {
                "副毛色"
            };
            add_color(host, fur2, 2, &s.fur2, y);
            y -= 28.0;
        } else {
            let n = note("当前是纯色，所以没有副毛色。换成虎斑或斑块后会出现。");
            n.setFrame(rect(8.0, y - 16.0, 380.0, 28.0));
            host.addSubview(&n);
            y -= 32.0;
        }
        add_color(host, "耳内色", 3, &s.inner, y);
        y -= 32.0;
        add_title(host, "眼型与五官", y);
        y -= 26.0;
        add_color(host, "虹膜颜色", 4, &s.eye, y);
        y -= 28.0;
        add_color(host, "瞳孔颜色", 5, &s.pupil, y);
        y -= 28.0;
        add_slider(host, "眼睛大小", 1, 0.6, 1.4, s.eye_size, y);
        y -= 28.0;
        add_slider(host, "瞳孔大小", 2, 0.3, 0.95, s.pupil_size, y);
        y -= 28.0;
        if s.animal != Animal::Fox && s.animal != Animal::Dog && s.animal != Animal::Picture && !s.animal.is_swimmer() {
            let (row, sw) = switch_row("显示鼻子", 0, target, sel!(toggleNose:));
            row.setFrame(rect(8.0, y, 300.0, 24.0));
            unsafe {
                sw.setState(if s.nose { objc2_app_kit::NSControlStateValueOn } else { 0 });
            }
            host.addSubview(&row);
            y -= 32.0;
        }

        if s.animal.is_fish() {
            add_title(host, "鱼鳍与体型", y);
            y -= 26.0;
            add_slider(host, "背鳍高度", 5, 0.5, 1.6, s.ears, y);
            y -= 28.0;
            add_slider(host, "尾鳍大小", 6, 0.6, 1.5, s.tail, y);
            y -= 24.0;
            let n = note("鱼的胸鳍与尾鳍由「背鳍高度 / 尾鳍大小」控制。");
            n.setFrame(rect(8.0, y - 16.0, 380.0, 32.0));
            host.addSubview(&n);
            y -= 40.0;
        } else if s.animal == Animal::Shark || s.animal == Animal::Dolphin {
            add_title(host, if s.animal == Animal::Shark { "鲨鱼鳍与体型" } else { "海豚鳍与体型" }, y);
            y -= 26.0;
            add_slider(host, "圆润体型", 3, 0.85, 1.3, s.chub, y);
            y -= 28.0;
            add_slider(host, "背鳍与胸鳍", 5, 0.6, 1.6, s.ears, y);
            y -= 28.0;
            add_slider(host, if s.animal == Animal::Shark { "新月尾鳍" } else { "水平尾鳍" }, 6, 0.7, 1.5, s.tail, y);
            y -= 24.0;
            let n = note(if s.animal == Animal::Shark {
                "大白鲨的标志性三角背鳍、胸鳍与新月叉尾均支持实时调节。"
            } else {
                "小海豚的微笑长吻、后弯背鳍与水平新月尾鳍均支持实时调节。"
            });
            n.setFrame(rect(8.0, y - 16.0, 380.0, 32.0));
            host.addSubview(&n);
            y -= 40.0;
        } else if s.animal == Animal::Turtle {
            add_title(host, "龟甲与鳍肢", y);
            y -= 26.0;
            add_slider(host, "龟甲饱满度", 3, 0.9, 1.35, s.chub, y);
            y -= 28.0;
            add_slider(host, "桨状前鳍", 5, 0.6, 1.5, s.ears, y);
            y -= 28.0;
            add_color(host, "龟甲主色", 6, &s.accessory_color, y);
            y -= 24.0;
            let n = note("小海龟的翡翠龟甲使用「龟甲主色」，腹甲与边缘使用「副毛色」。");
            n.setFrame(rect(8.0, y - 16.0, 380.0, 32.0));
            host.addSubview(&n);
            y -= 40.0;
        } else if s.animal == Animal::Seal {
            add_title(host, "鳍肢与体型", y);
            y -= 26.0;
            add_slider(host, "圆润体型", 3, 0.9, 1.4, s.chub, y);
            y -= 28.0;
            add_slider(host, "头部比例", 4, 0.85, 1.25, s.head, y);
            y -= 28.0;
            add_slider(host, "前鳍肢大小", 5, 0.6, 1.5, s.ears, y);
            y -= 28.0;
            add_slider(host, "后尾鳍大小", 6, 0.6, 1.5, s.tail, y);
            y -= 24.0;
            let n = note("小海豹使用柔和斑点毛色、圆润无耳头型与前后鳍肢。");
            n.setFrame(rect(8.0, y - 16.0, 380.0, 32.0));
            host.addSubview(&n);
            y -= 40.0;
        } else if s.animal.is_crab() {
            add_title(host, "蟹壳与螯足", y);
            y -= 26.0;
            add_slider(host, "蟹壳宽扁度", 3, 0.85, 1.3, s.chub, y);
            y -= 28.0;
            add_slider(host, "螯足大小", 5, 0.6, 1.5, s.ears, y);
            y -= 28.0;
            add_color(host, "螯足颜色", 6, &s.accessory_color, y);
            y -= 24.0;
            let n = note("花蟹的壳与双螯使用「蟹壳宽扁度 / 螯足大小」控制，八条腿向两侧扇形张开。");
            n.setFrame(rect(8.0, y - 16.0, 380.0, 32.0));
            host.addSubview(&n);
            y -= 40.0;
        } else if s.animal.is_frog() {
            add_title(host, "蹲踞后腿与体型", y);
            y -= 26.0;
            add_slider(host, "圆润体型", 3, 0.9, 1.35, s.chub, y);
            y -= 28.0;
            add_slider(host, "后腿粗壮度", 5, 0.7, 1.5, s.ears, y);
            y -= 28.0;
            add_color(host, "腹肚颜色", 6, &s.accessory_color, y);
            y -= 24.0;
            let n = note("绿蛙以蹲踞姿态用巨大的后腿跳跃前进，舌头会弹出。");
            n.setFrame(rect(8.0, y - 16.0, 380.0, 32.0));
            host.addSubview(&n);
            y -= 40.0;
        } else if s.animal.is_squirrel() {
            add_title(host, "蓬尾与体型", y);
            y -= 26.0;
            add_slider(host, "尾巴蓬松", 7, 1.6, 3.4, s.fluff, y);
            y -= 28.0;
            add_slider(host, "头部比例", 4, 0.9, 1.25, s.head, y);
            y -= 28.0;
            add_slider(host, "耳朵比例", 5, 0.8, 1.6, s.ears, y);
            y -= 24.0;
            let n = note("松鼠以蹲坐姿态抱着大蓬尾，前爪在胸前；尾巴蓬松度可实时调节。");
            n.setFrame(rect(8.0, y - 16.0, 380.0, 32.0));
            host.addSubview(&n);
            y -= 40.0;
        } else if s.animal == Animal::Pig {
            add_title(host, "猪鼻与体型", y);
            y -= 26.0;
            add_slider(host, "圆润体型", 3, 0.9, 1.4, s.chub, y);
            y -= 28.0;
            add_slider(host, "头部比例", 4, 0.9, 1.25, s.head, y);
            y -= 28.0;
            add_color(host, "猪鼻颜色", 6, &s.accessory_color, y);
            y -= 24.0;
            let n = note("小猪的扁猪鼻盘与卷尾由「猪鼻颜色 / 圆润体型」控制。");
            n.setFrame(rect(8.0, y - 16.0, 380.0, 32.0));
            host.addSubview(&n);
            y -= 40.0;
        } else if s.animal == Animal::Hedgehog {
            add_title(host, "背刺与体型", y);
            y -= 26.0;
            add_slider(host, "圆润体型", 3, 0.9, 1.4, s.chub, y);
            y -= 28.0;
            add_slider(host, "背刺高度", 5, 0.7, 1.6, s.ears, y);
            y -= 28.0;
            add_color(host, "背刺颜色", 6, &s.accessory_color, y);
            y -= 24.0;
            let n = note("小刺猬低伏着身子，背上簌簌的尖刺由「背刺高度」控制。");
            n.setFrame(rect(8.0, y - 16.0, 380.0, 32.0));
            host.addSubview(&n);
            y -= 40.0;
        } else if s.animal.is_giraffe() {
            add_title(host, "长颈与体型", y);
            y -= 26.0;
            add_slider(host, "颈部修长度", 4, 0.85, 1.35, s.head, y);
            y -= 28.0;
            add_slider(host, "长腿比例", 5, 0.7, 1.5, s.ears, y);
            y -= 28.0;
            add_color(host, "斑纹与蹄色", 6, &s.accessory_color, y);
            y -= 24.0;
            let n = note("长颈鹿的极长脖子、细长腿与头顶骨角都随「颈部修长度 / 长腿比例」实时变化。");
            n.setFrame(rect(8.0, y - 16.0, 380.0, 32.0));
            host.addSubview(&n);
            y -= 40.0;
        } else if s.animal.is_bird() {
            let title = if s.animal == Animal::Penguin {
                "企鹅体型与配色"
            } else if s.animal == Animal::Owl {
                "猫头鹰羽簇与体型"
            } else {
                "羽冠 · 尾羽 · 体型"
            };
            add_title(host, title, y);
            y -= 26.0;
            add_slider(host, "圆润体型", 3, 0.9, 1.35, s.chub, y);
            y -= 28.0;
            if s.animal != Animal::Penguin {
                add_slider(host, if s.animal == Animal::Owl { "耳羽簇高度" } else { "鸡冠高度" }, 5, 0.5, 1.6, s.ears, y);
                y -= 28.0;
            }
            add_slider(host, "尾羽长度", 6, 0.6, 1.5, s.tail, y);
            y -= 28.0;
            let acc = if s.animal == Animal::Penguin {
                "颈侧金斑颜色"
            } else if s.animal == Animal::Owl {
                "翅膀与羽簇颜色"
            } else {
                "鸡冠与肉垂颜色"
            };
            add_color(host, acc, 6, &s.accessory_color, y);
            y -= 32.0;
        } else {
            add_title(host, "耳型 · 尾型 · 体型", y);
            y -= 26.0;
            add_slider(host, "圆润体型", 3, 0.8, 1.35, s.chub, y);
            y -= 28.0;
            add_slider(host, "头部比例", 4, 0.8, 1.25, s.head, y);
            y -= 28.0;
            add_slider(host, "耳朵比例", 5, 0.5, 1.5, s.ears, y);
            y -= 28.0;
            add_slider(host, "尾巴长度", 6, 0.4, 1.3, s.tail, y);
            y -= 28.0;
            host.addSubview(&label_at("尾型", 8.0, y));
            let tailPop = {
                let p = NSPopUpButton::initWithFrame_pullsDown(NSPopUpButton::alloc(mtm()), rect(70.0, y, 180.0, 24.0), false);
                for a in TailKind::ALL {
                    p.addItemWithTitle(&NSString::from_str(&studio_ux::zh(a.label())));
                }
                unsafe {
                    p.setTarget(Some(target));
                    p.setAction(Some(sel!(pickTail:)));
                }
                let i = TailKind::ALL.iter().position(|k| *k == s.tail_kind).unwrap_or(0);
                p.selectItemAtIndex(i as isize);
                p
            };
            host.addSubview(&tailPop);
            y -= 28.0;
            if s.resolved_tail() != TailKind::Puff {
                add_slider(host, "尾巴蓬松", 7, 0.8, 3.0, s.fluff, y);
                y -= 32.0;
            } else {
                y -= 4.0;
            }
        }

        add_title(host, "背饰 · 头饰", y);
        y -= 26.0;
        host.addSubview(&label_at("背刺/背板/颈盾", 8.0, y));
        let crestPop = {
            let p = NSPopUpButton::initWithFrame_pullsDown(NSPopUpButton::alloc(mtm()), rect(120.0, y, 180.0, 24.0), false);
            for a in Crest::ALL {
                p.addItemWithTitle(&NSString::from_str(&studio_ux::zh(a.label())));
            }
            unsafe {
                p.setTarget(Some(target));
                p.setAction(Some(sel!(pickCrest:)));
            }
            let i = Crest::ALL.iter().position(|k| *k == s.crest).unwrap_or(0);
            p.selectItemAtIndex(i as isize);
            p
        };
        host.addSubview(&crestPop);
        y -= 28.0;
        if s.resolved_crest() != Crest::None && s.accessory == Accessory::None {
            add_color(host, "背饰颜色", 6, &s.accessory_color, y);
            y -= 32.0;
        } else if s.resolved_crest() != Crest::None && s.accessory != Accessory::None {
            let n = note("配饰优先于背饰颜色，所以这里先显示配饰。去掉配饰后可改背饰颜色。");
            n.setFrame(rect(8.0, y - 16.0, 380.0, 28.0));
            host.addSubview(&n);
            y -= 32.0;
        }
        add_title(host, "配饰", y);
        y -= 26.0;
        host.addSubview(&label_at("穿戴", 8.0, y));
        let accPop = {
            let p = NSPopUpButton::initWithFrame_pullsDown(NSPopUpButton::alloc(mtm()), rect(70.0, y, 180.0, 24.0), false);
            for a in Accessory::ALL {
                p.addItemWithTitle(&NSString::from_str(&studio_ux::zh(a.label())));
            }
            unsafe {
                p.setTarget(Some(target));
                p.setAction(Some(sel!(pickAcc:)));
            }
            let i = Accessory::ALL.iter().position(|k| *k == s.accessory).unwrap_or(0);
            p.selectItemAtIndex(i as isize);
            p
        };
        host.addSubview(&accPop);
        y -= 28.0;
        if s.accessory != Accessory::None {
            add_color(host, "配饰颜色", 6, &s.accessory_color, y);
            y -= 32.0;
        }
        host.addSubview(&label_at("能力", 8.0, y));
        let powerPop = {
            let p = NSPopUpButton::initWithFrame_pullsDown(NSPopUpButton::alloc(mtm()), rect(70.0, y, 180.0, 24.0), false);
            for a in Power::ALL {
                p.addItemWithTitle(&NSString::from_str(&studio_ux::zh(a.label())));
            }
            unsafe {
                p.setTarget(Some(target));
                p.setAction(Some(sel!(pickPower:)));
            }
            let i = Power::ALL.iter().position(|k| *k == s.hero).unwrap_or(0);
            p.selectItemAtIndex(i as isize);
            p
        };
        host.addSubview(&powerPop);
        y -= 28.0;

        // M6: species trait chips derived from the declarative species
        // profile (not hardcoded per species), and the declared kernel genome
        // parameters for the current species.
        let profile = content::profile_for(s.animal);
        add_title(host, "物种特征", y);
        y -= 26.0;
        let mut traits: Vec<String> = vec![
            studio_ux::aspect_zh(profile.aspect).to_string(),
            studio_ux::gait_zh(profile.gait).to_string(),
            studio_ux::ears_zh(profile.ears).to_string(),
            studio_ux::zh(profile.tail.label()).to_string(),
            studio_ux::zh(profile.pattern.label()).to_string(),
        ];
        for e in content::EXTRA_ALL {
            if profile.has_extra(e) {
                traits.push(studio_ux::extra_zh(e).to_string());
            }
        }
        let mut chip_x = 8.0;
        for t in traits.iter().take(16) {
            let w = chip_width(t);
            let chip = label(t, 11.0, TG::secondary(), false);
            tag_view(&chip, "tg-chip");
            chip.setWantsLayer(true);
            if let Some(layer) = chip.layer() {
                layer.setCornerRadius(9.0);
                layer.setBackgroundColor(Some(&rgb(TG::bgOver()).CGColor()));
            }
            chip.setFrame(rect(chip_x, y, w, 20.0));
            host.addSubview(&chip);
            chip_x += w + 6.0;
        }
        y -= 28.0;

        let genome_params = registry::lookup(s.animal)
            .map(|d| d.morphology.genome)
            .unwrap_or(&[]);
        if !genome_params.is_empty() {
            add_title(host, &format!("内核基因组 · {} 项", genome_params.len()), y);
            y -= 26.0;
            for (i, p) in genome_params.iter().enumerate() {
                let v = s.genome_value(p.name, p.default).clamp(p.min, p.max);
                add_slider(host, p.name, 100 + i as isize, p.min as f64, p.max as f64, v, y);
                y -= 28.0;
            }
        }
        let _ = y;
        compact_host(host, host.frame().size.width.max(280.0));
    }
}

fn popup(items: &[&str], tag_action: Sel, target: &AnyObject) -> Retained<NSPopUpButton> {
    let p = NSPopUpButton::initWithFrame_pullsDown(
        NSPopUpButton::alloc(mtm()),
        rect(0.0, 0.0, 180.0, 24.0),
        false,
    );
    for t in items {
        p.addItemWithTitle(&NSString::from_str(t));
    }
    unsafe {
        p.setTarget(Some(target));
        p.setAction(Some(tag_action));
    }
    p
}

fn color_well(tag: isize, target: &AnyObject) -> Retained<NSColorWell> {
    let w = NSColorWell::colorWellWithStyle(NSColorWellStyle::Minimal, mtm());
    w.setFrame(rect(0.0, 0.0, 44.0, 24.0));
    unsafe {
        w.setTarget(Some(target));
        w.setAction(Some(sel!(styleColor:)));
    }
    w.setTag(tag);
    w.setToolTip(Some(&NSString::from_str("点按改色。按住 Option 再点色块，可从屏幕吸取颜色。")));
    w
}

/// Opens the control centre window.
pub fn open_control_center(model: ModelRef, overlay: Rc<Overlay>) -> Retained<NSWindow> {
    let marker = mtm();
    model.borrow_mut().applyAppearance();
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(marker),
            cgrect(0.0, 0.0, 1100.0, 760.0),
            NSWindowStyleMask::Titled
                | NSWindowStyleMask::Closable
                | NSWindowStyleMask::Miniaturizable
                | NSWindowStyleMask::Resizable,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    window.setTitle(&NSString::from_str("喵趣光标 · CatCursor 控制中心"));
    window.setMinSize(NSSize::new(980.0, 700.0));
    unsafe { window.setReleasedWhenClosed(false) };
    window.setBackgroundColor(Some(&TG::nsBgColor()));
    window.setAcceptsMouseMovedEvents(true);
    let _ = window.setFrameAutosaveName(&NSString::from_str("CatCursorStudio"));
    let saved = unsafe {
        objc2_foundation::NSUserDefaults::standardUserDefaults()
            .stringForKey(&NSString::from_str("NSWindow Frame CatCursorStudio"))
    };
    if saved.is_none() {
        window.center();
    }

    let state = Rc::new(RefCell::new(StudioState::default()));
    if !studio_ux::tool_mode() {
        let mem = studio_ux::UiMemory::load();
        let mut st = state.borrow_mut();
        let (tab, sub) = studio_ux::opening_place(model.borrow().loginError.is_some(), model.borrow().hidePointer, &mem);
        st.tab = tab;
        st.subTab = sub;
        st.pendingScroll = Some(mem.scroll);
        st.filter = mem.filter;
        st.group = match mem.filter {
            GalleryFilter::Group(g) => Some(g),
            _ => None,
        };
        st.search = mem.search.clone();
        st.appliedSearch = mem.search;
        st.sheetCols = mem.sheet_cols;
        st.sheetKeys = mem.sheet_keys;
        st.perchOpen = mem.perch_open;
    }
    let root = NSView::initWithFrame(NSView::alloc(marker), rect(0.0, 0.0, 1100.0, 760.0));
    root.setWantsLayer(true);
    tag_view(&root, "tg-bg");
    if let Some(layer) = root.layer() {
        layer.setBackgroundColor(Some(&TG::nsBgColor().CGColor()));
    }

    let sandbox = {
        let cat = CatView::new(cgrect(0.0, 0.0, 100.0, 90.0));
        let mut follower = Follower::new();
        follower.jump(CGPoint::new(280.0, 160.0));
        let this = SandboxHost::alloc(marker).set_ivars(SandboxIvars {
            model: model.clone(),
            state: state.clone(),
            cat,
            follower: RefCell::new(follower),
            last: Cell::new(0.0),
            pointer: Cell::new((220.0, 150.0)),
            manualUntil: Cell::new(0.0),
            lastTrigger: Cell::new(0),
            lastYarn: Cell::new(0),
            yarnPos: Cell::new((180.0, 140.0)),
            yarnVel: Cell::new((0.0, 0.0)),
            yarnSpin: Cell::new(0.0),
            yarnGrabbed: Cell::new(false),
            placed: Cell::new(false),
            perchDemoUntil: Cell::new(0.0),
            link: RefCell::new(None),
        });
        let this: Retained<SandboxHost> = unsafe { msg_send![super(this), initWithFrame: rect(0.0, 0.0, 800.0, 310.0)] };
        this.setWantsLayer(true);
        this.setClipsToBounds(true);
        if let Some(layer) = this.layer() {
            layer.setCornerRadius(TG::radius);
            layer.setMasksToBounds(true);
        }
        this.addSubview(&this.ivars().cat.view());
        let link = start_link(&this, &this);
        *this.ivars().link.borrow_mut() = Some(link);
        this
    };

    let stage = {
        let cat = CatView::new(cgrect(0.0, 0.0, 420.0, 380.0));
        let this = StageHost::alloc(marker).set_ivars(StageIvars {
            model: model.clone(),
            state: state.clone(),
            cat,
            anim: RefCell::new(Animator::new()),
            last: Cell::new(0.0),
            link: RefCell::new(None),
        });
        let this: Retained<StageHost> = unsafe { msg_send![super(this), initWithFrame: rect(0.0, 0.0, 420.0, 280.0)] };
        this.setWantsLayer(true);
        tag_view(&this, "tg-stage");
        if let Some(layer) = this.layer() {
            layer.setBackgroundColor(Some(&TG::nsStageColor().CGColor()));
            layer.setCornerRadius(TG::radius);
            layer.setMasksToBounds(true);
        }
        this.addSubview(&this.ivars().cat.view());
        let link = start_link(&this, &this);
        *this.ivars().link.borrow_mut() = Some(link);
        this
    };

    let mech = {
        let cat = CatView::new(cgrect(0.0, 0.0, 440.0, 400.0));
        let this = MechHost::alloc(marker).set_ivars(MechIvars {
            model: model.clone(),
            state: state.clone(),
            cat,
            anim: RefCell::new(Animator::new()),
            last: Cell::new(0.0),
            playingT: Cell::new(0.0),
            lastAct: Cell::new(Act::Walk),
            lastFrame: Cell::new(0),
            wasPlaying: Cell::new(false),
            lastPublish: Cell::new(0.0),
            link: RefCell::new(None),
            frameLabel: RefCell::new(None),
            frameSlider: RefCell::new(None),
        });
        let this: Retained<MechHost> = unsafe { msg_send![super(this), initWithFrame: rect(0.0, 0.0, 440.0, 320.0)] };
        this.setWantsLayer(true);
        tag_view(&this, "tg-stage");
        if let Some(layer) = this.layer() {
            layer.setBackgroundColor(Some(&TG::nsStageColor().CGColor()));
            layer.setCornerRadius(TG::radius);
            layer.setMasksToBounds(true);
        }
        this.addSubview(&this.ivars().cat.view());
        let link = start_link(&this, &this);
        *this.ivars().link.borrow_mut() = Some(link);
        this
    };

    // Placeholder hub fields filled after views exist.
    let dummy_label = label("", 13.0, TG::text(), false);
    let dummy_btn = pill("", 0, dummy_label.as_ref() as &AnyObject, sel!(pickTab:));
    let dummy_slider = NSSlider::initWithFrame(NSSlider::alloc(marker), rect(0.0, 0.0, 10.0, 10.0));
    let dummy_sw = NSSwitch::initWithFrame(NSSwitch::alloc(marker), rect(0.0, 0.0, 10.0, 10.0));
    let dummy_field = field("");
    let dummy_view = NSView::initWithFrame(NSView::alloc(marker), rect(0.0, 0.0, 10.0, 10.0));
    let dummy_scroll = NSScrollView::initWithFrame(NSScrollView::alloc(marker), rect(0.0, 0.0, 10.0, 10.0));
    let dummy_target = NSObject::new();
    let target = dummy_target.as_ref() as &AnyObject;
    let _ = (dummy_label, dummy_btn, dummy_slider, dummy_sw, dummy_field, dummy_view, dummy_scroll);

    // Sidebar
    let sidebar = NSView::initWithFrame(NSView::alloc(marker), rect(0.0, 0.0, 196.0, 760.0));
    let title = label("喵趣光标", 14.0, TG::text(), true);
    title.setFrame(rect(61.0, 716.0, 120.0, 20.0));
    let headerName = label(&model.borrow().current.short_name(), 11.0, TG::secondary(), false);
    headerName.setMaximumNumberOfLines(1);
    headerName.setUsesSingleLineMode(true);
    headerName.setFrame(rect(61.0, 698.0, 120.0, 16.0));
    let thumb = NSImageView_placeholder(&model.borrow().current);
    thumb.setFrame(rect(15.0, 700.0, 36.0, 36.0));
    sidebar.addSubview(&thumb);
    sidebar.addSubview(&title);
    sidebar.addSubview(&headerName);

    let hairline = NSView::initWithFrame(NSView::alloc(marker), rect(15.0, 688.0, 166.0, 1.0));
    hairline.setWantsLayer(true);
    tag_view(&hairline, "tg-separator");
    if let Some(layer) = hairline.layer() {
        layer.setBackgroundColor(Some(&rgb(TG::separator()).CGColor()));
    }
    sidebar.addSubview(&hairline);
    let pages_meta = [
        ("游乐场", "Playground", "cat", 0),
        ("捏脸工坊", "Make Your Own", "wand.and.stars", 1),
        ("骨骼与机制", "Mechanism", "point.3.connected.trianglepath.dotted", 2),
        ("帧动画表", "Sprite Sheet", "square.grid.2x2", 3),
    ];
    let mut sidebarButtons = Vec::new();
    for (i, (name, sub, symbol, tag)) in pages_meta.iter().enumerate() {
        let title = if sub.is_empty() { name.to_string() } else { format!("{}\n{}", name, sub) };
        let b = pill(&title, *tag, target, sel!(pickTab:));
        b.setFrame(rect(8.0, 636.0 - i as f64 * 48.0, 180.0, 44.0));
        if let Some(img) = NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str(symbol),
            Some(&NSString::from_str(name)),
        ) {
            img.setTemplate(true);
            b.setImage(Some(&img));
            b.setImagePosition(objc2_app_kit::NSCellImagePosition::ImageOnly);
        }
        if let Some(pill) = b.downcast_ref::<PillButton>() {
            pill.ivars().nav.set(true);
        }
        tag_view(&b, "tg-nav");
        sidebar.addSubview(&b);
        sidebarButtons.push(b);
    }
    let appearanceLabel = label("外观", 12.0, TG::secondary(), false);
    appearanceLabel.setFrame(rect(15.0, 18.0, 40.0, 18.0));
    sidebar.addSubview(&appearanceLabel);
    let appearance = popup(&["浅色", "深色", "跟随系统"], sel!(pickAppearance:), target);
    appearance.setFrame(rect(56.0, 14.0, 108.0, 24.0));
    sidebar.addSubview(&appearance);
    root.addSubview(&sidebar);

    // Pages
    let play = NSView::initWithFrame(NSView::alloc(marker), rect(196.0, 0.0, 904.0, 760.0));
    let playTitle = label("看宠物", 16.0, TG::text(), true);
    playTitle.setFrame(rect(16.0, 720.0, 200.0, 22.0));
    play.addSubview(&playTitle);
    let playSub = label("拖动毛线球或在右侧窗口顶栏悬停体验攀爬。暂停、大小和毛线球也可在菜单栏操作。", 12.0, TG::body(), false);
    playSub.setFrame(rect(16.0, 700.0, 560.0, 16.0));
    play.addSubview(&playSub);
    let playActsTitle = label("动作", 13.0, TG::link(), true);
    playActsTitle.setFrame(rect(16.0, 340.0, 80.0, 18.0));
    play.addSubview(&playActsTitle);
    let playLiveTitle = label("实时桌面控制", 13.0, TG::link(), true);
    playLiveTitle.setFrame(rect(590.0, 340.0, 160.0, 18.0));
    play.addSubview(&playLiveTitle);
    let playEnable = pill("暂停桌面宠物", 0, target, sel!(toggleEnabled:));
    playEnable.setFrame(rect(620.0, 716.0, 130.0, 28.0));
    play.addSubview(&playEnable);
    let playMute = pill("静音", 0, target, sel!(toggleSounds:));
    playMute.setFrame(rect(758.0, 716.0, 80.0, 28.0));
    play.addSubview(&playMute);
    sandbox.setFrame(rect(16.0, 390.0, 872.0, 310.0));
    play.addSubview(&sandbox);
    let toss = pill("抛沙盒毛线球", 0, target, sel!(tossSandboxYarn:));
    toss.setFrame(rect(26.0, 662.0, 140.0, 26.0));
    play.addSubview(&toss);
    let mut playActButtons = Vec::new();
    for (i, act) in Act::QUICK_BAR.iter().enumerate() {
        let col = (i % 4) as f64;
        let row = (i / 4) as f64;
        let b = pill(act.label(), i as isize, target, sel!(playAct:));
        b.setFrame(rect(16.0 + col * 128.0, 300.0 - row * 40.0, 122.0, 32.0));
        paint_pill(&b, false, false);
        play.addSubview(&b);
        playActButtons.push(b);
    }
    let sizeSlider = slider(40.0, 140.0, 0, target, sel!(sizeChanged:));
    sizeSlider.setFrame(rect(680.0, 300.0, 180.0, 20.0));
    let playSizeCaption = label_at("宠物缩放", 590.0, 300.0);
    play.addSubview(&playSizeCaption);
    play.addSubview(&sizeSlider);
    let playSizeLabel = label("72pt", 12.0, TG::secondary(), false);
    playSizeLabel.setFrame(rect(862.0, 300.0, 40.0, 18.0));
    play.addSubview(&playSizeLabel);
    let volSlider = slider(0.0, 1.0, 0, target, sel!(volChanged:));
    volSlider.setFrame(rect(680.0, 270.0, 180.0, 20.0));
    let playVolCaption = label_at("音效音量", 590.0, 270.0);
    play.addSubview(&playVolCaption);
    play.addSubview(&volSlider);
    let playVolLabel = label("50%", 12.0, TG::secondary(), false);
    playVolLabel.setFrame(rect(862.0, 270.0, 40.0, 18.0));
    play.addSubview(&playVolLabel);
    let (bonesRow, bonesSw) = switch_row("显示骨骼", 0, target, sel!(toggleBones:));
    bonesRow.setFrame(rect(590.0, 230.0, 290.0, 24.0));
    play.addSubview(&bonesRow);
    let (perchRow, perchSw) = switch_row("窗口顶栏攀爬", 0, target, sel!(togglePerch:));
    perchRow.setFrame(rect(590.0, 200.0, 290.0, 24.0));
    play.addSubview(&perchRow);
    let yarnDesk = pill("抛桌面毛线球", 0, target, sel!(toggleDeskYarn:));
    yarnDesk.setFrame(rect(590.0, 160.0, 160.0, 28.0));
    play.addSubview(&yarnDesk);

    let workshop = NSView::initWithFrame(NSView::alloc(marker), rect(196.0, 0.0, 904.0, 760.0));
    stage.setFrame(rect(16.0, 430.0, 420.0, 300.0));
    workshop.addSubview(&stage);
    let bonesBtn = pill("预览骨骼：开", 0, target, sel!(toggleWorkshopBones:));
    bonesBtn.setFrame(rect(300.0, 400.0, 100.0, 26.0));
    workshop.addSubview(&bonesBtn);
    let mut workshopActButtons = Vec::new();
    for (i, act) in Act::QUICK_BAR.iter().enumerate() {
        let b = pill(act.shortLabel(), i as isize, target, sel!(workshopAct:));
        b.setFrame(rect(16.0 + (i % 6) as f64 * 70.0, 360.0 - (i / 6) as f64 * 30.0, 66.0, 26.0));
        workshop.addSubview(&b);
        workshopActButtons.push(b);
    }
    for (i, act) in Act::FEATURED.iter().enumerate() {
        if Act::QUICK_BAR.contains(act) {
            continue;
        }
        let b = pill(act.shortLabel(), i as isize, target, sel!(workshopFeatured:));
        b.setHidden(true);
        workshop.addSubview(&b);
        workshopActButtons.push(b);
    }
    let mut reactionButtons = Vec::new();
    for i in 0..4 {
        let b = pill("反应预览", i as isize, target, sel!(workshopReaction:));
        b.setHidden(true);
        workshop.addSubview(&b);
        reactionButtons.push(b);
    }
    let rotateHint = label("拖拽旋转朝向", 11.0, TG::secondary(), false);
    rotateHint.setFrame(rect(16.0, 400.0, 120.0, 16.0));
    workshop.addSubview(&rotateHint);
    let styleTab = pill("捏脸外观", 0, target, sel!(pickSub:));
    styleTab.setFrame(rect(460.0, 716.0, 160.0, 26.0));
    workshop.addSubview(&styleTab);
    let cursorTab = pill("光标行为", 1, target, sel!(pickSub:));
    cursorTab.setFrame(rect(628.0, 716.0, 160.0, 26.0));
    workshop.addSubview(&cursorTab);

    let styleScroll = NSScrollView::initWithFrame(NSScrollView::alloc(marker), rect(450.0, 300.0, 430.0, 400.0));
    styleScroll.setHasVerticalScroller(true);
    styleScroll.setAutohidesScrollers(false);
    styleScroll.setScrollerStyle(objc2_app_kit::NSScrollerStyle::Legacy);
    let styleDoc = NSView::initWithFrame(NSView::alloc(marker), rect(0.0, 0.0, 410.0, 1180.0));
    let nameField = field("角色名");
    nameField.setFrame(rect(70.0, 1136.0, 200.0, crate::theme::fieldHeight));
    nameField.setUsesSingleLineMode(true);
    if let Some(cell) = nameField.cell() {
        cell.setLineBreakMode(objc2_app_kit::NSLineBreakMode::ByTruncatingTail);
    }
    unsafe {
        nameField.setTarget(Some(target));
        nameField.setAction(Some(sel!(nameChanged:)));
    }
    styleDoc.addSubview(&label_at("名称", 8.0, 1142.0));
    styleDoc.addSubview(&nameField);
    let animalPop = popup(
        &Animal::ALL.iter().map(|a| a.label()).collect::<Vec<_>>().iter().map(|s| s.as_str()).collect::<Vec<_>>(),
        sel!(pickAnimal:),
        target,
    );
    // The labels are owned; rebuild popup with owned strings.
    let animalPop = {
        let p = NSPopUpButton::initWithFrame_pullsDown(NSPopUpButton::alloc(marker), rect(70.0, 1108.0, 220.0, 24.0), false);
        for a in studio_ux::animals_by_group() {
            p.addItemWithTitle(&NSString::from_str(&studio_ux::animal_zh(a)));
        }
        unsafe { p.setTarget(Some(target)); p.setAction(Some(sel!(pickAnimal:))); }
        p
    };
    let _ = animalPop;
    styleDoc.addSubview(&label_at("物种", 8.0, 1110.0));
    styleDoc.addSubview(&animalPop);
    let animalFilter = field("输入猫、狗、鱼…");
    animalFilter.setFrame(rect(70.0, 1080.0, 220.0, crate::theme::fieldHeight));
    styleDoc.addSubview(&animalFilter);
    let builtinNote = note("这是内置角色。改名称或外观会创建你的专属副本，原角色保持不变。");
    builtinNote.setFrame(rect(8.0, 1072.0, 390.0, 52.0));
    styleDoc.addSubview(&builtinNote);
    let pictureRow = NSView::initWithFrame(NSView::alloc(marker), rect(0.0, 1020.0, 400.0, 116.0));
    let emojiField = field("🐸");
    emojiField.setFrame(rect(70.0, 18.0, 60.0, crate::theme::fieldHeight));
    unsafe { emojiField.setTarget(Some(target)); emojiField.setAction(Some(sel!(emojiChanged:))); }
    pictureRow.addSubview(&label_at("Emoji", 8.0, 22.0));
    pictureRow.addSubview(&emojiField);
    let emojiBtn = pill("打开表情面板", 0, target, sel!(openEmoji:));
    emojiBtn.setFrame(rect(140.0, 20.0, 120.0, 24.0));
    pictureRow.addSubview(&emojiBtn);
    let picBtn = pill("导入自定义图片…", 0, target, sel!(importPicture:));
    picBtn.setFrame(rect(8.0, 48.0, 150.0, 24.0));
    pictureRow.addSubview(&picBtn);
    let onekoBtn = pill("导入 8×4 精灵表…", 0, target, sel!(importOneko:));
    onekoBtn.setFrame(rect(164.0, 48.0, 160.0, 24.0));
    pictureRow.addSubview(&onekoBtn);
    let imageError = label("", 11.0, TG::danger(), false);
    imageError.setFrame(rect(8.0, 0.0, 280.0, 16.0));
    imageError.setHidden(true);
    tag_view(&imageError, "tg-image-error");
    pictureRow.addSubview(&imageError);
    let stickerNote = note("贴纸会复制到「资源库/Application Support/Cat Cursor」，不会写回原图。");
    stickerNote.setFrame(rect(8.0, 84.0, 380.0, 16.0));
    pictureRow.addSubview(&stickerNote);
    styleDoc.addSubview(&pictureRow);
    let styleDynamic = NSView::initWithFrame(NSView::alloc(marker), rect(0.0, 40.0, 400.0, 980.0));
    styleDoc.addSubview(&styleDynamic);
    let wordField = field("MEOW!");
    wordField.setFrame(rect(90.0, 6.0, 160.0, crate::theme::fieldHeight));
    unsafe { wordField.setTarget(Some(target)); wordField.setAction(Some(sel!(wordChanged:))); }
    styleDoc.addSubview(&label_at("叫声气泡", 8.0, 10.0));
    styleDoc.addSubview(&wordField);
    styleScroll.setDocumentView(Some(&styleDoc));
    scroll_doc_to_top(&styleScroll);
    workshop.addSubview(&styleScroll);

    let cursorScroll = NSScrollView::initWithFrame(NSScrollView::alloc(marker), rect(450.0, 300.0, 430.0, 400.0));
    cursorScroll.setHasVerticalScroller(true);
    cursorScroll.setAutohidesScrollers(false);
    cursorScroll.setScrollerStyle(objc2_app_kit::NSScrollerStyle::Legacy);
    let cursorDoc = NSView::initWithFrame(NSView::alloc(marker), rect(0.0, 0.0, 410.0, 1040.0));
    let mut pointerSizeSlider = NSSlider::initWithFrame(NSSlider::alloc(marker), rect(0.0, 0.0, 10.0, 10.0));
    let mut pointerSpeedSlider = NSSlider::initWithFrame(NSSlider::alloc(marker), rect(0.0, 0.0, 10.0, 10.0));
    let mut cursorVolSlider = NSSlider::initWithFrame(NSSlider::alloc(marker), rect(0.0, 0.0, 10.0, 10.0));
    let mut cursorSwitches = Vec::new();
    let mut pointerStepButtons = Vec::new();
    let mut y = 1000.0;
    let petSizeReadout = label("宠物尺寸 · 请在游乐场调节", 13.0, TG::text(), false);
    petSizeReadout.setFrame(rect(8.0, y, 300.0, 18.0));
    cursorDoc.addSubview(&petSizeReadout);
    y -= 28.0;
    for (name, tag, min, max, val) in [
        ("宠物透明度", 2, 0.3, 1.0, model.borrow().opacity),
        ("系统指针大小", 3, SystemPointerSize::minimum() as f64, SystemPointerSize::maximum() as f64, model.borrow().pointerSize as f64),
        ("跟踪速度", 4, SystemPointerSpeed::minimum(), SystemPointerSpeed::maximum(), model.borrow().pointerSpeed),
        ("音量", 5, 0.0, 1.0, model.borrow().soundVolume),
        ("跟随停靠距离", 6, 12.0, 80.0, model.borrow().followGap),
        ("跟随平滑度", 7, 4.0, 24.0, model.borrow().followSmooth),
        ("追逐速度", 8, 200.0, 1400.0, model.borrow().chaseSpeed),
        ("入睡等待", 9, 10.0, 120.0, model.borrow().sleepDelay),
    ] {
        cursorDoc.addSubview(&label_at(name, 8.0, y));
        let sl = slider(min, max, tag, target, sel!(cursorSlider:));
        sl.setFrame(rect(140.0, y, 200.0, 20.0));
        sl.setDoubleValue(val);
        if tag == 3 {
            unsafe { sl.setAction(Some(sel!(cursorSlider:))); }
        }
        cursorDoc.addSubview(&sl);
        if tag == 3 {
            pointerSizeSlider = sl.clone();
        }
        if tag == 4 {
            pointerSpeedSlider = sl.clone();
        }
        if tag == 5 {
            cursorVolSlider = sl.clone();
        }
        y -= 28.0;
    }
    let pointerSizeLabel = label("1.00×", 13.0, TG::link(), false);
    pointerSizeLabel.setFrame(rect(350.0, 884.0, 50.0, 18.0));
    cursorDoc.addSubview(&pointerSizeLabel);
    let pointerSpeedLabel = label("0.0", 13.0, TG::link(), false);
    pointerSpeedLabel.setFrame(rect(350.0, 856.0, 50.0, 18.0));
    cursorDoc.addSubview(&pointerSpeedLabel);
    let sizeNote = note("默认可调 0.5 到 10，会同步到系统指针。跟随系统时只读取当前大小。");
    sizeNote.setFrame(rect(8.0, y - 36.0, 390.0, 48.0));
    cursorDoc.addSubview(&sizeNote);
    y -= 52.0;
    for (i, step) in SystemPointerSize::steps().iter().enumerate() {
        let b = pill(&step.0, i as isize, target, sel!(pointerStep:));
        b.setFrame(rect(8.0 + i as f64 * 100.0, y, 96.0, 24.0));
        cursorDoc.addSubview(&b);
        pointerStepButtons.push(b);
    }
    y -= 32.0;
    for (title, tag) in [
        ("跟随系统指针大小", 1),
        ("使用自定义指针颜色", 2),
        ("由本应用设置移动速度", 3),
        ("隐藏系统默认箭头", 4),
        ("点击位置显示圆点", 5),
        ("打字时自动避让", 6),
        ("空闲时自动打盹睡觉", 7),
        ("窗口顶栏攀爬", 8),
        ("桌面骨骼请在游乐场开关", 9),
        ("启用互动音效", 10),
        ("开机自动启动", 11),
        ("空闲时做小动作", 12),
        ("指针靠近时隐藏宠物", 13),
        ("空闲后隐藏宠物", 14),
        ("全屏应用时收起宠物", 15),
        ("再放出一只宠物", 16),
    ] {
        let (row, sw) = switch_row(title, tag, target, sel!(cursorSwitch:));
        row.setFrame(rect(8.0, y, 300.0, 24.0));
        cursorDoc.addSubview(&row);
        cursorSwitches.push(sw);
        y -= 28.0;
    }
    let fillWell = NSColorWell::colorWellWithStyle(NSColorWellStyle::Minimal, marker);
    fillWell.setFrame(rect(140.0, y, 44.0, 24.0));
    fillWell.setColor(&hex_ns(&model.borrow().pointerFill));
    unsafe { fillWell.setTarget(Some(target)); fillWell.setAction(Some(sel!(pointerColor:))); }
    fillWell.setTag(1);
    cursorDoc.addSubview(&label_at("内部颜色", 8.0, y));
    cursorDoc.addSubview(&fillWell);
    y -= 28.0;
    let outWell = NSColorWell::colorWellWithStyle(NSColorWellStyle::Minimal, marker);
    outWell.setFrame(rect(140.0, y, 44.0, 24.0));
    outWell.setColor(&hex_ns(&model.borrow().pointerOutline));
    unsafe { outWell.setTarget(Some(target)); outWell.setAction(Some(sel!(pointerColor:))); }
    outWell.setTag(2);
    cursorDoc.addSubview(&label_at("边框颜色", 8.0, y));
    cursorDoc.addSubview(&outWell);
    y -= 8.0;
    let colorNote = note("先看这里：指针颜色会改系统辅助功能里的同一项。内部颜色是箭头本身，边框是描边。关闭开关即恢复系统默认。");
    colorNote.setFrame(rect(8.0, y - 40.0, 390.0, 48.0));
    cursorDoc.addSubview(&colorNote);
    y -= 52.0;
    let speedNote = note("先看这里：跟踪速度会改系统鼠标速度，范围 0 到 10。关闭开关则只读取系统当前值。");
    speedNote.setFrame(rect(8.0, y - 28.0, 390.0, 36.0));
    cursorDoc.addSubview(&speedNote);
    y -= 44.0;
    let loginError = label("", 13.0, TG::danger(), false);
    loginError.setFrame(rect(8.0, y, 380.0, 18.0));
    loginError.setHidden(true);
    cursorDoc.addSubview(&loginError);
    y -= 24.0;
    cursorDoc.addSubview(&label_at("宠物名字", 8.0, y));
    let petNameField = field("给当前宠物起名");
    petNameField.setTag(90);
    petNameField.setFrame(rect(96.0, y, 180.0, 24.0));
    petNameField.setStringValue(&NSString::from_str(&model.borrow().petName));
    cursorDoc.addSubview(&petNameField);
    y -= 28.0;
    cursorDoc.addSubview(&label_at("同伴名字", 8.0, y));
    let extraNameField = field("给同伴起名");
    extraNameField.setTag(94);
    extraNameField.setFrame(rect(96.0, y, 180.0, 24.0));
    extraNameField.setStringValue(&NSString::from_str(&model.borrow().extraPetName));
    cursorDoc.addSubview(&extraNameField);
    y -= 28.0;
    cursorDoc.addSubview(&label_at("界面语言", 8.0, y));
    let languagePop = popup(&["中文", "English", "Français", "日本語", "Español", "自定义"], sel!(pickLanguage:), target);
    languagePop.setTag(91);
    languagePop.setFrame(rect(96.0, y, 160.0, 24.0));
    cursorDoc.addSubview(&languagePop);
    y -= 28.0;
    cursorDoc.addSubview(&label_at("全局快捷键", 8.0, y));
    let hotkeyPop = popup(&["⌃⌥⌘C", "⌃⌥⌘P", "⌃⇧⌘C"], sel!(pickHotkey:), target);
    hotkeyPop.setTag(92);
    hotkeyPop.setFrame(rect(96.0, y, 180.0, 24.0));
    cursorDoc.addSubview(&hotkeyPop);
    y -= 28.0;
    cursorDoc.addSubview(&label_at("同屏宠物上限", 8.0, y));
    let herdPop = popup(&["1", "2", "3", "4"], sel!(pickHerd:), target);
    herdPop.setTag(93);
    herdPop.setFrame(rect(116.0, y, 80.0, 24.0));
    cursorDoc.addSubview(&herdPop);
    y -= 28.0;
    let herdNote = note("同屏超过 2 只时，每多一只都会多画一遍，帧时间会变长。");
    herdNote.setFrame(rect(8.0, y, 380.0, 20.0));
    cursorDoc.addSubview(&herdNote);
    y -= 28.0;
    let hotkeyNote = note(if studio_ux::hotkey_taken() {
        "快捷键已被其他应用占用，请改选另一组，或用菜单栏暂停。"
    } else {
        "快捷键可全局快速暂停或恢复桌面宠物。空格暂停，Y 抛玩具，B 开关骨骼。"
    });
    hotkeyNote.setFrame(rect(8.0, y, 380.0, 32.0));
    cursorDoc.addSubview(&hotkeyNote);
    y -= 36.0;
    let reset = pill("恢复默认设置", 0, target, sel!(resetDefaults:));
    reset.setFrame(rect(8.0, y, 140.0, 28.0));
    cursorDoc.addSubview(&reset);
    cursorScroll.setDocumentView(Some(&cursorDoc));
    scroll_doc_to_top(&cursorScroll);
    workshop.addSubview(&cursorScroll);

    let searchBox = NSView::initWithFrame(NSView::alloc(marker), rect(16.0, 256.0, 280.0, crate::theme::fieldHeight));
    searchBox.setWantsLayer(true);
    tag_view(&searchBox, "tg-search");
    if let Some(layer) = searchBox.layer() {
        layer.setCornerRadius(TG::radius);
        layer.setBorderWidth(1.0);
        layer.setBackgroundColor(Some(&TG::nsBgColor().CGColor()));
        layer.setBorderColor(Some(&rgb(TG::separator()).CGColor()));
    }
    if let Some(img) = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str("magnifyingglass"),
        Some(&NSString::from_str("搜索")),
    ) {
        let icon = objc2_app_kit::NSImageView::imageViewWithImage(&img, marker);
        icon.setFrame(rect(6.0, 4.0, 16.0, 16.0));
        searchBox.addSubview(&icon);
    }
    let searchField = field("搜索名称、物种或分组…");
    searchField.setBezeled(false);
    searchField.setDrawsBackground(false);
    searchField.setFrame(rect(26.0, 4.0, 226.0, 22.0));
    unsafe { searchField.setTarget(Some(target)); searchField.setAction(Some(sel!(searchChanged:))); }
    searchBox.addSubview(&searchField);
    let searchClear = pill("", 0, target, sel!(clearSearch:));
    searchClear.setFrame(rect(254.0, 2.0, 22.0, 20.0));
    if let Some(img) = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str("xmark.circle.fill"),
        Some(&NSString::from_str("清除")),
    ) {
        searchClear.setImage(Some(&img));
        searchClear.setImagePosition(objc2_app_kit::NSCellImagePosition::ImageOnly);
    }
    searchClear.setHidden(true);
    searchBox.addSubview(&searchClear);
    workshop.addSubview(&searchBox);
    let randBtn = pill("随机惊喜", 0, target, sel!(randomChar:));
    randBtn.setFrame(rect(310.0, 258.0, 90.0, 24.0));
    randBtn.setToolTip(Some(&NSString::from_str("新建一个随机角色，并切换过去")));
    workshop.addSubview(&randBtn);
    let dupBtn = pill("复制当前角色", 0, target, sel!(dupChar:));
    dupBtn.setFrame(rect(408.0, 258.0, 110.0, 24.0));
    workshop.addSubview(&dupBtn);
    let delBtn = pill("删除", 0, target, sel!(deleteChar:));
    delBtn.setFrame(rect(526.0, 258.0, 70.0, 24.0));
    paint_pill(&delBtn, false, true);
    workshop.addSubview(&delBtn);
    let mut groupButtons = Vec::new();
    let galleryTitle = label(&format!("{} 个角色", builtins().len()), 13.0, TG::link(), true);
    galleryTitle.setFrame(rect(16.0, 286.0, 160.0, 18.0));
    workshop.addSubview(&galleryTitle);
    let groupScroll = NSScrollView::initWithFrame(NSScrollView::alloc(marker), rect(16.0, 220.0, 872.0, 32.0));
    // The chips scroll sideways with the trackpad/wheel, but the scrollbar
    // itself is hidden: it sat across the chip row and clipped it.
    groupScroll.setHasHorizontalScroller(false);
    groupScroll.setHasVerticalScroller(false);
    groupScroll.setAutohidesScrollers(true);
    groupScroll.setScrollerStyle(objc2_app_kit::NSScrollerStyle::Overlay);
    groupScroll.setBorderType(NSBorderType::NoBorder);
    let chipHost = NSView::initWithFrame(NSView::alloc(marker), rect(0.0, 0.0, 1600.0, 32.0));
    groupScroll.setDocumentView(Some(&chipHost));
    workshop.addSubview(&groupScroll);
    let allBtn = pill("全部", -1, target, sel!(pickGroup:));
    allBtn.setFrame(rect(0.0, 4.0, 60.0, 24.0));
    chipHost.addSubview(&allBtn);
    groupButtons.push(allBtn);
    for (title, tag) in [("最近", -2isize), ("收藏", -3), ("自定义", -4)] {
        let b = pill(title, tag, target, sel!(pickGroup:));
        chipHost.addSubview(&b);
        groupButtons.push(b);
    }
    for (i, g) in AnimalGroup::ALL.iter().enumerate() {
        let b = pill(&studio_ux::group_zh(*g), i as isize, target, sel!(pickGroup:));
        chipHost.addSubview(&b);
        groupButtons.push(b);
    }
    let galleryScroll = NSScrollView::initWithFrame(NSScrollView::alloc(marker), rect(16.0, 8.0, 872.0, 148.0));
    galleryScroll.setHasVerticalScroller(true);
    galleryScroll.setAutohidesScrollers(false);
    let galleryHost = NSView::initWithFrame(NSView::alloc(marker), rect(0.0, 0.0, 860.0, 400.0));
    galleryScroll.setDocumentView(Some(&galleryHost));
    workshop.addSubview(&galleryScroll);

    let mechPage = NSView::initWithFrame(NSView::alloc(marker), rect(196.0, 0.0, 904.0, 760.0));
    mech.setFrame(rect(16.0, 280.0, 560.0, 450.0));
    mechPage.addSubview(&mech);
    let mechActLabel = label("走路", 13.0, TG::text(), true);
    mechActLabel.setFrame(rect(24.0, 700.0, 120.0, 18.0));
    mechPage.addSubview(&mechActLabel);
    let boneLegend = label("脊柱  四肢  末梢", 11.0, TG::secondary(), false);
    boneLegend.setFrame(rect(24.0, 292.0, 160.0, 16.0));
    mechPage.addSubview(&boneLegend);
    let frameSlider = slider(0.0, 23.0, 0, target, sel!(mechFrame:));
    frameSlider.setFrame(rect(100.0, 240.0, 300.0, 20.0));
    mechPage.addSubview(&label_at("24 帧进度", 16.0, 240.0));
    mechPage.addSubview(&frameSlider);
    let mechFrameLabel = label("第 1 / 24 帧", 12.0, TG::secondary(), false);
    mechFrameLabel.setFrame(rect(410.0, 240.0, 120.0, 18.0));
    mechPage.addSubview(&mechFrameLabel);
    let prev = pill("上一帧", 0, target, sel!(mechPrev:));
    prev.setFrame(rect(16.0, 200.0, 70.0, 26.0));
    mechPage.addSubview(&prev);
    let playb = pill("播放", 0, target, sel!(mechPlay:));
    playb.setFrame(rect(92.0, 200.0, 70.0, 26.0));
    mechPage.addSubview(&playb);
    let next = pill("下一帧", 0, target, sel!(mechNext:));
    next.setFrame(rect(168.0, 200.0, 70.0, 26.0));
    mechPage.addSubview(&next);
    let mut mechSpeedButtons = Vec::new();
    for (i, name) in ["0.25x", "0.5x", "1x"].iter().enumerate() {
        let b = pill(name, i as isize, target, sel!(mechSpeed:));
        b.setFrame(rect(250.0 + i as f64 * 60.0, 200.0, 54.0, 26.0));
        mechPage.addSubview(&b);
        mechSpeedButtons.push(b);
    }
    let (mechBonesRow, mechBonesSw) = switch_row("预览骨骼", 0, target, sel!(mechBones:));
    mechBonesRow.setFrame(rect(440.0, 200.0, 200.0, 24.0));
    mechPage.addSubview(&mechBonesRow);
    let mut mechActButtons = Vec::new();
    for (i, act) in Act::FEATURED.iter().enumerate() {
        let b = pill(act.shortLabel(), i as isize, target, sel!(mechAct:));
        b.setFrame(rect(600.0 + (i % 2) as f64 * 140.0, 700.0 - (i / 2) as f64 * 30.0, 132.0, 26.0));
        mechPage.addSubview(&b);
        mechActButtons.push(b);
    }
    const COMPASS: [&str; 9] = ["↖", "↑", "↗", "←", "●", "→", "↙", "↓", "↘"];
    let mut mechHeadingButtons = Vec::new();
    for (i, name) in COMPASS.iter().enumerate() {
        let b = pill(name, i as isize, target, sel!(mechHeading:));
        b.setFrame(rect(620.0 + (i % 3) as f64 * 50.0, 140.0 - (i / 3) as f64 * 40.0, 44.0, 34.0));
        mechPage.addSubview(&b);
        mechHeadingButtons.push(b);
    }

    let sheetPage = NSView::initWithFrame(NSView::alloc(marker), rect(196.0, 0.0, 904.0, 760.0));
    let sheetAct = {
        let p = NSPopUpButton::initWithFrame_pullsDown(NSPopUpButton::alloc(marker), rect(16.0, 716.0, 220.0, 24.0), false);
        for a in Act::FEATURED { p.addItemWithTitle(&NSString::from_str(a.shortLabel())); }
        unsafe { p.setTarget(Some(target)); p.setAction(Some(sel!(sheetAct:))); }
        p
    };
    sheetPage.addSubview(&sheetAct);
    let sheetActLabel = label("动作", 12.0, TG::secondary(), false);
    sheetActLabel.setFrame(rect(16.0, 740.0, 40.0, 16.0));
    sheetPage.addSubview(&sheetActLabel);
    let sheetHeading = popup(&["默认左前 (-132°)", "正右 (0°)", "正前 (-90°)", "正左 (180°)", "正后 (90°)"], sel!(sheetHeading:), target);
    sheetHeading.setFrame(rect(250.0, 716.0, 180.0, 24.0));
    sheetPage.addSubview(&sheetHeading);
    let (sheetBonesRow, sheetBonesSw) = switch_row("预览骨骼层", 0, target, sel!(sheetBones:));
    sheetBonesRow.setFrame(rect(450.0, 716.0, 200.0, 24.0));
    sheetPage.addSubview(&sheetBonesRow);
    let exportBtn = pill("导出 24 帧透明 PNG 精灵图", 0, target, sel!(exportSheet:));
    exportBtn.setFrame(rect(660.0, 714.0, 220.0, 28.0));
    paint_pill(&exportBtn, true, false);
    sheetPage.addSubview(&exportBtn);
    let sheetNotice = label("点任意帧可跳到机制页同一帧。骨骼请到机制页开关。", 12.0, TG::body(), false);
    sheetNotice.setFrame(rect(16.0, 688.0, 860.0, 18.0));
    sheetPage.addSubview(&sheetNotice);
    let sheetScroll = NSScrollView::initWithFrame(NSScrollView::alloc(marker), rect(16.0, 16.0, 872.0, 660.0));
    sheetScroll.setHasVerticalScroller(true);
    sheetScroll.setAutohidesScrollers(false);
    let sheetHost = NSView::initWithFrame(NSView::alloc(marker), rect(0.0, 0.0, 860.0, 440.0));
    sheetScroll.setDocumentView(Some(&sheetHost));
    sheetPage.addSubview(&sheetScroll);

    let status = label("", 11.0, TG::secondary(), false);
    status.setMaximumNumberOfLines(2);
    sidebar.addSubview(&status);
    let toast = label("", 12.0, TG::link(), false);
    toast.setHidden(true);
    root.addSubview(&toast);
    let hideBanner = label("", 12.0, TG::danger(), false);
    hideBanner.setHidden(true);
    hideBanner.setUsesSingleLineMode(false);
    if let Some(cell) = hideBanner.cell() {
        cell.setWraps(true);
    }
    root.addSubview(&hideBanner);
    let undoBtn = pill("撤销", 0, target, sel!(undoDelete:));
    undoBtn.setHidden(true);
    workshop.addSubview(&undoBtn);
    let favBtn = pill("收藏", 0, target, sel!(toggleFav:));
    workshop.addSubview(&favBtn);
    let compareBtn = pill("对照", 0, target, sel!(toggleCompare:));
    workshop.addSubview(&compareBtn);
    let headingLabel = label("朝向", 11.0, TG::secondary(), false);
    workshop.addSubview(&headingLabel);
    let resetHeading = pill("正面", 0, target, sel!(resetHeading:));
    workshop.addSubview(&resetHeading);
    let moreActs = pill("更多动作", 0, target, sel!(moreActs:));
    workshop.addSubview(&moreActs);
    let nameError = label("", 11.0, TG::danger(), false);
    nameError.setHidden(true);
    workshop.addSubview(&nameError);
    let hiddenReason = label("先打开「隐藏系统默认箭头」，才能显示点击圆点。", 12.0, TG::body(), false);
    hiddenReason.setHidden(true);
    if let Some(doc) = cursorScroll.documentView() {
        doc.addSubview(&hiddenReason);
    }
    let loginHelp = pill("打开登录项设置", 0, target, sel!(openLoginSettings:));
    if let Some(doc) = cursorScroll.documentView() {
        doc.addSubview(&loginHelp);
    }
    let playStatus = label("", 12.0, TG::body(), false);
    play.addSubview(&playStatus);
    let sandboxHint = label("点下方动作会同步到桌面宠物，也可抛沙盒毛线球。", 12.0, TG::body(), false);
    play.addSubview(&sandboxHint);
    let perchToggle = pill("收起攀爬示范", 0, target, sel!(togglePerchDemo:));
    play.addSubview(&perchToggle);
    let mechSearch = field("搜索动作…");
    unsafe {
        mechSearch.setTarget(Some(target));
        mechSearch.setAction(Some(sel!(mechSearchChanged:)));
    }
    mechPage.addSubview(&mechSearch);
    let mechHint = label("骨骼只用于检查动作，可随时关掉。", 12.0, TG::body(), false);
    mechPage.addSubview(&mechHint);
    let headingReadout = label("朝向只影响本页预览", 11.0, TG::secondary(), false);
    mechPage.addSubview(&headingReadout);
    let resetMechHeading = pill("回到默认", 0, target, sel!(resetMechHeading:));
    mechPage.addSubview(&resetMechHeading);
    let speedNote = label("播放中 · 1.00x · 循环播放", 12.0, TG::body(), false);
    mechPage.addSubview(&speedNote);
    let sheetTitle = label("", 13.0, TG::text(), true);
    sheetPage.addSubview(&sheetTitle);
    let sheetCols = popup(&["4 列", "6 列", "8 列"], sel!(sheetDensity:), target);
    sheetCols.selectItemAtIndex(0);
    sheetPage.addSubview(&sheetCols);
    let sheetKeys = pill("只看关键帧", 0, target, sel!(toggleKeyframes:));
    sheetPage.addSubview(&sheetKeys);
    let openFolder = pill("打开文件夹", 0, target, sel!(openExportFolder:));
    openFolder.setHidden(true);
    sheetPage.addSubview(&openFolder);
    let intro = NSView::initWithFrame(NSView::alloc(marker), rect(0.0, 0.0, 420.0, 180.0));
    intro.setWantsLayer(true);
    tag_view(&intro, "tg-bg");
    if let Some(layer) = intro.layer() {
        layer.setBackgroundColor(Some(&TG::nsBgColor().CGColor()));
        layer.setCornerRadius(TG::radius);
        layer.setBorderWidth(1.0);
        layer.setBorderColor(Some(&rgb(TG::separator()).CGColor()));
    }
    let introTitle = label("三步开始", 16.0, TG::text(), true);
    introTitle.setFrame(rect(16.0, 140.0, 200.0, 22.0));
    intro.addSubview(&introTitle);
    let introBody = note("1. 在工坊选一只角色。\n2. 回到游乐场看它在桌面上跑。\n3. 再打开捏脸外观改毛色和动作。");
    introBody.setFrame(rect(16.0, 56.0, 380.0, 76.0));
    intro.addSubview(&introBody);
    let introOk = pill("开始使用", 0, target, sel!(dismissIntro:));
    introOk.setFrame(rect(16.0, 16.0, 100.0, 28.0));
    paint_pill(&introOk, true, false);
    intro.addSubview(&introOk);
    intro.setHidden(!studio_ux::needs_intro());

    play.setHidden(false);
    workshop.setHidden(true);
    mechPage.setHidden(true);
    sheetPage.setHidden(true);
    root.addSubview(&play);
    root.addSubview(&workshop);
    root.addSubview(&mechPage);
    root.addSubview(&sheetPage);
    // Overlays go on after the pages, otherwise the page covers the card and
    // its text shows through the empty parts of the workshop.
    root.addSubview(&toast);
    root.addSubview(&intro);
    for i in 0..4 {
        let b = pill("", i, target, sel!(pickTab:));
        b.setFrame(rect(0.0, 0.0, 0.0, 0.0));
        b.setKeyEquivalent(&NSString::from_str(&format!("{}", i + 1)));
        b.setKeyEquivalentModifierMask(NSEventModifierFlags::Command);
        root.addSubview(&b);
    }
    window.setContentView(Some(&root));

    let hub = Hub::alloc(marker).set_ivars(HubIvars {
        model: model.clone(),
        overlay,
        state,
        window: window.clone(),
        root: root.clone(),
        pages: vec![play, workshop, mechPage, sheetPage],
        sidebarButtons,
        sandbox,
        stage,
        mech,
        headerName,
        headerThumb: thumb,
        playEnable,
        playMute,
        yarnDesk,
        sizeSlider,
        volSlider,
        bonesSw,
        perchSw,
        searchField: searchField.clone(),
        galleryHost,
        sheetHost,
        sheetNotice,
        appearance,
        styleScroll,
        cursorScroll,
        nameField,
        wordField,
        emojiField,
        animalPop,
        styleDoc,
        styleDynamic,
        builtinNote,
        pictureRow,
        deleteBtn: delBtn,
        workshopBones: bonesBtn,
        cursorSwitches,
        pointerSizeSlider,
        pointerSizeLabel,
        pointerSpeedSlider,
        pointerFillWell: fillWell,
        pointerOutlineWell: outWell,
        loginError,
        mechPlay: playb,
        mechFrameLabel,
        mechFrameSlider: frameSlider,
        mechBonesSw,
        sheetBonesSw,
        sheetActPop: sheetAct,
        sheetHeadingPop: sheetHeading,
        groupButtons,
        mechActButtons,
        mechHeadingButtons,
        mechSpeedButtons,
        editorSig: RefCell::new(String::new()),
        filtered: RefCell::new(Vec::new()),
        playSub,
        playSizeLabel,
        playVolLabel,
        pointerSpeedLabel,
        cursorVolSlider,
        workshopActButtons,
        reactionButtons,
        styleTab,
        cursorTab,
        pointerStepButtons,
        searchStamp: Cell::new(0.0),
        galleryScrollKey: RefCell::new(String::new()),
        editorPageKey: RefCell::new(String::new()),
        sheetCache: RefCell::new(Vec::new()),
        sheetNoticeLocked: Cell::new(false),
        sheetGen: Cell::new(0),
        sheetBusy: Cell::new(false),
        sheetOut: Arc::new(Mutex::new(None)),
        exportOut: Arc::new(Mutex::new(None)),
        searchClear: searchClear.clone(),
        sidebar: sidebar.clone(),
        playTitle: playTitle.clone(),
        playActsTitle: playActsTitle.clone(),
        playLiveTitle: playLiveTitle.clone(),
        toss: toss.clone(),
        playActButtons,
        bonesRow: bonesRow.clone(),
        perchRow: perchRow.clone(),
        playSizeCaption: playSizeCaption.clone(),
        playVolCaption: playVolCaption.clone(),
        searchBox: searchBox.clone(),
        randBtn: randBtn.clone(),
        dupBtn: dupBtn.clone(),
        galleryTitle: galleryTitle.clone(),
        galleryScroll: galleryScroll.clone(),
        rotateHint: rotateHint.clone(),
        mechActLabel: mechActLabel.clone(),
        boneLegend: boneLegend.clone(),
        mechPrev: prev.clone(),
        mechNext: next.clone(),
        mechBonesRow: mechBonesRow.clone(),
        sheetActLabel: sheetActLabel.clone(),
        sheetBonesRow: sheetBonesRow.clone(),
        exportBtn: exportBtn.clone(),
        sheetScroll: sheetScroll.clone(),
        hairline: hairline.clone(),
        sideTitle: title.clone(),
        appearanceLabel: appearanceLabel.clone(),
        ux: UxChrome {
            status,
            toast,
            undoBtn,
            favBtn,
            compareBtn,
            headingLabel,
            resetHeading,
            moreActs,
            hideBanner,
            playStatus,
            sandboxHint,
            perchToggle,
            sheetTitle,
            sheetCols,
            sheetKeys,
            openFolder,
            loginHelp,
            mechSearch,
            mechHint,
            headingReadout,
            resetMechHeading,
            speedNote,
            intro,
            nameError,
            hiddenReason,
            groupScroll,
            chipHost,
            exportPath: RefCell::new(String::new()),
            animalFilter: animalFilter.clone(),
            imageError: imageError.clone(),
            petSizeReadout: petSizeReadout.clone(),
        },
    });
    let hub: Retained<Hub> = unsafe { msg_send![super(hub), init] };
    retarget_tree(&root, hub.as_ref() as &AnyObject);
    unsafe {
        searchField.setDelegate(Some(ProtocolObject::from_ref(&*hub)));
        hub.ivars().nameField.setDelegate(Some(ProtocolObject::from_ref(&*hub)));
        hub.ivars().wordField.setDelegate(Some(ProtocolObject::from_ref(&*hub)));
        hub.ivars().emojiField.setDelegate(Some(ProtocolObject::from_ref(&*hub)));
        hub.ivars().ux.animalFilter.setDelegate(Some(ProtocolObject::from_ref(&*hub)));
        if let Some(doc) = hub.ivars().cursorScroll.documentView() {
            if let Some(field) = find_tagged_field(&doc, 90) {
                field.setDelegate(Some(ProtocolObject::from_ref(&*hub)));
            }
            if let Some(field) = find_tagged_field(&doc, 94) {
                field.setDelegate(Some(ProtocolObject::from_ref(&*hub)));
            }
        }
    }
    *hub.ivars().mech.ivars().frameLabel.borrow_mut() = Some(hub.ivars().mechFrameLabel.clone());
    *hub.ivars().mech.ivars().frameSlider.borrow_mut() = Some(hub.ivars().mechFrameSlider.clone());
    if !hub.ivars().state.borrow().appliedSearch.is_empty() {
        let q = hub.ivars().state.borrow().appliedSearch.clone();
        hub.ivars().searchField.setStringValue(&NSString::from_str(&q));
    }
    hub.capture_baseline();
    hub.refresh();
    OPEN_HUB.with(|h| *h.borrow_mut() = Some(hub));
    install_studio_keys();
    window
}

fn install_studio_keys() {
    let block = RcBlock::new(move |e: std::ptr::NonNull<NSEvent>| -> *mut NSEvent {
        let event = unsafe { e.as_ref() };
        let code = event.keyCode();
        OPEN_HUB.with(|h| {
            if let Some(hub) = h.borrow().as_ref() {
                if hub.ivars().window.isKeyWindow() {
                    if let Some(resp) = hub.ivars().window.firstResponder() {
                        let editing: bool = unsafe { msg_send![&*resp, isKindOfClass: objc2::class!(NSTextView)] };
                        if editing {
                            return;
                        }
                    }
                    hub.handle_arrow(code);
                }
            }
        });
        e.as_ptr()
    });
    if let Some(monitor) = unsafe {
        NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &block)
    } {
        std::mem::forget(monitor);
    }
    std::mem::forget(block);
    let mouse = RcBlock::new(move |e: std::ptr::NonNull<NSEvent>| -> *mut NSEvent {
        let event = unsafe { e.as_ref() };
        OPEN_HUB.with(|h| {
            if let Some(hub) = h.borrow().as_ref() {
                if hub.ivars().window.isKeyWindow() {
                    hub.handle_editor_click(event);
                }
            }
        });
        e.as_ptr()
    });
    if let Some(monitor) = unsafe {
        NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::LeftMouseDown, &mouse)
    } {
        std::mem::forget(monitor);
    }
    std::mem::forget(mouse);
}

thread_local! {
    static OPEN_HUB: RefCell<Option<Retained<Hub>>> = const { RefCell::new(None) };
}

/// Repaints the open control centre after the status menu changes the model.
pub fn refresh_open_studio() {
    OPEN_HUB.with(|h| {
        if let Some(hub) = h.borrow().as_ref() {
            // Model setters call `onStyle` while the model is still mutably
            // borrowed, so a live refresh has to wait until that borrow ends.
            if hub.ivars().model.try_borrow().is_ok() {
                hub.refresh();
            } else {
                unsafe {
                    NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                        0.0,
                        hub.as_ref() as &Hub as &AnyObject,
                        sel!(deferredRefresh:),
                        None,
                        false,
                    );
                }
            }
        }
    });
}

/// Writes the current page, filter and search before the window goes away.
pub fn persist_open_studio() {
    OPEN_HUB.with(|h| {
        if let Some(hub) = h.borrow().as_ref() {
            hub.persist_ui();
        }
    });
}

/// Drops the control-centre handle after the window closes.
pub fn forget_open_studio() {
    OPEN_HUB.with(|h| *h.borrow_mut() = None);
}

/// Updates the live system pointer-size reading while the studio is open.
pub fn refresh_pointer_size_label() {
    OPEN_HUB.with(|h| {
        if let Some(hub) = h.borrow().as_ref() {
            if let Ok(m) = hub.ivars().model.try_borrow() {
                if m.followSystemPointer {
                    hub.ivars().pointerSizeLabel.setStringValue(&NSString::from_str(&format!(
                        "{:.2}×",
                        m.systemPointerSize
                    )));
                }
            }
        }
    });
}

/// Opens the workshop and puts the caret in the character search field.
pub fn focus_workshop_search() {
    apply_workshop_search("");
}

/// Opens the workshop, applies a menu search query, and focuses the search field.
pub fn apply_workshop_search(query: &str) {
    OPEN_HUB.with(|h| {
        if let Some(hub) = h.borrow().as_ref() {
            {
                let mut st = hub.ivars().state.borrow_mut();
                st.tab = 1;
                st.subTab = 0;
                if !query.is_empty() {
                    st.search = query.to_string();
                    st.appliedSearch = query.to_string();
                }
            }
            if !query.is_empty() {
                hub.ivars().searchField.setStringValue(&NSString::from_str(query));
            }
            hub.refresh();
            unsafe {
                hub.ivars().window.makeFirstResponder(Some(&*hub.ivars().searchField));
            }
        }
    });
}

/// Shows one control-centre page so a snapshot can inspect that layout.
pub fn show_studio_page(tab: i32, sub: i32) {
    OPEN_HUB.with(|h| {
        if let Some(hub) = h.borrow().as_ref() {
            if std::env::args().any(|a| a == "--snapmin") {
                hub.ivars().window.setFrame_display(rect(80.0, 80.0, 980.0, 700.0), true);
            } else if std::env::args().any(|a| a == "--snapstudio") {
                hub.ivars().window.setFrame_display(rect(80.0, 80.0, 1100.0, 760.0), true);
            }
            hub.ivars().state.borrow_mut().tab = tab.clamp(0, 3);
            hub.ivars().state.borrow_mut().subTab = sub.clamp(0, 1);
            let args: Vec<String> = std::env::args().collect();
            if let Some(i) = args.iter().position(|a| a == "--snapstudio") {
                if let Some(g) = args.get(i + 4).and_then(|s| s.parse::<usize>().ok()) {
                    hub.ivars().state.borrow_mut().group = AnimalGroup::ALL.get(g).copied();
            if let Some(group) = AnimalGroup::ALL.get(g).copied() {
                hub.ivars().state.borrow_mut().filter = GalleryFilter::Group(group);
            }
                }
            }
            hub.refresh();
            hub.layout();
            scroll_doc_to_top(&hub.ivars().styleScroll);
            scroll_doc_to_top(&hub.ivars().cursorScroll);
            scroll_doc_to_top(&hub.ivars().galleryScroll);
        }
    });
}

/// Relayouts the open control centre after the window is resized.
pub fn layout_open_studio() {
    OPEN_HUB.with(|h| {
        if let Some(hub) = h.borrow().as_ref() {
            hub.layout();
            hub.rebuild_gallery();
            hub.rebuild_sheet();
            hub.chain_tab_order();
        }
    });
}

/// Re-applies the palette when the system appearance changes under System.
pub fn follow_system_appearance() {
    OPEN_HUB.with(|h| {
        if let Some(hub) = h.borrow().as_ref() {
            if let Ok(mut m) = hub.ivars().model.try_borrow_mut() {
                if m.forcedAppearance.is_none() && m.appearance == Appearance::System {
                    let dark = m.isDarkAppearance();
                    if dark != TG::isDark() {
                        m.applyAppearance();
                        drop(m);
                        hub.refresh();
                    }
                }
            }
        }
    });
}

fn install_tracking(view: &NSView) {
    for area in view.trackingAreas().to_vec() {
        view.removeTrackingArea(&area);
    }
    let area = unsafe {
        NSTrackingArea::initWithRect_options_owner_userInfo(
            NSTrackingArea::alloc(),
            view.bounds(),
            NSTrackingAreaOptions::ActiveInKeyWindow
                | NSTrackingAreaOptions::MouseMoved
                | NSTrackingAreaOptions::InVisibleRect,
            Some(view as &NSView as &AnyObject),
            None,
        )
    };
    view.addTrackingArea(&area);
}

fn scroll_doc_to_top(scroll: &NSScrollView) {
    let Some(doc) = scroll.documentView() else { return };
    let clip_h = scroll.contentView().bounds().size.height;
    let y = (doc.frame().size.height - clip_h).max(0.0);
    doc.scrollPoint(NSPoint::new(0.0, y));
}

fn clamp_scroll(scroll: &NSScrollView) {
    let Some(doc) = scroll.documentView() else { return };
    let clip = scroll.contentView().bounds();
    let max_y = (doc.frame().size.height - clip.size.height).max(0.0);
    let y = clip.origin.y.clamp(0.0, max_y);
    if (y - clip.origin.y).abs() > 0.5 {
        doc.scrollPoint(NSPoint::new(0.0, y));
    }
}

/// Keep the stacked workshop preview inside the window and leave the editor
/// a scrollable remainder above the gallery.
fn stacked_workshop_layout(top: f64, gallery_block_top: f64, footer_h: f64, editor_min: f64) -> (f64, f64, f64, f64, f64) {
    let gap = 8.0;
    let preview_min = 96.0;
    let preview_max = 132.0;
    let avail = (top - gallery_block_top).max(240.0);
    let preview_h = (avail - footer_h - editor_min - gap).clamp(preview_min, preview_max);
    let stage_h = preview_h.min((top - gallery_block_top - 80.0).max(preview_min));
    let stage_bottom = top - stage_h;
    let ed_top = stage_bottom - footer_h - gap;
    let scroll_bottom = gallery_block_top + gap;
    let scroll_h = (ed_top - 36.0 - scroll_bottom).max(80.0);
    (stage_bottom, stage_h, ed_top, scroll_bottom, scroll_h)
}

fn label_at(text: &str, x: f64, y: f64) -> Retained<NSTextField> {
    let l = label(text, 13.0, TG::text(), false);
    l.setFrame(rect(x, y, 120.0, 18.0));
    l
}

/// Width a chip needs so its title stays on one line.
fn paint_chip_title(b: &NSButton, title: &str) {
    b.setTitle(&NSString::from_str(title));
    let mut parts = title.rsplitn(2, ' ');
    let count = parts.next().unwrap_or("");
    let name = parts.next().unwrap_or(title);
    if count.chars().all(|c| c.is_ascii_digit()) && !name.is_empty() {
        let text = format!("{name}  {count}");
        let attr = NSMutableAttributedString::initWithString(NSMutableAttributedString::alloc(), &NSString::from_str(&text));
        let name_len = name.chars().count();
        let count_start = text.chars().count() - count.chars().count();
        let font = NSFont::systemFontOfSize(12.0);
        unsafe {
            attr.addAttribute_value_range(
                objc2_app_kit::NSFontAttributeName,
                &font,
                NSRange::new(0, text.chars().count()),
            );
            attr.addAttribute_value_range(
                objc2_app_kit::NSForegroundColorAttributeName,
                &rgb(TG::text()),
                NSRange::new(0, name_len),
            );
            attr.addAttribute_value_range(
                objc2_app_kit::NSForegroundColorAttributeName,
                &rgb(TG::secondary()),
                NSRange::new(count_start, count.chars().count()),
            );
        }
        // setTitle would replace the attributed title and flatten the count colour.
        b.setAttributedTitle(&attr);
    }
}

fn focus_tree(view: &NSView) {
    if view.downcast_ref::<NSButton>().is_some()
        || view.downcast_ref::<NSSlider>().is_some()
        || view.downcast_ref::<NSSwitch>().is_some()
        || view.downcast_ref::<NSPopUpButton>().is_some()
        || view.downcast_ref::<NSTextField>().is_some()
    {
        studio_ux::focusable(view);
    }
    for sub in view.subviews().to_vec() {
        focus_tree(&sub);
    }
}

fn chip_width(title: &str) -> f64 {
    let units: f64 = title.chars().map(|c| if c.is_ascii() { 7.0 } else { 13.0 }).sum();
    (units + 14.0).clamp(48.0, 220.0)
}

fn gallery_columns(scroll_w: f64) -> usize {
    ((scroll_w / 108.0).floor() as usize).clamp(4, 12)
}

fn gallery_cell_title(full: &str, cell_w: f64) -> String {
    let max_chars = ((cell_w - 12.0) / 11.0).floor() as usize;
    if full.chars().count() <= max_chars.max(2) {
        return full.to_string();
    }
    let keep = max_chars.saturating_sub(1).max(1);
    let mut cut: String = full.chars().take(keep).collect();
    cut.push('…');
    cut
}

fn push_view(out: &mut Vec<Retained<NSView>>, view: &NSView) {
    out.push(view.retain());
}

fn collect_focusable(view: &NSView, out: &mut Vec<Retained<NSView>>) {
    for sub in view.subviews().to_vec() {
        if sub.isHidden() {
            continue;
        }
        if sub.downcast_ref::<NSButton>().is_some()
            || sub.downcast_ref::<NSSlider>().is_some()
            || sub.downcast_ref::<NSSwitch>().is_some()
            || sub.downcast_ref::<NSPopUpButton>().is_some()
            || sub.downcast_ref::<NSColorWell>().is_some()
            || sub
                .downcast_ref::<NSTextField>()
                .map(|f| f.isEditable())
                .unwrap_or(false)
        {
            out.push(sub.clone());
        }
        collect_focusable(&sub, out);
    }
}

fn fit_switch_row(row: &NSView, width: f64) {
    let h = row.frame().size.height.max(28.0);
    let y = row.frame().origin.y;
    let x = row.frame().origin.x;
    row.setFrame(rect(x, y, width, h));
    for sub in row.subviews().to_vec() {
        if sub.downcast_ref::<NSSwitch>().is_some() {
            sub.setFrame(rect(width - 48.0, 2.0, 40.0, 24.0));
        } else if sub.downcast_ref::<NSTextField>().is_some() {
            sub.setFrame(rect(8.0, 4.0, (width - 60.0).max(40.0), 20.0));
        } else {
            sub.setFrame(rect(8.0, 0.0, (width - 16.0).max(20.0), 1.0));
        }
    }
}

fn clip_view(view: &NSView) {
    view.setClipsToBounds(true);
    view.setWantsLayer(true);
    if let Some(layer) = view.layer() {
        layer.setMasksToBounds(true);
    }
}

/// Places the character canvas inside a preview without cropping the head or feet.
fn fit_canvas(host: &NSView) -> CGRect {
    let b = host.bounds();
    let aspect = canvasW as f64 / canvasH as f64;
    let inset = 2.0;
    let avail_w = (b.size.width - inset * 2.0).max(40.0);
    let avail_h = (b.size.height - inset * 2.0).max(40.0);
    let mut w = avail_w;
    let mut h = w / aspect;
    if h > avail_h {
        h = avail_h;
        w = h * aspect;
    }
    CGRect::new(
        CGPoint::new((b.size.width - w) * 0.5, (b.size.height - h) * 0.5),
        CGSize::new(w, h),
    )
}

fn find_label_prefix(doc: &NSView, prefix: &str) -> Option<Retained<NSTextField>> {
    for sub in doc.subviews().to_vec() {
        if let Some(field) = sub.downcast_ref::<NSTextField>() {
            if field.stringValue().to_string().starts_with(prefix) {
                return Some(field.retain());
            }
        }
    }
    None
}

fn find_label(doc: &NSView, text: &str) -> Option<Retained<NSTextField>> {
    for sub in doc.subviews().to_vec() {
        if let Some(field) = sub.downcast_ref::<NSTextField>() {
            if field.stringValue().to_string() == text {
                return Some(field.retain());
            }
        }
    }
    None
}

fn find_note_prefix(doc: &NSView, prefix: &str) -> Option<Retained<NSTextField>> {
    for sub in doc.subviews().to_vec() {
        if let Some(field) = sub.downcast_ref::<NSTextField>() {
            if field.stringValue().to_string().starts_with(prefix) {
                return Some(field.retain());
            }
        }
    }
    None
}

fn find_role(doc: &NSView, role: &str) -> Option<Retained<NSView>> {
    doc.subviews().to_vec().into_iter().find(|v| view_role(v) == role)
}

fn find_tagged_field(doc: &NSView, tag: isize) -> Option<Retained<NSTextField>> {
    for sub in doc.subviews().to_vec() {
        if let Some(field) = sub.downcast_ref::<NSTextField>() {
            if field.tag() == tag {
                return Some(field.retain());
            }
        }
    }
    None
}

fn find_tagged_popup(doc: &NSView, tag: isize) -> Option<Retained<NSPopUpButton>> {
    for sub in doc.subviews().to_vec() {
        if let Some(pop) = sub.downcast_ref::<NSPopUpButton>() {
            if pop.tag() == tag {
                return Some(pop.retain());
            }
        }
    }
    None
}

fn hotkey_caption(code: isize, mods: isize) -> String {
    let key = if code == 0x23 { "P" } else { "C" };
    let shift = if mods & (1 << 9) != 0 { "⇧" } else { "⌥" };
    format!("⌃{}⌘{}", shift, key)
}

fn find_button(doc: &NSView, title: &str) -> Option<Retained<NSButton>> {
    for sub in doc.subviews().to_vec() {
        if let Some(btn) = sub.downcast_ref::<NSButton>() {
            if btn.title().to_string() == title {
                return Some(btn.retain());
            }
        }
    }
    None
}

fn ensure_section(doc: &NSView, key: &str, title: &str) {
    if find_role(doc, key).is_some() {
        return;
    }
    let t = label(title, 13.0, TG::link(), true);
    tag_view(&t, key);
    doc.addSubview(&t);
}

fn ensure_cursor_val(doc: &NSView, tag: isize) -> Retained<NSTextField> {
    let role = format!("val-{tag}");
    if let Some(view) = find_role(doc, &role) {
        if let Some(field) = view.downcast_ref::<NSTextField>() {
            return field.retain();
        }
    }
    let f = label("", 13.0, TG::link(), false);
    tag_view(&f, &role);
    doc.addSubview(&f);
    f
}

fn set_field_text(field: &NSTextField, text: &str) {
    if field.stringValue().to_string() != text {
        field.setStringValue(&NSString::from_str(text));
    }
}

fn cursor_sliders(doc: &NSView) -> Vec<Retained<NSSlider>> {
    let mut out = Vec::new();
    for sub in doc.subviews().to_vec() {
        if let Some(sl) = sub.downcast_ref::<NSSlider>() {
            out.push(sl.retain());
        }
    }
    out.sort_by_key(|s| s.tag());
    out
}

fn place_named_slider(doc: &NSView, name: &str, slider: &NSSlider, value: Option<&NSTextField>, top: f64, w: f64) {
    let label_w = 120.0;
    if let Some(lab) = find_label(doc, name).or_else(|| find_label_prefix(doc, name)) {
        lab.setFrame(rect(8.0, top - 22.0, label_w, 18.0));
    }
    let right = if value.is_some() { 64.0 } else { 12.0 };
    slider.setFrame(rect(8.0 + label_w, top - 24.0, (w - 16.0 - label_w - right).max(80.0), 20.0));
    if let Some(v) = value {
        v.setFrame(rect(w - 56.0, top - 22.0, 44.0, 18.0));
    }
}

fn place_switch(switches: &[Retained<NSSwitch>], i: usize, top: f64, inner: f64) {
    if let Some(sw) = switches.get(i) {
        if let Some(row) = unsafe { sw.superview() } {
            row.setFrame(rect(8.0, top - 28.0, inner, 28.0));
            fit_switch_row(&row, inner);
        }
    }
}

fn place_color_row(doc: &NSView, name: &str, well: &NSColorWell, top: f64, w: f64) {
    if let Some(lab) = find_label(doc, name) {
        lab.setFrame(rect(8.0, top - 22.0, 120.0, 18.0));
    }
    well.setFrame(rect(w - 52.0, top - 26.0, 44.0, 24.0));
    well.setWantsLayer(true);
    if let Some(layer) = well.layer() {
        layer.setCornerRadius(TG::radiusSmall);
        layer.setBorderWidth(1.0);
        layer.setBorderColor(Some(&rgb(TG::secondary()).CGColor()));
    }
    well.setToolTip(Some(&NSString::from_str("点按改色。按住 Option 再点色块，可从屏幕吸取颜色。")));
}

fn place_step_buttons(buttons: &[Retained<NSButton>], top: f64, inner: f64) -> f64 {
    if buttons.is_empty() {
        return 0.0;
    }
    let gap = 6.0;
    let mut x = 8.0;
    let mut row_top = top;
    let mut rows = 1.0;
    for b in buttons {
        let bw = chip_width(&b.title().to_string()).max(72.0);
        if x > 8.0 && x + bw > 8.0 + inner {
            x = 8.0;
            row_top -= 30.0;
            rows += 1.0;
        }
        b.setFrame(rect(x, row_top - 24.0, bw, 24.0));
        x += bw + gap;
    }
    rows * 30.0 + 4.0
}

fn layout_picture_row(row: &NSView, w: f64) {
    for sub in row.subviews().to_vec() {
        if view_role(&sub) == "tg-image-error" {
            sub.setFrame(rect(8.0, 0.0, (w - 16.0).max(120.0), 16.0));
            continue;
        }
        if let Some(btn) = sub.downcast_ref::<NSButton>() {
            let title = btn.title().to_string();
            if title.contains("表情") {
                btn.setFrame(rect(132.0, 70.0, (w - 144.0).min(140.0).max(96.0), 24.0));
            } else if title.contains("精灵") {
                btn.setFrame(rect(164.0, 22.0, (w - 176.0).clamp(140.0, 180.0), 24.0));
            } else {
                btn.setFrame(rect(8.0, 22.0, 150.0, 24.0));
            }
            continue;
        }
        if let Some(field) = sub.downcast_ref::<NSTextField>() {
            let text = field.stringValue().to_string();
            if text.starts_with("贴纸") {
                field.setFrame(rect(8.0, 96.0, (w - 16.0).max(120.0), 16.0));
            } else if text == "Emoji" {
                field.setFrame(rect(8.0, 74.0, 52.0, 18.0));
            } else {
                field.setFrame(rect(64.0, 70.0, 60.0, 28.0));
            }
        }
    }
}

/// Restacks a style editor block so every row uses the same gap and fills the width.
fn is_chip_group(group: &[Retained<NSView>]) -> bool {
    group.iter().any(|v| view_role(v) == "tg-chip")
}

fn chip_flow(group: &[Retained<NSView>], width: f64) -> (f64, Vec<(f64, f64, f64)>) {
    let avail = (width - 16.0).max(80.0);
    let mut x = 8.0;
    let mut row = 0.0;
    let mut out = Vec::new();
    for v in group {
        let w = v.frame().size.width.clamp(40.0, avail);
        if x > 8.5 && x + w > width - 8.0 + 0.5 {
            x = 8.0;
            row += 1.0;
        }
        out.push((x, row, w));
        x += w + 6.0;
    }
    ((row + 1.0) * 24.0 - 4.0, out)
}

fn compact_host(host: &NSView, width: f64) -> f64 {
    let subs = host.subviews().to_vec();
    if subs.is_empty() {
        let h = 8.0;
        host.setFrame(rect(0.0, host.frame().origin.y, width, h));
        return h;
    }
    let mut items: Vec<(f64, Retained<NSView>)> = subs
        .into_iter()
        .map(|v| (v.frame().origin.y, v))
        .collect();
    items.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut groups: Vec<Vec<Retained<NSView>>> = Vec::new();
    let mut last_y = f64::NAN;
    for (y, view) in items {
        if groups.is_empty() || (last_y - y).abs() > 8.0 {
            groups.push(vec![view]);
            last_y = y;
        } else if let Some(group) = groups.last_mut() {
            group.push(view);
        }
    }
    let pad = 4.0;
    let gap = 8.0;
    let mut content = pad;
    for (i, group) in groups.iter().enumerate() {
        let title = group.iter().any(|v| view_role(v) == "tg-link");
        if i > 0 {
            content += if title { 12.0 } else { gap };
        }
        content += group_height(group, width);
    }
    content += pad;
    host.setFrame(rect(0.0, host.frame().origin.y, width, content));
    let mut top = content - pad;
    for (i, group) in groups.iter().enumerate() {
        let title = group.iter().any(|v| view_role(v) == "tg-link");
        if i > 0 {
            top -= if title { 12.0 } else { gap };
        }
        let gh = group_height(group, width);
        let y = top - gh;
        stretch_style_group(group, width, y, gh);
        top -= gh;
    }
    content
}

fn group_height(group: &[Retained<NSView>], width: f64) -> f64 {
    if is_chip_group(group) {
        return chip_flow(group, width).0.max(20.0);
    }
    if let Some(note) = group.iter().find(|v| view_role(v) == "tg-note") {
        if let Some(field) = note.downcast_ref::<NSTextField>() {
            return wrapped_text_height(field, note.frame().size.width.max(80.0)).max(18.0);
        }
        return 36.0;
    }
    group
        .iter()
        .map(|v| v.frame().size.height)
        .fold(18.0, f64::max)
        .max(24.0)
}

fn stretch_style_group(group: &[Retained<NSView>], width: f64, y: f64, gh: f64) {
    if is_chip_group(group) {
        let (_, pos) = chip_flow(group, width);
        for (view, (x, row, w)) in group.iter().zip(pos.into_iter()) {
            view.setFrame(rect(x, y + gh - 20.0 - row * 24.0, w, 20.0));
        }
        return;
    }
    let popup_x = group.iter().find_map(|v| {
        v.downcast_ref::<NSPopUpButton>().map(|p| p.frame().origin.x.max(70.0))
    });
    for view in group {
        if view_role(view) == "tg-row" {
            view.setFrame(rect(8.0, y, (width - 16.0).max(80.0), gh.max(28.0)));
            fit_switch_row(view, (width - 16.0).max(80.0));
            continue;
        }
        if let Some(slider) = view.downcast_ref::<NSSlider>() {
            slider.setFrame(rect(108.0, y + ((gh - 20.0) * 0.5), (width - 168.0).max(80.0), 20.0));
            continue;
        }
        if let Some(pop) = view.downcast_ref::<NSPopUpButton>() {
            let x = pop.frame().origin.x.max(70.0);
            pop.setFrame(rect(x, y + ((gh - 24.0) * 0.5), (width - x - 8.0).max(80.0), 24.0));
            continue;
        }
        if let Some(well) = view.downcast_ref::<NSColorWell>() {
            well.setFrame(rect(width - 52.0, y + ((gh - 24.0) * 0.5), 44.0, 24.0));
            well.setWantsLayer(true);
            if let Some(layer) = well.layer() {
                layer.setCornerRadius(6.0);
                layer.setBorderWidth(1.0);
                layer.setBorderColor(Some(&rgb(TG::secondary()).CGColor()));
            }
            continue;
        }
        if let Some(field) = view.downcast_ref::<NSTextField>() {
            let role = view_role(view);
            if role == "tg-val" {
                field.setFrame(rect(width - 52.0, y + ((gh - 18.0) * 0.5), 44.0, 18.0));
                continue;
            }
            let has_well = group.iter().any(|v| v.downcast_ref::<NSColorWell>().is_some());
            let fw = if role == "tg-link" || role == "tg-secondary" || role == "tg-note" {
                (width - 16.0).max(80.0)
            } else if has_well {
                (width - 64.0).max(80.0)
            } else if let Some(px) = popup_x {
                (px - 12.0).max(56.0)
            } else {
                108.0
            };
            let fh = if role == "tg-secondary" || role == "tg-note" { gh } else { 18.0 };
            field.setFrame(rect(8.0, y + ((gh - fh) * 0.5), fw, fh));
            continue;
        }
        let f = view.frame();
        view.setFrame(rect(f.origin.x, y, f.size.width, f.size.height));
    }
}

fn NSImageView_placeholder(s: &Style) -> Retained<NSView> {
    let v = NSView::initWithFrame(NSView::alloc(mtm()), rect(0.0, 0.0, 36.0, 36.0));
    v.setWantsLayer(true);
    if let Some(layer) = v.layer() {
        let img = Thumbs::image(s);
        unsafe { layer.setContents(Some(img.as_ref() as &AnyObject)) };
        layer.setCornerRadius(TG::radiusSmall);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::stacked_workshop_layout;

    #[test]
    fn stacked_preview_stays_inside_min_window() {
        let h = 700.0;
        let pad = 16.0;
        let top = h - pad;
        let gallery_h = 140.0;
        let gallery_top = pad + gallery_h + 8.0 + 36.0 + 8.0 + 30.0 + 8.0 + 22.0;
        let footer_h = 98.0;
        let (stage_bottom, stage_h, ed_top, scroll_bottom, scroll_h) =
            stacked_workshop_layout(top, gallery_top + 12.0, footer_h, 232.0);
        assert!(stage_h >= 96.0, "preview too short: {stage_h}");
        assert!(stage_bottom + stage_h <= top + 0.1, "preview climbed off the window");
        assert!(stage_bottom >= gallery_top, "preview overlaps the gallery block");
        assert!(ed_top < stage_bottom, "editor should sit below the preview");
        assert!(scroll_h >= 140.0, "editor too short: {scroll_h}");
        assert!(scroll_bottom >= gallery_top, "editor overlaps the gallery");
    }

    #[test]
    fn stacked_cursor_editor_fits_pointer_slider() {
        let h = 700.0;
        let pad = 16.0;
        let top = h - pad;
        let gallery_h = 120.0;
        let gallery_top = pad + gallery_h + 8.0 + 36.0 + 8.0 + 30.0 + 8.0 + 22.0;
        let footer_h = 98.0;
        let (_stage_bottom, stage_h, _ed_top, _scroll_bottom, scroll_h) =
            stacked_workshop_layout(top, gallery_top + 12.0, footer_h, 232.0);
        assert!(stage_h >= 96.0, "preview too short: {stage_h}");
        assert!(scroll_h >= 170.0, "cursor editor too short for the pointer slider: {scroll_h}");
    }

    #[test]
    fn group_chips_are_narrow_enough_for_the_full_workshop() {
        let titles = [
            "全部",
            "猫咪与萌宠  14",
            "熊猫  2",
            "十二生肖  12",
            "恐龙  4",
            "海洋与极地  11",
            "鸟类  14",
            "农场家畜  8",
            "野生动物  12",
            "爬行小兽  8",
        ];
        let width: f64 = titles.iter().map(|t| super::chip_width(t) + 4.0).sum();
        assert!(width <= 892.0, "chips still overflow the full workshop: {width}");
    }
}

