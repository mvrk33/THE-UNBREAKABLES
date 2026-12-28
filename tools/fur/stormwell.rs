//! Stormwell: thunder in one fist, the sea in the other.
use super::*;
use super::rig::*;
use super::moves::*;
use std::f32::consts::TAU;

const PLATE: u8 = 30;
const BELT: u8 = 31;
const GEM: u8 = 32;
const STRAP: u8 = 33;
const WATER: u8 = 60;

const NAVY: V = V(0.014, 0.050, 0.165);
const SEA: V = V(0.004, 0.230, 0.300);
const SILVER: V = V(0.74, 0.78, 0.84);

pub struct Storm { r: Rig, locks: Vec<(V, V, f32, f32)>, near: Near, orb: V,
    /// How large the ball of water is, how it turns, and the wind in the cape.
    wet: f32, spin: f32, air: (f32, f32) }
impl Storm {
    pub fn new(m: &Move) -> Self {
        let face = Face { skin: V(0.330, 0.150, 0.080), blush: V(0.56, 0.13, 0.09), lip: V(0.40, 0.095, 0.075), iris: V(0.05, 0.42, 0.80), mouth: 0.85, smirk: 0.12, jaw: 1.0, lean: 0.12, ..FAIR };
        let mut r = Rig::posed(GIANT, face, 0.93, m);
        let fist = r.held(0, 0.0);
        let orb = r.held(1, 0.115 * m.prop);
        if m.on > 0.02 {
            // New lightning with every picture.
            let n = (m.t * 8.0).round() as i32 * 5;
            for (k, to) in [(1, V(0.02, 1.47, 0.60)), (2, V(0.0, 1.20, 0.66)), (3, V(0.05, 1.49, 0.30)), (4, V(0.10, 1.06, 0.56))] {
                let j = |i: i32| (hash(k, n, i) - 0.5) * 0.10;
                let to = to + V(0.0, (j(5)).min(0.0), j(6));
                r.wires.extend(bolt(fist, mix(fist, to, m.on), 5, 0.030 * m.on, 0.0065, k + n));
            }
            r.wires.extend(bolt(r.arms[0][1], fist, 6, 0.066, 0.0050 * m.on, 9 + n));
        }
        r.core = V(1.7, 2.3, 3.0);
        r.halo = (V(0.01, 0.12, 0.85), 0.048, 75.0);
        r.torch = vec![(fist + V(0.12, 0.0, 0.0), V(0.35, 1.1, 2.6) * m.on, 0.30), (orb, V(0.05, 0.7, 1.2) * m.prop, 0.20)];
        let turn = gust(m, 0.24);
        let mut locks = vec![];
        // Long hair from a side parting, blown to one side like the cape; one lock is electric.
        for i in 0..22 {
            let f = i as f32 / 21.0 * 2.0 - 1.0;
            let j = |k: i32| hash(i, k, 5) - 0.5;
            let near = (1.0 - f * f).sqrt();
            let a = V(0.030 + 0.092 * near, 0.088 + 0.032 * near, 0.122 * f);
            let b = V(0.030 - 0.02 * j(1), 0.205 - 0.090 * f * f + 0.022 * j(2), 0.030 + 0.140 * f);
            let c = V(-0.110 + 0.05 * j(3), 0.080 + 0.05 * j(4), 0.050 + 0.150 * f);
            let d = V(-0.130 + 0.05 * j(5), -0.080 + 0.06 * j(6), 0.090 + 0.170 * f);
            let e = V(-0.120 + 0.06 * j(7), -0.190 + 0.09 * j(8), 0.190 + 0.180 * f + 0.05 * j(9));
            let [a, b, c, d, e] = [a, b, c, d, e].map(|p| blown(p, turn));
            for (x, y, r, t) in [(a, b, 0.015, 0.026), (b, c, 0.026, 0.028), (c, d, 0.028, 0.024), (d, e, 0.024, 0.003)] { locks.push((x, y, r, t)); }
        }
        let near = Near::new(&locks);
        Storm { r, locks, near, orb, wet: m.prop, spin: m.t * TAU, air: (0.16 * m.wind, 0.17 + 0.30 * m.back) }
    }
    fn beard(&self, m: V) -> f32 {
        let a = V(m.0, m.1, m.2.abs());
        let b = self.r.bust(m);
        // Along the jaw, round the mouth, a point at the chin.
        let edge = -0.060 - 0.42 * (a.0 - 0.055).max(0.0) + 0.9 * (0.02 - a.0).max(0.0);
        let k = smax(b - 0.0035, a.1 - edge, 0.012);
        let k = smax(k, -(V((m.1 + 0.100) / 0.030, m.2 / 0.050, 0.0).len() - 1.0) * 0.030, 0.006);
        let k = smin(k, limb(m, V(0.115, -0.150, 0.0), V(0.122, -0.198, 0.0), 0.026, 0.008), 0.02);
        let (x, y, z) = (self.r.front(-0.070, 0.0), self.r.front(-0.074, 0.030), self.r.front(-0.098, 0.058));
        let lip = limb(a, x + V(0.003, 0.0, 0.0), y + V(0.002, 0.0, 0.0), 0.0066, 0.0066).min(limb(a, y + V(0.002, 0.0, 0.0), z, 0.0066, 0.0080));
        smax(k.min(lip), -a.0 - 0.02, 0.01)
    }
    fn hair(&self, m: V) -> f32 {
        let mut k = smax(egg(m, V(-0.026, 0.055, 0.0), V(0.158, 0.146, 0.146)), -egg(m, V(0.150, -0.050, 0.0), V(0.150, 0.165, 0.180)), 0.02);
        for &j in self.near.at(m) { let (a, b, r, t) = self.locks[j as usize]; k = smin(k, limb(m, a, b, r, t), 0.004); }
        k
    }
    /// The emblem: a drop with a bolt through it. x to the viewer's right, y up.
    fn sign(x: f32, y: f32) -> (f32, f32) {
        let (x, y) = (x / 1.35, y / 1.35);
        let v = y + 0.012;
        let drop = if v > 0.0 { (x.abs() - 0.036 * (1.0 - v / 0.066).max(0.0).powf(0.8)).max(v - 0.060) } else { V(x, v, 0.0).len() - 0.036 };
        let b = poly(x, y, &[(0.012, 0.030), (-0.018, -0.012), (-0.002, -0.010), (-0.012, -0.042), (0.019, 0.001), (0.003, 0.0)]);
        (drop, b)
    }
}

impl Costume for Storm {
    fn rig(&self) -> &Rig { &self.r }
    fn reach(&self) -> f32 { 0.030 }
    fn furry(&self, _p: V, m: V) -> (f32, u8) {
        if m.len() > 0.46 { return (m.len() - 0.40, 1); }
        let (h, b) = (self.hair(m), self.beard(m));
        let a = V(m.0, m.1, m.2.abs());
        let w = limb(a, self.r.front(0.054, 0.022) , self.r.front(0.066, 0.066), 0.0060, 0.0055).min(limb(a, self.r.front(0.066, 0.066), self.r.front(0.050, 0.098), 0.0055, 0.0025));
        if w < h.min(b) { (w, 3) } else if b < h { (b, 2) } else { (h, 1) }
    }
    fn comb(&self, p: V, m: V, n: V, id: u8) -> (f32, V, V) {
        let flat = |c: V| (c - n * c.dot(n)).norm();
        let dark = V(0.020, 0.014, 0.016);
        match id {
            1 => {
                let (mut b, mut way, mut at) = (0.05f32, V(-1.0, 0.2, 0.0), 0);
                for &i in self.near.at(m) { let i = i as usize; let (u, v, r, t) = self.locks[i]; let d = limb(m, u, v, r, t); if d < b { b = d; way = v - u; at = i / 4; } }
                let c = if at == 12 || at == 13 { V(0.10, 0.62, 0.95) } else { dark * (0.8 + 1.4 * noise(p * 40.0)) };
                (0.012, c, flat(self.r.world(way.norm()) * 1.4))
            }
            2 => (0.011, dark * (0.9 + noise(p * 60.0)), flat(self.r.world(V(0.1, -1.0, m.2 * 2.0)))),
            _ => (0.008, dark, flat(self.r.world(V(0.0, 0.2, m.2.signum())))),
        }
    }
    fn extra(&self, p: V, _m: V, put: &mut dyn FnMut(f32, u8)) {
        let r = &self.r;
        put(r.cape(p, 0.88, 0.36, self.air.0, self.air.1).0, CAPE);
        let q = r.torso_at(p);
        // Broad belt.
        let d = r.parts(p);
        put(smax((d[0] - 0.007).abs() - 0.009, (q.1 - 0.672).abs() - 0.027, 0.006), BELT);
        put(drum(q - V(0.112, 0.672, 0.0), V(1.0, 0.0, 0.0), 0.044, 0.012, 0.006), PLATE);
        put(egg(q, V(0.122, 0.672, 0.0), V(0.014, 0.024, 0.024)), GEM);
        for i in 0..2 {
            let s = if i == 0 { 1.0 } else { -1.0 };
            // Three plates over each shoulder.
            let a = &r.arms[i];
            let u = (a[1] - a[0]).norm();
            let out = (r.t.2 * s + V(0.0, 0.9, 0.0) + u * 0.2).norm();
            for k in 0..3 {
                let f = k as f32;
                let c = a[0] + u * (0.034 * f - 0.006) + out * 0.006;
                let e = ball(p, c, 0.092 - 0.006 * f);
                let cut = 0.012 + 0.010 * f - (p - c).dot((out - u * 0.35 * f).norm());
                put(smax(smax(e, -e - 0.010, 0.004), cut, 0.008), PLATE);
            }
            // Bracers and shin plates.
            put(r.cuff(p, i, 0.30, 0.96, 0.050, 0.039), PLATE);
            put(r.shin(p, i, 0.10, 0.80, 0.066, 0.049), BOOT);
            put(r.shin(p, i, 0.02, 0.14, 0.068, 0.069), PLATE);
            // Silver bands and a gem on the boots.
            put(r.shin(p, i, 0.40, 0.47, 0.0615, 0.0600), PLATE);
            put(r.shin(p, i, 0.76, 0.84, 0.0535, 0.0520), PLATE);
            let l = &r.legs[i];
            put(egg(p, mix(l[1], l[2], 0.24) + r.feet[i] * 0.060, V(0.013, 0.020, 0.016)), GEM);
            // Clasps of the cape.
            put(drum(q - V(0.090, 1.030, 0.112 * s), V(0.85, 0.5, 0.0).norm(), 0.026, 0.010, 0.005), PLATE);
        }
        put(limb(q, V(0.094, 1.024, 0.100), V(0.108, 1.000, 0.0), 0.0065, 0.0065).min(limb(q, V(0.094, 1.024, -0.100), V(0.108, 1.000, 0.0), 0.0065, 0.0065)), STRAP);
    }
    fn suit(&self, p: V, body: f32) -> f32 {
        let q = self.r.torso_at(p);
        if q.0 > 0.0 && (q.1 - 0.905).abs() < 0.11 && q.2.abs() < 0.07 && body < 0.02 { let (d, _) = Self::sign(-q.2, q.1 - 0.905); return body - 0.0035 * step(0.003, -0.002, d); }
        body
    }
    fn color(&self, p: V, _m: V, id: u8, s: &Shade) -> V {
        let r = &self.r;
        let q = r.torso_at(p);
        match id {
            SUIT => {
                let (i, v, _) = r.place(p);
                if i == 1 || i == 2 { return self.arm(p, s); }
                if i > 2 { return s.stretch(NAVY * 0.62); }
                let (d, b) = Self::sign(-q.2, q.1 - 0.905);
                if q.0 > 0.0 && d < 0.0 { return if b < 0.0 { s.light(V(0.35, 1.25, 2.2)) } else { s.metal(SILVER) }; }
                // Scales of steel on the chest, seams of silver.
                let (y, z) = (q.1 / 0.030, q.2 / 0.034);
                let row = y.floor();
                let x = z + if row as i32 % 2 == 0 { 0.5 } else { 0.0 };
                let f = V((x - x.floor() - 0.5) * 1.05, (y - row) * 0.9, 0.0).len();
                let c = mix(NAVY * 1.5, NAVY * 0.45, step(0.42, 0.62, f));
                if v > 0.700 { mix(s.enamel(c), s.stretch(c), 0.35) } else { s.stretch(NAVY * 0.62) }
            }
            GLOVE => self.arm(p, s),
            BOOT => s.leather(V(0.030, 0.032, 0.045)),
            SOLE => s.leather(V(0.012, 0.012, 0.016)),
            CAPE => { let (_, side) = r.cape(p, 0.88, 0.36, self.air.0, self.air.1); s.cloth(if side > 0.0 { SEA * 0.6 } else { SEA }) }
            PLATE => s.metal(SILVER),
            BELT => s.leather(V(0.120, 0.055, 0.026)),
            GEM => s.light(V(0.10, 0.95, 1.7)),
            _ => s.metal(SILVER * 0.8),
        }
    }
    fn bump(&self, p: V, id: u8, n: V) -> V {
        let r = |k: f32| V(noise(p * k) - 0.5, noise(p * k + V(4.0, 4.0, 4.0)) - 0.5, noise(p * k + V(9.0, 1.0, 1.0)) - 0.5);
        match id { CAPE => (n + r(170.0) * 0.18).norm(), PLATE => (n + r(60.0) * 0.05).norm(), BOOT | BELT => (n + r(130.0) * 0.14).norm(), _ => n }
    }
    fn glass(&self, p: V) -> (f32, u8) {
        if self.wet < 0.05 { return (9.0, 0); }
        let q = (p - self.orb) * (1.0 / self.wet);
        if q.len() > 0.30 { return ((q.len() - 0.24) * self.wet, WATER); }
        // A ball of water with a wave that winds round it.
        let w = 0.006 * ((q.1 * 60.0 + q.2 * 30.0 + self.spin).sin() + (q.0 * 55.0 - q.1 * 20.0 - self.spin).sin());
        let mut k = q.len() - 0.082 + w;
        for j in 0..2 {
            let t = if j == 0 { V(0.35, 0.85, 0.40).norm() } else { V(-0.45, 0.80, 0.45).norm() };
            let y = q.dot(t);
            let e = q - t * y;
            let a = e.1.atan2(e.0 * 0.8 + e.2) + j as f32 * 2.0 - self.spin;
            let f = (a / TAU + 1.0).rem_euclid(1.0);
            k = smin(k, (V(e.len() - 0.122, y, 0.0).len() - 0.017 * (f * 1.25).min(1.0) * step(1.0, 0.85, f)) * 0.8, 0.008);
        }
        (k * 0.8 * self.wet, WATER)
    }
    fn bends(&self, _id: u8) -> f32 { 1.2 }
    fn clear(&self, p: V, _id: u8, l: &Lamp) -> (V, f32) {
        let q = p - self.orb;
        let edge = l.fres.min(1.0);
        let c = mix(V(0.0, 0.20, 0.80), V(0.05, 0.62, 1.25), 0.5 + 0.5 * l.n.1);
        let foam = step(0.70, 0.80, noise(q * 34.0));
        (c * (l.dif * 0.4 + V(0.45, 0.45, 0.45)) + l.sky * (edge * 0.8) + WHITE * (l.window(0.05) * 1.1 + foam * 0.8), 0.72 + 0.28 * edge + 0.3 * foam)
    }
}
impl Storm {
    /// Bare arms.
    fn arm(&self, _p: V, s: &Shade) -> V {
        let l = s.l;
        let c = self.r.face.skin;
        c * l.dif * lerp(0.35, 1.0, s.hollow) * 1.15 + WHITE * ((l.gloss(9) * 0.06 + l.gloss(34) * 0.10) * s.hollow) + V(0.5, 0.4, 0.35) * (s.edge.powi(3) * 0.18 * s.hollow)
    }
}

pub fn rest(yaw: f32) -> Move {
    let mut m = stand(yaw);
    // The sea in one hand.
    (m.wrist[1], m.elbow[1], m.point[1], m.palm[1], m.curl[1]) = (V(0.200, 0.840, -0.420), V(-0.5, -0.7, -0.6), V(0.75, 0.15, -0.55), V(0.0, 1.0, 0.0), 0.35);
    m.wrist[0] = V(0.095, 0.690, 0.235);
    m.ankle = [V(-0.02, 0.105, 0.175), V(0.03, 0.105, -0.165)];
    m.prop = 0.85;
    m
}
pub fn power(t: f32) -> Move {
    let mut m = rest(0.24);
    let k = (t * TAU).sin();
    (m.tip, m.nod, m.twist) = (0.06, 0.02, 0.10);
    (m.wrist[0], m.elbow[0], m.point[0], m.palm[0]) = (V(0.060, 1.330 + 0.008 * k, 0.420), V(-0.1, -0.3, 1.0), V(0.0, 1.0, 0.10), V(0.8, 0.0, -0.6));
    m.curl[0] = 1.45;
    (m.mouth, m.prop, m.on, m.t) = (0.25, 1.0, 1.0, t);
    m
}
pub fn going(t: f32, run: bool) -> Move { walk(t, run, 0.224) }
