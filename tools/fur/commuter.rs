//! The Commuter: teal suit, leather satchel, woollen scarf and an eye mask.
//! His power is speed. He stands where the animals sit.

use super::*;
use std::f32::consts::{PI, TAU};

const KNOTS: usize = 8;
/// The head is drawn a little larger than life.
pub(super) const HEAD: f32 = 1.22;

#[derive(Clone)]
pub(super) struct Pose {
    pub(super) chest: V, pub(super) hip: V, pub(super) head: V,
    pub(super) fwd: V, pub(super) up: V, pub(super) side: V,
    /// Hip, knee, ankle and toe; shoulder, elbow, wrist and fingertips. First the side towards +z.
    pub(super) legs: [Leg; 2],
    pub(super) arms: [Leg; 2],
    /// The two ends of the scarf.
    scarf: [[V; KNOTS]; 2],
    /// How flat hands are: 0 relaxed, 1 open.
    flat: f32,
    pub(super) open: f32, pub(super) mouth: f32, pub(super) view: f32,
}

const THIGH: f32 = 0.225;
const SHIN: f32 = 0.225;

pub(super) fn arm(shoulder: V, z: f32, swing: f32, bend: f32, out: f32) -> Leg {
    let d = |a: f32, o: f32| V(a.sin(), -a.cos(), o * z).norm();
    let elbow = shoulder + d(swing, out) * 0.170;
    let wrist = elbow + d(swing + bend, out * 0.2) * 0.150;
    Leg { top: shoulder, mid: elbow, low: wrist, paw: wrist + d(swing + bend + 0.15, 0.0) * 0.085, hind: z > 0.0 }
}

/// The scarf's ends blow backwards: `wind` 0 hangs, 1 streams out level.
fn blown(from: V, wind: f32, t: f32, beats: f32) -> [[V; KNOTS]; 2] {
    [0.0f32, 1.0].map(|k| {
        let mut out = [from + V(0.0, 0.01 * k, 0.018 - 0.036 * k); KNOTS];
        let mut a = lerp(-1.35, -0.10 - 0.16 * k, wind);
        for i in 1..KNOTS {
            let f = i as f32;
            a += lerp(0.02, 0.0, wind) + (0.10 + 0.12 * wind) * (t * TAU * beats - f * 0.95 - k * 1.3).sin();
            let z = 0.010 * (t * TAU * beats - f * 0.8 + k * 2.0).cos() * (1.0 + wind);
            out[i] = out[i - 1] + V(-a.cos(), a.sin(), 0.0) * (0.058 - 0.008 * k) + V(0.0, 0.0, z);
        }
        out
    })
}

pub(super) fn walk(t: f32, run: bool) -> Pose {
    let (stride, lift, stance) = if run { (0.68, 0.22, 0.36) } else { (0.36, 0.065, 0.62) };
    let bob = if run { 0.030 * (t * 2.0 * TAU + 0.6).sin() } else { 0.012 * (t * 2.0 * TAU + 0.8).cos() };
    let lean = if run { 0.27 } else { 0.05 };
    let hip = V(-0.03 - lean * 0.12, if run { 0.550 } else { 0.560 } + bob, 0.0);
    let turn = if run { 0.030 } else { 0.016 } * (t * TAU).cos();
    let chest = hip + V((0.265f32) * lean.sin() + 0.005, 0.265 * lean.cos(), 0.0);
    let leg = |z: f32, phase: f32| {
        let u = (t + phase).rem_euclid(1.0);
        let (dx, dy) = tread(u, stance);
        // Heel first, then flat, then off the toes.
        let k = u / stance;
        let pitch = if k < 1.0 { 0.32 * step(0.30, 0.0, k) - 0.75 * step(0.55, 1.0, k) } else { let v = (u - stance) / (1.0 - stance); lerp(-0.75, 0.32, step(0.15, 0.95, v)) - if run { 0.55 * (v * PI).sin() } else { 0.0 } };
        let top = hip + V(0.0, -0.030, 0.062 * z);
        let back = (-pitch).max(0.0);
        let ankle = V(top.0 + dx * stride - 0.02 + if run { 0.02 } else { 0.0 }, 0.072 + dy * lift + back * 0.075, 0.052 * z);
        let mid = knee(top, ankle, THIGH, SHIN, 1.0);
        let shin = (ankle - mid).norm();
        // In the air the foot follows the shin.
        let toe = V(pitch.cos(), pitch.sin(), 0.10 * z).norm();
        let toe = if run && dy > 0.0 { mix(toe, V(-shin.1, shin.0, 0.0).norm(), dy * 0.75).norm() } else { toe };
        Leg { top, mid, low: ankle, paw: ankle + toe * 0.098 - V(0.0, 0.030, 0.0) * (1.0 - back), hind: z > 0.0 }
    };
    let legs = [leg(1.0, 0.0), leg(-1.0, 0.5)];
    let swing = (t * TAU).cos();
    let arms = [1.0f32, -1.0].map(|z| {
        let s = chest + V(0.005 - turn * z * 1.6, 0.070, 0.134 * z);
        let w = -swing * z;
        if run { arm(s, z, 0.10 + 0.95 * w, 1.45 + 0.35 * w, 0.22) } else { arm(s, z, 0.02 + 0.42 * w, 0.32 + 0.16 * w, 0.17) }
    });
    let (fwd, up, side) = turned(0.42 + 0.02 * swing, if run { -0.02 } else { 0.02 }, 0.02 * swing);
    let head = chest + V(0.030 + lean * 0.16, 0.305 - lean * 0.05, 0.0);
    Pose { chest, hip, head, fwd, up, side, legs, arms, scarf: blown(chest + V(-0.070, 0.125, 0.02), if run { 1.0 } else { 0.62 }, t, if run { 1.0 } else { 1.0 }), flat: if run { 0.0 } else { 0.25 }, open: 1.0, mouth: if run { 0.45 } else { 0.0 }, view: 0.42 }
}

/// Stands at ease with one hand on his hip. `wag` waves the other hand.
pub(super) fn stand(yaw: f32, pitch: f32, open: f32, wave: Option<f32>, mouth: f32) -> Pose {
    let hip = V(-0.015, 0.565, 0.0);
    let chest = hip + V(0.012, 0.265, 0.0);
    let leg = |z: f32, x: f32, out: f32| {
        let top = hip + V(0.0, -0.030, 0.062 * z);
        let ankle = V(x, 0.072, 0.082 * z);
        Leg { top, mid: knee(top, ankle, THIGH, SHIN, 1.0), low: ankle, paw: ankle + V(0.092, -0.030, out * z), hind: z > 0.0 }
    };
    let s = |z: f32| chest + V(0.003, 0.070, 0.134 * z);
    let near = match wave {
        Some(w) => {
            let e = s(1.0) + V(0.045, -0.050, 0.158);
            let d = V(0.02, 0.96, 0.18 + w * 2.0).norm();
            let h = e + d * 0.150;
            Leg { top: s(1.0), mid: e, low: h, paw: h + (d + V(0.0, 0.0, w * 1.2)).norm() * 0.085, hind: true }
        }
        None => arm(s(1.0), 1.0, 0.03, 0.30, 0.20),
    };
    // The far hand rests on the hip.
    let e = s(-1.0) + V(-0.045, -0.128, -0.105);
    let h = hip + V(0.028, 0.058, -0.118);
    let far = Leg { top: s(-1.0), mid: e, low: h, paw: h + V(0.050, -0.040, 0.030), hind: false };
    let (fwd, up, side) = turned(yaw, pitch * 0.8, 0.09 * (yaw - 0.9));
    let t = wave.unwrap_or(0.0) * 1.5;
    Pose { chest, hip, head: chest + V(0.022, 0.310, 0.0), fwd, up, side, legs: [leg(1.0, 0.030, 0.045), leg(-1.0, -0.035, 0.050)], arms: [near, far], scarf: blown(chest + V(-0.070, 0.125, 0.02), 0.45, 0.2 + t, 1.0), flat: if wave.is_some() { 1.0 } else { 0.25 }, open, mouth, view: 0.75 }
}

pub(super) fn between(a: &Pose, b: &Pose, t: f32) -> Pose {
    let mut p = a.clone();
    (p.chest, p.hip, p.head) = (mix(a.chest, b.chest, t), mix(a.hip, b.hip, t), mix(a.head, b.head, t));
    (p.fwd, p.up, p.side) = turning((a.fwd, a.up), (b.fwd, b.up), t);
    for i in 0..2 {
        p.legs[i] = a.legs[i].mix(&b.legs[i], t);
        p.arms[i] = a.arms[i].mix(&b.arms[i], t);
        for k in 0..KNOTS { p.scarf[i][k] = mix(a.scarf[i][k], b.scarf[i][k], t); }
    }
    (p.flat, p.open, p.mouth, p.view) = (lerp(a.flat, b.flat, t), lerp(a.open, b.open, t), lerp(a.mouth, b.mouth, t), lerp(a.view, b.view, t));
    p
}

// What a point can belong to.
const EYEBALL: u8 = 1;
const FACE: u8 = 2;
const MASK: u8 = 3;
const TEETH: u8 = 4;
const INSIDE: u8 = 5;
const SUIT: u8 = 6;
const BELT: u8 = 7;
const BUCKLE: u8 = 8;
pub(super) const BOOT: u8 = 9;
const GLOVE: u8 = 10;
const BAG: u8 = 12;
const STRAP: u8 = 13;
const BROW: u8 = 14;
pub(super) const SOLE: u8 = 15;

pub(super) const EYE: V = V(0.092, 0.012, 0.047);
pub(super) const EYE_R: f32 = 0.041;

pub struct Commuter { pub(super) p: Pose, pub(super) eye: V }

/// A strip of cloth from `a` to `b`: `wide` is its half width, `n` the way it faces.
pub(super) fn strip(p: V, a: V, b: V, n: V, wide: f32, thick: f32) -> f32 {
    let ab = b - a;
    let u = (p - a).dot(ab) / ab.dot(ab);
    let q = p - a - ab * u.clamp(0.0, 1.0);
    let d = ab.norm();
    let n = (n - d * n.dot(d)).norm();
    let w = d.cross(n);
    let (x, y, z) = (q.dot(d), q.dot(w).abs() - wide, q.dot(n).abs() - thick);
    V(x, y.max(0.0), z.max(0.0)).len() - 0.005
}
/// A box with round edges in the axes (a, b, c).
pub(super) fn block(q: V, half: V, r: f32) -> f32 {
    let d = V(q.0.abs() - half.0 + r, q.1.abs() - half.1 + r, q.2.abs() - half.2 + r);
    V(d.0.max(0.0), d.1.max(0.0), d.2.max(0.0)).len() + d.0.max(d.1).max(d.2).min(0.0) - r
}

impl Commuter {
    /// Head axes, in the head's own size.
    pub(super) fn local(&self, p: V) -> V { let q = (p - self.p.head) * (1.0 / HEAD); V(q.dot(self.p.fwd), q.dot(self.p.up), q.dot(self.p.side)) }
    pub(super) fn world(&self, v: V) -> V { self.p.fwd * v.0 + self.p.up * v.1 + self.p.side * v.2 }
    /// Body axes at the chest: forward, up, side.
    pub(super) fn spine(&self) -> (V, V) { let u = (self.p.chest - self.p.hip).norm(); (V(u.1, -u.0, 0.0), u) }

    /// The bare head without its openings.
    fn bust(m: V) -> f32 {
        let mut k = egg(m, V(-0.014, 0.038, 0.0), V(0.130, 0.130, 0.112));
        k = smin(k, egg(m, V(0.030, -0.046, 0.0), V(0.086, 0.082, 0.063)), 0.070);
        // Cheeks, chin, jaw.
        k = smin(k, egg(m, V(0.068, -0.036, 0.044), V(0.040, 0.034, 0.036)), 0.040);
        k = smin(k, egg(m, V(0.084, -0.110, 0.0), V(0.026, 0.024, 0.026)), 0.050);
        k = smin(k, egg(m, V(0.016, -0.066, 0.046), V(0.040, 0.030, 0.022)), 0.045);
        // Brow ridge.
        smin(k, egg(m, V(0.090, 0.056, 0.036), V(0.030, 0.018, 0.042)), 0.030)
    }
    fn smile(&self, z: f32) -> f32 { -0.0770 + 9.0 * z * z }
    fn face(&self, m: V) -> f32 {
        let s = &self.p;
        let mut k = Self::bust(m);
        // Nose: bridge, tip, wings and nostrils.
        k = smin(k, limb(m, V(0.108, 0.018, 0.0), V(0.136, -0.024, 0.0), 0.012, 0.0155), 0.022);
        k = smin(k, ball(m, V(0.142, -0.027, 0.0), 0.0135), 0.010);
        k = smin(k, ball(m, V(0.128, -0.034, 0.0135), 0.0095), 0.008);
        k = smax(k, -egg(m, V(0.136, -0.0445, 0.0072), V(0.007, 0.0035, 0.0040)), 0.004);
        // Lips either side of the line of the mouth.
        let y = self.smile(m.2);
        let fade = step(0.043, 0.010, m.2);
        k = smin(k, egg(V(m.0, m.1 - y, m.2), V(0.108, 0.0075, 0.0), V(0.0165, 0.0085, 0.032)), 0.010);
        k = smin(k, egg(V(m.0, m.1 - y, m.2), V(0.106, -0.0100 - 0.022 * s.mouth, 0.0), V(0.0165, 0.0100, 0.026)), 0.010);
        let gap = 0.0011 + 0.0125 * s.mouth * fade;
        let cut = smax((m.1 - y + 0.011 * s.mouth).abs() - gap, smax(m.2 - 0.038, 0.072 - m.0, 0.004), 0.004);
        k = smax(k, -cut, 0.004);
        // Ears.
        let e = V(0.96 * (m.0 + 0.012) + 0.28 * (m.1 + 0.004), 0.96 * (m.1 + 0.004) - 0.28 * (m.0 + 0.012), m.2 - 0.112);
        let mut ear = egg(e, V(0.0, 0.0, 0.004), V(0.022, 0.036, 0.013));
        ear = smax(ear, -egg(e, V(0.004, 0.003, 0.016), V(0.013, 0.024, 0.009)), 0.006);
        ear = smin(ear, egg(e, V(0.013, -0.004, 0.006), V(0.006, 0.010, 0.006)), 0.004);
        k = smin(k, ear, 0.010);
        k = smin(k, ball(m, EYE, EYE_R + 0.004), 0.016);
        lids(k, m - EYE + V(0.0, 0.0025, 0.0), self.eye, 0.035, 0.0172 * s.open, 0.16)
    }
    /// The eye mask lies on the face and leaves the eyes free.
    fn mask(m: V) -> f32 {
        let base = smin(Self::bust(m), ball(m, EYE, EYE_R + 0.004), 0.030);
        let base = smin(base, limb(m, V(0.108, 0.018, 0.0), V(0.130, -0.012, 0.0), 0.012, 0.014), 0.022);
        let z = m.2;
        let mid = 0.013 + 0.10 * z;
        let tall = lerp(0.019, 0.037, step(0.0, 0.045, z)) * (1.0 - ((z - 0.045).max(0.0) / 0.082).powi(2)).max(0.012);
        let edge = ((m.1 - mid).abs() - tall) * 0.75;
        let (x, y) = (z - EYE.2, m.1 - EYE.1 + 0.002 - 0.16 * (z - EYE.2));
        let q = V(x / 0.0375, y / 0.0205, 0.0);
        let hole = (q.len() - 1.0) * 0.0205;
        smax(smax((base - 0.0035).abs() - 0.0035, edge, 0.004), smax(-hole, -m.0, 0.004), 0.004)
    }
    /// Where hair grows on the scalp, 0 to 1.
    fn scalp(m: V) -> f32 {
        // Over the forehead, down in front of the ear, round it, low at the back.
        let line = if m.0 > 0.022 { 0.108 - 0.040 * step(0.045, 0.100, m.2) } else { lerp(0.040, -0.058, step(0.010, -0.050, m.0)) };
        let side = step(0.034, 0.018, m.0) * step(-0.004, 0.008, m.0) * step(0.080, 0.095, m.2);
        step(line - 0.006, line + 0.016, m.1).max(side * step(-0.030, -0.015, m.1))
    }

    fn suit(&self, p: V) -> f32 {
        let s = &self.p;
        let (f, u) = self.spine();
        let q = |c: V| { let d = p - c; V(d.dot(f), d.dot(u), d.2) };
        let zero = V(0.0, 0.0, 0.0);
        let mut k = egg(q(s.chest), V(0.004, 0.010, 0.0), V(0.082, 0.120, 0.122));
        // Chest and shoulder blades.
        k = smin(k, egg(V(q(s.chest).0, q(s.chest).1, p.2.abs()), V(0.034, 0.030, 0.050), V(0.050, 0.050, 0.056)), 0.040);
        k = smin(k, egg(q(mix(s.hip, s.chest, 0.48)), zero, V(0.070, 0.105, 0.088)), 0.060);
        k = smin(k, egg(q(s.hip), V(-0.006, 0.0, 0.0), V(0.082, 0.078, 0.100)), 0.060);
        k = smin(k, limb(p, s.chest + u * 0.06, s.head - s.up * 0.11, 0.054, 0.042), 0.040);
        for a in &s.arms {
            let m = smin(limb(p, a.top, a.mid, 0.047, 0.036), limb(p, a.mid, mix(a.mid, a.low, 0.72), 0.036, 0.029), 0.018);
            k = smin(k, m, 0.034);
        }
        let mut legs = 9.0f32;
        for l in &s.legs {
            let calf = mix(l.mid, l.low, 0.32) - (l.paw - l.low).norm() * 0.012;
            let m = smin(limb(p, l.top, l.mid, 0.070, 0.047), limb(p, l.mid, l.low, 0.046, 0.033), 0.020);
            legs = legs.min(smin(m, ball(p, calf, 0.044), 0.030));
        }
        smin(k, legs, 0.034)
    }
    /// Folds where the cloth bends.
    pub(super) fn folds(&self, p: V) -> f32 {
        let s = &self.p;
        let mut o = 0.0;
        for l in s.legs.iter().chain(&s.arms) {
            let bend = 1.0 - (l.mid - l.top).norm().dot((l.low - l.mid).norm());
            let near = step(0.10, 0.02, (p - l.mid).len());
            let ax = (l.low - l.top).norm();
            o -= 0.0042 * near * (0.35 + bend.min(0.8)) * (1.0 - ((p - l.mid).dot(ax) * 135.0 + noise(p * 22.0) * 3.0).sin().abs()).powi(2);
        }
        let waist = step(0.10, 0.02, (p - mix(s.hip, s.chest, 0.42)).dot(self.spine().1).abs());
        o -= 0.0030 * waist * (1.0 - ((p.1 - p.0 * 0.4) * 95.0 + noise(p * 14.0) * 4.0).sin().abs()).powi(2);
        o - 0.0016 * (1.0 - (2.0 * noise(V(p.0 * 24.0, p.1 * 10.0, p.2 * 24.0)) - 1.0).abs()).powi(4)
    }

    fn glove(&self, p: V, a: &Leg) -> f32 {
        let far = (p - a.low).len() - 0.16;
        if far > 0.04 { return far; }
        let s = &self.p;
        let d = (a.paw - a.low).norm();
        let fore = (a.low - a.mid).norm();
        // The palm faces the body, or the viewer when he waves.
        let z = if a.hind { 1.0 } else { -1.0 };
        let side = if s.flat > 0.5 && a.hind { V(1.0, 0.0, 0.0) } else { V(0.0, 0.0, -z) };
        let palm = (side - d * side.dot(d)).norm();
        let w = palm.cross(d).norm() * if (palm.cross(d)).0 >= 0.0 || s.flat > 0.5 { 1.0 } else { -1.0 };
        let c = a.low + d * 0.034;
        let q = p - c;
        let mut k = block(V(q.dot(d), q.dot(w), q.dot(palm)), V(0.034, 0.030, 0.0165), 0.0155);
        let curl = lerp(1.05, 0.10, s.flat);
        for i in 0..4 {
            let y = (i as f32 - 1.5) * 0.0145;
            let long = [0.036, 0.042, 0.040, 0.031][i];
            let r = a.low + d * 0.064 + w * y;
            let j = r + (d * curl.cos().max(0.2) + palm * curl.sin() * 0.7 + w * (y * 5.0 * s.flat)).norm() * (long * 0.55);
            let e = j + (d * (curl * 1.9).cos() + palm * (curl * 1.9).sin() + w * (y * 5.0 * s.flat)).norm() * (long * 0.55);
            k = smin(k, smin(limb(p, r, j, 0.0098, 0.0092), limb(p, j, e, 0.0092, 0.0080), 0.004), 0.006);
        }
        let r = a.low + d * 0.022 + w * 0.024;
        let j = r + (d * 0.75 + w * 0.65 + palm * 0.35).norm() * 0.028;
        k = smin(k, limb(p, r, j, 0.0125, 0.0105), 0.010);
        k = smin(k, limb(p, j, j + (d * 0.95 + w * 0.25 + palm * 0.25 * (1.0 - s.flat)).norm() * 0.022, 0.0105, 0.0085), 0.005);
        // A wide cuff.
        let cuff = limb(p, a.low - fore * 0.048, a.low + fore * 0.004, 0.0385, 0.0300);
        let cuff = smax(cuff, (-(p - a.low + fore * 0.052).dot(fore)).max((p - a.low).dot(fore) - 0.010), 0.005);
        smin(k, cuff, 0.010)
    }
    pub(super) fn boot(&self, p: V, l: &Leg) -> (f32, u8) {
        let far = (p - l.low).len() - 0.20;
        if far > 0.04 { return (far, BOOT); }
        let toe = l.paw - l.low;
        let shin = (l.mid - l.low).norm();
        // The foot's own axes: along, up, across.
        let f = (toe + V(0.0, 0.030, 0.0)).norm();
        let across = V(-f.2, 0.0, f.0);
        let across = (across - f * across.dot(f)).norm();
        let up = across.cross(f);
        let up = if up.dot(shin) < 0.0 { -up } else { up };
        let q0 = p - l.low;
        let q = V(q0.dot(f), q0.dot(up), q0.dot(across));
        let mut k = limb(p, l.low + shin * 0.115, l.low, 0.049, 0.040);
        let mut foot = egg(q, V(0.075, -0.034, 0.0), V(0.066, 0.036, 0.044));
        foot = smin(foot, egg(q, V(-0.012, -0.030, 0.0), V(0.046, 0.042, 0.038)), 0.040);
        foot = smin(foot, limb(q, V(0.0, 0.0, 0.0), V(0.070, -0.026, 0.0), 0.036, 0.026), 0.030);
        k = smin(k, foot, 0.030);
        // The turned-down top.
        let h = q0.dot(shin);
        let top = smax(k - 0.0055, (h - 0.106).abs() - 0.018, 0.005);
        let k = smax(k, h - 0.122, 0.004).min(top);
        let k = smax(k, -0.058 - q.1, 0.005);
        let plan = egg(V(q.0, 0.0, q.2), V(0.050, 0.0, 0.0), V(0.098, 0.05, 0.046)).min(egg(V(q.0, 0.0, q.2), V(-0.018, 0.0, 0.0), V(0.044, 0.05, 0.040)));
        let sole = smax(plan, (q.1 + 0.063).abs() - 0.0085, 0.004);
        if sole < k { (sole, SOLE) } else { (k, BOOT) }
    }
    fn scarf(&self, p: V) -> f32 {
        let s = &self.p;
        let (f, u) = self.spine();
        let c = s.chest + u * 0.128 + f * 0.010;
        let q = p - c;
        let (x, y, z) = (q.dot(f), q.dot(u), q.2);
        // Two loose turns round the neck, lower in front.
        let ang = z.atan2(x);
        let r = V(x, 0.0, z).len();
        let turn = |off: f32, rad: f32, thick: f32, ph: f32| V(r - rad - 0.006 * (ang * 3.0 + ph).sin(), y - off + 0.020 * ang.cos() + 0.006 * (ang * 2.0 + ph).sin(), 0.0).len() - thick;
        let mut k = smin(turn(-0.004, 0.071, 0.026, 0.0), turn(0.024, 0.064, 0.023, 2.0), 0.008);
        let knot = s.scarf[0][0];
        if (p - knot).len() < 0.65 {
            for (i, e) in s.scarf.iter().enumerate() {
                for j in 0..KNOTS - 1 {
                    let w = 0.030 + 0.0022 * j as f32;
                    let d = (e[j + 1] - e[j]).norm();
                    // The cloth stands on edge in the wind and turns as it goes.
                    let n = V(0.0, 0.0, 1.0) * 0.9 + V(-d.1, d.0, 0.0) * (0.5 * (j as f32 * 0.9 + i as f32).sin());
                    k = smin(k, strip(p, e[j], e[j + 1], n, w, 0.0035), 0.010);
                }
                let (a, b) = (e[KNOTS - 2], e[KNOTS - 1]);
                let d = (b - a).norm();
                let w = d.cross(V(0.0, 0.0, 1.0)).norm();
                for t in 0..6 {
                    let o = (t as f32 - 2.5) * 0.0145;
                    k = k.min(limb(p, b + w * o, b + w * (o * 1.15) + d * 0.036, 0.0050, 0.0030));
                }
            }
        }
        k
    }
    /// The bag hangs at the near hip, behind the hand.
    fn bag(&self, p: V) -> (f32, V) {
        let s = &self.p;
        let c = s.hip + V(-0.050, -0.005, 0.146);
        let a = 0.10f32;
        let q = p - c;
        let q = V(q.0 * a.cos() + q.1 * a.sin(), q.1 * a.cos() - q.0 * a.sin(), q.2);
        (block(q, V(0.082, 0.062, 0.030), 0.016), q)
    }
    fn strap(&self, p: V) -> f32 {
        let s = &self.p;
        let (f, u) = self.spine();
        let c = mix(s.hip, s.chest, 0.62);
        // A plane from the near hip over the far shoulder; the band lies on the cloth there.
        let n = (u * 0.74 + V(0.0, 0.0, 1.0) * 0.82 + f * 0.02).norm();
        let off = (p - c).dot(n).abs() - 0.0135;
        let mut body = egg(V((p - s.chest).dot(f), (p - s.chest).dot(u), p.2), V(0.004, 0.010, 0.0), V(0.082, 0.120, 0.122));
        let q = p - s.chest;
        body = smin(body, egg(V(q.dot(f), q.dot(u), p.2.abs()), V(0.034, 0.030, 0.050), V(0.050, 0.050, 0.056)), 0.040);
        let h = p - mix(s.hip, s.chest, 0.48);
        body = smin(body, egg(V(h.dot(f), h.dot(u), h.2), V(0.0, 0.0, 0.0), V(0.070, 0.105, 0.088)), 0.060);
        let h = p - s.hip;
        body = smin(body, egg(V(h.dot(f), h.dot(u), h.2), V(-0.006, 0.0, 0.0), V(0.082, 0.078, 0.100)), 0.060);
        smax((body - 0.006).abs() - 0.0040, off, 0.003)
    }

    /// What the hair grows out of. The face itself lies over it everywhere else.
    fn locks(&self, p: V) -> f32 {
        let m = self.local(p);
        if m.len() > 0.32 { return (m.len() - 0.20) * HEAD; }
        let m = V(m.0, m.1, m.2.abs());
        // The hair has body: higher on top and in front.
        let high = 0.014 * step(0.105, 0.165, m.1);
        let k = Self::bust(m) + lerp(0.010, -0.002 - high, Self::scalp(m));
        smax(k, 0.075 - (m - V(0.095, -0.085, 0.0)).len(), 0.01) * HEAD * 0.85
    }

    fn cloth(&self, p: V) -> (f32, u8) {
        let s = &self.p;
        let mut out = (self.suit(p), SUIT);
        if out.0 < 0.03 { out.0 -= self.folds(p); }
        let mut put = |d: f32, id: u8| if d < out.0 { out = (d, id) };
        let (f, u) = self.spine();
        // Belt.
        let q = p - s.hip;
        let (x, y) = (q.dot(f), q.dot(u) - 0.052);
        if y.abs() < 0.08 {
            let ring = V(x / 0.083, q.2 / 0.101, 0.0).len();
            put(smax(((ring - 1.0) * 0.083).abs() - 0.0065, y.abs() - 0.0165, 0.004), BELT);
            put(block(V(x - 0.090, y, q.2), V(0.008, 0.022, 0.028), 0.006), BUCKLE);
        }
        for l in &s.legs { let (d, id) = self.boot(p, l); put(d, id); }
        for a in &s.arms { put(self.glove(p, a), GLOVE); }
        let (b, q) = self.bag(p);
        // The flap and its clasp.
        put(b, BAG);
        put(smax(b - 0.0045, smax(-0.010 - q.1 - 0.012 * (q.0 * 26.0).cos(), -q.2 - 0.02, 0.004), 0.004), BAG);
        put(block(q - V(0.0, -0.014, 0.036), V(0.011, 0.014, 0.006), 0.004), BUCKLE);
        put(self.strap(p), STRAP);
        out
    }
}

impl Animal for Commuter {
    fn view(&self) -> f32 { self.p.view }
    fn density(&self) -> f32 { 150.0 }
    fn skin(&self, p: V) -> f32 { self.locks(p).min(self.scarf(p)) }
    fn reach(&self, p: V) -> f32 {
        let m = self.local(p);
        if (m - V(-0.02, 0.07, 0.0)).len() < 0.27 { 0.10 } else { 0.022 }
    }
    fn solid(&self, p: V) -> f32 {
        let h = (p - self.p.head).len();
        let head = if h < 0.40 { let m = self.local(p); Self::bust(V(m.0, m.1, m.2.abs())) * HEAD - 0.004 } else { h - 0.24 };
        head.min(self.cloth(p).0).min(self.scarf(p))
    }

    fn bare(&self, p: V) -> (f32, u8) {
        let mut out = self.cloth(p);
        out.0 *= 0.85;
        let mut put = |d: f32, id: u8| if d < out.0 { out = (d, id) };
        let h = self.local(p);
        if h.len() > 0.34 {
            put((h.len() - 0.24) * HEAD, FACE);
            return out;
        }
        let m = V(h.0, h.1, h.2.abs());
        let k = 0.88 * HEAD;
        put(self.face(m) * k, FACE);
        put(ball(m, EYE, EYE_R) * k, EYEBALL);
        put(Self::mask(m) * k, MASK);
        // Brows above the mask.
        let b = limb(m, V(0.111, 0.0775, 0.019), V(0.097, 0.0865, 0.049), 0.0056, 0.0052).min(limb(m, V(0.097, 0.0865, 0.049), V(0.074, 0.0770, 0.076), 0.0052, 0.0020));
        put((b - 0.0022 * noise(V(p.0 * 90.0, p.1 * 90.0, p.2 * 330.0))) * k, BROW);
        if self.p.mouth > 0.05 {
            let y = self.smile(m.2);
            put(egg(m, V(0.066, -0.080, 0.0), V(0.034, 0.026, 0.036)) * k, INSIDE);
            put(smax(egg(m, V(0.072, y + 0.002, 0.0), V(0.034, 0.0105, 0.030)), y - 0.0065 - m.1, 0.002) * k, TEETH);
        }
        out
    }

    fn coat(&self, p: V, n: V) -> (f32, V, V) {
        if self.scarf(p) < self.locks(p) {
            // Wool: short soft strands over knitted ribs.
            let rib = 0.5 + 0.5 * ((p.1 * 0.6 + p.2 + p.0 * 0.5) * 330.0).sin();
            let c = mix(V(0.86, 0.68, 0.40), V(1.00, 0.88, 0.64), 0.35 + 0.65 * rib);
            let r = V(noise(p * 60.0) - 0.5, noise(p * 60.0 + V(9.0, 1.0, 4.0)) - 0.75, noise(p * 60.0 + V(3.0, 7.0, 2.0)) - 0.5);
            return (0.0110 + 0.0060 * rib, c, (r - n * r.dot(n)).norm());
        }
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        let on = Self::scalp(m);
        let top = step(0.070, 0.135, h.1);
        let front = step(0.0, 0.075, h.0) * top;
        // Short at the sides, long on top.
        let mut long = lerp(0.016, 0.044, top) + 0.016 * front;
        long *= on * (0.80 + 0.35 * noise(p * 16.0));
        let red = mix(V(0.175, 0.050, 0.017), V(0.330, 0.112, 0.038), noise(V(p.0 * 30.0, p.1 * 30.0, p.2 * 60.0)));
        let red = mix(red * 0.72, red, step(-0.02, 0.12, h.1));
        // Parted at one side and swept over, up at the front.
        let over = V(-0.55 + 0.30 * front, 0.10 + 0.75 * front, if h.2 > 0.045 { 0.75 } else { -0.85 });
        let down = V(-0.55, -0.85, 0.0);
        let c = self.world(mix(down, over, top));
        let lock = V(noise(p * 13.0) - 0.5, noise(p * 13.0 + V(9.0, 1.0, 4.0)) - 0.5, noise(p * 13.0 + V(3.0, 7.0, 2.0)) - 0.5);
        let c = c + lock * 0.55;
        (long.max(0.0012), red, (c - n * c.dot(n)).norm())
    }

    fn bump(&self, p: V, id: u8, n: V) -> V {
        let r = |k: f32| V(noise(p * k) - 0.5, noise(p * k + V(4.0, 4.0, 4.0)) - 0.5, noise(p * k + V(9.0, 1.0, 1.0)) - 0.5);
        let k = match id {
            FACE => r(230.0) * 0.05,
            SUIT => r(260.0) * 0.16,
            BAG | STRAP | BELT => r(150.0) * 0.20,
            BOOT | GLOVE => r(130.0) * 0.10,
            BROW => r(300.0) * 0.8,
            _ => return n,
        };
        (n + k).norm()
    }

    fn paint(&self, p: V, id: u8, l: &Lamp) -> V {
        let s = &self.p;
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        let hollow = self.hollow(p, l.n);
        let leather = |c: V, wear: f32| {
            let c = c * (0.86 + 0.28 * noise(p * 26.0)) * lerp(1.0, 0.8 + 0.4 * noise(p * 90.0), wear);
            c * l.dif * hollow.max(0.30) + l.sky * (l.fres * 0.30 + 0.012) + WHITE * (l.gloss(16) * 0.10 + l.window(0.22) * 0.05)
        };
        match id {
            EYEBALL => {
                let z = h.2.signum();
                let q = (h - V(EYE.0, EYE.1, EYE.2 * z)).norm();
                let look = V(1.0, 0.0, 0.05 * z).norm();
                let a = q.dot(look).clamp(-1.0, 1.0).acos();
                let fibres = 0.65 + 0.7 * noise(q * 34.0) * noise(q * 70.0 + V(3.0, 1.0, 2.0)).sqrt();
                let iris = mix(V(0.20, 0.27, 0.10), V(0.16, 0.30, 0.24), step(0.35, 0.62, a)) * fibres * 1.0;
                let lid = step(-0.027, 0.004, -(h.1 - EYE.1) + 0.020 * s.open) * 0.55 + 0.45;
                l.eye(a * 1.50, 0.50, iris, V(0.80, 0.78, 0.76), 0.10, lid)
            }
            FACE => {
                let light = V(0.80, 0.50, 0.365);
                let mut c = light * (0.96 + 0.08 * noise(p * 40.0));
                // Warmer cheeks, nose and ears, a few freckles, lips.
                let blush = step(0.060, 0.010, (m - V(0.095, -0.040, 0.058)).len()).max(0.7 * step(0.030, 0.008, (m - V(0.146, -0.027, 0.0)).len())).max(0.6 * step(0.098, 0.115, m.2));
                c = mix(c, V(0.80, 0.33, 0.24), 0.38 * blush);
                let spot = strand(V(h.0, h.1, h.2) * 72.0);
                let zone = step(0.050, 0.020, (V(0.0, (m.1 + 0.030) * 1.7, m.2 - 0.045)).len()) * step(0.05, 0.09, m.0);
                c = mix(c, V(0.46, 0.200, 0.095), 0.55 * zone * step(0.30, 0.14, spot.0) * step(0.45, 0.60, spot.1));
                let y = self.smile(m.2);
                let lip = step(0.017, 0.008, (m.1 - y + 0.002 + 0.011 * s.mouth).abs() - 0.010 * s.mouth) * step(0.040, 0.030, m.2) * step(0.080, 0.095, m.0);
                c = mix(c, V(0.66, 0.235, 0.200), 0.62 * lip);
                let line = step(0.0030, 0.0008, (m.1 - y).abs()) * step(0.045, 0.038, m.2) * step(0.072, 0.09, m.0) * step(0.3, 0.05, s.mouth);
                c = mix(c, V(0.24, 0.070, 0.055), 0.75 * line);
                let hole = step(0.0040, 0.0082, V((m.0 - 0.136) * 0.7, m.1 + 0.0430, m.2 - 0.0074).len());
                // Lashes along the upper lid.
                let e = m - EYE;
                let rim = step(0.0062, 0.0015, ((V(e.2 / 0.035, (e.1 + 0.0025 - 0.16 * e.2) / (0.0172 * s.open).max(0.003), 0.0).len() - 1.0) * (0.0172 * s.open).max(0.003)).abs()) * step(0.05, 0.08, m.0);
                c = mix(c, V(0.030, 0.014, 0.010), rim * if e.1 > -0.002 || s.open < 0.2 { 0.92 } else { 0.30 });
                // Stubble-free but not plastic: light goes a little way into skin.
                let sh = self.shadow(p + l.n * 0.02, l.key);
                let nl = l.n.dot(l.key);
                let w = |k: f32| ((nl + k) / (1.0 + k)).max(0.0) * lerp(sh, 1.0, k * 0.30);
                let lit = V(KEY.0 * w(0.42), KEY.1 * w(0.20), KEY.2 * w(0.13)) + mix(GROUND, SKY, 0.5 + 0.5 * l.n.1) * (0.95 * hollow.max(0.35));
                let rim = l.n.dot(l.rim).max(0.0).powi(2) * 0.30;
                (c * lit + V(0.9, 0.75, 0.65) * (rim * hollow * 0.5) + l.sky * (l.fres * 0.20) + WHITE * ((l.gloss(12) * 0.060 + l.gloss(50) * (0.05 + 0.16 * lip)) * sh)) * lerp(0.10, 1.0, hole)
            }
            MASK => {
                let c = V(0.012, 0.085, 0.082);
                c * l.dif * 1.05 * hollow.max(0.4) + l.sky * (l.fres * 0.45 + 0.016) + WHITE * (l.gloss(26) * 0.14 + l.window(0.2) * 0.06)
            }
            TEETH => V(0.88, 0.85, 0.79) * l.dif * 0.80 + l.sky * l.fres * 0.4,
            INSIDE => V(0.22, 0.045, 0.040) * l.dif * 0.8,
            BROW => V(0.125, 0.037, 0.013) * l.dif * 0.95 + V(0.20, 0.10, 0.05) * (l.gloss(8) * 0.12),
            SUIT => {
                let (f, u) = self.spine();
                let q = p - s.chest;
                let (x, y) = (q.dot(f), q.dot(u));
                let teal = V(0.020, 0.215, 0.205);
                let deep = V(0.010, 0.095, 0.093);
                // Darker panels at the sides, under the arms and down the legs.
                let leg = step(0.02, -0.03, (p - s.hip).dot(u) + 0.02);
                let body = step(0.17, 0.13, p.2.abs());
                let panel = step(0.070, 0.082, p.2.abs() - 0.10 * (y + 0.10).max(0.0)) * body * step(0.05, 0.0, y) * (1.0 - leg);
                let mut c = mix(teal, deep, panel.max(leg * 0.80));
                // Two gold arrows on the chest that point up.
                let v = y - 0.010 + 0.85 * p.2.abs();
                let arrow = |o: f32| step(0.0085, 0.0060, (v - o).abs());
                let mark = arrow(0.030).max(arrow(-0.002)) * step(0.052, 0.049, p.2.abs()) * step(0.01, 0.03, x);
                c = mix(c, V(0.80, 0.50, 0.085), mark);
                // Seams.
                let seam = step(0.0024, 0.0008, (p.2.abs() - 0.10 * (y + 0.10).max(0.0) - 0.076).abs()) * body * step(0.05, 0.0, y) * (1.0 - leg);
                c = c * (1.0 - 0.5 * seam);
                let weave = 0.86 + 0.28 * noise(p * 210.0);
                let soft = (1.0 + (-l.fres + 0.04)).min(1.0);
                c * l.dif * weave * hollow.max(0.28) * soft + c * V(0.9, 1.0, 1.05) * (l.n.dot(l.rim).max(0.0).powi(2) * 0.35 * hollow) + l.sky * (l.fres * 0.16) + WHITE * (l.gloss(7) * 0.030 * hollow)
            }
            BELT => leather(V(0.66, 0.40, 0.075), 0.3),
            BUCKLE => V(0.95, 0.62, 0.20) * (l.sky * 0.75 + l.dif * 0.24) + V(1.0, 0.9, 0.7) * (l.window(0.12) * 0.9),
            BOOT | GLOVE => leather(V(0.80, 0.70, 0.52), 0.25),
            SOLE => V(0.075, 0.045, 0.030) * l.dif + l.sky * l.fres * 0.1,
            BAG => leather(V(0.30, 0.125, 0.048), 0.8),
            STRAP => leather(V(0.170, 0.070, 0.030), 0.6),
            _ => V(0.2, 0.2, 0.2) * l.dif,
        }
    }
}

pub fn pose(what: &str, v: &[f32]) -> Commuter {
    let p = match what {
        "sit" => stand(v[0], v[1], v[2], None, v[4]),
        "wave" => stand(v[0], v[1], v[2], Some(v[3]), v[4]),
        "down" => between(&walk(0.0, false), &stand(0.75, 0.10, 1.0, None, 0.0), v[0]),
        _ => walk(v[0], what == "run"),
    };
    let e = 0.20f32;
    Commuter { p, eye: V(e.cos(), 0.02, e.sin()).norm() }
}
