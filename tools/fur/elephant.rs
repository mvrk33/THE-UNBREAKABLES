//! The elephant: a calf with wrinkled skin, a tuft of hair and large ears.
//! Its power is a fountain from the trunk.

use super::*;
use std::f32::consts::TAU;

const JOINTS: usize = 10;

#[derive(Clone)]
struct Pose {
    chest: V, hip: V, head: V,
    fwd: V, up: V, side: V,
    legs: [Leg; 4],
    tail: [V; 4],
    /// The trunk's angle at each joint (0 forward, -1.57 down) and its swing to the side.
    trunk: [f32; JOINTS], swing: f32,
    /// How far the ears stand away from the head.
    ears: f32,
    open: f32, mouth: f32, view: f32,
}

const HANG: [f32; JOINTS] = [-0.95, -1.25, -1.42, -1.50, -1.50, -1.42, -1.20, -0.75, -0.15, 0.40];
const RAISED: [f32; JOINTS] = [-0.35, -0.10, 0.18, 0.48, 0.78, 1.02, 1.20, 1.30, 1.20, 0.90];
const SEGMENT: f32 = 0.069;

fn walk(t: f32, run: bool) -> Pose {
    let (stride, lift, stance) = if run { (0.42, 0.11, 0.50) } else { (0.27, 0.065, 0.68) };
    let bob = if run { 0.030 * (t * 2.0 * TAU).sin() } else { 0.010 * (t * 2.0 * TAU).cos() };
    let chest = V(0.20, 0.66 + bob, 0.0);
    let hip = V(-0.27, 0.63 + bob, 0.0);
    let leg = |hind: bool, z: f32, phase: f32| {
        let (dx, dy) = tread(t + phase, stance);
        let top = if hind { hip + V(-0.03, -0.08, z) } else { chest + V(0.03, -0.12, z) };
        let paw = V(top.0 + dx * stride, 0.075 + dy * lift, z);
        let low = paw + V(-0.015 - 0.10 * dy, 0.10, 0.0);
        Leg { top, mid: knee(top, low, 0.20, 0.20, if hind { 0.6 } else { -0.6 }), low, paw, hind }
    };
    let ph = if run { [0.0, 0.5, 0.55, 0.05] } else { [0.0, 0.5, 0.75, 0.25] };
    let legs = [leg(true, 0.135, ph[0]), leg(true, -0.135, ph[1]), leg(false, 0.130, ph[2]), leg(false, -0.130, ph[3])];
    let sway = (t * TAU).sin();
    let (fwd, up, side) = turned(0.42 + 0.03 * sway, 0.02 + 0.03 * (t * 2.0 * TAU).sin(), 0.04 * sway);
    let r = hip + V(-0.265, 0.10, 0.0);
    let w = 0.05 * (t * 2.0 * TAU).sin();
    let mut trunk = HANG;
    for (i, a) in trunk.iter_mut().enumerate() {
        *a += if run { 0.25 + 0.10 * i as f32 } else { 0.0 } + 0.05 * (t * TAU - i as f32 * 0.35).sin();
    }
    Pose { chest, hip, head: chest + V(0.255, 0.235 - bob * 0.5, 0.02), fwd, up, side, legs, tail: [r, r + V(-0.05, -0.12, w * 0.4), r + V(-0.055, -0.25, w), r + V(-0.045, -0.36, w * 1.5)], trunk, swing: 0.10 * sway, ears: if run { 0.55 + 0.45 * (t * TAU).sin() } else { 0.25 + 0.16 * (t * TAU + 1.0).sin() }, open: 1.0, mouth: if run { 0.7 } else { 0.35 }, view: 0.42 }
}

/// Sits on its bottom, front feet between the hind ones.
fn sit(yaw: f32, pitch: f32, open: f32, wag: f32, mouth: f32) -> Pose {
    let chest = V(0.06, 0.59, 0.0);
    let hip = V(-0.17, 0.30, 0.0);
    let front = |z: f32| { let top = chest + V(0.05, -0.12, z); let paw = V(0.215, 0.075, z * 0.92); let low = paw + V(-0.02, 0.10, 0.0); Leg { top, mid: knee(top, low, 0.17, 0.17, -0.6), low, paw, hind: false } };
    let back = |z: f32| Leg { top: hip + V(0.03, -0.04, z * 1.1), mid: V(0.06, 0.175, z * 1.9), low: V(0.17, 0.125, z * 2.1), paw: V(0.215, 0.115, z * 2.15), hind: true };
    let (fwd, up, side) = turned(yaw, pitch * 0.8, 0.10 * (yaw - 0.9));
    let r = V(-0.40, 0.17, 0.0);
    let mut trunk = HANG;
    for (i, a) in trunk.iter_mut().enumerate() { *a += 0.06 * i as f32 * (wag * 6.0) * 0.4 + pitch * 0.5; }
    Pose { chest, hip, head: V(0.165, 0.985, 0.02), fwd, up, side, legs: [back(0.135), back(-0.135), front(0.110), front(-0.110)], tail: [r, r + V(-0.06, -0.09, wag * 0.1), r + V(-0.14, -0.125, wag * 0.3), r + V(-0.23, -0.130, wag * 0.6)], trunk, swing: wag, ears: 0.32 + wag * 1.6, open, mouth, view: 0.75 }
}

fn between(a: &Pose, b: &Pose, t: f32) -> Pose {
    let f = |x: f32, y: f32| lerp(x, y, t);
    let mut p = a.clone();
    (p.chest, p.hip, p.head) = (mix(a.chest, b.chest, t), mix(a.hip, b.hip, t), mix(a.head, b.head, t));
    (p.fwd, p.up, p.side) = turning((a.fwd, a.up), (b.fwd, b.up), t);
    for i in 0..4 { p.legs[i] = a.legs[i].mix(&b.legs[i], t); p.tail[i] = mix(a.tail[i], b.tail[i], t); }
    for i in 0..JOINTS { p.trunk[i] = f(a.trunk[i], b.trunk[i]); }
    (p.swing, p.ears, p.open, p.mouth, p.view) = (f(a.swing, b.swing), f(a.ears, b.ears), f(a.open, b.open), f(a.mouth, b.mouth), f(a.view, b.view));
    p
}

const EYE: V = V(0.132, 0.022, 0.146);
const EYE_R: f32 = 0.052;

pub struct Elephant { p: Pose, eye: V, trunk: [V; JOINTS + 1] }

#[derive(Clone, Copy)]
struct Shape { torso: f32, head: f32, trunk: f32, along: f32, ear: f32, leg: f32, tail: f32 }

impl Elephant {
    fn local(&self, p: V) -> V { let q = p - self.p.head; V(q.dot(self.p.fwd), q.dot(self.p.up), q.dot(self.p.side)) }
    /// A point in the axes of the ear: out from the head, up, and through the sheet.
    fn ear(&self, m: V) -> V {
        let q = m - V(-0.020, 0.075, 0.165);
        let a = 0.75 + 0.75 * self.p.ears;
        let out = V(-a.cos(), 0.0, a.sin());
        let thin = V(a.sin(), 0.0, a.cos());
        V(q.dot(out), q.1, q.dot(thin))
    }

    fn shape(&self, p: V) -> Shape {
        let s = &self.p;
        let mut o = Shape { torso: 9.0, head: 9.0, trunk: 9.0, along: 0.0, ear: 9.0, leg: 9.0, tail: 9.0 };
        let mid = (s.chest + s.hip) * 0.5;
        let mut t = smin(egg(p, s.chest, V(0.235, 0.260, 0.215)), egg(p, s.hip, V(0.250, 0.255, 0.230)), 0.18);
        t = smin(t, egg(p, mid + V(0.0, -0.045, 0.0), V(0.26, 0.225, 0.235)), 0.14);
        o.torso = smin(t, limb(p, s.chest + V(0.04, 0.05, 0.0), s.head - s.fwd * 0.10 - s.up * 0.05, 0.185, 0.165), 0.10);
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        if h.len() < 0.85 {
            let mut k = egg(m, V(-0.02, 0.030, 0.0), V(0.195, 0.205, 0.185));
            k = smin(k, egg(m, V(-0.005, 0.135, 0.068), V(0.125, 0.115, 0.100)), 0.07);
            k = smin(k, egg(m, V(0.060, -0.080, 0.085), V(0.125, 0.115, 0.088)), 0.08);
            k = smin(k, egg(m, V(0.125, 0.030, 0.0), V(0.085, 0.120, 0.090)), 0.08);
            // The lower lip hangs under the trunk.
            let lip = limb(m, V(0.06, -0.150, 0.0), V(0.155, -0.178 - 0.035 * s.mouth, 0.0), 0.075, 0.034);
            k = smin(k, lip, 0.045);
            k = smin(k, ball(m, EYE, EYE_R + 0.008), 0.045);
            o.head = lids(k, m - EYE, self.eye, 0.045, 0.036 * s.open, 0.10);
            let e = self.ear(m);
            // Wide at the top, pointed at the bottom, softly folded.
            let c = e - V(0.150, -0.045, 0.0);
            let wide = 0.185 * (1.0 + 0.45 * (c.1 / 0.25).clamp(-1.0, 1.0) * 0.6);
            let r = V(c.0 / wide, c.1 / if c.1 < 0.0 { 0.275 } else { 0.205 }, 0.0).len();
            let wave = 0.014 * (c.1 * 21.0 + c.0 * 9.0).sin() * step(0.3, 1.0, r) + 0.045 * (c.0 / 0.18).powi(2) - 0.02;
            let sheet = (e.2 - wave).abs() - lerp(0.017, 0.009, step(0.2, 1.0, r));
            o.ear = smax(sheet, (r - 1.0) * 0.165, 0.014) * 0.70;
        } else {
            o.head = h.len() - 0.62;
        }
        for i in 0..JOINTS {
            let (a, b) = (self.trunk[i], self.trunk[i + 1]);
            let r = |i: usize| 0.030 + 0.066 * (1.0 - i as f32 / JOINTS as f32).powf(1.35);
            let ab = b - a;
            let u = ((p - a).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0);
            let d = (p - a - ab * u).len() - lerp(r(i), r(i + 1), u);
            if d < o.trunk { o.along = i as f32 + u; }
            o.trunk = smin(o.trunk, d, 0.012);
        }
        for l in &s.legs {
            let (a, b, c) = if l.hind { (0.140, 0.112, 0.092) } else { (0.120, 0.100, 0.088) };
            let mut k = smin(limb(p, l.top, l.mid, a, b), limb(p, l.mid, l.low, b, c), 0.05);
            let sole = l.paw - V(0.0, 0.045, 0.0);
            k = smin(k, limb(p, l.low, l.paw, c, 0.092), 0.03);
            k = smin(k, limb(p, l.paw + V(0.012, 0.0, 0.0), sole + V(0.018, 0.02, 0.0), 0.088, 0.096), 0.03);
            o.leg = o.leg.min(smax(k, l.paw.1 - 0.072 - p.1, 0.022));
        }
        for i in 0..3 {
            o.tail = smin(o.tail, limb(p, s.tail[i], s.tail[i + 1], 0.026 - i as f32 * 0.006, 0.020 - i as f32 * 0.005), 0.02);
        }
        o
    }
    fn join(o: &Shape) -> f32 {
        let head = smin(smin(o.head, o.trunk, 0.060), o.ear, 0.030);
        let body = smin(smin(o.torso, o.leg, 0.075), o.tail, 0.03);
        smin(body, head, 0.055)
    }
    /// Folds and fine creases, as height above the smooth skin.
    fn creases(&self, p: V, o: &Shape) -> f32 {
        let w = |d: f32| step(0.05, 0.0, d - Self::join(o));
        let rings = |x: f32, sharp: f32| 1.0 - (x.sin().abs()).powf(sharp);
        let bend = noise(p * 9.0) - 0.5;
        let trunk = w(o.trunk) * -0.0034 * rings(o.along * 5.4 + bend * 1.6, 0.55) * step(0.3, 1.2, o.along);
        let leg = w(o.leg) * -0.0026 * rings(p.1 * 52.0 + bend * 5.0, 0.45) * step(0.04, 0.09, p.1);
        let q = V(p.0 * 1.0, p.1 * 0.55, p.2 * 0.8);
        let net = |k: f32| { let a = noise(q * k); 1.0 - (2.0 * a - 1.0).abs() };
        let body = -0.0026 * net(19.0).powi(7) - 0.0022 * net(41.0).powi(5) - 0.0011 * net(90.0).powi(3);
        trunk + leg + body * lerp(1.0, 0.35, w(o.ear).max(w(o.head) * 0.5))
    }
}

impl Animal for Elephant {
    fn view(&self) -> f32 { self.p.view }
    fn density(&self) -> f32 { 70.0 }
    /// Only the tufts of hair grow out of this; elsewhere the skin itself covers it.
    fn skin(&self, p: V) -> f32 { Self::join(&self.shape(p)) + 0.012 }
    fn reach(&self, p: V) -> f32 {
        let h = self.local(p);
        if (h - V(0.0, 0.25, 0.0)).len() < 0.24 || (p - self.p.tail[3]).len() < 0.22 { 0.125 } else { 0.0 }
    }

    /// 1 eye, 2 skin, 3 toenails, 4 tusks, 5 inside of the mouth, 6 nostrils.
    fn bare(&self, p: V) -> (f32, u8) {
        let o = self.shape(p);
        let mut d = Self::join(&o);
        if d < 0.03 { d -= self.creases(p, &o); }
        let mut out = (d * 0.92, 2u8);
        let mut put = |d: f32, id: u8| if d < out.0 { out = (d, id) };
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        if h.len() < 0.6 {
            put(ball(m, EYE, EYE_R), 1);
            let t = limb(m, V(0.125, -0.135, 0.078), V(0.195, -0.175, 0.098), 0.021, 0.017);
            put(smin(t, limb(m, V(0.195, -0.175, 0.098), V(0.232, -0.176, 0.106), 0.017, 0.010), 0.01), 4);
            // Lashes.
            for i in 0..5 {
                let k = i as f32 / 4.0 - 0.5;
                let a = V(-self.eye.2, 0.0, self.eye.0).norm();
                let at = EYE + self.eye * (EYE_R * 0.86) + a * (k * 0.074) + V(0.0, 0.034 * self.p.open - 0.010 - k * k * 0.05, 0.0);
                put(limb(m, at, at + self.eye * 0.026 + a * (k * 0.020) + V(0.0, 0.004 - 0.012 * (1.0 - self.p.open), 0.0), 0.0032, 0.0012), 7);
            }
        }
        let (a, b) = (self.trunk[JOINTS - 1], self.trunk[JOINTS]);
        let axis = (b - a).norm();
        let end = b + axis * 0.026;
        for z in [-0.012, 0.012] { put(egg(p, end + self.p.side * z, V(0.0095, 0.0095, 0.0085)), 6); }
        for l in &self.p.legs {
            if (p - l.paw).len() > 0.2 { continue; }
            for z in [-0.052, 0.0, 0.052f32] {
                let c = l.paw + V(0.108 - z.abs() * 0.55, -0.036, z);
                put(egg(p, c, V(0.014, 0.026, 0.023)), 3);
            }
        }
        out
    }

    fn coat(&self, p: V, n: V) -> (f32, V, V) {
        let h = self.local(p);
        let hair = V(0.075, 0.050, 0.042);
        let top = step(0.185, 0.235, h.1) * step(0.10, 0.04, h.2.abs()) * step(0.12, 0.04, h.0.abs());
        let end = step(0.10, 0.04, (p - self.p.tail[3]).len());
        let long = 0.085 * top * (0.5 + 0.8 * noise(p * 22.0)) + 0.085 * end;
        let comb = (self.p.up * 0.4 + self.p.fwd * 0.9 + self.p.side * (noise(p * 12.0) - 0.5)) * top + (self.p.tail[3] - self.p.tail[2]).norm() * end * 2.0 + V(0.0, 0.01, 0.0);
        (long.max(0.0015), hair, (comb - n * comb.dot(n)).norm())
    }

    fn paint(&self, p: V, id: u8, l: &Lamp) -> V {
        let h = self.local(p);
        match id {
            1 => {
                let side = h.2.signum();
                let q = (h - V(EYE.0, EYE.1, EYE.2 * side)).norm();
                let look = (V(self.eye.0, self.eye.1, self.eye.2 * side) * 0.62 + V(1.0, 0.0, 0.0) * 0.40).norm();
                let a = q.dot(look).clamp(-1.0, 1.0).acos();
                let iris = V(0.10, 0.042, 0.014) * (0.6 + 0.6 * noise(q * 30.0));
                let lid = step(-0.044, -0.006, -(h.1 - EYE.1) + 0.028 * self.p.open) * 0.6 + 0.4;
                l.eye(a, 0.70, iris, V(0.50, 0.42, 0.38), 0.10, lid)
            }
            2 => {
                let o = self.shape(p);
                let near = |d: f32| step(0.045, 0.0, d - Self::join(&o));
                let grey = mix(V(0.200, 0.200, 0.226), V(0.275, 0.262, 0.275), noise(p * 5.0));
                let pink = V(0.62, 0.36, 0.34);
                let e = self.ear(V(h.0, h.1, h.2.abs()));
                // Pink with small freckles inside the ears, on the trunk and round the mouth.
                let freckle = step(0.36, 0.60, noise(p * 42.0));
                let inner = near(o.ear) * step(-0.01, 0.02, e.2) * step(0.02, 0.09, e.0) * 0.62;
                let nose = near(o.trunk) * step(1.0, 9.0, o.along) * 0.42;
                let lip = step(-0.13, -0.19, h.1) * step(0.0, 0.10, h.0) * step(0.30, 0.20, h.len()) * 0.5;
                let mut c = mix(grey, pink, inner.max(nose).max(lip) * lerp(1.0, 0.55, freckle));
                // Creases are darker, the feet are dusty.
                let crease = (-self.creases(p, &o) / 0.0062).clamp(0.0, 1.0);
                c = c * lerp(1.08, 0.58, crease);
                c = mix(c, V(0.42, 0.33, 0.25), 0.40 * step(0.22, 0.02, p.1));
                c = mix(c, V(0.06, 0.05, 0.05), 0.75 * step(0.016, 0.004, (V(h.0, h.1, h.2.abs()) - EYE).len() - EYE_R));
                let hollow = self.hollow(p, l.n);
                // A little light shines through the thin ears.
                let through = near(o.ear) * (0.5 - 0.5 * l.n.dot(l.key)).max(0.0) * 0.30;
                let soft = l.dif * hollow.max(0.25) + V(1.2, 0.55, 0.40) * through;
                c * soft + c * V(0.9, 0.95, 1.05) * (0.55 * hollow * l.n.dot(l.rim).max(0.0).powi(2)) + l.sky * (l.fres * 0.10) + WHITE * (l.gloss(10) * 0.045 * hollow)
            }
            3 => V(0.66, 0.56, 0.48) * l.dif * 0.85 + l.sky * l.fres * 0.25 + WHITE * (l.gloss(18) * 0.10),
            4 => V(0.86, 0.78, 0.64) * l.dif * 0.92 + l.sky * l.fres * 0.4 + WHITE * (l.window(0.12) * 0.22),
            6 => V(0.10, 0.045, 0.045) * l.dif,
            7 => V(0.03, 0.02, 0.02) * l.dif,
            _ => V(0.30, 0.08, 0.08) * l.dif,
        }
    }
}

pub fn pose(what: &str, v: &[f32]) -> Elephant {
    let p = match what {
        "sit" => sit(v[0], v[1], v[2], v[3], v[4]),
        "down" => between(&walk(0.0, false), &sit(0.75, 0.10, 1.0, 0.0, 0.0), v[0]),
        "power" => {
            let a = sit(0.62, 0.12, 1.0, 0.0, 0.0);
            let mut b = a.clone();
            (b.fwd, b.up, b.side) = turned(0.42, 0.26, -0.03);
            (b.trunk, b.ears, b.mouth, b.open) = (RAISED, 1.0, 1.0, 0.75);
            between(&a, &b, v[0])
        }
        _ => walk(v[0], what == "run"),
    };
    let e = 0.95f32;
    let mut trunk = [p.head + p.fwd * 0.150 - p.up * 0.030; JOINTS + 1];
    let flat = V(p.fwd.0, 0.0, p.fwd.2).norm();
    let across = V(-flat.2, 0.0, flat.0);
    for i in 0..JOINTS {
        let a = p.trunk[i];
        trunk[i + 1] = trunk[i] + (flat * a.cos() + V(0.0, a.sin(), 0.0) + across * (p.swing * i as f32 / JOINTS as f32)).norm() * SEGMENT;
    }
    if what == "power" && v[0] >= 1.0 {
        // Where the fountain starts, for the app (film.rs).
        let (t, c, s) = (trunk[JOINTS], p.view.cos(), p.view.sin());
        eprintln!("trunk ends {:.3} right, {:.3} up", t.0 * c - t.2 * s, t.1);
    }
    Elephant { p, eye: V(e.cos(), 0.03, e.sin()).norm(), trunk }
}
