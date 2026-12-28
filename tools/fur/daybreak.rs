//! Daybreak: carries the first light of the day in her hand.
use super::*;
use super::rig::*;
use super::moves::*;
use super::skyline::{rope, seen};
use std::f32::consts::{PI, TAU};

const GOLD: u8 = 30;
const BELT: u8 = 31;
const GLOW: u8 = 32;
const COLLAR: u8 = 33;
const ORB: u8 = 34;
const SHINE: u8 = 60;

const SNOW: V = V(0.86, 0.82, 0.78);
const CORAL: V = V(0.86, 0.130, 0.070);
const ROSE: V = V(0.46, 0.012, 0.130);
const BRASS: V = V(0.95, 0.56, 0.16);
const SUN: V = V(2.6, 1.35, 0.28);

/// A lock of hair: where it starts and ends, how thick, and how far along the hair that is (0 root, 1 tip).
struct Lock { a: V, b: V, ra: f32, rb: f32, from: f32, to: f32 }

pub struct Day { r: Rig, locks: Vec<Lock>, near: Vec<Vec<u16>>, orb: V,
    /// How large the sun is, the wind in the cape, and a ball round all the hair.
    on: f32, air: (f32, f32), ball: (V, f32) }

// The hair is cut into boxes, each with a list of the locks that matter there, so that a point costs little.
const CELL: f32 = 0.040;
const LOW: V = V(-0.76, -0.40, -0.32);
const MANY: (usize, usize, usize) = (26, 20, 26);

impl Day {
    pub fn new(m: &Move) -> Self {
        let face = Face { skin: V(0.430, 0.200, 0.110), blush: V(0.66, 0.15, 0.10), lip: V(0.50, 0.050, 0.065), iris: V(0.50, 0.23, 0.030), mouth: 0.75, smirk: 0.04, jaw: -1.7, lean: 0.14, wide: 0.043, tall: 0.0345, neat: 0.0, grin: 0.0 };
        let mut r = Rig::posed(Build { shoulder: 0.168, arm: 0.84, ..WOMAN }, face, 0.95, m);
        let orb = r.held(1, 0.105 * m.on) + seen(0.02, 0.02, 0.0) * m.on;
        if m.on > 0.02 {
            // The sun itself, its rays, and light that winds round the forearm.
            r.wires = vec![Wire { a: orb, b: orb + V(0.0, 0.0005, 0.0), ra: 0.058 * m.on, rb: 0.058 * m.on }];
            for k in 0..12 {
                let t = (k as f32 + 2.0 * m.t) / 12.0 * TAU + 0.13;
                let d = seen(t.cos(), t.sin(), 0.0) * m.on;
                let l = if k % 2 == 0 { 0.150 } else { 0.115 };
                r.wires.push(Wire { a: orb + d * 0.076, b: orb + d * l, ra: 0.0105, rb: 0.0015 });
            }
            let [_, e, w] = r.arms[1];
            let u = (w - e).norm();
            let (x, y) = { let x = u.cross(V(0.0, 1.0, 0.1)).norm(); (x, u.cross(x)) };
            let turn: Vec<V> = (0..17).map(|k| {
                let f = k as f32 / 16.0;
                let t = f * TAU * 2.5 + 0.6 + m.t * TAU;
                mix(e - u * 0.12, w + u * 0.05, f) + (x * t.cos() + y * t.sin()) * lerp(0.120, 0.078, f)
            }).collect();
            let on = m.on;
            r.wires.extend(rope(&turn, 3, &|f| (0.0015 + 0.0055 * (f * PI).sin()) * on));
        }
        r.core = V(3.1, 1.85, 0.42);
        r.halo = (V(1.20, 0.30, 0.01), 0.044, 50.0);
        r.torch = vec![(orb, V(1.5, 0.75, 0.18) * m.on, 0.24)];
        let mut locks = vec![];
        // Long hair from a side parting, full and wavy, blown to the viewer's left.
        for i in 0..36 {
            let j = |k: i32| hash(i, k, 77) - 0.5;
            let f = i as f32 / 35.0 * 2.0 - 1.0;
            let near = (1.0 - f * f).max(0.0).sqrt();
            let a = V(0.030 + 0.080 * near, 0.100 + 0.040 * near, 0.122 * f);
            let b = V(-0.010 + 0.05 * j(1), 0.200 - 0.110 * f * f + 0.030 * j(2), 0.030 + 0.150 * f);
            // Each lock streams away at a height of its own, in one long wave.
            let (h, l, x) = (j(4) + 0.35 * f, 0.74 + 0.50 * hash(i, 9, 7), -0.110 + 0.12 * j(3));
            let mut p = vec![a, b, V(x * 0.9, 0.060 + 0.100 * h, 0.075 + 0.150 * f)];
            for k in 1..6 {
                let t = k as f32 / 5.0;
                let y = 0.060 + 0.100 * h - 0.420 * t + 0.330 * t * t + 0.17 * h * t + 0.030 * (t * 6.5 + 0.8 * h).sin() * t;
                p.push(V(x + 0.03 * j(10 + k), y, lerp(0.075 + 0.150 * f, 0.200 + 0.070 * f, t) + l * (0.10 * t + 0.150 * t * t)));
            }
            let p: Vec<V> = p.into_iter().map(|p| blown(p, gust(m, 0.30))).collect();
            let t = [0.013, 0.027, 0.036, 0.037, 0.034, 0.028, 0.017, 0.001];
            locks.push((0..7).map(|k| Lock { a: p[k], b: p[k + 1], ra: t[k], rb: t[k + 1], from: k as f32 / 7.0, to: (k + 1) as f32 / 7.0 }).collect::<Vec<_>>());
        }
        // Locks that frame the face, down to the shoulders.
        for (s, n) in [(1.0f32, 5), (-1.0, 4)] { for i in 0..n {
            let j = |k: i32| hash(i, k + 40, 5 + s as i32) - 0.5;
            let f = i as f32 / n as f32;
            let p = [V(0.060 - 0.10 * f, 0.115 - 0.02 * f, 0.105 * s), V(0.035 - 0.10 * f, 0.030, 0.150 * s), V(0.010 - 0.09 * f, -0.080 + 0.02 * j(1), 0.150 * s + 0.020), V(0.020 - 0.10 * f, -0.170 + 0.04 * j(2), 0.122 * s + 0.045 + 0.03 * j(3)), V(0.010 - 0.08 * f, -0.215 + 0.06 * j(4), 0.120 * s + 0.105 + 0.05 * j(5))];
            let t = [0.016, 0.022, 0.024, 0.019, 0.002];
            locks.push((0..4).map(|k| Lock { a: p[k], b: p[k + 1], ra: t[k], rb: t[k + 1], from: k as f32 * 0.21, to: (k + 1) as f32 * 0.21 }).collect());
        } }
        // A fringe swept to one side.
        for (z, y, dz, dy, k) in [(-0.040f32, 0.142f32, 0.075f32, -0.020f32, 1.0f32), (-0.055, 0.130, 0.095, -0.032, 1.0), (-0.060, 0.128, -0.050, -0.045, 1.0), (-0.050, 0.135, -0.040, -0.022, 1.0), (-0.025, 0.128, -0.052, -0.030, 1.0), (-0.030, 0.128, 0.040, -0.022, 1.1), (0.050, 0.125, 0.050, -0.050, 0.9), (0.030, 0.130, 0.055, -0.028, 1.0), (-0.108, 0.082, -0.022, -0.075, 0.9), (0.108, 0.075, 0.022, -0.080, 0.9)] {
            let x = |y: f32, z: f32| { let (mut a, mut b) = (0.0f32, 0.3f32); for _ in 0..20 { let m = (a + b) * 0.5; if bust(V(m, y, z), 0.0) < 0.0 { a = m } else { b = m } } a };
            let p = [V(x(y, z) - 0.010, y + 0.010, z), V(x(y + dy * 0.3, z + dz * 0.5) + 0.012, y + dy * 0.3, z + dz * 0.5), V(x(y + dy, z + dz) + 0.004, y + dy, z + dz)];
            locks.push(vec![Lock { a: p[0], b: p[1], ra: 0.022 * k, rb: 0.018 * k, from: 0.0, to: 0.1 }, Lock { a: p[1], b: p[2], ra: 0.018 * k, rb: 0.003, from: 0.1, to: 0.32 }]);
        }
        let locks: Vec<Lock> = locks.into_iter().flatten().collect();
        let mut near = vec![];
        for n in 0..MANY.0 * MANY.1 * MANY.2 {
            let (x, y, z) = (n % MANY.0, n / MANY.0 % MANY.1, n / MANY.0 / MANY.1);
            let c = LOW + V(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * CELL;
            let d: Vec<f32> = locks.iter().map(|l| limb(c, l.a, l.b, l.ra, l.rb)).collect();
            let most = d.iter().fold(9.0f32, |a, &b| a.min(b)) + CELL * 1.7321 + 0.008;
            near.push((0..locks.len()).filter(|&i| d[i] < most).map(|i| i as u16).collect());
        }
        let mid = locks.iter().fold(V(0.0, 0.0, 0.0), |s, l| s + l.b) * (1.0 / locks.len() as f32);
        let far = locks.iter().map(|l| (l.b - mid).len() + l.rb).fold(0.20f32, f32::max);
        Day { r, locks, near, orb, on: m.on, air: (m.wind, m.back), ball: (mid, far + 0.02) }
    }
    /// Distance to the hair, the way it runs, and how far along it that is.
    fn hair(&self, m: V, combed: bool) -> (f32, V, f32) {
        let mut k = smax(egg(m, V(-0.026, 0.055, 0.0), V(0.158, 0.148, 0.148)), -egg(m, V(0.150, -0.050, 0.0), V(0.150, 0.160, 0.178)), 0.02);
        k = smax(k, -0.075 - m.1, 0.01);
        let (mut b, mut way, mut at) = (if combed { 0.045f32 } else { -1.0 }, V(-0.8, -0.3, 0.3), 0.05);
        let c = (m - LOW) * (1.0 / CELL);
        let inside = c.0 >= 0.0 && c.1 >= 0.0 && c.2 >= 0.0 && c.0 < MANY.0 as f32 && c.1 < MANY.1 as f32 && c.2 < MANY.2 as f32;
        let mut one = |l: &Lock| {
            let d = limb(m, l.a, l.b, l.ra, l.rb);
            if d < b { b = d; let u = l.b - l.a; way = u; at = lerp(l.from, l.to, ((m - l.a).dot(u) / u.dot(u)).clamp(0.0, 1.0)); }
            k = smin(k, d, 0.008);
        };
        if inside {
            for &i in &self.near[(c.2 as usize * MANY.1 + c.1 as usize) * MANY.0 + c.0 as usize] { one(&self.locks[i as usize]); }
        } else if combed {
            self.locks.iter().for_each(one);
        } else {
            let top = LOW + V(MANY.0 as f32, MANY.1 as f32, MANY.2 as f32) * CELL;
            let d = V((LOW.0 - m.0).max(m.0 - top.0).max(0.0), (LOW.1 - m.1).max(m.1 - top.1).max(0.0), (LOW.2 - m.2).max(m.2 - top.2).max(0.0));
            k = k.min(d.len() + 0.030);
        }
        (k, way, at)
    }
    fn mask_edge(m: V) -> f32 {
        let s = m.2.abs().atan2(m.0 + 0.02) * 0.15;
        // Points like the rays of a rising sun.
        poly(s, m.1, &[(-0.01, 0.030), (0.004, 0.030), (0.022, 0.044), (0.055, 0.056), (0.095, 0.058), (0.145, 0.104), (0.138, 0.030), (0.150, 0.004), (0.118, -0.034), (0.100, -0.060), (0.082, -0.050), (0.056, -0.050), (0.024, -0.030), (0.004, -0.008), (-0.01, -0.008)])
    }
    fn mask(&self, m: V) -> f32 {
        let b = self.r.bust(m) - 0.0070;
        if m.0 < -0.03 || b > 0.012 { return b.max(0.010); }
        self.r.hole(smax(b, Self::mask_edge(m) * 0.8, 0.005), V(m.0, m.1, m.2.abs()), 0.0015)
    }
    /// The emblem: half a sun over a line, with rays.
    fn sign(x: f32, y: f32) -> f32 {
        let (x, y) = (x * 0.78, y * 0.78);
        let a = x.abs();
        let sun = smax(V(x, y, 0.0).len() - 0.021, -y, 0.0005);
        let ground = (a - 0.052).max((y + 0.0085).abs() - 0.0038);
        let l = V(x, y, 0.0).len();
        let t = a.atan2(y.max(0.0)) / (PI / 5.2);
        let n = (t + 0.5).floor().min(2.0);
        let off = (t - n) * (PI / 5.2);
        let long = if n as i32 % 2 == 0 { 0.056 } else { 0.047 };
        let ray = (l * off.sin().abs() - 0.0052 * ((long - l) / 0.028).clamp(0.0, 1.0)).max(0.027 - l).max(l - long).max(-y);
        sun.min(ground).min(ray)
    }
    /// A half cape from the left shoulder: distance, which side is seen, and how near the hem.
    fn cape(&self, p: V) -> (f32, f32, f32) {
        let q = self.r.torso_at(p);
        let (top, long) = (1.030, 0.80);
        let t = (top - q.1) / long;
        let c = t.clamp(0.0, 1.0);
        let half = lerp(0.080, 0.190, c.powf(0.8));
        let z = q.2 - 0.075 - 0.300 * self.air.0 * c.powf(1.5) - 0.025 * (c * 7.0).sin() * c;
        let s = (z / half).clamp(-1.3, 1.3);
        let fold = (s * 6.0 + c * 2.0).sin() * 0.034 * step(0.05, 0.7, c) + (s * 12.0 - c * 4.0).sin() * 0.008 * c;
        let x = -0.070 - 0.060 * step(0.0, 0.25, c) - (0.13 + 0.32 * self.air.1) * c.powf(1.3) + fold;
        let hem = long * (1.0 + 0.04 * (s * 6.0 + 1.0).sin() - 0.16 * s);
        let d = q.0 - x;
        let edge = smax(z.abs() - half, (top - q.1 - hem * 0.5).abs() - hem * 0.5, 0.02);
        (smax(d.abs() - 0.0075, edge, 0.008) * 0.60, -d, edge)
    }
}

impl Costume for Day {
    fn rig(&self) -> &Rig { &self.r }
    fn reach(&self) -> f32 { 0.022 }
    fn furry(&self, _p: V, m: V) -> (f32, u8) {
        let far = (m - self.ball.0).len() - self.ball.1;
        if far > 0.08 { return (far, 1); }
        let a = V(m.0, m.1, m.2.abs());
        let w = limb(a, self.r.front(0.081, 0.030), self.r.front(0.091, 0.068), 0.0050, 0.0045).min(limb(a, self.r.front(0.091, 0.068), self.r.front(0.076, 0.100), 0.0045, 0.0020));
        let h = self.hair(m, false).0;
        if w < h { (w, 3) } else { (h, 1) }
    }
    fn comb(&self, p: V, m: V, n: V, id: u8) -> (f32, V, V) {
        let flat = |c: V| (c - n * c.dot(n)).norm();
        let dark = V(0.060, 0.014, 0.018);
        if id == 3 { return (0.007, dark * 0.5, flat(self.r.world(V(0.0, 0.2, m.2.signum())))); }
        let (_, way, at) = self.hair(m, true);
        // Night at the roots, sunrise at the tips.
        let at = at + 0.10 * (noise(m * 22.0) - 0.5);
        let c = mix(dark, V(0.40, 0.022, 0.060), step(0.30, 0.56, at));
        let c = mix(c, V(0.95, 0.130, 0.045), step(0.52, 0.76, at));
        let c = mix(c, V(2.10, 0.830, 0.110), step(0.76, 1.0, at));
        (0.013, c * (0.75 + 0.7 * noise(p * 45.0)), flat(self.r.world(way.norm()) * 1.4))
    }
    fn extra(&self, p: V, m: V, put: &mut dyn FnMut(f32, u8)) {
        let r = &self.r;
        if m.len() < 0.26 { put(self.mask(m), MASK); }
        put(self.cape(p).0, CAPE);
        if self.on > 0.02 { put(ball(p, self.orb, 0.060 * self.on), ORB); }
        let q = r.torso_at(p);
        let d = r.parts(p);
        if q.1 < 0.90 && q.1 > 0.50 {
            // A belt that dips in front, with a rising sun on the buckle.
            let y = q.1 - 0.700 + 0.030 * step(0.0, 0.08, q.0);
            put(smax((d[0] - 0.005).abs() - 0.006, y.abs() - 0.015, 0.005), GOLD);
            put(drum(q - V(0.082, 0.672, 0.0), V(1.0, 0.0, 0.0), 0.031, 0.012, 0.005), GOLD);
            put(egg(q, V(0.092, 0.672, 0.0), V(0.012, 0.018, 0.018)), GLOW);
        }
        if q.1 > 0.94 && q.1 < 1.13 {
            // A high collar with a golden edge.
            let (n, y) = (r.neck(p), q.1 - 1.080 + 0.35 * q.0);
            put(smax(n - 0.006, y, 0.004), COLLAR);
            put(smax((n - 0.007).abs() - 0.005, y.abs() - 0.0065, 0.004), GOLD);
        }
        for i in 0..2 {
            let s = if i == 0 { 1.0 } else { -1.0 };
            let a = &r.arms[i];
            let u = (a[1] - a[0]).norm();
            let out = (r.t.2 * s + V(0.0, 0.9, 0.0) + u * 0.2).norm();
            if (p - a[0]).len() < 0.16 {
                for k in 0..2 {
                    let f = k as f32;
                    let c = a[0] + u * (0.034 * f - 0.004) + out * 0.004;
                    let e = ball(p, c, 0.070 - 0.005 * f);
                    let cut = 0.012 + 0.010 * f - (p - c).dot((out - u * 0.35 * f).norm());
                    put(smax(smax(e, -e - 0.009, 0.004), cut, 0.007), GOLD);
                }
            }
            if (p - (a[1] + a[2]) * 0.5).len() < 0.22 {
                put(r.cuff(p, i, 0.24, 0.97, 0.066, 0.045), GOLD);
                put(r.cuff(p, i, 0.52, 0.62, 0.0595, 0.0575), GLOW);
            }
            // Boots to above the knee, with a gold rim that points up in front.
            let l = &r.legs[i];
            let u = (l[1] - l[0]).norm();
            let t = (p - l[0]).dot(u) / 0.255 + 1.3 * (p - l[0] - u * (p - l[0]).dot(u)).dot(r.feet[i]);
            put(smax(d[3 + i] - 0.006, (0.90 - t) * 0.24, 0.004), BOOT);
            put(smax(d[3 + i] - 0.012, (t - 0.92).abs() * 0.24 - 0.009, 0.004), GOLD);
        }
    }
    fn suit(&self, p: V, body: f32) -> f32 {
        if body > 0.02 { return body; }
        let q = self.r.torso_at(p);
        let mut body = body;
        if q.0 > 0.02 && q.1 > 0.70 && q.1 < 0.88 {
            // A trained stomach under the suit.
            let a = V(q.0, q.1, (q.2 * q.2 + 0.00003).sqrt());
            for y in [0.838, 0.792, 0.746] { body = smin(body, egg(a, V(0.0585, y, 0.0235), V(0.0155, 0.024, 0.0245)), 0.010); }
        }
        if q.0 > 0.02 && (q.1 - 0.965).abs() < 0.09 && q.2.abs() < 0.085 { return body - 0.0035 * step(0.002, -0.002, Self::sign(-q.2, q.1 - 0.950)); }
        body
    }
    fn color(&self, p: V, m: V, id: u8, s: &Shade) -> V {
        let r = &self.r;
        match id {
            SUIT => {
                let (i, v, f) = r.place(p);
                let q = r.torso_at(p);
                if i == 1 || i == 2 { return s.stretch(mix(CORAL, ROSE, step(0.2, 1.3, v))); }
                if i > 2 {
                    // The side panel runs down into the boot.
                    let a = &r.legs[i - 3];
                    let u = (a[1] - a[0]).norm();
                    let e = p - a[0];
                    let e = (e - u * e.dot(u)).norm();
                    let o = V(0.0, 0.0, if i == 3 { 0.90 } else { -0.90 }) + r.feet[i - 3] * 0.25;
                    let e = e.dot((o - u * o.dot(u)).norm()) - 0.80 + 0.10 * v;
                    return if e > 0.07 { s.stretch(mix(ROSE, CORAL, 0.25 + 0.6 * v)) } else if e > 0.0 { s.metal(BRASS) } else { s.stretch(SNOW) };
                }
                if q.0 > 0.02 && q.2.abs() < 0.085 && Self::sign(-q.2, q.1 - 0.950) < 0.0 { return s.light(SUN * 0.8); }
                if q.0 > 0.02 {
                    // A dark dawn sky behind it, with a golden edge.
                    let (x, y) = (q.2 * 0.78, (q.1 - 0.950) * 0.78);
                    let d = (V(x, y.max(0.0), 0.0).len() - 0.0625).max(-0.0175 - y);
                    if d < 0.0045 { return if d < 0.0 { s.stretch(ROSE * 0.6) } else { s.metal(BRASS) }; }
                }
                // Coral down the sides, cut in by a waist line, with a gold seam.
                let w = 0.118 + 0.9 * (q.1 - 0.800).powi(2) * 6.0;
                let e = f.abs() - w;
                if e > 0.0 && q.1 > 0.6 { if e < 0.012 { s.metal(BRASS) } else { s.stretch(mix(ROSE, CORAL, step(0.68, 0.98, q.1))) } } else { s.stretch(SNOW) }
            }
            COLLAR => s.stretch(SNOW),
            GLOVE => s.stretch(ROSE),
            BOOT => { let (i, v, _) = r.place(p); s.leather(if i > 2 { mix(ROSE, CORAL, step(1.95, 0.95, v)) } else { ROSE }) }
            SOLE => s.leather(V(0.70, 0.62, 0.52)),
            MASK => if Self::mask_edge(m) > -0.0045 { s.metal(BRASS * 1.1) } else { {
                let e = self.r.hole(-9.0, V(m.0, m.1, m.2.abs()), 0.0015);
                if e > -0.0055 && m.1 > 0.0 { s.leather(V(0.010, 0.004, 0.006)) } else { s.enamel(ROSE * 0.62) }
            } },
            CAPE => {
                let (_, side, edge) = self.cape(p);
                if edge > -0.018 { return s.stretch(BRASS * 0.95); }
                let t = step(0.95, 0.30, p.1);
                s.cloth(if side > 0.0 { mix(CORAL, ROSE, t) } else { mix(ROSE, CORAL, t * 0.8) })
            }
            ORB => {
                let q = p - self.orb;
                let t = noise(q * 38.0 + V(noise(q * 22.0) * 3.0, 0.0, 0.0)) * 0.55 + s.edge * 0.55;
                mix(V(3.2, 2.20, 0.75), V(2.6, 0.80, 0.07), step(0.22, 0.85, t))
            }
            GOLD => s.metal(BRASS),
            _ => s.light(SUN),
        }
    }
    fn bump(&self, p: V, id: u8, n: V) -> V {
        let r = |k: f32| V(noise(p * k) - 0.5, noise(p * k + V(4.0, 4.0, 4.0)) - 0.5, noise(p * k + V(9.0, 1.0, 1.0)) - 0.5);
        match id { CAPE => (n + r(170.0) * 0.15).norm(), BOOT => (n + r(130.0) * 0.08).norm(), _ => n }
    }
    fn glass(&self, p: V) -> (f32, u8) { if self.on < 0.02 { return (9.0, 0); } ((p - self.orb).len() - 0.225 * self.on, SHINE) }
    fn clear(&self, _p: V, _id: u8, _l: &Lamp) -> (V, f32) { (WHITE, 0.0) }
    fn cloud(&self, p: V, _id: u8) -> (V, f32) {
        let k = (1.0 - (p - self.orb).len() / (0.225 * self.on.max(0.02))).max(0.0);
        (V(1.7, 0.50, 0.02), 24.0 * k * k * k.sqrt() + 1.6 * k)
    }
}

pub fn rest(yaw: f32) -> Move {
    let mut m = stand(yaw);
    (m.by, m.twist, m.pitch, m.roll) = (seen(-0.025, -0.012, 0.0), 0.14 + 0.10 * (yaw - 0.4), 0.05, 0.05);
    m.tip = -0.05;
    m.wrist[0] = seen(-0.170, 0.715, 0.060);
    m.elbow[0] = seen(-1.0, 0.1, -0.25);
    m.point[0] = seen(0.60, -0.55, 0.45);
    m.palm[0] = seen(0.7, 0.2, -0.6);
    m.curl[0] = 1.30;
    hang(&mut m, 1);
    m.wrist[1] = V(0.075, 0.640, -0.300);
    m.curl[1] = 0.70;
    m.ankle = [seen(-0.185, 0.105, -0.02), seen(0.200, 0.105, 0.15)];
    m.knee = [seen(-0.4, 0.2, 1.0), seen(0.4, 0.2, 1.0)];
    m.toe = [seen(-0.55, 0.0, 0.85), seen(0.55, 0.0, 0.85)];
    m
}
pub fn power(t: f32) -> Move {
    let mut m = rest(0.30);
    (m.nod, m.tip, m.twist) = (0.01, -0.09, 0.14);
    m.wrist[1] = seen(0.43, 1.23 + 0.008 * (t * TAU).sin(), 0.10);
    m.elbow[1] = seen(0.5, -1.0, -0.2);
    m.point[1] = seen(0.60, 0.75, 0.10);
    m.palm[1] = seen(-0.35, 0.75, 0.25);
    m.curl[1] = 0.40;
    (m.on, m.t) = (1.0, t);
    m
}
pub fn going(t: f32, run: bool) -> Move { walk(t, run, 0.168) }
