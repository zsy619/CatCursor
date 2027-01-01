//! Draws one live character. Used by the cursor overlay and by the Control
//! Center previews.
//!
//! Ported from `Sources/CatView.swift`.

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, MainThreadOnly, Message};
use objc2_app_kit::{NSColor, NSView, NSWorkspace};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGBitmapContextCreateImage, CGColorSpace, CGContext, CGImage,
    CGImageAlphaInfo, CGPath,
};
use objc2_foundation::{MainThreadMarker, NSObjectProtocol, NSPoint, NSString};
use objc2_metal::MTLPixelFormat;
use objc2_quartz_core::{
    CALayer, CAMetalLayer, CAShapeLayer, CATransaction, CATransform3DMakeRotation, CATransform3DScale,
};

use crate::math::*;
use crate::pose::{Act, Animator};
use crate::renderer::Renderer;
use crate::rig::{buildRig, canvasH, canvasW, originU};
use crate::safety::Safety;
use crate::still::{configure_anim, Sticker};
use crate::style::{Animal, Style};

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    struct CatViewHost;

    unsafe impl NSObjectProtocol for CatViewHost {}

    impl CatViewHost {
        #[unsafe(method_id(hitTest:))]
        fn hitTest(&self, _point: NSPoint) -> Option<Retained<NSView>> {
            None
        }
    }
);

/// Stops Core Animation from fading a layer every time its contents change.
fn disable_layer_actions(layer: &CALayer) {
    unsafe {
        let null = objc2_foundation::NSNull::null();
        let keys = [
            NSString::from_str("contents"),
            NSString::from_str("bounds"),
            NSString::from_str("position"),
            NSString::from_str("transform"),
            NSString::from_str("hidden"),
            NSString::from_str("path"),
        ];
        let values = [null.clone(), null.clone(), null.clone(), null.clone(), null.clone(), null];
        let key_refs: Vec<&NSString> = keys.iter().map(|k| &**k).collect();
        let value_refs: Vec<&AnyObject> = values.iter().map(|v| v.as_ref() as &AnyObject).collect();
        let dict = objc2_foundation::NSDictionary::from_slices(&key_refs, &value_refs);
        let _: () = msg_send![layer, setActions: &*dict];
    }
}

/// One live character on screen.
pub struct CatView {
    view: Retained<CatViewHost>,
    metal: Retained<CAMetalLayer>,
    sticker: Retained<CALayer>,
    stickerShadow: Retained<CAShapeLayer>,
    fx: Retained<CALayer>,
    fxShown: Cell<bool>,
    powers: RefCell<crate::powers::Powers>,
    lastTime: Cell<f32>,
    drift: Cell<(f64, f64)>,
    cue: Cell<Option<Act>>,
    localPowers: Cell<bool>,
    lastPaw: Cell<(f64, f64)>,
}

impl CatView {
    /// Builds a character view of the given size.
    pub fn new(frame: CGRect) -> CatView {
        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        let view: Retained<CatViewHost> = unsafe {
            let alloc = CatViewHost::alloc(mtm);
            msg_send![alloc, initWithFrame: frame]
        };
        view.setWantsLayer(true);

        let metal = CAMetalLayer::layer();
        if let Some(device) = Renderer::shared().device() {
            metal.setDevice(Some(device));
        }
        metal.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
        metal.setOpaque(false);
        metal.setFramebufferOnly(true);
        metal.setMaximumDrawableCount(3);
        metal.setAllowsNextDrawableTimeout(true);
        if let Some(space) = CGColorSpace::with_name(Some(unsafe {
            objc2_core_graphics::kCGColorSpaceSRGB
        })) {
            metal.setColorspace(Some(&space));
        }

        let sticker = CALayer::layer();
        let stickerShadow = CAShapeLayer::layer();
        stickerShadow.setFillColor(Some(&NSColor::colorWithWhite_alpha(0.0, 0.13).CGColor()));
        let fx = CALayer::layer();
        disable_layer_actions(&metal);
        disable_layer_actions(&stickerShadow);
        disable_layer_actions(&sticker);
        disable_layer_actions(&fx);

        if let Some(layer) = view.layer() {
            layer.addSublayer(&metal);
            layer.addSublayer(&stickerShadow);
            layer.addSublayer(&sticker);
            layer.addSublayer(&fx);
        }

        CatView {
            view,
            metal,
            sticker,
            stickerShadow,
            fx,
            fxShown: Cell::new(false),
            powers: RefCell::new(crate::powers::Powers::new()),
            lastTime: Cell::new(0.0),
            drift: Cell::new((0.0, 0.0)),
            cue: Cell::new(None),
            localPowers: Cell::new(true),
            lastPaw: Cell::new((originU.x as f64, originU.y as f64)),
        }
    }

    /// Desktop pets draw powers on the overlay window; the workshop keeps them here.
    pub fn set_local_powers(&self, on: bool) {
        self.localPowers.set(on);
        if !on {
            *self.powers.borrow_mut() = crate::powers::Powers::new();
        }
    }

    /// Last paw in canvas units, y up.
    pub fn last_paw(&self) -> (f64, f64) {
        self.lastPaw.get()
    }

    /// Canvas-space drift and the cue from this frame, used by hero powers.
    pub fn set_motion(&self, drift_x: f64, drift_y: f64, cue: Option<Act>) {
        self.drift.set((drift_x, drift_y));
        self.cue.set(cue);
    }

    /// The AppKit view, so it can be put in a window.
    pub fn view(&self) -> Retained<NSView> {
        Retained::into_super(self.view.clone())
    }

    /// Moves and sizes the view.
    pub fn setFrame(&self, frame: CGRect) {
        self.view.setFrame(frame);
    }

    fn arrange(&self) {
        let k = self
            .view
            .window()
            .map(|w| w.backingScaleFactor())
            .unwrap_or(2.0);
        let bounds = self.view.bounds();
        let size = CGSize::new(bounds.size.width * k, bounds.size.height * k);
        if self.metal.frame() == bounds && self.metal.drawableSize() == size {
            return;
        }
        self.metal.setFrame(bounds);
        self.metal.setContentsScale(k);
        self.metal.setDrawableSize(size);
        self.fx.setFrame(bounds);
        self.fx.setContentsScale(k);
    }

    /// Draws the character for the current animator state.
    pub fn render(&self, a: &mut Animator, s: &Style, bones: bool) {
        if self.view.bounds().size.width <= 4.0 {
            return;
        }
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.arrange();
        let _ = Safety::guarded(|| {
            self.renderFrame(a, s, bones);
        });
        CATransaction::commit();
    }

    fn renderFrame(&self, a: &mut Animator, s: &Style, bones: bool) {
        configure_anim(a, s);

        let spinner = if a.act == Act::Loading {
            frac(a.time * 1.1)
        } else {
            -1.0
        };
        let f = buildRig(
            &a.pose,
            s,
            a.heading + a.spin(),
            a.eyes(),
            spinner,
            a.time,
            1.0,
            bones && s.animal != Animal::Picture,
            a.speed,
            a.gait,
            a.phase,
            false,
        );
        let pic = s.animal == Animal::Picture;
        self.metal.setHidden(pic);
        self.sticker.setHidden(!pic);
        self.stickerShadow.setHidden(!pic);
        if pic {
            self.drawSticker(a, s);
        } else {
            Renderer::shared().draw(&f, &self.metal);
        }
        self.lastPaw.set((f.paw.x as f64, f.paw.y as f64));
        let dt = {
            let last = self.lastTime.get();
            self.lastTime.set(a.time);
            if last <= 0.0 {
                1.0 / 60.0
            } else {
                ((a.time - last) as f64).clamp(0.0, 0.05)
            }
        };
        if self.localPowers.get() {
            let mut powers = self.powers.borrow_mut();
            let (dx, dy) = self.drift.get();
            let drift = if dx == 0.0 && dy == 0.0 && (a.act == Act::Run || a.act == Act::Walk) {
                (
                    -(cos(a.heading) as f64) * a.speed as f64,
                    -(sin(a.heading) as f64) * a.speed as f64,
                )
            } else {
                (dx, dy)
            };
            powers.set_drift(drift.0, drift.1);
            let cue = self.cue.take().or_else(|| {
                if a.t < 0.05
                    && matches!(
                        a.act,
                        Act::LeftPaw | Act::RightPaw | Act::BothPaws | Act::Meow | Act::Fall
                    )
                {
                    Some(a.act)
                } else {
                    None
                }
            });
            powers.set_cue(cue);
            let quiet = NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion();
            powers.step(
                dt,
                s,
                (originU.x as f64, originU.y as f64),
                1.0,
                a.act,
                (f.paw.x as f64, f.paw.y as f64),
                quiet,
            );
        }
        let want = crate::effects::active(a)
            || (bones && !pic)
            || (self.localPowers.get() && !self.powers.borrow().empty());
        if want {
            if let Some(img) = self.paintFx(a, &f, s, bones && !pic) {
                unsafe {
                    self.fx.setContents(Some(&*(&*img as *const CGImage as *const AnyObject)));
                }
            }
        } else if self.fxShown.get() {
            unsafe {
                self.fx.setContents(None);
            }
        }
        self.fxShown.set(want);
    }

    fn paintFx(
        &self,
        a: &Animator,
        f: &crate::rig::RigFrame,
        s: &Style,
        bones: bool,
    ) -> Option<objc2_core_foundation::CFRetained<CGImage>> {
        let bounds = self.view.bounds();
        let k = self
            .view
            .window()
            .map(|w| w.backingScaleFactor())
            .unwrap_or(2.0);
        let w = (bounds.size.width * k).max(1.0) as usize;
        let h = (bounds.size.height * k).max(1.0) as usize;
        let space = CGColorSpace::with_name(Some(unsafe { objc2_core_graphics::kCGColorSpaceSRGB }))?;
        let c = unsafe {
            CGBitmapContextCreate(
                std::ptr::null_mut(),
                w,
                h,
                8,
                0,
                Some(&space),
                CGImageAlphaInfo::PremultipliedLast.0,
            )
        }?;
        CGContext::scale_ctm(
            Some(&c),
            bounds.size.width * k / canvasW as f64,
            bounds.size.height * k / canvasH as f64,
        );
        crate::effects::draw(&c, a, f, s, bones);
        if self.localPowers.get() {
            self.powers.borrow().draw(&c, s, (0.0, 0.0));
        }
        CGBitmapContextCreateImage(Some(&c))
    }

    fn drawSticker(&self, a: &Animator, s: &Style) {
        let bounds = self.view.bounds();
        let u = bounds.size.width / canvasW as f64;
        let t = a.t as f64;
        let T = a.time as f64;
        let w = a.phase as f64 * 2.0 * std::f64::consts::PI;
        if let Some(img) = Sticker::image_pose(s, a.act, a.heading, a.time) {
            unsafe {
                self.sticker
                    .setContents(Some(&*(&*img as *const CGImage as *const AnyObject)));
            }
        }
        let left: f64 = if cos(a.heading) <= 0.0 { 1.0 } else { -1.0 };
        let mut x: f64 = 0.0;
        let mut y: f64 = 0.0;
        let mut rot: f64 = 0.0;
        let mut sx: f64 = 1.0;
        let mut sy: f64 = 1.0;
        match a.act {
            Act::Walk | Act::Drag => {
                y = sin(w as f32).abs() as f64 * 9.0;
                rot = sin(w as f32) as f64 * 0.12;
                sy = 1.0 + sin((w * 2.0) as f32) as f64 * 0.05;
                sx = 2.0 - sy;
            }
            Act::Run => {
                y = sin(w as f32).abs() as f64 * 16.0;
                rot = left * 0.2 + sin(w as f32) as f64 * 0.08;
                sy = 1.0 + sin(w as f32).abs() as f64 * 0.1;
                sx = 2.0 - sy;
            }
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                let k = if t < 0.07 {
                    t / 0.07
                } else {
                    (1.0 - (t - 0.07) / 0.3).max(0.0)
                };
                sy = 1.0 - 0.25 * k;
                sx = 1.0 + 0.2 * k;
                rot = left * 0.18 * k;
            }
            Act::Fall => {
                rot = if t < 0.8 {
                    t / 0.8 * 4.0 * std::f64::consts::PI
                } else {
                    std::f64::consts::PI * 0.5 * left * ((2.6 - t) * 3.0).clamp(0.0, 1.0)
                };
                y = if t < 0.8 { 8.0 } else { 0.0 };
            }
            Act::Purr | Act::ShakeGently => {
                rot = sin((T * 16.0) as f32) as f64 * 0.14;
                x = sin((T * 32.0) as f32) as f64 * 1.4;
            }
            Act::ShakeHard => {
                rot = sin((T * 30.0) as f32) as f64 * 0.32;
                x = sin((T * 30.0) as f32) as f64 * 4.0;
                sy = 0.88;
                sx = 1.12;
            }
            Act::Roll => {
                rot = a.rollAngle as f64 * left;
            }
            Act::ScrollStretch => {
                sx = 1.0 + sin((T * 5.0) as f32) as f64 * 0.28;
                sy = 2.0 - sx;
            }
            Act::Dig => {
                if a.wallScratch {
                    x = sin((T * 13.0) as f32) as f64 * 3.0;
                    y = sin((T * 13.0) as f32).abs() as f64 * 4.0;
                    rot = left * 0.08;
                } else {
                    y = sin((T * 13.0) as f32).abs() as f64 * 5.0;
                    rot = left * 0.25 + sin((T * 13.0) as f32) as f64 * 0.12;
                }
            }
            Act::LieDown => {
                sy = 0.78 + sin((T * 1.8) as f32) as f64 * 0.03;
                sx = 1.14;
            }
            Act::Sleep => {
                let k = (t * 2.0).min(1.0);
                sy = 1.0 - 0.28 * k + sin((T * 1.6) as f32) as f64 * 0.03;
                sx = 1.0 + 0.14 * k;
            }
            Act::Meow => {
                sy = 1.0 + sin((t.min(1.0) * std::f64::consts::PI) as f32) as f64 * 0.14;
                sx = 2.0 - sy;
            }
            Act::Stretch | Act::Wake => {
                sx = 1.0 + sin((t.min(1.0) * std::f64::consts::PI) as f32) as f64 * 0.22;
                sy = 2.0 - sx;
            }
            Act::Loading => {
                rot = sin((T * 3.0) as f32) as f64 * 0.15;
            }
            _ => {
                sy = 1.0 + sin((T * 2.4) as f32) as f64 * 0.025;
                sx = 2.0 - sy;
            }
        }
        let D = 78.0 * u;
        let path = unsafe {
            CGPath::with_ellipse_in_rect(
                CGRect::new(
                    CGPoint::new(122.0 * u - 28.0 * u * sx, 50.0 * u),
                    CGSize::new(60.0 * u * sx, 16.0 * u),
                ),
                std::ptr::null(),
            )
        };
        {
            self.stickerShadow.setPath(Some(&path));
        }
        self.sticker
            .setBounds(CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(D, D)));
        let spin = a.act == Act::Roll || a.act == Act::Fall;
        self.sticker.setAnchorPoint(CGPoint::new(
            0.5,
            if spin {
                0.5
            } else if s.image_file.is_none() {
                0.2
            } else {
                0.08
            },
        ));
        self.sticker.setPosition(CGPoint::new(
            (120.0 + x) * u,
            (58.0 + y) * u + if spin { D * 0.42 } else { 0.0 },
        ));
        let transform = CATransform3DScale(CATransform3DMakeRotation(rot, 0.0, 0.0, 1.0), sx, sy, 1.0);
        self.sticker.setTransform(transform);
    }
}
