//! Decides what the cat does and where it stands.
//!
//! Ported from `Sources/Follower.swift`.
//!
//! Position is the cat's feet, in screen points.

use objc2_core_foundation::CGPoint;

use crate::math::*;
use crate::pose::{Act, Animator};
use crate::rig::projectGround;
use crate::style::{rand_bool, rand_in};

/// A horizontal window title-bar ledge that the pet can perch and patrol on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowLedge {
    pub minX: f64,
    pub maxX: f64,
    pub y: f64,
    /// A side wall is walked up and down. A title bar is walked left and right.
    pub vertical: bool,
    pub minY: f64,
    pub maxY: f64,
}

impl WindowLedge {
    pub fn bar(minX: f64, maxX: f64, y: f64) -> Self {
        WindowLedge {
            minX,
            maxX,
            y,
            vertical: false,
            minY: y,
            maxY: y,
        }
    }

    pub fn wall(x: f64, minY: f64, maxY: f64) -> Self {
        WindowLedge {
            minX: x,
            maxX: x,
            y: minY,
            vertical: true,
            minY,
            maxY,
        }
    }
}

/// One frame of mouse state. The live app reads it from the system; the
/// self-test feeds a script.
#[derive(Clone, Debug, Default)]
pub struct MouseSample {
    pub p: CGPoint,
    pub left: bool,
    pub right: bool,
    pub other: bool,
    pub leftClicks: i32,
    pub rightClicks: i32,
    pub otherClicks: i32,
    pub scroll: f64,
    pub volume: Option<f32>,
    pub busy: bool,
    pub small: bool,
    pub perchLedge: Option<WindowLedge>,
    /// Where the yarn is, if it is on the desktop.
    pub yarn: Option<CGPoint>,
    /// The pet is standing against a screen edge or a side wall.
    pub nearWall: bool,
    /// Heading that faces the nearby wall: π on the left edge, 0 on the right.
    pub wallHeading: Option<f32>,
}

/// Decides what the cat does and where it stands. Position is the cat's
/// feet, in screen points.
pub struct Follower {
    /// The fastest the pet can move, in body units per second.
    ///
    /// Beyond this the legs cannot keep up: the step rate would have to
    /// exceed what a leg can do, and the animal would look like it is
    /// vibrating rather than running. A real animal cannot outrun a flicked
    /// mouse either, so the pet runs at its own top speed and closes the gap
    /// over the next few frames.
    ///
    /// The animator turns this into a step rate, and the stride stays within
    /// what the leg can reach, so the feet stay planted at this speed too.
    pub anim: Animator,
    pub pos: CGPoint,
    pub size: f64,
    pub allowSleep: bool,
    shrink: f64,
    idle: f64,
    gap: f64,
    perched: bool,
    cue: Option<Act>,
    last: Option<CGPoint>,
    trail: Option<CGPoint>,
    velocity: f64,
    wanted: f32,
    downAt: Option<CGPoint>,
    dragging: bool,
    scrollIdle: f64,
    reversals: Vec<(f64, f64)>,
    dirX: f64,
    runX: f64,
    runStart: f64,
    clock: f64,
    cooldown: f64,
    nextStretch: f64,
    patrolDir: f64,
    patrolX: f64,
    perchTime: f64,
    /// How far behind the pointer the pet stands, in body units.
    pub followGap: f64,
    /// How quickly the pet closes the gap.
    pub followSmooth: f64,
    /// Top chase speed, in body units per second.
    pub chaseSpeed: f64,
    /// Seconds of stillness before sleep.
    pub sleepDelay: f64,
    /// Whether idle fidgets play.
    pub fidget: bool,
    /// When true the pet stays put instead of chasing.
    pub waiting: bool,
    /// When true the pet is being dragged.
    pub held: bool,
    /// Where a drag is holding the pet.
    pub holdPos: CGPoint,
    /// Velocity left after a throw, in points per second.
    pub throwVel: (f64, f64),
}

impl Default for Follower {
    fn default() -> Self {
        Self::new()
    }
}

impl Follower {
    /// The fastest the pet can move, in body units per second.
    ///
    /// Beyond this the legs cannot keep up: the step rate would have to
    /// exceed what a leg can do, and the animal would look like it is
    /// vibrating rather than running. A real animal cannot outrun a flicked
    /// mouse either, so the pet runs at its own top speed and closes the gap
    /// over the next few frames.
    ///
    /// The animator turns this into a step rate, and the stride stays within
    /// what the leg can reach, so the feet stay planted at this speed too.
    pub const maxTravelSpeed: f64 = 950.0;

    /// Makes a follower with the pet standing in the middle of the screen.
    pub fn new() -> Follower {
        Follower {
            anim: Animator::new(),
            pos: CGPoint { x: 400.0, y: 400.0 },
            size: 1.0,
            allowSleep: true,
            shrink: 1.0,
            idle: 0.0,
            gap: 0.0,
            perched: false,
            cue: None,
            last: None,
            trail: None,
            velocity: 0.0,
            wanted: -2.3,
            downAt: None,
            dragging: false,
            scrollIdle: 9.0,
            reversals: Vec::new(),
            dirX: 0.0,
            runX: 0.0,
            runStart: 0.0,
            clock: 0.0,
            cooldown: 0.0,
            nextStretch: 14.0,
            patrolDir: 1.0,
            patrolX: 0.0,
            perchTime: 0.0,
            followGap: 33.0,
            followSmooth: 12.0,
            chaseSpeed: 950.0,
            sleepDelay: 40.0,
            fidget: true,
            waiting: false,
            held: false,
            holdPos: CGPoint { x: 400.0, y: 400.0 },
            throwVel: (0.0, 0.0),
        }
    }

    /// The scale the pet is drawn at, which follows the pointer's own size.
    pub fn shrink(&self) -> f64 {
        self.shrink
    }

    /// How long the pointer has been still, in seconds.
    pub fn idle(&self) -> f64 {
        self.idle
    }

    /// How far the pet is from the pointer, in screen points.
    pub fn gap(&self) -> f64 {
        self.gap
    }

    /// Whether the pet is standing on a window's title bar.
    pub fn perched(&self) -> bool {
        self.perched
    }

    /// The thing the pet is reacting to this frame, if any.
    pub fn cue(&self) -> Option<Act> {
        self.cue
    }

    /// Moves the pet to a place, and forgets where it was.
    pub fn jump(&mut self, p: CGPoint) {
        self.pos = p;
        self.last = Some(p);
    }

    /// Runs one frame of the pet's mind.
    pub fn step(&mut self, dt: f64, m: &MouseSample) {
        self.clock += dt;
        self.cooldown -= dt;
        self.cue = None;
        let from = self.last.unwrap_or(m.p);
        self.last = Some(m.p);
        let dx = m.p.x - from.x;
        let moved = (dx * dx + (m.p.y - from.y) * (m.p.y - from.y)).sqrt();
        let wasIdle = self.idle;
        if moved > 0.5
            || m.leftClicks + m.rightClicks + m.otherClicks > 0
            || m.scroll != 0.0
        {
            self.idle = 0.0;
        } else {
            self.idle += dt;
        }
        if self.idle < wasIdle {
            self.nextStretch = rand_in(12.0, 17.0) as f64;
        }
        self.shrink += ((if m.small { 0.62 } else { 1.0 }) - self.shrink)
            * (1.0 - (-12.0 * dt).exp()) as f64;
        let k = self.size * self.shrink;
        let act = self.anim.act;
        self.anim.wallScratch = false;
        // The furthest the pet may travel in one frame, in screen points.
        let maxStep = self.chaseSpeed * k * dt;
        if self.held {
            self.pos = self.holdPos;
            self.anim.play(Act::Drag, false);
            self.anim.step(dt as f32);
            return;
        }
        if self.throwVel.0.hypot(self.throwVel.1) > 8.0 {
            self.pos.x += self.throwVel.0 * dt;
            self.pos.y += self.throwVel.1 * dt;
            self.throwVel.0 *= (1.0 - 3.2 * dt).max(0.0);
            self.throwVel.1 *= (1.0 - 3.2 * dt).max(0.0);
            if self.anim.act != Act::Fall {
                self.anim.play(Act::Fall, true);
            }
            self.anim.step(dt as f32);
            return;
        }
        if self.waiting {
            if self.anim.act != Act::Sit {
                self.anim.play(Act::Sit, true);
            }
            self.anim.step(dt as f32);
            return;
        }

        // Shake: several quick left-right reversals. Speed tells petting from shaking.
        if dx.abs() > 0.35 {
            if dx * self.dirX < 0.0 {
                if self.runX.abs() > 14.0 && self.clock - self.runStart < 0.6 {
                    self.reversals.push((
                        self.clock,
                        self.runX.abs() / (0.01f64).max(self.clock - self.runStart),
                    ));
                }
                self.runX = 0.0;
                self.runStart = self.clock;
            }
            if self.runX == 0.0 {
                self.runStart = self.clock - dt;
            }
            self.runX += dx;
            self.dirX = dx;
        }
        self.reversals.retain(|(at, _)| self.clock - *at <= 1.3);
        let mut shake: Option<Act> = None;
        if self.reversals.len() >= 5 && self.cooldown <= 0.0 && !m.left {
            let v: f64 = self.reversals.iter().map(|(_, s)| *s).sum::<f64>() / self.reversals.len() as f64;
            shake = Some(if v > 1100.0 { Act::ShakeHard } else { Act::ShakeGently });
            self.reversals.clear();
            self.cooldown = 3.0;
        }

        // Window top-bar perching: if pointer rests near a visible window's
        // top bar, hop up & patrol or lie down.
        let canPerch = m.perchLedge.is_some()
            && !m.left
            && !m.right
            && m.leftClicks == 0
            && m.rightClicks == 0
            && m.scroll == 0.0
            && shake.is_none();
        if canPerch {
            let ledge = m.perchLedge.unwrap();
            if self.idle > 0.75 {
                if !self.perched {
                    self.perched = true;
                    if ledge.vertical {
                        self.patrolX = m.p.y.max(ledge.minY).min(ledge.maxY);
                    } else {
                        self.patrolX = m.p.x.max(ledge.minX).min(ledge.maxX);
                    }
                    self.perchTime = 0.0;
                    self.patrolDir = if rand_bool() { 1.0 } else { -1.0 };
                }
                self.perchTime += dt;
                let resting = self.perchTime % 9.0 > 4.2;
                if !resting {
                    self.patrolX += self.patrolDir * 38.0 * dt;
                    if ledge.vertical {
                        if self.patrolX >= ledge.maxY {
                            self.patrolX = ledge.maxY;
                            self.patrolDir = -1.0;
                        } else if self.patrolX <= ledge.minY {
                            self.patrolX = ledge.minY;
                            self.patrolDir = 1.0;
                        }
                        self.wanted = if self.patrolDir > 0.0 {
                            std::f32::consts::FRAC_PI_2
                        } else {
                            -std::f32::consts::FRAC_PI_2
                        };
                    } else {
                        if self.patrolX >= ledge.maxX {
                            self.patrolX = ledge.maxX;
                            self.patrolDir = -1.0;
                        } else if self.patrolX <= ledge.minX {
                            self.patrolX = ledge.minX;
                            self.patrolDir = 1.0;
                        }
                        self.wanted = if self.patrolDir > 0.0 { 0.0 } else { std::f32::consts::PI };
                    }
                } else if ledge.vertical {
                    self.wanted = m.wallHeading.unwrap_or(if cos(self.wanted) <= 0.0 {
                        std::f32::consts::PI
                    } else {
                        0.0
                    });
                } else {
                    self.wanted = if cos(self.wanted) <= 0.0 {
                        -2.35
                    } else {
                        -0.8
                    };
                }
                let goal = if ledge.vertical {
                    CGPoint {
                        x: ledge.minX,
                        y: self.patrolX,
                    }
                } else {
                    CGPoint {
                        x: self.patrolX,
                        y: ledge.y,
                    }
                };
                let ex = goal.x - self.pos.x;
                let ey = goal.y - self.pos.y;
                let err = (ex * ex + ey * ey).sqrt();
                let f = 1.0 - (-8.5 * dt).exp();
                // The pet has a top speed, so the step it takes in one frame is
                // limited. A mouse can be flicked across the screen much faster
                // than an animal can run, and the pet has to run to catch up.
                let step = (err * f).min(maxStep);
                if err > 0.001 {
                    self.pos.x += ex / err * step;
                    self.pos.y += ey / err * step;
                }
                let speed = step / dt;
                let unit = speed / (0.1f64).max(k);
                self.gap = ((m.p.x - self.pos.x).powi(2) + (m.p.y - self.pos.y).powi(2)).sqrt();

                let turn = wrap_angle(self.wanted - self.anim.heading);
                let maxTurn = (dt as f32) * 12.0;
                self.anim.heading = wrap_angle(
                    self.anim.heading
                        + (-maxTurn).max(maxTurn.min(turn * (1.0 - (-12.0 * dt as f32).exp()))),
                );
                self.anim.turnRate = 0.0;
                self.anim.push = 0.0;
                if unit > 18.0 || err > 6.0 * k {
                    self.anim.play(Act::Walk, false);
                    self.anim.gait = (unit / 55.0).max(1.0).min(2.0) as f32;
                } else if self.idle > 40.0 && self.allowSleep {
                    self.anim.play(Act::Sleep, false);
                } else if ledge.vertical {
                    self.anim.wallScratch = true;
                    self.anim.play(Act::Dig, false);
                } else {
                    self.anim.play(Act::LieDown, false);
                }
                self.anim.step(dt as f32);
                return;
            } else {
                self.perched = false;
            }
        } else {
            self.perched = false;
        }

        // Where to look and stand: paws just behind the pointer.
        let reach: f32 = self.followGap as f32;
        let paw = |h: f32| -> CGPoint {
            let g = projectGround(cos(h) * reach, sin(h) * reach);
            CGPoint {
                x: g.x as f64 * k,
                y: g.y as f64 * k - 1.0,
            }
        };
        let chase = if self.waiting {
            self.pos
        } else if let Some(y) = m.yarn {
            if self.idle > 0.45 && !m.left {
                y
            } else {
                m.p
            }
        } else {
            m.p
        };
        let dist = ((chase.x - self.pos.x).powi(2) + (chase.y - self.pos.y).powi(2)).sqrt();
        let tail = self.trail.unwrap_or(chase);
        let pull = CGPoint {
            x: chase.x - tail.x,
            y: chase.y - tail.y,
        };
        let leash = (pull.x * pull.x + pull.y * pull.y).sqrt();
        let reachLeash = 12.0 * k;
        self.trail = Some(tail);
        if leash > reachLeash {
            self.trail = Some(CGPoint {
                x: chase.x - pull.x / leash * reachLeash,
                y: chase.y - pull.y / leash * reachLeash,
            });
            self.wanted = atan2((pull.y as f32) / 0.62, pull.x as f32);
        } else if self.idle > 0.35 && !m.left && act != Act::Fall && act != Act::Purr {
            self.wanted = if cos(self.wanted) <= 0.0 {
                -2.35
            } else {
                -0.8
            };
        }
        let locked = (act == Act::Fall
            || act == Act::Purr
            || act == Act::ShakeGently
            || act == Act::ShakeHard)
            && !self.anim.finished();
        if !locked {
            let mut turn = wrap_angle(self.wanted - self.anim.heading);
            if turn.abs() > 2.2
                && sin(self.wanted) < 0.4
                && sin(self.anim.heading + turn / 2.0) > 0.1
            {
                turn -= if turn > 0.0 {
                    2.0 * std::f32::consts::PI
                } else {
                    -2.0 * std::f32::consts::PI
                };
            }
            let maxTurn = (dt as f32) * 15.0;
            let now = (-maxTurn).max(maxTurn.min(turn * (1.0 - (-18.0 * dt as f32).exp())));
            self.anim.heading = wrap_angle(self.anim.heading + now);
            self.anim.turnRate += (now / dt as f32 - self.anim.turnRate) * (1.0 - (-20.0 * dt as f32).exp());
        } else {
            self.anim.turnRate = 0.0;
        }
        let q = paw(self.anim.heading);
        let goal = CGPoint {
            x: chase.x - q.x,
            y: chase.y - q.y,
        };
        let ex = goal.x - self.pos.x;
        let ey = goal.y - self.pos.y;
        let err = (ex * ex + ey * ey).sqrt();
        self.gap = dist;
        let mut speed: f64 = 0.0;
        if !locked || dist > 260.0 {
            let smooth = if m.left { self.followSmooth + 10.0 } else { self.followSmooth };
            let f = 1.0 - (-smooth * dt).exp();
            // The pet has a top speed. A mouse can be flicked across the
            // screen far faster than an animal can run, and if the pet tried
            // to match it the legs would have to cycle faster than they can,
            // which reads as a vibration rather than a run. So the pet runs at
            // its own top speed and catches up over the next few frames, and
            // the animation speed is the real speed, so the feet stay planted.
            let step = (err * f).min(maxStep);
            if err > 0.001 {
                self.pos.x += ex / err * step;
                self.pos.y += ey / err * step;
            }
            speed = step / dt;
        }
        let unit = speed / k;
        let push = (unit - self.velocity) * (1.0 - (-9.0 * dt).exp());
        self.velocity += push;
        self.anim.push = ((push / dt) / 2200.0).max(-1.0).min(1.0) as f32;

        // Pick the move, most urgent first.
        self.anim.held = m.left || m.right || m.other;
        if m.leftClicks > 0 {
            self.downAt = Some(m.p);
        }
        if !m.left {
            self.downAt = None;
            self.dragging = false;
        } else if let Some(d) = self.downAt {
            if ((m.p.x - d.x).powi(2) + (m.p.y - d.y).powi(2)).sqrt() > 6.0 {
                self.dragging = true;
            }
        }
        self.scrollIdle = if m.scroll != 0.0 {
            0.0
        } else {
            self.scrollIdle + dt
        };
        let moving = unit > 26.0 || err > 9.0 * k;
        if let Some(s) = shake {
            if s == Act::Fall {
                self.anim.heading = if cos(self.anim.heading) <= 0.0 {
                    -2.75
                } else {
                    -0.4
                };
                self.wanted = self.anim.heading;
            }
            self.anim.play(s, true);
            self.cue = Some(s);
        } else if m.leftClicks > 0 {
            self.anim.play(Act::LeftPaw, true);
            self.cue = Some(Act::LeftPaw);
        } else if m.rightClicks > 0 {
            self.anim.play(Act::RightPaw, true);
            self.cue = Some(Act::RightPaw);
        } else if m.otherClicks > 0 {
            self.anim.play(Act::BothPaws, true);
            self.cue = Some(Act::BothPaws);
        } else if self.dragging {
            self.anim.play(Act::Drag, false);
        } else if let Some(v) = m.volume {
            self.anim.loudness = v;
            let again = act == Act::Meow;
            self.anim.play(Act::Meow, true);
            self.cue = Some(Act::Meow);
            if again {
                self.anim.step(0.13);
            }
        } else if act.duration().is_some()
            && !self.anim.finished()
            && !(moving && (act == Act::Stretch || act == Act::Wake) && dist > 70.0 * k)
        {
            // The pet is in the middle of a timed move, so nothing else is
            // started yet.
        } else if self.scrollIdle < 0.32 && (m.scroll.abs() > 0.0 || act == Act::ScrollStretch) {
            if act != Act::ScrollStretch {
                self.cue = Some(Act::ScrollStretch);
            }
            self.anim.play(Act::ScrollStretch, false);
        } else if moving {
            if act == Act::Sleep && self.anim.t > 3.0 && dist < 90.0 * k {
                self.anim.play(Act::Wake, false);
            } else {
                let limit = if act == Act::Run { 190.0 } else { 260.0 };
                self.anim.play(if unit > limit { Act::Run } else { Act::Walk }, false);
            }
        } else if m.busy {
            self.anim.play(Act::Loading, false);
        } else if let Some(y) = m.yarn {
            let yd = (y.x - self.pos.x).hypot(y.y - self.pos.y);
            if yd < 48.0 * k as f64 {
                self.anim.play(Act::Dig, false);
            } else {
                self.anim.play(Act::Walk, false);
            }
        } else if act == Act::Sleep && self.idle < 0.1 {
            self.anim.play(Act::Wake, false);
        } else if self.idle > self.sleepDelay && self.allowSleep {
            self.anim.play(Act::Sleep, false);
        } else if self.fidget && m.nearWall && self.idle > 2.4 {
            self.anim.wallScratch = true;
            self.anim.play(Act::Dig, false);
        } else if self.idle > 6.0 {
            if self.fidget && self.idle > self.nextStretch {
                self.nextStretch = self.idle + rand_in(14.0, 24.0) as f64;
                if rand_bool() {
                    self.anim.play(Act::Dig, true);
                    self.cue = Some(Act::Dig);
                } else {
                    self.anim.play(Act::Stretch, true);
                }
            } else {
                self.anim.play(Act::Sit, false);
            }
        } else {
            self.anim.play(Act::Idle, false);
        }

        // Dig lasts 1.2s, so a wall scratch stays in the timed-move lock after
        // it starts. Keep the wall pose for as long as the pet is still there.
        if self.fidget
            && m.nearWall
            && m.yarn.is_none()
            && self.idle > 2.4
            && self.anim.act == Act::Dig
        {
            self.anim.wallScratch = true;
        }

        self.anim.gait = if self.anim.act == Act::Run {
            (unit / 120.0).max(2.0).min(3.4) as f32
        } else {
            (unit / 55.0).max(1.1).min(2.6) as f32
        };
        // The body speed lets the feet plant where the body actually arrives,
        // which is what stops the feet skating across the ground.
        //
        // The speed is capped at what the legs can actually express. A mouse
        // can be flicked across the screen far faster than an animal can run,
        // and if the animation believed the real number the step rate would
        // run away and the legs would turn into a blur. Capping it means a
        // fast flick looks like a fast sprint instead of a vibration, and the
        // pet still catches up because the follower keeps closing the gap.
        self.anim.speed = unit.min(self.chaseSpeed) as f32;
        if m.scroll != 0.0 {
            self.anim.rollSpeed = ((m.scroll.abs() as f32) * 1.1 + 4.0).max(4.0).min(16.0)
                * if m.scroll > 0.0 { -1.0 } else { 1.0 };
        }
        if self.anim.wallScratch {
            if let Some(h) = m.wallHeading {
                self.wanted = h;
                let turn = wrap_angle(self.wanted - self.anim.heading);
                let maxTurn = (dt as f32) * 15.0;
                let now = (-maxTurn).max(maxTurn.min(turn * (1.0 - (-18.0 * dt as f32).exp())));
                self.anim.heading = wrap_angle(self.anim.heading + now);
            }
        }
        self.anim.step(dt as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_at(x: f64, y: f64) -> MouseSample {
        let mut m = MouseSample::default();
        m.p = CGPoint { x, y };
        m
    }

    #[test]
    fn waiting_keeps_the_pet_still() {
        let mut f = Follower::new();
        f.jump(CGPoint { x: 120.0, y: 140.0 });
        f.waiting = true;
        let m = sample_at(420.0, 140.0);
        for _ in 0..12 {
            f.step(1.0 / 60.0, &m);
        }
        assert!((f.pos.x - 120.0).abs() < 1.5);
        assert!((f.pos.y - 140.0).abs() < 1.5);
    }

    #[test]
    fn held_pet_follows_the_hand() {
        let mut f = Follower::new();
        f.held = true;
        f.holdPos = CGPoint { x: 210.0, y: 180.0 };
        f.step(1.0 / 60.0, &sample_at(400.0, 400.0));
        assert!((f.pos.x - 210.0).abs() < 0.01);
        assert!((f.pos.y - 180.0).abs() < 0.01);
        assert_eq!(f.anim.act, Act::Drag);
    }

    #[test]
    fn thrown_pet_moves_then_slows() {
        let mut f = Follower::new();
        f.jump(CGPoint { x: 100.0, y: 100.0 });
        f.throwVel = (240.0, 0.0);
        f.step(1.0 / 60.0, &sample_at(100.0, 100.0));
        assert!(f.pos.x > 100.0);
        assert_eq!(f.anim.act, Act::Fall);
    }

    #[test]
    fn idle_pet_walks_to_the_yarn() {
        let mut f = Follower::new();
        f.jump(CGPoint { x: 80.0, y: 80.0 });
        let mut m = sample_at(80.0, 80.0);
        m.yarn = Some(CGPoint { x: 260.0, y: 80.0 });
        for _ in 0..40 {
            f.step(1.0 / 60.0, &m);
        }
        assert!(f.pos.x > 120.0);
    }

    #[test]
    fn chase_closes_the_gap() {
        let mut f = Follower::new();
        f.jump(CGPoint { x: 80.0, y: 80.0 });
        let m = sample_at(280.0, 80.0);
        let before = (m.p.x - f.pos.x).hypot(m.p.y - f.pos.y);
        for _ in 0..30 {
            f.step(1.0 / 60.0, &m);
        }
        let after = (m.p.x - f.pos.x).hypot(m.p.y - f.pos.y);
        assert!(after < before);
    }

    #[test]
    fn wall_perch_walks_up_the_edge() {
        let mut f = Follower::new();
        f.jump(CGPoint { x: 40.0, y: 80.0 });
        let mut m = sample_at(36.0, 90.0);
        m.perchLedge = Some(WindowLedge::wall(40.0, 40.0, 360.0));
        for _ in 0..90 {
            f.step(1.0 / 60.0, &m);
        }
        assert!(f.perched());
        assert!((f.pos.x - 40.0).abs() < 8.0);
        assert!(f.pos.y > 100.0 || f.pos.y < 70.0);
    }

    #[test]
    fn wall_perch_rest_scratches() {
        let mut f = Follower::new();
        f.jump(CGPoint { x: 40.0, y: 80.0 });
        let mut m = sample_at(36.0, 90.0);
        m.perchLedge = Some(WindowLedge::wall(40.0, 40.0, 360.0));
        m.nearWall = true;
        m.wallHeading = Some(std::f32::consts::PI);
        f.anim.heading = 0.0;
        for _ in 0..360 {
            f.step(1.0 / 60.0, &m);
        }
        assert!(f.perched());
        assert_eq!(f.anim.act, Act::Dig);
        assert!(f.anim.wallScratch);
        assert!(cos(f.anim.heading) < -0.5);
        assert!(f.anim.pose.fl.z > 18.0);
    }

    #[test]
    fn idle_against_a_wall_scratches() {
        let mut f = Follower::new();
        f.jump(CGPoint { x: 40.0, y: 80.0 });
        let mut m = sample_at(40.0, 80.0);
        m.nearWall = true;
        m.wallHeading = Some(0.0);
        f.anim.heading = std::f32::consts::PI;
        for _ in 0..180 {
            f.step(1.0 / 60.0, &m);
        }
        assert_eq!(f.anim.act, Act::Dig);
        assert!(f.anim.wallScratch);
        assert!(cos(f.anim.heading) > 0.5);
        assert!(f.anim.pose.fl.z > 18.0);
    }

    #[test]
    fn yarn_dig_stays_on_the_ground() {
        let mut f = Follower::new();
        f.jump(CGPoint { x: 40.0, y: 80.0 });
        let mut m = sample_at(40.0, 80.0);
        m.nearWall = true;
        m.wallHeading = Some(std::f32::consts::PI);
        m.yarn = Some(CGPoint { x: 42.0, y: 80.0 });
        for _ in 0..180 {
            f.step(1.0 / 60.0, &m);
        }
        assert_eq!(f.anim.act, Act::Dig);
        assert!(!f.anim.wallScratch);
        assert!(f.anim.pose.fl.z < 18.0);
    }
}
