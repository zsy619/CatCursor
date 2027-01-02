//! The Metal renderer: the shader that draws the character, and the pipeline that runs it.
//!
//! Ported from `Sources/Renderer.swift`. The shader is the same source the Swift
//! application compiled, so the two draw the same picture.

use std::ptr::NonNull;
use std::sync::{Mutex, OnceLock};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_core_foundation::{CFData, CFRetained};
use objc2_core_graphics::kCGColorSpaceSRGB;
use objc2_core_graphics::{
    CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo,
    CGImageByteOrderInfo,
};
use objc2_foundation::NSString;
use objc2_metal::{
    MTLBlitCommandEncoder, MTLBuffer, MTLCommandBuffer, MTLCommandEncoder, MTLCommandQueue,
    MTLCreateSystemDefaultDevice, MTLDevice, MTLLibrary, MTLLoadAction, MTLOrigin, MTLPixelFormat,
    MTLPrimitiveType, MTLRegion, MTLRenderCommandEncoder, MTLRenderPipelineDescriptor,
    MTLRenderPipelineState, MTLResourceOptions, MTLSize, MTLStorageMode, MTLStoreAction,
    MTLTexture, MTLTextureDescriptor, MTLTextureUsage,
};
use objc2_quartz_core::{CAMetalDrawable, CAMetalLayer};

use crate::math::V2;
use crate::rig::{canvasH, canvasW, Prim, RigFrame, Uniforms};

/// The shader the character is drawn with. The layout check reads the two
/// structure declarations out of this string, so they have to stay on one
/// line each, exactly as the Swift source wrote them.
pub const SHADER_SOURCE: &str = r##"
#include <metal_stdlib>
using namespace metal;
struct Prim { float4 a, b, sh, up, info, bb, kind; };
struct U { float4 view, headC, headF, headL, headU, fur, fur2, eye, pupil, outline, line, inner, acc, p1, p2, p3, p4; float4 bbox, viewport; };
struct V { float4 pos [[position]]; };
struct Tile { uint start, count; };
// The triangle only covers the character's screen bounds, so the fragment shader never
// runs on the empty parts of the canvas. `viewport` is the visible size in canvas units.
vertex V vs(uint i [[vertex_id]], constant U &u [[buffer(0)]]) {
    // Metal's switch falls through like C, so every case needs an explicit break.
    float2 q;
    switch (i) {
        case 0: q = float2(0, 0); break;
        case 1: q = float2(1, 0); break;
        case 2: q = float2(0, 1); break;
        case 3: q = float2(0, 1); break;
        case 4: q = float2(1, 0); break;
        default: q = float2(1, 1); break;
    }
    // The crop offset lives in `viewport.zw` so the fragment stage can add it
    // to the sample point without the primitive list being copied. The
    // bounding box, which places this triangle, is shifted by the same amount
    // here instead.
    float4 b = u.bbox - float4(u.viewport.zw, u.viewport.zw);
    float2 c = mix(b.xy, b.zw, q);
    V o; o.pos = float4(2.0 * c.x / u.viewport.x - 1.0, 2.0 * c.y / u.viewport.y - 1.0, 0, 1); return o;
}

static float cross2(float2 a, float2 b) { return a.x * b.y - a.y * b.x; }
// Exact distance to a capsule whose ends have different radii.
static float cone(float2 p, float2 a, float2 b, float ra, float rb) {
    float2 ba = b - a; float l2 = dot(ba, ba), dr = ra - rb;
    if (l2 <= dr * dr + 1e-4) return min(length(p - a) - ra, length(p - b) - rb);
    float l = sqrt(l2); float2 d = ba / l, q = p - a; float2 w = float2(abs(cross2(d, q)), dot(d, q));
    float s = dr / l, c = sqrt(1 - s * s), k = dot(w, float2(-s, c));
    if (k < 0) return length(w) - ra;
    if (k > c * l) return length(w - float2(0, l)) - rb;
    return dot(w, float2(c, s)) - ra;
}
static float smin(float a, float b, float k) { if (k < .01) return min(a, b); float h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * .25; }
static float cover(float d, float aa) { return clamp(.5 - d / aa, 0.0, 1.0); }
static float hash(float2 p) { return fract(sin(dot(p, float2(41.3, 289.1))) * 43758.5); }

// ---- Kernel primitive / material / layer library (M4) ----------------------
// Kernel primitives are marked by info.x >= 100. kind = (primitive, material,
// pattern, layerMask); info = (100, detailLevel, param1, param2). Legacy rig
// primitives have kind.x == 0 and take the exact original cone path.
static float sd_triangle(float2 p, float2 a, float2 b, float2 c) {
    float2 e0 = b - a, e1 = c - b, e2 = a - c;
    float2 v0 = p - a, v1 = p - b, v2 = p - c;
    float2 q0 = v0 - e0 * clamp(dot(v0, e0) / max(dot(e0, e0), 1e-5), 0.0, 1.0);
    float2 q1 = v1 - e1 * clamp(dot(v1, e1) / max(dot(e1, e1), 1e-5), 0.0, 1.0);
    float2 q2 = v2 - e2 * clamp(dot(v2, e2) / max(dot(e2, e2), 1e-5), 0.0, 1.0);
    float s = sign(e0.x * e2.y - e0.y * e2.x);
    float2 d = min(min(float2(dot(q0, q0), s * (v0.x * e0.y - v0.y * e0.x)),
                       float2(dot(q1, q1), s * (v1.x * e1.y - v1.y * e1.x))),
                       float2(dot(q2, q2), s * (v2.x * e2.y - v2.y * e2.x)));
    return -sqrt(d.x) * sign(d.y);
}

static float kernel_sdf(int kind, float2 p, constant Prim &q, float2 a, float2 b, float ra, float rb) {
    float2 dir = normalize(b - a + float2(1e-4, 0.0));
    float2 nrm = float2(-dir.y, dir.x);
    if (kind == 1) return cone(p, a, b, ra, rb);
    if (kind == 2) return cone(p, a, b, ra * 1.15, rb * 0.35);
    if (kind == 3) {
        float2 c = (a + b) * 0.5;
        float2 r = float2(max(length(b - a) * 0.45, ra), max(ra * 0.55, rb));
        return (length((p - c) / max(r, float2(0.5, 0.5))) - 1.0) * min(r.x, r.y);
    }
    if (kind == 4) {
        float amp = max(2.0, q.info.w);
        float2 m1 = (a + b) * 0.5 + nrm * amp;
        float2 m2 = a + (b - a) * 0.25 - nrm * amp * 0.6;
        float d = min(cone(p, a, m2, ra, ra), cone(p, m2, m1, ra, ra));
        return min(d, cone(p, m1, b, ra, rb));
    }
    if (kind == 5) {
        float hw = max(ra * 0.9, 2.0);
        return sd_triangle(p, a + nrm * hw, a - nrm * hw, b);
    }
    if (kind == 6) {
        float2 d = p - a;
        float rad = length(d);
        float R = max(rb, ra * 1.4);
        float band = abs(rad - (ra + R) * 0.5) - (R - ra) * 0.5;
        float hlf = max(0.4, q.info.w);
        float arc = max(abs(atan2(d.y, d.x)) - hlf, 0.0) * rad;
        return max(band, arc);
    }
    if (kind == 7) {
        float2 local = float2(dot(p - a, dir), dot(p - a, nrm));
        float2 hlf = float2(max(length(b - a) * 0.5, 1.0), max(ra, 1.0));
        float2 qd = abs(local) - hlf;
        return length(max(qd, 0.0)) + min(max(qd.x, qd.y), 0.0) - 1.5;
    }
    if (kind == 8) {
        float sp = max(ra * 0.4, 1.0);
        float d = min(cone(p, a, b, ra * 0.5, rb * 0.4), cone(p, a + nrm * sp * 0.4, b + nrm * sp, ra * 0.4, rb * 0.3));
        return min(d, cone(p, a - nrm * sp * 0.4, b - nrm * sp, ra * 0.4, rb * 0.3));
    }
    if (kind == 9) {
        float2 c = (a + b) * 0.5;
        float2 local = float2(dot(p - c, dir), dot(p - c, nrm));
        float len = max(length(b - a) * 0.5, 2.0);
        float w = max(ra, 1.0);
        return (length(local / float2(len, w)) - 1.0) * min(len, w);
    }
    if (kind == 10) {
        float s = max(ra, 2.0);
        float sp = max(rb, 0.6);
        float d1 = min(cone(p, a - float2(s, 0), a + float2(s, 0), sp, sp), cone(p, a - float2(0, s), a + float2(0, s), sp, sp));
        float d2 = min(cone(p, a - float2(s * 0.6, s * 0.6), a + float2(s * 0.6, s * 0.6), sp * 0.7, sp * 0.7),
                       cone(p, a - float2(s * 0.6, -s * 0.6), a + float2(s * 0.6, -s * 0.6), sp * 0.7, sp * 0.7));
        return min(d1, d2);
    }
    if (kind == 11) {
        float2 c = (a + b) * 0.5;
        float r = max(ra, 1.0);
        float d = length(p - a) - r;
        d = min(d, length(p - b) - max(rb, 1.0));
        return min(d, length(p - c) - r * 0.8);
    }
    if (kind == 12) {
        float2 c = (a + b) * 0.5;
        float rx = max(length(b - a) * 0.5, 1.0);
        float ry = max(ra, 1.0);
        return (length((p - c) / float2(rx, ry)) - 1.0) * min(rx, ry);
    }
    return cone(p, a, b, ra, rb);
}

static float3 kernel_base(int mat, constant U &u) {
    if (mat == 0) return u.fur.rgb;                                         // fur
    if (mat == 1) return mix(u.fur.rgb, u.inner.rgb, 0.55);                 // white
    if (mat == 2) return mix(u.fur.rgb, u.acc.rgb, 0.35) * 0.9;             // mantle
    if (mat == 3) return u.acc.rgb * 0.75;                                  // chitin
    if (mat == 4) return mix(u.fur.rgb, u.inner.rgb, 0.5);                  // feather
    if (mat == 5) return mix(u.fur2.rgb, u.inner.rgb, 0.35);                // scale
    if (mat == 6) return u.pupil.rgb;                                       // eye
    if (mat == 7) return mix(u.inner.rgb, float3(1.0, 0.95, 0.7), 0.4);     // beak
    if (mat == 8) return mix(u.fur.rgb, float3(1.0), 0.35);                 // whisker
    if (mat == 9) return mix(u.acc.rgb, u.inner.rgb, 0.5);                  // sucker
    return u.line.rgb * 0.7;
}

static float kernel_pattern(int pat, float T, float D, float2 p) {
    if (pat == 0) return 0.0;
    if (pat == 1) { float b = abs(fract(T * 5.0) - 0.5) * 2.0; return smoothstep(0.2, 0.45, b) * (0.4 + 0.6 * D); }
    if (pat == 2) return smoothstep(0.35, 0.7, D);
    if (pat == 3) { float2 c = floor(float2(T * 4.0, D * 4.0)); return hash(c) > 0.5 ? 0.85 : 0.0; }
    if (pat == 4) return smoothstep(0.65, 0.9, T) * (0.5 + 0.5 * D);
    if (pat == 5) { float2 g = float2(T * 5.0, D * 5.0); float2 c = floor(g); float r = hash(c); return length(fract(g) - 0.5) < (0.18 + 0.2 * r) ? 0.9 : 0.0; }
    if (pat == 6) return D < 0.32 ? 0.9 : (abs(fract(T * 3.0) - 0.5) > 0.35 ? 0.5 : 0.0);
    if (pat == 7) return smoothstep(0.4, 0.6, 0.5 + 0.5 * sin(T * 9.0)) * 0.7;
    if (pat == 8) return smoothstep(0.15, 0.85, 1.0 - D) * 0.75;
    if (pat == 9) { float row = floor(D * 5.0); float u = fract(T * 6.0 + fmod(row, 2.0) * 0.5); return smoothstep(0.48, 0.22, length(float2(u - 0.5, fract(D * 5.0) - 0.5) * float2(1.0, 1.4))) * 0.8; }
    if (pat == 10) { float b = abs(fract(T * 8.0) - 0.5) * 2.0; return smoothstep(0.55, 0.2, b) * 0.7; }
    if (pat == 11) { float2 g = float2(T * 3.2, D * 3.2); float2 o = fract(g) - 0.5; return length(o) < 0.32 + 0.1 * hash(floor(g)) ? 0.8 : 0.0; }
    if (pat == 12) return smoothstep(0.02, 0.12, abs(T - D)) * 0.7;
    if (pat == 13) return smoothstep(0.62, 0.74, D);
    if (pat == 14) { float w = sin(T * 8.0 + D * 5.0 + sin(p.x * 0.3) * 0.7); return smoothstep(0.15, 0.55, w) * 0.75; }
    return 0.0;
}

static float4 kernel_shade(float2 p, float T, float D, constant U &u, constant Prim &w, float Dd, float aa) {
    int mat = int(w.kind.y), pat = int(w.kind.z), mask = int(w.kind.w) & 0xFFFF;
    int detail = (int(w.kind.w) >> 16) & 0xFF;
    float ow = u.p1.y;
    float inside = cover(Dd, aa);
    float rim = cover(Dd - ow, aa);
    float3 col = kernel_base(mat, u);
    if ((mask & 2) != 0) col *= mix(0.62, 1.0, clamp(D * 0.8 + 0.2, 0.0, 1.0));
    if ((mask & 4) != 0) {
        float m = kernel_pattern(pat, T, D, p);
        float3 pc = mat == 0 ? u.fur2.rgb : (mat == 3 ? u.fur.rgb : u.acc.rgb);
        col = mix(col, pc, m * 0.75);
    }
    if ((mask & 8) != 0) {
        col *= 0.92 + 0.08 * sin(T * 53.0 + D * 31.0);
        if (detail >= 1) col *= 0.96 + 0.04 * sin(T * 97.0);
        if (detail >= 2) col += (hash(floor(p * 1.7)) - 0.5) * 0.10;
    }
    if ((mask & 16) != 0) {
        float edge = smoothstep(ow + 4.0, ow, Dd);
        col += edge * float3(0.20, 0.18, 0.14);
    }
    if ((mask & 32) != 0) {
        float spec = pow(max(0.0, 1.0 - length(float2((T - 0.35) * 1.6, D - 0.62)) * 1.9), 6.0);
        col += spec * float3(0.40, 0.38, 0.34);
    }
    if ((mask & 64) != 0) col *= 0.78 + 0.22 * clamp(T * 0.6 + D * 0.6, 0.0, 1.0);
    if ((mask & 256) != 0) {
        float2 fe = float2(abs(T - 0.36) - 0.16, D - 0.42);
        float eye = 1.0 - smoothstep(0.07, 0.13, length(fe * float2(1.1, 1.7)));
        col = mix(col, u.pupil.rgb, eye * 0.95);
    }
    if ((mask & 512) != 0) {
        float band = smoothstep(0.62, 0.78, D);
        float dots = step(0.82, fract(T * 6.0));
        col = mix(col, u.acc.rgb, (band * 0.55 + dots * 0.35) * 0.8);
    }
    float alpha = (mask & 1) != 0 ? inside : 0.0;
    if ((mask & 128) != 0) {
        alpha = max(alpha, rim);
        col = mix(u.outline.rgb, col, inside);
    }
    return float4(col, alpha);
}
static float4 shade(float2 at, constant U &u, constant Prim *pr, constant Tile *tiles, constant uint *idx) {
    float s = u.view.x, aa = 1.3 / s;
    // `viewport.zw` carries the crop offset for offscreen stills. Adding it
    // here is the same as shifting every primitive by minus the offset, which
    // is what the CPU used to do, but without copying the primitive list.
    float2 p = float2(at.x, u.view.y - at.y) / s + u.viewport.zw;
    // Everything outside the character's screen bounds is empty. Rejecting it here skips
    // the whole primitive loop for the mostly-empty corners of the canvas.
    if (p.x < u.bbox.x || p.x > u.bbox.z || p.y < u.bbox.y || p.y > u.bbox.w) return float4(0, 0, 0, 0);
    int n = int(u.view.z);
    float D = 1e3, best = -1e4, nearest = 1e3, S = 1e3, dh = 1e3, headZ = -1e4, dl = 1e3, legZ = -1e4;
    float dEar = 1e3, dEar2 = 1e3, contact = 1e3; int win = 0, near = 0; float wt = 0, nt = 0; float3 nrm = float3(0, 0, 1);
    float2 gy = float2(1, 2.1);
    // Per-tile primitive index: only the primitives whose body or shadow
    // bounds touch this 16-unit tile are visited. The CPU builds the list
    // from the same bounds tests the loop used to run for every primitive.
    uint tx = min(uint(max(p.x, 0.0) / 16.0), 14u);
    uint ty = min(uint(max(p.y, 0.0) / 16.0), 13u);
    Tile tile = tiles[ty * 15u + tx];
    for (uint k = 0; k < tile.count; k++) {
        int i = int(idx[tile.start + k]);
        constant Prim &q = pr[i];
        int part = int(q.info.x);

        // The shadow lies on the ground, so it is as squashed as the ground is.
        // Its footprint is tiny next to the body, so a screen-space box test rejects
        // most pixels before the second (and more expensive) cone() call.
        float2 ps = p * gy;
        float2 s0 = float2(min(q.sh.x, q.sh.z), min(q.sh.y, q.sh.w)) * gy;
        float2 s1 = float2(max(q.sh.x, q.sh.z), max(q.sh.y, q.sh.w)) * gy;
        float sr = max(q.a.w, q.b.w) * .85;
        if (ps.x >= s0.x - sr - 22 && ps.x <= s1.x + sr + 22 && ps.y >= s0.y - sr - 22 && ps.y <= s1.y + sr + 22) {
            float ds = cone(ps, q.sh.xy * gy, q.sh.zw * gy, q.a.w * .85, q.b.w * .85);
            S = smin(S, ds, 6); if (part == 7) contact = min(contact, ds);
        }

        // Screen-space bounds test. A pixel far outside a bone cannot change the silhouette
        // (the smooth-min blend reaches at most k units and the outline at most ~10),
        // so the whole primitive is skipped instead of running cone() on it.
        //
        // The test is done without the square root: the distance only has to
        // be compared with a limit, so the squares are compared instead.
        // That saves a square root for every primitive of every pixel, which
        // is most of the work in the loop.
        float2 dd = max(q.bb.xy - p, p - q.bb.zw);
        float boxDist2 = dot(max(dd, 0.0), max(dd, 0.0));
        float lim = 14.0 + q.up.w;
        if (boxDist2 > lim * lim) continue;

        float d;
        if (q.kind.x < 0.5) {
            d = cone(p, q.a.xy, q.b.xy, q.a.w, q.b.w);
        } else {
            d = kernel_sdf(int(q.kind.x), p, q, q.a.xy, q.b.xy, q.a.w, q.b.w);
        }
        D = smin(D, d, q.up.w);
        float2 ba = q.b.xy - q.a.xy; float t = clamp(dot(p - q.a.xy, ba) / max(dot(ba, ba), 1e-3), 0.0, 1.0);
        float r = mix(q.a.w, q.b.w, t), z = mix(q.a.z, q.b.z, t);
        if (d < nearest) { nearest = d; near = i; nt = t; }
        if (d < 0) {
            float2 off = p - mix(q.a.xy, q.b.xy, t); float h = sqrt(max(r * r - dot(off, off), 0.0));
            float zz = z + h;
            if (zz > best) { best = zz; win = i; wt = t; nrm = float3(off, h) / r; }
        }
        if (part == 2) { if (d < dh) { dh = d; headZ = z; } }
        if ((part == 4 || part == 6) && d > 0 && d < dl) { dl = d; legZ = z; }
        if (part == 8) { if (q.info.w > 0) dEar = min(dEar, d); else dEar2 = min(dEar2, d); }
    }
    if (best < -9e3) { win = near; wt = nt; }
    constant Prim &w = pr[win];
    int part = int(w.info.x), pat = int(u.p1.x);
    float T = mix(w.info.y, w.info.z, wt), dorsal = dot(nrm, w.up.xyz);
    float3 vF = u.headF.xyz, vL = u.headL.xyz, vU = u.headU.xyz;
    float2 hq = (p - u.headC.xy) / u.headC.w; float hh = 1 - dot(hq, hq);
    float3 hv = float3(hq, sqrt(max(hh, 0.0)));
    float f = dot(hv, vF), l = dot(hv, vL), uu = dot(hv, vU);
    bool isHead = part == 2 || part == 12;

    if (part >= 100) {
        return kernel_shade(p, wt, clamp(nrm.z, 0.0, 1.0), u, w, D, aa);
    }

    float3 col = u.fur.rgb; float m = 0;
    if (part <= 9 || part == 12 || part == 17) {
        if (pat == 1) {
            float wv = .04 * sin(dorsal * 5);
            if (part == 0 || part == 1) { float b = abs(fract((T + (part == 1 ? .1 : 0.0) + wv) * 3.4) - .5) * 2; m = smoothstep(0.0, .12, b - mix(1.02, .60, clamp(dorsal * .75 + .55, 0.0, 1.0))); }
            else if (part == 9) { float b = abs(fract(T * 5.5) - .5) * 2; m = smoothstep(.0, .15, b - .5); }
            else if (part >= 3 && part <= 6) { float b = abs(fract(T * 4 + .2) - .5) * 2; m = smoothstep(.0, .15, b - .72) * step(.2, T); }
            else if (part == 2 && hh > 0) {
                float a = max(0.0, 1 - smoothstep(.35, .95, uu));
                for (int k = -1; k <= 1; k++) { float len = k == 0 ? .30 : .42; m = max(m, (1 - smoothstep(.03, .065, abs(l - k * .2))) * smoothstep(len, len + .08, uu)); }
                if (abs(l) > .72) m = max(m, 1 - smoothstep(.03, .06, min(abs(uu - .02), abs(uu + .24))));
                (void)a;
            }
        } else if (pat == 2) {
            if (part == 0) m = smoothstep(.12, .2, -dorsal - .1);
            if (part == 1) m = smoothstep(.0, .1, -dorsal - .15);
            if (part == 7) m = 1;
            if (part == 4 || part == 6) m = smoothstep(.72, .76, T);
            if (part == 9) m = smoothstep(.74, .76, T);
            if (part == 2 && hh > 0 && f > 0) m = max(smoothstep(.0, .06, .50 - length(float2(l * .95, uu + .52))), smoothstep(0.0, .03, .10 - abs(l) - max(0.0, uu) * .12) * step(uu, .7) * step(-.5, uu) * (u.p3.z == 1 ? 0.0 : 1.0));
            if (part == 12) m = step(dorsal, .25);
        } else if (pat == 3) {
            if (part == 0) m = step(.42, sin(T * 6.5 + 1.2) * .7 + dorsal * .75);
            if (part == 2 && hh > 0) m = step(.0, l * 1.1 + uu * .55 - .28 + .06 * sin(uu * 9));
            if (part == 8) m = w.info.w > 0 ? 1 : 0;
            if (part == 9) m = step(.35, T);
            if (part == 5) m = step(T, .3);
            if (u.p3.z == 4 && part == 8) m = 1;
        } else if (pat == 4) {
            if (part >= 7 && part <= 9) m = 1;
            if (part == 4 || part == 6) m = smoothstep(.45, 1.0, T);
            if (part == 2 && hh > 0) m = 1 - smoothstep(.45, .95, length(float2(l, uu + .22)) + (f < 0 ? 1.0 : 0.0));
            if (part == 12) m = 1;
        } else if (pat == 5) {
            float2 g = part == 2 ? float2(l, uu) * 2.6 + 7 : float2(T * 4 + part * 3.1, dorsal * 2.1 + 9);
            float2 c = floor(g), o = fract(g) - .5; float r = hash(c);
            m = r > .3 ? 1 - smoothstep(.2, .28, length(o - (r - .5) * .3)) : 0;
            if (part == 2 && f > .3 && uu < .25) m = 0;
            if (part == 7) m = 0;
        }
        if (pat == 6) {                                                        // giant panda: black ears, eye patches, shoulder band, limbs
            float3 blk = u.fur2.rgb;
            if (part == 8) col = blk;
            if (part >= 3 && part <= 7) col = blk;
            if (part == 1) col = mix(col, blk, smoothstep(.05, .35, T) * (1 - smoothstep(.85, 1.0, T) * .0));
            if (part == 0) col = mix(col, blk, smoothstep(.62, .74, T) * smoothstep(-.75, -.35, dorsal));
            if (part == 9) col = mix(col, blk, .0);
            if (isHead && hh > 0) {
                float2 q = float2((abs(l) - .40) * .92, (uu - .05) * 1.25);
                float ang = .55; float2 qr = float2(q.x * cos(ang) - q.y * sin(ang), q.x * sin(ang) + q.y * cos(ang));
                float patch = length(qr / float2(.30, .40));
                col = mix(col, blk, 1 - smoothstep(.86, 1.0, patch));
            }
            if (part == 12) col = mix(u.fur.rgb, blk, .0);
        } else if (pat == 7) {                                                 // red panda: dark legs, cream cheeks and brow spots, pale muzzle
            float3 cream = u.inner.rgb, dark = u.fur2.rgb;
            if (part >= 3 && part <= 7) col = dark;
            if (part == 8) col = mix(dark, cream, smoothstep(.55, .8, T) * .35);
            if (isHead && hh > 0) {
                float cheek = length(float2((abs(l) - .62) / .40, (uu + .34) / .30));
                col = mix(col, cream, 1 - smoothstep(.82, 1.0, cheek));
                float brow = length(float2((abs(l) - .40) / .17, (uu - .40) / .13));
                col = mix(col, cream, (1 - smoothstep(.8, 1.0, brow)) * .95);
                float muz = length(float2(l / .34, (uu + .50) / .24));
                col = mix(col, cream, (1 - smoothstep(.82, 1.0, muz)) * step(.2, f));
                float tear = length(float2((abs(l) - .50) / .07, (uu + .12) / .26));
                col = mix(col, dark, (1 - smoothstep(.8, 1.0, tear)) * .8);
            }
            if (part == 12) col = cream;
        } else if (pat == 8) {                                                 // dinosaur belly
            if (part == 0 || part == 1) m = smoothstep(-.05, -.45, dorsal);
            if (part == 12) m = smoothstep(-.1, -.5, dorsal) ;
            if (isHead && hh > 0) m = smoothstep(-.25, -.6, uu) * .9;
            if (part == 9) m = smoothstep(-.1, -.6, dorsal) * (1 - smoothstep(.7, 1.0, T));
        } else if (pat == 9) {                                                 // fish scales
            // Overlapping arcs follow the body's long axis, so they read as scales
            // rather than a flat checkerboard.
            float2 g = part == 2 ? float2(l, uu) * 3.4 + 7 : float2(T * 5.2 + part * 3.1, dorsal * 2.6 + 9);
            float2 c = floor(g), o = fract(g) - .5;
            float row = floor(g.y);
            o.x += (fmod(row, 2.0) - 0.5) * 0.34;                  // brick offset
            float r = length(o * float2(1.0, 1.35));
            float arc = smoothstep(.46, .30, r) * step(0.12, fract(g.y * 1.0 + .5));
            m = arc * 0.55;
            if (part == 7) m = 0;                                  // no scales on the shadow
            if (part == 2 && hh > 0 && f > .3 && uu < .3) m = 0;   // keep the face clean
        } else if (pat == 10) {                                                // bird feathers
            // Long soft barbs running along the body, plus a darker neck ring.
            float2 g = part == 2 ? float2(l * 2.2, uu * 2.8) + 5 : float2(T * 3.6 + part * 2.3, dorsal * 2.0 + 7);
            float2 c = floor(g), o = fract(g) - .5;
            float feather = smoothstep(.48, .12, length(o * float2(.55, 1.6)));
            m = feather * .45;
            if (part == 7) m = 0;
            if (part == 2 && hh > 0 && f > .3 && uu < .35) m = 0;
            // The hackles around the neck and the base of the tail are a deeper colour.
            if (part == 1 || part == 9) m = max(m, .55);
        } else if (pat == 11) {                                                // giraffe patches
            // Irregular warm-brown blotches, larger on the torso, smaller on the legs.
            float2 g = part == 2 ? float2(l * 1.9, uu * 2.4) + 11 : float2(T * 3.2 + part * 2.7, dorsal * 2.2 + 8);
            float2 c = floor(g), o = fract(g) - .5;
            float r = hash(c);
            float patch = smoothstep(.52, .30, length(o * float2(1.0, 1.25)) + (r - .5) * .22);
            m = patch * .85;
            if (part == 7) m = 0;                                  // no patches on the shadow
            if (part == 2 && hh > 0 && f > .3 && uu < .3) m = 0;   // keep the face clean
        } else if (pat == 12 || pat == 13) {                                   // hero suit / hood
            if (part <= 1 || (part >= 3 && part <= 7)) m = 1;
            if (part == 2 && hh > 0 && f > 0) {
                float se = aa / u.headC.w;
                if (pat == 12) m = cover(max(abs(uu - .03) - .27 + .10 * abs(l) - .05 * smoothstep(.12, .0, abs(l)), abs(l) - .93), se * 1.5);
                else m = 1 - cover(length(float2(l * .92, uu + .62)) - .46, se * 1.5);
            } else if (part == 2 && pat == 13) m = 1;
            if (part == 2 && pat == 12 && hh > 0 && f <= 0) m = 1 - smoothstep(.08, .12, abs(uu - .03));
            if (part == 8 && pat == 13) m = 1;
        }
        if (pat < 6 || pat == 9 || pat == 10 || pat == 11 || pat == 12 || pat == 13) col = mix(col, u.fur2.rgb, clamp(m, 0.0, 1.0));
        else if (pat == 8) col = mix(col, u.fur2.rgb, clamp(m, 0.0, 1.0));
        if (pat == 12 || pat == 13) {
            float ac = part == 7 ? 1.0 : (part == 4 || part == 6) ? smoothstep(.70, .74, T) : part == 0 ? 1 - smoothstep(.055, .075, abs(T - .30)) : 0.0;
            col = mix(col, u.acc.rgb, ac);
        }
        if (part == 17) {                                           // fins & flippers
            if (u.p3.z == 15 || u.p3.z == 19 || u.p3.z == 20 || u.p3.z == 21) {
                col = u.fur.rgb * mix(.84, 1.06, clamp(nrm.y * .5 + .6, 0.0, 1.0));
            } else if (u.p3.z == 16) {
                col = mix(u.fur.rgb, u.fur2.rgb, .55) * mix(.86, 1.05, clamp(nrm.y * .5 + .6, 0.0, 1.0));
            } else {
                col = mix(col, u.inner.rgb, 0.45);
                float ray = abs(fract(T * 6.0 + part) - .5) * 2;
                col = mix(col, u.fur.rgb, smoothstep(.35, .0, ray) * 0.35);
            }
        }
        if (u.p3.z == 68) {                                         // swallow: a rusty throat and brow
            // The throat patch sits under the bill, and the brow runs from the
            // bill back over the eye.
            float throat = smoothstep(.18, -.05, uu) * smoothstep(.55, .25, abs(l)) * smoothstep(.2, .5, f);
            float brow = smoothstep(.06, -.02, uu + .34) * smoothstep(.62, .3, abs(l - .1)) * smoothstep(-.1, .3, f);
            col = mix(col, u.acc.rgb, max(throat * .9, brow * .7));
        }
        if (u.p3.z == 19) {                                         // emperor penguin: crisp snow belly + golden neck patches
            if (part == 0 || part == 1) {
                float belly = smoothstep(-.05, -.28, dorsal);
                col = mix(u.fur.rgb, u.fur2.rgb, belly);
                // Golden-yellow gradient cheek/neck patch on upper chest sides
                float neckPatch = smoothstep(.55, .82, T) * smoothstep(-.35, -.05, dorsal) * (1.0 - smoothstep(.22, .45, dorsal));
                col = mix(col, u.acc.rgb, neckPatch * .85);
            }
            if (isHead && hh > 0) {
                // Keep penguin crown jet black, add golden ear-side patches on lower cheeks
                col = u.fur.rgb;
                float cheek = (1.0 - smoothstep(.22, .38, length(float2((abs(l) - .62) * 1.15, (uu + .34) * 1.1)))) * step(-.1, f);
                col = mix(col, u.acc.rgb, cheek * .92);
            }
        }
        if (u.p3.z == 22 && isHead && hh > 0 && f > 0) {            // owl: signature pale-cream heart/double-circle facial disc
            float dEyeL = length(float2((l + .36) * .95, (uu - .02) * 1.05));
            float dEyeR = length(float2((l - .36) * .95, (uu - .02) * 1.05));
            float disc = 1.0 - smoothstep(.42, .50, min(dEyeL, dEyeR));
            float rimDisc = (1.0 - smoothstep(.48, .55, min(dEyeL, dEyeR))) * (1.0 - disc);
            col = mix(col, u.fur2.rgb, disc * .95);
            col = mix(col, u.acc.rgb, rimDisc * .55);
        }
        if (u.p3.z == 15 && (part == 0 || part == 1)) {             // shark gill slits behind the head
            float gillBand = smoothstep(.62, .68, T) * (1.0 - smoothstep(.86, .92, T));
            float sideBand = smoothstep(-.18, .02, dorsal) * (1.0 - smoothstep(.36, .52, dorsal));
            float slits = smoothstep(.34, .12, abs(fract(T * 14.0) - .5) * 2.0);
            col = mix(col, u.line.rgb * .62, gillBand * sideBand * slits * .65);
        }
        if (u.p3.z == 16 && part == 12) col = u.fur.rgb * mix(.94, 1.02, clamp(nrm.y * .5 + .6, 0.0, 1.0));
        if (int(u.p4.y) == 2 && part == 9) {                                   // ringed bushy tail
            float band = abs(fract(T * 4.2) - .5) * 2;
            float ring = smoothstep(.42, .58, band);
            float3 ringC = pat == 7 ? u.inner.rgb : u.fur2.rgb;
            col = mix(col, ringC, ring * smoothstep(.05, .15, T));
            if (T > .9) col = mix(col, ringC, .85);
        }
        if (u.p3.z == 1 && part == 7 && pat < 12) col = u.inner.rgb;            // fox socks
        if (u.p3.z == 3 && part == 12) col = u.fur2.rgb;                       // bear muzzle
        if (part == 8 && u.p3.z != 4) {                                        // inside of the ear
            float d = w.info.w > 0 ? dEar : dEar2, low = u.p3.z == 3 ? 1.0 : smoothstep(.12, .5, T);
            col = mix(col, u.inner.rgb, cover(d + 2.9, aa * 2) * smoothstep(.15, .4, vF.z) * low);
        }
    } else if (part >= 13 && part <= 16) {                                     // spikes, plates, frill, horns (bird parts 18-21 are coloured below)
        float shadeK = mix(.80, 1.06, clamp(nrm.y * .5 + .6, 0.0, 1.0));
        col = u.acc.rgb * shadeK;
        if (part == 14) col *= mix(.86, 1.08, T);                               // plates lighter toward the rim
        if (part == 15) col = mix(u.acc.rgb, u.fur2.rgb, .18 * (1 - T)) * shadeK;
        if (part == 13 || part == 16) col = mix(col, float3(1, .98, .92), smoothstep(.7, 1.0, T) * .35);
        if (part == 16) {
            // A horn or a tusk is keratin, not fur. It is cream at the tip
            // and warmer and darker at the base, and it has a hard shine
            // that fur does not have.
            col = mix(u.acc.rgb, float3(1.0, .97, .89), smoothstep(.1, .85, T));
            // The hard, narrow highlight along the length of the horn.
            float gloss = pow(clamp(nrm.y * .5 + .5, 0.0, 1.0), 8.0);
            col = mix(col, float3(1.0, .99, .95), gloss * .45);
        }
    } else if (part == 10) col = u.acc.rgb * mix(.86, 1.0, clamp(nrm.y + .7, 0.0, 1.0));
    else if (part == 11) col = float3(.985, .98, .96) * mix(.9, 1.0, clamp(nrm.y + .8, 0.0, 1.0));
    else if (part == 18) col = u.acc.rgb * mix(.86, 1.08, clamp(nrm.y * .5 + .6, 0.0, 1.0));   // comb
    else if (part == 19) {                                                                             // beak, and the birds' legs and feet
        float3 beakC = u.p3.z == 14 ? mix(u.acc.rgb, u.inner.rgb, .25) : u.inner.rgb;
        col = beakC * mix(.88, 1.06, clamp(nrm.y * .5 + .6, 0.0, 1.0));
    }
    else if (part == 20) col = u.acc.rgb * mix(.82, 1.02, clamp(nrm.y * .5 + .6, 0.0, 1.0));   // wattle
    else if (part == 21) {                                                                             // tail plumes
        float3 plumeC = u.p3.z == 13 ? mix(u.fur.rgb, u.acc.rgb, .35) : (u.p3.z == 22 ? u.acc.rgb : mix(u.fur.rgb, u.fur2.rgb, .45));
        col = plumeC * mix(.82, 1.10, clamp(nrm.y * .5 + .6, 0.0, 1.0));
        // The barbs of a feather read as faint lengthwise streaks.
        float barb = abs(fract(T * 9.0) - .5) * 2;
        col = mix(col, u.fur.rgb, smoothstep(.42, .0, barb) * .30);
    } else if (part == 22) {                                                                           // sea turtle domed carapace shell
        float shadeK = mix(.82, 1.08, clamp(nrm.y * .5 + .6, 0.0, 1.0));
        float2 sg = float2(T * 4.2, dorsal * 3.0 + 4.0);
        float row = floor(sg.y);
        float2 so = fract(sg + float2(fmod(row, 2.0) * .5, 0.0)) - .5;
        float scuteEdge = smoothstep(.38, .47, max(abs(so.x) * 1.1, abs(so.y) * 1.1));
        float3 baseShell = mix(u.acc.rgb, u.acc.rgb * .62, scuteEdge * .65);
        float rimGold = smoothstep(-.15, -.45, dorsal);
        col = mix(baseShell, u.fur2.rgb, rimGold * .55) * shadeK;
    } else if (part == 23) {                                                                           // capybara orange's tiny green leaf
        col = float3(.24, .68, .28) * mix(.85, 1.12, clamp(nrm.y * .5 + .6, 0.0, 1.0));
    } else if (part == 24) {                                                                           // crab claws
        float shadeK = mix(.84, 1.08, clamp(nrm.y * .5 + .6, 0.0, 1.0));
        col = u.acc.rgb * shadeK;
        if (part == 24 && T > .6) col = mix(col, u.fur2.rgb, .30 * smoothstep(.6, 1.0, T));
    } else if (part == 25) {                                                                           // pig snout disc
        float shadeK = mix(.86, 1.08, clamp(nrm.y * .5 + .6, 0.0, 1.0));
        col = u.inner.rgb * shadeK;
    } else if (part == 28) {                                                                           // a pig's nostrils
        // The nostrils are two dark slits in the middle of the pink disc.
        // They are their own part, so they can be their own colour.
        col = mix(u.fur.rgb * .45, u.line.rgb * .55, .5);
    } else if (part == 26) {                                                                           // giraffe hooves
        col = u.acc.rgb * mix(.80, 1.02, clamp(nrm.y * .5 + .6, 0.0, 1.0));
    } else if (part == 27) {                                                                        // a bird's legs and feet
        // The legs are scaly and the feet are the same colour as the leg, so
        // a duck does not have a bill-coloured leg.
        col = u.acc.rgb * mix(.86, 1.06, clamp(nrm.y * .5 + .6, 0.0, 1.0));
    }
    if (part == 11 && u.p2.z < 5 && u.p3.w == 1) col = float3(.95, .75, .25) * mix(.8, 1.05, clamp(nrm.y + .7, 0.0, 1.0));

    // Gently darker towards the ground, which gives light coats some volume
    col *= mix(float3(.945, .925, .90), float3(1), smoothstep(-3.0, -.6, (p.y - u.headC.y) / u.headC.w));

    // Wrap light from the capsule normal already computed for the winning
    // primitive. A coat that only used a vertical gradient read as painted card.
    float wrap = clamp(dot(nrm, float3(-0.28, 0.52, 0.80)) * 0.5 + 0.5, 0.0, 1.0);
    col *= mix(0.84, 1.07, wrap);
    // Rim light sits on the silhouette, using the distance field D.
    float rimL = (1.0 - smoothstep(0.0, 2.4, abs(D))) * (1.0 - clamp(nrm.z, 0.0, 1.0));
    col = mix(col, col * 1.10 + float3(.035, .03, .02), rimL * 0.32);
    // Contact darkening where a limb meets the body, from `contact` and `dl`.
    col *= mix(0.80, 1.0, smoothstep(-1.5, 5.0, contact));
    if (dl < 2.4 && part < 8 && !isHead) col *= mix(0.88, 1.0, smoothstep(0.2, 2.2, dl));
    // One octave of the existing hash, so fur reads as grain rather than flat fill.
    if (part <= 9 || part == 12 || part == 17) {
        float grain = hash(p * 0.92);
        col *= mix(0.955, 1.045, grain);
    }

    // The soft sheen of a coat.
    //
    // Fur does not shine the way a hard surface does, but it does catch the
    // light along the top of the body, and a flat coat looks like painted
    // card. The sheen is a broad band that follows the curve of the body,
    // and it is strongest where the light would fall, which is the top.
    //
    // It is only applied to the parts that are fur, so a horn's gloss and a
    // shell's scutes are not washed over by it.
    if (part <= 9 || part == 12 || part == 17) {
        // The band sits on the upper curve of the body, and it widens
        // towards the front, where the animal catches the most light.
        float band = smoothstep(0.25, 0.95, dorsal) * (0.55 + 0.45 * clamp(vF.z, 0.0, 1.0));
        // The sheen is a little warmer than the coat, because light that
        // comes through the hair is scattered by the skin underneath.
        float3 sheen = mix(col, u.fur.rgb * 1.06 + float3(.03, .025, .015), 0.55);
        col = mix(col, sheen, band * .28);
    }

    // Soft crease where the head or a leg overlaps the body
    if (!isHead && part != 8 && part < 10 && headZ > best && dh > 0) col = mix(col, u.line.rgb, cover(abs(dh - .5) - .3, aa) * .85 * smoothstep(.12, .4, vF.z) * smoothstep(-.35, .75, dot(normalize(p - u.headC.xy), normalize(float2(-vF.x, -.45)))));
    if (part < 8 && !isHead && legZ + 2 > best && dl < 2) col = mix(col, u.line.rgb, cover(abs(dl - .4) - .25, aa) * .55);

    // Face
    if (isHead && hh > 0 && f > 0) {
        float es = .245 * u.p2.w, ex = .43;
        float2 e = float2(abs(l) - ex, uu - .03) / es; float fw = max(aa / u.headC.w / es * 1.1 / max(.3, abs(f)), .02);
        if (abs(l) < 1) {
            int mode = int(u.p1.z); float open = u.p1.w;
            if (u.p3.z == 17 && mode == 0) open = min(open, .54);
            if (mode == 0 && open < .25) mode = 2;
            if (mode == 0) {
                float2 g = float2(e.x, e.y / mix(.4, 1.0, open)); float r = length(g);
                col = mix(col, u.eye.rgb, cover(r - 1, fw));
                col = mix(col, u.eye.rgb * 0.62, cover(abs(r - 0.70) - 0.10, fw) * 0.55);
                col = mix(col, u.pupil.rgb, cover(r - u.p3.y, fw));
                float gl = u.p3.y > .8 ? .24 : .15;                              // a glint, on the same side in both eyes
                col = mix(col, float3(1), cover(length(g - float2(-.24, .30)) - gl, fw));
                col = mix(col, float3(1), cover(length(g - float2(.20, -.18)) - 0.07, fw) * 0.85);
            } else if (mode == 3) {
                float r = length(e), a = atan2(e.y, e.x) / 6.28318 * (l > 0 ? 1 : -1);
                float sp = abs(fract(r * 2.1 - a - u.view.w * 1.5) - .5) * 2;
                col = mix(col, u.eye.rgb, cover(r - 1.05, fw) * smoothstep(.35, .6, sp));
            } else {
                float sg = mode == 1 ? 1 : -1; float2 g = float2(e.x, (e.y * sg + .45));
                float arc = max(abs(length(g) - 1) - .17, -(g.y - .25));
                float3 ec = dot(abs(u.eye.rgb - u.fur.rgb), float3(1)) > .5 && u.p3.y < .8 ? u.eye.rgb : u.pupil.rgb;
                if (dot(abs(ec - u.fur.rgb), float3(1)) < .3) ec = u.eye.rgb;
                col = mix(col, ec, cover(arc, fw));
            }
        }
        float fa = aa / u.headC.w * 1.2;
        if (u.p2.x > .03) {                                                     // open mouth
            float k = u.p2.x; float2 g = float2(l, uu + .42);
            float mth = max(length(g / float2(.20, .30 * k)) - 1, (g.y - .12 * k) / .2) * .2;
            col = mix(col, float3(.66, .13, .18), cover(mth, fa));
            col = mix(col, float3(.95, .50, .52), cover(max(mth, (length((g + float2(0, .22 * k)) / float2(.13, .12)) - 1) * .12), fa));
            float tooth = max(abs(abs(l) - .09) - .035 * clamp((g.y + .02) / (.12 * k) , 0.0, 1.0), -g.y - .02);
            col = mix(col, float3(1), cover(max(tooth, mth), fa) * step(.4, k));
        }
        if (u.p2.y >= 0) {                                                      // loading spinner on the forehead
            float2 g = float2(l, uu - .52); float r = length(g), a = atan2(g.x, g.y) / 6.28318;
            float cell = floor(a * 8 + .5), ca = cell / 8 * 6.28318; float2 c = float2(sin(ca), cos(ca)) * .155;
            float on = fract(cell / 8 - u.p2.y);
            float3 sc = dot(u.fur.rgb, float3(.33)) > .5 ? float3(.1) : float3(1);
            col = mix(col, sc, cover(length(g - c) - .036, fa) * mix(.15, 1.0, on * on) * step(r, .3));
        }
    }
    if ((u.p2.z > 0 || u.p3.z == 1 || u.p3.z == 4) && isHead && vF.z > -.25) { // nose, sits on the muzzle tip
        float reach = u.p3.z == 1 ? 1.34 : (u.p3.z == 4 ? 1.36 : (u.p3.z == 3 ? 1.12 : (u.p3.z == 16 ? 1.08 : (u.p3.z == 17 ? 1.24 : (u.p3.z == 18 ? 1.28 : .97)))));
        float2 c = u.headC.xy + (vF.xy * reach - vU.xy * (reach > 1.05 ? .24 : .26)) * u.headC.w;
        float2 g = (p - c) / u.headC.w; float3 nc = (reach > 1.05 || u.p3.z == 16) ? float3(.1, .09, .09) : float3(.93, .50, .55);
        float w2 = (reach > 1.05 ? .15 : .085) * max(.55, abs(vF.z)), h2 = reach > 1.05 ? .11 : .06;
        col = mix(col, nc, cover((length(g / float2(w2, h2)) - 1) * h2, aa / u.headC.w));
    }

    float inside = cover(D, aa), ow = u.p1.y, rim = cover(D - ow, aa);
    float shadow = u.p3.x * (.85 * smoothstep(9.0, -12.0, S) + .75 * smoothstep(8.0, -5.0, contact));
    float halo = .10 * smoothstep(ow + 3.5, ow, D);                             // keeps the white edge readable on white pages
    float4 c = float4(0, 0, 0, max(shadow, halo));
    c = c * (1 - rim) + float4(u.outline.rgb, 1) * rim;
    c = c * (1 - inside) + float4(col, 1) * inside;
    return c;
}
// Coat markings have hard edges. The old path ran shade() five times on those
// pixels. A mask built from the colour's own screen-space derivative keeps the
// edge soft without paying for four extra full shades, which is what funds the
// wrap, rim, grain and eye work above.
fragment float4 fs(V in [[stage_in]], constant U &u [[buffer(0)]], constant Prim *pr [[buffer(1)]], constant Tile *tiles [[buffer(2)]], constant uint *idx [[buffer(3)]]) {
    float4 c = shade(in.pos.xy, u, pr, tiles, idx);
    float3 e = fwidth(c.rgb);
    float edge = max(e.x, max(e.y, e.z));
    if (edge < .06) return c;
    float2 g = float2(dfdx(c.a), dfdy(c.a));
    float soften = clamp(edge * 1.6, 0.0, 0.45);
    float4 n = shade(in.pos.xy + normalize(g + float2(1e-4, 0.0)) * 0.45, u, pr, tiles, idx);
    return mix(c, n, soften);
}
"##;

/// One tile's slice of the per-frame primitive index list.
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct TileRange {
    start: u32,
    count: u32,
}

const TILE_SIZE: f32 = 16.0;
const TILES_X: usize = 15; // canvasW 240 / 16
const TILES_Y: usize = 14; // canvasH 220 / 16, rounded up
const TILE_COUNT: usize = TILES_X * TILES_Y;

/// The tile range a primitive can affect, covering both its screen bounds
/// (with the shader's box-reject margin) and its ground shadow footprint.
fn prim_tile_range(q: &Prim) -> (usize, usize, usize, usize) {
    let lim = 15.0 + q.up.w; // shader uses 14 + up.w; one unit of safety
    let mut x0 = q.bb.x - lim;
    let mut x1 = q.bb.z + lim;
    let mut y0 = q.bb.y - lim;
    let mut y1 = q.bb.w + lim;
    let sr = q.a.w.max(q.b.w) * 0.85 + 22.0;
    let gy_y = 2.1;
    x0 = x0.min(q.sh.x.min(q.sh.z) - sr);
    x1 = x1.max(q.sh.x.max(q.sh.z) + sr);
    y0 = y0.min(q.sh.y.min(q.sh.w) - sr / gy_y);
    y1 = y1.max(q.sh.y.max(q.sh.w) + sr / gy_y);
    let x0 = x0.clamp(0.0, canvasW - 0.001);
    let x1 = x1.clamp(0.0, canvasW - 0.001);
    let y0 = y0.clamp(0.0, canvasH - 0.001);
    let y1 = y1.clamp(0.0, canvasH - 0.001);
    let tx0 = ((x0 / TILE_SIZE).floor() as usize).min(TILES_X - 1);
    let tx1 = ((x1 / TILE_SIZE).floor() as usize).min(TILES_X - 1);
    let ty0 = ((y0 / TILE_SIZE).floor() as usize).min(TILES_Y - 1);
    let ty1 = ((y1 / TILE_SIZE).floor() as usize).min(TILES_Y - 1);
    (tx0, tx1.min(TILES_X - 1), ty0, ty1.min(TILES_Y - 1))
}

/// Builds the per-frame tile index lists for the primitives.
fn build_tile_index(prims: &[Prim]) -> ([TileRange; TILE_COUNT], Vec<u32>) {
    let mut counts = [0u32; TILE_COUNT];
    for q in prims {
        let (tx0, tx1, ty0, ty1) = prim_tile_range(q);
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                counts[ty * TILES_X + tx] += 1;
            }
        }
    }
    let mut ranges = [TileRange::default(); TILE_COUNT];
    let mut total = 0u32;
    for t in 0..TILE_COUNT {
        ranges[t].start = total;
        ranges[t].count = counts[t];
        total += counts[t];
    }
    let mut flat = vec![0u32; total as usize];
    let mut cursor = [0u32; TILE_COUNT];
    for (i, q) in prims.iter().enumerate() {
        let (tx0, tx1, ty0, ty1) = prim_tile_range(q);
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                let t = ty * TILES_X + tx;
                let pos = (ranges[t].start + cursor[t]) as usize;
                flat[pos] = i as u32;
                cursor[t] += 1;
            }
        }
    }
    (ranges, flat)
}

struct Inner {
    device: Option<Retained<ProtocolObject<dyn MTLDevice>>>,
    queue: Option<Retained<ProtocolObject<dyn MTLCommandQueue>>>,
    pipe: Option<Retained<ProtocolObject<dyn MTLRenderPipelineState>>>,
    pool: Mutex<Pool>,
}

struct Pool {
    prims: Vec<Retained<ProtocolObject<dyn MTLBuffer>>>,
    in_flight: usize,
}

/// The one renderer the application draws with.
pub struct Renderer {
    inner: Inner,
}

// The Metal objects are only used from the threads that already talk to
// AppKit and Metal, and the pool is behind a lock.
unsafe impl Send for Renderer {}
unsafe impl Sync for Renderer {}

impl Renderer {
    /// The shared renderer, built the first time it is asked for.
    pub fn shared() -> &'static Renderer {
        static SHARED: OnceLock<Renderer> = OnceLock::new();
        SHARED.get_or_init(Renderer::build)
    }

    fn build() -> Renderer {
        let Some(device) = MTLCreateSystemDefaultDevice() else {
            eprintln!("CatCursor: Metal is not available on this Mac; the pet cannot be drawn");
            return Renderer {
                inner: Inner {
                    device: None,
                    queue: None,
                    pipe: None,
                    pool: Mutex::new(Pool { prims: Vec::new(), in_flight: 0 }),
                },
            };
        };
        let Some(queue) = device.newCommandQueue() else {
            eprintln!("CatCursor: Metal is not available on this Mac; the pet cannot be drawn");
            return Renderer {
                inner: Inner {
                    device: None,
                    queue: None,
                    pipe: None,
                    pool: Mutex::new(Pool { prims: Vec::new(), in_flight: 0 }),
                },
            };
        };
        let source = NSString::from_str(SHADER_SOURCE);
        let pipe = match device.newLibraryWithSource_options_error(&source, None) {
            Ok(lib) => {
                let vs = lib.newFunctionWithName(&NSString::from_str("vs"));
                let fs = lib.newFunctionWithName(&NSString::from_str("fs"));
                let pd = MTLRenderPipelineDescriptor::new();
                pd.setVertexFunction(vs.as_deref());
                pd.setFragmentFunction(fs.as_deref());
                unsafe {
                    pd.colorAttachments()
                        .objectAtIndexedSubscript(0)
                        .setPixelFormat(MTLPixelFormat::BGRA8Unorm);
                }
                match device.newRenderPipelineStateWithDescriptor_error(&pd) {
                    Ok(p) => Some(p),
                    Err(e) => {
                        eprintln!("CatCursor: shader could not be built: {}", e.localizedDescription());
                        None
                    }
                }
            }
            Err(e) => {
                eprintln!("CatCursor: shader could not be built: {}", e.localizedDescription());
                None
            }
        };
        Renderer {
            inner: Inner {
                device: Some(device),
                queue: Some(queue),
                pipe,
                pool: Mutex::new(Pool { prims: Vec::new(), in_flight: 0 }),
            },
        }
    }

    /// Whether the renderer can draw at all.
    pub fn isAvailable(&self) -> bool {
        self.inner.device.is_some() && self.inner.queue.is_some() && self.inner.pipe.is_some()
    }

    /// The Metal device, if there is one.
    pub fn device(&self) -> Option<&ProtocolObject<dyn MTLDevice>> {
        self.inner.device.as_deref()
    }

    fn checkout(&self, needed: usize) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>> {
        let mut pool = self.inner.pool.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = pool.prims.iter().position(|b| b.length() >= needed) {
            let last = pool.prims.len() - 1;
            pool.prims.swap(i, last);
            let b = pool.prims.pop().unwrap();
            pool.in_flight += 1;
            return Some(b);
        }
        if pool.in_flight >= 24 {
            return None;
        }
        pool.in_flight += 1;
        drop(pool);
        let device = self.inner.device.as_ref()?;
        let buf = device.newBufferWithLength_options(needed.max(8192), MTLResourceOptions::StorageModeShared);
        if buf.is_none() {
            let mut pool = self.inner.pool.lock().unwrap_or_else(|e| e.into_inner());
            pool.in_flight = pool.in_flight.saturating_sub(1);
        }
        buf
    }

    fn give_back(&self, b: Retained<ProtocolObject<dyn MTLBuffer>>) {
        let mut pool = self.inner.pool.lock().unwrap_or_else(|e| e.into_inner());
        pool.in_flight = pool.in_flight.saturating_sub(1);
        if pool.prims.len() < 16 {
            pool.prims.push(b);
        }
    }

    fn encode(
        &self,
        f: &RigFrame,
        tex: &ProtocolObject<dyn MTLTexture>,
        scale: f32,
        offset: V2,
    ) -> Option<(Retained<ProtocolObject<dyn MTLCommandBuffer>>, Retained<ProtocolObject<dyn MTLBuffer>>)> {
        let queue = self.inner.queue.as_ref()?;
        let pipe = self.inner.pipe.as_ref()?;
        let cb = queue.commandBuffer()?;
        let rp = objc2_metal::MTLRenderPassDescriptor::renderPassDescriptor();
        unsafe {
            let att = rp.colorAttachments().objectAtIndexedSubscript(0);
            att.setTexture(Some(tex));
            att.setLoadAction(MTLLoadAction::Clear);
            att.setStoreAction(MTLStoreAction::Store);
            att.setClearColor(objc2_metal::MTLClearColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 });
        }
        let encoder = cb.renderCommandEncoderWithDescriptor(&rp)?;
        let mut u = f.u;
        u.view.x = scale;
        u.view.y = tex.height() as f32;
        let vis_w = tex.width() as f32 / scale;
        let vis_h = tex.height() as f32 / scale;
        u.viewport = crate::math::V4(vis_w, vis_h, offset.x, offset.y);
        encoder.setRenderPipelineState(pipe);
        unsafe {
            encoder.setVertexBytes_length_atIndex(
                NonNull::from(&u).cast(),
                std::mem::size_of::<Uniforms>(),
                0,
            );
            encoder.setFragmentBytes_length_atIndex(
                NonNull::from(&u).cast(),
                std::mem::size_of::<Uniforms>(),
                0,
            );
        }
        let stride = std::mem::size_of::<Prim>();
        let prim_bytes = stride * f.prims.len().max(1);
        let (tiles, flat) = build_tile_index(&f.prims);
        let tile_bytes = std::mem::size_of_val(&tiles);
        let idx_off = prim_bytes + tile_bytes;
        let idx_bytes = flat.len().max(1) * std::mem::size_of::<u32>();
        let needed = idx_off + idx_bytes;
        let buf = self.checkout(needed)?;
        unsafe {
            let dst = buf.contents().as_ptr() as *mut u8;
            if !f.prims.is_empty() {
                std::ptr::copy_nonoverlapping(
                    f.prims.as_ptr() as *const u8,
                    dst,
                    stride * f.prims.len(),
                );
            }
            std::ptr::copy_nonoverlapping(
                tiles.as_ptr() as *const u8,
                dst.add(prim_bytes),
                tile_bytes,
            );
            if !flat.is_empty() {
                std::ptr::copy_nonoverlapping(
                    flat.as_ptr() as *const u8,
                    dst.add(idx_off),
                    flat.len() * std::mem::size_of::<u32>(),
                );
            }
        }
        unsafe {
            encoder.setFragmentBuffer_offset_atIndex(Some(&buf), 0, 1);
            encoder.setFragmentBuffer_offset_atIndex(Some(&buf), prim_bytes, 2);
            encoder.setFragmentBuffer_offset_atIndex(Some(&buf), idx_off, 3);
            encoder.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 6);
        }
        encoder.endEncoding();
        Some((cb, buf))
    }

    /// Draws one frame into a Metal layer.
    pub fn draw(&self, f: &RigFrame, layer: &CAMetalLayer) {
        if layer.drawableSize().width <= 1.0 {
            return;
        }
        let Some(dr) = layer.nextDrawable() else { return };
        let tex = dr.texture();
        let scale = layer.drawableSize().width as f32 / canvasW;
        let Some((cb, buf)) = self.encode(f, &tex, scale, V2(0.0, 0.0)) else { return };
        cb.presentDrawable(ProtocolObject::from_ref(&*dr));
        let renderer = self as *const Renderer;
        let buf_keep = buf.clone();
        let block = RcBlock::new(move |done: NonNull<ProtocolObject<dyn MTLCommandBuffer>>| {
            let done = unsafe { done.as_ref() };
            if let Some(e) = done.error() {
                eprintln!("CatCursor: command buffer failed: {}", e.localizedDescription());
            }
            unsafe { (*renderer).give_back(buf_keep.clone()) };
        });
        unsafe {
            cb.addCompletedHandler(&*block as *const _ as *mut _);
        }
        // The block is copied by Metal, so dropping ours here is fine.
        std::mem::forget(block);
        cb.commit();
    }

    /// Draws one frame into an offscreen texture the size of a live Retina
    /// drawable, and waits for the GPU. Used by the live bench so the number
    /// includes the same resolution the overlay actually presents.
    pub fn draw_wait(&self, f: &RigFrame, w: usize, h: usize, scale: f32) -> bool {
        let Some(device) = self.inner.device.as_ref() else { return false };
        if w == 0 || h == 0 {
            return false;
        }
        let td = unsafe {
            MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(
                MTLPixelFormat::BGRA8Unorm,
                w,
                h,
                false,
            )
        };
        td.setUsage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
        let managed = !device.hasUnifiedMemory();
        td.setStorageMode(if managed { MTLStorageMode::Managed } else { MTLStorageMode::Shared });
        let Some(tex) = device.newTextureWithDescriptor(&td) else { return false };
        let Some((cb, buf)) = self.encode(f, &tex, scale, V2(0.0, 0.0)) else { return false };
        cb.commit();
        cb.waitUntilCompleted();
        self.give_back(buf);
        true
    }

    /// Raw BGRA8 pixels of one offscreen render (premultiplied alpha).
    pub fn image_bytes(
        &self,
        f: &RigFrame,
        crop: objc2_core_foundation::CGRect,
        scale: f64,
    ) -> Option<(usize, usize, Vec<u8>)> {
        let device = self.inner.device.as_ref()?;
        let w = (crop.size.width * scale) as usize;
        let h = (crop.size.height * scale) as usize;
        if w == 0 || h == 0 {
            return None;
        }
        let td = unsafe {
            MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(
                MTLPixelFormat::BGRA8Unorm,
                w,
                h,
                false,
            )
        };
        td.setUsage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
        let managed = !device.hasUnifiedMemory();
        td.setStorageMode(if managed { MTLStorageMode::Managed } else { MTLStorageMode::Shared });
        let tex = device.newTextureWithDescriptor(&td)?;
        let offset = V2(crop.origin.x as f32, crop.origin.y as f32);
        let (cb, buf) = self.encode(f, &tex, scale as f32, offset)?;
        if managed {
            if let Some(b) = cb.blitCommandEncoder() {
                b.synchronizeResource(ProtocolObject::from_ref(&*tex));
                b.endEncoding();
            }
        }
        cb.commit();
        cb.waitUntilCompleted();
        self.give_back(buf);
        let mut data = vec![0u8; w * h * 4];
        let region = MTLRegion {
            origin: MTLOrigin { x: 0, y: 0, z: 0 },
            size: MTLSize { width: w, height: h, depth: 1 },
        };
        unsafe {
            tex.getBytes_bytesPerRow_fromRegion_mipmapLevel(
                NonNull::new(data.as_mut_ptr() as *mut _).unwrap(),
                w * 4,
                region,
                0,
            );
        }
        Some((w, h, data))
    }

    /// Still picture. `crop` is in canvas units (origin bottom left).
    pub fn image(&self, f: &RigFrame, crop: objc2_core_foundation::CGRect, scale: f64) -> Option<CFRetained<CGImage>> {
        let (w, h, data) = self.image_bytes(f, crop, scale)?;
        // Keep the pixels alive for as long as the image needs them: copy into
        // a CFData-backed provider instead of a borrowed pointer.
        let cfdata = CFData::from_bytes(&data);
        let provider = CGDataProvider::with_cf_data(Some(&cfdata))?;
        let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
        let info = CGBitmapInfo(CGImageAlphaInfo::PremultipliedFirst.0 | CGImageByteOrderInfo::Order32Little.0);
        unsafe {
            CGImage::new(
                w,
                h,
                8,
                32,
                w * 4,
                Some(&space),
                info,
                Some(&provider),
                std::ptr::null(),
                true,
                CGColorRenderingIntent::RenderingIntentDefault,
            )
        }
    }
}
