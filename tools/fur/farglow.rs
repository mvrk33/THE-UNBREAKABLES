//! Farglow: watches over the night, and over tired eyes. Her look is light.
use super::*;
use super::rig::*;
use super::moves::*;
use std::f32::consts::TAU;

const HAIRC: V = V(0.034, 0.010, 0.050);
const COWL: u8 = 30;
const TRIM: u8 = 31;
const GLOW: u8 = 32;
const PLATE: u8 = 33;
const BELT: u8 = 34;
const MANTLE: u8 = 35;
const BEAM: u8 = 60;

const GRAPH: V = V(0.020, 0.016, 0.052);
const VIOLET: V = V(0.085, 0.042, 0.260);
const MAGENTA: V = V(0.520, 0.020, 0.300);
const MIDNIGHT: V = V(0.016, 0.010, 0.050);
const AMBER: V = V(2.2, 0.34, 0.012);
const CYAN: V = V(0.02, 0.85, 1.60);
const ICE: V = V(0.06, 1.00, 1.45);

pub struct Night { r: Rig, locks: Vec<(V, V, f32, f32, f32)>, beams: [(V, V, f32); 2],
    /// How strong the beams are, the time, the wind in the cape, and a ball round the hair.
    on: f32, t: f32, air: (f32, f32), ball: (V, f32),
    /// Pieces of the middle of the tail.
    tail: Vec<(V, V)>, near: Near }

impl Night {
    pub fn new(m: &Move) -> Self {
        let face = Face { skin: V(0.560, 0.285, 0.170), blush: V(0.80, 0.17, 0.16), lip: V(0.50, 0.055, 0.120), iris: V(0.95, 0.42, 0.03), mouth: 0.42, grin: 0.75, smirk: -0.10, neat: 1.0, jaw: -1.9, wide: 0.048, tall: 0.0345, lean: 0.16, ..FAIR };
        let mut r = Rig::posed(WOMAN, face, 0.925, m);
        // The beams: to the viewer's right and a little towards him.
        let way = V(0.808, 0.13, -0.59).norm();
        let l = V(way.dot(r.h.0), way.dot(r.h.1), way.dot(r.h.2));
        let look = [1.0f32, -1.0].map(|s| { let o = V(r.out.0, r.out.1, r.out.2 * s); (o * 0.70 + l * 0.30).norm() });
        r.gaze = [mix(r.gaze[0], look[0], m.on).norm(), mix(r.gaze[1], look[1], m.on).norm()];
        let beams = [1.0f32, -1.0].map(|s| { let i = (s < 0.0) as usize; let e = V(r.eye.0, r.eye.1, r.eye.2 * s) + r.gaze[i] * (EYE_R + 0.002); (r.head + r.world(e), way, if s < 0.0 { 0.895 } else { 0.855 }) });
        r.torch = vec![(beams[1].0 + way * 0.16 + V(0.0, -0.03, 0.0), V(2.2, 0.95, 0.15) * m.on, 0.12), (V(0.45, 1.25, -0.50), V(0.10, 0.9, 1.3) * m.on, 0.30)];
        let turn = gust(m, 0.02);
        // A high tail of hair that blows with the cape.
        let mut locks: Vec<(V, V, f32, f32, f32)> = vec![];
        for i in 0..9 {
            let j = |k: i32| hash(i, k, 23) - 0.5;
            let f = i as f32 / 8.0 * TAU;
            let (u, v) = (f.cos() * if i == 0 { 0.0 } else { 1.0 }, f.sin());
            let at = |c: V, w: f32, k: i32| c + V(0.5 * u * w + 0.012 * j(k), v * w + 0.012 * j(k + 1), 0.5 * u * w);
            let e = 0.5 + j(9);
            let p = [V(-0.105, 0.150, 0.0), at(V(-0.185, 0.225, 0.080), 0.038, 1), at(V(-0.225, 0.190, 0.190), 0.066, 3), at(V(-0.225, 0.070, 0.290), 0.064, 5), at(V(-0.210, -0.030, 0.360), 0.042, 7), at(V(-0.200, -0.070 - 0.02 * e, 0.440 + 0.05 * e), 0.020, 9), at(V(-0.190, -0.050, 0.500 + 0.05 * e), 0.012, 11)];
            let p = p.map(|p| blown(p, turn));
            let w = [0.018, 0.022, 0.024, 0.023, 0.018, 0.010, 0.002];
            // A smooth line through these points.
            let on = |x: f32| {
                let k = (x.floor() as usize).min(5);
                let t = x - k as f32;
                let g = |i: i32| p[i.clamp(0, 6) as usize];
                let (a, b, c, d) = (g(k as i32 - 1), g(k as i32), g(k as i32 + 1), g(k as i32 + 2));
                let v = (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t) + (b * 3.0 - a - c * 3.0 + d) * (t * t * t)) * 0.5;
                (v, lerp(w[k], w[k + 1], t) * 1.12)
            };
            for k in 0..10 { let (a, b) = (on(k as f32 * 0.6), on(k as f32 * 0.6 + 0.6)); locks.push((a.0, b.0, a.1, b.1, 0.0)); }
        }
        // A fringe swept to one side.
        for i in 0..6 {
            let f = i as f32 / 5.0;
            let a = V(0.075 - 0.030 * f, 0.182 + 0.004 * f, -0.050 + 0.030 * f);
            let b = V(0.146 - 0.035 * f, 0.150 + 0.014 * f, 0.020 + 0.045 * f);
            let c = V(0.110 - 0.050 * f, 0.112 + 0.012 * f, 0.098 + 0.034 * f);
            let d = V(0.020 - 0.050 * f, 0.085 + 0.012 * f, 0.162 + 0.012 * f);
            for (x, y, p, q) in [(a, b, 0.012, 0.018), (b, c, 0.018, 0.015), (c, d, 0.015, 0.003)] { locks.push((x, y, p, q, 9.0)); }
        }
        for i in 0..3 {
            let f = i as f32 / 2.0;
            let (a, b, c) = (V(0.080 - 0.03 * f, 0.182, -0.045), V(0.115 - 0.045 * f, 0.140 + 0.010 * f, -0.095 - 0.020 * f), V(0.040 - 0.045 * f, 0.075, -0.150 - 0.008 * f));
            for (x, y, p, q) in [(a, b, 0.012, 0.016), (b, c, 0.016, 0.003)] { locks.push((x, y, p, q, 9.0)); }
        }
        let mid = V(-0.10, 0.06, 0.0);
        let far = locks.iter().map(|l| (l.1 - mid).len() + l.3).fold(0.20f32, f32::max);
        let tail = vec![(V(-0.105, 0.150, 0.0), V(-0.185, 0.225, 0.080)), (V(-0.185, 0.225, 0.080), V(-0.225, 0.190, 0.190)), (V(-0.225, 0.190, 0.190), V(-0.225, 0.070, 0.290)), (V(-0.225, 0.070, 0.290), V(-0.210, -0.030, 0.360)), (V(-0.210, -0.030, 0.360), V(-0.190, -0.080, 0.480)), (V(-0.190, -0.080, 0.480), V(-0.190, -0.050, 0.560))].into_iter().map(|(a, b)| (blown(a, turn), blown(b, turn))).collect();
        let near = Near::new(&locks.iter().map(|l| (l.0, l.1, l.2, l.3)).collect::<Vec<_>>());
        Night { r, locks, beams, on: m.on, t: m.t, air: (m.wind, m.back), ball: (mid, far + 0.02), tail, near }
    }
    /// The emblem: an open eye with a crescent in it. x to the viewer's right, y up.
    fn sign(x: f32, y: f32) -> f32 {
        let l = |x: f32| (V(x, y + 0.040, 0.0).len() - 0.068).max(V(x, y - 0.040, 0.0).len() - 0.068);
        let almond = l(x).abs() - 0.0052;
        let moon = (V(x, y, 0.0).len() - 0.0190).max(0.0145 - V(x - 0.0090, y - 0.0050, 0.0).len());
        almond.min(moon)
    }
    /// How far down the cape hangs at a place across it, with points like flames.
    fn cape(&self, p: V) -> (f32, f32) {
        let r = &self.r;
        let q = r.torso_at(p);
        let (long, wind, back) = (0.97f32, 0.27 * self.air.0, 0.20 + 0.28 * self.air.1);
        let top = 1.035;
        let t = (top - q.1) / long;
        let c = t.clamp(0.0, 1.0);
        let half = lerp(r.build.shoulder * 1.0, 0.47, c.powf(0.75));
        let z = q.2 - wind * c.powf(1.5) - 0.025 * (c * 6.0).sin() * c;
        let s = (z / half).clamp(-1.3, 1.3);
        let fold = (s * 9.5 + c * 1.8 + 0.6).sin() * 0.040 * step(0.05, 0.8, c) + (s * 19.0 - c * 3.0).sin() * 0.008 * c;
        let x = -0.055 - 0.080 * step(0.0, 0.22, c) - back * c.powf(1.3) + 0.045 * s * s * (1.0 - c) - wind * 0.12 * c * s + fold;
        let u = (s + 1.0) * 2.5;
        let f = u - u.floor();
        let point = if f < 0.68 { f / 0.68 } else { (1.0 - f) / 0.32 };
        let hem = long * (0.86 + 0.13 * point.max(0.0).powf(1.3) - 0.16 * step(-0.2, 1.0, s));
        let k = smax((q.0 - x).abs() - 0.0075, smax(z.abs() - half, ((top - q.1 - hem * 0.5).abs() - hem * 0.5) * 0.75, 0.02), 0.007);
        (k * 0.55, x - q.0)
    }
    /// Raised plates on the suit: 0 is a gap, 1 a plate; and the line of light.
    fn plates(&self, p: V) -> (f32, bool) {
        let r = &self.r;
        let (i, v, a) = r.place(p);
        let gap = |d: f32| step(0.0015, 0.0055, d.abs());
        if i == 0 {
            let q = r.torso_at(p);
            let z = q.2.abs();
            if q.0 < -0.01 { return (0.0, false); }
            // An edge that runs from the armpits to a point below the breastbone.
            let e = q.1 - 0.838 - 0.42 * z;
            if e > 0.0 { let n = q.1 - 1.022 + 0.0 * z; return if n > 0.0 { (0.0, false) } else { (gap(e) * gap(n), e < 0.0085 && e > 0.0020) }; }
            let y = (q.1 - 0.700 - 0.35 * z) / 0.046;
            let row = (y - y.round()) * 0.046;
            return if q.1 < 0.700 { (0.0, false) } else if z < 0.046 { (gap(row) * gap(z) * gap(z - 0.046) * gap(e), false) } else { (gap(z - 0.046) * gap(e) * gap(z - 0.095), false) };
        }
        if i < 3 { return if v > 0.42 { (gap((v - 0.42) * 0.2), false) } else { (0.0, false) }; }
        // Thighs: a long panel on the outside.
        let s = if i == 3 { a } else { -a };
        let z = 0.36 * (0.17 - 0.10 * v - (s - 0.20).abs());
        if v < 1.0 && z > -0.006 { (gap(z.min(0.0)) .max(step(0.0, 0.003, z)), z.abs() < 0.0045) } else { (0.0, false) }
    }
    /// The lower edge of the cowl: below zero where it covers the face.
    fn edge(m: V) -> f32 {
        let z = m.2.abs();
        // Down over the nose in a point, up under the eyes, then down along the cheek to the jaw.
        let y = if z < 0.030 { lerp(-0.036, -0.030, z / 0.030) } else if z < 0.085 { lerp(-0.030, -0.052, (z - 0.030) / 0.055) } else { -0.052 - (z - 0.085) * 1.15 };
        (y - m.1) * 0.6
    }
}

impl Costume for Night {
    fn rig(&self) -> &Rig { &self.r }
    fn reach(&self) -> f32 { 0.022 }
    fn furry(&self, _p: V, m: V) -> (f32, u8) {
        let far = (m - self.ball.0).len() - self.ball.1;
        if far > 0.06 { return (far, 1); }
        // Swept back from the face to a high tail.
        let cap = smax(egg(m, V(-0.026, 0.055, 0.0), V(0.160, 0.148, 0.148)), -egg(m, V(0.170, -0.075, 0.0), V(0.150, 0.168, 0.172)), 0.02);
        let a = V(m.0, m.1, m.2.abs());
        let f = |y: f32, z: f32| self.r.front(y, z) + V(0.012, 0.0, 0.0);
        let w = limb(a, f(0.066, 0.028), f(0.085, 0.066), 0.0055, 0.0058).min(limb(a, f(0.085, 0.066), f(0.066, 0.102), 0.0058, 0.0020));
        // The tail as a whole first; its strands only from near by.
        let t = self.tail.iter().fold(9.0f32, |k, &(a, b)| k.min((m - a - (b - a) * ((m - a).dot(b - a) / (b - a).dot(b - a)).clamp(0.0, 1.0)).len())) - 0.110;
        let (from, cap) = if t > 0.045 { (90, cap.min(t)) } else { (0, cap) };
        let h = (self.near.at(m).iter().filter(|&&i| i >= from).fold(cap, |k, &i| { let (a, b, r, t, _) = self.locks[i as usize]; smin(k, limb(m, a, b, r, t), 0.003) }), 1);
        if w < h.0 { (w, 2) } else { h }
    }
    fn comb(&self, p: V, m: V, n: V, id: u8) -> (f32, V, V) {
        if id == 2 { let w = self.r.world(V(0.0, 0.2, m.2.signum())); return (0.006, HAIRC, (w - n * w.dot(n)).norm()); }
        let (mut at, mut b, mut way) = (0usize, 0.02f32, V(-0.128, 0.200, 0.0) - m);
        for &i in self.near.at(m) { let i = i as usize; let (u, v, r, t, k) = self.locks[i]; let d = limb(m, u, v, r, t); if d < b { b = d; way = v - u; at = if k > 8.0 { i / 3 + 40 } else { i / 10 }; } }
        let k = step(0.20, 0.44, m.2 + 0.06 * (noise(p * 30.0) - 0.5));
        let c = mix(HAIRC * (0.7 + 0.5 * noise(p * 40.0) + 1.1 * hash(at as i32, 3, 8)), V(0.62, 0.030, 0.36) * (0.75 + 0.7 * hash(at as i32, 5, 8)), k);
        let w = self.r.world(way.norm()) * 1.4;
        (0.012, c, (w - n * w.dot(n)).norm())
    }
    fn extra(&self, p: V, m: V, put: &mut dyn FnMut(f32, u8)) {
        let r = &self.r;
        put(self.cape(p).0, CAPE);
        // Half mask that sweeps back over the temples, with a crest.
        if m.len() < 0.36 {
            let a = V(m.0, m.1, m.2.abs());
            let b = r.bust(m);
            let z = a.2;
            let up = lerp(0.088, 0.066, step(0.0, 0.07, z)) + 0.55 * (z - 0.085).max(0.0) + 0.42 * (0.08 - m.0).max(0.0);
            let low = Self::edge(m) + 0.30 * (0.07 - m.0).max(0.0);
            let back = -0.055 - m.0;
            let k = smax(b - 0.0105, smax(low, (m.1 - up) * 0.7, 0.004).max(back), 0.005);
            put(r.hole(k, a, 0.0065), COWL);
            let k = smax(b - 0.0140, smax(low.abs() - 0.0018, m.1 - up, 0.002).max((m.1 - up).max(back)), 0.003);
            put(r.hole(k, a, 0.0100), GLOW);
            // The crest: a blade that grows from between the eyes and sweeps back over the hair.
            put(smax(poly(m.0, m.1, &[(0.176, 0.030), (0.182, 0.080), (0.172, 0.124), (0.136, 0.182), (0.082, 0.212), (0.090, 0.140), (0.120, 0.030)]), a.2 - 0.016 * step(0.216, 0.085, m.1) * step(0.025, 0.080, m.1) - 0.003, 0.005) * 0.9, TRIM);
            put(egg(m, V(0.172, 0.094, 0.0), V(0.013, 0.021, 0.0115)), GLOW);
            // The ring round the tail.
            put(ring(m - V(-0.128, 0.168, 0.012), V(-0.75, 0.55, 0.45).norm(), 0.036, 0.012), GLOW);
        } else { put(m.len() - 0.31, COWL); }
        let q = r.torso_at(p);
        let d = r.parts(p);
        // Collar and mantle over the shoulders, ending in points.
        let c = r.chest + V(-0.004, 0.052, 0.0);
        put(smax(drum(p - c, V(0.12, 1.0, 0.0).norm(), 0.064, 0.026, 0.006), 0.052 - V(p.0 - c.0, 0.0, p.2 - c.2).len(), 0.004), MANTLE);
        let z = q.2.abs();
        let body = smin(d[0], ball(p, r.arms[0][0] + V(0.0, 0.004, 0.0), 0.058).min(ball(p, r.arms[1][0] + V(0.0, 0.004, 0.0), 0.058)), 0.03);
        let low = 0.985 + 0.55 * (0.10 - z).max(0.0) - 0.35 * (z - 0.135).max(0.0) - 0.03 * step(0.02, -0.06, q.0);
        put(smax((body - 0.013).abs() - 0.007, low - q.1, 0.005), MANTLE);
        put(smax((body - 0.014).abs() - 0.0085, (q.1 - low - 0.002).abs() - 0.0055, 0.003), TRIM);
        put(drum(q - V(0.074, 1.028, 0.0), V(0.9, 0.42, 0.0).norm(), 0.021, 0.012, 0.004), GLOW);
        // Belt.
        put(smax((d[0] - 0.007).abs() - 0.008, (q.1 - 0.672 + 0.18 * z).abs() - 0.017, 0.005), BELT);
        put(egg(q, V(0.094, 0.670, 0.0), V(0.014, 0.022, 0.034)), GLOW);
        for i in 0..2 {
            // Gauntlets that flare towards the elbow.
            let (a, b) = (r.arms[i][1], r.arms[i][2]);
            if (p - (a + b) * 0.5).len() < 0.24 {
                put(r.cuff(p, i, 0.16, 0.94, 0.072, 0.046), PLATE);
                put(r.cuff(p, i, 0.10, 0.20, 0.077, 0.075), TRIM);
                put(r.cuff(p, i, 0.76, 0.84, 0.054, 0.052), GLOW);
            } else { put((p - (a + b) * 0.5).len() - 0.18, PLATE); }
            // Boots up to the knee, with a pointed top.
            let (a, b) = (r.legs[i][1], r.legs[i][2]);
            if (p - (a + b) * 0.5).len() < 0.27 {
                let x = (p - a).dot(r.feet[i]);
                let top = 0.10 - 1.5 * x.max(0.0);
                let k = r.shin(p, i, -0.25, 1.06, 0.069, 0.049);
                let t = (p - a).dot((b - a).norm()) / (b - a).len();
                put(smax(k, (top - t) * 0.17, 0.004), PLATE);
                put(smax(k - 0.004, (t - top - 0.035).abs() * 0.17 - 0.0065, 0.003), TRIM);
                put(smax(k - 0.003, ((t - 0.80).abs() - 0.030) * 0.20, 0.003), GLOW);
            } else { put((p - (a + b) * 0.5).len() - 0.20, PLATE); }
        }
    }
    fn suit(&self, p: V, body: f32) -> f32 {
        if body > 0.02 { return body - 0.0045; }
        body - 0.0045 * self.plates(p).0
    }
    fn color(&self, p: V, m: V, id: u8, s: &Shade) -> V {
        let r = &self.r;
        let q = r.torso_at(p);
        match id {
            SUIT => {
                if q.0 > 0.0 && Self::sign(-q.2, q.1 - 0.945) < 0.0 && q.1 > 0.88 && q.1 < 1.0 && q.2.abs() < 0.07 { return s.light(ICE); }
                let (k, glow) = self.plates(p);
                if glow { return s.light(ICE); }
                mix(s.stretch(GRAPH), mix(s.enamel(VIOLET), s.stretch(VIOLET), 0.92), k)
            }
            GLOVE => s.stretch(VIOLET * 1.25),
            BOOT => s.leather(GRAPH * 1.6),
            SOLE => s.leather(MAGENTA * 0.5),
            CAPE => { let (_, side) = self.cape(p); s.cloth(if side > 0.0 { MIDNIGHT * 1.6 } else { mix(V(0.150, 0.022, 0.300), V(0.560, 0.016, 0.250), step(0.95, 0.15, p.1 + 0.15 * (q.2 - 0.2))) }) }
            COWL => s.enamel(VIOLET * 0.55),
            MANTLE => s.enamel(MIDNIGHT * 1.8),
            TRIM => s.enamel(MAGENTA * 1.15),
            PLATE => mix(s.enamel(VIOLET * 0.8), s.stretch(VIOLET * 0.8), 0.5),
            BELT => s.metal(V(0.42, 0.36, 0.60)),
            GLOW => s.light(ICE),
            _ => { let _ = (m, TAU); s.metal(V(0.6, 0.6, 0.65)) }
        }
    }
    fn bump(&self, p: V, id: u8, n: V) -> V {
        let r = |k: f32| V(noise(p * k) - 0.5, noise(p * k + V(4.0, 4.0, 4.0)) - 0.5, noise(p * k + V(9.0, 1.0, 1.0)) - 0.5);
        match id { CAPE => (n + r(170.0) * 0.10).norm(), _ => n }
    }
    fn glass(&self, p: V) -> (f32, u8) {
        if self.on < 0.02 { return (9.0, 0); }
        let k = self.beams.iter().fold(9.0f32, |k, b| { let (d, rad, _) = Self::ray(b, p); k.min(d - rad) });
        (k * 0.8, BEAM)
    }
    fn clear(&self, _p: V, _id: u8, _l: &Lamp) -> (V, f32) { (WHITE, 0.0) }
    fn cloud(&self, p: V, _id: u8) -> (V, f32) {
        let (mut c, mut o) = (V(0.0, 0.0, 0.0), 0.0f32);
        for b in &self.beams {
            let (d, rad, t) = Self::ray(b, p);
            let k = 1.0 - d / rad;
            if k <= 0.0 { continue; }
            let core = step(0.45, 1.0, k);
            // The same strength all along the beam, though it grows wider.
            let w = (1.1 * step(0.0, 0.45, k) + 1.6 * core) * (0.045 / rad) * 24.0 * step(1.0, 0.70, t) * if b.2 > 0.87 { 1.5 - 0.5 * step(0.0, 0.16, t) } else { 0.04 + 0.96 * step(0.22, 0.34, t) };
            let tint = mix(mix(AMBER, V(1.7, 0.50, 0.80), step(0.18, 0.40, t)), CYAN, step(0.34, 0.60, t));
            // Waves of light run along it.
            let w = w * self.on * (1.0 + 0.30 * ((t * 2.0 - self.t) * TAU).sin());
            c = c + mix(tint, tint * 0.75 + V(0.75, 0.75, 0.75), core * step(0.9, 0.0, t)) * w;
            o += w;
        }
        (c * (1.0 / o.max(1e-6)), o)
    }
}
impl Night {
    /// Distance to the middle of a beam, its radius there, and how far along (0 to 1).
    fn ray(b: &(V, V, f32), p: V) -> (f32, f32, f32) {
        let t = ((p - b.0).dot(b.1) / b.2).clamp(0.0, 1.0);
        ((p - b.0 - b.1 * (t * b.2)).len(), lerp(0.028, 0.110, t.powf(0.85)), t)
    }
}

pub fn rest(yaw: f32) -> Move {
    let mut m = stand(yaw);
    (m.pitch, m.roll) = (-0.03, -0.03);
    (m.wrist[1], m.elbow[1], m.point[1], m.palm[1], m.curl[1]) = (V(0.055, 0.700, -0.185), V(-0.35, 0.1, -1.0), V(0.35, -0.75, 0.55), V(0.2, 0.3, 1.0), 1.40);
    hang(&mut m, 0);
    m.wrist[0] = V(0.060, 0.640, 0.290);
    m.curl[0] = 0.80;
    m.ankle = [V(-0.02, 0.105, 0.215), V(0.05, 0.105, -0.155)];
    m.knee = [V(1.0, 0.0, 0.35), V(1.0, 0.0, -0.3)];
    m.toe = [V(0.75, 0.0, 0.66), V(0.93, 0.0, -0.36)];
    m
}
pub fn power(t: f32) -> Move {
    let mut m = rest(0.02);
    (m.nod, m.tip, m.twist) = (0.04, -0.05, 0.02);
    let r = Rig::posed(WOMAN, FAIR, 1.0, &m);
    let at = r.head + r.world(V(0.075, 0.018, 0.158));
    let d = V(-0.12, 0.46, -0.88).norm();
    (m.wrist[0], m.elbow[0], m.point[0], m.palm[0], m.curl[0]) = (at - d * 0.128, V(0.1, -0.5, 1.0), d, V(0.35, -0.70, -0.55), 1.40);
    m.fingers[0] = [-1.28, -1.28, 0.0, 0.0];
    (m.on, m.t) = (1.0, t);
    m
}
pub fn going(t: f32, run: bool) -> Move { walk(t, run, 0.158) }
