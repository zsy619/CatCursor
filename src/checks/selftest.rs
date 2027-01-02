//! Tests that use a scripted mouse, so the real pointer is never moved.
//!
//! Ported from `Sources/SelfTest.swift`.

use std::cell::Cell;
use std::collections::HashSet;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::NSScreen;
use objc2_core_foundation::CGPoint;
use objc2_core_graphics::{
    CGRectNull, CGWindowImageOption, CGWindowListCreateImage, CGWindowListOption,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSTimer};

use crate::follower::{Follower, MouseSample};
use crate::math::{simd_length, V3};
use crate::model::Model;
use crate::pose::{Act, Pose};
use crate::rig::projectGround;
use crate::safety::Safety;
use crate::sounds::Sounds;
use crate::style::{Animal, Style, TailKind};

/// Records one check and prints it in the same shape as the Swift version.
fn check(ok: &mut bool, name: &str, b: bool, note: &str) {
    if b {
        println!("PASS {} {}", name, note);
    } else {
        println!("FAIL {} {}", name, note);
    }
    *ok = *ok && b;
}

/// A scripted pointer, at a place.
fn at(x: f64, y: f64) -> MouseSample {
    let mut m = MouseSample::default();
    m.p = CGPoint::new(x, y);
    m
}

/// Runs the follower for a number of seconds and collects the actions it played.
fn simulate(secs: f64, f: &mut Follower, g: &mut dyn FnMut(f64, i32) -> MouseSample) -> HashSet<Act> {
    let mut s: HashSet<Act> = HashSet::new();
    let n = (secs * 60.0) as i32;
    for i in 0..n {
        f.step(1.0 / 60.0, &g(i as f64 / 60.0, i));
        s.insert(f.anim.act);
    }
    s
}

/// A follower that has already settled at the pointer.
fn fresh() -> Follower {
    let mut f = Follower::new();
    f.size = 0.72;
    f.jump(CGPoint::new(500.0, 500.0));
    let _ = simulate(1.5, &mut f, &mut |_, _| at(500.0, 500.0));
    f
}

/// The actions the follower asked for, one at a time.
fn cues(secs: f64, g: &mut dyn FnMut(f64, i32) -> MouseSample) -> Vec<Act> {
    let mut f = fresh();
    let mut l: Vec<Act> = Vec::new();
    let n = (secs * 60.0) as i32;
    for i in 0..n {
        f.step(1.0 / 60.0, &g(i as f64 / 60.0, i));
        if let Some(c) = f.cue() {
            l.push(c);
        }
    }
    l
}

/// Runs the follower without any window and checks each reaction.
pub fn logic() -> bool {
    let mut ok = true;

    let mut f = fresh();
    check(
        &mut ok,
        "settles to idle",
        f.anim.act == Act::Idle,
        f.anim.act.rawValue(),
    );
    let paw = projectGround(
        crate::math::cos(f.anim.heading) * 33.0,
        crate::math::sin(f.anim.heading) * 33.0,
    );
    check(
        &mut ok,
        "paws rest on the pointer",
        (f.pos.x + paw.x as f64 * 0.72 - 500.0).hypot(f.pos.y + paw.y as f64 * 0.72 - 501.0) < 2.0,
        "",
    );
    for (n, x, y) in [
        ("right", 900.0f64, 500.0f64),
        ("left", 100.0, 500.0),
        ("up", 500.0, 900.0),
        ("down", 500.0, 100.0),
    ] {
        f = fresh();
        let s = simulate(0.6, &mut f, &mut |_, _| at(x, y));
        check(&mut ok, &format!("runs {}", n), s.contains(&Act::Run), "");
        check(
            &mut ok,
            &format!("catches up {}", n),
            (f.pos.x - x).hypot(f.pos.y - y) < 45.0,
            &format!("gap {}", f.gap() as i64),
        );
    }
    for (n, a) in [
        ("right", 0.0f32),
        ("left", std::f32::consts::PI),
        ("up", std::f32::consts::PI / 2.0),
        ("down", -std::f32::consts::PI / 2.0),
    ] {
        for v in [60.0f64, 150.0, 400.0] {
            f = fresh();
            let _ = simulate(1.0, &mut f, &mut |t, _| {
                at(
                    500.0 + (a as f64).cos() * v * t,
                    500.0 + (a as f64).sin() * v * t,
                )
            });
            check(
                &mut ok,
                &format!("faces {} when going {} at {}", n, n, v as i64),
                crate::pose::wrapAngle(f.anim.heading - a).abs() < 0.3,
                &format!("{}", f.anim.heading),
            );
        }
    }
    // Frantic use: the springs must never fly apart.
    {
        f = fresh();
        let mut worst: f32 = 0.0;
        let n = (20.0 * 60.0) as i32;
        for i in 0..n {
            let t = i as f64 / 60.0;
            let mut m = at(
                500.0 + 380.0 * (t * 3.1).sin() * (t * 1.7).cos(),
                500.0 + 300.0 * (t * 2.3).sin(),
            );
            m.leftClicks = if i % 47 == 0 { 1 } else { 0 };
            m.scroll = if i % 200 < 30 { 6.0 } else { 0.0 };
            f.step(1.0 / 60.0, &m);
            let p = f.anim.pose;
            worst = worst
                .max(simd_length(p.head))
                .max(simd_length(p.hip))
                .max(simd_length(p.chest))
                .max(simd_length(p.fl));
            if worst.is_nan() {
                worst = 999.0;
            }
        }
        check(
            &mut ok,
            "body holds together",
            worst < 95.0,
            &format!("{}", worst),
        );
    }

    f = fresh();
    for _ in 0..40 {
        let mut m = at(900.0, 500.0);
        m.leftClicks = 1;
        f.step(0.5, &m);
    }
    check(
        &mut ok,
        "survives a slow computer",
        simd_length(f.anim.pose.head) < 95.0,
        "",
    );

    f = fresh();
    check(
        &mut ok,
        "slow move walks",
        simulate(1.0, &mut f, &mut |t, _| at(500.0 + 90.0 * t, 500.0)).contains(&Act::Walk),
        "",
    );

    // The spring has to stay stable at any frame rate the display may be
    // running at, and it has to survive a step long enough to look like the
    // app was frozen.
    //
    // What is checked is that it settles on the goal and does not overshoot
    // it by much. The goal is the animal's own position, so the test is about
    // the spring and not about the animal.
    let mut worstOvershoot: f32 = 0.0;
    for fps in [30.0f32, 60.0, 120.0, 144.0] {
        let mut p = Pose::default();
        let mut v = Pose::still();
        let mut g = Pose::default();
        g.head = V3(40.0, 20.0, 90.0);
        g.chest = V3(30.0, 10.0, 60.0);
        let goal = simd_length(g.head);
        let mut peak: f32 = 0.0;
        for _ in 0..600 {
            Pose::spring(&mut p, &mut v, &g, 46.0, 1.0 / fps);
            peak = peak.max(simd_length(p.head));
        }
        // It has to arrive, and it must not have flown past the goal.
        let arrived = (simd_length(p.head) - goal).abs() < 1.0;
        if !arrived {
            worstOvershoot = 999.0;
        } else {
            worstOvershoot = worstOvershoot.max((peak - goal) / goal);
        }
    }
    check(
        &mut ok,
        "the spring holds at every frame rate",
        worstOvershoot < 0.35,
        &format!("{:.2}", worstOvershoot),
    );

    let mut p2 = Pose::default();
    let mut v2 = Pose::still();
    let mut g2 = Pose::default();
    g2.head = V3(50.0, 0.0, 120.0);
    let goal2 = simd_length(g2.head);
    Pose::spring(&mut p2, &mut v2, &g2, 46.0, 0.5);
    check(
        &mut ok,
        "the spring holds after a long stall",
        (simd_length(p2.head) - goal2).abs() < goal2 * 0.35,
        &format!("{}", simd_length(p2.head)),
    );

    f = fresh();
    check(
        &mut ok,
        "left click",
        simulate(0.1, &mut f, &mut |_, i| {
            let mut m = at(500.0, 500.0);
            m.leftClicks = if i == 2 { 1 } else { 0 };
            m
        })
        .contains(&Act::LeftPaw),
        "",
    );
    f = fresh();
    check(
        &mut ok,
        "right click",
        simulate(0.1, &mut f, &mut |_, i| {
            let mut m = at(500.0, 500.0);
            m.rightClicks = if i == 2 { 1 } else { 0 };
            m
        })
        .contains(&Act::RightPaw),
        "",
    );
    f = fresh();
    check(
        &mut ok,
        "middle click",
        simulate(0.1, &mut f, &mut |_, i| {
            let mut m = at(500.0, 500.0);
            m.otherClicks = if i == 2 { 1 } else { 0 };
            m
        })
        .contains(&Act::BothPaws),
        "",
    );
    f = fresh();
    check(
        &mut ok,
        "drag",
        simulate(0.5, &mut f, &mut |t, i| {
            let mut m = at(500.0 + 100.0 * t, 500.0);
            m.left = true;
            m.leftClicks = if i == 0 { 1 } else { 0 };
            m
        })
        .contains(&Act::Drag),
        "",
    );
    let _ = simulate(1.0, &mut f, &mut |_, _| at(550.0, 500.0));
    check(
        &mut ok,
        "drag ends",
        f.anim.act == Act::Idle,
        f.anim.act.rawValue(),
    );

    f = fresh();
    check(
        &mut ok,
        "scroll rolls",
        simulate(0.4, &mut f, &mut |_, _| {
            let mut m = at(500.0, 500.0);
            m.scroll = 4.0;
            m
        })
        .contains(&Act::ScrollStretch),
        "",
    );
    let _ = simulate(1.0, &mut f, &mut |_, _| at(500.0, 500.0));
    check(
        &mut ok,
        "roll ends",
        f.anim.act == Act::Idle,
        f.anim.act.rawValue(),
    );

    f = fresh();
    check(
        &mut ok,
        "volume talks",
        simulate(0.1, &mut f, &mut |_, i| {
            let mut m = at(500.0, 500.0);
            m.volume = if i == 1 { Some(0.5) } else { None };
            m
        })
        .contains(&Act::Meow),
        "",
    );

    f = fresh();
    check(
        &mut ok,
        "busy waits",
        simulate(0.2, &mut f, &mut |_, _| {
            let mut m = at(500.0, 500.0);
            m.busy = true;
            m
        })
        .contains(&Act::Loading),
        "",
    );

    f = fresh();
    let s = simulate(1.6, &mut f, &mut |t, _| {
        at(
            500.0 + 35.0 * (t * 2.0 * std::f64::consts::PI * 3.0).sin(),
            500.0,
        )
    });
    check(
        &mut ok,
        "gentle shake purrs",
        s.contains(&Act::ShakeGently) && !s.contains(&Act::ShakeHard),
        "",
    );

    f = fresh();
    let s = simulate(1.6, &mut f, &mut |t, _| {
        at(
            500.0 + 150.0 * (t * 2.0 * std::f64::consts::PI * 4.0).sin(),
            500.0,
        )
    });
    check(
        &mut ok,
        "hard shake falls",
        s.contains(&Act::ShakeHard) && !s.contains(&Act::ShakeGently),
        "",
    );

    f = fresh();
    let s = simulate(60.0, &mut f, &mut |_, _| at(500.0, 500.0));
    check(
        &mut ok,
        "sits, then sleeps",
        s.contains(&Act::Sit) && f.anim.act == Act::Sleep,
        "",
    );
    check(
        &mut ok,
        "wakes",
        simulate(0.3, &mut f, &mut |_, _| at(530.0, 500.0)).contains(&Act::Wake),
        "",
    );

    f = fresh();
    f.allowSleep = false;
    check(
        &mut ok,
        "no nap when off",
        !simulate(60.0, &mut f, &mut |_, _| at(500.0, 500.0)).contains(&Act::Sleep),
        "",
    );

    check(
        &mut ok,
        "one sound per click",
        cues(1.0, &mut |_, i| {
            let mut m = at(500.0, 500.0);
            m.leftClicks = if i == 2 { 1 } else { 0 };
            m
        }) == vec![Act::LeftPaw],
        "",
    );
    check(
        &mut ok,
        "one sound per scroll",
        cues(1.0, &mut |_, _| {
            let mut m = at(500.0, 500.0);
            m.scroll = 4.0;
            m
        }) == vec![Act::ScrollStretch],
        "",
    );
    check(
        &mut ok,
        "one sound per volume change",
        cues(1.0, &mut |_, i| {
            let mut m = at(500.0, 500.0);
            m.volume = if i == 1 { Some(0.5) } else { None };
            m
        }) == vec![Act::Meow],
        "",
    );
    check(
        &mut ok,
        "hard shake sounds once",
        cues(1.6, &mut |t, _| {
            at(
                500.0 + 150.0 * (t * 2.0 * std::f64::consts::PI * 4.0).sin(),
                500.0,
            )
        }) == vec![Act::ShakeHard],
        "",
    );
    check(
        &mut ok,
        "moving and resting are silent",
        cues(8.0, &mut |t, _| at(500.0 + (400.0f64).min(300.0 * t), 500.0)).is_empty(),
        "",
    );

    let broken = Sounds::shared().broken();
    check(
        &mut ok,
        "every sound file plays",
        broken.is_empty(),
        &broken.join(" "),
    );

    // A fault in the drawing must not take the app down: the frame is
    // skipped and the pet carries on.
    let before = Safety::skippedFrames();
    let bad = Safety::guarded(|| -> f32 { panic!("boom") });
    check(
        &mut ok,
        "a bad frame is survived",
        bad.is_none() && Safety::skippedFrames() == before + 1,
        &format!("{}", Safety::skippedFrames()),
    );
    let good = Safety::guarded(|| -> f32 { 1.0 });
    check(
        &mut ok,
        "a good frame is not counted",
        good.is_some() && Safety::skippedFrames() == before + 1,
        "",
    );

    let mut roundTripOk = true;
    for _ in 0..200 {
        let r = Style::random();
        let text = match serde_json::to_string(&r) {
            Ok(t) => t,
            Err(_) => {
                roundTripOk = false;
                break;
            }
        };
        let back: Option<Style> = serde_json::from_str(&text).ok();
        if back.as_ref() != Some(&r) {
            roundTripOk = false;
            break;
        }
    }
    check(&mut ok, "style round trip", roundTripOk, "");

    let heroes = ["voltpaw", "emberfox", "frostbun", "bouldor", "duskclaw", "novahound"];
    let have_heroes = heroes.iter().all(|id| Style::builtins().iter().any(|s| s.id == *id && s.hero != crate::style::Power::None && s.accessory == crate::style::Accessory::Cape));
    check(
        &mut ok,
        "the six upstream heroes are in the gallery",
        Style::builtins().len() == 105 && have_heroes,
        &format!("{}", Style::builtins().len()),
    );

    let volt = Style::builtins().iter().find(|s| s.id == "voltpaw");
    let mut sparks = crate::powers::Powers::new();
    if let Some(s) = volt {
        sparks.set_cue(Some(Act::LeftPaw));
        sparks.step(1.0 / 60.0, s, (400.0, 300.0), 1.0, Act::Idle, (420.0, 310.0), false);
    }
    check(
        &mut ok,
        "a lightning paw leaves sparks",
        volt.is_some() && !sparks.empty() && sparks.bounds().is_some(),
        "",
    );

    let mut sheep = Style::builtins()
        .iter()
        .find(|s| s.animal == crate::style::Animal::Sheep)
        .cloned()
        .unwrap_or_else(Style::default);
    let bare = crate::rig::buildRig(
        &crate::pose::Pose::default(),
        &sheep,
        0.0,
        crate::pose::EyeMode::Open,
        -1.0,
        0.0,
        1.0,
        false,
        0.0,
        0.0,
        0.0,
        false,
    );
    sheep.accessory = crate::style::Accessory::Cape;
    let cape = crate::rig::buildRig(
        &crate::pose::Pose::default(),
        &sheep,
        0.0,
        crate::pose::EyeMode::Open,
        -1.0,
        0.0,
        1.0,
        false,
        0.0,
        0.0,
        0.0,
        false,
    );
    let acc = |f: &crate::rig::RigFrame| {
        f.prims
            .iter()
            .filter(|p| p.info.x as i32 == crate::rig::Part::Acc as i32)
            .count()
    };
    let extra = acc(&cape).saturating_sub(acc(&bare));
    check(
        &mut ok,
        "a catalogue animal can wear a cape",
        sheep.animal == crate::style::Animal::Sheep && extra >= 8,
        &format!("{}", extra),
    );

    // A file written by an older version is missing most keys; every one of
    // them has to fall back to its default rather than fail the read.
    let legacy = "[{\"id\":\"legacy\",\"name\":\"Legacy\"}]";
    match serde_json::from_str::<Vec<Style>>(legacy) {
        Ok(list) => check(
            &mut ok,
            "an older saved style still loads",
            list.len() == 1
                && list[0].id == "legacy"
                && list[0].animal == Animal::Cat
                && list[0].tail_kind == TailKind::Auto
                && list[0].genome.is_empty(),
            "",
        ),
        Err(_) => check(&mut ok, "an older saved style still loads", false, ""),
    }

    // M6 genome persistence: values round-trip, old files default to empty,
    // and a newer file with an unknown extra key still loads.
    let mut with_genome = Style::default();
    with_genome.set_genome_value("head_scale", 1.23);
    with_genome.set_genome_value("tail_length", 0.8);
    let genome_text = serde_json::to_string(&with_genome).unwrap_or_default();
    let genome_back: Option<Style> = serde_json::from_str(&genome_text).ok();
    check(
        &mut ok,
        "genome values round trip through styles.json",
        genome_back.as_ref() == Some(&with_genome)
            && genome_text.contains("\"genome\"")
            && genome_back
                .map(|s| (s.genome_value("head_scale", 1.0) - 1.23).abs() < 1e-5)
                .unwrap_or(false),
        "",
    );
    let future = "{\"id\":\"future\",\"name\":\"Future\",\"genome\":{\"head_scale\":1.1},\"futureField\":42}";
    match serde_json::from_str::<Style>(future) {
        Ok(st) => check(
            &mut ok,
            "a newer style with unknown keys still loads",
            (st.genome_value("head_scale", 1.0) - 1.1).abs() < 1e-5
                && st.genome_value("missing_param", 2.5) == 2.5,
            "",
        ),
        Err(_) => check(&mut ok, "a newer style with unknown keys still loads", false, ""),
    }
    let mut overlay = with_genome.clone();
    overlay.apply_genome_preview();
    check(
        &mut ok,
        "genome preview overlays morphology without mutating stored fields",
        overlay.head > with_genome.head && with_genome.head == 1.0 && overlay.head <= 1.25,
        "",
    );

    f = fresh();
    let _ = simulate(0.6, &mut f, &mut |_, _| at(900.0, 500.0));
    let _ = simulate(1.5, &mut f, &mut |_, _| at(900.0, 500.0));
    check(
        &mut ok,
        "turns back to face you",
        crate::pose::wrapAngle(f.anim.heading + 0.8).abs() < 0.1,
        &format!("{}", f.anim.heading),
    );

    if std::env::var("CATCURSOR_DIR").is_ok() {
        let mut q = Model::new();
        let was = (q.sounds, q.soundVolume);
        q.set_sounds(false);
        q.set_soundVolume(0.3);
        q.save();
        let remembered = {
            let r = Model::new();
            !r.sounds && r.soundVolume == 0.3
        };
        check(&mut ok, "sound settings are remembered", remembered, "");
        q.set_sounds(was.0);
        q.set_soundVolume(was.1);

        let mut a = Model::new();
        a.set_selected("marmalade".to_string());
        a.edit(|s| s.fur = "3366FF".to_string());
        a.edit(|s| s.name = "Blue".to_string());
        check(
            &mut ok,
            "editing a built-in makes one copy",
            a.custom.len() == 1
                && a.current.name == "Blue"
                && Style::builtins()[1].fur == "F08C2E",
            "",
        );
        a.edit(|s| s.set_genome_value("head_scale", 1.25));
        a.save();
        let mut b = Model::new();
        check(
            &mut ok,
            "custom style survives a restart",
            b.custom == a.custom
                && b.current == a.current
                && (b.current.genome_value("head_scale", 1.0) - 1.25).abs() < 1e-5,
            "",
        );
        let cur = b.current.clone();
        b.remove(&cur);
        check(
            &mut ok,
            "delete falls back to Midnight",
            b.custom.is_empty() && b.current.id == "midnight",
            "",
        );
    }

    ok
}

/// Picture of one of this app's own windows (needs no Screen Recording permission).
pub fn snap(id: isize, path: &str) {
    #[allow(deprecated)]
    let image = CGWindowListCreateImage(
        unsafe { CGRectNull },
        CGWindowListOption::OptionIncludingWindow,
        id as u32,
        CGWindowImageOption::BoundsIgnoreFraming,
    );
    if let Some(i) = image {
        crate::still::Still::png(&i, path);
    }
}

struct SnapIvars {
    overlay: crate::overlay::Overlay,
    dir: String,
    n: Cell<i32>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = SnapIvars]
    struct SnapTicker;

    unsafe impl NSObjectProtocol for SnapTicker {}

    impl SnapTicker {
        #[unsafe(method(tick:))]
        fn tick(&self, _t: &NSTimer) {
            let n = self.ivars().n.get() + 1;
            self.ivars().n.set(n);
            snap(
                self.ivars().overlay.windowNumber(),
                &format!("{}/f{}.png", self.ivars().dir, n),
            );
        }
    }
);

/// Plays every reaction on screen with a scripted pointer, saving pictures of
/// the overlay window only.
pub fn run(o: &crate::overlay::Overlay, m: &crate::model::ModelRef) {
    let _ = m;
    let mtm = unsafe { objc2::MainThreadMarker::new_unchecked() };
    let frame = objc2_app_kit::NSScreen::mainScreen(mtm)
        .map(|s| s.frame())
        .unwrap_or(objc2_foundation::NSRect::new(
            objc2_foundation::NSPoint::new(0.0, 0.0),
            objc2_foundation::NSSize::new(1440.0, 900.0),
        ));
    let c = CGPoint::new(
        frame.origin.x + frame.size.width / 2.0,
        frame.origin.y + frame.size.height / 2.0,
    );
    o.withInner(|inner| {
        inner.script = Some(Box::new(move |t| {
            let mut x = MouseSample::default();
            x.p = c;
            if t < 1.5 {
                x.p = CGPoint::new(c.x + 300.0 * (t * 3.0).cos(), c.y + 160.0 * (t * 3.0).sin());
            } else if t < 3.0 {
                x.leftClicks = 0;
                if (t - 2.2).abs() < 0.009 {
                    x.leftClicks = 1;
                }
            } else if t < 4.0 {
                x.scroll = 5.0;
            } else if t < 5.5 {
                if (t - 4.4).abs() < 0.009 {
                    x.volume = Some(0.8);
                }
            } else if t < 7.0 {
                x.p = CGPoint::new(c.x + 160.0 * (t * 25.0).sin(), c.y);
            } else if t < 10.0 {
            } else {
                return None;
            }
            Some(x)
        }));
    });
    o.start();
    let args: Vec<String> = std::env::args().collect();
    let Some(i) = args.iter().position(|a| a == "--selftest") else {
        return;
    };
    let Some(dir) = args.get(i + 1).cloned() else {
        return;
    };
    let ticker = SnapTicker::alloc(mtm).set_ivars(SnapIvars {
        overlay: o.clone(),
        dir,
        n: std::cell::Cell::new(0),
    });
    let ticker: objc2::rc::Retained<SnapTicker> = unsafe { objc2::msg_send![super(ticker), init] };
    unsafe {
        objc2_foundation::NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
            0.31,
            ticker.as_ref() as &objc2::runtime::AnyObject,
            objc2::sel!(tick:),
            None,
            true,
        );
    }
    std::mem::forget(ticker);
}
