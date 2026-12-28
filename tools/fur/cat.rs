//! The cat: a ginger tabby. Its power is a stretch to nearly twice its length.

use super::*;
use std::f32::consts::TAU;

const TAILS: usize = 7;

#[derive(Clone)]
struct Pose {
    chest: V, hip: V, head: V,
    fwd: V, up: V, side: V,
    legs: [Leg; 4],
    tail: [V; TAILS],
    open: f32, mouth: f32, view: f32,
}

const L1: f32 = 0.185;
const L2: f32 = 0.175;

fn walk(t: f32, run: bool) -> Pose {
    let (stride, lift, stance) = if run { (0.64, 0.15, 0.40) } else { (0.34, 0.075, 0.62) };
    let bob = if run { 0.050 * (t * TAU).sin() } else { 0.010 * (t * 2.0 * TAU).cos() };
    let pitch = if run { 0.12 * (t * TAU + 1.0).sin() } else { 0.0 };
    let chest = V(0.25, 0.485 + bob + pitch * 0.5, 0.0);
    let hip = V(-0.27, 0.495 + bob - pitch * 0.5, 0.0);
    let leg = |hind: bool, z: f32, phase: f32| {
        let (dx, dy) = tread(t + phase, stance);
        let top = if hind { hip + V(-0.03, -0.04, z) } else { chest + V(0.04, -0.06, z) };
        let paw = V(top.0 + if hind { -0.03 } else { 0.0 } + dx * stride, 0.040 + dy * lift, z * 0.85);
        let low = paw + if hind { V(-0.070 - 0.05 * dy, 0.125, 0.0) } else { V(-0.012 - 0.06 * dy, 0.085 - 0.02 * dy, 0.0) };
        Leg { top, mid: knee(top, low, L1, L2, if hind { 1.0 } else { -1.0 }), low, paw, hind }
    };
    let ph = if run { [0.0, 0.10, 0.52, 0.62] } else { [0.0, 0.5, 0.75, 0.25] };
    let legs = [leg(true, 0.095, ph[0]), leg(true, -0.095, ph[1]), leg(false, 0.085, ph[2]), leg(false, -0.085, ph[3])];
    let sway = (t * TAU).sin();
    let (fwd, up, side) = turned(0.42 + 0.03 * sway, if run { 0.04 } else { 0.0 } + 0.02 * (t * 2.0 * TAU).sin(), 0.03 * sway);
    let r = hip + V(-0.17, 0.07, 0.0);
    // Up with a hook at the end when it strolls, straight out behind when it runs.
    let mut tail = [r; TAILS];
    let mut a = if run { 2.55f32 } else { 2.45 };
    for i in 1..TAILS {
        let w = 0.030 * i as f32 * (t * TAU - i as f32 * 0.6).sin();
        a += if run { -0.13 + 0.05 * (t * TAU - i as f32).sin() } else { [0.0, -0.45, -0.35, -0.10, 0.25, 0.55, 0.60][i] };
        tail[i] = tail[i - 1] + V(a.cos() * 0.105, a.sin() * 0.105, w);
    }
    Pose { chest, hip, head: chest + V(0.235, 0.265 - bob * 0.4, 0.02), fwd, up, side, legs, tail, open: 1.0, mouth: 0.0, view: 0.42 }
}

fn sit(yaw: f32, pitch: f32, open: f32, wag: f32, mouth: f32) -> Pose {
    let chest = V(0.13, 0.52, 0.0);
    let hip = V(-0.15, 0.235, 0.0);
    let front = |z: f32| { let top = chest + V(0.045, -0.10, z); let paw = V(0.205, 0.040, z * 0.80); let low = paw + V(-0.010, 0.085, 0.0); Leg { top, mid: knee(top, low, L1, L2, -1.0), low, paw, hind: false } };
    let back = |z: f32| Leg { top: hip + V(0.02, 0.0, z), mid: V(0.10, 0.225, z * 1.5), low: V(-0.06, 0.055, z * 1.6), paw: V(0.10, 0.040, z * 1.7), hind: true };
    let (fwd, up, side) = turned(yaw, pitch, 0.10 * (yaw - 0.9));
    // The tail lies round the paws; only its tip moves.
    let tail = [V(-0.30, 0.075, 0.02), V(-0.335, 0.050, 0.13), V(-0.27, 0.043, 0.235), V(-0.15, 0.042, 0.285), V(-0.02, 0.042, 0.295), V(0.10, 0.045 + wag.abs() * 0.2, 0.275), V(0.205, 0.055 + wag.abs() * 0.7, 0.225)];
    Pose { chest, hip, head: V(0.205, 0.835, 0.02), fwd, up, side, legs: [back(0.095), back(-0.095), front(0.072), front(-0.072)], tail, open, mouth, view: 0.75 }
}

/// The long stretch: paws far out in front, chest down, hips up.
fn stretch() -> Pose {
    let chest = V(0.31, 0.225, 0.0);
    let hip = V(-0.50, 0.53, 0.0);
    let front = |z: f32| Leg { top: chest + V(0.05, -0.05, z), mid: V(0.53, 0.105, z * 1.05), low: V(0.71, 0.050, z), paw: V(0.80, 0.038, z), hind: false };
    let back = |z: f32| { let top = hip + V(-0.02, -0.04, z); let paw = V(-0.56, 0.040, z); let low = paw + V(-0.070, 0.125, 0.0); Leg { top, mid: knee(top, low, 0.20, 0.19, 1.0), low, paw, hind: true } };
    let (fwd, up, side) = turned(0.50, 0.22, 0.05);
    let tail = [V(-0.64, 0.61, 0.0), V(-0.70, 0.70, 0.01), V(-0.72, 0.81, 0.02), V(-0.70, 0.91, 0.03), V(-0.65, 1.00, 0.04), V(-0.58, 1.07, 0.04), V(-0.49, 1.09, 0.04)];
    Pose { chest, hip, head: V(0.505, 0.475, 0.03), fwd, up, side, legs: [back(0.10), back(-0.10), front(0.085), front(-0.085)], tail, open: 0.0, mouth: 0.0, view: 0.42 }
}

fn between(a: &Pose, b: &Pose, t: f32) -> Pose {
    let mut p = a.clone();
    (p.chest, p.hip, p.head) = (mix(a.chest, b.chest, t), mix(a.hip, b.hip, t), mix(a.head, b.head, t));
    (p.fwd, p.up, p.side) = turning((a.fwd, a.up), (b.fwd, b.up), t);
    for i in 0..4 { p.legs[i] = a.legs[i].mix(&b.legs[i], t); }
    for i in 0..TAILS { p.tail[i] = mix(a.tail[i], b.tail[i], t); }
    (p.open, p.mouth, p.view) = (lerp(a.open, b.open, t), lerp(a.mouth, b.mouth, t), lerp(a.view, b.view, t));
    p
}

const PARTS: usize = 6;
const TORSO: usize = 0;
const SKULL: usize = 1;
const MUZZLE: usize = 2;
const EAR: usize = 3;
const LEG: usize = 4;
const TAIL: usize = 5;
const EYE: V = V(0.122, 0.020, 0.090);
const EYE_R: f32 = 0.060;
const NOSE: V = V(0.236, -0.036, 0.0);

pub struct Cat { p: Pose, eye: V }

impl Cat {
    fn local(&self, p: V) -> V { let q = p - self.p.head; V(q.dot(self.p.fwd), q.dot(self.p.up), q.dot(self.p.side)) }
    fn world(&self, v: V) -> V { self.p.fwd * v.0 + self.p.up * v.1 + self.p.side * v.2 }
    /// A point in the axes of the ear: across, up, and out of its front.
    fn ear(m: V) -> V {
        let q = m - V(-0.012, 0.118, 0.112);
        let up = V(-0.10, 0.92, 0.38).norm();
        let front = V(0.86, -0.05, 0.50);
        let front = (front - up * front.dot(up)).norm();
        V(q.dot(up.cross(front)), q.dot(up), q.dot(front))
    }

    fn parts(&self, p: V) -> [f32; PARTS] {
        let s = &self.p;
        let mut d = [9.0; PARTS];
        let mid = (s.chest + s.hip) * 0.5;
        d[TORSO] = smin(egg(p, s.chest, V(0.165, 0.165, 0.135)), egg(p, s.hip, V(0.165, 0.155, 0.140)), 0.14);
        d[TORSO] = smin(d[TORSO], limb(p, s.chest, s.hip, 0.130, 0.125), 0.10);
        d[TORSO] = smin(d[TORSO], ball(p, mid + V(0.0, -0.02, 0.0), 0.138), 0.12);
        d[TORSO] = smin(d[TORSO], limb(p, s.chest + V(0.04, 0.05, 0.0), s.head - s.fwd * 0.06 - s.up * 0.06, 0.120, 0.108), 0.09);
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        if h.len() < 0.62 {
            let mut k = egg(m, V(-0.01, 0.025, 0.0), V(0.180, 0.166, 0.196));
            k = smin(k, egg(m, V(0.034, -0.050, 0.094), V(0.120, 0.098, 0.104)), 0.08);
            // The bridge of the nose.
            k = smin(k, limb(m, V(0.120, 0.070, 0.0), V(0.200, -0.014, 0.0), 0.050, 0.034), 0.06);
            k = smin(k, ball(m, EYE, EYE_R + 0.007), 0.050);
            d[SKULL] = lids(k, m - EYE, self.eye, 0.054, 0.044 * s.open, 0.24);
            let drop = 0.030 * s.mouth;
            let mut z = egg(m, V(0.180, -0.068, 0.034), V(0.062, 0.043, 0.047));
            z = smin(z, egg(m, V(0.196, -0.040, 0.0), V(0.040, 0.030, 0.028)), 0.03);
            let chin = egg(m, V(0.160, -0.108 - drop, 0.0), V(0.056, 0.032, 0.042));
            let split = smax((m.1 + 0.101 + drop * 0.5 - 0.7 * m.2 * m.2 - 0.32 * m.2).abs() - 0.0016 - drop * 0.5, 0.12 - m.0, 0.01);
            let cleft = smax(m.2 - 0.0022, smax(m.1 + 0.052, 0.17 - m.0, 0.01), 0.004);
            d[MUZZLE] = smax(smax(smin(z, chin, 0.012), -split, 0.010), -cleft, 0.010);
            // Ears: a triangle, hollow at the front.
            let q = Self::ear(m);
            let wide = 0.082 * (1.0 - (q.1 / 0.205).clamp(-0.4, 1.0)).powf(0.85) + 0.006;
            let bend = -0.030 + 0.050 * (1.0 - (q.0 / wide.max(0.02)).powi(2)).clamp(0.0, 1.0) * -0.55;
            let sheet = (q.2 - bend).abs() - 0.012;
            let edge = smax(q.0.abs() - wide, smax(-0.05 - q.1, q.1 - 0.196, 0.01), 0.02);
            d[EAR] = smax(sheet, edge, 0.016) * 0.72;
        } else {
            d[SKULL] = h.len() - 0.42;
        }
        for l in &s.legs {
            let k = if l.hind {
                let sit = l.mid.0 > l.top.0 + 0.05 && l.low.1 < 0.09;
                let (a, b) = if sit { (0.120, 0.095) } else { (0.108, 0.062) };
                let k = smin(limb(p, l.top, l.mid, a, b), limb(p, l.mid, l.low, b * 0.92, 0.036), 0.05);
                smin(k, limb(p, l.low, l.paw, 0.036, 0.038), 0.03)
            } else {
                let k = smin(limb(p, l.top, l.mid, 0.080, 0.055), limb(p, l.mid, l.low, 0.054, 0.042), 0.05);
                smin(k, limb(p, l.low, l.paw, 0.041, 0.042), 0.03)
            };
            let mut paw = egg(p, l.paw + V(0.022, 0.0, 0.0), V(0.064, 0.038, 0.051));
            for z in [-0.031, -0.011, 0.011, 0.031f32] {
                paw = smin(paw, ball(p, l.paw + V(0.070 - z.abs() * 0.5, -0.010, z), 0.021), 0.012);
            }
            d[LEG] = d[LEG].min(smin(k, paw, 0.028));
        }
        for i in 0..TAILS - 1 {
            d[TAIL] = smin(d[TAIL], limb(p, s.tail[i], s.tail[i + 1], 0.034 - i as f32 * 0.002, 0.032 - i as f32 * 0.002), 0.02);
        }
        d
    }
}

impl Animal for Cat {
    fn view(&self) -> f32 { self.p.view }
    fn density(&self) -> f32 { 98.0 }
    fn skin(&self, p: V) -> f32 {
        let d = self.parts(p);
        let head = smin(smin(d[SKULL], d[MUZZLE], 0.030), d[EAR], 0.030);
        let body = smin(smin(d[TORSO], d[LEG], 0.055), d[TAIL], 0.028);
        smin(body, head, 0.045)
    }

    /// 1 eye, 2 nose, 3 whiskers, 4 inside of the mouth.
    fn bare(&self, p: V) -> (f32, u8) {
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        let mut out = (9.0f32, 0u8);
        let mut put = |d: f32, id: u8| if d < out.0 { out = (d, id) };
        if h.len() < 0.62 {
            put(ball(m, EYE, EYE_R), 1);
            // A small soft triangle.
            let q = m - NOSE;
            let n = smin(egg(q, V(0.0, 0.004, 0.011), V(0.015, 0.012, 0.014)), egg(q, V(-0.003, -0.012, 0.0), V(0.014, 0.012, 0.009)), 0.014);
            put(smax(n, -egg(q, V(0.013, -0.004, 0.014), V(0.007, 0.004, 0.005)), 0.004), 2);
            for i in 0..4 {
                let i = i as f32;
                let a = V(0.200 - 0.012 * i, -0.058 - 0.010 * i, 0.052 + 0.006 * i);
                let b = a + V(-0.02 - 0.030 * i, 0.055 - 0.036 * i, 0.135);
                let c = b + V(-0.06, 0.012 - 0.026 * i, 0.085);
                put(limb(m, a, b, 0.0023, 0.0017).min(limb(m, b, c, 0.0017, 0.0008)), 3);
            }
            if self.p.mouth > 0.1 { put(egg(m, V(0.150, -0.094, 0.0), V(0.055, 0.024, 0.034)), 4); }
        } else {
            put(h.len() - 0.50, 0);
        }
        out
    }

    fn coat(&self, p: V, n: V) -> (f32, V, V) {
        let d = self.parts(p);
        let mut w = d.map(|x| (-x.max(-0.05) * 55.0).exp());
        let sum: f32 = w.iter().sum();
        w.iter_mut().for_each(|x| *x /= sum);
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        let ginger = V(0.62, 0.255, 0.060);
        let pale = V(0.72, 0.385, 0.140);
        let stripe = V(0.27, 0.075, 0.014);
        let cream = V(0.86, 0.73, 0.57);
        let rough = noise(p * 13.0) - 0.5;
        let s = &self.p;
        let axis = (s.chest - s.hip).norm();
        let along = (p - s.hip).dot(axis);
        let high = (p - s.hip - axis * along).dot(V(-axis.1, axis.0, 0.0));
        let front = step(0.09, 0.18, (p - s.chest).dot((axis + V(0.6, -0.1, 0.0)).norm()) + rough * 0.05);
        let belly = step(-0.05, -0.12, high + rough * 0.05);
        // Bands round the body that fade out towards the belly, and a dark back.
        let long = (s.chest - s.hip).len().max(0.2);
        let band = step(0.10, 0.62, (along / long * 25.0 + (rough + noise(p * 5.0) - 0.5) * 2.6 + high * 5.0).sin());
        let mut torso = mix(ginger, pale, step(0.06, -0.10, high));
        torso = mix(torso, stripe, 0.80 * band * step(-0.10, 0.02, high));
        torso = mix(torso, stripe, 0.55 * step(0.105, 0.150, high));
        torso = mix(torso, cream, front.max(belly) * 0.92);
        // Lines on the forehead and from the eyes across the cheeks.
        let brow = step(0.15, 0.6, (m.2 * 88.0 + 0.8).sin()) * step(0.065, 0.105, h.1) * step(0.13, 0.10, m.2);
        let cheek = step(0.25, 0.7, ((m.1 + m.0 * 0.35) * 70.0 + rough).sin()) * step(0.105, 0.145, m.2) * step(0.10, 0.03, h.1) * step(0.13, 0.05, h.0);
        let under = step(-0.045, -0.100, h.1 + rough * 0.03);
        let mut skull = mix(mix(ginger, stripe, 0.78 * brow.max(cheek)), cream, under);
        let near_eye = (m - EYE).len();
        skull = mix(skull, cream, 0.55 * step(0.088, 0.070, near_eye) * step(0.03, -0.02, h.1 - EYE.1));
        // Dark rims, and a dark line where closed lids meet.
        let shut = step(0.0085, 0.0030, (h.1 - EYE.1 + 0.010 + (m.2 - EYE.2) * 0.24 - 14.0 * (m.2 - EYE.2).powi(2)).abs()) * step(0.054, 0.044, (m.2 - EYE.2).abs()) * step(0.02, 0.06, h.0) * step(0.35, 0.05, s.open);
        skull = mix(skull, V(0.05, 0.018, 0.010), shut);
        skull = mix(V(0.06, 0.022, 0.012), skull, step(0.0610, 0.0690, near_eye - 0.004 * s.open));
        let muzzle = mix(cream, WHITE * 0.90, 0.5);
        let q = Self::ear(m);
        let inside = step(-0.03, 0.01, q.2 + 0.035) * step(0.066, 0.040, q.0.abs() + q.1.max(0.0) * 0.25) * step(-0.02, 0.03, q.1);
        let ear = mix(mix(ginger, stripe, 0.45 * step(0.10, 0.18, q.1)), V(0.80, 0.36, 0.30), inside);
        let rung = step(0.30, 0.75, (p.1 * 62.0 + rough * 2.0).sin()) * step(0.10, 0.16, p.1);
        let leg = mix(mix(mix(ginger, pale, 0.4), stripe, 0.62 * rung), cream, step(0.125, 0.075, p.1 + rough * 0.03));
        let mut at = (9.0f32, 0.0f32);
        for i in 0..TAILS - 1 {
            let ab = s.tail[i + 1] - s.tail[i];
            let t = ((p - s.tail[i]).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0);
            let k = (p - s.tail[i] - ab * t).len();
            if k < at.0 { at = (k, i as f32 + t); }
        }
        let ring = step(0.0, 0.5, (at.1 * 5.2 + rough).sin());
        let tail = mix(mix(ginger, stripe, 0.72 * ring), stripe, step(5.1, 5.6, at.1));
        let col = torso * w[0] + skull * w[1] + muzzle * w[2] + ear * w[3] + leg * w[4] + tail * w[5];
        let mut far = 0.046 * w[0] + 0.030 * w[1] + 0.012 * w[2] + lerp(0.016, 0.008, inside) * w[3] + 0.024 * w[4] + 0.046 * w[5];
        far += 0.026 * front * w[0] + 0.020 * w[1] * step(0.10, 0.16, m.2) * step(0.04, -0.04, h.1);
        far *= lerp(0.10, 1.0, step(0.064, 0.105, near_eye)) * lerp(0.12, 1.0, step(0.018, 0.055, (m - NOSE).len()));
        far *= step(-0.005, 0.06, p.1) * 0.75 + 0.25;
        far *= 0.84 + 0.32 * noise(p * 9.0 + V(5.0, 2.0, 8.0));
        let back = self.world((h - V(0.27, -0.02, 0.0)).norm());
        let i = (at.1 as usize).min(TAILS - 2);
        let run = (s.tail[i + 1] - s.tail[i]).norm();
        let comb = (axis * -0.95 + V(0.0, -0.45, 0.0)) * w[0] + back * (w[1] + w[2]) + (self.p.up - self.p.fwd * 0.1) * w[3] + V(-0.12, -1.0, 0.0) * w[4] + run * w[5];
        let curl = V(noise(p * 6.0) - 0.5, noise(p * 6.0 + V(9.0, 1.0, 4.0)) - 0.5, noise(p * 6.0 + V(3.0, 7.0, 2.0)) - 0.5);
        let c = comb + curl * 0.55;
        (far.max(0.002), col, (c - n * c.dot(n)).norm())
    }

    fn paint(&self, p: V, id: u8, l: &Lamp) -> V {
        let h = self.local(p);
        match id {
            1 => {
                let side = h.2.signum();
                let q = (h - V(EYE.0, EYE.1, EYE.2 * side)).norm();
                let look = (V(self.eye.0, self.eye.1, self.eye.2 * side) * 0.36 + V(1.0, 0.0, 0.0) * 0.66).norm();
                let a = q.dot(look).clamp(-1.0, 1.0).acos();
                // The pupil is an upright oval.
                let x = q.dot(V(-look.2, 0.0, look.0).norm());
                let slit = ((x / 0.38).powi(2) + (q.1 / 0.60).powi(2)).sqrt();
                let fibres = 0.62 + 0.45 * noise(q * 28.0) + 0.3 * noise(q * 64.0);
                let iris = mix(V(0.42, 0.40, 0.070), V(0.150, 0.250, 0.060), step(0.45, 0.95, a)) * fibres;
                let lid = step(-0.052, -0.006, -(h.1 - EYE.1) + 0.036 * self.p.open) * 0.6 + 0.4;
                l.eye(if a < 0.92 { if slit < 1.12 { slit * 0.5 } else { a.max(0.60) } } else { a }, 0.50, iris, V(0.50, 0.42, 0.36), 0.10, lid)
            }
            2 => V(0.72, 0.265, 0.235) * l.dif * 0.95 + l.sky * (l.fres * 0.3 + 0.01) + WHITE * (l.gloss(40) * 0.22),
            3 => V(0.88, 0.86, 0.82) * l.dif * 0.9 + l.sky * 0.15,
            _ => V(0.20, 0.045, 0.045) * l.dif,
        }
    }
}

pub fn pose(what: &str, v: &[f32]) -> Cat {
    let p = match what {
        "sit" => sit(v[0], v[1], v[2], v[3], v[4]),
        "down" => between(&walk(0.0, false), &sit(0.75, 0.10, 1.0, 0.0, 0.0), v[0]),
        "power" => between(&walk(0.0, false), &stretch(), v[0]),
        _ => walk(v[0], what == "run"),
    };
    let e = 0.66f32;
    Cat { p, eye: V(e.cos(), 0.04, e.sin()).norm() }
}
