//! Poses, the action enum and the animator.
//!
//! Ported from `Sources/Pose.swift`. All comments about the motion design are
//! carried over from the Swift source.

use crate::math::*;
use crate::species::{Aspect, EarShape, Extra, Gait, HeadShape, LegStyle, MuzzleShape, SpeciesProfile};
use crate::style::rand_in;

/// One step of a leg that is drawn from the body rather than from the pose's
/// foot joints.
///
/// The leg is planted for most of the cycle, and while it is planted it gives
/// back exactly the distance the body covers, so it stays over the ground. In
/// the rest of the cycle it lifts and reaches forward to the next plant.
pub fn legStep(offset: f32, stride: f32, stance: f32, lift: f32) -> V3 {
    if !(stride > 0.0) {
        return V3(0.0, 0.0, 0.0);
    }
    let u = frac(offset);
    if u < stance {
        // Planted: the leg slides back with the body, so it stays put.
        return V3(-stride * u, 0.0, 0.0);
    }
    // Swinging: the leg lifts and reaches forward to the next plant.
    let q = (u - stance) / max(0.05, 1.0 - stance);
    V3(-stride * stance * (1.0 - smooth(q)), 0.0, lift * sin(std::f32::consts::PI * q))
}

pub fn wrapAngle(a: f32) -> f32 {
    crate::math::wrap_angle(a)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    Idle,
    Walk,
    Run,
    Sit,
    Loading,
    LieDown,
    Sleep,
    Wake,
    LeftPaw,
    RightPaw,
    BothPaws,
    Drag,
    Fall,
    Purr,
    Stretch,
    Meow,
    Roll,
    ScrollStretch,
    Dig,
    ShakeGently,
    ShakeHard,
}

impl Act {
    pub const ALL: [Act; 21] = [
        Act::Idle,
        Act::Walk,
        Act::Run,
        Act::Sit,
        Act::Loading,
        Act::LieDown,
        Act::Sleep,
        Act::Wake,
        Act::LeftPaw,
        Act::RightPaw,
        Act::BothPaws,
        Act::Drag,
        Act::Fall,
        Act::Purr,
        Act::Stretch,
        Act::Meow,
        Act::Roll,
        Act::ScrollStretch,
        Act::Dig,
        Act::ShakeGently,
        Act::ShakeHard,
    ];

    /// Featured actions exposed in Mechanism & Sprite Sheet tabs.
    pub const FEATURED: [Act; 21] = [
        Act::Idle,
        Act::Walk,
        Act::Run,
        Act::Sit,
        Act::Loading,
        Act::LieDown,
        Act::Sleep,
        Act::Wake,
        Act::LeftPaw,
        Act::RightPaw,
        Act::BothPaws,
        Act::Drag,
        Act::Fall,
        Act::Purr,
        Act::Stretch,
        Act::Meow,
        Act::Roll,
        Act::ScrollStretch,
        Act::Dig,
        Act::ShakeGently,
        Act::ShakeHard,
    ];

    /// 12 quick-trigger actions for the Playground tab.
    pub const QUICK_BAR: [Act; 12] = [
        Act::Idle,
        Act::Walk,
        Act::Run,
        Act::Sit,
        Act::LieDown,
        Act::Sleep,
        Act::LeftPaw,
        Act::BothPaws,
        Act::Meow,
        Act::Purr,
        Act::Dig,
        Act::ShakeHard,
    ];

    pub fn featured() -> &'static [Act; 21] {
        &Act::FEATURED
    }

    pub fn quickBar() -> &'static [Act; 12] {
        &Act::QUICK_BAR
    }

    pub fn rawValue(&self) -> &'static str {
        match self {
            Act::Idle => "idle",
            Act::Walk => "walk",
            Act::Run => "run",
            Act::Sit => "sit",
            Act::Loading => "loading",
            Act::LieDown => "lieDown",
            Act::Sleep => "sleep",
            Act::Wake => "wake",
            Act::LeftPaw => "leftPaw",
            Act::RightPaw => "rightPaw",
            Act::BothPaws => "bothPaws",
            Act::Drag => "drag",
            Act::Fall => "fall",
            Act::Purr => "purr",
            Act::Stretch => "stretch",
            Act::Meow => "meow",
            Act::Roll => "roll",
            Act::ScrollStretch => "scrollStretch",
            Act::Dig => "dig",
            Act::ShakeGently => "shakeGently",
            Act::ShakeHard => "shakeHard",
        }
    }

    pub fn from_raw_value(s: &str) -> Option<Act> {
        match s {
            "idle" => Some(Act::Idle),
            "walk" => Some(Act::Walk),
            "run" => Some(Act::Run),
            "sit" => Some(Act::Sit),
            "loading" => Some(Act::Loading),
            "lieDown" => Some(Act::LieDown),
            "sleep" => Some(Act::Sleep),
            "wake" => Some(Act::Wake),
            "leftPaw" => Some(Act::LeftPaw),
            "rightPaw" => Some(Act::RightPaw),
            "bothPaws" => Some(Act::BothPaws),
            "drag" => Some(Act::Drag),
            "fall" => Some(Act::Fall),
            "purr" => Some(Act::Purr),
            "stretch" => Some(Act::Stretch),
            "meow" => Some(Act::Meow),
            "roll" => Some(Act::Roll),
            "scrollStretch" => Some(Act::ScrollStretch),
            "dig" => Some(Act::Dig),
            "shakeGently" => Some(Act::ShakeGently),
            "shakeHard" => Some(Act::ShakeHard),
            _ => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Act::Idle => "待机 · Idle",
            Act::Walk => "散步 · Walk",
            Act::Run => "奔跑 · Run",
            Act::Sit => "坐姿 · Sit",
            Act::Loading => "等待 · Loading",
            Act::LieDown => "趴卧 · Lie down",
            Act::Sleep => "睡觉 · Sleep",
            Act::Wake => "醒来 · Wake up",
            Act::LeftPaw => "左爪 · Left paw",
            Act::RightPaw => "右爪 · Right paw",
            Act::BothPaws => "双爪 · Both paws",
            Act::Drag => "拖拽 · Drag",
            Act::Fall => "旋转摔倒 · Spin & fall",
            Act::Purr => "呼噜转圈 · Purr & turn",
            Act::Stretch => "伸懒腰 · Stretch",
            Act::Meow => "叫声 · Voice",
            Act::Roll => "翻滚 · Roll",
            Act::ScrollStretch => "滚轮拉长 · Scroll stretch",
            Act::Dig => "刨地嗅探 · Dig/sniff",
            Act::ShakeGently => "轻摇 · Shake gently",
            Act::ShakeHard => "剧烈摇晕 · Shake hard",
        }
    }

    pub fn shortLabel(&self) -> &'static str {
        match self {
            Act::Idle => "待机",
            Act::Walk => "散步",
            Act::Run => "奔跑",
            Act::Sit => "坐姿",
            Act::Loading => "等待",
            Act::LieDown => "趴卧",
            Act::Sleep => "睡觉",
            Act::Wake => "醒来",
            Act::LeftPaw => "左爪",
            Act::RightPaw => "右爪",
            Act::BothPaws => "双爪",
            Act::Drag => "拖拽",
            Act::Fall => "摔倒",
            Act::Purr => "呼噜",
            Act::Stretch => "伸懒腰",
            Act::Meow => "叫声",
            Act::Roll => "翻滚",
            Act::ScrollStretch => "拉长",
            Act::Dig => "刨地",
            Act::ShakeGently => "轻摇",
            Act::ShakeHard => "摇晕",
        }
    }

    /// Length of one play; None = lasts as long as the situation does.
    pub fn duration(&self) -> Option<f32> {
        match self {
            Act::LeftPaw | Act::RightPaw => Some(0.42),
            Act::BothPaws => Some(0.5),
            Act::Fall => Some(2.6),
            Act::Purr => Some(2.0),
            Act::Stretch => Some(1.3),
            Act::Wake => Some(0.9),
            Act::Meow => Some(1.1),
            Act::ShakeGently => Some(1.4),
            Act::ShakeHard => Some(2.4),
            Act::Dig => Some(1.2),
            _ => None,
        }
    }

    /// Representative full cycle duration for 24-frame Mechanism scrubbing & Sprite Sheet export.
    pub fn cycleDuration(&self) -> f32 {
        if let Some(d) = self.duration() {
            return d;
        }
        match self {
            Act::Walk | Act::Drag => 0.8,
            Act::Run => 0.55,
            Act::Roll | Act::ScrollStretch => 1.25,
            Act::Dig => 1.2,
            Act::Sleep => 3.6,
            _ => 2.0,
        }
    }
}

/// Joint positions in cat space: x forward, y left, z up, in units where a standing cat is about 100 tall.
/// Plain floats only, so the springs can walk over the memory.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Pose {
    pub hip: V3,
    pub chest: V3,
    pub head: V3,
    pub fl: V3,
    pub fr: V3,
    pub hl: V3,
    pub hr: V3,
    pub tailBase: V3,
    pub headYaw: f32,
    pub headPitch: f32,
    pub headRoll: f32,
    pub earBack: f32,
    pub tailUp: f32,
    pub tailCurl: f32,
    pub tailSide: f32,
    pub tailSideCurl: f32,
    pub rollX: f32,
    pub rollY: f32,
    pub lift: f32,
    pub hipR: f32,
    pub chestR: f32,
    pub eyeOpen: f32,
    pub mouth: f32,
    pub tuck: f32,
    pub squash: f32,
    pub tailWave: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Pose {
            hip: V3(-17.0, 0.0, 33.0),
            chest: V3(11.0, 0.0, 34.0),
            head: V3(23.0, 0.0, 58.0),
            fl: V3(13.0, 7.0, 5.0),
            fr: V3(13.0, -7.0, 5.0),
            hl: V3(-20.0, 7.5, 5.0),
            hr: V3(-20.0, -7.5, 5.0),
            tailBase: V3(-11.0, 0.0, 7.0),
            headYaw: 0.0,
            headPitch: 0.24,
            headRoll: 0.0,
            earBack: 0.0,
            tailUp: 0.98,
            tailCurl: 0.135,
            tailSide: 0.0,
            tailSideCurl: 0.0,
            rollX: 0.0,
            rollY: 0.0,
            lift: 0.0,
            hipR: 14.5,
            chestR: 13.5,
            eyeOpen: 1.0,
            mouth: 0.0,
            tuck: 0.0,
            squash: 0.0,
            tailWave: 0.1,
        }
    }
}

impl Pose {
    /// The spring stiffness per joint while moving.
    pub fn speed() -> Pose {
        // The feet get a much stiffer spring than the body. A foot that is on
        // the ground has to stay exactly where it was put down, and a soft
        // spring always lags a little, which shows up as the foot sliding
        // across the ground. The stiff spring keeps the plant crisp.
        let one = V3::splat(1.0);
        let feet = V3::splat(6.0);
        Pose {
            hip: one,
            chest: one,
            head: one * 0.82,
            fl: feet,
            fr: feet,
            hl: feet,
            hr: feet,
            tailBase: one,
            headYaw: 0.8,
            headPitch: 0.8,
            headRoll: 0.7,
            earBack: 0.95,
            tailUp: 0.55,
            tailCurl: 0.42,
            tailSide: 0.5,
            tailSideCurl: 0.4,
            rollX: 0.8,
            rollY: 0.8,
            lift: 1.0,
            hipR: 1.0,
            chestR: 1.0,
            eyeOpen: 2.0,
            mouth: 1.4,
            tuck: 1.2,
            squash: 0.9,
            tailWave: 0.6,
        }
    }

    /// The damping per joint while calm.
    pub fn calm() -> Pose {
        let feet = V3::splat(1.0);
        let body = V3::splat(0.68);
        Pose {
            hip: body,
            chest: body,
            head: V3::splat(0.55),
            fl: feet,
            fr: feet,
            hl: feet,
            hr: feet,
            tailBase: V3::splat(1.0),
            headYaw: 0.6,
            headPitch: 0.5,
            headRoll: 0.5,
            earBack: 0.35,
            tailUp: 0.75,
            tailCurl: 0.7,
            tailSide: 0.5,
            tailSideCurl: 0.55,
            rollX: 0.8,
            rollY: 1.0,
            lift: 0.8,
            hipR: 0.6,
            chestR: 0.6,
            eyeOpen: 1.0,
            mouth: 0.7,
            tuck: 1.0,
            squash: 0.34,
            tailWave: 1.0,
        }
    }

    /// The pose with every float zeroed.
    pub fn still() -> Pose {
        let mut p = Pose::default();
        let mut f = p.flatten();
        for i in 0..f.len() {
            f[i] = 0.0;
        }
        p.unflatten(&f);
        p
    }

    /// The struct's 42 floats in declaration order: the 8 V3 joints, then the
    /// 18 scalars. Swift walked the raw memory, which is the same layout.
    pub fn flatten(&self) -> [f32; 42] {
        [
            self.hip.x, self.hip.y, self.hip.z,
            self.chest.x, self.chest.y, self.chest.z,
            self.head.x, self.head.y, self.head.z,
            self.fl.x, self.fl.y, self.fl.z,
            self.fr.x, self.fr.y, self.fr.z,
            self.hl.x, self.hl.y, self.hl.z,
            self.hr.x, self.hr.y, self.hr.z,
            self.tailBase.x, self.tailBase.y, self.tailBase.z,
            self.headYaw, self.headPitch, self.headRoll, self.earBack,
            self.tailUp, self.tailCurl, self.tailSide, self.tailSideCurl,
            self.rollX, self.rollY, self.lift, self.hipR,
            self.chestR, self.eyeOpen, self.mouth, self.tuck,
            self.squash, self.tailWave,
        ]
    }

    pub fn unflatten(&mut self, f: &[f32; 42]) {
        self.hip = V3(f[0], f[1], f[2]);
        self.chest = V3(f[3], f[4], f[5]);
        self.head = V3(f[6], f[7], f[8]);
        self.fl = V3(f[9], f[10], f[11]);
        self.fr = V3(f[12], f[13], f[14]);
        self.hl = V3(f[15], f[16], f[17]);
        self.hr = V3(f[18], f[19], f[20]);
        self.tailBase = V3(f[21], f[22], f[23]);
        self.headYaw = f[24];
        self.headPitch = f[25];
        self.headRoll = f[26];
        self.earBack = f[27];
        self.tailUp = f[28];
        self.tailCurl = f[29];
        self.tailSide = f[30];
        self.tailSideCurl = f[31];
        self.rollX = f[32];
        self.rollY = f[33];
        self.lift = f[34];
        self.hipR = f[35];
        self.chestR = f[36];
        self.eyeOpen = f[37];
        self.mouth = f[38];
        self.tuck = f[39];
        self.squash = f[40];
        self.tailWave = f[41];
    }

    pub fn spring(a: &mut Pose, v: &mut Pose, goal: &Pose, rate: f32, dt: f32) {
        let steps = max(1.0, (dt * 240.0).ceil()) as i32;
        let h = dt / steps as f32;
        let sp = Pose::speed();
        let ca = Pose::calm();
        let mut x = a.flatten();
        let mut u = v.flatten();
        let g = goal.flatten();
        let s = sp.flatten();
        let c = ca.flatten();
        for i in 0..x.len() {
            let w = rate * s[i];
            // The step is taken in small enough pieces that the
            // integration cannot go unstable, and the velocity is
            // capped so that a single huge step cannot throw the
            // pose apart.
            for _ in 0..steps {
                let mut du = (u[i] + w * w * h * (g[i] - x[i])) / (1.0 + 2.0 * c[i] * w * h);
                // The cap is generous enough that a fast move is never
                // slowed down, and tight enough that the pose cannot
                // fly off to infinity.
                if du > 400.0 {
                    du = 400.0;
                } else if du < -400.0 {
                    du = -400.0;
                }
                u[i] = du;
                x[i] += u[i] * h;
            }
        }
        a.unflatten(&x);
        v.unflatten(&u);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EyeMode {
    Open = 0,
    Happy = 1,
    Closed = 2,
    Dizzy = 3,
}

impl EyeMode {
    pub fn rawValue(&self) -> f32 {
        *self as i32 as f32
    }
}

/// Turns "what the cat is doing" into a pose, blending smoothly between moves.
#[derive(Clone, Debug)]
pub struct Animator {
    pub act: Act,
    pub t: f32,
    pub time: f32,
    pub pose: Pose,
    pub motion: Pose,
    pub turnRate: f32,
    pub push: f32,
    pub heading: f32,
    pub phase: f32,
    /// The number of stride cycles that have run since the start.
    pub cycles: f32,
    pub gait: f32,
    pub held: bool,
    pub rollAngle: f32,
    pub rollSpeed: f32,
    pub loudness: f32,
    /// The body speed in body units per second.
    pub speed: f32,
    /// How far the body travels in one stride cycle.
    pub drift: f32,
    /// The share of the stride cycle the foot stays on the ground.
    stanceShare: f32,
    /// Set when the current character is a fish.
    pub isFish: bool,
    pub isShark: bool,
    pub isDolphin: bool,
    pub isSeal: bool,
    pub isTurtle: bool,
    pub isBird: bool,
    pub birdIsPenguin: bool,
    pub birdIsOwl: bool,
    pub birdIsGoose: bool,
    pub isCrab: bool,
    pub isFrog: bool,
    pub isSquirrel: bool,
    pub isGiraffe: bool,
    pub isCatalog: bool,
    pub catalogGait: Gait,
    pub catalogAspect: Aspect,
    pub catalogProfile: SpeciesProfile,
    pub blinkAt: f32,
    pub twitchAt: f32,
    /// Dig is a wall scratch: paws reach up instead of scraping the ground.
    pub wallScratch: bool,
}

impl Default for Animator {
    fn default() -> Self {
        Animator {
            act: Act::Idle,
            t: 0.0,
            time: 0.0,
            pose: Pose::default(),
            motion: Pose::still(),
            turnRate: 0.0,
            push: 0.0,
            heading: -2.3,
            phase: 0.0,
            cycles: 0.0,
            gait: 1.3,
            held: false,
            rollAngle: 0.0,
            rollSpeed: 5.0,
            loudness: 0.7,
            speed: 0.0,
            drift: 0.0,
            stanceShare: 0.55,
            isFish: false,
            isShark: false,
            isDolphin: false,
            isSeal: false,
            isTurtle: false,
            isBird: false,
            birdIsPenguin: false,
            birdIsOwl: false,
            birdIsGoose: false,
            isCrab: false,
            isFrog: false,
            isSquirrel: false,
            isGiraffe: false,
            isCatalog: false,
            catalogGait: Gait::Walk,
            catalogAspect: Aspect::Quadruped,
            catalogProfile: SpeciesProfile::default(),
            blinkAt: 2.0,
            twitchAt: 3.0,
            wallScratch: false,
        }
    }
}

impl Animator {
    pub fn new() -> Animator {
        Animator::default()
    }

    /// The stride the animal takes at a comfortable pace, in body units per cycle.
    pub fn naturalStride(&self) -> f32 {
        if self.act == Act::Run { 72.0 } else { 40.0 }
    }

    pub fn finished(&self) -> bool {
        match self.act.duration() {
            Some(d) => self.t >= d,
            None => false,
        }
    }

    pub fn play(&mut self, a: Act, restart: bool) {
        if !(a != self.act || restart) {
            return;
        }
        match (self.act, a) {
            (Act::Run, Act::Idle) | (Act::Run, Act::Walk) | (Act::Roll, _) => self.motion.squash -= 2.6,
            (_, Act::Run) => self.motion.squash -= 1.6,
            (_, Act::Sit) | (_, Act::Sleep) | (_, Act::LieDown) => self.motion.squash -= 1.4,
            (_, Act::Meow) | (_, Act::Purr) | (_, Act::ShakeGently) => self.motion.squash += 1.8,
            (_, Act::BothPaws) | (_, Act::ScrollStretch) => self.motion.squash += 2.4,
            (_, Act::Stretch) | (_, Act::Wake) | (_, Act::Dig) => self.motion.squash += 1.0,
            _ => {}
        }
        self.act = a;
        self.t = 0.0;
        if a == Act::Roll {
            self.rollAngle = 0.0;
        }
    }

    pub fn snap(&mut self) {
        self.pose = self.target();
        self.motion = Pose::still();
    }

    /// The pose the animator is aiming for, before the springs smooth it out.
    pub fn goalPose(&self) -> Pose {
        self.target()
    }

    pub fn seek(&mut self, x: f32) {
        self.t = x;
        self.time = x;
        self.cycles = x * self.gait;
        self.phase = frac(self.cycles);
        self.rollAngle = x * self.rollSpeed;
        self.snap();
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        if self.held
            && (self.act == Act::LeftPaw || self.act == Act::RightPaw || self.act == Act::BothPaws)
            && self.t > 0.16
        {
            self.t = 0.16;
        } else {
            self.t += dt;
        }
        if let Some(d) = self.act.duration() {
            if self.t > d {
                self.t = d;
            }
        }
        // The step rate has to match the stride the feet actually take, so the
        // body and the feet stay in step.
        if self.speed > 0.0
            && (self.act == Act::Walk || self.act == Act::Run || self.act == Act::Drag)
        {
            let low: f32 = if self.act == Act::Run { 2.0 } else { 1.1 };
            let high: f32 = if self.act == Act::Run { 12.0 } else { 9.0 };
            let want = self.speed / self.naturalStride();
            self.gait = max(low, min(high, max(self.gait, want)));
        }
        // The travel per cycle follows from the cycle rate, so it has to be
        // worked out after the rate is known.
        self.drift = if self.speed > 0.0 { self.speed / max(0.2, self.gait) } else { 0.0 };
        self.cycles += self.gait * dt;
        self.phase = frac(self.cycles);
        if self.act == Act::Roll {
            self.rollAngle += self.rollSpeed * dt;
        }
        if self.time > self.blinkAt + 0.16 {
            self.blinkAt = self.time + rand_in(1.8, 4.5);
        }
        if self.time > self.twitchAt + 0.25 {
            self.twitchAt = self.time + rand_in(2.5, 6.0);
        }
        let rate: f32 = match self.act {
            Act::LeftPaw | Act::RightPaw | Act::BothPaws | Act::Dig => 46.0,
            Act::Walk | Act::Run | Act::Drag | Act::Roll | Act::ShakeGently | Act::ShakeHard => 34.0,
            Act::Sleep | Act::Sit | Act::LieDown | Act::Loading => 11.0,
            _ => 19.0,
        };
        if self.act != Act::Roll && abs(self.pose.rollY) > std::f32::consts::PI {
            self.pose.rollY = wrapAngle(self.pose.rollY);
            self.motion.rollY = 0.0;
        }
        let goal = self.target();
        let keepRoll = self.act == Act::Roll;
        let mut pose = self.pose;
        let mut motion = self.motion;
        Pose::spring(&mut pose, &mut motion, &goal, rate, min(dt, 0.05));
        self.pose = pose;
        self.motion = motion;
        if keepRoll {
            self.pose.rollY = goal.rollY;
            self.motion.rollY = 0.0;
        }
        self.pose.squash = max(-0.22, min(0.22, self.pose.squash));
        self.pose.eyeOpen = clamp01(self.pose.eyeOpen);
        self.pose.mouth = max(0.0, self.pose.mouth);
        self.pose.tuck = clamp01(self.pose.tuck);
        self.pose.earBack = max(-0.15, min(1.0, self.pose.earBack));
        if self.act != Act::Roll {
            // Cats keep the tail above the ground. A horse, a cow, a kangaroo
            // or a seahorse hangs or curls the tail, so those animals are
            // allowed to point it further down.
            let mut tailFloor: f32 = -0.35;
            if self.isCatalog {
                if self.catalogProfile.has_extra(Extra::Upright) {
                    tailFloor = -1.45;
                } else if self.catalogProfile.has_extra(Extra::Pouches) {
                    tailFloor = -1.05;
                } else if self.catalogProfile.legs == LegStyle::Hoofed
                    && self.catalogProfile.tail_len >= 1.0
                {
                    tailFloor = -1.28;
                }
            }
            self.pose.tailUp = max(tailFloor, self.pose.tailUp);
            self.pose.tailCurl = max(-0.12, self.pose.tailCurl);
        }
    }

    pub fn eyes(&self) -> EyeMode {
        match self.act {
            Act::Sleep => {
                if self.t > 0.8 { EyeMode::Closed } else { EyeMode::Open }
            }
            Act::Purr | Act::Meow | Act::ShakeGently => EyeMode::Happy,
            Act::Fall | Act::ShakeHard => EyeMode::Dizzy,
            Act::Wake => {
                if self.t < 0.55 { EyeMode::Closed } else { EyeMode::Open }
            }
            Act::Stretch => {
                if self.t > 0.35 && self.t < 0.95 { EyeMode::Closed } else { EyeMode::Open }
            }
            _ => EyeMode::Open,
        }
    }

    pub fn spin(&self) -> f32 {
        match self.act {
            Act::Purr => smooth(self.t / 2.0) * 2.0 * std::f32::consts::PI,
            Act::Fall => smooth(self.t / 0.8) * 4.0 * std::f32::consts::PI,
            Act::ShakeHard => {
                if self.t < 0.65 { sin(self.t * 28.0) * 0.45 } else { 0.0 }
            }
            _ => 0.0,
        }
    }

    fn viewSide(&self) -> f32 {
        if cos(self.heading) <= 0.0 { 1.0 } else { -1.0 }
    }

    /// The share of the cycle the foot stays down, for a given leg reach.
    fn stanceOf(&self, reach: f32) -> f32 {
        if !(self.speed > 0.0) {
            return self.stanceShare;
        }
        let bodyStride = self.speed / max(0.2, self.gait);
        let travel = min(bodyStride * self.stanceShare, reach);
        if bodyStride > 0.0 { travel / bodyStride } else { self.stanceShare }
    }

    /// The stance share a foot actually gets at this reach and stride.
    fn stanceFor(&self, reach: f32, share: f32) -> f32 {
        if !(self.speed > 0.0) {
            return share;
        }
        let bodyStride = self.speed / max(0.2, self.gait);
        let travel = min(bodyStride * share, reach);
        if bodyStride > 0.0 { travel / bodyStride } else { share }
    }

    /// One foot's motion through a stride cycle.
    fn foot(&self, p0: f32, lift: f32, reach: f32) -> V3 {
        self.foot_c(p0, lift, reach, 1.0)
    }

    /// One foot's motion with an explicit stance share. Running uses a lower
    /// duty factor than walking so both pairs can be off the ground together.
    fn foot_share(&self, p0: f32, lift: f32, reach: f32, share: f32) -> V3 {
        self.foot_cs(p0, lift, reach, 1.0, share)
    }

    fn foot_c(&self, p0: f32, lift: f32, reach: f32, cycles: f32) -> V3 {
        self.foot_cs(p0, lift, reach, cycles, self.stanceShare)
    }

    fn foot_cs(&self, p0: f32, lift: f32, reach: f32, cycles: f32, share: f32) -> V3 {
        let p = frac(p0);
        // How far the body travels in one cycle of this foot.
        let bodyStride: f32 = if self.speed > 0.0 { self.speed / max(0.2, self.gait) } else { 0.0 };
        let footStride = bodyStride / max(0.05, cycles);
        let travel: f32 = if self.speed > 0.0 {
            min(footStride * share, max(reach, footStride))
        } else {
            reach
        };
        let stance: f32 = if self.speed > 0.0 {
            if footStride > 0.0 { travel / footStride } else { share }
        } else {
            share
        };
        if p < stance {
            // Planted: the foot slides back with the body, so it stays put.
            return V3(travel * (0.5 - p / max(0.02, stance)), 0.0, 0.0);
        }
        // Swinging: the foot lifts and reaches forward to the next plant.
        // The lift leaves the ground faster than a plain sine (power 0.6):
        // a foot that lingers within a unit of the ground while already
        // moving forward reads as a slip at the boundary of the plant.
        let q = (p - stance) / max(0.05, 1.0 - stance);
        let arc = sin(std::f32::consts::PI * q).max(0.0).powf(0.6);
        V3(-travel * 0.5 + travel * smooth(q), 0.0, lift * arc)
    }

    /// How high the body has to be so the feet can reach the ground.
    fn flightLift(&self, offsets: &[f32], stance: f32, maxLift: f32) -> f32 {
        if !(stance < 0.99) || offsets.is_empty() {
            return 0.0;
        }
        let mut lastPlant: f32 = 0.0;
        let mut nextPlant: f32 = 1.0;
        for &o in offsets {
            let c = frac(o);
            // A foot that is planted right now holds the body down.
            if c < stance {
                lastPlant = 0.0;
                nextPlant = min(nextPlant, 1.0 - c + stance);
                continue;
            }
            // Otherwise the foot last touched down when its phase passed the
            // stance, and it will land again when the phase wraps around.
            lastPlant = max(lastPlant, -(c - stance));
            nextPlant = min(nextPlant, 1.0 - c);
        }
        let gap = nextPlant - lastPlant;
        if !(gap > 0.0001) {
            return 0.0;
        }
        let u = -lastPlant / gap;
        if !(u > 0.0 && u < 1.0) {
            return 0.0;
        }
        maxLift * sin(std::f32::consts::PI * u)
    }

    /// Keeps the feet over the ground while the body travels.
    fn groundDrift(&self) -> f32 {
        self.drift
    }

    fn target(&self) -> Pose {
        if self.isFish || self.isShark || self.isDolphin {
            return self.fishTarget();
        }
        if self.isSeal {
            return self.sealTarget();
        }
        if self.isTurtle {
            return self.turtleTarget();
        }
        if self.isCrab {
            return self.crabTarget();
        }
        if self.isFrog {
            return self.frogTarget();
        }
        if self.isSquirrel {
            return self.squirrelTarget();
        }
        if self.isGiraffe {
            return self.giraffeTarget();
        }
        if self.isBird {
            return self.birdTarget();
        }
        if self.isCatalog {
            return self.catalogTarget();
        }
        let mut p = Pose::default();
        let breathe = sin(self.time * 2.4);
        match self.act {
            Act::Idle | Act::Purr | Act::Meow | Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                p.head.z += breathe * 0.7;
                p.chest.z += breathe * 0.4;
                p.tailUp += sin(self.time * 1.7) * 0.14;
                p.tailCurl += sin(self.time * 1.7 - 0.9) * 0.1;
                p.tailSide = sin(self.time * 1.1) * 0.3;
            }
            Act::Walk => self.walk(&mut p),
            Act::Run => self.run(&mut p),
            Act::Sit => self.sit(&mut p),
            Act::Loading => {
                self.sit(&mut p);
                p.headRoll = sin(self.time * 2.6) * 0.2;
                p.head.y = -sin(self.time * 2.6) * 2.5;
            }
            Act::LieDown => {
                self.loaf(&mut p);
                p.head = V3(19.0, 0.0, 32.0 + sin(self.time * 1.8) * 0.9);
                p.headPitch = 0.26;
                p.headRoll = sin(self.time * 1.1) * 0.06;
                p.fl = V3(23.0, 6.5, 5.0);
                p.fr = V3(23.0, -6.5, 5.0);
                p.tailSide = 0.9 + sin(self.time * 1.4) * 0.22;
                p.tailSideCurl = 0.35;
            }
            Act::Sleep => {
                if self.t < 0.45 {
                    self.sit(&mut p);
                } else {
                    self.loaf(&mut p);
                }
            }
            Act::Wake => {
                if self.t < 0.12 {
                    self.loaf(&mut p);
                } else if self.t < 0.65 {
                    self.bow(&mut p);
                }
            }
            Act::Stretch => {
                if self.t < 1.1 {
                    self.bow(&mut p);
                    p.tailUp += sin(self.time * 6.0) * 0.1;
                }
            }
            Act::Drag => {
                self.walk(&mut p);
                let hl = p.hl;
                let hr = p.hr;
                self.bow(&mut p);
                p.hl = hl;
                p.hr = hr;
                p.hip = V3(-13.0, 0.0, 35.0);
                p.chest = V3(15.0, 0.0, 24.0);
                p.head = V3(25.0, 0.0, 41.0);
                p.fl = V3(32.0, 5.0, 7.0);
                p.fr = V3(32.0, -5.0, 7.0);
            }
            Act::Roll => {
                p.hip = V3(-6.0, 0.0, 21.0);
                p.chest = V3(6.0, 0.0, 23.0);
                p.head = V3(9.0, 0.0, 27.0);
                p.hipR = 18.5;
                p.chestR = 18.0;
                p.fl = V3(12.0, 5.0, 11.0);
                p.fr = V3(12.0, -5.0, 11.0);
                p.hl = V3(3.0, 7.0, 7.0);
                p.hr = V3(3.0, -7.0, 7.0);
                p.headPitch = -0.7;
                p.earBack = 0.8;
                p.tuck = 1.0;
                p.tailBase = V3(-13.0, 0.0, -4.0);
                p.tailUp = -1.2;
                p.tailCurl = 0.62;
                p.tailWave = 0.0;
                p.rollY = self.rollAngle;
            }
            Act::ScrollStretch => {
                let w = sin(self.time * 5.0);
                p.hip = V3(-25.0 - w * 5.0, 0.0, 30.0 + abs(w) * 3.0);
                p.chest = V3(19.0 + w * 5.0, 0.0, 28.0 - abs(w) * 3.0);
                p.head = V3(34.0 + w * 6.0, 0.0, 46.0 + w * 4.0);
                p.fl = V3(30.0 + w * 8.0, 6.0, 5.0 + max(0.0, w) * 6.0);
                p.fr = V3(30.0 - w * 6.0, -6.0, 5.0 + max(0.0, -w) * 6.0);
                p.hl = V3(-28.0 - w * 6.0, 7.0, 5.0);
                p.hr = V3(-28.0 + w * 4.0, -7.0, 5.0);
                p.squash = 0.14 * w;
                p.tailUp = 1.15 + w * 0.25;
                p.tailCurl = 0.1;
                p.headPitch = 0.15 + w * 0.18;
            }
            Act::Dig => {
                let w = self.time * 13.0;
                let l = max(0.0, sin(w));
                let r = max(0.0, sin(w + std::f32::consts::PI));
                if self.wallScratch {
                    p.hip = V3(-10.0, 0.0, 40.0 + sin(w * 2.0) * 1.0);
                    p.chest = V3(12.0, 0.0, 36.0 + sin(w * 2.0) * 1.2);
                    p.head = V3(22.0, sin(w * 0.5) * 1.5, 52.0);
                    p.headPitch = 0.42;
                    p.earBack = 0.12;
                    p.fl = V3(26.0, 6.5, 22.0 + l * 16.0);
                    p.fr = V3(26.0, -6.5, 22.0 + r * 16.0);
                    p.hl = V3(-16.0, 8.0, 5.0);
                    p.hr = V3(-16.0, -8.0, 5.0);
                    p.tailUp = 1.15;
                    p.tailSide = sin(w * 0.5) * 0.35;
                } else {
                    p.hip = V3(-14.0, 0.0, 38.0 + sin(w * 2.0) * 1.2);
                    p.chest = V3(14.0, 0.0, 23.0 - sin(w * 2.0) * 1.0);
                    p.head = V3(29.0, sin(w * 0.5) * 2.5, 29.0 + sin(w * 2.0) * 1.5);
                    p.headPitch = -0.35;
                    p.earBack = 0.25;
                    p.fl = V3(24.0 + sin(w) * 10.0, 6.5, 5.0 + l * 10.0);
                    p.fr = V3(24.0 + sin(w + std::f32::consts::PI) * 10.0, -6.5, 5.0 + r * 10.0);
                    p.hl = V3(-18.0, 8.0, 5.0);
                    p.hr = V3(-18.0, -8.0, 5.0);
                    p.tailUp = 1.25;
                    p.tailSide = sin(w * 0.5) * 0.45;
                }
            }
            Act::ShakeGently => {
                let s = sin(self.time * 18.0);
                p.hip = V3(-15.0, -s * 2.2, 32.0);
                p.chest = V3(11.0, s * 2.6, 35.0);
                p.head = V3(23.0, s * 4.5, 58.0);
                p.headRoll = s * 0.34;
                p.headYaw = s * 0.28;
                p.earBack = 0.15 + abs(s) * 0.25;
                p.tailUp = 1.15;
                p.tailSide = -s * 0.7;
                p.squash = abs(s) * 0.05;
            }
            Act::ShakeHard => {
                if self.t < 0.75 {
                    let s = sin(self.time * 32.0);
                    p.hip = V3(-16.0, -s * 5.5, 31.0 + abs(s) * 3.0);
                    p.chest = V3(12.0, s * 6.0, 34.0);
                    p.head = V3(25.0, s * 8.0, 54.0);
                    p.headRoll = s * 0.55;
                    p.earBack = 0.75;
                    p.squash = -0.1;
                    p.fl = V3(14.0 + s * 6.0, 8.0, 5.0 + max(0.0, s) * 8.0);
                    p.fr = V3(14.0 - s * 6.0, -8.0, 5.0 + max(0.0, -s) * 8.0);
                } else {
                    let wob = sin(self.time * 7.0);
                    self.loaf(&mut p);
                    p.head = V3(20.0, wob * 4.0, 26.0 + cos(self.time * 7.0) * 2.0);
                    p.headRoll = wob * 0.35;
                    p.headYaw = wob * 0.25;
                    p.earBack = 0.65;
                    p.squash = -0.12;
                }
            }
            Act::Fall => {
                p.tailUp = 0.5;
                if self.t < 0.8 {
                    self.run(&mut p);
                    p.head.z += 4.0;
                } else if self.t < 2.15 {
                    let k = sin(self.time * 9.0) * 1.5;
                    p.rollX = std::f32::consts::PI * 0.9;
                    p.lift = 2.0;
                    p.hip = V3(-16.0, 0.0, 33.0);
                    p.chest = V3(12.0, 0.0, 34.0);
                    p.head = V3(34.0, 0.0, 37.0);
                    p.headPitch = -0.85;
                    p.headYaw = 0.35 * self.viewSide();
                    p.fl = V3(14.0 + k, 8.0, 1.0);
                    p.fr = V3(10.0 - k, -8.0, 1.0);
                    p.hl = V3(-20.0 - k, 8.0, 1.0);
                    p.hr = V3(-16.0 + k, -8.0, 1.0);
                    p.tailUp = 0.0;
                    p.tailCurl = 0.02;
                } else {
                    self.loaf(&mut p);
                    p.head.z += 8.0;
                }
            }
        }

        match self.act {
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                let both = self.act == Act::BothPaws;
                let hit: f32 = 0.07;
                if self.t < hit {
                    let up = V3(25.0, 0.0, 32.0);
                    p.squash = 0.07;
                    if both {
                        p.lift = 9.0;
                        p.fl = up + V3(4.0, 6.0, -6.0);
                        p.fr = up + V3(4.0, -6.0, -6.0);
                        p.chest.z += 6.0;
                        p.head += V3(0.0, 0.0, 5.0);
                    } else {
                        p.chest += V3(0.0, 0.0, 4.0);
                        p.head += V3(-2.0, 0.0, 4.0);
                        if self.act == Act::LeftPaw {
                            p.fl = up + V3(0.0, 7.0, 0.0);
                        } else {
                            p.fr = up + V3(0.0, -7.0, 0.0);
                        }
                    }
                } else if self.t < 0.3 {
                    p.chest = V3(16.0, 0.0, 26.0);
                    p.head = V3(28.0, 0.0, 45.0);
                    p.headPitch = 0.05;
                    if both || self.act == Act::LeftPaw {
                        p.fl = V3(32.0, 4.0, 5.0);
                    }
                    if both || self.act == Act::RightPaw {
                        p.fr = V3(32.0, -4.0, 5.0);
                    }
                    p.tailUp = 1.5;
                    p.squash = if both { -0.12 } else { -0.07 };
                }
            }
            Act::Meow => {
                let k = smooth(self.t / 0.12) * (1.0 - smooth((self.t - 0.8) / 0.25));
                p.squash = 0.07 * k;
                p.headPitch = 0.24 + 0.3 * k;
                p.head.z += 3.0 * k;
                p.mouth = k;
                p.earBack = 0.35 * k;
            }
            Act::Purr => {
                p.head.y = sin(self.time * 40.0) * 0.5;
                p.hip.y = -sin(self.time * 40.0) * 0.5;
                p.headPitch = 0.22;
                let f = self.phase * 1.0;
                p.fl += self.foot(f, 4.0, 6.0);
                p.hr += self.foot(f, 4.0, 6.0);
                p.fr += self.foot(f + 0.5, 4.0, 6.0);
                p.hl += self.foot(f + 0.5, 4.0, 6.0);
            }
            _ => {}
        }

        let look = wrapAngle(-std::f32::consts::PI / 2.0 - self.heading);
        match self.act {
            Act::Sit | Act::Loading | Act::Sleep | Act::LieDown => {
                p.headYaw = max(-0.5, min(0.5, look));
                p.tailSide *= self.viewSide();
                p.tailSideCurl *= self.viewSide();
            }
            Act::Idle => {
                p.headYaw = max(-0.25, min(0.25, look));
            }
            _ => {}
        }
        if self.act == Act::Idle || self.act == Act::Walk || self.act == Act::Run {
            let lean = self.push * 6.0;
            let bend = max(-1.0, min(1.0, self.turnRate * 0.09));
            p.chest.x -= lean * 0.4;
            p.head.x -= lean;
            p.head.z -= abs(lean) * 0.3;
            p.hip.z -= max(0.0, -lean) * 0.6;
            p.earBack += max(0.0, self.push) * 0.5;
            p.tailUp -= self.push * 0.12;
            p.tailSide -= bend * 0.8;
            p.tailSideCurl -= bend * 0.05;
            p.headYaw += bend * 0.35;
            p.headRoll -= bend * 0.16;
            p.head.y += bend * 3.0;
            p.hip.y -= bend * 2.0;
        }
        if matches!(self.act, Act::Idle | Act::Sit | Act::LieDown | Act::Walk | Act::Loading) {
            if self.time > self.blinkAt {
                p.eyeOpen = 0.0;
            }
            if self.time > self.twitchAt {
                p.earBack += 0.3;
            }
        }
        p
    }

    fn walk(&self, p: &mut Pose) {
        let w = self.phase * 2.0 * std::f32::consts::PI;
        p.fl += self.foot(self.phase, 8.0, 22.0);
        p.hr += self.foot(self.phase + 0.08, 7.0, 22.0);
        p.fr += self.foot(self.phase + 0.5, 8.0, 22.0);
        p.hl += self.foot(self.phase + 0.58, 7.0, 22.0);
        let bob = sin(w * 2.0) * 1.6;
        p.hip.z += bob;
        p.chest.z -= bob * 0.6;
        p.head.z -= bob * 0.5;
        p.head.x += sin(w * 2.0 + 0.6) * 0.9;
        p.hip.y = sin(w) * 1.2;
        p.chest.y = -sin(w) * 1.0;
        p.tailUp = 0.95 + sin(w * 2.0) * 0.07;
        p.tailSide = sin(w) * 0.32;
        p.tailCurl = 0.15;
        p.tailWave = 0.14;
        p.squash = sin(w * 2.0 + 0.5) * 0.022;
        p.headRoll = sin(w) * 0.045;
    }

    fn run(&self, p: &mut Pose) {
        let w = self.phase * 2.0 * std::f32::consts::PI;
        let s = sin(w);
        let c = cos(w);
        p.hip = V3(-18.0 - s * 4.0, 0.0, 29.0 + c * 4.0);
        p.chest = V3(12.0 + s * 4.0, 0.0, 30.0 - c * 3.0);
        p.head = V3(27.0 + s * 3.0, 0.0, 50.0 - c * 2.5);
        // A run has a suspension phase: the duty factor drops below half and
        // the legs work as two diagonal pairs (front-left with hind-right).
        let share = 0.38;
        let st = self.stanceFor(46.0, share);
        p.lift = self.flightLift(
            &[self.phase, self.phase + 0.5, self.phase + 0.5, self.phase],
            st,
            7.0,
        );
        let fl = self.foot_share(self.phase, 9.0, 46.0, share);
        let fr = self.foot_share(self.phase + 0.5, 9.0, 46.0, share);
        let hl = self.foot_share(self.phase + 0.5, 7.0, 44.0, share);
        let hr = self.foot_share(self.phase, 7.0, 44.0, share);
        p.fl = V3(14.0 + fl.x, 6.0, 5.0 + fl.z);
        p.fr = V3(14.0 + fr.x, -6.0, 5.0 + fr.z);
        p.hl = V3(-17.0 + hl.x, 6.5, 5.0 + hl.z);
        p.hr = V3(-17.0 + hr.x, -6.5, 5.0 + hr.z);
        p.squash = s * 0.05;
        p.tailUp = 0.6 + c * 0.2;
        p.tailCurl = 0.07 + s * 0.05;
        p.tailWave = 0.16;
        p.earBack = 0.35;
        p.hipR = 13.5;
        p.chestR = 12.5;
    }

    fn sit(&self, p: &mut Pose) {
        let b = sin(self.time * 2.1);
        p.hip = V3(-8.0, 0.0, 17.0);
        p.chest = V3(4.0, 0.0, 38.0 + b * 0.5);
        p.head = V3(9.0, 0.0, 63.0 + b * 0.8);
        p.hipR = 18.5 + b * 0.2;
        p.chestR = 14.5;
        p.fl = V3(12.0, 5.0, 5.0);
        p.fr = V3(12.0, -5.0, 5.0);
        p.hl = V3(5.0, 11.0, 5.0);
        p.hr = V3(5.0, -11.0, 5.0);
        p.tailBase = V3(-13.0, 0.0, -10.0);
        p.tailUp = -0.1;
        p.tailCurl = 0.07 + max(0.0, sin(self.time * 1.3)) * 0.09;
        p.tailSide = 0.85 + sin(self.time * 0.9) * 0.12;
        p.tailSideCurl = 0.25 + sin(self.time * 0.9 - 0.8) * 0.07;
        p.tailWave = 0.0;
    }

    fn loaf(&self, p: &mut Pose) {
        let b = sin(self.time * 1.6);
        p.hip = V3(-12.0, 0.0, 15.0 + b * 0.5);
        p.chest = V3(6.0, 0.0, 14.0);
        p.head = V3(17.0, 3.0, 20.0 + b * 0.5);
        p.hipR = 16.0 + b * 0.5;
        p.chestR = 14.0;
        p.fl = V3(14.0, 7.0, 5.0);
        p.fr = V3(14.0, -7.0, 5.0);
        p.hl = V3(-6.0, 11.0, 5.0);
        p.hr = V3(-6.0, -11.0, 5.0);
        p.headPitch = 0.1;
        p.headRoll = 0.13;
        p.tailBase = V3(-13.0, 0.0, -9.0);
        p.tailUp = 0.0;
        p.tailCurl = 0.0;
        p.tailSide = 1.0;
        p.tailSideCurl = 0.42;
        p.tailWave = 0.0;
    }

    fn bow(&self, p: &mut Pose) {
        p.hip = V3(-14.0, 0.0, 37.0);
        p.chest = V3(15.0, 0.0, 19.0);
        p.head = V3(24.0, 0.0, 34.0);
        p.headPitch = 0.2;
        p.fl = V3(35.0, 6.0, 5.0);
        p.fr = V3(35.0, -6.0, 5.0);
        p.tailUp = 1.2;
        p.tailCurl = 0.1;
    }

    /// The fish body plan: a long horizontal spindle that swims with a travelling wave.
    fn fishTarget(&self) -> Pose {
        let mut p = Pose::default();
        let longSwimmer = self.isShark || self.isDolphin;
        p.hip = V3(
            if longSwimmer { -20.0 } else { -18.0 },
            0.0,
            if self.isDolphin { 27.0 } else { 25.0 },
        );
        p.chest = V3(if longSwimmer { 12.0 } else { 10.0 }, 0.0, if self.isDolphin { 30.0 } else { 28.0 });
        p.head = V3(
            if longSwimmer { 29.0 } else { 26.0 },
            0.0,
            if self.isDolphin { 31.0 } else if self.isShark { 29.0 } else { 30.0 },
        );
        p.headPitch = 0.04;
        p.headRoll = 0.0;
        p.headYaw = 0.0;
        p.earBack = 0.0;
        p.tailBase = V3(-11.0, 0.0, 4.0);
        p.tailUp = 0.25;
        p.tailCurl = 0.05;
        p.tailSide = 0.0;
        p.tailSideCurl = 0.0;
        p.tailWave = 0.55;
        p.hipR = 15.5;
        p.chestR = 17.5;
        p.squash = 0.0;
        p.lift = 0.0;
        p.eyeOpen = 1.0;

        // How fast the body undulates, and how wide the tail sweeps.
        let mut rate: f32 = 4.2;
        let mut amp: f32 = 1.0;
        match self.act {
            Act::Idle | Act::Sit | Act::Loading | Act::LieDown => {
                rate = 2.0;
                amp = 0.45;
            }
            Act::Walk => {
                rate = 4.2;
                amp = 0.9;
            }
            Act::Run => {
                rate = 8.5;
                amp = 1.35;
            }
            Act::Sleep => {
                rate = 1.2;
                amp = 0.25;
            }
            Act::Roll | Act::Fall | Act::ShakeHard => {
                rate = 6.0;
                amp = 1.1;
            }
            Act::Stretch | Act::Wake => {
                rate = 3.0;
                amp = 0.6;
            }
            _ => {
                rate = 4.2;
                amp = 0.9;
            }
        }
        // The wave travels from the head towards the tail.
        let t: f32 = self.time;
        let w: f32 = sin(t * rate) * amp;
        let w1: f32 = sin(t * rate - 0.9);
        let w2: f32 = sin(t * rate - 2.0);
        let w3: f32 = sin(t * rate - 2.6);
        p.chest.y += w * 2.6;
        p.head.y += w1 * 4.2 * amp;
        p.headRoll = w1 * 0.12 * amp;
        p.hip.y += w2 * 3.4 * amp;
        p.tailSide = w3 * 0.35 * amp;
        p.tailSideCurl = w3 * 0.28 * amp;

        match self.act {
            Act::Sleep => {
                // Resting on the bottom: the body settles and the wave almost stops.
                p.hip = V3(-18.0, 0.0, 18.0);
                p.chest = V3(10.0, 0.0, 20.0);
                p.head = V3(26.0, 0.0, 22.0);
                p.headPitch = 0.1;
                p.hipR = 14.5;
                p.chestR = 15.5;
            }
            Act::LieDown => {
                p.hip = V3(-18.0, 0.0, 20.0);
                p.chest = V3(10.0, 0.0, 23.0);
                p.head = V3(26.0, 0.0, 25.0);
                p.hipR = 14.5;
                p.chestR = 16.0;
            }
            Act::Sit => {
                // A fish "sitting" hovers upright, nose up.
                p.hip = V3(-16.0, 0.0, 22.0);
                p.chest = V3(8.0, 0.0, 30.0);
                p.head = V3(20.0, 0.0, 42.0);
                p.headPitch = -0.25;
                p.hipR = 13.5;
                p.chestR = 15.5;
            }
            Act::Run => {
                // A sprinting fish arches and drives forward; a dolphin porpoises gracefully.
                p.lift = if self.isDolphin { 4.5 + sin(t * 7.5) * 4.0 } else { 3.5 };
                p.hip = V3(-19.0, 0.0, 26.0);
                p.chest = V3(11.0, 0.0, 29.0);
                p.head = V3(28.0, 0.0, 31.0);
                if self.isDolphin {
                    p.headPitch = -sin(t * 7.5) * 0.2;
                }
            }
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                if self.isShark {
                    let k = if t < 0.09 { t / 0.09 } else { max(0.0, 1.0 - (t - 0.09) / 0.26) };
                    p.mouth = k * 0.9;
                    p.head.x += k * 4.0;
                    p.headPitch = 0.04 + k * 0.16;
                    p.fl.z = (if self.act != Act::RightPaw { 1.0 } else { 0.0 }) * k * 8.0;
                    p.fr.z = (if self.act != Act::LeftPaw { 1.0 } else { 0.0 }) * k * 8.0;
                }
            }
            Act::Meow | Act::Purr => {
                p.mouth = smooth(t / 0.12) * (1.0 - smooth((t - 0.8) / 0.25));
                p.headPitch = 0.04 + p.mouth * 0.22;
                p.head.z += p.mouth * 3.0;
            }
            Act::Roll => {
                p.rollY = self.rollAngle;
                p.hip = V3(-10.0, 0.0, 22.0);
                p.chest = V3(8.0, 0.0, 24.0);
                p.head = V3(20.0, 0.0, 26.0);
                p.hipR = 15.5;
                p.chestR = 15.5;
            }
            Act::Stretch => {
                // A fish "stretching" arches its back and fans the tail wide.
                p.chest.z += 6.0 * sin(min(1.0, t) * std::f32::consts::PI);
                p.head.z += 8.0 * sin(min(1.0, t) * std::f32::consts::PI);
                p.headPitch = -0.2 * sin(min(1.0, t) * std::f32::consts::PI);
            }
            Act::Loading => {
                p.headRoll = sin(self.time * 2.6) * 0.16;
            }
            Act::Wake => {
                p.head.z += 6.0 * smooth(t / 0.6);
                p.headPitch = 0.04 + 0.2 * smooth(t / 0.6);
            }
            _ => {}
        }

        // Look toward the pointer, like the other animals do.
        let look = wrapAngle(-std::f32::consts::PI / 2.0 - self.heading);
        if self.act == Act::Idle || self.act == Act::Walk || self.act == Act::Run {
            p.headYaw = max(-0.22, min(0.22, look));
        }
        p
    }

    /// The seal body plan: a plump teardrop body with front flippers and tucked hind tail flippers.
    fn sealTarget(&self) -> Pose {
        let mut p = Pose::default();
        p.hip = V3(-16.0, 0.0, 17.0);
        p.chest = V3(10.0, 0.0, 24.0);
        p.head = V3(23.0, 0.0, 39.0);
        p.headPitch = 0.08;
        p.headRoll = 0.0;
        p.headYaw = 0.0;
        p.earBack = 0.0;
        p.fl = V3(10.0, 14.0, 4.0);
        p.fr = V3(10.0, -14.0, 4.0);
        p.hl = V3(-18.0, 5.0, 4.0);
        p.hr = V3(-18.0, -5.0, 4.0);
        p.tailBase = V3(-11.0, 0.0, 2.0);
        p.tailUp = 0.12;
        p.tailCurl = 0.04;
        p.tailSide = 0.0;
        p.tailSideCurl = 0.0;
        p.tailWave = 0.25;
        p.hipR = 15.5;
        p.chestR = 18.5;
        p.squash = 0.0;
        p.lift = 0.0;
        p.eyeOpen = 1.0;

        let w: f32 = self.phase * 2.0 * std::f32::consts::PI;
        let breathe = sin(self.time * 2.2);
        match self.act {
            Act::Walk | Act::Drag => {
                let bounce = max(0.0, sin(w));
                let row = sin(w);
                p.chest.z += bounce * 5.0;
                p.head.z += bounce * 6.0;
                p.head.x += row * 3.0;
                p.hip.x += sin(w - 1.1) * 3.5;
                p.hip.z += max(0.0, sin(w - 1.2)) * 2.5;
                p.squash = sin(w) * 0.07;
                p.fl = V3(10.0 + row * 7.0, 15.0, 4.0 + bounce * 6.0);
                p.fr = V3(10.0 + row * 7.0, -15.0, 4.0 + bounce * 6.0);
                p.tailSide = sin(w) * 0.22;
            }
            Act::Run => {
                let bounce = abs(sin(w));
                let row = sin(w);
                // The flippers push the body along, so they give back the travel.
                let back = self.groundDrift() * frac(self.phase);
                p.lift = bounce * 4.0;
                p.chest.z += bounce * 6.5;
                p.head.z += bounce * 7.5;
                p.head.x += row * 4.5;
                p.squash = sin(w * 2.0) * 0.09;
                p.fl = V3(11.0 + row * 9.0 - back, 16.0, 5.0 + bounce * 8.0);
                p.fr = V3(11.0 + row * 9.0 - back, -16.0, 5.0 + bounce * 8.0);
                p.tailSide = sin(w) * 0.32;
            }
            Act::Sit => {
                p.hip = V3(-14.0, 0.0, 16.0);
                p.chest = V3(9.0, 0.0, 31.0);
                p.head = V3(18.0, 0.0, 50.0);
                p.headPitch = -0.18;
                p.fl = V3(12.0, 13.0, 5.0);
                p.fr = V3(12.0, -13.0, 5.0);
            }
            Act::LieDown | Act::Sleep => {
                p.hip = V3(-17.0, 0.0, 14.0);
                p.chest = V3(9.0, 0.0, 18.0);
                p.head = V3(23.0, 0.0, 26.0 + breathe * 0.8);
                p.headPitch = 0.22;
                p.hipR = 16.0;
                p.chestR = 18.0;
                p.fl = V3(8.0, 13.0, 2.0);
                p.fr = V3(8.0, -13.0, 2.0);
            }
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                let k = if self.t < 0.08 { self.t / 0.08 } else { max(0.0, 1.0 - (self.t - 0.08) / 0.32) };
                p.chest.z += k * 4.0;
                p.head.z += k * 5.0;
                p.headPitch = -0.15 * k;
                if self.act != Act::RightPaw {
                    p.fl = V3(16.0, 12.0 - k * 4.0, 4.0 + k * 14.0);
                }
                if self.act != Act::LeftPaw {
                    p.fr = V3(16.0, -12.0 + k * 4.0, 4.0 + k * 14.0);
                }
            }
            Act::Meow | Act::Purr => {
                let k = smooth(self.t / 0.12) * (1.0 - smooth((self.t - 0.75) / 0.25));
                p.mouth = k;
                p.head.z += 5.0 * k;
                p.headPitch = -0.25 * k;
                p.fl.z += 4.0 * k;
                p.fr.z += 4.0 * k;
            }
            Act::Roll => {
                p.rollY = self.rollAngle;
                p.hip = V3(-10.0, 0.0, 20.0);
                p.chest = V3(8.0, 0.0, 22.0);
                p.head = V3(18.0, 0.0, 28.0);
            }
            Act::Stretch | Act::Wake => {
                let k = sin(min(1.0, self.t) * std::f32::consts::PI);
                p.chest.z += 7.0 * k;
                p.head.z += 12.0 * k;
                p.headPitch = -0.28 * k;
            }
            Act::Loading => {
                p.headRoll = sin(self.time * 2.6) * 0.22;
            }
            _ => {
                p.head.z += breathe * 0.9;
                p.chest.z += breathe * 0.5;
                p.tailSide = sin(self.time * 1.4) * 0.15;
            }
        }

        let look = wrapAngle(-std::f32::consts::PI / 2.0 - self.heading);
        if self.act == Act::Idle || self.act == Act::Sit || self.act == Act::Walk || self.act == Act::Run {
            p.headYaw = max(-0.24, min(0.24, look));
        }
        p
    }

    /// The sea turtle body plan: a low gliding domed shell with rowing front paddle flippers.
    fn turtleTarget(&self) -> Pose {
        let mut p = Pose::default();
        p.hip = V3(-14.0, 0.0, 20.0);
        p.chest = V3(10.0, 0.0, 22.0);
        p.head = V3(35.0, 0.0, 27.0);
        p.headPitch = 0.06;
        p.headRoll = 0.0;
        p.headYaw = 0.0;
        p.earBack = 0.0;
        p.fl = V3(12.0, 16.0, 4.0);
        p.fr = V3(12.0, -16.0, 4.0);
        p.hl = V3(-14.0, 11.0, 4.0);
        p.hr = V3(-14.0, -11.0, 4.0);
        p.tailBase = V3(-12.0, 0.0, 0.0);
        p.hipR = 16.0;
        p.chestR = 16.5;
        p.squash = 0.0;
        p.lift = 0.0;
        p.eyeOpen = 1.0;

        let w: f32 = self.phase * 2.0 * std::f32::consts::PI;
        let breathe = sin(self.time * 2.0);
        match self.act {
            Act::Walk | Act::Drag => {
                let row = sin(w);
                let lift = max(0.0, sin(w));
                p.chest.z += lift * 2.2;
                p.head.z += lift * 2.6;
                p.fl = V3(12.0 + row * 11.0, 16.0, 4.0 + lift * 6.0);
                p.fr = V3(12.0 + row * 11.0, -16.0, 4.0 + lift * 6.0);
                p.hl = V3(-14.0 - row * 5.0, 11.0, 4.0);
                p.hr = V3(-14.0 - row * 5.0, -11.0, 4.0);
            }
            Act::Run => {
                let row = sin(w);
                let lift = abs(sin(w));
                p.lift = 2.5 + lift * 2.5;
                p.fl = V3(13.0 + row * 14.0, 17.0, 5.0 + lift * 8.0);
                p.fr = V3(13.0 + row * 14.0, -17.0, 5.0 + lift * 8.0);
            }
            Act::Sit => {
                p.hip = V3(-14.0, 0.0, 18.0);
                p.chest = V3(10.0, 0.0, 22.0);
                p.head = V3(29.0, 0.0, 32.0);
                p.headPitch = -0.18;
            }
            Act::Sleep | Act::LieDown => {
                // Tuck head slightly toward the shell while resting
                p.hip = V3(-14.0, 0.0, 16.0);
                p.chest = V3(10.0, 0.0, 17.0);
                p.head = V3(21.0, 0.0, 20.0 + breathe * 0.5);
                p.headPitch = 0.16;
                p.fl = V3(6.0, 14.0, 2.0);
                p.fr = V3(6.0, -14.0, 2.0);
            }
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                let k = if self.t < 0.09 { self.t / 0.09 } else { max(0.0, 1.0 - (self.t - 0.09) / 0.3) };
                if self.act != Act::RightPaw {
                    p.fl = V3(18.0, 16.0, 4.0 + k * 12.0);
                }
                if self.act != Act::LeftPaw {
                    p.fr = V3(18.0, -16.0, 4.0 + k * 12.0);
                }
            }
            Act::Meow | Act::Purr => {
                let k = smooth(self.t / 0.12) * (1.0 - smooth((self.t - 0.75) / 0.25));
                p.mouth = k;
                p.head.x += 4.0 * k;
                p.head.z += 3.0 * k;
            }
            Act::Roll => {
                p.rollY = self.rollAngle;
            }
            _ => {
                p.head.z += breathe * 0.8;
            }
        }
        let look = wrapAngle(-std::f32::consts::PI / 2.0 - self.heading);
        if self.act == Act::Idle || self.act == Act::Sit || self.act == Act::Walk || self.act == Act::Run {
            p.headYaw = max(-0.22, min(0.22, look));
        }
        p
    }

    /// The crab body plan: a broad, flat carapace held sideways, with eight fanning legs.
    fn crabTarget(&self) -> Pose {
        let mut p = Pose::default();
        p.hip = V3(-6.0, 0.0, 24.0);
        p.chest = V3(8.0, 0.0, 26.0);
        p.head = V3(20.0, 0.0, 29.0);
        p.headPitch = 0.02;
        p.headRoll = 0.0;
        p.headYaw = 0.0;
        p.earBack = 0.0;
        p.fl = V3(12.0, 22.0, 3.0);
        p.fr = V3(12.0, -22.0, 3.0);
        p.hl = V3(-8.0, 22.0, 3.0);
        p.hr = V3(-8.0, -22.0, 3.0);
        p.tailBase = V3(-11.0, 0.0, 0.0);
        p.tailUp = 0.0;
        p.tailCurl = 0.0;
        p.tailSide = 0.0;
        p.tailSideCurl = 0.0;
        p.tailWave = 0.0;
        p.hipR = 11.0;
        p.chestR = 11.5;
        p.squash = 0.0;
        p.lift = 0.0;
        p.eyeOpen = 1.0;

        let w: f32 = self.phase * 2.0 * std::f32::consts::PI;
        let breathe = sin(self.time * 2.4);
        match self.act {
            Act::Walk | Act::Drag => {
                // The legs scuttle in a sideways ripple, and the body rocks a little.
                let ripple = sin(w * 2.0);
                p.chest.z += abs(ripple) * 2.0;
                p.head.z += abs(ripple) * 2.4;
                p.chest.y += ripple * 2.6;
                p.head.y += ripple * 4.0;
                p.hip.y += ripple * 2.2;
                p.squash = ripple * 0.05;
                // The legs push sideways, so they step sideways.
                let fl0 = legStep(self.phase, self.groundDrift(), self.stanceShare, 4.0);
                let fr0 = legStep(self.phase + 0.5, self.groundDrift(), self.stanceShare, 4.0);
                let hl0 = legStep(self.phase + 0.5, self.groundDrift(), self.stanceShare, 4.0);
                let hr0 = legStep(self.phase, self.groundDrift(), self.stanceShare, 4.0);
                p.fl = V3(p.fl.x, p.fl.y - fl0.x, p.fl.z + fl0.z);
                p.fr = V3(p.fr.x, p.fr.y - fr0.x, p.fr.z + fr0.z);
                p.hl = V3(p.hl.x, p.hl.y - hl0.x, p.hl.z + hl0.z);
                p.hr = V3(p.hr.x, p.hr.y - hr0.x, p.hr.z + hr0.z);
            }
            Act::Run => {
                let ripple = sin(w * 3.0);
                p.lift = abs(ripple) * 2.5;
                p.chest.z += abs(ripple) * 3.0;
                p.head.z += abs(ripple) * 3.4;
                p.chest.y += ripple * 4.0;
                p.head.y += ripple * 6.0;
                p.squash = ripple * 0.07;
                // The legs push sideways, so they give back the sideways travel.
                let back = self.groundDrift() * frac(self.phase);
                p.fl = V3(p.fl.x, p.fl.y - back, p.fl.z);
                p.fr = V3(p.fr.x, p.fr.y - back, p.fr.z);
                p.hl = V3(p.hl.x, p.hl.y - back, p.hl.z);
                p.hr = V3(p.hr.x, p.hr.y - back, p.hr.z);
            }
            Act::Sit => {
                p.hip = V3(-6.0, 0.0, 18.0);
                p.chest = V3(8.0, 0.0, 30.0);
                p.head = V3(20.0, 0.0, 34.0);
                p.headPitch = -0.14;
            }
            Act::Sleep | Act::LieDown => {
                p.hip = V3(-7.0, 0.0, 13.0);
                p.chest = V3(7.0, 0.0, 15.0);
                p.head = V3(19.0, 0.0, 16.0 + breathe * 0.5);
                p.headPitch = 0.14;
                p.hipR = 11.0;
                p.chestR = 11.5;
            }
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                // A crab snaps its claws shut.
                let k = if self.t < 0.08 { self.t / 0.08 } else { max(0.0, 1.0 - (self.t - 0.08) / 0.32) };
                p.head.x += k * 4.0;
                p.head.z += k * 3.0;
                p.headPitch = -0.1 * k;
                p.squash = -0.06 * k;
            }
            Act::Meow | Act::Purr => {
                let k = smooth(self.t / 0.12) * (1.0 - smooth((self.t - 0.75) / 0.25));
                p.mouth = k;
                p.head.z += 3.0 * k;
                p.headPitch = -0.12 * k;
            }
            Act::Roll => {
                p.rollY = self.rollAngle;
                p.hip = V3(-6.0, 0.0, 20.0);
                p.chest = V3(6.0, 0.0, 22.0);
                p.head = V3(16.0, 0.0, 24.0);
            }
            Act::Stretch | Act::Wake => {
                let k = sin(min(1.0, self.t) * std::f32::consts::PI);
                p.chest.z += 4.0 * k;
                p.head.z += 8.0 * k;
                p.headPitch = -0.2 * k;
            }
            Act::Loading => {
                p.headRoll = sin(self.time * 2.6) * 0.16;
            }
            _ => {
                p.head.z += breathe * 0.7;
                p.chest.z += breathe * 0.4;
            }
        }
        let look = wrapAngle(-std::f32::consts::PI / 2.0 - self.heading);
        if self.act == Act::Idle || self.act == Act::Walk || self.act == Act::Run {
            p.headYaw = max(-0.2, min(0.2, look));
        }
        p
    }

    /// The frog body plan: a squat, wide body with huge folded hind legs.
    fn frogTarget(&self) -> Pose {
        let mut p = Pose::default();
        p.hip = V3(-16.0, 0.0, 20.0);
        p.chest = V3(8.0, 0.0, 24.0);
        p.head = V3(26.0, 0.0, 32.0);
        p.headPitch = 0.06;
        p.headRoll = 0.0;
        p.headYaw = 0.0;
        p.earBack = 0.0;
        p.fl = V3(12.0, 9.0, 3.0);
        p.fr = V3(12.0, -9.0, 3.0);
        p.hl = V3(-12.0, 11.0, 3.0);
        p.hr = V3(-12.0, -11.0, 3.0);
        p.tailBase = V3(-11.0, 0.0, 2.0);
        p.tailUp = 0.0;
        p.tailCurl = 0.0;
        p.tailSide = 0.0;
        p.tailSideCurl = 0.0;
        p.tailWave = 0.0;
        p.hipR = 15.5;
        p.chestR = 16.0;
        p.squash = 0.0;
        p.lift = 0.0;
        p.eyeOpen = 1.0;

        let w: f32 = self.phase * 2.0 * std::f32::consts::PI;
        let breathe = sin(self.time * 2.6);
        match self.act {
            Act::Walk | Act::Drag => {
                // A frog hops: crouch, launch, glide, land.
                let hop = max(0.0, sin(w));
                p.lift = hop * 7.0;
                p.hip.z += hop * 3.0;
                p.chest.z += hop * 4.0;
                p.head.z += hop * 5.0;
                p.squash = -hop * 0.10;
                let hl0 = self.foot(self.phase + 0.5, 5.0, 22.0);
                let hr0 = self.foot(self.phase + 0.5, 5.0, 22.0);
                let fl0 = self.foot(self.phase + 0.5, 5.0, 22.0);
                let fr0 = self.foot(self.phase + 0.5, 5.0, 22.0);
                p.hl = V3(p.hl.x + hl0.x, 11.0, p.hl.z + hl0.z);
                p.hr = V3(p.hr.x + hr0.x, -11.0, p.hr.z + hr0.z);
                p.fl = V3(p.fl.x + fl0.x, 9.0, p.fl.z + fl0.z);
                p.fr = V3(p.fr.x + fr0.x, -9.0, p.fr.z + fr0.z);
            }
            Act::Run => {
                // Faster, higher hops.
                let hop = max(0.0, sin(w));
                p.lift = hop * 11.0;
                p.hip.z += hop * 4.5;
                p.chest.z += hop * 6.0;
                p.head.z += hop * 7.0;
                p.squash = -hop * 0.14;
                let hl0 = self.foot(self.phase + 0.5, 8.0, 26.0);
                let hr0 = self.foot(self.phase + 0.5, 8.0, 26.0);
                let fl0 = self.foot(self.phase + 0.5, 5.0, 26.0);
                let fr0 = self.foot(self.phase + 0.5, 5.0, 26.0);
                p.hl = V3(-12.0 + hop * 8.0 + hl0.x, 11.0, 3.0 + hl0.z);
                p.hr = V3(-12.0 + hop * 8.0 + hr0.x, -11.0, 3.0 + hr0.z);
                p.fl = V3(12.0 + fl0.x, 9.0, 3.0 + fl0.z);
                p.fr = V3(12.0 + fr0.x, -9.0, 3.0 + fr0.z);
            }
            Act::Sit => {
                p.hip = V3(-16.0, 0.0, 17.0);
                p.chest = V3(7.0, 0.0, 26.0);
                p.head = V3(22.0, 0.0, 36.0);
                p.headPitch = -0.16;
            }
            Act::Sleep | Act::LieDown => {
                // A frog rests flat on the ground, legs tucked.
                p.hip = V3(-16.0, 0.0, 13.0);
                p.chest = V3(7.0, 0.0, 15.0);
                p.head = V3(22.0, 0.0, 17.0 + breathe * 0.4);
                p.headPitch = 0.12;
                p.hipR = 14.0;
                p.chestR = 14.5;
                p.hl = V3(-8.0, 12.0, 2.0);
                p.hr = V3(-8.0, -12.0, 2.0);
            }
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                // A frog's long tongue lashes out at whatever was clicked.
                let k = if self.t < 0.09 { self.t / 0.09 } else { max(0.0, 1.0 - (self.t - 0.09) / 0.3) };
                if self.act != Act::RightPaw {
                    p.fl = V3(12.0 + k * 12.0, 9.0, 3.0 + k * 8.0);
                }
                if self.act != Act::LeftPaw {
                    p.fr = V3(12.0 + k * 12.0, -9.0, 3.0 + k * 8.0);
                }
                p.head.x += k * 3.0;
            }
            Act::Meow | Act::Purr => {
                let k = smooth(self.t / 0.12) * (1.0 - smooth((self.t - 0.75) / 0.25));
                p.mouth = k;
                p.head.z += 4.0 * k;
                p.headPitch = -0.16 * k;
                p.chest.z += 2.0 * k;
            }
            Act::Roll => {
                p.rollY = self.rollAngle;
                p.hip = V3(-14.0, 0.0, 18.0);
                p.chest = V3(6.0, 0.0, 20.0);
                p.head = V3(20.0, 0.0, 23.0);
            }
            Act::Stretch | Act::Wake => {
                let k = sin(min(1.0, self.t) * std::f32::consts::PI);
                p.chest.z += 5.0 * k;
                p.head.z += 8.0 * k;
                p.headPitch = -0.24 * k;
            }
            Act::Loading => {
                p.headRoll = sin(self.time * 2.6) * 0.16;
            }
            _ => {
                // Breathing: the whole body swells gently.
                p.chest.z += breathe * 0.9;
                p.hip.z += breathe * 0.5;
                p.squash = breathe * 0.03;
            }
        }
        let look = wrapAngle(-std::f32::consts::PI / 2.0 - self.heading);
        if self.act == Act::Idle || self.act == Act::Walk || self.act == Act::Run {
            p.headYaw = max(-0.2, min(0.2, look));
        }
        p
    }

    /// The squirrel body plan: an upright torso perched on the haunches, with the
    /// front paws held at the chest and a huge bushy tail arched over the back.
    fn squirrelTarget(&self) -> Pose {
        let mut p = Pose::default();
        p.hip = V3(-9.0, 0.0, 24.0);
        p.chest = V3(5.0, 0.0, 48.0);
        p.head = V3(11.0, 0.0, 66.0);
        p.headPitch = 0.06;
        p.headRoll = 0.0;
        p.headYaw = 0.0;
        p.earBack = 0.0;
        p.fl = V3(9.0, 6.0, 36.0);
        p.fr = V3(9.0, -6.0, 36.0);
        p.hl = V3(-7.0, 8.0, 4.0);
        p.hr = V3(-7.0, -8.0, 4.0);
        p.tailBase = V3(-13.0, 0.0, 24.0);
        // The tail sweeps up and forward over the back, ending in a plume above the head.
        p.tailUp = 1.38;
        p.tailCurl = 0.24;
        p.tailSide = 0.0;
        p.tailSideCurl = 0.0;
        p.tailWave = 0.22;
        p.hipR = 16.5;
        p.chestR = 15.0;
        p.squash = 0.0;
        p.lift = 0.0;
        p.eyeOpen = 1.0;

        let w: f32 = self.phase * 2.0 * std::f32::consts::PI;
        let breathe = sin(self.time * 2.4);
        match self.act {
            Act::Walk | Act::Drag => {
                // Squirrels scamper with a quick vertical bob.
                let bob = abs(sin(w * 2.0));
                p.chest.z += bob * 2.6;
                p.head.z += bob * 3.0;
                p.hip.z += bob * 1.4;
                p.head.x += sin(w * 2.0 + 0.5) * 1.2;
                p.squash = sin(w * 2.0) * 0.03;
                let hl0 = legStep(self.phase, self.groundDrift(), self.stanceShare, 5.0);
                let hr0 = legStep(self.phase + 0.5, self.groundDrift(), self.stanceShare, 5.0);
                p.hl = V3(p.hl.x + hl0.x, p.hl.y, p.hl.z + hl0.z);
                p.hr = V3(p.hr.x + hr0.x, p.hr.y, p.hr.z + hr0.z);
            }
            Act::Run => {
                let bob = abs(sin(w * 2.0));
                p.lift = bob * 3.0;
                p.chest.z += bob * 3.4;
                p.head.z += bob * 4.0;
                let hl0 = legStep(self.phase, self.groundDrift(), self.stanceShare, 6.0);
                let hr0 = legStep(self.phase + 0.5, self.groundDrift(), self.stanceShare, 6.0);
                p.hl = V3(p.hl.x + hl0.x, p.hl.y, p.hl.z + hl0.z);
                p.hr = V3(p.hr.x + hr0.x, p.hr.y, p.hr.z + hr0.z);
                p.squash = sin(w * 2.0) * 0.04;
            }
            Act::Sit => {
                p.hip = V3(-9.0, 0.0, 22.0);
                p.chest = V3(5.0, 0.0, 44.0);
                p.head = V3(11.0, 0.0, 60.0);
            }
            Act::Sleep | Act::LieDown => {
                // A squirrel curls up, tail wrapped over its nose.
                p.hip = V3(-8.0, 0.0, 14.0);
                p.chest = V3(4.0, 0.0, 20.0);
                p.head = V3(10.0, 0.0, 26.0 + breathe * 0.5);
                p.headPitch = 0.16;
                p.hipR = 15.0;
                p.chestR = 14.0;
                p.tailUp = 1.5;
            }
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                // A squirrel nibbles: the front paws come up to the mouth.
                let k = if self.t < 0.08 { self.t / 0.08 } else { max(0.0, 1.0 - (self.t - 0.08) / 0.32) };
                p.fl = V3(14.0, 5.0, 48.0 + k * 6.0);
                p.fr = V3(14.0, -5.0, 48.0 + k * 6.0);
                p.head.z += k * 2.0;
                p.headPitch = -0.12 * k;
            }
            Act::Meow | Act::Purr => {
                let k = smooth(self.t / 0.12) * (1.0 - smooth((self.t - 0.75) / 0.25));
                p.mouth = k;
                p.head.z += 4.0 * k;
                p.headPitch = -0.16 * k;
            }
            Act::Roll => {
                p.rollY = self.rollAngle;
                p.hip = V3(-8.0, 0.0, 20.0);
                p.chest = V3(4.0, 0.0, 22.0);
                p.head = V3(10.0, 0.0, 26.0);
            }
            Act::Stretch | Act::Wake => {
                let k = sin(min(1.0, self.t) * std::f32::consts::PI);
                p.chest.z += 5.0 * k;
                p.head.z += 9.0 * k;
                p.headPitch = -0.2 * k;
                p.tailUp += 0.3 * k;
            }
            Act::Loading => {
                p.headRoll = sin(self.time * 2.6) * 0.16;
            }
            _ => {
                p.chest.z += breathe * 0.8;
                p.head.z += breathe * 0.5;
                p.tailSide = sin(self.time * 1.3) * 0.2;
            }
        }
        let look = wrapAngle(-std::f32::consts::PI / 2.0 - self.heading);
        if self.act == Act::Idle || self.act == Act::Walk || self.act == Act::Run {
            p.headYaw = max(-0.24, min(0.24, look));
        }
        p
    }

    /// The giraffe body plan: a tall body on very long legs, with a very long neck.
    fn giraffeTarget(&self) -> Pose {
        let mut p = Pose::default();
        p.hip = V3(-14.0, 0.0, 52.0);
        p.chest = V3(10.0, 0.0, 58.0);
        p.head = V3(24.0, 0.0, 122.0);
        p.headPitch = 0.12;
        p.headRoll = 0.0;
        p.headYaw = 0.0;
        p.earBack = 0.0;
        p.fl = V3(12.0, 7.0, 5.0);
        p.fr = V3(12.0, -7.0, 5.0);
        p.hl = V3(-16.0, 7.5, 5.0);
        p.hr = V3(-16.0, -7.5, 5.0);
        p.tailBase = V3(-13.0, 0.0, 14.0);
        p.tailUp = 0.55;
        p.tailCurl = 0.10;
        p.tailSide = 0.0;
        p.tailSideCurl = 0.0;
        p.tailWave = 0.30;
        p.hipR = 13.5;
        p.chestR = 13.0;
        p.squash = 0.0;
        p.lift = 0.0;
        p.eyeOpen = 1.0;

        let w: f32 = self.phase * 2.0 * std::f32::consts::PI;
        let breathe = sin(self.time * 2.0);
        match self.act {
            Act::Walk | Act::Drag => {
                // A giraffe's long legs stride in a slow, wide, rolling walk.
                let bob = sin(w * 2.0) * 1.4;
                p.fl += self.foot(self.phase, 6.0, 18.0);
                p.hr += self.foot(self.phase + 0.08, 5.0, 18.0);
                p.fr += self.foot(self.phase + 0.5, 6.0, 18.0);
                p.hl += self.foot(self.phase + 0.58, 5.0, 18.0);
                p.hip.z += bob;
                p.chest.z -= bob * 0.6;
                p.head.z -= bob * 0.4;
                p.squash = sin(w * 2.0 + 0.5) * 0.02;
            }
            Act::Run => {
                let s = sin(w);
                let c = cos(w);
                p.hip.z += c * 3.0;
                p.chest.z -= c * 2.0;
                p.head.z -= c * 1.5;
                p.lift = self.flightLift(
                    &[self.phase, self.phase + 0.5, self.phase + 0.58, self.phase + 0.08],
                    self.stanceOf(40.0),
                    4.0,
                );
                let fl = self.foot(self.phase, 8.0, 40.0);
                let fr = self.foot(self.phase + 0.5, 8.0, 40.0);
                let hl = self.foot(self.phase + 0.58, 6.0, 38.0);
                let hr = self.foot(self.phase + 0.08, 6.0, 38.0);
                p.fl = V3(13.0 + fl.x, 7.0, 5.0 + fl.z);
                p.fr = V3(13.0 + fr.x, -7.0, 5.0 + fr.z);
                p.hl = V3(-15.0 + hl.x, 7.5, 5.0 + hl.z);
                p.hr = V3(-15.0 + hr.x, -7.5, 5.0 + hr.z);
                p.squash = s * 0.03;
            }
            Act::Sit => {
                // A giraffe folds its long legs under its body.
                p.hip = V3(-13.0, 0.0, 30.0);
                p.chest = V3(9.0, 0.0, 44.0);
                p.head = V3(24.0, 0.0, 92.0);
                p.headPitch = 0.04;
                p.fl = V3(10.0, 6.0, 5.0);
                p.fr = V3(10.0, -6.0, 5.0);
                p.hl = V3(0.0, 10.0, 5.0);
                p.hr = V3(0.0, -10.0, 5.0);
            }
            Act::Sleep | Act::LieDown => {
                // A giraffe folds its neck down to the ground to sleep.
                p.hip = V3(-14.0, 0.0, 22.0);
                p.chest = V3(10.0, 0.0, 26.0);
                p.head = V3(30.0, 0.0, 32.0 + breathe * 0.6);
                p.headPitch = 0.30;
                p.hipR = 13.0;
                p.chestR = 13.5;
            }
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                let k = if self.t < 0.09 { self.t / 0.09 } else { max(0.0, 1.0 - (self.t - 0.09) / 0.3) };
                if self.act != Act::RightPaw {
                    p.fl = V3(18.0 + k * 4.0, 6.0, 5.0 + k * 10.0);
                }
                if self.act != Act::LeftPaw {
                    p.fr = V3(18.0 + k * 4.0, -6.0, 5.0 + k * 10.0);
                }
                p.head.x += k * 3.0;
            }
            Act::Meow | Act::Purr => {
                let k = smooth(self.t / 0.12) * (1.0 - smooth((self.t - 0.8) / 0.25));
                p.mouth = k;
                p.head.x += 3.0 * k;
                p.head.z += 4.0 * k;
                p.headPitch = 0.10 - 0.2 * k;
            }
            Act::Roll => {
                p.rollY = self.rollAngle;
                p.hip = V3(-10.0, 0.0, 24.0);
                p.chest = V3(8.0, 0.0, 26.0);
                p.head = V3(20.0, 0.0, 30.0);
            }
            Act::Stretch | Act::Wake => {
                let k = sin(min(1.0, self.t) * std::f32::consts::PI);
                p.chest.z += 4.0 * k;
                p.head.z += 10.0 * k;
                p.headPitch = 0.10 - 0.16 * k;
            }
            Act::Loading => {
                p.headRoll = sin(self.time * 2.6) * 0.14;
            }
            _ => {
                p.chest.z += breathe * 0.6;
                p.head.z += breathe * 0.3;
            }
        }
        let look = wrapAngle(-std::f32::consts::PI / 2.0 - self.heading);
        if self.act == Act::Idle || self.act == Act::Walk || self.act == Act::Run {
            p.headYaw = max(-0.22, min(0.22, look));
        }
        p
    }

    /// Catalogue animals keep their own body plan when they sit or lie down.
    fn catalogSit(&self, p: &mut Pose, loaf: bool) {
        let b = sin(self.time * 2.1);
        match self.catalogAspect {
            Aspect::Fish | Aspect::Cetacean | Aspect::Serpent | Aspect::Jelly | Aspect::Cephalopod => {
                // These animals do not sit up. They only settle a little lower.
                let drop: f32 = if loaf { 4.0 } else { 1.5 };
                p.hip.z -= drop;
                p.chest.z -= drop;
                p.head.z -= drop;
            }
            Aspect::Arachnid | Aspect::Insect => {
                let drop: f32 = if loaf { 5.0 } else { 2.0 };
                p.hip.z -= drop;
                p.chest.z -= drop;
                p.head.z -= drop * 0.8;
            }
            Aspect::Bird => {
                let drop: f32 = if loaf { 10.0 } else { 6.0 };
                p.hip.z -= drop;
                p.chest.z -= drop * 0.7;
                p.head.z -= drop * 0.45;
                p.hl.z = 5.0;
                p.hr.z = 5.0;
            }
            _ => {
                if self.catalogGait == Gait::Hop && self.catalogProfile.has_extra(Extra::Pouches) {
                    // A kangaroo sits on its haunches with the tail braced behind.
                    p.hip = V3(-6.0, 0.0, 18.0 + b * 0.3);
                    p.chest = V3(2.0, 0.0, 40.0 + b * 0.4);
                    p.head = V3(8.0, 0.0, 60.0 + b * 0.5);
                    p.hipR = 12.4;
                    p.chestR = 9.8;
                    p.hl = V3(-2.0, 10.0, 5.0);
                    p.hr = V3(-2.0, -10.0, 5.0);
                    p.fl = V3(10.0, 4.0, 28.0);
                    p.fr = V3(10.0, -4.0, 28.0);
                    p.tailUp = -0.72;
                    p.tailCurl = 0.02;
                } else {
                    // A four-legged animal lowers its hindquarters and keeps its
                    // own body thickness, rather than sitting up like a cat.
                    let bodyGirth = min(self.catalogProfile.girth, 1.20);
                    let long = self.catalogProfile.body_len;
                    p.hip = V3(-14.0 * long, 0.0, if loaf { 16.0 } else { 20.0 });
                    p.chest = V3(8.0 * long, 0.0, if loaf { 16.0 } else { 28.0 + b * 0.4 });
                    p.head = V3(
                        20.0 * long,
                        0.0,
                        if loaf { 22.0 } else { 46.0 + b * 0.5 + (self.catalogProfile.neck - 1.0) * 14.0 },
                    );
                    p.hipR = 14.5 * bodyGirth;
                    p.chestR = 13.5 * bodyGirth;
                    p.fl = V3(12.0, 7.0, 5.0);
                    p.fr = V3(12.0, -7.0, 5.0);
                    p.hl = V3(if loaf { -8.0 } else { -4.0 }, 10.0, 5.0);
                    p.hr = V3(if loaf { -8.0 } else { -4.0 }, -10.0, 5.0);
                    if self.catalogProfile.head == HeadShape::Flat && self.catalogProfile.gait == Gait::Waddle {
                        p.hip = V3(-24.0, 0.0, if loaf { 16.0 } else { 20.0 });
                        p.chest = V3(8.0, 0.0, if loaf { 16.0 } else { 22.0 });
                        p.head = V3(28.0, 0.0, if loaf { 22.0 } else { 30.0 });
                        p.hipR = 16.0;
                        p.chestR = 15.4;
                    }
                    if self.catalogProfile.legs == LegStyle::Hoofed && self.catalogProfile.tail_len >= 1.0 {
                        p.tailUp = -1.05;
                        p.tailCurl = 0.03;
                    } else {
                        p.tailUp = if loaf { 0.05 } else { 0.35 };
                    }
                }
            }
        }
        if loaf {
            p.headPitch = 0.12;
            p.eyeOpen = 0.15;
        }
    }

    /// The catalogue body plan: one parameterised pose driven by the species' gait.
    fn catalogTarget(&self) -> Pose {
        let mut p = Pose::default();
        let w: f32 = self.phase * 2.0 * std::f32::consts::PI;
        let bodyScale = max(
            0.35,
            min(
                1.6,
                (self.catalogProfile.leg_len + self.catalogProfile.body_len + self.catalogProfile.girth) / 3.0,
            ),
        );
        let breatheRate: f32 = 2.3 / bodyScale;
        let breathe = sin(self.time * breatheRate);
        let bodyLen = self.catalogProfile.body_len;
        let girth = self.catalogProfile.girth;
        let legLen = self.catalogProfile.leg_len;
        let neckLen = self.catalogProfile.neck;
        let prof = &self.catalogProfile;

        // A horizontal swimmer lies flat; a serpent lies even flatter; the rest stand.
        match self.catalogAspect {
            Aspect::Fish | Aspect::Cetacean => {
                if prof.has_extra(Extra::Upright) {
                    // A seahorse holds its body upright, with the head at the top
                    // and a prehensile tail curling down toward the ground.
                    p.hip = V3(-2.0, 0.0, 22.0);
                    p.chest = V3(2.0, 0.0, 38.0);
                    p.head = V3(8.0, 0.0, 54.0);
                    p.headPitch = 0.18;
                    p.hipR = 8.5 * girth;
                    p.chestR = 10.5 * girth;
                    p.tailUp = -1.15;
                    p.tailCurl = 0.55;
                    p.tailWave = 0.2;
                    p.fl = V3(6.0, 5.0, 18.0);
                    p.fr = V3(6.0, -5.0, 18.0);
                    p.hl = V3(-4.0, 5.0, 10.0);
                    p.hr = V3(-4.0, -5.0, 10.0);
                } else {
                    p.hip = V3(-18.0 * bodyLen, 0.0, 26.0);
                    p.chest = V3(10.0 * bodyLen, 0.0, 29.0);
                    p.head = V3(26.0 * bodyLen, 0.0, 30.0);
                    p.headPitch = 0.04;
                    p.hipR = 15.5 * girth;
                    p.chestR = 17.5 * girth;
                    p.tailUp = 0.25;
                    p.tailCurl = 0.05;
                    p.tailWave = 0.55;
                    p.fl = V3(12.0, 8.0, 4.0);
                    p.fr = V3(12.0, -8.0, 4.0);
                    p.hl = V3(-14.0, 8.0, 4.0);
                    p.hr = V3(-14.0, -8.0, 4.0);
                }
            }
            Aspect::Serpent => {
                p.hip = V3(-18.0 * bodyLen, 0.0, 14.0);
                p.chest = V3(10.0 * bodyLen, 0.0, 15.0);
                p.head = V3(24.0 * bodyLen, 0.0, 17.0);
                p.headPitch = 0.06;
                p.hipR = 12.5 * girth;
                p.chestR = 13.0 * girth;
                p.tailUp = 0.12;
                p.tailCurl = 0.06;
                p.tailWave = 0.7;
                p.fl = V3(10.0, 9.0, 3.0);
                p.fr = V3(10.0, -9.0, 3.0);
                p.hl = V3(-14.0, 9.0, 3.0);
                p.hr = V3(-14.0, -9.0, 3.0);
                if !prof.has_extra(Extra::Limbless) {
                    // A lizard stands on four legs, higher than a snake.
                    p.hip.z += 10.0;
                    p.chest.z += 10.0;
                    p.head.z += 11.0;
                    p.hipR = 11.2 * girth;
                    p.chestR = 10.4 * girth;
                }
            }
            Aspect::Jelly => {
                p.hip = V3(-6.0, 0.0, 16.0);
                p.chest = V3(4.0, 0.0, 30.0);
                p.head = V3(4.0, 0.0, 32.0);
                p.headPitch = 0.0;
                p.hipR = 9.0 * girth;
                p.chestR = 10.0 * girth;
                p.tailUp = 0.0;
                p.tailCurl = 0.0;
                p.eyeOpen = 0.0;
                p.fl = V3(4.0, 6.0, 12.0);
                p.fr = V3(4.0, -6.0, 12.0);
                p.hl = V3(-4.0, 6.0, 10.0);
                p.hr = V3(-4.0, -6.0, 10.0);
            }
            Aspect::Arachnid | Aspect::Insect => {
                if prof.has_extra(Extra::Claws) && !prof.has_extra(Extra::Stinger) {
                    // A lobster lies long and low, with the claws held in front.
                    p.hip = V3(-16.0 * bodyLen, 0.0, 16.0);
                    p.chest = V3(8.0 * bodyLen, 0.0, 17.0);
                    p.head = V3(20.0 * bodyLen, 0.0, 18.0);
                    p.hipR = 7.2 * min(girth, 1.05);
                    p.chestR = 7.6 * min(girth, 1.05);
                } else if prof.has_extra(Extra::Stinger) {
                    p.hip = V3(-12.0 * bodyLen, 0.0, 15.0);
                    p.chest = V3(8.0 * bodyLen, 0.0, 16.0);
                    p.head = V3(18.0 * bodyLen, 0.0, 17.0);
                    p.hipR = 7.6 * min(girth, 1.05);
                    p.chestR = 7.8 * min(girth, 1.05);
                } else if self.catalogAspect == Aspect::Arachnid {
                    // A spider carries a round abdomen behind a smaller front body.
                    p.hip = V3(-12.0, 0.0, 18.0);
                    p.chest = V3(4.0, 0.0, 20.0);
                    p.head = V3(12.0, 0.0, 20.0);
                    p.hipR = 9.2 * min(girth, 1.0);
                    p.chestR = 6.4 * min(girth, 1.0);
                } else {
                    p.hip = V3(-10.0 * bodyLen, 0.0, 16.0);
                    p.chest = V3(6.0 * bodyLen, 0.0, 17.0);
                    p.head = V3(14.0 * bodyLen, 0.0, 18.0);
                    p.hipR = 7.2 * min(girth, 1.0);
                    p.chestR = 6.6 * min(girth, 1.0);
                }
                p.headPitch = 0.04;
                p.hip.z += 6.0;
                p.chest.z += 6.0;
                p.head.z += 6.0;
                p.tailUp = 0.1;
                p.tailCurl = 0.05;
                p.fl = V3(8.0, 9.0, 3.0);
                p.fr = V3(8.0, -9.0, 3.0);
                p.hl = V3(-9.0, 9.0, 3.0);
                p.hr = V3(-9.0, -9.0, 3.0);
            }
            Aspect::Cephalopod => {
                // An octopus sits as a rounded mantle, with the arms hanging down.
                p.hip = V3(-3.0, 0.0, 26.0);
                p.chest = V3(3.0, 0.0, 34.0);
                p.head = V3(5.0, 0.0, 40.0);
                p.headPitch = 0.02;
                p.hipR = 12.5 * min(girth, 1.18);
                p.chestR = 13.5 * min(girth, 1.18);
                p.tailUp = 0.0;
                p.tailCurl = 0.0;
                p.fl = V3(6.0, 8.0, 8.0);
                p.fr = V3(6.0, -8.0, 8.0);
                p.hl = V3(-6.0, 8.0, 8.0);
                p.hr = V3(-6.0, -8.0, 8.0);
            }
            Aspect::Bird => {
                // A bird stands on two legs, with the body held more upright than
                // a mammal and the tail pointing back rather than curled over it.
                let stand = (legLen - 1.0) * 20.0;
                p.hip = V3(-8.0 * bodyLen, 0.0, 30.0 + stand);
                p.chest = V3(6.0 * bodyLen, 0.0, 40.0 + stand);
                let neckGap = prof.neck_gap();
                p.head = V3(14.0 * bodyLen, 0.0, 54.0 + stand + neckGap);
                p.headPitch = 0.04;
                let bodyGirth = min(girth, 1.18);
                p.hipR = 12.4 * bodyGirth;
                p.chestR = 12.8 * bodyGirth;
                p.fl = V3(4.0, 5.0, 28.0);
                p.fr = V3(4.0, -5.0, 28.0);
                p.hl = V3(-2.0, 6.5, 5.0);
                p.hr = V3(-2.0, -6.5, 5.0);
                p.tailUp = 0.16;
                p.tailCurl = 0.02;
                p.tailWave = 0.06;
                if neckLen > 1.6 {
                    // A swan, flamingo or ostrich keeps a level body, with the
                    // long neck rising from the chest.
                    p.hip = V3(-18.0 * bodyLen, 0.0, 24.0 + stand);
                    p.chest = V3(10.0 * bodyLen, 0.0, 28.0 + stand);
                    let birdGap = max(0.0, (neckLen - 1.6) * 30.0);
                    p.head = V3(16.0 * bodyLen, 0.0, 62.0 + stand + birdGap);
                    p.headPitch = 0.02;
                    p.hipR = 13.2 * bodyGirth;
                    p.chestR = 11.6 * bodyGirth;
                    p.hl = V3(-6.0, 6.5, 5.0);
                    p.hr = V3(-6.0, -6.5, 5.0);
                }
            }
            _ => {
                // A four-legged animal stands on four legs.
                let stand = (legLen - 1.0) * 22.0
                    + max(0.0, min(girth, 1.20) - 1.0) * 10.0
                    + if legLen < 0.75 { 14.0 } else { 0.0 };
                p.hip = V3(-17.0 * bodyLen, 0.0, 30.0 + stand);
                p.chest = V3(11.0 * bodyLen, 0.0, 31.0 + stand);
                let neckGap = prof.neck_gap();
                p.head = V3(23.0 * bodyLen, 0.0, 54.0 + stand + neckGap);
                p.headPitch = 0.24;
                // Keep the torso from swelling so far that it swallows the legs.
                let bodyGirth = min(girth, 1.20);
                p.hipR = 14.5 * bodyGirth;
                p.chestR = 13.5 * bodyGirth;
                p.fl = V3(13.0, 7.0, 5.0);
                p.fr = V3(13.0, -7.0, 5.0);
                p.hl = V3(-20.0, 7.5, 5.0);
                p.hr = V3(-20.0, -7.5, 5.0);
                if prof.aspect == Aspect::Quadruped
                    && prof.muzzle == MuzzleShape::Long
                    && prof.ears == EarShape::Tiny
                    && prof.leg_len < 0.6
                {
                    // A mole stands low, with the snout out front.
                    p.headPitch = 0.02;
                }
                if prof.ears == EarShape::Tiny
                    && prof.head == HeadShape::Round
                    && prof.muzzle == MuzzleShape::Blunt
                    && prof.girth >= 1.14
                    && prof.tail_len < 0.4
                {
                    // A sloth hangs its long arms forward and out from a rounded body.
                    p.chest.z += 2.0;
                    p.head.z += 2.0;
                }
                p.tailUp = 0.98;
                p.tailCurl = 0.135;
                p.tailWave = 0.1;
                if prof.legs == LegStyle::Hoofed && prof.tail_len >= 1.0 {
                    p.tailUp = -1.12;
                    p.tailCurl = 0.03;
                }
                if prof.has_extra(Extra::Hump) {
                    // A camel carries the head high on a long neck.
                    p.head = V3(18.0 * bodyLen, 0.0, 64.0 + stand + (neckLen - 1.0) * 22.0);
                    p.headPitch = 0.08;
                }
                if prof.has_extra(Extra::Mane) && !prof.has_extra(Extra::Ruff) {
                    // A horse holds the neck high and the head forward.
                    p.chest.z += 4.0;
                    p.head = V3(26.0 * bodyLen, 0.0, 70.0 + stand + (neckLen - 1.0) * 18.0);
                    p.headPitch = 0.10;
                }
                if prof.head == HeadShape::Flat
                    && prof.gait == Gait::Waddle
                    && self.catalogAspect == Aspect::Quadruped
                {
                    // A hippo is a long barrel on short legs.
                    p.hip = V3(-34.0, 0.0, 34.0);
                    p.chest = V3(6.0, 0.0, 35.0);
                    p.head = V3(38.0, 0.0, 38.0);
                    p.headPitch = 0.02;
                    p.hipR = 14.4;
                    p.chestR = 13.8;
                    p.fl = V3(16.0, 9.0, 5.0);
                    p.fr = V3(16.0, -9.0, 5.0);
                    p.hl = V3(-28.0, 9.5, 5.0);
                    p.hr = V3(-28.0, -9.5, 5.0);
                    p.tailUp = 0.15;
                    p.tailCurl = 0.04;
                }
                if self.catalogGait == Gait::Hop && prof.has_extra(Extra::Pouches) {
                    // A kangaroo stands on thick hind legs.
                    p.hip = V3(-10.0, 0.0, 28.0 + stand);
                    p.chest = V3(0.0, 0.0, 52.0 + stand);
                    p.head = V3(8.0, 0.0, 72.0 + stand + (neckLen - 1.0) * 12.0);
                    p.headPitch = 0.04;
                    p.hipR = 12.2;
                    p.chestR = 9.6;
                    p.hl = V3(-8.0, 11.0, 5.0);
                    p.hr = V3(-8.0, -11.0, 5.0);
                    p.fl = V3(11.0, 4.0, 36.0);
                    p.fr = V3(11.0, -4.0, 36.0);
                    p.tailUp = -0.78;
                    p.tailCurl = 0.01;
                } else if self.catalogGait == Gait::Hop
                    && prof.ears == EarShape::BigEars
                    && prof.body_len < 0.9
                {
                    // A jerboa hops on its hind legs.
                    p.hip = V3(-8.0, 0.0, 30.0 + stand);
                    p.chest = V3(0.0, 0.0, 50.0 + stand);
                    p.head = V3(8.0, 0.0, 68.0 + stand + (neckLen - 1.0) * 12.0);
                    p.headPitch = 0.04;
                    p.hipR = 11.0;
                    p.chestR = 9.0;
                    p.hl = V3(-7.0, 9.0, 5.0);
                    p.hr = V3(-7.0, -9.0, 5.0);
                    p.fl = V3(10.0, 3.5, 34.0);
                    p.fr = V3(10.0, -3.5, 34.0);
                    p.tailUp = -0.62;
                    p.tailCurl = 0.02;
                }
            }
        }
        // Resting actions keep the standing body plan. The gait used to run
        // first, so Idle still cycled the feet even after the act override.
        let resting = matches!(
            self.act,
            Act::Idle
                | Act::Sit
                | Act::Purr
                | Act::Meow
                | Act::LeftPaw
                | Act::RightPaw
                | Act::BothPaws
                | Act::LieDown
                | Act::Loading
                | Act::Sleep
        );
        // The gait decides the motion.
        if !resting {
        match self.catalogGait {
            Gait::Walk => {
                // The stride has to suit the animal's legs.
                let reach: f32 = 22.0 * (0.55 + 0.45 * legLen);
                p.fl += self.foot(self.phase, 8.0, reach);
                p.hr += self.foot(self.phase + 0.08, 7.0, reach);
                p.fr += self.foot(self.phase + 0.5, 8.0, reach);
                p.hl += self.foot(self.phase + 0.58, 7.0, reach);
                let bob = sin(w * 2.0) * 1.6;
                p.hip.z += bob;
                p.chest.z -= bob * 0.6;
                p.head.z -= bob * 0.5;
                p.head.x += sin(w * 2.0 + 0.6) * 0.9;
                p.hip.y = sin(w) * 1.2;
                p.chest.y = -sin(w);
                if prof.legs == LegStyle::Hoofed && prof.tail_len >= 1.0 {
                    p.tailUp = -1.08 + sin(w * 2.0) * 0.04;
                    p.tailSide = sin(w) * 0.22;
                    p.tailCurl = 0.03;
                    p.tailWave = 0.08;
                } else if self.catalogGait == Gait::Hop && prof.has_extra(Extra::Pouches) {
                    p.tailUp = -0.70;
                    p.tailSide = sin(w) * 0.12;
                    p.tailCurl = 0.01;
                    p.tailWave = 0.04;
                } else {
                    p.tailUp = 0.95 + sin(w * 2.0) * 0.07;
                    p.tailSide = sin(w) * 0.32;
                    p.tailCurl = 0.15;
                    p.tailWave = 0.14;
                }
                p.squash = sin(w * 2.0 + 0.5) * 0.022;
            }
            Gait::Trot => {
                // A two-beat diagonal pace.
                let reach: f32 = 24.0 * (0.55 + 0.45 * legLen);
                p.fl += self.foot(self.phase, 6.0, reach);
                p.hr += self.foot(self.phase + 0.5, 6.0, reach);
                p.fr += self.foot(self.phase + 0.5, 6.0, reach);
                p.hl += self.foot(self.phase, 6.0, reach);
                // The trot bounces the body twice for every stride.
                let bob = sin(w * 2.0) * 2.4;
                p.hip.z += bob;
                p.chest.z -= bob * 0.6;
                p.head.z -= bob * 0.5;
                p.head.x += sin(w * 2.0 + 0.6) * 1.2;
                p.hip.y = sin(w) * 0.6;
                p.chest.y = -sin(w) * 0.5;
                p.tailUp = 0.95 + sin(w * 2.0) * 0.06;
                p.tailSide = sin(w) * 0.24;
                p.tailCurl = 0.14;
                p.tailWave = 0.12;
                p.squash = sin(w * 2.0 + 0.5) * 0.02;
            }
            Gait::Scamper => {
                // Small, fast, jittery: many tiny steps and a quick body tremble.
                let sc: f32 = 2.6;
                let reach = max(
                    14.0,
                    (if self.speed > 0.0 { self.speed / max(0.2, self.gait) } else { 0.0 }) / sc
                        * self.stanceShare,
                );
                // The feet cycle several times in one body cycle.
                let c = self.cycles * sc;
                p.fl += self.foot_c(c, 4.0, reach, sc);
                p.hr += self.foot_c(c + 0.08, 4.0, reach, sc);
                p.fr += self.foot_c(c + 0.5, 4.0, reach, sc);
                p.hl += self.foot_c(c + 0.58, 4.0, reach, sc);
                p.hip.z += sin(w * 6.0) * 0.7;
                p.chest.z += sin(w * 6.0 + 1.0) * 0.7;
                p.head.z += sin(w * 6.0 + 0.5) * 0.9;
                p.tailSide = sin(w * 3.0) * 0.4;
                p.squash = sin(w * 6.0) * 0.02;
            }
            Gait::Waddle => {
                // A rolling side-to-side sway, the way a duck or a hippo moves.
                let roll = sin(w);
                p.hip.y += roll * 3.2;
                p.chest.y -= roll * 3.2;
                p.head.y += roll * 4.5;
                p.hip.z += abs(roll) * 1.6;
                p.chest.z += abs(roll) * 1.2;
                p.headRoll = roll * 0.10;
                let rollBack = self.groundDrift() * frac(self.phase);
                let fl0 = self.foot(self.phase, 3.0, 20.0);
                let fr0 = self.foot(self.phase + 0.5, 3.0, 20.0);
                let hl0 = self.foot(self.phase + 0.5, 3.0, 20.0);
                let hr0 = self.foot(self.phase, 3.0, 20.0);
                p.fl = V3(p.fl.x + fl0.x, p.fl.y - rollBack, p.fl.z + fl0.z);
                p.fr = V3(p.fr.x + fr0.x, p.fr.y - rollBack, p.fr.z + fr0.z);
                p.hl = V3(p.hl.x + hl0.x, p.hl.y - rollBack, p.hl.z + hl0.z);
                p.hr = V3(p.hr.x + hr0.x, p.hr.y - rollBack, p.hr.z + hr0.z);
                p.tailSide = roll * 0.3;
                p.squash = roll * 0.03;
                if self.catalogAspect == Aspect::Bird {
                    // A wading bird lifts its head with every step.
                    let step = max(0.0, sin(w));
                    p.head.z += step * 4.0;
                    p.head.x += step * 1.6;
                    p.headPitch -= step * 0.12;
                    if prof.has_extra(Extra::BentBill) {
                        // A flamingo stands on one leg and tucks the other up
                        // under its body, and it swaps the legs every so often.
                        let swap = sin(self.time * 0.55) > 0.0;
                        if swap {
                            p.hr = V3(p.hr.x - 2.0, p.hr.y, p.hr.z + 30.0);
                        } else {
                            p.hl = V3(p.hl.x - 2.0, p.hl.y, p.hl.z + 30.0);
                        }
                        // The body leans a little over the standing leg.
                        p.hip.y += if swap { -1.6 } else { 1.6 };
                        p.chest.y += if swap { 1.2 } else { -1.2 };
                    }
                }
            }
            Gait::Slither => {
                // An S-wave runs from the head down the body.
                let a = sin(w * 2.0) * 5.5;
                p.chest.y += a;
                p.head.y += a * 1.6;
                p.hip.y += a * 0.8;
                p.headRoll = sin(w * 2.0 - 0.8) * 0.10;
                p.head.x += sin(w * 2.0) * 1.5;
                p.tailSide = sin(w * 2.0 - 1.4) * 0.5;
                p.tailSideCurl = sin(w * 2.0 - 1.4) * 0.35;
                p.squash = sin(w * 4.0) * 0.02;
                // The legs are short and stay on the ground, so they step.
                let fl0 = legStep(self.phase, self.groundDrift(), self.stanceShare, 4.0);
                let fr0 = legStep(self.phase + 0.5, self.groundDrift(), self.stanceShare, 4.0);
                let hl0 = legStep(self.phase + 0.5, self.groundDrift(), self.stanceShare, 4.0);
                let hr0 = legStep(self.phase, self.groundDrift(), self.stanceShare, 4.0);
                p.fl = V3(p.fl.x + fl0.x, p.fl.y, p.fl.z + fl0.z);
                p.fr = V3(p.fr.x + fr0.x, p.fr.y, p.fr.z + fr0.z);
                p.hl = V3(p.hl.x + hl0.x, p.hl.y, p.hl.z + hl0.z);
                p.hr = V3(p.hr.x + hr0.x, p.hr.y, p.hr.z + hr0.z);
            }
            Gait::Scuttle => {
                // Many legs move in a travelling ripple, and the body rocks with them.
                let ripple = sin(w * 2.0);
                p.hip.y += ripple * 2.4;
                p.chest.y += ripple * 1.6;
                p.head.y += ripple * 3.6;
                p.chest.z += abs(ripple) * 1.6;
                p.head.z += abs(ripple) * 2.0;
                p.headRoll = ripple * 0.08;
                p.tailSide = ripple * 0.35;
                p.squash = ripple * 0.025;
                if prof.has_extra(Extra::Stinger) {
                    // A scorpion sweeps its tail from side to side.
                    p.tailSide = sin(w * 1.0) * 0.85;
                    p.tailCurl = 0.05 + sin(w * 1.0 + 0.8) * 0.06;
                    p.tailUp = 0.3 + sin(w * 0.6) * 0.12;
                }
                // The same rule for the many-legged animals: their legs step.
                let fl0 = legStep(self.phase, self.groundDrift(), self.stanceShare, 4.0);
                let fr0 = legStep(self.phase + 0.5, self.groundDrift(), self.stanceShare, 4.0);
                let hl0 = legStep(self.phase + 0.5, self.groundDrift(), self.stanceShare, 4.0);
                let hr0 = legStep(self.phase, self.groundDrift(), self.stanceShare, 4.0);
                p.fl = V3(p.fl.x + fl0.x, p.fl.y, p.fl.z + fl0.z);
                p.fr = V3(p.fr.x + fr0.x, p.fr.y, p.fr.z + fr0.z);
                p.hl = V3(p.hl.x + hl0.x, p.hl.y, p.hl.z + hl0.z);
                p.hr = V3(p.hr.x + hr0.x, p.hr.y, p.hr.z + hr0.z);
            }
            Gait::Flutter => {
                // Wings beat fast; the body lifts and drops with them.
                let beat = sin(w * 4.0);
                p.lift = max(0.0, beat) * 4.0;
                p.chest.z += abs(beat) * 1.4;
                p.head.z += abs(beat) * 2.0;
                p.fl.z += max(0.0, beat) * 9.0;
                p.fr.z += max(0.0, -beat) * 9.0;
                p.tailSide = sin(w * 2.0) * 0.25;
                p.squash = beat * 0.03;
            }
            Gait::Pulse => {
                // A bell contracts and relaxes.
                if self.catalogAspect == Aspect::Cephalopod {
                    // The jet: the body contracts and the animal is pushed back.
                    let jet = max(0.0, sin(w));
                    p.squash = -jet * 0.22;
                    p.chest.z += jet * 2.0;
                    p.hip.z += jet * 1.2;
                    p.chest.x -= jet * 7.0;
                    p.hip.x -= jet * 6.0;
                    p.head.x -= jet * 8.0;
                    // The arms stream backwards as the water goes out.
                    p.fl = V3(6.0 - jet * 5.0, 8.0, 8.0 + jet * 2.0);
                    p.fr = V3(6.0 - jet * 5.0, -8.0, 8.0 + jet * 2.0);
                    p.hl = V3(-6.0 - jet * 5.0, 8.0, 8.0 + jet * 2.0);
                    p.hr = V3(-6.0 - jet * 5.0, -8.0, 8.0 + jet * 2.0);
                    p.tailSide = sin(w * 2.0) * 0.2;
                } else {
                    let pulse = sin(w * 2.0);
                    p.chest.z += pulse * 3.5;
                    p.hip.z += pulse * 2.0;
                    p.squash = pulse * 0.14;
                    p.head.z += pulse * 1.5;
                }
            }
            Gait::Swim => {
                // A horizontal S-wave, the same idea as the fish but slower.
                let a = sin(w * 1.6) * 4.0;
                p.chest.y += a;
                p.head.y += a * 1.5;
                p.hip.y += a * 0.9;
                p.headRoll = sin(w * 1.6 - 0.8) * 0.10;
                p.tailSide = sin(w * 1.6 - 1.4) * 0.35;
                p.tailSideCurl = sin(w * 1.6 - 1.4) * 0.28;
            }
            Gait::Hop => {
                // Crouch, launch, glide, land.
                let tt = frac(self.phase);
                // The flight is the middle of the cycle.
                let flight = smooth((tt - 0.16) / 0.28) * smooth((0.84 - tt) / 0.28);
                // A kangaroo and a jerboa bound much higher than a rabbit.
                let bound = prof.has_extra(Extra::Pouches)
                    || (prof.ears == EarShape::BigEars && prof.body_len < 0.9);
                let height: f32 = if bound { 22.0 } else { 13.0 };
                p.lift = flight * height;
                p.hip.z += flight * height * 0.42;
                p.chest.z += flight * height * 0.68;
                p.head.z += flight * height * 0.85;
                // The animal stretches out as it rises and gathers itself as it falls.
                p.squash = -flight * if bound { 0.15 } else { 0.10 };
                p.headPitch += flight * 0.10;
                let tuck: f32 = flight * if bound { 9.0 } else { 6.0 };
                let drop = flight * height;
                let hl0 = self.foot(self.phase + 0.5, 6.0, 24.0);
                let hr0 = self.foot(self.phase + 0.5, 6.0, 24.0);
                let fl0 = self.foot(self.phase + 0.5, 6.0, 24.0);
                let fr0 = self.foot(self.phase + 0.5, 6.0, 24.0);
                p.hl = V3(p.hl.x + hl0.x, p.hl.y, p.hl.z + hl0.z - drop + tuck);
                p.hr = V3(p.hr.x + hr0.x, p.hr.y, p.hr.z + hr0.z - drop + tuck);
                p.fl = V3(p.fl.x + fl0.x, p.fl.y, p.fl.z + fl0.z - drop + tuck);
                p.fr = V3(p.fr.x + fr0.x, p.fr.y, p.fr.z + fr0.z - drop + tuck);
            }
        }
        }

        // The action overrides the gait.
        match self.act {
            Act::Idle | Act::Purr | Act::Meow | Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                p.head.z += breathe * 0.7;
                p.chest.z += breathe * 0.4;
                p.tailUp += sin(self.time * 1.7) * 0.14;
                p.tailCurl += sin(self.time * 1.7 - 0.9) * 0.1;
                p.tailSide = sin(self.time * 1.1) * 0.3;
                // Feet stay planted, with a small standing stagger so the
                // left and right hooves are not stacked on one x.
                if self.catalogAspect == Aspect::Quadruped {
                    p.fl.x += 2.2;
                    p.fr.x -= 2.6;
                    p.hl.x += 1.6;
                    p.hr.x -= 2.2;
                }
                if self.act == Act::Meow {
                    // The call: the head lifts and the mouth opens.
                    let k = smooth(self.t / 0.12) * (1.0 - smooth((self.t - 0.8) / 0.25));
                    p.mouth = k;
                    p.headPitch += 0.3 * k;
                    p.head.z += 3.0 * k;
                    p.earBack = 0.35 * k;
                } else if self.act == Act::Purr {
                    p.head.y = sin(self.time * 40.0) * 0.5;
                    p.hip.y = -sin(self.time * 40.0) * 0.5;
                }
            }
            Act::Sit => self.catalogSit(&mut p, false),
            Act::LieDown => self.catalogSit(&mut p, true),
            Act::Sleep => {
                if self.t < 0.45 {
                    self.catalogSit(&mut p, false);
                } else {
                    self.catalogSit(&mut p, true);
                }
            }
            Act::Loading => {
                self.catalogSit(&mut p, false);
                p.headRoll = sin(self.time * 2.6) * 0.2;
                p.head.y = -sin(self.time * 2.6) * 2.5;
            }
            Act::Roll => {
                p.rollY = self.rollAngle;
                p.hip = V3(-6.0, 0.0, 21.0);
                p.chest = V3(6.0, 0.0, 23.0);
                p.head = V3(9.0, 0.0, 27.0);
                p.hipR = 18.5;
                p.chestR = 18.0;
                p.headPitch = -0.7;
                p.earBack = 0.8;
                p.tuck = 1.0;
                p.tailBase = V3(-13.0, 0.0, -4.0);
                p.tailUp = -1.2;
                p.tailCurl = 0.62;
                p.tailWave = 0.0;
            }
            Act::Wake => {
                if self.t < 0.12 {
                    self.loaf(&mut p);
                } else if self.t < 0.65 {
                    self.bow(&mut p);
                }
            }
            Act::Stretch => {
                if self.t < 1.1 {
                    self.bow(&mut p);
                    p.tailUp += sin(self.time * 6.0) * 0.1;
                }
            }
            Act::Dig => {
                let dw = self.time * 13.0;
                let l = max(0.0, sin(dw));
                let r = max(0.0, sin(dw + std::f32::consts::PI));
                if self.wallScratch {
                    p.hip = V3(-10.0, 0.0, 40.0 + sin(dw * 2.0) * 1.0);
                    p.chest = V3(12.0, 0.0, 36.0 + sin(dw * 2.0) * 1.2);
                    p.head = V3(22.0, sin(dw * 0.5) * 1.5, 52.0);
                    p.headPitch = 0.42;
                    p.earBack = 0.12;
                    p.fl = V3(26.0, 6.5, 22.0 + l * 16.0);
                    p.fr = V3(26.0, -6.5, 22.0 + r * 16.0);
                    p.hl = V3(-16.0, 8.0, 5.0);
                    p.hr = V3(-16.0, -8.0, 5.0);
                    p.tailUp = 1.15;
                    p.tailSide = sin(dw * 0.5) * 0.35;
                } else {
                    p.hip = V3(-14.0, 0.0, 38.0 + sin(dw * 2.0) * 1.2);
                    p.chest = V3(14.0, 0.0, 23.0 - sin(dw * 2.0) * 1.0);
                    p.head = V3(29.0, sin(dw * 0.5) * 2.5, 29.0 + sin(dw * 2.0) * 1.5);
                    p.headPitch = -0.35;
                    p.earBack = 0.25;
                    p.fl = V3(24.0 + sin(dw) * 10.0, 6.5, 5.0 + l * 10.0);
                    p.fr = V3(24.0 + sin(dw + std::f32::consts::PI) * 10.0, -6.5, 5.0 + r * 10.0);
                    p.hl = V3(-18.0, 8.0, 5.0);
                    p.hr = V3(-18.0, -8.0, 5.0);
                    p.tailUp = 1.25;
                    p.tailSide = sin(dw * 0.5) * 0.45;
                }
            }
            Act::Run => self.catalogRun(&mut p),
            Act::Fall => {
                p.tailUp = 0.5;
                if self.t < 0.8 {
                    self.run(&mut p);
                    p.head.z += 4.0;
                } else if self.t < 2.15 {
                    let k = sin(self.time * 9.0) * 1.5;
                    p.rollX = std::f32::consts::PI * 0.9;
                    p.lift = 2.0;
                    p.hip = V3(-16.0, 0.0, 33.0);
                    p.chest = V3(12.0, 0.0, 34.0);
                    p.head = V3(34.0, 0.0, 37.0);
                    p.headPitch = -0.85;
                    p.headYaw = 0.35 * self.viewSide();
                    p.fl = V3(14.0 + k, 8.0, 1.0);
                    p.fr = V3(10.0 - k, -8.0, 1.0);
                    p.hl = V3(-20.0 - k, 8.0, 1.0);
                    p.hr = V3(-16.0 + k, -8.0, 1.0);
                    p.tailUp = 0.0;
                    p.tailCurl = 0.02;
                } else {
                    self.loaf(&mut p);
                    p.head.z += 8.0;
                }
            }
            _ => {}
        }

        // Look toward the pointer, like the other animals do.
        let look = wrapAngle(-std::f32::consts::PI / 2.0 - self.heading);
        if self.act == Act::Idle || self.act == Act::Walk || self.act == Act::Run {
            p.headYaw = max(-0.25, min(0.25, look));
        }
        p
    }

    /// Catalogue Run is a longer, lifted stride, not the same walk played faster.
    fn catalogRun(&self, p: &mut Pose) {
        let w = self.phase * 2.0 * std::f32::consts::PI;
        let s = sin(w);
        let c = cos(w);
        let legLen = self.catalogProfile.leg_len;
        match self.catalogGait {
            Gait::Hop => {
                p.lift *= 1.22;
                p.hip.z += p.lift * 0.08;
                p.chest.z += p.lift * 0.10;
                p.head.z += p.lift * 0.12;
                p.earBack = 0.28;
            }
            Gait::Pulse | Gait::Swim | Gait::Flutter => {
                p.chest.y *= 1.35;
                p.head.y *= 1.35;
                p.hip.y *= 1.25;
                p.lift += max(0.0, s) * 3.0;
                p.squash *= 1.25;
            }
            _ => {
                let reach: f32 = 36.0 * (0.55 + 0.45 * legLen);
                // A run has a suspension phase: duty factor below half and
                // two diagonal pairs, so the body lifts between contacts.
                let share = 0.38;
                let st = self.stanceFor(reach, share);
                p.lift = self.flightLift(
                    &[self.phase, self.phase + 0.5, self.phase + 0.5, self.phase],
                    st,
                    6.5,
                );
                let fl = self.foot_share(self.phase, 10.0, reach, share);
                let fr = self.foot_share(self.phase + 0.5, 10.0, reach, share);
                let hl = self.foot_share(self.phase + 0.5, 8.0, reach * 0.95, share);
                let hr = self.foot_share(self.phase, 8.0, reach * 0.95, share);
                // Keep each foot's lateral plant from the body plan, and
                // replace the walk stride with a longer run.
                let fx: f32 = if self.catalogAspect == Aspect::Bird { 6.0 } else { 14.0 };
                let hx: f32 = if self.catalogAspect == Aspect::Bird { -9.0 } else { -17.0 };
                p.fl = V3(fx + fl.x, p.fl.y, 5.0 + fl.z);
                p.fr = V3(fx + fr.x, p.fr.y, 5.0 + fr.z);
                p.hl = V3(hx + hl.x, p.hl.y, 5.0 + hl.z);
                p.hr = V3(hx + hr.x, p.hr.y, 5.0 + hr.z);
                p.hip.z += c * 3.2;
                p.chest.z -= c * 2.4;
                p.head.z -= c * 2.0;
                p.head.x += s * 2.4;
                p.squash = s * 0.04;
                p.earBack = 0.32;
                p.tailUp = 0.55 + c * 0.18;
                p.tailWave = 0.18;
            }
        }
    }

    /// The bird body plan: an upright body on two legs, with a bobbing head.
    fn birdTarget(&self) -> Pose {
        let mut p = Pose::default();

        // Torso: higher and more upright than a four-legged animal.
        if self.birdIsPenguin {
            p.hip = V3(-4.0, 0.0, 24.0);
            p.chest = V3(3.0, 0.0, 47.0);
            p.head = V3(6.0, 0.0, 68.0);
            p.hipR = 17.0;
            p.chestR = 16.0;
            p.headPitch = 0.06;
        } else if self.birdIsOwl {
            p.hip = V3(-6.0, 0.0, 24.0);
            p.chest = V3(3.0, 0.0, 43.0);
            p.head = V3(5.0, 0.0, 61.0);
            p.hipR = 17.5;
            p.chestR = 17.5;
            p.headPitch = 0.04;
        } else {
            let goose = self.isGoose();
            p.hip = V3(-13.0, 0.0, 30.0);
            p.chest = V3(9.0, 0.0, if goose { 46.0 } else { 48.0 });
            p.hipR = 15.5;
            p.chestR = 16.5;
            p.head = V3(if goose { 18.0 } else { 20.0 }, 0.0, if goose { 96.0 } else { 70.0 });
            p.headPitch = if goose { 0.12 } else { 0.05 };
        }
        p.squash = 0.0;
        p.lift = 0.0;
        p.earBack = 0.0;
        p.headRoll = 0.0;
        p.headYaw = 0.0;

        // Legs: birds stand on two legs, so the front pair is dropped.
        p.fl = V3(6.0, 6.0, 4.0);
        p.fr = V3(6.0, -6.0, 4.0);
        let footX: f32 = if self.birdIsPenguin || self.birdIsOwl { -1.0 } else { -9.0 };
        p.hl = V3(footX, 7.0, 4.0);
        p.hr = V3(footX, -7.0, 4.0);

        // Tail feathers angle up behind the bird.
        p.tailBase = V3(-11.0, 0.0, 8.0);
        p.tailUp = if self.isGoose() { 0.35 } else { 0.95 };
        p.tailCurl = 0.08;
        p.tailSide = 0.0;
        p.tailSideCurl = 0.0;
        p.tailWave = 0.35;
        p.eyeOpen = 1.0;

        // A walking bird bobs its head and body with each step.
        let step: f32 = self.phase * 2.0 * std::f32::consts::PI;
        let mut bob: f32 = 0.0;
        let mut stride: f32 = 0.0;
        match self.act {
            Act::Walk | Act::Drag => {
                bob = sin(step * 2.0) * 2.2;
                stride = sin(step) * 7.0;
            }
            Act::Run => {
                bob = abs(sin(step)) * 3.4;
                stride = sin(step) * 10.0;
            }
            Act::Idle | Act::Sit | Act::Loading => {
                bob = sin(self.time * 2.2) * 0.9;
            }
            Act::Sleep => {
                bob = sin(self.time * 1.4) * 0.5;
            }
            _ => {
                bob = sin(self.time * 2.4) * 1.2;
            }
        }
        p.chest.z += bob;
        p.head.z += bob * 1.6;
        p.hip.z += bob * 0.3;
        // The head leads the stride slightly, which is how birds actually walk.
        p.head.x += stride * 0.35;
        p.chest.x += stride * 0.18;
        // Each leg is planted for half of the cycle, so the shared helper is
        // asked for a half-length stance by running the foot at twice the rate.
        let fl0 = self.foot_c(self.phase * 2.0, 0.0, 9.0, 2.0);
        let fr0 = self.foot_c(self.phase * 2.0 + 1.0, 0.0, 9.0, 2.0);
        let hl0 = self.foot_c(self.phase * 2.0 + 1.0, 0.0, 9.0, 2.0);
        let hr0 = self.foot_c(self.phase * 2.0, 0.0, 9.0, 2.0);
        p.fl.x += stride + fl0.x;
        p.fr.x -= stride - fr0.x;
        p.hl.x -= stride + hl0.x;
        p.hr.x += stride - hr0.x;
        p.fl.z = max(0.0, sin(step) * 5.0);
        p.fr.z = max(0.0, sin(step + std::f32::consts::PI) * 5.0);
        p.hl.z = max(0.0, sin(step + std::f32::consts::PI) * 5.0);
        p.hr.z = max(0.0, sin(step) * 5.0);
        if self.birdIsPenguin && (self.act == Act::Walk || self.act == Act::Run) {
            let wad = sin(step);
            p.headRoll = wad * 0.22;
            p.chest.y += wad * 2.5;
            p.head.y += wad * 4.0;
        }
        if self.birdIsOwl && self.act == Act::Idle {
            p.headRoll = sin(self.time * 1.4) * 0.14;
        }

        let goose = self.isGoose();
        match self.act {
            Act::Sit => {
                // A sitting bird folds its legs under its body.
                if self.birdIsPenguin {
                    p.hip = V3(-4.0, 0.0, 20.0);
                    p.chest = V3(3.0, 0.0, 42.0);
                    p.head = V3(6.0, 0.0, 62.0);
                } else if self.birdIsOwl {
                    p.hip = V3(-5.0, 0.0, 20.0);
                    p.chest = V3(3.0, 0.0, 39.0);
                    p.head = V3(5.0, 0.0, 56.0);
                } else {
                    p.hip = V3(-10.0, 0.0, 20.0);
                    p.chest = V3(8.0, 0.0, if goose { 40.0 } else { 38.0 });
                    p.head = V3(if goose { 14.0 } else { 16.0 }, 0.0, if goose { 76.0 } else { 56.0 });
                }
                p.fl = V3(12.0, 6.0, 4.0);
                p.fr = V3(12.0, -6.0, 4.0);
                p.hl = V3(2.0, 9.0, 4.0);
                p.hr = V3(2.0, -9.0, 4.0);
            }
            Act::LieDown => {
                // Resting on the ground: the neck folds down and the body settles.
                p.hip = V3(-14.0, 0.0, 14.0);
                p.chest = V3(8.0, 0.0, if goose { 22.0 } else { 20.0 });
                p.head = V3(if goose { 20.0 } else { 22.0 }, 0.0, if goose { 30.0 } else { 28.0 });
                p.headPitch = if goose { 0.35 } else { 0.2 };
                p.hipR = 14.5;
                p.chestR = 15.0;
            }
            Act::Sleep => {
                if self.t < 0.5 {
                    p.hip = V3(-10.0, 0.0, 20.0);
                    p.chest = V3(8.0, 0.0, if goose { 40.0 } else { 38.0 });
                    p.head = V3(if goose { 14.0 } else { 16.0 }, 0.0, if goose { 74.0 } else { 54.0 });
                    p.fl = V3(12.0, 6.0, 4.0);
                    p.fr = V3(12.0, -6.0, 4.0);
                    p.hl = V3(2.0, 9.0, 4.0);
                    p.hr = V3(2.0, -9.0, 4.0);
                } else {
                    p.hip = V3(-14.0, 0.0, 13.0);
                    p.chest = V3(8.0, 0.0, if goose { 21.0 } else { 19.0 });
                    p.head = V3(if goose { 20.0 } else { 22.0 }, 0.0, if goose { 28.0 } else { 26.0 });
                    p.headPitch = if goose { 0.4 } else { 0.24 };
                    p.hipR = 14.0;
                    p.chestR = 14.5;
                }
            }
            Act::Wake => {
                let k = smooth(self.t / 0.6);
                p.head.z += 10.0 * k;
                p.headPitch = 0.2 - 0.14 * k;
            }
            Act::Stretch => {
                // A bird stretches by standing tall and shaking out its wings.
                let k = sin(min(1.0, self.t) * std::f32::consts::PI);
                p.chest.z += 5.0 * k;
                p.head.z += 9.0 * k;
                p.head.x += 3.0 * k;
                p.tailUp += 0.25 * k;
            }
            Act::Meow => {
                // A bird's call: the head thrusts forward and the beak opens.
                let k = smooth(self.t / 0.12) * (1.0 - smooth((self.t - 0.85) / 0.25));
                p.mouth = k;
                p.head.x += 5.0 * k;
                p.head.z += 4.0 * k;
                p.headPitch = 0.05 - 0.2 * k;
            }
            Act::Purr => {
                let k = smooth(self.t / 0.15) * (1.0 - smooth((self.t - 1.6) / 0.35));
                p.head.x += 4.0 * k;
                p.head.z += 6.0 * k;
                p.headPitch = 0.05 - 0.28 * k;
            }
            Act::Roll => {
                p.rollY = self.rollAngle;
                p.hip = V3(-8.0, 0.0, 22.0);
                p.chest = V3(8.0, 0.0, if goose { 28.0 } else { 26.0 });
                p.head = V3(12.0, 0.0, if goose { 44.0 } else { 36.0 });
                p.hipR = 15.0;
                p.chestR = 15.0;
            }
            Act::Loading => {
                p.headRoll = sin(self.time * 2.6) * 0.16;
                p.head.x += 3.0;
            }
            _ => {}
        }

        // Look toward the pointer, like the other animals do.
        let look = wrapAngle(-std::f32::consts::PI / 2.0 - self.heading);
        if self.act == Act::Idle || self.act == Act::Walk || self.act == Act::Run {
            p.headYaw = max(-0.3, min(0.3, look));
        }
        p
    }

    /// A goose is the long-necked one; a rooster is the compact one.
    fn isGoose(&self) -> bool {
        self.birdIsGoose
    }

}
