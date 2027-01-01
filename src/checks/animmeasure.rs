//! Measures how well each character's animation matches its body.
//!
//! Ported from `Sources/AnimMeasure.swift`.

use std::collections::HashMap;

use objc2_core_foundation::CGPoint;

use crate::follower::{Follower, MouseSample};
use crate::math::*;
use crate::pose::{Act, Animator};
use crate::rig::{buildRig, Part};
use crate::still::configure_anim;
use crate::style::{builtins, Animal, Style};

/// One sixtieth of a second.
pub const dt: f32 = 1.0 / 60.0;

/// The numbers one measurement reports.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stat {
    pub slip: f64,
    pub air: f64,
    pub stride: f64,
    pub cycle: f64,
    pub gait: f64,
    pub jerk: f64,
}

/// Mirrors what the follower does when it drives the animator.
pub fn configure(a: &mut Animator, s: &Style) {
    a.heading = 0.0;
    configure_anim(a, s);
}

/// The animals with no ground contact to slip on.
pub fn legless(s: &Style) -> bool {
    matches!(
        s.animal,
        Animal::Fish
            | Animal::Shark
            | Animal::Dolphin
            | Animal::Octopus
            | Animal::Jellyfish
            | Animal::Koi
            | Animal::Piranha
            | Animal::Seahorse
            | Animal::Anglerfish
            | Animal::Snake
    )
}

/// How far a catalogue animal's feet slide while it is standing idle.
fn idle_foot_travel(s: &Style) -> f64 {
    let mut a = Animator::new();
    configure(&mut a, s);
    a.play(Act::Idle, true);
    a.speed = 0.0;
    let mut minX = [f32::MAX; 4];
    let mut maxX = [f32::MIN; 4];
    for _ in 0..90 {
        a.step(dt);
        let p = a.goalPose();
        let xs = [p.fl.x, p.fr.x, p.hl.x, p.hr.x];
        for i in 0..4 {
            minX[i] = minX[i].min(xs[i]);
            maxX[i] = maxX[i].max(xs[i]);
        }
    }
    let mut worst = 0.0_f32;
    for i in 0..4 {
        worst = worst.max(maxX[i] - minX[i]);
    }
    worst as f64
}

/// Measures one action at one body speed.
pub fn measure(s: &Style, act: Act, speed: f32) -> Stat {
    let mut a = Animator::new();
    configure(&mut a, s);
    a.gait = if act == Act::Run {
        (speed / 120.0).clamp(2.0, 3.4)
    } else {
        (speed / 55.0).clamp(1.1, 2.6)
    };
    a.play(act, true);
    let mut stat = Stat::default();
    let mut bodyX: f32 = 0.0;
    let mut headX: Vec<f32> = Vec::new();
    let mut footX: HashMap<usize, Vec<f32>> = HashMap::new();
    let mut footZ: HashMap<usize, Vec<f32>> = HashMap::new();
    let mut airFrames = 0;
    let mut frames = 0;
    let mut strideSamples: Vec<f32> = Vec::new();
    let mut lastPlant: HashMap<usize, f32> = HashMap::new();
    let mut wasPlanted: HashMap<usize, bool> = HashMap::new();

    for _ in 0..300 {
        bodyX += speed * dt;
        a.speed = speed;
        a.step(dt);
        let f = buildRig(
            &a.goalPose(),
            s,
            0.0,
            a.eyes(),
            -1.0,
            a.time,
            1.0,
            false,
            a.speed,
            a.gait,
            a.phase,
            true,
        );
        for (idx, pr) in f.prims.iter().enumerate() {
            if pr.info.x == Part::Paw.rawValue() || pr.info.x == Part::Hoof.rawValue() {
                footX.entry(idx).or_default().push(pr.b.x + bodyX);
                let z = f.groundHeights.get(idx).copied().unwrap_or(0.0);
                footZ.entry(idx).or_default().push(z);
            }
        }
        frames += 1;
        headX.push(bodyX + a.pose.head.x);
    }

    let mut ground = f32::MAX;
    for zs in footZ.values() {
        if let Some(low) = zs.iter().cloned().reduce(f32::min) {
            ground = ground.min(low);
        }
    }
    if !ground.is_finite() {
        ground = 0.0;
    }
    let contact: f32 = 1.2;
    let mut onGround: HashMap<usize, Vec<bool>> = HashMap::new();
    let mut keys: Vec<usize> = footX.keys().copied().collect();
    keys.sort();
    for idx in &keys {
        let zs = &footZ[idx];
        if zs.is_empty() {
            continue;
        }
        let own = zs.iter().cloned().reduce(f32::min).unwrap_or(0.0);
        if own > ground + contact {
            onGround.insert(*idx, vec![false; zs.len()]);
            continue;
        }
        let mut flags = Vec::with_capacity(zs.len());
        for i in 0..zs.len() {
            let steady = i == 0 || (zs[i] - zs[i - 1]).abs() < 0.35;
            flags.push(zs[i] <= own + contact && steady);
        }
        onGround.insert(*idx, flags);
    }

    for idx in &keys {
        let flags = &onGround[idx];
        let xs = &footX[idx];
        for i in 0..flags.len() {
            if flags[i] && wasPlanted.get(idx) != Some(&true) {
                if let Some(prev) = lastPlant.get(idx) {
                    strideSamples.push(xs[i] - prev);
                }
                lastPlant.insert(*idx, xs[i]);
            }
        }
        wasPlanted.insert(*idx, *flags.last().unwrap_or(&false));
    }

    let n = footX
        .values()
        .map(|v| v.len())
        .min()
        .unwrap_or(0)
        .min(frames);
    for i in 0..n {
        let mut anyPlanted = false;
        for idx in &keys {
            if onGround.get(idx).map(|f| f.len() > i && f[i]).unwrap_or(false) {
                anyPlanted = true;
                break;
            }
        }
        if !anyPlanted {
            airFrames += 1;
        }
    }

    let mut slipSum = 0.0f32;
    let mut slipCount = 0.0f32;
    for idx in &keys {
        let xs = &footX[idx];
        let flags = &onGround[idx];
        if xs.len() != flags.len() || xs.len() < 2 {
            continue;
        }
        for i in 1..xs.len() {
            if flags[i] && flags[i - 1] {
                slipSum += (xs[i] - xs[i - 1]).abs() / dt;
                slipCount += 1.0;
            }
        }
    }
    if slipCount > 0.0 {
        stat.slip = (slipSum / slipCount) as f64;
    }
    stat.air = airFrames as f64 / frames.max(1) as f64;
    stat.gait = a.gait as f64;
    stat.cycle = (1.0 / a.gait.max(0.001)) as f64;
    let mut real: Vec<f32> = strideSamples.into_iter().filter(|v| v.abs() > 1.0).collect();
    if !real.is_empty() {
        real.sort_by(|a, b| a.partial_cmp(b).unwrap());
        stat.stride = real[real.len() / 2] as f64;
    }
    let mut j = 0.0f32;
    if headX.len() > 4 {
        for i in 2..headX.len() - 1 {
            j = j.max((headX[i + 1] - 2.0 * headX[i] + headX[i - 1]).abs() / (dt * dt));
        }
    }
    stat.jerk = j as f64;
    stat
}

fn overshoot(s: &Style) -> f64 {
    let mut a = Animator::new();
    configure(&mut a, s);
    a.gait = 1.6;
    a.play(Act::Idle, true);
    for _ in 0..60 {
        a.step(dt);
    }
    let rest = a.pose.head.x;
    a.play(Act::Walk, true);
    let mut peak = rest;
    for _ in 0..90 {
        a.step(dt);
        peak = peak.max(a.pose.head.x);
    }
    (peak - rest) as f64
}

fn followSpeedReport() {
    let mut f = Follower::new();
    f.size = 0.72;
    f.jump(CGPoint::new(500.0, 500.0));
    let mut units: Vec<f32> = Vec::new();
    for i in 0..900 {
        let t = i as f64 / 60.0;
        let fast = (i / 90) % 3 == 0;
        let sp = if fast { 2200.0 } else { 700.0 };
        let mut m = MouseSample::default();
        m.p = CGPoint::new(
            500.0 + sp * (t * 2.7).sin() * (t * 1.3).cos(),
            500.0 + sp * 0.4 * (t * 1.9).sin(),
        );
        f.step(1.0 / 60.0, &m);
        units.push(f.anim.speed);
    }
    units.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let pct = |q: f32| units[((units.len() - 1) as f32 * q) as usize];
    println!("pet speed in body units per second");
    println!(
        "  median {:.0}   p90 {:.0}   p99 {:.0}   max {:.0}",
        pct(0.5),
        pct(0.9),
        pct(0.99),
        units.last().copied().unwrap_or(0.0)
    );
    let moving: Vec<f32> = units.iter().copied().filter(|v| *v > 1.0).collect();
    println!("  frames moving {}/{}", moving.len(), units.len());
    if !moving.is_empty() {
        let mut mv = moving;
        mv.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!(
            "  while moving: median {:.0}   p90 {:.0}   max {:.0}",
            mv[mv.len() / 2],
            mv[((mv.len() - 1) as f64 * 0.9) as usize],
            mv.last().copied().unwrap_or(0.0)
        );
    }
}

fn trace(s: &Style, act: Act, speed: f32) {
    let mut a = Animator::new();
    configure(&mut a, s);
    a.gait = if act == Act::Run {
        (speed / 120.0).clamp(2.0, 3.4)
    } else {
        (speed / 55.0).clamp(1.1, 2.6)
    };
    a.play(act, true);
    let mut bodyX = 0.0f32;
    let mut footX: HashMap<usize, Vec<f32>> = HashMap::new();
    let mut footY: HashMap<usize, Vec<f32>> = HashMap::new();
    for _ in 0..120 {
        bodyX += speed * dt;
        a.speed = speed;
        a.step(dt);
        let fr = buildRig(
            &a.goalPose(),
            s,
            0.0,
            a.eyes(),
            -1.0,
            a.time,
            1.0,
            false,
            a.speed,
            a.gait,
            a.phase,
            false,
        );
        for (idx, pr) in fr.prims.iter().enumerate() {
            if pr.info.x == Part::Paw.rawValue() || pr.info.x == Part::Hoof.rawValue() {
                footX.entry(idx).or_default().push((pr.a.x + pr.b.x) * 0.5 + bodyX);
                footY.entry(idx).or_default().push((pr.a.y + pr.b.y) * 0.5);
            }
        }
    }
    println!(
        "character {} action {} speed {} gait {} drift {}",
        s.short_name(),
        act.rawValue(),
        speed as i32,
        a.gait,
        a.drift
    );
    let mut keys: Vec<usize> = footX.keys().copied().collect();
    keys.sort();
    for idx in keys {
        let xs = &footX[&idx];
        let ys = &footY[&idx];
        let lowest = ys.iter().cloned().reduce(f32::min).unwrap_or(0.0);
        println!("  foot {}:", idx);
        for i in 0..xs.len() {
            let v = if i > 0 { (xs[i] - xs[i - 1]) / dt } else { 0.0 };
            let on = ys[i] <= lowest + 0.75;
            println!(
                "    f{:3} x={:7.2} y={:7.2} v={:7.1} {}",
                i,
                xs[i],
                ys[i],
                v,
                if on { "PLANT" } else { "air  " }
            );
        }
    }
}

/// Runs the measurement named by `mode`.
pub fn run(mode: &str) {
    let list: Vec<&Style> = builtins()
        .iter()
        .filter(|s| s.animal != Animal::Picture)
        .collect();
    if mode == "summary" {
        let mut rows: Vec<(String, f64, f64, f64, f64)> = Vec::new();
        for s in &list {
            if legless(s) {
                continue;
            }
            let walk = measure(s, Act::Walk, 100.0);
            let run = measure(s, Act::Run, 260.0);
            rows.push((
                s.short_name(),
                walk.slip.max(run.slip),
                walk.air,
                run.air,
                run.jerk,
            ));
        }
        rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        println!("character            slip    walkAir  runAir   runJerk");
        for r in &rows {
            println!(
                "{:<16} {:6.2}  {:6.1}%  {:6.1}%  {:8.0}",
                r.0,
                r.1,
                r.2 * 100.0,
                r.3 * 100.0,
                r.4
            );
        }
        let bad = rows.iter().filter(|r| r.1 > 12.0).count();
        println!(
            "\ncharacters with visible foot slip (>12 units/s): {} of {}",
            bad,
            rows.len()
        );
        // Idle is not part of the slip table. Catalogue animals used to
        // cycle their feet while standing, so this records the leftover
        // horizontal travel of a planted idle foot.
        let mut idleWorst = 0.0_f64;
        let mut idleName = String::new();
        for s in &list {
            if legless(s) || s.animal.is_bespoke() {
                continue;
            }
            let travel = idle_foot_travel(s);
            if travel > idleWorst {
                idleWorst = travel;
                idleName = s.short_name();
            }
        }
        println!(
            "catalogue idle foot travel: worst {:.2} ({})",
            idleWorst, idleName
        );
    } else if mode == "speed" {
        followSpeedReport();
    } else if let Some(rest) = mode.strip_prefix("trace:") {
        let parts: Vec<&str> = rest.split(',').map(|s| s.trim()).collect();
        let nm = parts.first().copied().unwrap_or("");
        let act = if parts.get(1) == Some(&"run") {
            Act::Run
        } else {
            Act::Walk
        };
        let sp: f32 = parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(100.0);
        for s in &list {
            if s.short_name() == nm || s.id == nm {
                trace(s, act, sp);
            }
        }
    } else if mode == "overshoot" {
        println!("character        overshoot");
        for s in &list {
            println!("{:<16} {:8.2}", s.short_name(), overshoot(s));
        }
    } else {
        let names: Vec<&str> = mode.split(',').map(|s| s.trim()).collect();
        println!("character      action  speed   gait  cycle  slip   air%  stride   jerk");
        for s in &list {
            if names.contains(&s.short_name().as_str())
                || names.contains(&s.id.as_str())
                || names.contains(&s.animal.raw_value())
            {
                for (act, speed) in [
                    (Act::Walk, 100.0f32),
                    (Act::Run, 260.0),
                    (Act::Walk, 950.0),
                    (Act::Idle, 0.0),
                ] {
                    let m = measure(s, act, speed);
                    println!(
                        "{:<14} {:<7} {:5.0} {:5.2} {:6.2} {:6.2} {:6.1} {:8.1} {:8.0}",
                        s.short_name(),
                        act.rawValue(),
                        speed,
                        m.gait,
                        m.cycle,
                        m.slip,
                        m.air * 100.0,
                        m.stride,
                        m.jerk
                    );
                }
            }
        }
    }
}
