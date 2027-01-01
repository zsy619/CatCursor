//! Small vector and scalar helpers shared by the whole crate.
//!
//! Swift used `simd`'s SIMD2<Float>/SIMD3<Float> with `.x/.y/.z` and operators.
//! The same shape is provided here so the geometry code reads the same way.

use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

#[allow(non_snake_case)]
pub fn V2(x: f32, y: f32) -> V2 {
    V2 { x, y }
}

impl V2 {
    pub const ZERO: V2 = V2 { x: 0.0, y: 0.0 };
    pub fn splat(v: f32) -> V2 {
        V2 { x: v, y: v }
    }
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 { V2(self.x + o.x, self.y + o.y) }
}
impl Sub for V2 {
    type Output = V2;
    fn sub(self, o: V2) -> V2 { V2(self.x - o.x, self.y - o.y) }
}
impl Mul<f32> for V2 {
    type Output = V2;
    fn mul(self, s: f32) -> V2 { V2(self.x * s, self.y * s) }
}
impl Mul<V2> for f32 {
    type Output = V2;
    fn mul(self, v: V2) -> V2 { V2(self * v.x, self * v.y) }
}
impl Mul<V2> for V2 {
    type Output = V2;
    fn mul(self, o: V2) -> V2 { V2(self.x * o.x, self.y * o.y) }
}
impl Div<f32> for V2 {
    type Output = V2;
    fn div(self, s: f32) -> V2 { V2(self.x / s, self.y / s) }
}
impl Neg for V2 {
    type Output = V2;
    fn neg(self) -> V2 { V2(-self.x, -self.y) }
}
impl AddAssign for V2 {
    fn add_assign(&mut self, o: V2) { self.x += o.x; self.y += o.y; }
}
impl SubAssign for V2 {
    fn sub_assign(&mut self, o: V2) { self.x -= o.x; self.y -= o.y; }
}
impl MulAssign<f32> for V2 {
    fn mul_assign(&mut self, s: f32) { self.x *= s; self.y *= s; }
}
impl DivAssign<f32> for V2 {
    fn div_assign(&mut self, s: f32) { self.x /= s; self.y /= s; }
}

#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[allow(non_snake_case)]
pub fn V3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub const ZERO: V3 = V3 { x: 0.0, y: 0.0, z: 0.0 };
    pub fn splat(v: f32) -> V3 {
        V3 { x: v, y: v, z: v }
    }
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    pub fn length_squared(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 { V3(self.x + o.x, self.y + o.y, self.z + o.z) }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 { V3(self.x - o.x, self.y - o.y, self.z - o.z) }
}
impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, s: f32) -> V3 { V3(self.x * s, self.y * s, self.z * s) }
}
impl Mul<V3> for f32 {
    type Output = V3;
    fn mul(self, v: V3) -> V3 { V3(self * v.x, self * v.y, self * v.z) }
}
impl Mul<V3> for V3 {
    type Output = V3;
    fn mul(self, o: V3) -> V3 { V3(self.x * o.x, self.y * o.y, self.z * o.z) }
}
impl Div<f32> for V3 {
    type Output = V3;
    fn div(self, s: f32) -> V3 { V3(self.x / s, self.y / s, self.z / s) }
}
impl Div<V3> for V3 {
    type Output = V3;
    fn div(self, o: V3) -> V3 { V3(self.x / o.x, self.y / o.y, self.z / o.z) }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 { V3(-self.x, -self.y, -self.z) }
}
impl AddAssign for V3 {
    fn add_assign(&mut self, o: V3) { self.x += o.x; self.y += o.y; self.z += o.z; }
}
impl SubAssign for V3 {
    fn sub_assign(&mut self, o: V3) { self.x -= o.x; self.y -= o.y; self.z -= o.z; }
}
impl MulAssign<f32> for V3 {
    fn mul_assign(&mut self, s: f32) { self.x *= s; self.y *= s; self.z *= s; }
}
impl DivAssign<f32> for V3 {
    fn div_assign(&mut self, s: f32) { self.x /= s; self.y /= s; self.z /= s; }
}

#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct V4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

#[allow(non_snake_case)]
pub fn V4(x: f32, y: f32, z: f32, w: f32) -> V4 {
    V4 { x, y, z, w }
}
#[allow(non_snake_case)]
pub fn V4_v3(v: V3, w: f32) -> V4 {
    V4 { x: v.x, y: v.y, z: v.z, w }
}

impl V4 {
    pub fn splat(v: f32) -> V4 { V4(v, v, v, v) }
}
impl Add for V4 {
    type Output = V4;
    fn add(self, o: V4) -> V4 { V4(self.x + o.x, self.y + o.y, self.z + o.z, self.w + o.w) }
}
impl Sub for V4 {
    type Output = V4;
    fn sub(self, o: V4) -> V4 { V4(self.x - o.x, self.y - o.y, self.z - o.z, self.w - o.w) }
}
impl Mul<f32> for V4 {
    type Output = V4;
    fn mul(self, s: f32) -> V4 { V4(self.x * s, self.y * s, self.z * s, self.w * s) }
}
impl Mul<V4> for V4 {
    type Output = V4;
    fn mul(self, o: V4) -> V4 { V4(self.x * o.x, self.y * o.y, self.z * o.z, self.w * o.w) }
}
impl Div<f32> for V4 {
    type Output = V4;
    fn div(self, s: f32) -> V4 { V4(self.x / s, self.y / s, self.z / s, self.w / s) }
}
impl AddAssign for V4 {
    fn add_assign(&mut self, o: V4) { self.x += o.x; self.y += o.y; self.z += o.z; self.w += o.w; }
}
impl SubAssign for V4 {
    fn sub_assign(&mut self, o: V4) { self.x -= o.x; self.y -= o.y; self.z -= o.z; self.w -= o.w; }
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn clamp01(x: f32) -> f32 { x.clamp(0.0, 1.0) }
pub fn smooth(x: f32) -> f32 { let t = clamp01(x); t * t * (3.0 - 2.0 * t) }
pub fn frac(x: f32) -> f32 { x - x.floor() }

pub fn wrap_angle(a: f32) -> f32 {
    let two_pi = 2.0 * std::f32::consts::PI;
    let mut x = a % two_pi;
    if x > std::f32::consts::PI { x -= two_pi; }
    if x < -std::f32::consts::PI { x += two_pi; }
    x
}

pub trait MixT {
    fn to_v3(self) -> V3;
}
impl MixT for V3 {
    fn to_v3(self) -> V3 { self }
}
impl MixT for f32 {
    fn to_v3(self) -> V3 { V3::splat(self) }
}

pub fn simd_mix<T: MixT>(a: V3, b: V3, t: T) -> V3 {
    let t = t.to_v3();
    V3(a.x + (b.x - a.x) * t.x, a.y + (b.y - a.y) * t.y, a.z + (b.z - a.z) * t.z)
}
pub fn simd_mix2<T: MixT>(a: V2, b: V2, t: T) -> V2 {
    let t = t.to_v3();
    V2(a.x + (b.x - a.x) * t.x, a.y + (b.y - a.y) * t.y)
}
pub fn simd_dot(a: V3, b: V3) -> f32 { a.x * b.x + a.y * b.y + a.z * b.z }
pub fn simd_cross(a: V3, b: V3) -> V3 {
    V3(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}
pub fn simd_length(v: V3) -> f32 { v.length() }
pub fn simd_normalize(v: V3) -> V3 {
    let l = v.length();
    if l > 1e-8 { v / l } else { V3(0.0, 0.0, 0.0) }
}

pub fn sin(x: f32) -> f32 { x.sin() }
pub fn cos(x: f32) -> f32 { x.cos() }
pub fn tan(x: f32) -> f32 { x.tan() }
pub fn abs(x: f32) -> f32 { x.abs() }
pub fn sqrt(x: f32) -> f32 { x.sqrt() }
pub fn floor(x: f32) -> f32 { x.floor() }
pub fn round(x: f32) -> f32 { x.round() }
pub fn hypot(a: f32, b: f32) -> f32 { a.hypot(b) }
pub fn atan2(y: f32, x: f32) -> f32 { y.atan2(x) }
pub fn powf(x: f32, y: f32) -> f32 { x.powf(y) }
pub fn min(a: f32, b: f32) -> f32 { a.min(b) }
pub fn max(a: f32, b: f32) -> f32 { a.max(b) }
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.clamp(lo, hi) }
