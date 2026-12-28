//! Paperweight: a living glass paperweight with flowers in it. It is in no hurry.
//! Its power is a slow stretch to one side, and the flowers open.

use super::*;
use std::f32::consts::TAU;

#[derive(Clone)]
struct Pose {
    /// The middle of its underside, and its own forward, up and side.
    base: V,
    fwd: V, up: V, side: V,
    /// Ankles and toes; first the side towards +z.
    feet: [(V, V); 2],
    /// Shoulder, elbow and hand in its own axes.
    arms: [[V; 3]; 2],
    /// How far the top leans to the side.
    lean: f32,
    open: f32, mouth: f32, view: f32,
    /// How large its sheets of paper are, and how wide the flowers are open.
    paper: f32, bloom: f32,
}

const LIFT: f32 = 0.085;
const TALL: f32 = 0.80;
const EYE: (f32, f32) = (0.548, 0.108);
const EYE_R: f32 = 0.056;
/// The eyes are flat like buttons.
const FLAT: f32 = 1.55;

fn arm(z: f32, out: f32, swing: f32) -> [V; 3] {
    let s = V(0.02, 0.300, 0.285 * z);
    let e = s + V(0.5 * swing, -0.045 + 0.04 * out, (0.055 + 0.02 * out) * z);
    [s, e, e + V(0.02 + swing, -0.062 + 0.10 * out, (0.012 + 0.05 * out) * z)]
}

fn walk(t: f32, run: bool) -> Pose {
    let (stride, lift, stance) = if run { (0.24, 0.075, 0.46) } else { (0.17, 0.045, 0.62) };
    let c = (t * TAU).cos();
    let hop = if run { 0.030 + 0.022 * (t * 2.0 * TAU - 0.4).sin() } else { 0.018 + 0.006 * (t * 2.0 * TAU + 0.6).sin() };
    // It rocks from foot to foot: over the one that stands.
    let roll = if run { 0.085 } else { 0.075 } * (t * TAU - 0.55).sin();
    let (fwd, up, side) = turned(0.42 - 0.10 * c, if run { -0.10 } else { -0.03 }, roll);
    let feet = [1.0f32, -1.0].map(|z| {
        let u = (t + if z > 0.0 { 0.0 } else { 0.5 }).rem_euclid(1.0);
        let (dx, dy) = tread(u, stance);
        let pitch = if u < stance { 0.25 * step(0.25, 0.0, u / stance) - 0.45 * step(0.70, 1.0, u / stance) } else { lerp(-0.45, 0.25, step(0.1, 0.95, (u - stance) / (1.0 - stance))) };
        let a = V(0.005 + dx * stride, 0.050 + dy * lift + (-pitch).max(0.0) * 0.05, 0.128 * z);
        (a, a + V(0.080 * pitch.cos(), 0.080 * pitch.sin() - 0.008, 0.014 * z))
    });
    let arms = [1.0f32, -1.0].map(|z| arm(z, if run { 0.75 } else { 0.25 }, -0.05 * c * z));
    Pose { base: V(0.0, LIFT + hop, 0.0), fwd, up, side, feet, arms, lean: 0.03 * (t * TAU - 1.3).sin(), open: 1.0, mouth: if run { 0.35 } else { 0.0 }, view: 0.42, paper: 0.0, bloom: 0.55 }
}

fn stand(yaw: f32, pitch: f32, open: f32, wag: f32, mouth: f32) -> Pose {
    let (fwd, up, side) = turned(yaw, (pitch - 0.12) * 0.42, 0.35 * wag);
    // The feet follow the body less than all the way.
    let y = lerp(0.75, yaw, 0.55);
    let (f, s) = (V(y.cos(), 0.0, y.sin()), V(-y.sin(), 0.0, y.cos()));
    let feet = [1.0f32, -1.0].map(|z| { let a = s * (0.130 * z) + f * 0.030 + V(0.0, 0.055, 0.0); (a, a + f * 0.080 + s * (0.018 * z) - V(0.0, 0.008, 0.0)) });
    let glad = (mouth * 2.0).min(1.0);
    let arms = [arm(1.0, 0.15 + glad * (0.9 + 2.5 * wag), 0.01), arm(-1.0, 0.15 + glad * (0.9 - 2.5 * wag), 0.01)];
    Pose { base: V(0.0, LIFT + 0.006, 0.0), fwd, up, side, feet, arms, lean: 0.25 * wag, open, mouth, view: 0.75, paper: 1.0, bloom: 0.55 + 0.2 * glad }
}

fn between(a: &Pose, b: &Pose, t: f32) -> Pose {
    let mut p = a.clone();
    p.base = mix(a.base, b.base, t);
    (p.fwd, p.up, p.side) = turning((a.fwd, a.up), (b.fwd, b.up), t);
    for i in 0..2 {
        p.feet[i] = (mix(a.feet[i].0, b.feet[i].0, t), mix(a.feet[i].1, b.feet[i].1, t));
        for k in 0..3 { p.arms[i][k] = mix(a.arms[i][k], b.arms[i][k], t); }
    }
    let l = |x: f32, y: f32| lerp(x, y, t);
    (p.lean, p.open, p.mouth, p.view, p.paper, p.bloom) = (l(a.lean, b.lean), l(a.open, b.open), l(a.mouth, b.mouth), l(a.view, b.view), l(a.paper, b.paper), l(a.bloom, b.bloom));
    p
}

// What a point can belong to.
const EYEBALL: u8 = 1;
const LID: u8 = 2;
const MOUTH: u8 = 3;
const STEM: u8 = 4;
const PETAL: u8 = 5;
const HEART: u8 = 6;
const PAPER: u8 = 7;
const BUBBLE: u8 = 8;
const GLASS: u8 = 20;

struct Flower { root: V, head: V, face: V, size: f32, petals: f32, color: V }

pub struct Paperweight { p: Pose, eyes: V, flowers: Vec<Flower> }

/// The dome: round on top, a little fuller below, flat underneath.
fn dome(q: V) -> f32 {
    let r = V(q.0, 0.0, q.2).len();
    let top = egg(q, V(0.0, 0.430, 0.0), V(0.330, TALL - 0.430, 0.330));
    let (x, y) = (r - 0.338 + 0.022 * (q.1 * 2.5).clamp(0.0, 1.0) + 0.115, (q.1 - 0.190).abs() - 0.190 + 0.115);
    let low = V(x.max(0.0), y.max(0.0), 0.0).len() + x.max(y).min(0.0) - 0.115;
    smin(top, low, 0.10)
}

impl Paperweight {
    fn new(p: Pose) -> Self {
        // Where the front of the dome is at the height of the eyes.
        let (mut a, mut b) = (0.0f32, 0.5f32);
        for _ in 0..24 { let m = (a + b) * 0.5; if dome(V(m, EYE.0, EYE.1)) < 0.0 { a = m } else { b = m } }
        let k = p.bloom;
        let f = |x: f32, y: f32, z: f32, lean: f32, size: f32, petals: f32, color: V| Flower { root: V(x * 0.7, 0.10, z * 0.55), head: V(x, y, z), face: V(0.80, 0.55 + 0.1 * k, lean).norm(), size: size * lerp(0.86, 1.22, k), petals, color };
        let flowers = vec![
            f(0.150, 0.308, -0.005, 0.05, 0.066, 6.0, V(0.84, 0.075, 0.012)),
            f(0.145, 0.225, -0.135, -0.35, 0.052, 5.0, V(0.200, 0.040, 0.520)),
            f(0.150, 0.235, 0.140, 0.35, 0.056, 7.0, V(0.95, 0.480, 0.012)),
            f(-0.030, 0.300, -0.185, -0.40, 0.044, 5.0, V(0.88, 0.200, 0.330)),
            f(-0.040, 0.310, 0.180, 0.40, 0.042, 5.0, V(0.260, 0.080, 0.600)),
        ];
        Paperweight { eyes: V((a + b) * 0.5 - 0.022, EYE.0, EYE.1), p, flowers }
    }
    /// Its own axes: forward, up, side, with the lean taken out.
    fn own(&self, p: V) -> V {
        let q = p - self.p.base;
        let (x, y, z) = (q.dot(self.p.fwd), q.dot(self.p.up), q.dot(self.p.side));
        let h = (y / TALL).clamp(0.0, 1.35);
        V(x, y, z - self.p.lean * h * h)
    }
    /// From the middle of the nearer eye, stretched so that the eye is a ball.
    fn eye(&self, q: V) -> V {
        let m = V(q.0, q.1, q.2.abs()) - self.eyes;
        // It looks a little outwards, along the curve of the glass.
        let (c, s) = (0.955, 0.295);
        V((m.0 * c + m.2 * s) * FLAT, m.1, m.2 * c - m.0 * s)
    }
    /// How much slower to go because leaning stretches space.
    fn slow(&self) -> f32 { 0.95 / (1.0 + 2.0 * self.p.lean.abs()) }
    fn limbs(&self, p: V, q: V) -> f32 {
        let mut k = 9.0f32;
        for a in &self.p.arms { k = k.min(smin(limb(q, a[0], a[1], 0.060, 0.054), limb(q, a[1], a[2], 0.056, 0.058), 0.06)); }
        for &(a, t) in &self.p.feet {
            let hip = V(a.0 * 0.45, self.p.base.1 + 0.040, a.2);
            let foot = smin(limb(p, hip, a, 0.060, 0.050), limb(p, a, t, 0.050, 0.046), 0.03);
            k = k.min(smax(foot, 0.004 - p.1, 0.012));
        }
        k
    }
    fn petals(&self, q: V, f: &Flower) -> (f32, f32) {
        let u = f.face;
        let x = V(0.0, 0.0, 1.0).cross(u).norm();
        let z = x.cross(u);
        let d = q - f.head;
        let (a, y, b) = (d.dot(x), d.dot(u), d.dot(z));
        let ang = b.atan2(a);
        let n = f.petals;
        let r = V(a, b, 0.0).len();
        let cup = lerp(1.05, 0.16, self.p.bloom);
        let one = |turn: f32, size: f32, cup: f32| {
            let seg = TAU / n;
            let t = (ang + turn).rem_euclid(seg) - seg * 0.5;
            let (l, w) = (r * t.cos(), r * t.sin());
            // Out along the petal, which bends up like a cup.
            let (cx, cy) = (l * cup.cos() + y * cup.sin(), y * cup.cos() - l * cup.sin());
            let v = V(cx / size, w / size, 0.0);
            let bow = cy - 0.35 * (v.0 - 0.5).powi(2) * size * 0.6 + 0.5 * w * w / size;
            egg(V(cx, bow, w), V(size * 0.56, 0.0, 0.0), V(size * 0.50, size * 0.085, size * 0.330 * (6.0 / n).sqrt())) * 0.75
        };
        (one(0.0, f.size, cup).min(one(TAU / n * 0.5, f.size * 0.74, cup + 0.40)), r / f.size)
    }
    fn mound(&self, q: V) -> f32 { egg(q, V(0.0, 0.070, 0.0), V(0.268, 0.090, 0.268)).max(0.012 - q.1) - 0.010 * noise(q * 14.0) }

    /// Things in the glass.
    fn within(&self, q: V, put: &mut dyn FnMut(f32, u8)) {
        let d = dome(q);
        if d > 0.02 { return put(d + 0.002, STEM); }
        if q.1 > 0.46 { put(q.1 - 0.42, STEM) } else {
            for f in &self.flowers {
                let mid = mix(f.root, f.head, 0.5) + V(-0.030, 0.0, 0.0);
                let neck = f.head - f.face * 0.006;
                put(limb(q, f.root, mid, 0.0060, 0.0050).min(limb(q, mid, neck, 0.0050, 0.0044)), STEM);
                // Two leaves.
                for s in [-1.0f32, 1.0] {
                    let w = V(0.35, 0.75, 0.9 * s).norm();
                    let e = q - mix(f.root, mid, 0.55) - w * 0.034;
                    let n = V(0.8, -0.45, 0.0);
                    let n = (n - w * n.dot(w)).norm();
                    put(egg(V(e.dot(w), e.dot(n) - 4.0 * e.dot(w).powi(2), e.dot(w.cross(n))), V(0.0, 0.0, 0.0), V(0.037, 0.0040, 0.0125)) * 0.8, STEM);
                }
                let near = (q - f.head).len() - f.size * 1.15;
                if near > 0.02 { put(near, PETAL); } else {
                    put(self.petals(q, f).0, PETAL);
                    put(egg(q, f.head + f.face * 0.006, V(1.0, 1.0, 1.0) * (f.size * 0.25)), HEART);
                }
            }
        }
        for (x, y, z, r) in [(0.10, 0.42, 0.205, 0.0060), (0.02, 0.62, -0.150, 0.0075), (0.05, 0.69, 0.070, 0.0050), (0.12, 0.40, -0.190, 0.0045), (-0.05, 0.52, 0.180, 0.0055), (0.0, 0.70, -0.04, 0.0040)].into_iter() {
            put(ball(q, V(x, y, z), r), BUBBLE);
        }
    }
    /// The curve of the mouth: distance in the plane of the face.
    fn lips(&self, q: V) -> f32 {
        let (y, z) = (q.1 - 0.436, q.2.abs());
        let o = self.p.mouth;
        let end = V((z - 0.052).max(0.0), y - 0.016, 0.0).len();
        let top = 0.0042 + 5.0 * z * z;
        let low = -0.0036 - 0.044 * o * (1.0 - (z / 0.052).powi(2)).max(0.0) + 5.0 * z * z;
        let d = (y - top).max(low - y) * 0.85;
        if z > 0.052 { end - 0.0040 } else { d }
    }
    fn sheets(&self, p: V) -> f32 {
        if self.p.paper < 0.05 { return 9.0; }
        let mut k = 9.0f32;
        for (i, (a, x, z)) in [(0.62f32, 0.03, 0.05), (0.98, -0.02, 0.02)].into_iter().enumerate() {
            let q = p - V(x, 0.0022 + 0.0035 * i as f32, z);
            let q = V(q.0 * a.cos() + q.2 * a.sin(), q.1, q.2 * a.cos() - q.0 * a.sin());
            // One corner curls up.
            let c = ((q.0 / 0.30 + q.2 / 0.40) - 1.1).max(0.0);
            let e = V(q.0.abs() - 0.300 * self.p.paper, (q.1 - 0.09 * c * c).abs() - 0.0012, q.2.abs() - 0.400 * self.p.paper);
            k = k.min(V(e.0.max(0.0), e.1.max(0.0), e.2.max(0.0)).len() - 0.0008);
        }
        k * 0.9
    }
}

impl Animal for Paperweight {
    fn view(&self) -> f32 { self.p.view }
    fn density(&self) -> f32 { 120.0 }
    fn skin(&self, p: V) -> f32 { self.mound(self.own(p)) * self.slow() }
    fn reach(&self, _p: V) -> f32 { 0.045 }
    fn solid(&self, p: V) -> f32 {
        let q = self.own(p);
        let mut k = self.mound(q);
        self.within(q, &mut |d, id| if id != BUBBLE { k = k.min(d.max(-0.01)) });
        k
    }

    fn bare(&self, p: V) -> (f32, u8) {
        let mut out = (self.sheets(p), PAPER);
        let q = self.own(p);
        let mut put = |d: f32, id: u8| if d < out.0 { out = (d, id) };
        let far = V(q.0, q.1 - 0.40, q.2).len() - 0.55;
        if far > 0.05 { put(far, STEM); return out; }
        let k = self.slow();
        self.within(q, &mut |d, id| put(d * k, id));
        if q.0 > 0.0 && q.1 > 0.30 {
            let m = self.eye(q);
            let k = k / FLAT.sqrt();
            put((m.len() - EYE_R) * k, EYEBALL);
            // The lids: caps on the eyeball, the upper one half down.
            let o = self.p.open;
            let cut = |a: f32| m.1 * a.cos() - m.0 * a.sin() + 0.20 * m.2;
            let shell = m.len() - EYE_R - 0.0055;
            let glad = (self.p.mouth * 1.4).min(1.0);
            put(smax(shell, -cut(lerp(-0.62, 0.34, o)), 0.005) * k * 0.9, LID);
            put(smax(shell + 0.0010, cut(lerp(-0.72, -0.62 + 0.22 * glad, o)), 0.005) * k * 0.9, LID);
            put(smax(dome(q).abs() - 0.0055, self.lips(q), 0.003) * k * 0.8, MOUTH);
        }
        out
    }

    fn glass(&self, p: V) -> (f32, u8) {
        let q = self.own(p);
        (smin(dome(q), self.limbs(p, q), 0.035) * self.slow(), GLASS)
    }
    fn bends(&self, _id: u8) -> f32 { 1.22 }
    fn cloud(&self, p: V, _id: u8) -> (V, f32) {
        let q = self.own(p);
        let part = step(0.0, 0.05, dome(q));
        let up = step(0.05, 0.80, q.1);
        let c = mix(V(0.050, 0.330, 0.300), V(0.300, 0.740, 0.655), up);
        // Light gathers low down on the far side from the window.
        let (s, k) = (self.p.view.sin(), self.p.view.cos());
        let d = p - self.p.base - V(k * 0.170 - s * 0.10, 0.215, -s * 0.170 - k * 0.10);
        let spark = step(0.17, 0.02, V(d.0, d.1 * 0.8, d.2).len()) * (1.0 - part);
        // Clear in front of the flowers, milky above.
        let k = lerp(lerp(0.32, 2.5, step(0.33, 0.55, q.1)), 9.0, part);
        (mix(c, V(0.72, 1.05, 0.92), spark), k + 1.6 * spark)
    }
    fn clear(&self, p: V, _id: u8, l: &Lamp) -> (V, f32) {
        let q = self.own(p);
        let part = step(0.0, 0.035, dome(q));
        let edge = l.fres.min(1.0);
        let shine = l.window(0.035);
        // Skin of the glass: a little milk that takes the light, more on hands and feet.
        let up = step(0.10, 0.70, q.1);
        let milk = mix(V(0.075, 0.340, 0.315), V(0.250, 0.600, 0.540), up);
        let blush = step(0.052, 0.010, V(0.0, (q.1 - 0.452) * 1.35, q.2.abs() - 0.168).len()) * step(0.0, 0.1, q.0);
        let milk = mix(milk, V(0.95, 0.26, 0.25), 0.85 * blush);
        let k = (0.07 + 0.17 * up).max(0.84 * part).max(0.40 * blush);
        // Seen along the surface the glass is thick and dark.
        let along = ((edge - 0.04).max(0.0) / 0.96).powf(0.2);
        let thick = step(0.45, 0.95, along) * (1.0 - part) * 0.62;
        let c = milk * l.dif * k + mix(V(0.012, 0.135, 0.130), V(0.05, 0.30, 0.28), up) * thick + l.sky * (0.75 * edge) + WHITE * (shine * 1.05 + l.gloss(60) * 0.4) + V(0.55, 0.80, 0.85) * (0.30 * step(0.86, 0.96, l.r.dot(l.rim)));
        let a = (k + thick + 0.62 * edge + 0.85 * shine + 0.25 * step(0.86, 0.96, l.r.dot(l.rim))).min(1.0);
        (c * (1.0 / a.max(0.05)), a)
    }

    fn coat(&self, p: V, n: V) -> (f32, V, V) {
        let q = self.own(p);
        let c = mix(V(0.050, 0.150, 0.030), V(0.190, 0.360, 0.070), noise(q * 22.0));
        let r = V(noise(p * 40.0) - 0.5, 0.35, noise(p * 40.0 + V(3.0, 7.0, 2.0)) - 0.5);
        ((0.016 + 0.016 * noise(q * 30.0)) * step(0.045, 0.085, q.1).max(0.28), mix(V(0.050, 0.030, 0.014), c, step(0.030, 0.075, q.1 + 0.02 * noise(q * 25.0))), (r - n * r.dot(n)).norm())
    }
    fn bump(&self, p: V, id: u8, n: V) -> V {
        let r = |k: f32| V(noise(p * k) - 0.5, noise(p * k + V(4.0, 4.0, 4.0)) - 0.5, noise(p * k + V(9.0, 1.0, 1.0)) - 0.5);
        match id { HEART => (n + r(330.0) * 0.9).norm(), PETAL => (n + r(120.0) * 0.12).norm(), _ => n }
    }
    fn paint(&self, p: V, id: u8, l: &Lamp) -> V {
        let q = self.own(p);
        let glow = step(0.62, 1.0, self.p.bloom);
        let hollow = self.hollow(p, l.n).max(0.35);
        match id {
            EYEBALL => {
                let m = self.eye(q);
                let a = m.norm().dot(V(0.985, -0.06, -0.12).norm()).clamp(-1.0, 1.0).acos();
                let fibres = 0.7 + 0.6 * noise(m.norm() * 30.0);
                let iris = mix(V(0.26, 0.135, 0.045), V(0.115, 0.050, 0.018), step(0.35, 0.65, a)) * fibres;
                let lid = 0.50 + 0.50 * step(0.022, -0.012, m.1 - 0.012 * self.p.open);
                // The lid keeps the window out of its eyes, so they get a light of their own.
                let spot = step(0.0110, 0.0075, V(0.0, m.1 - 0.004, m.2 + 0.024).len()).max(0.5 * step(0.0065, 0.0040, V(0.0, m.1 + 0.020, m.2 - 0.004).len())) * step(0.45, 0.65, self.p.open);
                l.eye(a * 1.16, 0.62, iris, V(0.86, 0.86, 0.82), 0.14, lid) * (1.0 - spot) + WHITE * (1.05 * spot)
            }
            LID => {
                let m = self.eye(q);
                let c = mix(V(0.085, 0.340, 0.310), V(0.215, 0.560, 0.500), step(-0.03, 0.05, m.1));
                // A dark line of lashes along the edge.
                let cut = |a: f32| m.1 * a.cos() - m.0 * a.sin() + 0.20 * m.2;
                let c = mix(c, V(0.010, 0.030, 0.030), step(0.0075, 0.0035, cut(lerp(-0.62, 0.34, self.p.open)).abs()) * step(0.02, 0.035, m.0));
                c * l.dif * 1.05 + l.sky * (l.fres * 0.7 + 0.02) + WHITE * (l.window(0.06) * 0.45 + l.gloss(20) * 0.12)
            }
            MOUTH => {
                let z = q.2.abs();
                let tongue = step(0.030, 0.018, V(q.1 - 0.412 + 0.018 * self.p.mouth, z * 0.6, 0.0).len()) * step(0.2, 0.4, self.p.mouth);
                mix(V(0.022, 0.030, 0.034), V(0.55, 0.13, 0.13), tongue) * l.dif + l.sky * (l.fres * 0.4)
            }
            STEM => V(0.085, 0.240, 0.050) * l.dif * hollow + V(0.10, 0.18, 0.05) * (l.gloss(12) * 0.12),
            PETAL => {
                let (mut best, mut c, mut r) = (9.0, WHITE, 0.0);
                for f in &self.flowers { let (d, x) = self.petals(q, f); if (q - f.head).len() < f.size * 1.3 && d < best { (best, c, r) = (d, f.color, x); } }
                let c = mix(c * 0.55, mix(c, WHITE, 0.05), step(0.15, 0.85, r));
                // Thin petals let light through.
                c * l.dif * (hollow * 1.05) + c * 0.32 + c * (0.8 * glow) + WHITE * (l.gloss(10) * 0.05)
            }
            HEART => V(0.90, 0.52, 0.075) * l.dif * hollow + V(0.9, 0.5, 0.1) * (0.10 + 0.9 * glow),
            BUBBLE => l.sky * 0.9 + WHITE * (l.window(0.1) * 0.9) + V(0.20, 0.42, 0.38),
            _ => {
                // Printed lines on the upper sheet.
                let a = 0.98f32;
                let d = p - V(-0.02, 0.0, 0.02);
                let (x, z) = (d.0 * a.cos() + d.2 * a.sin(), d.2 * a.cos() - d.0 * a.sin());
                let row = ((x / 0.042).fract().abs() - 0.5).abs();
                let on = step(0.17, 0.12, row) * step(0.335, 0.330, z.abs()) * step(0.245, 0.240, x.abs()) * step(0.0040, 0.0048, p.1);
                let c = mix(V(0.80, 0.79, 0.75), V(0.40, 0.42, 0.46), on * step(0.30, 0.42, noise(V(z * 28.0, (x / 0.042).floor() * 7.0, 1.0))));
                let under = V(p.0, 0.0, p.2).len();
                c * l.dif * lerp(0.42, 1.0, step(0.18, 0.42, under))
            }
        }
    }
}

pub fn pose(what: &str, v: &[f32]) -> Paperweight {
    let rest = stand(0.75, 0.12, 1.0, 0.0, 0.0);
    Paperweight::new(match what {
        "sit" => stand(v[0], v[1], v[2], v[3], v[4]),
        "down" => between(&walk(0.0, false), &rest, v[0]),
        "power" => {
            let mut b = stand(0.75, 0.16, 0.15, 0.0, 0.12);
            b.lean = 0.300;
            (b.bloom, b.mouth) = (1.0, 0.0);
            // One arm over the top, the other out to the side it leans to.
            b.arms = [[V(0.03, 0.330, 0.285), V(0.05, 0.350, 0.400), V(0.06, 0.395, 0.490)], [V(0.03, 0.420, -0.285), V(0.05, 0.610, -0.375), V(0.06, 0.800, -0.315)]];
            between(&rest, &b, step(0.0, 1.0, v[0]))
        }
        _ => walk(v[0], what == "run"),
    })
}
