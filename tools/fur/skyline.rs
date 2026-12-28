//! Skyline: runs up walls and swings on ropes of light.
use super::*;
use super::rig::*;
use super::moves::*;
use std::f32::consts::TAU;

const LAUNCHER: u8 = 30;
const BELT: u8 = 31;
const GLOW: u8 = 32;
const TRIM: u8 = 33;

const EMERALD: V = V(0.004, 0.235, 0.150);
const INK: V = V(0.004, 0.016, 0.021);
const SNOW: V = V(0.78, 0.82, 0.82);
const MINT: V = V(0.25, 1.75, 1.05);

pub struct Sky { r: Rig, locks: Vec<(V, V, f32, f32)>, near: Near }

/// A point as the viewer sees it: to the right, up, towards the viewer.
pub fn seen(x: f32, y: f32, near: f32) -> V { V(0.435 * x + 0.900 * near, y, -0.900 * x + 0.435 * near) }

/// A smooth rope through all these points, `n` pieces between each two.
pub fn rope(at: &[V], n: usize, r: &dyn Fn(f32) -> f32) -> Vec<Wire> {
    let g = |i: i32| at[i.clamp(0, at.len() as i32 - 1) as usize];
    let f = |k: usize| {
        let i = (k / n).min(at.len() - 2) as i32;
        let t = k as f32 / n as f32 - i as f32;
        let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2));
        (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t) + (b * 3.0 - a - c * 3.0 + d) * (t * t * t)) * 0.5
    };
    let all = n * (at.len() - 1);
    (0..all).map(|k| Wire { a: f(k), b: f(k + 1), ra: r(k as f32 / all as f32), rb: r((k + 1) as f32 / all as f32) }).collect()
}

/// The edge of a row of houses, cut sharp: how high it is at `x` (0 to 1).
fn roofs(x: f32, seed: i32) -> f32 { hash(x.floor() as i32, seed, 3) }

impl Sky {
    pub fn new(m: &Move) -> Self {
        let face = Face { skin: V(0.640, 0.345, 0.215), blush: V(0.78, 0.20, 0.13), lip: V(0.52, 0.150, 0.115), iris: V(0.06, 0.40, 0.20), mouth: 0.80, smirk: 0.08, jaw: 0.35, lean: 0.10, wide: 0.042, tall: 0.035, ..FAIR };
        let build = Build { shoulder: 0.190, arm: 0.94, leg: 0.98, waist: 0.94, ..MAN };
        let mut r = Rig::posed(build, face, 0.945, m);
        let fist = r.held(1, 0.0);
        let palm = r.held(0, 0.03);
        if m.on > 0.02 {
            // The rope: a curl of light over his head, through the fist, round the body and to the other hand.
            // It grows out of the fist, and waves run along it.
            let sway = |at: Vec<V>, from: f32| -> Vec<V> { let n = at.len() as f32 - 1.0; at.into_iter().enumerate().map(|(i, p)| { let f = i as f32 / n; p + seen(0.6, 1.0, 0.0) * (0.022 * ((f * 2.0 * from - m.t) * TAU).sin() * (f * std::f32::consts::PI).sin()) }).collect() };
            let up = rope(&sway(vec![seen(-0.335, 1.285, 0.0), seen(-0.375, 1.335, 0.0), seen(-0.425, 1.290, 0.0), seen(-0.375, 1.215, 0.0), seen(-0.280, 1.255, 0.0), seen(-0.245, 1.375, 0.0), seen(-0.04, 1.455, 0.0), seen(0.25, 1.41, 0.0), fist + seen(0.02, 0.11, 0.0), fist, fist + seen(0.03, -0.12, -0.02)], 1.0), 5, &|f| 0.0035 + 0.0065 * (f * 3.0).min(1.0));
            let round = rope(&sway(vec![fist + seen(0.03, -0.12, -0.02), seen(0.56, 0.80, -0.06), seen(0.40, 0.62, -0.28), seen(0.0, 0.58, -0.38), seen(-0.36, 0.47, -0.16), seen(-0.30, 0.34, 0.25), seen(0.06, 0.335, 0.40), seen(0.42, 0.46, 0.20), seen(0.36, 0.66, -0.22), seen(-0.05, 0.71, -0.36), seen(-0.45, 0.66, -0.10), palm], -1.0), 5, &|f| 0.0095 - 0.0030 * f);
            let n = ((1.0 - m.on) * up.len() as f32) as usize;
            r.wires.extend(&up[n..]);
            r.wires.extend(&round[..(m.on * round.len() as f32) as usize]);
        }
        r.core = V(1.5, 3.0, 2.3);
        // Deep enough to be seen on a white window too.
        r.halo = (V(0.005, 0.38, 0.24), 0.040, 55.0);
        r.torch = vec![(fist + seen(0.0, 0.02, 0.10), V(0.15, 1.7, 1.0) * m.on, 0.20), (palm, V(0.12, 1.5, 0.9) * m.on, 0.14)];
        let mut locks = vec![];
        // Thick short hair, swept up and to one side, as if he just landed.
        for i in 0..26 {
            let j = |k: i32| hash(i, k, 21) - 0.5;
            let row = i / 9;
            let f = (i % 9) as f32 / 8.0 * 2.0 - 1.0 + 0.12 * j(1);
            let x = [0.095, 0.020, -0.070][row as usize] - 0.03 * f * f;
            let z = 0.112 * f;
            let y = 0.055 + (0.0195 - 0.6 * x * x - 0.75 * z * z).max(0.0).sqrt() * 0.86;
            let a = V(x, y, z);
            let up = [0.075, 0.062, 0.040][row as usize] * (1.0 + 0.5 * j(2));
            let b = a + V(0.012 - 0.03 * row as f32 + 0.03 * j(3), up * 0.75, 0.020 + 0.035 * f + 0.03 * j(4));
            let c = b + V(-0.030 + 0.05 * j(5), up * 0.45 * (1.0 - 0.5 * f), 0.045 + 0.030 * f + 0.03 * j(6));
            locks.push((a, b, 0.026, 0.023));
            locks.push((b, c, 0.023, 0.003));
        }
        // A few strands that fall over the forehead.
        for (z, y, dz, dy, k) in [(-0.075f32, 0.118f32, 0.030f32, -0.022f32, 1.0f32), (-0.035, 0.134, 0.050, -0.030, 1.0), (0.010, 0.138, 0.052, -0.040, 1.0), (0.055, 0.128, 0.040, -0.052, 0.9), (-0.105, 0.080, -0.006, -0.040, 0.7), (0.100, 0.090, 0.016, -0.050, 0.8)] {
            let x = |y: f32, z: f32| { let (mut a, mut b) = (0.0f32, 0.3f32); for _ in 0..20 { let m = (a + b) * 0.5; if bust(V(m, y, z), 0.3) < 0.0 { a = m } else { b = m } } a };
            let a = V(x(y, z) - 0.012, y + 0.012, z);
            let b = V(x(y + dy * 0.4, z + dz * 0.5) + 0.016, y + dy * 0.3, z + dz * 0.5);
            let c = V(x(y + dy, z + dz) + 0.004, y + dy, z + dz);
            locks.push((a, b, 0.022 * k, 0.017 * k));
            locks.push((b, c, 0.017 * k, 0.002));
        }
        let near = Near::new(&locks);
        Sky { r, locks, near }
    }
    fn hair(&self, m: V) -> f32 {
        let a = V(m.0, m.1, m.2.abs());
        let mut k = smax(egg(m, V(-0.022, 0.056, 0.0), V(0.160, 0.146, 0.148)), -egg(m, V(0.150, -0.046, 0.0), V(0.150, 0.154, 0.180)), 0.02);
        k = smax(k, -0.075 - a.1 + 0.25 * (a.0 + 0.1).max(0.0), 0.01);
        if m.1 > -0.02 { for &i in self.near.at(m) { let (a, b, r, t) = self.locks[i as usize]; k = smin(k, limb(m, a, b, r, t), 0.010); } }
        k
    }
    fn mask_edge(m: V) -> f32 {
        let s = m.2.abs().atan2(m.0 + 0.02) * 0.15;
        poly(s, m.1, &[(-0.01, 0.026), (0.004, 0.026), (0.022, 0.043), (0.075, 0.057), (0.205, 0.096), (0.158, 0.018), (0.116, -0.048), (0.092, -0.044), (0.050, -0.054), (0.020, -0.030), (0.004, -0.004), (-0.01, -0.004)])
    }
    fn mask(&self, m: V) -> f32 {
        let b = self.r.bust(m) - 0.0070;
        if m.0 < -0.03 || b > 0.012 { return b.max(0.010); }
        self.r.hole(smax(b, Self::mask_edge(m) * 0.8, 0.005), V(m.0, m.1, m.2.abs()), 0.0015)
    }
    /// The emblem: five towers that make an arrow. x to the viewer's right, y up.
    fn sign(x: f32, y: f32) -> f32 {
        let (x, y) = (x * 0.86, y * 0.86);
        let a = x.abs();
        let n = (a / 0.0215 + 0.5).floor().min(2.0);
        let c = a - n * 0.0215;
        let top = 0.064 - 0.031 * n - if n == 0.0 { 1.3 * a } else { 0.5 * c };
        let low = -0.048 + 0.012 * n + 0.6 * a * 0.0;
        (c.abs() - 0.0082).max(y - top).max(low - y)
    }
    /// Suit colours: 0 emerald, 1 white, 2 ink, 3 light; and the distance to the nearest seam.
    fn cloth(&self, p: V) -> u8 {
        let (i, v, f) = self.r.place(p);
        let side = if i == 1 || i == 3 { 1.0 } else { -1.0 };
        match i {
            0 => {
                let q = self.r.torso_at(p);
                if v > 1.045 { return 2; }
                // The dark town in front, white down the sides and over the shoulders.
                const TOWN: [f32; 9] = [0.755, 0.800, 0.778, 0.835, 0.862, 0.812, 0.842, 0.775, 0.800];
                let n = (q.2 / 0.0215 + 4.5).clamp(0.0, 8.9);
                if v < 0.655 { return 0; }
                if v > 0.96 { return if q.2.abs() > 0.146 - 0.018 * (((v - 0.96) / 0.021).floor()) { 1 } else { 0 }; }
                let w = if v > 0.86 { 0.215 } else { (0.118 + 1.10 * (v - 0.775).abs()).min(0.215) };
                let d = f.abs() - w;
                if d > 0.0 && d < 0.010 { return 2; }
                if d > 0.0 { 1 } else if v < TOWN[n as usize] { 2 } else { 0 }
            }
            1 | 2 => {
                let e = 0.56 + 0.85 * f.abs();
                if v < e { 1 } else if v < e + 0.06 { 2 } else { 0 }
            }
            _ => {
                // White down the outside of the thigh.
                if v > 0.85 { return if v < 0.875 { 2 } else { 1 }; }
                let a = &self.r.legs[i - 3];
                let k = (v >= 1.0) as usize;
                let u = (a[k + 1] - a[k]).norm();
                let e = p - a[k];
                let e = (e - u * e.dot(u)).norm();
                let o = V(0.0, 0.30, 0.75 * side) + self.r.feet[i - 3] * 0.45;
                let g = e.dot((o - u * o.dot(u)).norm());
                let w = 0.05 + 1.05 * (v - 0.45).abs();
                if g > w { 1 } else if g > w - 0.10 { 2 } else { 0 }
            }
        }
    }
}

impl Costume for Sky {
    fn rig(&self) -> &Rig { &self.r }
    fn reach(&self) -> f32 { 0.020 }
    fn furry(&self, _p: V, m: V) -> (f32, u8) {
        if m.len() > 0.42 { return (m.len() - 0.34, 1); }
        let a = V(m.0, m.1, m.2.abs());
        let w = limb(a, self.r.front(0.071, 0.026), self.r.front(0.081, 0.064), 0.0062, 0.0055).min(limb(a, self.r.front(0.081, 0.064), self.r.front(0.069, 0.096), 0.0055, 0.0025));
        let h = self.hair(m);
        if w < h { (w, 3) } else { (h, 1) }
    }
    fn comb(&self, p: V, m: V, n: V, id: u8) -> (f32, V, V) {
        let flat = |c: V| (c - n * c.dot(n)).norm();
        let brown = V(0.150, 0.052, 0.020);
        if id == 3 { return (0.008, brown * 0.45, flat(self.r.world(V(0.0, 0.2, m.2.signum())))); }
        let (mut b, mut way) = (0.030f32, V(-0.8, -0.5, 0.2));
        for &i in self.near.at(m) { let (u, v, r, t) = self.locks[i as usize]; let d = limb(m, u, v, r, t); if d < b { b = d; way = v - u; } }
        (0.012, brown * (0.7 + 0.9 * noise(p * 45.0)), flat(self.r.world(way.norm()) * 1.4))
    }
    fn extra(&self, p: V, m: V, put: &mut dyn FnMut(f32, u8)) {
        let r = &self.r;
        if m.len() < 0.26 { put(self.mask(m), MASK); }
        let q = r.torso_at(p);
        let d = r.parts(p);
        if q.1 < 0.80 && q.1 > 0.55 {
            put(smax((d[0] - 0.005).abs() - 0.006, (q.1 - 0.668 + 0.10 * q.0).abs() - 0.017, 0.005), BELT);
            put(block(V(q.0 - 0.092, q.1 - 0.660, q.2), V(0.012, 0.024, 0.034), 0.006), TRIM);
            put(block(V(q.0 - 0.098, q.1 - 0.660, q.2), V(0.012, 0.012, 0.020), 0.004), GLOW);
        }
        for i in 0..2 {
            let a = &r.arms[i];
            if (p - (a[1] + a[2]) * 0.5).len() < 0.24 {
                put(r.cuff(p, i, 0.18, 0.98, 0.063, 0.043), GLOVE);
                put(r.cuff(p, i, 0.13, 0.21, 0.067, 0.066), GLOW);
                // The launcher on the back of the wrist.
                let u = (a[2] - a[1]).norm();
                let n = r.hands[i].1 * -1.0;
                let n = (n - u * n.dot(u)).norm();
                let w = u.cross(n);
                let e = p - (mix(a[1], a[2], 0.66) + n * 0.044);
                let e = V(e.dot(u), e.dot(n), e.dot(w));
                put(block(e, V(0.052, 0.017, 0.024), 0.007), LAUNCHER);
                put(limb(e, V(0.030, 0.006, 0.0), V(0.066, 0.006, 0.0), 0.011, 0.011), TRIM);
                put(limb(e, V(-0.030, 0.014, 0.0), V(0.018, 0.014, 0.0), 0.0065, 0.0065), GLOW);
            }
            let l = &r.legs[i];
            if (p - (l[1] + l[2]) * 0.5).len() < 0.26 {
                put(r.shin(p, i, 0.22, 0.99, 0.064, 0.047), BOOT);
                put(r.shin(p, i, 0.18, 0.26, 0.068, 0.067), GLOW);
            }
        }
    }
    fn suit(&self, p: V, body: f32) -> f32 {
        if body > 0.02 { return body; }
        let q = self.r.torso_at(p);
        // Flat, firm chest muscles under the armour of the suit.
        let body = if q.1 > 0.74 && q.1 < 1.06 { smin(body, egg(q, V(0.026, 0.905, 0.0), V(0.082, 0.120, 0.128)), 0.035) } else { body };
        if q.0 > 0.03 && (q.1 - 0.925).abs() < 0.08 && q.2.abs() < 0.07 { return body - 0.004 * step(0.002, -0.002, Self::sign(-q.2, q.1 - 0.925)); }
        body
    }
    fn color(&self, p: V, m: V, id: u8, s: &Shade) -> V {
        let r = &self.r;
        match id {
            SUIT => {
                let q = r.torso_at(p);
                if q.0 > 0.03 && q.2.abs() < 0.07 && (q.1 - 0.925).abs() < 0.08 {
                    let d = Self::sign(-q.2, q.1 - 0.925);
                    if d < 0.0 { return s.light(MINT); }
                }
                match self.cloth(p) { 0 => s.stretch(EMERALD), 1 => s.stretch(SNOW), 3 => s.light(MINT), _ => s.stretch(INK) }
            }
            GLOVE | BOOT => s.leather(INK * 1.3),
            SOLE => s.leather(V(0.55, 0.60, 0.60)),
            MASK => if Self::mask_edge(m) > -0.0055 && m.1 > 0.030 { s.light(MINT * 0.75) } else { s.enamel(INK * 1.5) },
            BELT => s.leather(INK),
            LAUNCHER => s.enamel(SNOW),
            TRIM => s.metal(V(0.45, 0.50, 0.52)),
            _ => s.light(MINT),
        }
    }
    fn bump(&self, p: V, id: u8, n: V) -> V {
        let r = |k: f32| V(noise(p * k) - 0.5, noise(p * k + V(4.0, 4.0, 4.0)) - 0.5, noise(p * k + V(9.0, 1.0, 1.0)) - 0.5);
        match id { GLOVE | BOOT | BELT => (n + r(130.0) * 0.10).norm(), _ => n }
    }
}

pub fn rest(yaw: f32) -> Move {
    let mut m = stand(yaw);
    m.wrist = [V(0.080, 0.690, 0.195), V(0.080, 0.690, -0.195)];
    m.roll = 0.03;
    m.tip = -0.03;
    m
}
pub fn power(t: f32) -> Move {
    let mut m = rest(0.30);
    let k = (t * TAU).sin();
    (m.nod, m.tip) = (0.04, -0.06);
    (m.by, m.twist, m.pitch, m.roll) = (seen(-0.02, -0.215 + 0.006 * k, 0.0), 0.16, -0.06, 0.20);
    m.wrist = [seen(-0.47, 0.80, 0.18), seen(0.52, 1.15 + 0.010 * k, 0.04)];
    m.elbow = [seen(-0.2, -1.0, -0.2), seen(1.0, -0.4, 0.2)];
    m.point = [seen(-0.75, 0.60, 0.25), seen(0.15, 1.0, 0.0)];
    m.palm = [seen(-0.65, -0.30, 0.75), seen(-0.4, 0.0, 1.0)];
    m.curl = [0.12, 1.45];
    m.ankle = [seen(-0.47, 0.105, -0.06), seen(0.33, 0.105, 0.10)];
    m.knee = [seen(-0.4, 1.0, 0.5), seen(1.0, 0.6, 0.5)];
    m.toe = [seen(-0.75, 0.0, 0.70), seen(0.85, 0.0, 0.55)];
    (m.on, m.t) = (1.0, t);
    m
}
pub fn going(t: f32, run: bool) -> Move { walk(t, run, 0.190) }
