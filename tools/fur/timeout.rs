//! Baron Timeout: the armoured lord of clocks. He sounds stern, but he only ever calls time for a break.
use super::*;
use super::rig::*;
use super::moves::*;
use std::f32::consts::{PI, TAU};

const PLATE: u8 = 30;
const BRASS: u8 = 31;
const HELM: u8 = 32;
const DIAL: u8 = 33;
const MAGIC: u8 = 34;
const COLLAR: u8 = 35;
const JOINT: u8 = 36;
const AURA: u8 = 60;

const PLUM: V = V(0.085, 0.010, 0.085);
const INK: V = V(0.016, 0.013, 0.024);
const GOLD: V = V(0.95, 0.52, 0.16);
const HOT: V = V(2.6, 0.45, 1.5);

pub struct Timeout { r: Rig, c: V, u: V, v: V, n: V,
    /// How large the clock is, the time on it, and the wind in the cape.
    size: f32, t: f32, air: (f32, f32) }

impl Timeout {
    pub fn new(m: &Move) -> Self {
        let face = Face { skin: V(0.640, 0.340, 0.220), lip: V(0.46, 0.120, 0.105), iris: V(0.42, 0.10, 0.36), mouth: 0.0, smirk: 0.22, jaw: 0.9, lean: 0.20, tall: 0.031, wide: 0.042, ..FAIR };
        let mut r = Rig::posed(GIANT, face, 0.96, m);
        // The clock of light hangs in front of the hand and looks at the viewer.
        let c = r.held(1, 0.02) + V(0.140, 0.100, -0.080);
        let n = V(r.view.sin(), 0.10, r.view.cos()).norm();
        let n = (n + V(0.10, 0.0, -0.45)).norm();
        let u = V(0.0, 1.0, 0.0);
        let u = (u - n * u.dot(n)).norm();
        r.torch = vec![(c, V(2.4, 0.35, 1.5) * m.on, 0.26)];
        Timeout { v: u.cross(n), r, c, u, n, size: m.on, t: m.t, air: (-0.10 * m.wind, 0.15 + 0.30 * m.back) }
    }
    /// The clock of light: a double ring, twelve marks, two hands.
    fn magic(&self, p: V) -> f32 {
        if self.size < 0.05 { return 9.0; }
        let q = (p - self.c) * (1.0 / self.size);
        let far = q.len() - 0.21;
        if far > 0.12 { return far * self.size; }
        let (x, y, z) = (q.dot(self.v), q.dot(self.u), q.dot(self.n));
        let r = (x * x + y * y).sqrt();
        let mut d = (V(r - 0.180, z, 0.0).len() - 0.0052).min(V(r - 0.146, z, 0.0).len() - 0.0028);
        let a = y.atan2(x) / TAU * 12.0;
        let i = a.round();
        let b = i / 12.0 * TAU;
        let (px, py) = (x * b.cos() + y * b.sin(), y * b.cos() - x * b.sin());
        let long = if (i as i32).rem_euclid(3) == 0 { 0.040 } else { 0.022 };
        d = d.min(limb(V(px, py, z), V(0.136, 0.0, 0.0), V(0.136 - long, 0.0, 0.0), 0.0042, 0.0042));
        let hand = |a: f32, l: f32, w: f32| limb(V(x, y, z), V(0.0, 0.0, 0.0), V(a.sin() * l, a.cos() * l, 0.0), w, w * 0.5);
        d.min(hand(-0.30 * PI, 0.085, 0.0080)).min(hand(0.10 * PI - self.t * TAU, 0.120, 0.0060)).min(V(x, y, z).len() - 0.012) * self.size
    }
    /// The helmet round the open face.
    fn helm(&self, m: V) -> (f32, f32) {
        let a = V(m.0, m.1, m.2.abs());
        let o = smin(egg(m, V(-0.018, 0.040, 0.0), V(0.184, 0.152, 0.166)), limb(a, V(0.0, -0.02, 0.112), V(0.045, -0.110, 0.090), 0.050, 0.030), 0.05);
        // The opening: a brow that dips to a point between the eyes, straight cheek plates.
        let top = 0.066 - 0.030 * (1.0 - (a.2 / 0.050)).max(0.0) + 0.10 * (a.2 - 0.05).max(0.0);
        let side = 0.104 - 0.10 * (-0.03 - m.1).max(0.0);
        let e = if m.0 > 0.0 { smax(m.1 - top, a.2 - side, 0.02) } else { 0.2 };
        (smax(smax(o, -o - 0.016, 0.004), -e, 0.006), smax(o.abs() * 0.9, e.abs(), 0.004))
    }
}

impl Costume for Timeout {
    fn rig(&self) -> &Rig { &self.r }
    fn reach(&self) -> f32 { 0.016 }
    fn furry(&self, _p: V, m: V) -> (f32, u8) {
        if m.len() > 0.30 { return (m.len() - 0.22, 1); }
        let a = V(m.0, m.1, m.2.abs());
        let r = &self.r;
        // Sharp brows, one of them raised; a pointed beard and a thin moustache.
        let up = if m.2 < 0.0 { 0.010 } else { 0.0 };
        let (b0, b1, b2) = (r.front(0.040 + up * 0.3, 0.020), r.front(0.056 + up, 0.066), r.front(0.050 + up, 0.098));
        let w = limb(a, b0, b1, 0.0072, 0.0066).min(limb(a, b1, b2, 0.0062, 0.0020));
        let b = r.bust(m);
        let chin = smax(b - 0.0030, V((m.1 + 0.150) / 0.036, m.2 / (0.012 + 0.030 * step(-0.115, -0.150, m.1)), 0.0).len() * 0.03 - 0.03, 0.005);
        let chin = smin(chin, limb(m, V(0.128, -0.150, 0.0), V(0.142, -0.205, 0.0), 0.019, 0.004), 0.012);
        let k = chin;
        if w < k { (w, 3) } else { (k, 2) }
    }
    fn comb(&self, p: V, m: V, n: V, id: u8) -> (f32, V, V) {
        let flat = |c: V| (c - n * c.dot(n)).norm();
        let c = V(0.022, 0.012, 0.018) * (0.8 + noise(p * 60.0));
        if id == 2 { (0.007, c, flat(self.r.world(V(0.2, if m.1 > -0.085 { 0.1 } else { -1.0 }, if m.1 > -0.085 { m.2.signum() } else { 0.0 })))) } else { (0.007, c, flat(self.r.world(V(0.0, 0.3, m.2.signum())))) }
    }
    fn extra(&self, p: V, m: V, put: &mut dyn FnMut(f32, u8)) {
        let r = &self.r;
        put(r.cape(p, 0.90, 0.40, self.air.0, self.air.1).0, CAPE);
        put(self.magic(p), MAGIC);
        let a = V(m.0, m.1, m.2.abs());
        if m.len() < 0.42 {
            let (h, e) = self.helm(m);
            put(h, HELM);
            put(e - 0.0065, BRASS);
            // A crown like the marks of a clock: the middle one is the tallest.
            let ang = m.2.atan2(m.0 + 0.016);
            for k in 0..3 {
                let t = k as f32 * 0.62;
                let l = [0.135, 0.100, 0.072][k];
                let d = V(t.cos(), 0.0, t.sin());
                let o = V(-0.016, 0.0, 0.0) + d * 0.166;
                let q = a - o - V(0.0, 0.098, 0.0);
                let (y, x) = (q.1, q.dot(V(-d.2, 0.0, d.0)));
                let f = (y / l).clamp(0.0, 1.0);
                put(smax(x.abs() - lerp(0.026, 0.002, f), smax((q.dot(d) + 0.03 * f).abs() - lerp(0.013, 0.004, f), (y - l * 0.5).abs() - l * 0.5, 0.006), 0.006) * 0.85, BRASS);
            }
            let _ = ang;
            let o = egg(m, V(-0.018, 0.040, 0.0), V(0.184, 0.152, 0.166));
            put(V(o - 0.002, m.1 - 0.098, 0.0).len() - 0.0105, BRASS);
        }
        let q = r.torso_at(p);
        let b = V(q.0, q.1, q.2.abs());
        // The high collar of the cape.
        let h = ((q.1 - 1.03) / 0.30).clamp(0.0, 1.0);
        let c = V(q.0 + 0.030, 0.0, q.2);
        let ang = c.2.atan2(c.0).abs();
        let rad = lerp(0.135, 0.255, h.powf(0.8));
        let top = 1.335 - 0.16 * (ang - 2.05).abs().powf(1.2);
        put(smax((c.len() - rad).abs() * 0.8 - 0.007, smax((1.30 + 0.35 * h - ang) * c.len(), smax(q.1 - top, 1.02 - q.1, 0.01), 0.02), 0.007) * 0.8, COLLAR);
        // Breastplate, stomach plates, belt.
        let d = r.parts(p);
        let low = 0.868 - 0.05 * (q.2.abs() / 0.10).min(1.5);
        put(smax((d[0] - 0.010).abs() - 0.010, smax(low - q.1, q.1 - 1.022 + 0.10 * (0.09 - q.2.abs()).max(0.0) / 0.09, 0.008), 0.006), PLATE);
        for k in 0..3 { let y = 0.838 - 0.046 * k as f32 - 0.03 * (q.2.abs() / 0.10).min(1.5); put(smax((d[0] - 0.004).abs() - 0.009, (q.1 - y).abs() - 0.0185, 0.007), PLATE); }
        put(smax((d[0] - 0.008).abs() - 0.009, (q.1 - 0.672).abs() - 0.024, 0.006), BRASS);
        // The clock on the chest.
        let o = V(0.121, 0.935, 0.0);
        let f = V(0.985, 0.17, 0.0).norm();
        put(drum(q - o, f, 0.064, 0.016, 0.006), BRASS);
        put(drum(q - o - f * 0.008, f, 0.053, 0.0125, 0.003), DIAL);
        put(drum(q - V(0.112, 0.672, 0.0), V(1.0, 0.0, 0.0), 0.036, 0.013, 0.006), BRASS);
        // Two flaps of cloth from the belt.
        for i in 0..2 {
            let s = if i == 0 { 1.0 } else { -1.0 };
            let a = &r.arms[i];
            let u = (a[1] - a[0]).norm();
            let out = (r.t.2 * s + V(0.0, 1.1, 0.0)).norm();
            // Shoulders that end in a point.
            let e = V((p - a[0]).dot(r.t.0) / 0.100, (p - a[0]).dot(out) / 0.098, (p - a[0]).dot(out.cross(r.t.0)) / 0.118).len();
            let e = (e - 1.0) * 0.098;
            let e = smin(e, limb(p, a[0] + out * 0.05 + r.t.2 * (0.03 * s), a[0] + out * 0.110 + r.t.2 * (0.085 * s), 0.040, 0.004), 0.030);
            let cut = 0.004 - (p - a[0]).dot(out);
            put(smax(e, cut, 0.008), PLATE);
            put(smax((e - 0.002).abs() - 0.006, cut.abs() - 0.011, 0.005), BRASS);
            put(smax(limb(p, a[0] + u * 0.10, a[1] - u * 0.03, 0.071, 0.060), (p - a[0] - u * 0.120).dot(u).abs() - 0.034, 0.008), PLATE);
            // Gauntlets with a flared edge.
            put(r.cuff(p, i, 0.12, 0.98, 0.066, 0.040), PLATE);
            put(r.cuff(p, i, 0.08, 0.18, 0.072, 0.069), BRASS);
            put(r.cuff(p, i, 0.90, 1.00, 0.045, 0.044), BRASS);
            // Thighs, knees, shins.
            let l = &r.legs[i];
            let k = (l[1] - l[0]).norm();
            put(smax((d[3 + i] - 0.005).abs() - 0.010, (p - l[0] - k * 0.150).dot(k).abs() - 0.066, 0.008), PLATE);
            put(ball(p, l[1] + r.feet[i] * 0.028, 0.048), BRASS);
            put(r.shin(p, i, 0.14, 0.92, 0.072, 0.050), PLATE);
            put(r.shin(p, i, 0.12, 0.20, 0.077, 0.073), BRASS);
            put(drum(b - V(0.086, 1.012, 0.100), V(0.85, 0.5, 0.0).norm(), 0.024, 0.010, 0.005), BRASS);
        }
    }
    fn color(&self, p: V, m: V, id: u8, s: &Shade) -> V {
        let r = &self.r;
        let q = r.torso_at(p);
        match id {
            SUIT => { let c = s.leather(INK * 1.3); c }
            HELM => { let _ = m; s.enamel(PLUM * 1.25) }
            PLATE => s.enamel(PLUM),
            BOOT => s.enamel(PLUM * 0.8),
            SOLE => s.leather(INK),
            GLOVE => s.leather(INK * 1.5),
            BRASS => s.metal(GOLD),
            CAPE => { let (_, side) = r.cape(p, 0.90, 0.40, self.air.0, self.air.1); s.cloth(if side > 0.0 { INK * 1.4 } else { V(0.420, 0.012, 0.075) }) }
            COLLAR => { let c = V(q.0 + 0.030, 0.0, q.2); let h = ((q.1 - 1.03) / 0.30).clamp(0.0, 1.0); s.cloth(if c.len() < lerp(0.135, 0.255, h.powf(0.8)) { V(0.420, 0.012, 0.075) } else { INK * 1.4 }) }
            MAGIC => HOT + V(0.6, 0.6, 0.6),
            DIAL => {
                let (y, x) = (q.1 - 0.935, -q.2);
                let rr = (x * x + y * y).sqrt();
                let h = x.atan2(y) / TAU * 12.0;
                let off = (h - h.round()).abs() / 12.0 * TAU * rr;
                let mark = step(0.0042, 0.0026, off) * step(0.036, 0.038, rr) * step(0.049, 0.047, rr);
                let hands = step(0.0050, 0.0032, seg(x, y, (0.0, 0.0), (-0.022, 0.018))).max(step(0.0042, 0.0026, seg(x, y, (0.0, 0.0), (0.012, 0.034))));
                mix(s.enamel(V(0.88, 0.80, 0.64)), s.light(V(1.9, 0.20, 0.95)), mark.max(hands))
            }
            _ => s.leather(INK),
        }
    }
    fn bump(&self, p: V, id: u8, n: V) -> V {
        let r = |k: f32| V(noise(p * k) - 0.5, noise(p * k + V(4.0, 4.0, 4.0)) - 0.5, noise(p * k + V(9.0, 1.0, 1.0)) - 0.5);
        match id { CAPE | COLLAR => (n + r(170.0) * 0.18).norm(), BRASS => (n + r(70.0) * 0.06).norm(), _ => n }
    }
    fn glass(&self, p: V) -> (f32, u8) { ((self.magic(p) - 0.040) * 0.9, AURA) }
    fn clear(&self, _p: V, _id: u8, _l: &Lamp) -> (V, f32) { (WHITE, 0.0) }
    fn cloud(&self, p: V, _id: u8) -> (V, f32) { let k = (1.0 - self.magic(p).max(0.0) / 0.040).max(0.0); (V(1.0, 0.04, 0.55), 32.0 * k * k) }
}

pub fn rest(yaw: f32) -> Move {
    let mut m = stand(yaw);
    // One fist on the belt, the other arm ready.
    (m.wrist[0], m.elbow[0], m.point[0], m.palm[0]) = (V(0.120, 0.740, 0.290), V(-0.6, 0.0, 1.0), V(0.55, -0.45, -0.45), V(-0.3, -0.5, -0.6));
    hang(&mut m, 1);
    m.wrist[1] = V(0.090, 0.640, -0.390);
    m.twist -= 0.14;
    m.ankle = [V(0.03, 0.105, 0.170), V(-0.03, 0.105, -0.165)];
    m.knee[1] = V(1.0, 0.0, -0.3);
    m.toe = [V(0.86, 0.0, 0.50), V(0.84, 0.0, -0.54)];
    m
}
pub fn power(t: f32) -> Move {
    let mut m = rest(0.26);
    (m.nod, m.tip, m.twist) = (-0.03, -0.04, -0.12);
    (m.wrist[1], m.elbow[1], m.point[1], m.palm[1], m.curl[1]) = (V(0.260, 0.985 + 0.008 * (t * TAU).sin(), -0.400), V(-0.3, -0.8, -0.7), V(0.55, 0.65, -0.50), V(0.75, 0.10, 0.45), 0.55);
    (m.on, m.t) = (1.0, t);
    m
}
pub fn going(t: f32, run: bool) -> Move { walk(t, run, 0.224) }
