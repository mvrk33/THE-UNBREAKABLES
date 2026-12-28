//! The eagle: white head, brown feathers, yellow beak and feet. Its power is flight.

use super::*;
use std::f32::consts::TAU;

/// Long feathers on each wing: first those of the arm, then those of the hand.
const ARM: usize = 11;
const HAND: usize = 9;

/// One wing: where its joints are, for the side towards +z.
#[derive(Clone, Copy)]
struct Wing {
    shoulder: V, elbow: V, wrist: V, tip: V,
    /// The way the feathers point at the elbow, the wrist and the tip, and their length.
    at: [V; 3], long: [f32; 3],
    /// The way its upper side faces, and how far each feather lies over the next one.
    face: V, apart: f32,
}

#[derive(Clone)]
struct Pose {
    chest: V, hip: V, head: V,
    fwd: V, up: V, side: V,
    legs: [Leg; 2],
    /// Where the tail starts, where it ends and how wide it fans.
    tail: (V, V, f32),
    wings: [Wing; 2],
    open: f32, mouth: f32, view: f32,
}

fn flip(v: V, z: f32) -> V { V(v.0, v.1, v.2 * z) }

/// Folded against a body that stands with its shoulders at `c`.
fn folded(c: V, z: f32) -> Wing {
    let f = |x, y, w| c + flip(V(x, y, w), z);
    let d = |x: f32, y: f32, w: f32| flip(V(x, y, w), z).norm();
    Wing { shoulder: f(-0.150, 0.010, 0.150), elbow: f(-0.120, 0.030, 0.222), wrist: f(0.085, 0.020, 0.240), tip: f(0.030, -0.060, 0.236), at: [d(-0.30, -0.95, -0.07), d(-0.42, -0.90, -0.07), d(-0.50, -0.86, -0.12)], long: [0.27, 0.36, 0.40], face: d(-0.10, 0.12, 1.0), apart: -0.0030 }
}

/// Spread. `lift` is the angle of the arm above level, `bend` that of the hand.
fn spread(c: V, z: f32, lift: f32, bend: f32, sweep: f32) -> Wing {
    let shoulder = c + flip(V(0.03, 0.06, 0.12), z);
    let along = |a: f32, x: f32| flip(V(x, a.sin(), a.cos()), z).norm();
    let elbow = shoulder + along(lift, -0.25) * 0.17;
    let wrist = elbow + along(lift, 0.35) * 0.21;
    let tip = wrist + along(bend, -0.25 - sweep) * 0.19;
    Wing { shoulder, elbow, wrist, tip, at: [flip(V(-1.0, -0.05, 0.05), z).norm(), (flip(V(-0.95, 0.0, 0.0), z) + along(bend, 0.0) * 0.30).norm(), (along(bend, -0.30 - sweep) + V(0.05, 0.0, 0.0)).norm()], long: [0.31, 0.36, 0.47], face: flip(V(0.0, along(lift, 0.0).2.abs(), -along(lift, 0.0).1), z).norm(), apart: 0.0030 }
}

fn wing_between(a: &Wing, b: &Wing, t: f32) -> Wing {
    let m = |x: V, y: V| mix(x, y, t);
    Wing { shoulder: m(a.shoulder, b.shoulder), elbow: m(a.elbow, b.elbow), wrist: m(a.wrist, b.wrist), tip: m(a.tip, b.tip), at: [m(a.at[0], b.at[0]).norm(), m(a.at[1], b.at[1]).norm(), m(a.at[2], b.at[2]).norm()], long: [lerp(a.long[0], b.long[0], t), lerp(a.long[1], b.long[1], t), lerp(a.long[2], b.long[2], t)], face: m(a.face, b.face).norm(), apart: lerp(a.apart, b.apart, t) }
}

/// Stands upright and looks; `wag` ruffles the wings a little.
fn stand(yaw: f32, pitch: f32, open: f32, wag: f32, mouth: f32) -> Pose {
    let chest = V(0.045, 0.645, 0.0);
    let hip = V(-0.060, 0.415, 0.0);
    let leg = |z: f32| Leg { top: hip + V(0.03, -0.06, z), mid: V(0.015, 0.250, z), low: V(0.010, 0.095, z), paw: V(0.020, 0.030, z * 1.05), hind: false };
    let (fwd, up, side) = turned(yaw, pitch, 0.12 * (yaw - 0.9));
    let c = chest + V(0.0, -0.01, 0.0);
    let wings = [1.0, -1.0].map(|z| wing_between(&folded(c, z), &spread(c, z, 0.2, 0.5, 0.0), wag.abs() * 0.6));
    Pose { chest, hip, head: V(0.105, 0.955, 0.0), fwd, up, side, legs: [leg(0.095), leg(-0.095)], tail: (V(-0.150, 0.360, 0.0), V(-0.330, 0.105, 0.0), 0.35), wings, open, mouth, view: 0.75 }
}

/// Struts along, rolling from side to side.
fn walk(t: f32) -> Pose {
    let mut p = stand(0.40, 0.0, 1.0, 0.0, 0.0);
    let sway = (t * TAU).sin();
    let bob = 0.012 * (t * 2.0 * TAU).cos();
    // The body leans forward and the head stays level, moving in two jerks a step.
    p.hip = V(-0.10, 0.440 + bob, 0.012 * sway);
    p.chest = V(0.070, 0.650 + bob, 0.020 * sway);
    let jerk = 0.030 * (t * 2.0 * TAU).sin();
    p.head = p.chest + V(0.115 + jerk, 0.300 - bob * 0.5, -0.006 * sway);
    (p.fwd, p.up, p.side) = turned(0.42, 0.0, 0.04 * sway);
    let leg = |z: f32, phase: f32| {
        let (dx, dy) = tread(t + phase, 0.60);
        let top = p.hip + V(0.04, -0.06, z);
        let paw = V(0.0 + dx * 0.22, 0.030 + dy * 0.085, z * 0.9);
        let low = paw + V(-0.010 - 0.035 * dy, 0.065, 0.0);
        Leg { top, mid: knee(top, low, 0.175, 0.170, 1.0), low, paw, hind: dy > 0.05 }
    };
    p.legs = [leg(0.090, 0.0), leg(-0.090, 0.5)];
    p.tail = (p.hip + V(-0.095, -0.050, 0.0), p.hip + V(-0.330, -0.230, 0.02 * sway), 0.35);
    p.wings = [1.0, -1.0].map(|z| folded(p.chest + V(-0.01, 0.0, 0.0), z));
    p.view = 0.42;
    p
}

/// One beat of the wings, 0 to 1, starting at the top.
fn fly(t: f32) -> Pose {
    let lift = 0.16 + 0.62 * (t * TAU).cos();
    // The hand follows the arm a little later and folds on the way up.
    let bend = 0.20 + 0.88 * (t * TAU - 0.75).cos();
    let up_stroke = (-(t * TAU).sin()).max(0.0);
    let bob = -0.035 * (t * TAU).cos();
    let hip = V(-0.155, 0.645 + bob, 0.0);
    let chest = V(0.085, 0.700 + bob, 0.0);
    let (fwd, up, side) = turned(0.36, -0.04, 0.0);
    let leg = |z: f32| Leg { top: hip + V(0.02, -0.06, z), mid: hip + V(-0.07, -0.165, z), low: hip + V(-0.20, -0.175, z), paw: hip + V(-0.265, -0.165, z), hind: true };
    let wings = [1.0, -1.0].map(|z| spread(chest + V(-0.02, 0.02, 0.0), z, lift, bend, 0.9 * up_stroke));
    Pose { chest, hip, head: V(0.335, 0.830 + bob * 0.4, 0.0), fwd, up, side, legs: [leg(0.075), leg(-0.075)], tail: (hip + V(-0.12, 0.0, 0.0), hip + V(-0.43, -0.09, 0.0), 1.2), wings, open: 1.0, mouth: 0.0, view: 0.55 }
}

fn between(a: &Pose, b: &Pose, t: f32) -> Pose {
    let mut p = a.clone();
    (p.chest, p.hip, p.head) = (mix(a.chest, b.chest, t), mix(a.hip, b.hip, t), mix(a.head, b.head, t));
    (p.fwd, p.up, p.side) = turning((a.fwd, a.up), (b.fwd, b.up), t);
    for i in 0..2 { p.legs[i] = a.legs[i].mix(&b.legs[i], t); p.wings[i] = wing_between(&a.wings[i], &b.wings[i], t); }
    p.tail = (mix(a.tail.0, b.tail.0, t), mix(a.tail.1, b.tail.1, t), lerp(a.tail.2, b.tail.2, t));
    (p.open, p.mouth, p.view) = (lerp(a.open, b.open, t), lerp(a.mouth, b.mouth, t), lerp(a.view, b.view, t));
    p
}

/// A flat feather: root, direction, across, through, length, width, number.
#[derive(Clone, Copy)]
struct Quill { root: V, dir: V, wide: V, thin: V, long: f32, half: f32, kind: u8, tone: f32 }

impl Quill {
    /// Distance, and the place on it: along 0..1 and across -1..1.
    fn at(&self, p: V) -> (f32, f32, f32) {
        let q = p - self.root;
        let (x, y) = (q.dot(self.dir), q.dot(self.wide));
        // It curves down a little towards its end.
        let u = (x / self.long).clamp(0.0, 1.0);
        let z = q.dot(self.thin) + 0.020 * u * u * self.long / 0.3;
        // Parallel sides and a round end.
        let end = self.long - self.half;
        let d = if x > end { V(x - end, y, 0.0).len() - self.half } else { y.abs() - self.half * (0.55 + 0.45 * (x / (self.long * 0.35)).clamp(0.0, 1.0)) };
        let d = d.max(-x);
        let flat = z.abs() - 0.0036 + 0.0030 * (y / self.half).powi(2).min(1.0);
        (smax(d, flat, 0.006), u, y / self.half)
    }
}

const EYE: V = V(0.092, 0.030, 0.092);
const EYE_R: f32 = 0.052;

pub struct Eagle { p: Pose, eye: V, quills: Vec<Quill>, balls: Vec<(V, f32, usize, usize)> }

impl Eagle {
    fn local(&self, p: V) -> V { let q = p - self.p.head; V(q.dot(self.p.fwd), q.dot(self.p.up), q.dot(self.p.side)) }
    fn world(&self, v: V) -> V { self.p.fwd * v.0 + self.p.up * v.1 + self.p.side * v.2 }

    fn dress(p: &Pose) -> (Vec<Quill>, Vec<(V, f32, usize, usize)>) {
        let (mut all, mut balls) = (vec![], vec![]);
        let mut group = |v: Vec<Quill>, all: &mut Vec<Quill>| {
            let mid = v.iter().fold(V(0.0, 0.0, 0.0), |s, q| s + q.root + q.dir * (q.long * 0.5)) * (1.0 / v.len() as f32);
            let far = v.iter().map(|q| (q.root - mid).len().max((q.root + q.dir * q.long - mid).len())).fold(0.0, f32::max) + 0.06;
            balls.push((mid, far, all.len(), all.len() + v.len()));
            all.extend(v);
        };
        for w in &p.wings {
            let mut out = 0.0f32;
            let mut long = vec![];
            for i in 0..ARM + HAND {
                let (a, b, u, d, l) = if i < ARM {
                    let u = i as f32 / ARM as f32;
                    (if i < 4 { w.shoulder } else { w.elbow }, if i < 4 { w.elbow } else { w.wrist }, if i < 4 { i as f32 / 4.0 } else { (i - 4) as f32 / (ARM - 4) as f32 }, mix(w.at[0], w.at[1], u), lerp(w.long[0], w.long[1], u))
                } else {
                    let u = (i - ARM) as f32 / (HAND - 1) as f32;
                    (w.wrist, w.tip, u, mix(w.at[1], w.at[2], u.powf(0.8)), lerp(w.long[1], w.long[2], (u * 1.6).min(1.0)) * (1.0 - 0.20 * step(0.65, 1.0, u)))
                };
                let dir = d.norm();
                let thin = (w.face - dir * w.face.dot(dir)).norm();
                let wide = thin.cross(dir).norm();
                out += w.apart;
                long.push(Quill { root: mix(a, b, u) + thin * (out - w.apart * 10.0), dir, wide, thin, long: l, half: if i < ARM { 0.037 } else { 0.032 }, kind: 1, tone: hash(i as i32, 5, 9) });
            }
            // Two rows of shorter feathers cover the roots.
            for (row, (share, half)) in [(0.52, 0.033), (0.30, 0.030)].into_iter().enumerate() {
                let v: Vec<Quill> = long.iter().step_by(1).map(|q| Quill { root: q.root + q.thin * (0.010 + 0.007 * row as f32) - q.dir * 0.012, long: q.long * share, half, kind: 2 + row as u8, tone: hash((q.tone * 999.0) as i32, row as i32, 3), ..*q }).collect();
                group(v, &mut all);
            }
            group(long, &mut all);
        }
        let (a, b, fan) = p.tail;
        let dir = (b - a).norm();
        let v: Vec<Quill> = (0..7).map(|i| {
            let k = i as f32 / 3.0 - 1.0;
            let d = (dir + V(0.0, 0.0, 1.0) * (k * 0.62 * fan)).norm();
            let thin = d.cross(V(0.0, 0.0, 1.0)).norm();
            let thin = if thin.1 < 0.0 { -thin } else { thin };
            Quill { root: a + V(0.0, 0.0, k * 0.055) + thin * (0.008 * (1.0 - k.abs())), dir: d, wide: d.cross(thin).norm(), thin, long: (b - a).len() * (1.0 - 0.10 * k * k), half: 0.040, kind: 4, tone: hash(i, 2, 2) }
        }).collect();
        group(v, &mut all);
        (all, balls)
    }

    fn feathers(&self, p: V) -> (f32, usize) {
        let mut best = (9.0f32, 0);
        for (c, r, a, b) in &self.balls {
            let d = (p - *c).len() - r;
            if d > 0.05 { if d < best.0 { best.0 = d; } continue; }
            for i in *a..*b {
                let d = self.quills[i].at(p).0;
                if d < best.0 { best = (d, i); }
            }
        }
        best
    }

    /// Body, head, trousers and the fleshy part of the wings.
    fn parts(&self, p: V) -> [f32; 4] {
        let s = &self.p;
        let mut d = [9.0f32; 4];
        d[0] = smin(egg(p, s.chest, V(0.180, 0.180, 0.175)), egg(p, s.hip, V(0.165, 0.155, 0.158)), 0.14);
        d[0] = smin(d[0], limb(p, s.chest, s.hip, 0.150, 0.130), 0.10);
        d[0] = smin(d[0], limb(p, s.hip, s.tail.0 + (s.tail.1 - s.tail.0) * 0.25, 0.10, 0.045), 0.08);
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        d[1] = limb(p, s.chest + V(0.02, 0.06, 0.0), s.head - s.up * 0.05 - s.fwd * 0.03, 0.140, 0.112);
        if h.len() < 0.55 {
            let mut k = egg(m, V(0.0, 0.015, 0.0), V(0.164, 0.148, 0.152));
            k = smin(k, egg(m, V(0.045, -0.045, 0.045), V(0.105, 0.075, 0.080)), 0.06);
            // The stern line above the eye, not too stern.
            k = smin(k, limb(m, V(0.020, 0.090, 0.114), V(0.142, 0.050, 0.060), 0.022, 0.020), 0.030);
            k = smin(k, ball(m, EYE, EYE_R + 0.005), 0.030);
            k = lids(k, m - EYE, self.eye, 0.046, 0.037 * s.open, 0.16);
            d[1] = smin(d[1], k, 0.09);
        } else {
            d[1] = d[1].min(h.len() - 0.30);
        }
        for l in &s.legs {
            let k = smin(limb(p, l.top, l.mid, 0.100, 0.062), limb(p, l.mid, mix(l.mid, l.low, 0.45), 0.060, 0.034), 0.04);
            d[2] = d[2].min(k);
        }
        for w in &s.wings {
            let k = smin(limb(p, w.shoulder, w.elbow, 0.044, 0.028), limb(p, w.elbow, w.wrist, 0.026, 0.022), 0.03);
            d[3] = d[3].min(smin(k, limb(p, w.wrist, w.tip, 0.020, 0.010), 0.02));
        }
        d
    }
    fn beak(&self, m: V) -> (f32, f32) {
        let mut b = limb(m, V(0.110, -0.012, 0.0), V(0.188, -0.014, 0.0), 0.052, 0.040);
        b = smin(b, limb(m, V(0.188, -0.014, 0.0), V(0.236, -0.040, 0.0), 0.038, 0.025), 0.02);
        b = smin(b, limb(m, V(0.236, -0.040, 0.0), V(0.246, -0.090, 0.0), 0.024, 0.005), 0.014);
        // Narrower than it is high, cut off below.
        let upper = smax(b, -(m.1 + 0.046 + step(0.215, 0.235, m.0) * 0.2), 0.008);
        let drop = 0.035 * self.p.mouth;
        let lower = limb(m, V(0.085, -0.050, 0.0), V(0.205, -0.058 - drop, 0.0), 0.034, 0.014);
        (upper, smax(lower, m.1 + 0.050 + drop * step(0.10, 0.20, m.0), 0.005))
    }
}

impl Animal for Eagle {
    fn view(&self) -> f32 { self.p.view }
    fn density(&self) -> f32 { 62.0 }
    fn reach(&self, _p: V) -> f32 { 0.085 }
    fn skin(&self, p: V) -> f32 {
        let d = self.parts(p);
        smin(smin(smin(d[0], d[1], 0.08), d[2], 0.05), d[3], 0.03)
    }
    fn solid(&self, p: V) -> f32 { self.skin(p).min(self.feathers(p).0) }

    /// 1 eye, 2 beak, 3 lower beak, 4 feet, 5 claws, 6 long feathers, 7 inside of the mouth.
    fn bare(&self, p: V) -> (f32, u8) {
        let mut out = (self.feathers(p).0 * 0.8, 6u8);
        let mut put = |d: f32, id: u8| if d < out.0 { out = (d, id) };
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        if h.len() < 0.5 {
            put(ball(m, EYE, EYE_R), 1);
            let (a, b) = self.beak(m);
            put(smax(a, -egg(m, V(0.176, 0.004, 0.036), V(0.012, 0.007, 0.010)), 0.004), 2);
            put(b, 3);
            if self.p.mouth > 0.1 { put(limb(m, V(0.09, -0.052, 0.0), V(0.185, -0.054, 0.0), 0.026, 0.010), 7); }
        } else {
            put(h.len() - 0.40, 0);
        }
        for l in &self.p.legs {
            let near = (p - l.paw).len() - 0.30;
            if near > 0.05 { put(near, 4); continue; }
            put(limb(p, l.mid, l.low, 0.026, 0.021), 4);
            put(limb(p, l.low, l.paw, 0.021, 0.026), 4);
            // Curled up in the air, flat on the ground.
            let curl = if l.hind { 0.6 } else { 0.0 };
            for (a, long) in [(-0.50f32, 0.105), (0.0, 0.120), (0.50, 0.105), (std::f32::consts::PI, 0.070)] {
                let d = V(a.cos(), 0.0, a.sin());
                let k = l.paw + d * (long * 0.55) + V(0.0, 0.016 - 0.03 * curl, 0.0);
                let e = l.paw + d * (long * (1.0 - 0.35 * curl)) + V(0.0, -0.010 - 0.07 * curl, 0.0);
                put(smin(limb(p, l.paw, k, 0.024, 0.019), limb(p, k, e, 0.019, 0.015), 0.012), 4);
                let c = e + d * 0.026 + V(0.0, 0.004, 0.0);
                put(limb(p, e + V(0.0, 0.004, 0.0), c, 0.012, 0.008).min(limb(p, c, c + d * 0.014 + V(0.0, -0.022, 0.0), 0.008, 0.002)), 5);
            }
        }
        out
    }

    fn coat(&self, p: V, n: V) -> (f32, V, V) {
        let d = self.parts(p);
        let mut w = d.map(|x| (-x.max(-0.05) * 45.0).exp());
        let sum: f32 = w.iter().sum();
        w.iter_mut().for_each(|x| *x /= sum);
        let s = &self.p;
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        let rough = noise(p * 15.0) - 0.5;
        let axis = (s.chest - s.hip).norm();
        // Small feathers lying over each other like tiles, each with a paler edge.
        let along = p.dot(axis) * 27.0;
        let round = (p.2.atan2((p - s.hip).dot(V(axis.1, -axis.0, 0.0)))) * 5.2;
        let row = along.floor();
        let col = round + 0.5 * (row.rem_euclid(2.0)) + 0.35 * rough;
        let (u, v) = (along - row, (col - col.floor() - 0.5) * 2.0);
        let edge = step(0.42, 0.12, u - 0.30 * v * v + 0.10 * rough);
        let own = hash(row as i32, col.floor() as i32, 3);
        let brown = mix(V(0.105, 0.050, 0.022), V(0.185, 0.095, 0.042), own);
        let body = mix(brown, V(0.40, 0.245, 0.125), 0.62 * edge);
        let white = mix(V(0.90, 0.87, 0.80), V(0.98, 0.97, 0.94), noise(p * 20.0));
        // White ends in a ragged line on the neck.
        let neck = (p - s.chest).dot((s.head - s.chest).norm()) / (s.head - s.chest).len();
        let k = step(0.44, 0.56, neck + rough * 0.22) * step(0.265, 0.205, limb(p, s.chest, s.head, 0.0, 0.0)) * (1.0 - w[3]);
        let near_eye = (m - EYE).len();
        let head = mix(white, V(0.10, 0.07, 0.04), step(0.066, 0.056, near_eye));
        let mut c = mix(body, head, k);
        c = mix(c, body * 0.9, w[2] * (1.0 - k));
        let mut long = lerp(0.044, 0.040, k) * (1.0 - w[3]) + 0.014 * w[3];
        long = lerp(long, 0.050, w[2] * (1.0 - k));
        long += 0.022 * k * step(-0.02, -0.12, h.0) + 0.018 * k * step(0.75, 0.50, neck);
        long *= lerp(0.10, 1.0, step(0.062, 0.100, near_eye)) * lerp(0.18, 1.0, step(0.055, 0.115, (m - V(0.150, -0.020, 0.0)).len()));
        long *= 0.85 + 0.30 * noise(p * 11.0);
        let back = self.world((h - V(0.24, 0.02, 0.0)).norm());
        let down = axis * -1.0 + V(-0.1, -0.15, 0.0);
        let comb = mix(down, back * 0.7 - (s.head - s.chest).norm() * 0.6, k) + V(0.0, -0.4, 0.0) * w[2];
        let curl = V(noise(p * 9.0) - 0.5, noise(p * 9.0 + V(9.0, 1.0, 4.0)) - 0.5, noise(p * 9.0 + V(3.0, 7.0, 2.0)) - 0.5);
        let c2 = comb + curl * 0.45;
        (long.max(0.002), c, (c2 - n * c2.dot(n)).norm())
    }

    fn paint(&self, p: V, id: u8, l: &Lamp) -> V {
        let h = self.local(p);
        match id {
            1 => {
                let side = h.2.signum();
                let q = (h - V(EYE.0, EYE.1, EYE.2 * side)).norm();
                let look = (V(self.eye.0, self.eye.1, self.eye.2 * side) * 0.55 + V(1.0, 0.0, 0.0) * 0.45).norm();
                let a = q.dot(look).clamp(-1.0, 1.0).acos();
                let iris = mix(V(0.78, 0.50, 0.075), V(0.62, 0.30, 0.030), step(0.55, 0.95, a)) * (0.72 + 0.4 * noise(q * 34.0));
                let lid = step(-0.044, 0.0, -(h.1 - EYE.1) + 0.030 * self.p.open) * 0.6 + 0.4;
                l.eye(a, 0.58, iris, V(0.30, 0.20, 0.10), 0.06, lid)
            }
            2 | 3 => {
                let c = mix(V(0.88, 0.50, 0.040), V(0.80, 0.56, 0.17), step(0.20, 0.25, h.0));
                let c = c * (0.88 + 0.2 * noise(V(p.0 * 60.0, p.1 * 60.0, p.2 * 60.0)));
                c * l.dif * 0.95 + c * V(0.5, 0.25, 0.1) * 0.10 + l.sky * l.fres * 0.45 + WHITE * (l.window(0.16) * 0.22)
            }
            4 => {
                let scales = 0.80 + 0.30 * step(0.2, 0.5, noise(p * 75.0));
                V(0.80, 0.47, 0.055) * l.dif * scales * self.hollow(p, l.n).max(0.35) + l.sky * l.fres * 0.25 + WHITE * (l.gloss(14) * 0.05)
            }
            5 => V(0.030, 0.026, 0.026) * l.dif + l.sky * l.fres * 0.5 + WHITE * (l.window(0.12) * 0.35),
            6 => {
                let q = &self.quills[self.feathers(p).1];
                let (_, u, v) = q.at(p);
                let dark = mix(V(0.060, 0.032, 0.018), V(0.105, 0.056, 0.028), q.tone);
                let mut c = match q.kind {
                    1 => mix(dark, V(0.030, 0.018, 0.012), step(0.45, 0.95, u)),
                    2 => mix(dark * 1.45, V(0.33, 0.20, 0.105), 0.75 * step(0.80, 0.97, u)),
                    3 => mix(dark * 1.75, V(0.40, 0.25, 0.130), 0.75 * step(0.74, 0.95, u)),
                    _ => V(0.92, 0.90, 0.85) * lerp(0.80, 1.0, q.tone),
                };
                // The shaft, the fine barbs slanting away from it, and a paler rim.
                let barbs = ((u * q.long * 300.0) - v.abs() * 9.0).sin() * 0.5 + 0.5;
                c = c * lerp(0.80, 1.18, barbs) * lerp(1.0, 0.72, step(0.25, 0.0, v.abs()) * 0.4);
                c = mix(c, mix(c, V(0.62, 0.50, 0.36), 0.75), step(0.10, 0.05, v.abs()) * step(0.98, 0.85, u));
                if q.kind != 4 { c = mix(c, V(0.34, 0.21, 0.115), 0.40 * step(0.80, 0.98, v.abs())); }
                let hollow = self.hollow(p, l.n).max(if q.kind == 4 { 0.75 } else { 0.30 });
                let through = (-l.n.dot(l.key)).max(0.0) * 0.35;
                c * (l.dif * hollow + V(1.0, 0.7, 0.4) * through) + l.sky * (l.fres * 0.10 + 0.010) + WHITE * (l.gloss(9) * 0.030 * hollow * lerp(0.5, 1.2, barbs))
            }
            _ => V(0.45, 0.10, 0.10) * l.dif,
        }
    }
}

pub fn pose(what: &str, v: &[f32]) -> Eagle {
    let p = match what {
        "sit" => stand(v[0], v[1], v[2], v[3], v[4]),
        "down" => between(&walk(0.0), &stand(0.75, 0.10, 1.0, 0.0, 0.0), v[0]),
        "run" => fly(v[0]),
        "power" => {
            // Standing with both wings wide open.
            let a = stand(0.62, 0.12, 1.0, 0.0, 0.0);
            let mut b = a.clone();
            let c = a.chest + V(-0.01, 0.02, 0.0);
            b.wings = [1.0, -1.0].map(|z| spread(c, z, 0.42, 0.95, 0.0));
            (b.fwd, b.up, b.side) = turned(0.55, 0.16, -0.03);
            (b.tail.2, b.mouth) = (0.9, 0.7);
            between(&a, &b, v[0])
        }
        _ => walk(v[0]),
    };
    let e = 0.74f32;
    let (quills, balls) = Eagle::dress(&p);
    Eagle { p, eye: V(e.cos(), 0.0, e.sin()).norm(), quills, balls }
}
