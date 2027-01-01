//! Hero powers: lightning, fire, ice, quake, shadow and stars.
//!
//! Ported from the upstream `Powers.swift` particle rules. Drawing is done
//! with Core Graphics. The workshop preview keeps sparks on the character
//! canvas; the desktop overlay steps the same simulation in screen points so
//! a running trail is not clipped to the pet window.

use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGContext;

use crate::pose::Act;
use crate::rig::hex_rgba;
use crate::style::{Animal, Power, Style};

#[derive(Copy, Clone)]
enum Glow {
    Bolt,
    Flame,
    Flake,
    Star,
    Ring,
    Smoke,
    Rock,
}

struct Bit {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    age: f64,
    life: f64,
    r: f64,
    grow: f64,
    turn: f64,
    spin: f64,
    kind: Glow,
    color: [f32; 4],
    fall: f64,
    floor: f64,
}

struct Arc {
    pts: Vec<(f64, f64)>,
    age: f64,
    life: f64,
    w: f64,
    color: [f32; 4],
}

struct Trail {
    x: f64,
    y: f64,
    t: f64,
    on: bool,
}

/// One hero's leftover sparks.
pub struct Powers {
    bits: Vec<Bit>,
    arcs: Vec<Arc>,
    trail: Vec<Trail>,
    clock: f64,
    owed: f64,
    next_idle: f64,
    strands: Vec<Vec<f64>>,
    strand_at: f64,
    kind: Power,
    rng: u64,
    drift_x: f64,
    drift_y: f64,
    cue: Option<Act>,
    scale: f64,
}

impl Powers {
    pub fn new() -> Powers {
        Powers {
            bits: Vec::new(),
            arcs: Vec::new(),
            trail: Vec::new(),
            clock: 0.0,
            owed: 0.0,
            next_idle: 1.5,
            strands: Vec::new(),
            strand_at: 0.0,
            kind: Power::None,
            rng: 0xC0FFEE_u64,
            drift_x: 0.0,
            drift_y: 0.0,
            cue: None,
            scale: 1.0,
        }
    }

    pub fn empty(&self) -> bool {
        self.bits.is_empty() && self.arcs.is_empty() && !self.trail.iter().any(|t| t.on)
    }

    pub fn set_drift(&mut self, dx: f64, dy: f64) {
        self.drift_x = dx;
        self.drift_y = dy;
    }

    pub fn set_cue(&mut self, cue: Option<Act>) {
        self.cue = cue;
    }

    fn r(&mut self, a: f64, b: f64) -> f64 {
        self.rng = self.rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let u = ((self.rng >> 33) as f64) / ((1u64 << 31) as f64);
        a + (b - a) * u
    }

    fn color(hex: &str, a: f32) -> [f32; 4] {
        let v = hex_rgba(hex);
        [v.x, v.y, v.z, a]
    }

    fn clear(&mut self) {
        self.bits.clear();
        self.arcs.clear();
        self.trail.clear();
    }

    /// Advances the sparks. `feet` and `paw` are points in the same space, y up.
    /// `scale` is points per rig unit.
    pub fn step(
        &mut self,
        dt: f64,
        s: &Style,
        feet: (f64, f64),
        scale: f64,
        act: Act,
        paw: (f64, f64),
        quiet: bool,
    ) {
        let power = if s.animal == Animal::Picture {
            Power::None
        } else {
            s.hero
        };
        if power != self.kind {
            self.clear();
            self.kind = power;
        }
        self.clock += dt;
        let d = dt;
        let k = scale.max(0.05);
        self.scale = k;
        let drift_x = self.drift_x;
        let drift_y = self.drift_y;
        for b in &mut self.bits {
            b.age += dt;
            b.vy -= b.fall * k * d;
            b.x += (b.vx + drift_x) * d;
            b.y += (b.vy + drift_y) * d;
            if b.fall > 0.0 && b.y < b.floor {
                b.y = b.floor;
                b.vy *= -0.35;
                b.vx *= 0.6;
            }
            let f = (-2.2 * dt).exp();
            b.vx *= f;
            if b.fall == 0.0 {
                b.vy *= f;
            }
            b.r += b.grow * k * d;
            b.turn += b.spin * d;
        }
        self.bits.retain(|b| b.age < b.life && b.r > 0.0);
        for a in &mut self.arcs {
            a.age += dt;
            for p in &mut a.pts {
                p.0 += drift_x * d;
                p.1 += drift_y * d;
            }
        }
        self.arcs.retain(|a| a.age < a.life);
        for t in &mut self.trail {
            t.x += drift_x * d;
            t.y += drift_y * d;
        }
        self.trail.retain(|t| self.clock - t.t <= 0.34);

        let cue = self.cue.take();
        if power == Power::None || quiet {
            return;
        }

        let feet_x = feet.0;
        let feet_y = feet.1;
        let last = self.trail.last().map(|t| (t.x, t.y)).unwrap_or((feet_x, feet_y));
        let dx = feet_x - last.0;
        let dy = feet_y - last.1;
        let dist = dx.hypot(dy);
        let speed = dist / d.max(0.001) / k;
        let fast = act == Act::Run || ((act == Act::Drag || act == Act::Walk) && speed > 170.0);
        self.trail.push(Trail {
            x: feet_x,
            y: feet_y,
            t: self.clock,
            on: fast,
        });
        let body = (feet_x, feet_y + 30.0 * k);
        let main = Self::color(&s.accent, 1.0);
        let second = Self::color(&s.accessory_color, 1.0);

        if fast && power != Power::Lightning && dist < 600.0 {
            let gap = if power == Power::Fire {
                3.2
            } else if power == Power::Shadow {
                4.5
            } else {
                6.0
            };
            self.owed += (dist / k / gap + 0.25).min(16.0);
            while self.owed >= 1.0 {
                self.owed -= 1.0;
                let u = self.r(0.0, 1.0);
                let at = (
                    last.0 + dx * u + self.r(-9.0, 9.0) * k,
                    last.1 + dy * u + self.r(8.0, 48.0) * k,
                );
                match power {
                    Power::Fire => self.flame(at, k, main, second),
                    Power::Ice => {
                        if self.r(0.0, 1.0) < 0.55 {
                            let vx = self.r(-20.0, 20.0) * k;
                            let vy = self.r(-25.0, 15.0) * k;
                            let life = self.r(0.6, 1.1);
                            let r = self.r(3.0, 6.5) * k;
                            let turn = self.r(0.0, 3.0);
                            let spin = self.r(-2.0, 2.0);
                            self.bits.push(Bit {
                                x: at.0,
                                y: at.1,
                                vx,
                                vy,
                                age: 0.0,
                                life,
                                r,
                                grow: -1.0,
                                turn,
                                spin,
                                kind: Glow::Flake,
                                color: main,
                                fall: 0.0,
                                floor: f64::NEG_INFINITY,
                            });
                        } else {
                            let y = feet_y + self.r(-2.0, 5.0) * k;
                            let r = self.r(4.0, 8.0) * k;
                            self.bits.push(Bit {
                                x: at.0,
                                y,
                                vx: 0.0,
                                vy: 0.0,
                                age: 0.0,
                                life: 0.9,
                                r,
                                grow: -4.0,
                                turn: 0.0,
                                spin: 0.0,
                                kind: Glow::Smoke,
                                color: Self::color("EAF8FF", 0.55),
                                fall: 0.0,
                                floor: f64::NEG_INFINITY,
                            });
                        }
                    }
                    Power::Quake => {
                        if self.r(0.0, 1.0) < 0.35 {
                            let vx = self.r(-60.0, 60.0) * k;
                            let vy = self.r(60.0, 150.0) * k;
                            let floor = feet_y + self.r(-6.0, 4.0) * k;
                            self.rock((at.0, feet_y + 3.0 * k), k, vx, vy, floor);
                        } else {
                            let y = feet_y + self.r(0.0, 6.0) * k;
                            let vx = self.r(-14.0, 14.0) * k;
                            let vy = self.r(5.0, 24.0) * k;
                            let r = self.r(4.0, 8.0) * k;
                            self.bits.push(Bit {
                                x: at.0,
                                y,
                                vx,
                                vy,
                                age: 0.0,
                                life: 0.55,
                                r,
                                grow: 12.0,
                                turn: 0.0,
                                spin: 0.0,
                                kind: Glow::Smoke,
                                color: Self::color("CBB79C", 0.5),
                                fall: 0.0,
                                floor: f64::NEG_INFINITY,
                            });
                        }
                    }
                    Power::Shadow => self.smoke(at, k, main, second),
                    Power::Stars => {
                        let vx = self.r(-18.0, 18.0) * k;
                        let vy = self.r(-18.0, 18.0) * k;
                        let life = self.r(0.5, 1.0);
                        let r = self.r(6.0, 13.0) * k;
                        let turn = self.r(-0.4, 0.4);
                        let spin = self.r(-1.0, 1.0);
                        let color = if self.r(0.0, 1.0) < 0.65 { main } else { second };
                        self.bits.push(Bit {
                            x: at.0,
                            y: at.1,
                            vx,
                            vy,
                            age: 0.0,
                            life,
                            r,
                            grow: -7.0,
                            turn,
                            spin,
                            kind: Glow::Star,
                            color,
                            fall: 0.0,
                            floor: f64::NEG_INFINITY,
                        });
                    }
                    _ => {}
                }
            }
        }

        if self.clock - self.strand_at > 0.045 {
            self.strand_at = self.clock;
            self.strands = (0..4)
                .map(|_| (0..64).map(|_| self.r(-1.0, 1.0)).collect())
                .collect();
        }

        if let Some(c) = cue {
            if matches!(c, Act::LeftPaw | Act::RightPaw | Act::BothPaws) {
                let big = if c == Act::BothPaws { 1.5 } else { 1.0 };
                self.burst(paw, k, main, second, big, feet_y);
            }
            if c == Act::Meow || c == Act::Fall {
                self.burst(body, k, main, second, 1.3, feet_y);
            }
        }

        if (act == Act::Idle || act == Act::Sit) && self.clock > self.next_idle {
            self.next_idle = self.clock + self.r(0.35, 1.1);
            let side = if self.r(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
            let at = (
                body.0 + side * self.r(16.0, 34.0) * k,
                body.1 + self.r(-18.0, 26.0) * k,
            );
            match power {
                Power::Lightning => {
                    let bx = at.0 + side * self.r(8.0, 20.0) * k;
                    let by = at.1 + self.r(-20.0, 20.0) * k;
                    let color = if self.r(0.0, 1.0) < 0.5 { main } else { second };
                    self.arc(at, (bx, by), 1.0 * k, 0.16, color, k);
                }
                Power::Fire => self.flame(at, k * 0.7, main, second),
                Power::Ice => {
                    let vx = self.r(-6.0, 6.0) * k;
                    self.bits.push(Bit {
                        x: at.0,
                        y: at.1 + 26.0 * k,
                        vx,
                        vy: -22.0 * k,
                        age: 0.0,
                        life: 1.6,
                        r: 4.0 * k,
                        grow: -1.5,
                        turn: 0.0,
                        spin: 1.0,
                        kind: Glow::Flake,
                        color: main,
                        fall: 0.0,
                        floor: f64::NEG_INFINITY,
                    });
                }
                Power::Shadow => self.smoke((at.0, feet_y + 6.0 * k), k * 0.8, main, second),
                Power::Stars => {
                    self.bits.push(Bit {
                        x: at.0,
                        y: at.1,
                        vx: 0.0,
                        vy: 9.0 * k,
                        age: 0.0,
                        life: 0.9,
                        r: 9.0 * k,
                        grow: -5.0,
                        turn: 0.0,
                        spin: 0.8,
                        kind: Glow::Star,
                        color: main,
                        fall: 0.0,
                        floor: f64::NEG_INFINITY,
                    });
                }
                _ => {}
            }
        }
    }

    fn flame(&mut self, p: (f64, f64), k: f64, a: [f32; 4], b: [f32; 4]) {
        let vx = self.r(-14.0, 14.0) * k;
        let vy = self.r(28.0, 85.0) * k;
        let life = self.r(0.3, 0.62);
        let r = self.r(9.0, 17.0) * k;
        let color = if self.r(0.0, 1.0) < 0.6 { a } else { b };
        self.bits.push(Bit {
            x: p.0,
            y: p.1,
            vx,
            vy,
            age: 0.0,
            life,
            r,
            grow: -20.0,
            turn: 0.0,
            spin: 0.0,
            kind: Glow::Flame,
            color,
            fall: 0.0,
            floor: f64::NEG_INFINITY,
        });
    }

    fn smoke(&mut self, p: (f64, f64), k: f64, a: [f32; 4], b: [f32; 4]) {
        let mut c = if self.r(0.0, 1.0) < 0.7 { b } else { a };
        c[3] = 0.55;
        let vx = self.r(-16.0, 16.0) * k;
        let vy = self.r(2.0, 26.0) * k;
        let life = self.r(0.5, 0.95);
        let r = self.r(9.0, 16.0) * k;
        let turn = self.r(0.0, 6.0);
        let spin = self.r(-2.0, 2.0);
        self.bits.push(Bit {
            x: p.0,
            y: p.1,
            vx,
            vy,
            age: 0.0,
            life,
            r,
            grow: 12.0,
            turn,
            spin,
            kind: Glow::Smoke,
            color: c,
            fall: 0.0,
            floor: f64::NEG_INFINITY,
        });
    }

    fn rock(&mut self, p: (f64, f64), k: f64, vx: f64, vy: f64, floor: f64) {
        let life = self.r(0.55, 0.9);
        let r = self.r(4.0, 8.0) * k;
        let turn = self.r(0.0, 6.0);
        let spin = self.r(-9.0, 9.0);
        self.bits.push(Bit {
            x: p.0,
            y: p.1,
            vx,
            vy,
            age: 0.0,
            life,
            r,
            grow: -1.0,
            turn,
            spin,
            kind: Glow::Rock,
            color: Self::color("8B7B6B", 1.0),
            fall: 620.0,
            floor,
        });
    }

    fn arc(&mut self, a: (f64, f64), b: (f64, f64), w: f64, life: f64, c: [f32; 4], k: f64) {
        let n = 7;
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let l = dx.hypot(dy).max(1.0);
        let mut pts = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let u = i as f64 / n as f64;
            let j = if i == 0 || i == n {
                0.0
            } else {
                self.r(-1.0, 1.0) * (9.0 * k).min(l * 0.2)
            };
            pts.push((a.0 + dx * u - dy / l * j, a.1 + dy * u + dx / l * j));
        }
        self.arcs.push(Arc {
            pts,
            age: 0.0,
            life,
            w,
            color: c,
        });
    }

    fn burst(&mut self, p: (f64, f64), k: f64, a: [f32; 4], b: [f32; 4], big: f64, floor: f64) {
        let n = |m: f64| (m * big).round() as i32;
        match self.kind {
            Power::Lightning => {
                let count = n(7.0);
                let off = self.r(0.0, 6.0);
                for i in 0..count {
                    let g = off + i as f64 / count as f64 * std::f64::consts::TAU + self.r(-0.2, 0.2);
                    let l = self.r(26.0, 52.0) * k * big;
                    let color = if i % 2 == 0 { a } else { b };
                    let life = self.r(0.14, 0.3);
                    self.arc(
                        p,
                        (p.0 + g.cos() * l, p.1 + g.sin() * l * 0.75),
                        1.5 * k,
                        life,
                        color,
                        k,
                    );
                }
                self.bits.push(Bit {
                    x: p.0,
                    y: p.1,
                    vx: 0.0,
                    vy: 0.0,
                    age: 0.0,
                    life: 0.22,
                    r: 6.0 * k,
                    grow: 130.0 * big,
                    turn: 0.0,
                    spin: 0.0,
                    kind: Glow::Ring,
                    color: a,
                    fall: 0.0,
                    floor: f64::NEG_INFINITY,
                });
            }
            Power::Fire => {
                let count = n(16.0);
                let off = self.r(0.0, 6.0);
                for i in 0..count {
                    let g = off + i as f64 / count as f64 * std::f64::consts::TAU + self.r(-0.2, 0.2);
                    self.flame(p, k, a, b);
                    let vx = g.cos() * self.r(50.0, 130.0) * k * big;
                    let vy = g.sin() * self.r(30.0, 80.0) * k * big + 35.0 * k;
                    if let Some(bit) = self.bits.last_mut() {
                        bit.vx = vx;
                        bit.vy = vy;
                    }
                }
            }
            Power::Ice => {
                let count = n(8.0);
                let off = self.r(0.0, 6.0);
                for i in 0..count {
                    let g = off + i as f64 / count as f64 * std::f64::consts::TAU + self.r(-0.2, 0.2);
                    let l = self.r(16.0, 30.0) * k * big;
                    self.arcs.push(Arc {
                        pts: vec![p, (p.0 + g.cos() * l, p.1 + g.sin() * l * 0.7)],
                        age: 0.0,
                        life: 0.4,
                        w: 2.6 * k,
                        color: a,
                    });
                }
                let off = self.r(0.0, 6.0);
                for i in 0..count {
                    let g = off + i as f64 / count as f64 * std::f64::consts::TAU + self.r(-0.2, 0.2);
                    let vx = g.cos() * self.r(40.0, 110.0) * k;
                    let vy = g.sin() * self.r(30.0, 80.0) * k + 20.0 * k;
                    let r = self.r(4.0, 7.0) * k;
                    let spin = self.r(-4.0, 4.0);
                    self.bits.push(Bit {
                        x: p.0,
                        y: p.1,
                        vx,
                        vy,
                        age: 0.0,
                        life: 0.75,
                        r,
                        grow: -3.0,
                        turn: 0.0,
                        spin,
                        kind: Glow::Flake,
                        color: a,
                        fall: 0.0,
                        floor: f64::NEG_INFINITY,
                    });
                }
            }
            Power::Quake => {
                for i in 0..2 {
                    self.bits.push(Bit {
                        x: p.0,
                        y: p.1,
                        vx: 0.0,
                        vy: 0.0,
                        age: 0.0,
                        life: 0.42 + i as f64 * 0.14,
                        r: (4.0 + i as f64 * -2.0) * k + 1.0,
                        grow: (120.0 - i as f64 * 35.0) * big,
                        turn: 0.0,
                        spin: 0.0,
                        kind: Glow::Ring,
                        color: if i == 0 { a } else { b },
                        fall: 0.0,
                        floor: f64::NEG_INFINITY,
                    });
                }
                let count = n(9.0);
                let off = self.r(0.0, 6.0);
                for i in 0..count {
                    let g = off + i as f64 / count as f64 * std::f64::consts::TAU + self.r(-0.2, 0.2);
                    let vx = g.cos() * self.r(50.0, 130.0) * k;
                    let vy = self.r(110.0, 230.0) * k * big;
                    let fl = floor + self.r(-10.0, 4.0) * k;
                    self.rock(p, k, vx, vy, fl);
                }
            }
            Power::Shadow => {
                let count = n(12.0);
                let off = self.r(0.0, 6.0);
                for i in 0..count {
                    let g = off + i as f64 / count as f64 * std::f64::consts::TAU + self.r(-0.2, 0.2);
                    self.smoke(p, k, a, b);
                    let vx = g.cos() * self.r(40.0, 100.0) * k * big;
                    let vy = g.sin() * self.r(25.0, 60.0) * k * big;
                    if let Some(bit) = self.bits.last_mut() {
                        bit.vx = vx;
                        bit.vy = vy;
                    }
                }
            }
            Power::Stars => {
                let count = n(12.0);
                let off = self.r(0.0, 6.0);
                for i in 0..count {
                    let g = off + i as f64 / count as f64 * std::f64::consts::TAU + self.r(-0.2, 0.2);
                    let vx = g.cos() * self.r(60.0, 150.0) * k * big;
                    let vy = g.sin() * self.r(50.0, 110.0) * k * big;
                    let life = self.r(0.45, 0.8);
                    let r = self.r(8.0, 15.0) * k;
                    let turn = self.r(-0.5, 0.5);
                    let spin = self.r(-2.0, 2.0);
                    self.bits.push(Bit {
                        x: p.0,
                        y: p.1,
                        vx,
                        vy,
                        age: 0.0,
                        life,
                        r,
                        grow: -9.0,
                        turn,
                        spin,
                        kind: Glow::Star,
                        color: if i % 3 == 0 { b } else { a },
                        fall: 0.0,
                        floor: f64::NEG_INFINITY,
                    });
                }
            }
            Power::None => {}
        }
    }

    /// Axis-aligned bounds of everything currently visible, in the same space as `step`.
    pub fn bounds(&self) -> Option<(f64, f64, f64, f64)> {
        if self.empty() {
            return None;
        }
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        let mut grow = |x: f64, y: f64, r: f64| {
            min_x = min_x.min(x - r);
            min_y = min_y.min(y - r);
            max_x = max_x.max(x + r);
            max_y = max_y.max(y + r);
        };
        for b in &self.bits {
            grow(b.x, b.y, b.r.max(4.0) * 1.6);
        }
        for a in &self.arcs {
            for p in &a.pts {
                grow(p.0, p.1, a.w * 3.0);
            }
        }
        for t in &self.trail {
            if t.on {
                grow(t.x, t.y, 56.0 * self.scale);
            }
        }
        if min_x.is_finite() {
            Some((min_x, min_y, max_x, max_y))
        } else {
            None
        }
    }

    /// Paints the current sparks. `origin` is subtracted so the picture can sit in a window.
    pub fn draw(&self, c: &CGContext, s: &Style, origin: (f64, f64)) {
        CGContext::save_g_state(Some(c));
        CGContext::translate_ctm(Some(c), -origin.0, -origin.1);
        let k = self.scale;
        let main = Self::color(&s.accent, 1.0);
        let second = Self::color(&s.accessory_color, 1.0);
        if self.kind == Power::Lightning && self.trail.len() > 2 && self.strands.len() == 4 {
            let mut path: Vec<((f64, f64), f64)> = Vec::new();
            let mut carry = 0.0;
            let gap = 13.0 * k;
            for i in (1..self.trail.len()).rev() {
                if !self.trail[i].on {
                    continue;
                }
                let a = (self.trail[i].x, self.trail[i].y);
                let b = (self.trail[i - 1].x, self.trail[i - 1].y);
                let l = (b.0 - a.0).hypot(b.1 - a.1);
                if l <= 0.01 || l >= 900.0 {
                    continue;
                }
                while carry <= l && path.len() < 62 {
                    let u = carry / l;
                    path.push((
                        (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u),
                        self.clock - self.trail[i].t,
                    ));
                    carry += gap;
                }
                carry -= l;
            }
            if path.len() > 1 {
                for (n, high) in [50.0, 34.0, 20.0, 8.0].into_iter().enumerate() {
                    for i in 0..path.len() - 1 {
                        let f = (1.0 - path[i].1 / 0.34).max(0.0);
                        let g = (1.0 - path[i + 1].1 / 0.34).max(0.0);
                        if f <= 0.02 {
                            break;
                        }
                        let mut col = if n % 2 == 0 { main } else { second };
                        col[3] = (f * 1.6).min(1.0) as f32;
                        let w = if n == 1 { 3.0 } else { 2.0 };
                        let p0 = strand_at(&self.strands, n, i, path[i].0, high, k);
                        let p1 = strand_at(&self.strands, n, i + 1, path[i + 1].0, high, k);
                        stroke(c, p0, p1, w * k * f, col);
                        if i > 1 && self.strands[(n + 2) % 4][i].abs() > 0.86 {
                            let q = p0;
                            let tip = (
                                q.0 + self.strands[n][i + 1] * 18.0 * k,
                                q.1 + self.strands[(n + 3) % 4][i] * 20.0 * k,
                            );
                            stroke(c, q, tip, 1.1 * k * f, col);
                        }
                    }
                }
            }
        }
        for b in &self.bits {
            let u = b.age / b.life;
            let mut col = b.color;
            col[3] *= (((1.0 - u) * if matches!(b.kind, Glow::Smoke) { 1.2 } else { 2.2 }).min(1.0)) as f32;
            paint_bit(c, b, col);
        }
        for a in &self.arcs {
            let f = 1.0 - a.age / a.life;
            let mut col = a.color;
            col[3] = (f * 1.8).min(1.0) as f32;
            let n = (a.pts.len() - 1) as f64;
            for i in 0..a.pts.len() - 1 {
                let w0 = a.w * (1.0 - i as f64 / n * 0.8);
                stroke(c, a.pts[i], a.pts[i + 1], w0, col);
            }
        }
        CGContext::restore_g_state(Some(c));
    }
}

fn strand_at(strands: &[Vec<f64>], n: usize, i: usize, p: (f64, f64), high: f64, k: f64) -> (f64, f64) {
    let j = strands[n][i.min(63)];
    let out = (i as f64 / 3.0).min(1.0);
    (
        p.0 + strands[(n + 1) % 4][i.min(63)] * 6.0 * k * out,
        p.1 + (high + j * 11.0 * out) * k,
    )
}

fn set_fill(c: &CGContext, col: [f32; 4]) {
    CGContext::set_rgb_fill_color(Some(c), col[0] as f64, col[1] as f64, col[2] as f64, col[3] as f64);
}

fn set_stroke(c: &CGContext, col: [f32; 4], w: f64) {
    CGContext::set_rgb_stroke_color(Some(c), col[0] as f64, col[1] as f64, col[2] as f64, col[3] as f64);
    CGContext::set_line_width(Some(c), w.max(0.4));
}

fn stroke(c: &CGContext, a: (f64, f64), b: (f64, f64), w: f64, col: [f32; 4]) {
    set_stroke(c, col, w);
    CGContext::begin_path(Some(c));
    CGContext::move_to_point(Some(c), a.0, a.1);
    CGContext::add_line_to_point(Some(c), b.0, b.1);
    CGContext::stroke_path(Some(c));
    set_stroke(c, [1.0, 1.0, 1.0, col[3]], (w * 0.45).max(0.4));
    CGContext::begin_path(Some(c));
    CGContext::move_to_point(Some(c), a.0, a.1);
    CGContext::add_line_to_point(Some(c), b.0, b.1);
    CGContext::stroke_path(Some(c));
}

fn paint_bit(c: &CGContext, b: &Bit, col: [f32; 4]) {
    match b.kind {
        Glow::Bolt => stroke(c, (b.x, b.y), (b.x, b.y), b.r, col),
        Glow::Flame => {
            set_fill(c, col);
            CGContext::fill_ellipse_in_rect(
                Some(c),
                CGRect::new(CGPoint::new(b.x - b.r * 0.55, b.y - b.r * 0.7), CGSize::new(b.r * 1.1, b.r * 1.6)),
            );
            set_fill(c, [1.0, 0.96, 0.72, col[3]]);
            CGContext::fill_ellipse_in_rect(
                Some(c),
                CGRect::new(CGPoint::new(b.x - b.r * 0.22, b.y - b.r * 0.15), CGSize::new(b.r * 0.44, b.r * 0.55)),
            );
        }
        Glow::Flake | Glow::Star => {
            set_stroke(c, col, (b.r * 0.18).max(0.6));
            CGContext::begin_path(Some(c));
            let arms = if matches!(b.kind, Glow::Flake) { 6 } else { 4 };
            for i in 0..arms {
                let a = b.turn + i as f64 * std::f64::consts::TAU / arms as f64;
                CGContext::move_to_point(Some(c), b.x, b.y);
                CGContext::add_line_to_point(Some(c), b.x + a.cos() * b.r, b.y + a.sin() * b.r);
            }
            CGContext::stroke_path(Some(c));
        }
        Glow::Ring => {
            set_stroke(c, col, (b.r * 0.12).max(0.8));
            CGContext::stroke_ellipse_in_rect(
                Some(c),
                CGRect::new(CGPoint::new(b.x - b.r, b.y - b.r * 0.45), CGSize::new(b.r * 2.0, b.r * 0.9)),
            );
        }
        Glow::Smoke => {
            set_fill(c, col);
            CGContext::fill_ellipse_in_rect(
                Some(c),
                CGRect::new(CGPoint::new(b.x - b.r, b.y - b.r * 0.8), CGSize::new(b.r * 2.0, b.r * 1.6)),
            );
        }
        Glow::Rock => {
            set_fill(c, col);
            CGContext::fill_ellipse_in_rect(
                Some(c),
                CGRect::new(CGPoint::new(b.x - b.r, b.y - b.r * 0.8), CGSize::new(b.r * 2.0, b.r * 1.6)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::builtin_by_id;

    #[test]
    fn lightning_paw_leaves_sparks() {
        let s = builtin_by_id("voltpaw").expect("voltpaw");
        let mut p = Powers::new();
        p.set_cue(Some(Act::LeftPaw));
        p.step(1.0 / 60.0, s, (400.0, 300.0), 1.0, Act::Idle, (420.0, 310.0), false);
        assert!(!p.empty());
        assert!(p.bounds().is_some());
    }

    #[test]
    fn quiet_does_not_spawn() {
        let s = builtin_by_id("voltpaw").expect("voltpaw");
        let mut p = Powers::new();
        p.set_cue(Some(Act::LeftPaw));
        p.step(1.0 / 60.0, s, (400.0, 300.0), 1.0, Act::Idle, (420.0, 310.0), true);
        assert!(p.empty());
    }

    #[test]
    fn a_run_leaves_the_trail_behind_the_feet() {
        let s = builtin_by_id("voltpaw").expect("voltpaw");
        let mut p = Powers::new();
        p.step(1.0 / 60.0, s, (100.0, 200.0), 1.0, Act::Run, (120.0, 210.0), false);
        p.step(1.0 / 60.0, s, (180.0, 200.0), 1.0, Act::Run, (200.0, 210.0), false);
        let b = p.bounds().expect("trail");
        assert!(b.0 < 120.0, "trail should reach back toward the first step, got {}", b.0);
        assert!(b.2 > 160.0, "trail should still cover the later feet, got {}", b.2);
    }
}
