//! The dog: a golden puppy with a white blaze and a teal collar.

use super::*;

#[derive(Clone)]
pub struct Pose {
    chest: V, hip: V, head: V,
    /// Rows of the head's own axes: forward, up, side.
    fwd: V, up: V, side: V,
    legs: [Leg; 4],
    tail: [V; 5],
    open: f32, mouth: f32, flap: f32, view: f32,
}

/// `t` runs from 0 to 1 through one full step.
fn walk(t: f32, run: bool) -> Pose {
    use std::f32::consts::TAU;
    let (stride, lift, stance) = if run { (0.62, 0.17, 0.42) } else { (0.36, 0.10, 0.62) };
    let bob = if run { 0.055 * (t * TAU).sin() } else { 0.014 * (t * 2.0 * TAU).cos() };
    let pitch = if run { 0.10 * (t * TAU + 1.0).sin() } else { 0.0 };
    let chest = V(0.27, 0.60 + bob + pitch * 0.5, 0.0);
    let hip = V(-0.27, 0.585 + bob - pitch * 0.5, 0.0);
    let leg = |hind: bool, z: f32, phase: f32| {
        let u = (t + phase).fract();
        let (dx, dy) = if u < stance { (0.5 - u / stance, 0.0) } else { let v = (u - stance) / (1.0 - stance); (v * v * (3.0 - 2.0 * v) - 0.5, (v * std::f32::consts::PI).sin()) };
        let top = if hind { hip + V(-0.03, -0.05, z) } else { chest + V(0.05, -0.08, z) };
        let paw = V(top.0 + if hind { -0.03 } else { 0.0 } + dx * stride, 0.052 + dy * lift, z * 1.02);
        if hind {
            let hock = paw + V(-0.075 - 0.05 * dy, 0.15, 0.0);
            Leg { top, mid: knee(top, hock, 0.215, 0.20, 1.0), low: hock, paw, hind }
        } else {
            let wrist = paw + V(-0.012 - 0.06 * dy, 0.10 - 0.02 * dy, 0.0);
            Leg { top, mid: knee(top, wrist, 0.21, 0.20, -1.0), low: wrist, paw, hind }
        }
    };
    let ph = if run { [0.0, 0.10, 0.52, 0.62] } else { [0.0, 0.5, 0.75, 0.25] };
    let legs = [leg(true, 0.125, ph[0]), leg(true, -0.125, ph[1]), leg(false, 0.115, ph[2]), leg(false, -0.115, ph[3])];
    let sway = (t * TAU).sin();
    let (fwd, up, side) = turned(0.42 + 0.04 * sway, if run { 0.04 } else { 0.02 } + 0.03 * (t * 2.0 * TAU).sin(), 0.05 * sway);
    let wag = 0.13 * (t * 2.0 * TAU).sin();
    let r = hip + V(-0.19, 0.10, 0.0);
    let tail = [r, r + V(-0.11, 0.09, wag * 0.3), r + V(-0.17, 0.22, wag * 0.8), r + V(-0.15, 0.35, wag * 1.3), r + V(-0.07, 0.45, wag * 1.7)];
    Pose { chest, hip, head: chest + V(0.23, 0.40 - bob * 0.4, 0.03), fwd, up, side, legs, tail, open: 1.0, mouth: if run { 0.9 } else { 0.35 }, flap: if run { 0.10 * (t * TAU + 2.0).sin() + 0.08 } else { 0.025 * (t * 2.0 * TAU + 1.0).sin() }, view: 0.42 }
}

/// Sits and looks: `yaw` 0 is along the body, positive towards the viewer.
fn sit(yaw: f32, pitch: f32, open: f32, wag: f32, mouth: f32) -> Pose {
    let chest = V(0.17, 0.62, 0.0);
    let hip = V(-0.20, 0.27, 0.0);
    let front = |z: f32| { let top = chest + V(0.06, -0.12, z); let paw = V(0.27, 0.052, z * 1.05); let low = paw + V(-0.012, 0.10, 0.0); Leg { top, mid: knee(top, low, 0.21, 0.20, -1.0), low, paw, hind: false } };
    let back = |z: f32| { let top = hip + V(0.02, 0.0, z); let paw = V(0.13, 0.052, z * 1.75); Leg { top, mid: V(0.13, 0.27, z * 1.55), low: V(-0.07, 0.07, z * 1.75), paw, hind: true } };
    let (fwd, up, side) = turned(yaw, pitch, 0.10 * (yaw - 0.9));
    let r = V(-0.37, 0.12, 0.0);
    let tail = [r, r + V(-0.11, -0.03, wag * 0.3), r + V(-0.21, -0.03, wag * 0.8), r + V(-0.30, 0.02, wag * 1.2), r + V(-0.37, 0.09, wag * 1.5)];
    Pose { chest, hip, head: V(0.27, 1.02, 0.02), fwd, up, side, legs: [back(0.125), back(-0.125), front(0.105), front(-0.105)], tail, open, mouth, flap: 0.0, view: 0.75 }
}

/// A pose on the way from `a` to `b`.
fn between(a: &Pose, b: &Pose, t: f32) -> Pose {
    let f = |x: f32, y: f32| lerp(x, y, t);
    let mut p = a.clone();
    (p.chest, p.hip, p.head) = (mix(a.chest, b.chest, t), mix(a.hip, b.hip, t), mix(a.head, b.head, t));
    p.fwd = mix(a.fwd, b.fwd, t).norm();
    p.up = mix(a.up, b.up, t);
    p.up = (p.up - p.fwd * p.up.dot(p.fwd)).norm();
    p.side = p.fwd.cross(p.up);
    for i in 0..4 {
        let (x, y) = (a.legs[i], b.legs[i]);
        p.legs[i] = Leg { top: mix(x.top, y.top, t), mid: mix(x.mid, y.mid, t), low: mix(x.low, y.low, t), paw: mix(x.paw, y.paw, t), hind: x.hind };
    }
    for i in 0..5 { p.tail[i] = mix(a.tail[i], b.tail[i], t); }
    (p.open, p.mouth, p.flap, p.view) = (f(a.open, b.open), f(a.mouth, b.mouth), f(a.flap, b.flap), f(a.view, b.view));
    p
}

// ---------- the body ----------
const PARTS: usize = 6;
const TORSO: usize = 0;
const SKULL: usize = 1;
const MUZZLE: usize = 2;
const EAR: usize = 3;
const LEG: usize = 4;
const TAIL: usize = 5;
const EYE: V = V(0.176, 0.050, 0.112);
const EYE_R: f32 = 0.066;

pub struct Dog { p: Pose, eye: V }

impl Dog {
    fn local(&self, p: V) -> V { let q = p - self.p.head; V(q.dot(self.p.fwd), q.dot(self.p.up), q.dot(self.p.side)) }
    fn world(&self, v: V) -> V { self.p.fwd * v.0 + self.p.up * v.1 + self.p.side * v.2 }

    /// Distance to the skin of each part.
    fn parts(&self, p: V) -> [f32; PARTS] {
        let s = &self.p;
        let mut d = [9.0; PARTS];
        let mid = (s.chest + s.hip) * 0.5;
        d[TORSO] = smin(egg(p, s.chest, V(0.215, 0.215, 0.185)), egg(p, s.hip, V(0.205, 0.195, 0.180)), 0.16);
        d[TORSO] = smin(d[TORSO], limb(p, s.chest, s.hip, 0.185, 0.17), 0.10);
        d[TORSO] = smin(d[TORSO], ball(p, mid + V(0.0, -0.03, 0.0), 0.18), 0.12);
        let neck = s.head - s.fwd * 0.07 - s.up * 0.08;
        d[TORSO] = smin(d[TORSO], limb(p, s.chest + V(0.05, 0.06, 0.0), neck, 0.17, 0.15), 0.10);
        // Head, in its own axes. Left and right are mirrored.
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        if h.len() < 0.75 {
            let mut k = egg(m, V(-0.01, 0.045, 0.0), V(0.205, 0.200, 0.205));
            k = smin(k, egg(m, V(0.045, -0.045, 0.095), V(0.135, 0.120, 0.105)), 0.10);
            k = smin(k, egg(m, V(0.125, 0.125, 0.075), V(0.075, 0.050, 0.065)), 0.07);
            // Lids: a soft ring round each eye that closes when it blinks.
            k = smin(k, ball(m, EYE, EYE_R + 0.011), 0.035);
            let q = m - EYE;
            let out = self.eye;
            let a = q.dot(out);
            let v = q - out * a;
            let tall = (0.045 * s.open).max(0.0006);
            let hole = (V(v.dot(V(-out.2, 0.0, out.0).norm()) / 0.056, v.1 / tall, 0.0).len() - 1.0) * tall.min(0.05);
            if a > 0.0 { k = smax(k, -hole, 0.012); }
            d[SKULL] = k;
            let drop = 0.045 * s.mouth;
            let mut z = limb(m, V(0.12, -0.055, 0.0), V(0.250, -0.066, 0.0), 0.112, 0.077);
            z = smin(z, egg(m, V(0.248, -0.088, 0.038), V(0.070, 0.046, 0.048)), 0.045);
            let jaw = limb(m, V(0.10, -0.120, 0.0), V(0.235, -0.132 - drop, 0.0), 0.070, 0.046);
            // The line of the mouth, open when it pants.
            let smile = -0.124 - drop * 0.4 + 0.5 * m.2 * m.2 - 0.10 * (m.0 - 0.27).max(-0.12).min(0.0);
            let line = smax((m.1 - smile).abs() - 0.0015 - drop * 0.62, 0.16 - m.0, 0.01);
            d[MUZZLE] = smax(smin(z, jaw, 0.018), -line, 0.012);
            // Ears: a soft fold at the top, then a flat drop that hangs and flaps.
            let lift = s.flap * 2.2;
            let hinge = V(-0.030, 0.150, 0.175);
            let q = m - hinge;
            let (c, i) = ((lift - 0.10).cos(), (lift - 0.10).sin());
            let q = V(q.0, q.1 * c + q.2 * i, q.2 * c - q.1 * i);
            let wide = 0.078 + 0.022 * step(0.0, -0.18, q.1);
            let drop = egg(q, V(0.012, -0.125, 0.040), V(wide, 0.165, 0.030));
            d[EAR] = smin(drop, egg(m, V(-0.030, 0.145, 0.150), V(0.070, 0.042, 0.075)), 0.05);
        } else {
            // Far away: only a safe distance to the ball the head fits in.
            d[SKULL] = h.len() - 0.55;
        }
        for l in &s.legs {
            let k = if l.hind {
                let sit = l.mid.0 > l.top.0 + 0.05 && l.low.1 < 0.09;
                let (a, b) = if sit { (0.150, 0.115) } else { (0.135, 0.082) };
                let k = smin(limb(p, l.top, l.mid, a, b), limb(p, l.mid, l.low, b * 0.95, 0.050), 0.05);
                smin(k, limb(p, l.low, l.paw, 0.050, 0.052), 0.03)
            } else {
                let k = smin(limb(p, l.top, l.mid, 0.105, 0.075), limb(p, l.mid, l.low, 0.074, 0.056), 0.05);
                smin(k, limb(p, l.low, l.paw, 0.055, 0.054), 0.03)
            };
            let mut paw = egg(p, l.paw + V(0.030, 0.0, 0.0), V(0.082, 0.050, 0.066));
            for z in [-0.040, -0.014, 0.014, 0.040] {
                paw = smin(paw, ball(p, l.paw + V(0.092 - (z as f32).abs() * 0.5, -0.012, z), 0.027), 0.016);
            }
            d[LEG] = d[LEG].min(smin(k, paw, 0.035));
        }
        for i in 0..4 {
            d[TAIL] = smin(d[TAIL], limb(p, s.tail[i], s.tail[i + 1], 0.044 - i as f32 * 0.007, 0.037 - i as f32 * 0.007), 0.03);
        }
        d
    }

    fn join(d: &[f32; PARTS]) -> f32 {
        let head = smin(smin(d[SKULL], d[MUZZLE], 0.045), d[EAR], 0.022);
        let body = smin(smin(d[TORSO], d[LEG], 0.065), d[TAIL], 0.05);
        smin(body, head, 0.045)
    }

}

impl Animal for Dog {
    fn view(&self) -> f32 { self.p.view }
    fn skin(&self, p: V) -> f32 { Dog::join(&self.parts(p)) }
    /// Bare things: 1 eye, 2 nose, 3 collar, 4 tag, 5 tongue, 6 inside of the mouth.
    fn bare(&self, p: V) -> (f32, u8) {
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        let mut out = (9.0f32, 0u8);
        let mut put = |d: f32, id: u8| if d < out.0 { out = (d, id) };
        if h.len() < 0.6 {
            put(ball(m, EYE, EYE_R), 1);
            let n = smin(egg(m, V(0.328, -0.030, 0.0), V(0.040, 0.037, 0.054)), egg(m, V(0.330, -0.040, 0.026), V(0.036, 0.029, 0.030)), 0.02);
            put(smax(n, -egg(m, V(0.368, -0.040, 0.024), V(0.018, 0.010, 0.010)), 0.008), 2);
            let drop = 0.045 * self.p.mouth;
            if self.p.mouth > 0.2 {
                let q = V(h.0, h.1, h.2);
                put(smin(egg(q, V(0.225, -0.122 - drop, 0.0), V(0.095, 0.014, 0.040)), egg(q, V(0.300, -0.140 - drop * 1.7, 0.0), V(0.028, 0.012 + 0.036 * self.p.mouth, 0.034)), 0.03), 5);
            }
            put(egg(m, V(0.17, -0.115, 0.0), V(0.115, 0.050, 0.062)), 6);
        } else {
            put(h.len() - 0.45, 0);
        }
        let neck = self.p.head - self.p.fwd * 0.07 - self.p.up * 0.08;
        let low = self.p.chest + V(0.05, 0.06, 0.0);
        let ax = (neck - low).norm();
        let c = low + (neck - low) * 0.50;
        let q = p - c;
        let y = q.dot(ax);
        let r = (q - ax * y).len();
        let ring = smax((r - 0.212).abs() - 0.014, y.abs() - 0.028, 0.012);
        put(ring, 3);
        let front = (self.p.fwd - ax * self.p.fwd.dot(ax)).norm();
        put(smax(ball(p, c + front * 0.262 - ax * 0.060, 0.046), (p - c - front * 0.266).dot(front).abs() - 0.009, 0.006), 4);
        out
    }

    /// Fur at a point close to the skin: length, colour, and the way it is combed.
    fn coat(&self, p: V, n: V) -> (f32, V, V) {
        let d = self.parts(p);
        let mut w = d.map(|x| (-x.max(-0.05) * 45.0).exp());
        let sum: f32 = w.iter().sum();
        w.iter_mut().for_each(|x| *x /= sum);
        let h = self.local(p);
        let gold = V(0.44, 0.170, 0.045);
        let light = V(0.62, 0.315, 0.120);
        let cream = V(0.80, 0.66, 0.49);
        let dark = V(0.20, 0.066, 0.018);
        let rough = noise(p * 14.0) - 0.5;
        // Down the sides the coat gets paler; chest, belly, paws and tail tip are cream.
        let s = &self.p;
        let axis = (s.chest - s.hip).norm();
        let high = (p - s.hip - axis * (p - s.hip).dot(axis)).dot(V(-axis.1, axis.0, 0.0));
        let front = step(0.10, 0.24, (p - s.chest).dot((axis + V(0.6, -0.1, 0.0)).norm()) + rough * 0.06);
        let belly = step(-0.03, -0.16, high + rough * 0.06);
        let mut torso = mix(mix(light, gold, step(-0.10, 0.12, high + rough * 0.05)), cream, front.max(belly));
        torso = mix(torso, dark, 0.35 * step(0.13, 0.23, high));
        let blaze = step(0.046, 0.022, h.2.abs() - 0.05 * step(0.10, 0.22, h.0) + rough * 0.02) * step(-0.06, 0.06, h.0);
        let under = step(-0.045, -0.115, h.1 + rough * 0.04);
        let skull = mix(mix(gold, dark, 0.35 * step(0.13, 0.24, h.1)), cream, blaze.max(under));
        let near_eye = (V(h.0, h.1, h.2.abs()) - EYE).len();
        let skull = mix(V(0.055, 0.022, 0.012), skull, step(0.062, 0.080, near_eye));
        let lips = step(0.016, 0.003, (h.1 + 0.124 + 0.018 * s.mouth - 0.5 * h.2 * h.2 + 0.10 * (h.0 - 0.27).max(-0.12).min(0.0)).abs()) * step(0.14, 0.18, h.0);
        let muzzle = mix(mix(cream, V(0.93, 0.83, 0.70), 0.6), V(0.07, 0.035, 0.03), 0.8 * lips);
        let ear = mix(gold, dark, 0.55 + 0.35 * step(0.05, -0.12, h.1));
        let paw = step(0.26, 0.14, p.1 + rough * 0.06);
        let leg = mix(light, cream, paw);
        let tail = mix(mix(gold, light, 0.4), cream, step(0.34, 0.14, (p - s.tail[4]).len() + rough * 0.05));
        let col = torso * w[0] + skull * w[1] + muzzle * w[2] + ear * w[3] + leg * w[4] + tail * w[5];
        let mut long = 0.078 * w[0] + 0.036 * w[1] + 0.015 * w[2] + 0.050 * w[3] + 0.038 * w[4] + 0.098 * w[5];
        long += 0.030 * front * w[0];
        long *= lerp(0.10, 1.0, step(0.072, 0.135, near_eye)) * lerp(0.15, 1.0, step(0.050, 0.11, (h - V(0.325, -0.032, 0.0)).len()));
        long *= step(-0.005, 0.07, p.1) * 0.75 + 0.25;
        long *= 0.82 + 0.36 * noise(p * 9.0 + V(5.0, 2.0, 8.0));
        let back = self.world((h - V(0.36, -0.02, 0.0)).norm());
        let tail_dir = (s.tail[4] - s.tail[1]).norm();
        let comb = (V(-axis.0, -axis.1, 0.0) * 0.9 + V(0.0, -0.75, 0.0)) * w[0] + back * w[1] + back * w[2] + (V(0.0, -1.0, 0.0) - self.p.fwd * 0.15) * w[3] + V(-0.15, -1.0, 0.0) * w[4] + (tail_dir + V(-0.3, -0.5, 0.0)) * w[5];
        let curl = V(noise(p * 6.0) - 0.5, noise(p * 6.0 + V(9.0, 1.0, 4.0)) - 0.5, noise(p * 6.0 + V(3.0, 7.0, 2.0)) - 0.5);
        let c = comb + curl * 1.1;
        (long.max(0.002), col, (c - n * c.dot(n)).norm())
    }
    fn bump(&self, p: V, id: u8, n: V) -> V {
        if id != 2 { return n; }
        (n + V(noise(p * 120.0) - 0.5, noise(p * 120.0 + V(4.0, 4.0, 4.0)) - 0.5, noise(p * 120.0 + V(9.0, 1.0, 1.0)) - 0.5) * 0.30).norm()
    }
    fn paint(&self, p: V, id: u8, l: &Lamp) -> V {
        let h = self.local(p);
        match id {
            1 => {
                let q = (h - V(EYE.0, EYE.1, EYE.2 * h.2.signum())).norm();
                let g = V(self.eye.0, self.eye.1, self.eye.2 * h.2.signum());
                let look = (g * 0.42 + V(1.0, 0.0, 0.0) * 0.62).norm();
                let a = q.dot(look).clamp(-1.0, 1.0).acos();
                let fibres = noise(q * 26.0) * 0.5 + noise(q * 60.0) * 0.4;
                let iris = mix(V(0.11, 0.036, 0.009), V(0.030, 0.010, 0.004), step(0.60, 0.95, a)) * (0.5 + 0.7 * fibres);
                let mut c = mix(V(0.003, 0.002, 0.002), iris, step(0.52, 0.66, a));
                c = mix(c, V(0.012, 0.006, 0.004), step(0.92, 1.05, a));
                c = mix(c, V(0.52, 0.42, 0.36), step(1.16, 1.28, a));
                // Light passes through and glows on the far side of the iris.
                let key = V(l.key.dot(self.p.fwd), l.key.dot(self.p.up), l.key.dot(self.p.side));
                let glow = (-(q.dot(key))).max(0.0) * step(1.1, 0.7, a) * step(0.55, 0.66, a);
                let lid = step(-0.050, -0.005, -(h.1 - EYE.1) + 0.034 * self.p.open) * 0.6 + 0.4;
                (c * l.dif * 1.1 + V(0.30, 0.12, 0.03) * glow * 0.8) * lid + l.sky * l.fres * 0.5 + WHITE * (l.window(0.03) * 1.25) + V(0.5, 0.6, 0.8) * (0.35 * step(0.90, 0.97, l.r.dot(l.rim)))
            }
            2 => V(0.016, 0.013, 0.014) * l.dif + l.sky * (l.fres * 0.35 + 0.012) + WHITE * (l.gloss(70) * 0.55 + l.gloss(8) * 0.035),
            3 => {
                let weave = 0.82 + 0.3 * noise(p * 95.0);
                V(0.018, 0.17, 0.18) * l.dif * weave * self.hollow(p, l.n).max(0.4) + l.sky * l.fres * 0.15 + WHITE * (l.window(0.3) * 0.06)
            }
            4 => V(0.95, 0.62, 0.20) * (l.sky * 0.75 + l.dif * 0.22) + V(1.0, 0.9, 0.7) * (l.window(0.12) * 0.9),
            5 => V(0.62, 0.17, 0.17) * l.dif * (0.9 + 0.3 * noise(p * 60.0)) + WHITE * (l.window(0.25) * 0.16) + l.sky * l.fres * 0.3,
            _ => V(0.035, 0.010, 0.010) * l.dif,
        }
    }
}

pub fn pose(what: &str, v: &[f32]) -> Dog {
    let p = match what {
        "sit" => sit(v[0], v[1], v[2], v[3], v[4]),
        "down" => between(&walk(0.0, false), &sit(0.75, 0.10, 1.0, 0.0, 0.0), v[0]),
        _ => walk(v[0], what == "run"),
    };
    let e = 0.62f32;
    Dog { p, eye: V(e.cos(), 0.05, e.sin()).norm() }
}
