//! Measures how fast the renderer draws.
//!
//! Ported from `Sources/RenderBench.swift`.

use objc2_app_kit::NSScreen;
use objc2_foundation::MainThreadMarker;

use crate::pose::{Act, Animator, EyeMode};
use crate::renderer::Renderer;
use crate::rig::{buildRig, canvasH, canvasW};
use crate::still::{configure_anim, Still};
use crate::style::{builtins, Animal};

/// Times an offscreen still of every character.
pub fn run(frames: usize) -> bool {
    if !Renderer::shared().isAvailable() {
        println!("FAIL Metal is not available on this Mac, so nothing can be drawn");
        return false;
    }
    let n = frames.max(10);
    let mut rows: Vec<(String, f64, usize)> = Vec::new();
    let mut worst: f64 = 0.0;
    for s in builtins() {
        if s.animal == Animal::Picture {
            continue;
        }
        let mut a = Animator::new();
        configure_anim(&mut a, s);
        a.play(Act::Walk, true);
        a.seek(0.2);
        let rig = buildRig(
            &a.pose,
            s,
            -2.3,
            EyeMode::Open,
            -1.0,
            0.2,
            1.0,
            false,
            a.speed,
            a.gait,
            a.phase,
            false,
        );
        let prims = rig.prims.len();
        let _ = Still::image(s, Act::Walk, 0.2, -2.3, 1.0, Still::crop_full(), 1.0, false);
        let t0 = std::time::Instant::now();
        for _ in 0..n {
            if Still::image(s, Act::Walk, 0.2, -2.3, 1.0, Still::crop_full(), 1.0, false).is_none() {
                break;
            }
        }
        let dt = t0.elapsed().as_secs_f64();
        let per = dt / n as f64 * 1000.0;
        worst = worst.max(per);
        rows.push((s.id.clone(), per, prims));
    }
    rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    println!("character           ms/frame  prims");
    for r in rows.iter().take(12) {
        println!("{:<18} {:8.3}  {:5}", r.0, r.1, r.2);
    }
    let mut all: Vec<f64> = rows.iter().map(|r| r.1).collect();
    all.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let med = all[all.len() / 2];
    println!(
        "\n{} characters, median {:.3} ms/frame, slowest {:.3} ms/frame",
        rows.len(),
        med,
        worst
    );
    let budget = 16.6;
    if worst > budget {
        println!(
            "FAIL the slowest character takes {:.3} ms, which is over the {:.1} ms of a frame",
            worst, budget
        );
        return false;
    }
    println!("PASS every character draws inside a frame ({:.1} ms)", budget);
    true
}

/// Times the live geometry path beside the offscreen still path.
pub fn live(frames: usize) -> bool {
    if !Renderer::shared().isAvailable() {
        println!("FAIL Metal is not available on this Mac, so nothing can be drawn");
        return false;
    }
    let n = frames.max(10);
    let s = &builtins()[0];
    let mut a = Animator::new();
    configure_anim(&mut a, s);
    a.play(Act::Walk, true);
    a.seek(0.2);
    let mut primTotal = 0usize;
    let t0 = std::time::Instant::now();
    for _ in 0..n {
        let rig = buildRig(
            &a.pose, s, -2.3, EyeMode::Open, -1.0, 0.2, 1.0, false, 0.0, 1.3, 0.0, false,
        );
        primTotal += rig.prims.len();
    }
    let geom = t0.elapsed().as_secs_f64() / n as f64 * 1000.0;
    let _ = Still::image(s, Act::Walk, 0.2, -2.3, 1.0, Still::crop_full(), 1.0, false);
    let t1 = std::time::Instant::now();
    for _ in 0..n {
        let _ = Still::image(s, Act::Walk, 0.2, -2.3, 1.0, Still::crop_full(), 1.0, false);
    }
    let still = t1.elapsed().as_secs_f64() / n as f64 * 1000.0;

    // Default pet on a Retina drawable: size 72 pt, k = size/100, backing
    // scale from the main screen. This is the path the overlay actually
    // presents, so it is the number that decides whether the shader can
    // take more ALU.
    let pet = 72.0_f64;
    let k = pet / 100.0;
    let backing = NSScreen::mainScreen(unsafe { MainThreadMarker::new_unchecked() })
        .map(|s| s.backingScaleFactor())
        .unwrap_or(2.0)
        .max(1.0);
    let dw = ((canvasW as f64) * k * backing).round().max(1.0) as usize;
    let dh = ((canvasH as f64) * k * backing).round().max(1.0) as usize;
    let liveScale = (dw as f32) / canvasW;
    let rig = buildRig(
        &a.pose, s, -2.3, EyeMode::Open, -1.0, 0.2, 1.0, false, 0.0, 1.3, 0.0, false,
    );
    let _ = Renderer::shared().draw_wait(&rig, dw, dh, liveScale);
    let mut worstLive = 0.0_f64;
    let t2 = std::time::Instant::now();
    for _ in 0..n {
        let t = std::time::Instant::now();
        if !Renderer::shared().draw_wait(&rig, dw, dh, liveScale) {
            break;
        }
        worstLive = worstLive.max(t.elapsed().as_secs_f64() * 1000.0);
    }
    let live = t2.elapsed().as_secs_f64() / n as f64 * 1000.0;

    println!(
        "live bench ({}, {} frames, {} prims): geometry {:.3} ms/frame, offscreen draw {:.3} ms/frame",
        s.id,
        n,
        primTotal / n,
        geom,
        still
    );
    println!(
        "retina live ({}, {}x{} @ {:.1}x, {} frames): mean {:.3} ms/frame, slowest {:.3} ms/frame",
        s.id, dw, dh, backing, n, live, worstLive
    );

    // The slowest character at the same Retina drawable, so shader work
    // is gated on the worst live frame rather than on midnight alone.
    let scan = n.min(12).max(6);
    let mut worstId = s.id.clone();
    let mut worstMean = live;
    let mut worstPeak = worstLive;
    for other in builtins() {
        if other.animal == Animal::Picture || other.id == s.id {
            continue;
        }
        let mut a2 = Animator::new();
        configure_anim(&mut a2, other);
        a2.play(Act::Walk, true);
        a2.seek(0.2);
        let rig2 = buildRig(
            &a2.pose, other, -2.3, EyeMode::Open, -1.0, 0.2, 1.0, false, a2.speed, a2.gait, a2.phase, false,
        );
        let _ = Renderer::shared().draw_wait(&rig2, dw, dh, liveScale);
        let mut peak = 0.0_f64;
        let t3 = std::time::Instant::now();
        for _ in 0..scan {
            let t = std::time::Instant::now();
            if !Renderer::shared().draw_wait(&rig2, dw, dh, liveScale) {
                break;
            }
            peak = peak.max(t.elapsed().as_secs_f64() * 1000.0);
        }
        let mean = t3.elapsed().as_secs_f64() / scan as f64 * 1000.0;
        if mean > worstMean {
            worstMean = mean;
            worstPeak = peak;
            worstId = other.id.clone();
        }
    }
    println!(
        "retina live slowest character: {} mean {:.3} ms/frame, peak {:.3} ms/frame",
        worstId, worstMean, worstPeak
    );

    let ok = still <= 16.6 && worstLive <= 16.6 && worstPeak <= 16.6;
    if ok {
        println!("PASS live frame fits in 16.6 ms");
    } else if still > 16.6 {
        println!("FAIL offscreen draw {:.3} ms is over 16.6 ms", still);
    } else {
        println!(
            "FAIL retina live {:.3} ms is over 16.6 ms",
            worstLive.max(worstPeak)
        );
    }
    ok
}
