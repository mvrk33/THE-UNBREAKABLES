//! The body of a superhero: broad shoulders, muscles, fists, boots, a friendly face, a cape
//! and lightning. A costume (`Costume`) puts its own suit, hair, mask and powers on it.
//! Body axes: x forward, y up, z to the hero's left. The head has axes of its own.
//! Arms, hands, legs and feet: 0 is the hero's left (+z), 1 the right (-z).

use super::*;
use super::moves::Move;
use std::f32::consts::{PI, TAU};

// Shared things without fur. Costumes use 30 and up for their own.
pub const EYEBALL: u8 = 1;
pub const FACE: u8 = 2;
pub const SUIT: u8 = 3;
pub const BOOT: u8 = 4;
pub const SOLE: u8 = 5;
pub const GLOVE: u8 = 6;
pub const CAPE: u8 = 7;
pub const MASK: u8 = 8;
pub const WIRE: u8 = 9;
// Glow round lightning and beams (glass ids; costumes use 60 and up).
pub const HALO: u8 = 50;

pub const EYE_R: f32 = 0.056;

/// How the body is built.
#[derive(Clone, Copy)]
pub struct Build {
    pub woman: bool,
    /// Half the width between the shoulder joints.
    pub shoulder: f32,
    /// Thickness of arms and legs.
    pub arm: f32, pub leg: f32,
    pub waist: f32,
    /// How deep the lines between the muscles are, 0 to 1.
    pub cut: f32,
}
pub const MAN: Build = Build { woman: false, shoulder: 0.200, arm: 1.0, leg: 1.0, waist: 1.0, cut: 1.0 };
pub const GIANT: Build = Build { woman: false, shoulder: 0.224, arm: 1.18, leg: 1.10, waist: 1.08, cut: 1.0 };
pub const WOMAN: Build = Build { woman: true, shoulder: 0.158, arm: 0.76, leg: 0.92, waist: 0.86, cut: 0.55 };

#[derive(Clone, Copy)]
pub struct Face {
    /// Half the width and height of the eyes; lean > 0 lifts the outer corners.
    pub wide: f32, pub tall: f32, pub lean: f32,
    /// How open the mouth is, and how much it smiles more on one side.
    pub mouth: f32, pub smirk: f32,
    /// A square jaw, 0 to 1.
    pub jaw: f32,
    pub skin: V, pub blush: V, pub lip: V, pub iris: V,
    /// 1 lets the lips end at the corners of the mouth, without folds in the cheeks (for a face without a beard).
    pub neat: f32,
    /// Makes the mouth wider (0 as it was, 1 half as wide again).
    pub grin: f32,
}
pub const FAIR: Face = Face { wide: 0.040, tall: 0.031, lean: 0.10, mouth: 0.6, smirk: 0.10, jaw: 0.6, skin: V(0.780, 0.450, 0.310), blush: V(0.88, 0.25, 0.18), lip: V(0.60, 0.170, 0.140), iris: V(0.05, 0.22, 0.45), neat: 0.0, grin: 0.0 };

/// A piece of lightning, beam or rope of light.
#[derive(Clone, Copy)]
pub struct Wire { pub a: V, pub b: V, pub ra: f32, pub rb: f32 }

pub struct Rig {
    pub view: f32, pub zoom: f32, pub build: Build, pub face: Face,
    /// Where the pelvis, the chest (between the shoulders) and the head are.
    pub hip: V, pub chest: V, pub head: V,
    /// Head axes, and torso axes (forward, up, side).
    pub h: (V, V, V), pub t: (V, V, V),
    pub arms: [[V; 3]; 2],
    /// Hands: the way they point, the way the palm looks, and how closed they are (1.45 is a fist).
    pub hands: [(V, V, f32); 2],
    pub legs: [[V; 3]; 2],
    /// The way each foot points.
    pub feet: [V; 2],
    pub eye: V, pub out: V, pub gaze: [V; 2],
    /// How open the eyes are: 0 shut, 1 open.
    pub open: f32,
    /// Extra curl of single fingers (index to little finger), for pointing.
    pub curls: [[f32; 4]; 2],
    /// Lightning, the colour of its core, and its glow: colour, how wide, how dense.
    pub wires: Vec<Wire>, pub core: V, pub halo: (V, f32, f32),
    /// Light that a power throws on the hero: where, colour, how far.
    pub torch: Vec<(V, V, f32)>,
    /// A ball round every eight wires, so that far ones cost little.
    balls: std::sync::OnceLock<Vec<(V, f32)>>,
}

/// The head without its features.
pub fn bust(m: V, jaw: f32) -> f32 {
    let m = V(m.0, m.1, (m.2 * m.2 + 0.0006).sqrt());
    let mut k = egg(m, V(-0.012, 0.050, 0.0), V(0.162, 0.142, 0.143));
    k = smin(k, egg(m, V(0.052, -0.045, 0.0), V(0.102, 0.110, 0.104 + 0.008 * jaw)), 0.07);
    k = smin(k, egg(m, V(0.048, -0.095, 0.060), V(0.062, 0.042, 0.042 + 0.012 * jaw)), 0.05);
    k = smin(k, egg(m, V(0.112, -0.138, 0.0), V(0.036, 0.027, 0.036 + 0.020 * jaw.max(-0.8))), 0.05);
    // Cheekbones and brow.
    k = smin(k, egg(m, V(0.088, -0.036, 0.074), V(0.048, 0.034, 0.036)), 0.04);
    smin(k, limb(m, V(0.128, 0.046, 0.018), V(0.098, 0.050, 0.088), 0.022, 0.020), 0.04)
}
pub fn slope(p: V, f: &dyn Fn(V) -> f32) -> V {
    let e = 0.003;
    let k = [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)];
    k.iter().fold(V(0.0, 0.0, 0.0), |n, &v| n + v * f(p + v * e)).norm()
}
pub fn drum(q: V, u: V, r: f32, h: f32, soft: f32) -> f32 {
    let y = q.dot(u);
    let x = (q - u * y).len();
    let d = (x - r + soft, y.abs() - h + soft);
    V(d.0.max(0.0), d.1.max(0.0), 0.0).len() + d.0.max(d.1).min(0.0) - soft
}
pub fn ring(q: V, u: V, r: f32, thick: f32) -> f32 {
    let y = q.dot(u);
    V((q - u * y).len() - r, y, 0.0).len() - thick
}
/// A box with round edges round the origin.
pub fn block(q: V, half: V, r: f32) -> f32 {
    let d = V(q.0.abs() - half.0 + r, q.1.abs() - half.1 + r, q.2.abs() - half.2 + r);
    V(d.0.max(0.0), d.1.max(0.0), d.2.max(0.0)).len() + d.0.max(d.1).max(d.2).min(0.0) - r
}
pub fn line(d: f32, w: f32) -> f32 { step(w, w * 0.55, d.abs()) }
/// A flat distance to a line from a to b (use for emblems: x to the right, y up).
pub fn seg(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (p, a, b) = (V(x, y, 0.0), V(a.0, a.1, 0.0), V(b.0, b.1, 0.0));
    limb(p, a, b, 0.0, 0.0)
}
/// Below zero inside a flat polygon.
pub fn poly(x: f32, y: f32, v: &[(f32, f32)]) -> f32 {
    let (mut d, mut s) = (f32::MAX, 1.0f32);
    let n = v.len();
    for i in 0..n {
        let (a, b) = (v[i], v[(i + n - 1) % n]);
        d = d.min(seg(x, y, a, b));
        let c = (y >= a.1, y < b.1, (b.0 - a.0) * (y - a.1) > (b.1 - a.1) * (x - a.0));
        if (c.0 && c.1 && c.2) || (!c.0 && !c.1 && !c.2) { s = -s; }
    }
    d * s
}
/// The joint between two bones, bent towards `hint`.
pub fn joint(a: V, b: V, l1: f32, l2: f32, hint: V) -> V {
    let d = b - a;
    let n = d.len().clamp(0.02, l1 + l2 - 0.002);
    let along = (l1 * l1 - l2 * l2 + n * n) / (2.0 * n);
    let out = (l1 * l1 - along * along).max(0.0).sqrt();
    let u = d.norm();
    a + u * along + (hint - u * hint.dot(u)).norm() * out
}
/// A zigzag from a to b.
pub fn bolt(a: V, b: V, n: usize, wild: f32, r: f32, seed: i32) -> Vec<Wire> {
    let d = (b - a).norm();
    let x = d.cross(V(0.31, 0.2, 0.93)).norm();
    let y = d.cross(x);
    let at = |i: usize| {
        let f = i as f32 / n as f32;
        let k = if i == 0 || i == n { 0.0 } else { wild };
        mix(a, b, f) + x * ((hash(i as i32, seed, 1) - 0.5) * 2.0 * k) + y * ((hash(i as i32, seed, 2) - 0.5) * 2.0 * k)
    };
    (0..n).map(|i| Wire { a: at(i), b: at(i + 1), ra: r * (1.0 - 0.75 * i as f32 / n as f32), rb: r * (1.0 - 0.75 * (i + 1) as f32 / n as f32) }).collect()
}

impl Rig {
    /// Standing with the feet apart. `yaw`, `pitch`, `roll` turn the head; `twist` turns the chest.
    /// The body in the pose of `m`.
    pub fn posed(build: Build, mut face: Face, zoom: f32, m: &Move) -> Rig {
        face.mouth += m.mouth;
        let mut r = Rig::new(build, face, m.yaw, m.nod, m.tip, 0.0, m.view);
        r.lean(m.by, m.twist, m.pitch, m.roll);
        r.zoom = zoom;
        r.open = m.open;
        r.curls = m.fingers;
        for i in 0..2 {
            r.arm(i, m.wrist[i], m.elbow[i], m.point[i], m.palm[i], m.curl[i]);
            r.leg(i, m.ankle[i], m.knee[i], m.toe[i]);
        }
        r
    }
    /// How wide the mouth is.
    fn wide(&self) -> f32 { (if self.build.woman { 0.031 } else { 0.036 }) + 0.016 * self.face.grin }
    pub fn new(build: Build, face: Face, yaw: f32, pitch: f32, roll: f32, twist: f32, view: f32) -> Rig {
        let t = turned(twist, 0.0, 0.0);
        let (hip, chest) = (V(0.0, 0.625, 0.0), V(-0.005, 0.985, 0.0));
        let w = if build.woman { 0.066 } else { 0.080 };
        let leg = |s: f32| [hip + V(0.0, -0.030, w * s), V(0.030, 0.355, 0.125 * s), V(-0.012, 0.105, 0.155 * s)];
        let mut r = Rig {
            view, zoom: 1.0, build, face, hip, chest, head: V(0.022, 1.245, 0.0), h: turned(yaw, pitch, roll), t,
            arms: [[V(0.0, 0.0, 0.0); 3]; 2], hands: [(V(0.0, -1.0, 0.0), V(0.0, 0.0, -1.0), 1.45), (V(0.0, -1.0, 0.0), V(0.0, 0.0, 1.0), 1.45)],
            legs: [leg(1.0), leg(-1.0)], feet: [V(0.86, 0.0, 0.50), V(0.86, 0.0, -0.50)],
            eye: V(0.0, 0.0, 0.0), out: V(1.0, 0.0, 0.0), gaze: [V(1.0, 0.0, 0.0); 2],
            wires: vec![], core: V(2.4, 2.4, 2.6), halo: (V(0.5, 0.9, 2.0), 0.06, 9.0), torch: vec![], open: 1.0, curls: [[0.0; 4]; 2], balls: std::sync::OnceLock::new(),
        };
        r.arm(0, V(0.030, 0.640, 0.330), V(-0.4, 0.0, 1.0), V(0.0, -1.0, 0.0), V(0.0, 0.0, -1.0), 1.45);
        r.arm(1, V(0.030, 0.640, -0.330), V(-0.4, 0.0, -1.0), V(0.0, -1.0, 0.0), V(0.0, 0.0, 1.0), 1.45);
        let at = r.front(0.006, 0.060);
        r.out = (slope(at, &|m| bust(m, face.jaw)) * 0.45 + V(1.0, 0.0, 0.16) * 0.55).norm();
        r.eye = at - r.out * (EYE_R - 0.004);
        let c = V(view.sin(), 0.07, view.cos()).norm();
        let cam = V(c.dot(r.h.0), c.dot(r.h.1), c.dot(r.h.2));
        r.gaze = [1.0f32, -1.0].map(|s| { let o = V(r.out.0, r.out.1, r.out.2 * s); let g = (o * 0.70 + cam * 0.30).norm(); V(g.0, g.1, g.2 * s) });
        r
    }
    /// Moves the whole trunk with the head by `by` and leans it: `pitch` > 0 backwards, `roll` > 0 towards the hero's right (-z).
    /// Call it straight after `new`, before arms and legs are placed.
    pub fn lean(&mut self, by: V, twist: f32, pitch: f32, roll: f32) {
        let old = (self.hip, self.t);
        let f = turned(twist, 0.0, 0.0);
        let u = (V(0.0, 1.0, 0.0) - f.0 * pitch.tan() - f.2 * roll.tan()).norm();
        let x = (f.0 - u * f.0.dot(u)).norm();
        self.t = (x, u, x.cross(u));
        self.hip = old.0 + by;
        let (now, t) = (self.hip, self.t);
        let go = |p: V| { let q = p - old.0; now + t.0 * q.dot(old.1.0) + t.1 * q.dot(old.1.1) + t.2 * q.dot(old.1.2) };
        self.chest = go(self.chest);
        self.head = go(self.head);
        for l in &mut self.legs { *l = [go(l[0]), l[1] + by, l[2]]; }
    }
    /// Where the shoulder joint is.
    pub fn shoulder(&self, i: usize) -> V { let s = if i == 0 { 1.0 } else { -1.0 }; self.chest + self.t.2 * (self.build.shoulder * s) + self.t.1 * 0.005 }
    /// Puts a wrist at `to`; the elbow goes towards `hint`. `point` is where the fingers go, `palm` where the palm looks.
    pub fn arm(&mut self, i: usize, to: V, hint: V, point: V, palm: V, curl: f32) {
        let s = self.shoulder(i);
        let k = if self.build.woman { 0.92 } else { 1.0 };
        let to = s + (to - s) * ((0.408 * k) / (to - s).len()).min(1.0);
        self.arms[i] = [s, joint(s, to, 0.212 * k, 0.198 * k, hint), to];
        let d = point.norm();
        self.hands[i] = (d, (palm - d * palm.dot(d)).norm(), curl);
    }
    pub fn leg(&mut self, i: usize, ankle: V, hint: V, foot: V) {
        let a = self.legs[i][0];
        self.legs[i] = [a, joint(a, ankle, 0.255, 0.255, hint), ankle];
        self.feet[i] = foot.norm();
    }
    pub fn local(&self, p: V) -> V { let q = p - self.head; V(q.dot(self.h.0), q.dot(self.h.1), q.dot(self.h.2)) }
    pub fn world(&self, v: V) -> V { self.h.0 * v.0 + self.h.1 * v.1 + self.h.2 * v.2 }
    /// Torso axes round the spine: x forward, y the height it has when he stands straight, z to the side.
    pub fn torso_at(&self, p: V) -> V { let q = p - self.chest; V(q.dot(self.t.0), q.dot(self.t.1) + 0.985, q.dot(self.t.2)) }
    pub fn bust(&self, m: V) -> f32 { bust(m, self.face.jaw) }
    /// Where the front of the head is at this height and side (head axes).
    pub fn front(&self, y: f32, z: f32) -> V {
        let (mut a, mut b) = (0.0f32, 0.35f32);
        for _ in 0..24 { let m = (a + b) * 0.5; if self.bust(V(m, y, z)) < 0.0 { a = m } else { b = m } }
        V(a, y, z)
    }

    // ---------- head ----------
    const MOUTH: f32 = -0.094;
    /// How much the corners of the mouth go up.
    fn bow(&self) -> f32 { if self.build.woman { 9.0 } else { 5.5 } }
    /// The opening of the mouth: below zero inside.
    pub fn lips(&self, m: V) -> f32 {
        let f = &self.face;
        let (y, z) = (m.1 - Self::MOUTH, m.2);
        let w = self.wide();
        let top = self.bow() * z * z + f.smirk * z;
        let low = top - 0.0020 - 0.017 * f.mouth * (1.0 - (z / w).powi(2)).max(0.0).sqrt();
        smax((y - top).max(low - y) * 0.85, z.abs() - w, 0.004)
    }
    /// The opening between the lids; `more` makes it larger.
    pub fn hole(&self, k: f32, a: V, more: f32) -> f32 {
        if a.0 < 0.05 { return k; }
        // A mask keeps its opening when the eyes shut.
        let (q, tall) = if more > 0.0 { (a - self.eye, self.face.tall + more) } else { (a - self.eye + V(0.0, 0.010 * (1.0 - self.open), 0.0), self.face.tall * self.open.max(0.03)) };
        lids(k, q, self.out, self.face.wide + more, tall, -self.face.lean)
    }
    pub fn face(&self, m: V) -> f32 {
        let a = V(m.0, m.1, m.2.abs());
        let mut k = self.bust(m);
        // Nose.
        k = smin(k, limb(m, V(0.142, 0.012, 0.0), V(0.174, -0.036, 0.0), 0.0095, 0.0130), 0.022);
        k = smin(k, egg(a, V(0.156, -0.040, 0.0130), V(0.013, 0.010, 0.009)), 0.012);
        // Lips.
        let e = self.front_y(m.2) - self.face.neat * 6.0 * (m.2.abs() - 0.018 - 0.016 * self.face.grin).max(0.0).powi(2);
        let far = ((m.2.abs() - 0.034 - 0.014 * self.face.grin).max(0.0) * 0.8).max(self.face.neat * (m.2.abs() - 0.022 - 0.014 * self.face.grin).max(0.0) * 0.9);
        k = smin(k, V((m.0 - e + 0.001) * 1.0, (m.1 - Self::MOUTH + 0.0115 + 0.014 * self.face.mouth - self.bow() * m.2 * m.2 - self.face.smirk * m.2) * 0.9, (m.2 * 0.17).abs() + far).len() - if self.build.woman { 0.0052 } else { 0.0068 }, 0.012);
        k = smin(k, V((m.0 - e + 0.001) * 1.0, (m.1 - Self::MOUTH - 0.0055 - (self.bow() - 1.0) * m.2 * m.2 - self.face.smirk * m.2) * 1.0, (m.2 * 0.14).abs() + far).len() - 0.0052, 0.012);
        // The lids come down over the eye.
        if self.open < 0.95 && a.0 > 0.0 { k = smin(k, ball(a, self.eye, EYE_R + 0.0022), 0.006); }
        k = self.hole(k, a, 0.0);
        if m.0 > 0.05 && (m.1 - Self::MOUTH).abs() < 0.07 { k = smax(k, -smax(self.lips(m), -self.bust(m) - 0.018, 0.005), 0.004); }
        // Ears.
        let e = a - V(-0.004, -0.006, 0.140);
        smin(k, smax(egg(e, V(0.0, 0.0, 0.0), V(0.027, 0.040, 0.016)), -egg(e, V(0.004, 0.002, 0.016), V(0.015, 0.026, 0.010)), 0.006), 0.012)
    }
    fn front_y(&self, z: f32) -> f32 { 0.1445 - 3.4 * z * z }
    pub fn neck(&self, p: V) -> f32 {
        let b = self.chest + V(-0.010, 0.030, 0.0);
        let t = self.head + self.world(V(-0.022, -0.070, 0.0));
        let r = if self.build.woman { 0.047 } else { 0.066 * self.build.arm.min(1.1) };
        limb(p, b, t, r * 1.10, r)
    }
    /// The mask over the eyes: distance. `wing` makes the outer corners rise.
    pub fn domino(&self, m: V, wing: f32) -> f32 {
        let a = V(m.0, m.1, m.2.abs());
        if a.0 < -0.02 { return 0.02 + (-0.02 - a.0) + (self.bust(m) - 0.006).max(0.0) * 0.5; }
        let y = a.1 - 0.008 - wing * step(0.03, 0.14, a.2) * 0.042;
        let tall = lerp(0.034, 0.046, step(0.0, 0.05, a.2)) * lerp(1.0, 0.35, step(0.07, 0.140, a.2));
        let k = smax(self.bust(m) - 0.0065, y.abs() - tall, 0.006);
        self.hole(k, a, 0.0035)
    }

    // ---------- body ----------
    /// Torso, then arms, then legs.
    pub fn parts(&self, p: V) -> [f32; 5] {
        let b = &self.build;
        let q = self.torso_at(p);
        let a = V(q.0, q.1, (q.2 * q.2 + 0.00003).sqrt());
        let s = b.shoulder / 0.200;
        let k = 0.012 + 0.030 * (1.0 - b.cut);
        let far = egg(q, V(0.0, 0.85, 0.0), V(0.19, 0.36, 0.28));
        let t = if far > 0.10 { far * 0.8 } else if b.woman {
            let mut t = egg(q, V(-0.004, 0.905, 0.0), V(0.080, 0.125, 0.114));
            t = smin(t, egg(q, V(0.004, 0.755, 0.0), V(0.066, 0.110, 0.078)), 0.07);
            t = smin(t, egg(q, V(-0.006, 0.630, 0.0), V(0.084, 0.088, 0.116)), 0.08);
            t = smin(t, egg(a, V(0.052, 0.912, 0.046), V(0.046, 0.048, 0.054)), 0.028);
            t = smin(t, limb(a, V(-0.012, 1.050, 0.02), V(-0.008, 0.992, 0.125), 0.036, 0.034), 0.04);
            t
        } else {
            let mut t = egg(q, V(-0.004, 0.905, 0.0), V(0.100, 0.135, 0.142 * s));
            t = smin(t, egg(a, V(-0.022, 0.915, 0.104 * s), V(0.070, 0.120, 0.064)), 0.03);
            t = smin(t, egg(q, V(0.004, 0.745, 0.0), V(0.078 * b.waist, 0.115, 0.099 * b.waist)), 0.05);
            t = smin(t, egg(q, V(-0.002, 0.630, 0.0), V(0.086, 0.080, 0.112 * b.waist)), 0.05);
            // Neck to shoulders.
            t = smin(t, limb(a, V(-0.022, 1.082, 0.025), V(-0.012, 1.006, 0.150 * s), 0.046, 0.044), 0.035);
            // Chest and stomach.
            t = smin(t, egg(a, V(0.066, 0.940, 0.074 * s), V(0.050, 0.062, 0.080 * s)), k + 0.006);
            for (y, r) in [(0.850, 0.030), (0.798, 0.028), (0.746, 0.028)] { t = smin(t, egg(a, V(0.068 * b.waist + 0.004, y, 0.0275), V(0.022, 0.0265, r)), k); }
            t = smin(t, egg(a, V(0.052 * b.waist, 0.690, 0.030), V(0.030, 0.046, 0.034)), k + 0.01);
            for y in [0.846f32, 0.806, 0.766] { t = smin(t, limb(a, V(0.056, y, 0.074 * b.waist), V(0.020, y + 0.030, 0.108 * b.waist), 0.0135, 0.0125), k); }
            t
        };
        let arm = |i: usize| {
            let (a, r) = (&self.arms[i], b.arm);
            let far = limb(p, a[0], a[1], 0.095 * r, 0.075 * r).min(limb(p, a[1], a[2], 0.075 * r, 0.055 * r));
            if far > 0.08 { return far; }
            let u = (a[1] - a[0]).norm();
            let f = (a[2] - a[1]).norm();
            let mut k = limb(p, a[0], a[1], 0.052 * r, 0.043 * r);
            // Shoulder muscle, biceps, triceps.
            let s = if i == 0 { 1.0 } else { -1.0 };
            k = smin(k, limb(p, a[0] + self.t.2 * (0.012 * s) + V(0.0, 0.006, 0.0), a[0] + u * 0.070 + self.t.2 * (0.008 * s), 0.071 * r, 0.050 * r), 0.026);
            let n = (f - u * f.dot(u)).norm();
            let bend = (1.0 - f.dot(u)).clamp(0.0, 1.0);
            k = smin(k, Self::pod(p, a[0] + u * 0.128 + n * 0.018, u, 0.078, (0.046 + 0.008 * bend) * r), 0.022);
            k = smin(k, Self::pod(p, a[0] + u * 0.112 - n * 0.018, u, 0.080, 0.044 * r), 0.026);
            let w = smin(limb(p, a[1], a[2], 0.040 * r, 0.030 * r), Self::pod(p, a[1] + f * 0.058, f, 0.088, 0.051 * r), 0.030);
            smin(k, w, 0.022)
        };
        let leg = |i: usize| {
            let (a, r) = (&self.legs[i], b.leg);
            let far = limb(p, a[0], a[1], 0.115 * r, 0.085 * r).min(limb(p, a[1], a[2], 0.085 * r, 0.070 * r));
            if far > 0.08 { return far; }
            let u = (a[1] - a[0]).norm();
            let f = (a[2] - a[1]).norm();
            let x = self.feet[i];
            let s = if i == 0 { 1.0 } else { -1.0 };
            let mut k = limb(p, a[0], a[1], 0.080 * r, 0.051 * r);
            k = smin(k, Self::pod(p, a[0] + u * 0.110 + x * 0.022 + V(0.0, 0.0, 0.020 * s), u, 0.135, 0.070 * r), 0.030);
            // Above the knee, the knee, the calf.
            k = smin(k, ball(p, a[1] - u * 0.045 + x * 0.018 - V(0.0, 0.0, 0.026 * s), 0.036 * r), 0.018);
            k = smin(k, ball(p, a[1] + x * 0.020, 0.036 * r), 0.014);
            let c = smin(limb(p, a[1], a[2], 0.046 * r, 0.034 * r), Self::pod(p, a[1] + f * 0.088 - x * 0.016, f, 0.100, 0.054 * r), 0.030);
            smin(k, c, 0.022)
        };
        [t, arm(0), arm(1), leg(0), leg(1)]
    }
    pub fn whole(&self, d: &[f32; 5]) -> f32 { smin(smin(d[0], d[1].min(d[2]), 0.022), smin(d[3], d[4], 0.010), 0.030) }
    pub fn body(&self, p: V) -> f32 { self.whole(&self.parts(p)) }
    /// Which part of the body this is (0 torso, 1 2 arms, 3 4 legs), how far along
    /// (0 to 1 to the elbow or knee, 1 to 2 to the wrist or ankle; the height for the torso), and round it (-0.5 to 0.5, 0 in front).
    pub fn place(&self, p: V) -> (usize, f32, f32) {
        let d = self.parts(p);
        let i = (0..5).fold(0, |b, i| if d[i] < d[b] - 0.002 { i } else { b });
        if i == 0 { let q = self.torso_at(p); return (0, q.1, q.2.atan2(q.0) / TAU); }
        let a = if i < 3 { &self.arms[i - 1] } else { &self.legs[i - 3] };
        let at = |a: V, b: V| { let d = b - a; let t = (p - a).dot(d) / d.dot(d); ((p - a - d * t.clamp(0.0, 1.0)).len(), t) };
        let (x, y) = (at(a[0], a[1]), at(a[1], a[2]));
        let (b, e, v) = if x.0 < y.0 { (a[0], a[1], x.1.min(1.0)) } else { (a[1], a[2], 1.0 + y.1.max(0.0)) };
        let u = (e - b).norm();
        let f = if i < 3 { V(1.0, 0.0, 0.0) } else { self.feet[i - 3] };
        let f = if u.dot(f).abs() > 0.9 { V(0.0, 1.0, 0.0) } else { f };
        let f = (f - u * f.dot(u)).norm();
        let r = p - b;
        (i, v, r.dot(u.cross(f)).atan2(r.dot(f)) / TAU)
    }
    /// A sleeve over a forearm (`thick` over the skin) from `from` to `to` along it (0 elbow, 1 wrist).
    pub fn cuff(&self, p: V, i: usize, from: f32, to: f32, r0: f32, r1: f32) -> f32 {
        let a = &self.arms[i];
        self.tube(p, a[1], a[2], from, to, r0 * self.build.arm, r1 * self.build.arm)
    }
    /// The same over a shin (0 knee, 1 ankle).
    pub fn shin(&self, p: V, i: usize, from: f32, to: f32, r0: f32, r1: f32) -> f32 {
        let a = &self.legs[i];
        let b = self.feet[i] * -0.006;
        self.tube(p, a[1] + b, a[2] + b, from, to, r0 * self.build.leg, r1 * self.build.leg)
    }
    /// A muscle: an egg of half length `l` along `u`.
    pub fn pod(p: V, c: V, u: V, l: f32, r: f32) -> f32 {
        let q = p - c;
        let y = q.dot(u);
        egg(V((q - u * y).len(), y, 0.0), V(0.0, 0.0, 0.0), V(r, l, r))
    }
    fn tube(&self, p: V, a: V, b: V, from: f32, to: f32, r0: f32, r1: f32) -> f32 {
        let (x, y) = (mix(a, b, from), mix(a, b, to));
        let u = (y - x).norm();
        let t = (p - x).dot(u) / (y - x).len();
        let q = p - x;
        let side = (q - u * q.dot(u)).len() - lerp(r0, r1, t.clamp(0.0, 1.0));
        smax(side * 0.95, (t - 0.5).abs() * (y - x).len() - (y - x).len() * 0.5, 0.006)
    }
    /// Axes of a hand: along the fingers, towards the thumb, out of the palm.
    pub fn grip(&self, i: usize) -> (V, V, V) {
        let (d, palm, _) = self.hands[i];
        (d, if i == 0 { d.cross(palm) } else { palm.cross(d) }, palm)
    }
    /// The middle of a fist, or just in front of an open palm.
    pub fn held(&self, i: usize, off: f32) -> V { let (d, _, n) = self.grip(i); self.arms[i][2] + d * (0.055 * self.build.arm.max(0.86)) + n * off }
    pub fn hand(&self, p: V, i: usize) -> f32 {
        let s = 1.22 * self.build.arm.clamp(0.80, 1.12);
        let far = (p - self.arms[i][2]).len() - 0.15 * s;
        if far > 0.04 { return far; }
        let (d, w, n) = self.grip(i);
        let q = (p - self.arms[i][2]) * (1.0 / s);
        let c = self.hands[i].2;
        let open = step(0.6, 0.1, c);
        let mut k = block(V(q.dot(d) - 0.036, q.dot(w), q.dot(n)), V(0.036, 0.034, 0.019), 0.017);
        k = smin(k, limb(q, V(0.0, 0.0, 0.0), d * 0.02, 0.024, 0.026), 0.014);
        let all = c;
        for f in 0..4 {
            // Finger 3 is the index finger (towards the thumb).
            let c = all + self.curls[i][3 - f];
            let y = (f as f32 - 1.5) * 0.0168;
            let long = [0.036, 0.043, 0.046, 0.041][f];
            let r = d * 0.068 + w * y;
            let j = r + (d * c.cos().max(0.10) + n * (c.sin() * 0.85) + w * (y * 6.0 * open)).norm() * (long * 0.58);
            let e = j + (d * (c * 1.95).cos() + n * (c * 1.95).sin() + w * (y * 6.0 * open)).norm() * (long * 0.58);
            k = smin(k, smin(limb(q, r, j, 0.0112, 0.0105), limb(q, j, e, 0.0105, 0.0092), 0.003), 0.004);
        }
        let fold = step(0.6, 1.2, c);
        let r = d * 0.020 + w * 0.026;
        let j = r + (d * 0.75 + w * lerp(0.70, 0.22, fold) + n * lerp(0.30, 0.95, fold)).norm() * 0.034;
        k = smin(k, limb(q, r, j, 0.0145, 0.0120), 0.010);
        k = smin(k, limb(q, j, j + (d * lerp(0.95, 0.55, fold) + w * lerp(0.30, -0.75, fold) + n * 0.30 * fold).norm() * 0.028, 0.0120, 0.0098), 0.004);
        k * s
    }
    /// Foot axes: forwards, up, sideways, from the point under the ankle.
    pub fn foot(&self, p: V, i: usize) -> V {
        let x = self.feet[i];
        let z = V(-x.2, 0.0, x.0).norm();
        let y = z.cross(x) * if z.cross(x).1 < 0.0 { -1.0 } else { 1.0 };
        let q = p - self.legs[i][2] + V(0.0, 0.105, 0.0);
        // The foot turns round the ankle.
        let q = q - V(0.0, 0.105, 0.0);
        V(q.dot(x), q.dot(y) + 0.105, q.dot(z))
    }
    /// A boot with a sole: distance to the boot, and to the sole.
    pub fn boot(&self, p: V, i: usize) -> (f32, f32) {
        let q = self.foot(p, i);
        let far = (q - V(0.055, 0.060, 0.0)).len() - 0.135;
        if far > 0.08 { return (far, far); }
        let s = if self.build.woman { 0.86 } else { 1.0 };
        let q = q * (1.0 / s);
        let mut k = egg(q, V(0.082, 0.040, 0.0), V(0.076, 0.044, 0.052));
        k = smin(k, egg(q, V(0.010, 0.050, 0.0), V(0.062, 0.050, 0.044)), 0.04);
        k = smin(k, limb(q, V(-0.006, 0.055, 0.0), V(-0.002, 0.120, 0.0), 0.046, 0.044), 0.03);
        let sole = smax(k - 0.006, (q.1 - 0.012).abs() - 0.012, 0.005);
        (smax(k, 0.018 - q.1, 0.006) * s, sole * s)
    }
    /// A cape from the shoulders: distance, and how far behind (> 0) or in front of the middle of the sheet.
    /// `long` how far down, `wide` half the width at the bottom, `wind` how far it blows to the side
    /// (> 0 to the hero's left, which is the viewer's left), `back` how far it stands off behind.
    pub fn cape(&self, p: V, long: f32, wide: f32, wind: f32, back: f32) -> (f32, f32) {
        let q = self.torso_at(p);
        let top = 0.985 + 0.052;
        let t = (top - q.1) / long;
        let c = t.clamp(0.0, 1.0);
        let half = lerp(self.build.shoulder * 0.93, wide, c.powf(0.8));
        let z = q.2 - wind * c.powf(1.6) - 0.02 * (c * 7.0).sin() * c;
        let s = (z / half).clamp(-1.3, 1.3);
        let fold = (s * 8.5 + c * 1.6 + 0.6).sin() * 0.034 * step(0.05, 0.8, c) + (s * 17.0 - c * 3.0).sin() * 0.008 * c;
        let x = -0.062 - 0.075 * step(0.0, 0.22, c) - back * c.powf(1.3) + 0.045 * s * s * (1.0 - c) - wind.abs() * 0.10 * c * s * wind.signum() + fold;
        let hem = long * (1.0 + 0.035 * (s * 8.5 + 2.2).sin() - 0.10 * s * wind.signum() * (wind.abs() * 3.0).min(1.0));
        let d = q.0 - x;
        let k = smax(d.abs() - 0.0075, smax(z.abs() - half, (top - q.1 - hem * 0.5).abs() - hem * 0.5, 0.02), 0.008);
        (k * 0.62, -d)
    }

    fn wire(&self, p: V) -> f32 {
        let balls = self.balls.get_or_init(|| self.wires.chunks(8).map(|w| {
            let c = w.iter().fold(V(0.0, 0.0, 0.0), |s, w| s + w.a + w.b) * (0.5 / w.len() as f32);
            (c, w.iter().map(|w| ((w.a - c).len() + w.ra).max((w.b - c).len() + w.rb)).fold(0.0, f32::max))
        }).collect());
        let mut k = 9.0f32;
        for (w, &(c, r)) in self.wires.chunks(8).zip(balls) {
            // Far away the ball itself is near enough.
            let far = (p - c).len() - r;
            if far > 0.10 { k = k.min(far); continue; }
            for w in w { k = k.min(limb(p, w.a, w.b, w.ra, w.rb)); }
        }
        k
    }
}

/// Everything a costume can use to shade a point.
pub struct Shade<'a> { pub l: &'a Lamp, pub hollow: f32, pub edge: f32, pub p: V }
impl Shade<'_> {
    fn dim(&self, a: f32) -> f32 { lerp(a, 1.0, self.hollow) }
    /// Stretch cloth of a hero's suit: smooth, with a soft shine.
    pub fn stretch(&self, c: V) -> V {
        let l = self.l;
        c * l.dif * self.dim(0.30) + mix(c, WHITE, 0.18) * ((l.gloss(5) * 0.22 + l.gloss(18) * 0.16) * self.hollow) + mix(c, l.sky, 0.5) * (self.edge.powi(3) * 0.55 * self.hollow * (0.4 + l.n.dot(l.rim).max(0.0)))
    }
    pub fn leather(&self, c: V) -> V {
        let l = self.l;
        c * l.dif * self.dim(0.35) + l.sky * (l.fres * 0.5 + 0.015) + WHITE * ((l.gloss(22) * 0.16 + l.window(0.12) * 0.12) * self.hollow)
    }
    pub fn metal(&self, c: V) -> V {
        let l = self.l;
        // A bright sky above, a dark floor, and a light line at the horizon.
        let y = l.r.1;
        let room = mix(V(0.045, 0.042, 0.050), V(0.30, 0.35, 0.44), step(-0.10, 0.75, y)) + V(0.50, 0.53, 0.58) * step(0.16, 0.02, (y - 0.10).abs());
        c * l.dif * 0.24 * self.dim(0.5) + c * (room * 1.05 + WHITE * (l.window(0.08) * 1.5 + l.gloss(14) * 0.45)) * self.dim(0.45) + l.sky * (l.fres * 0.45)
    }
    /// Paint under a clear coat, as on a car.
    pub fn enamel(&self, c: V) -> V {
        let l = self.l;
        c * l.dif * self.dim(0.35) * 0.9 + c * (l.gloss(5) * 0.40) + (l.sky * (l.fres * 0.9 + 0.03) + WHITE * (l.window(0.05) * 0.70 + l.gloss(60) * 0.3)) * self.dim(0.4)
    }
    /// Heavy cloth: velvet or wool.
    pub fn cloth(&self, c: V) -> V {
        let l = self.l;
        c * l.dif * self.dim(0.30) + mix(c, WHITE, 0.10) * (self.edge.powi(3) * 0.6 * (0.4 + l.n.dot(l.rim).max(0.0)) * self.hollow)
    }
    /// Something that shines by itself.
    pub fn light(&self, c: V) -> V { c * (1.15 - 0.35 * self.edge) + WHITE * (self.l.window(0.08) * 0.4) }
}

/// What a hero wears and can do.
pub trait Costume: Sync {
    fn rig(&self) -> &Rig;
    /// Hair and fur, in world axes `p` and head axes `m`: distance to where it grows, and which it is.
    fn furry(&self, _p: V, _m: V) -> (f32, u8) { (9.0, 1) }
    /// Length, colour and combing (world axes) of that hair. `flat` lays a direction on the skin.
    fn comb(&self, _p: V, _m: V, _n: V, _id: u8) -> (f32, V, V) { (0.01, WHITE, V(0.0, 1.0, 0.0)) }
    /// More things without fur. Also the cape: `put(rig.cape(..).0, CAPE)`.
    fn extra(&self, _p: V, _m: V, _put: &mut dyn FnMut(f32, u8)) {}
    /// Thickness of suit, gloves, or boots here can be changed (< 0 cuts in).
    fn suit(&self, _p: V, body: f32) -> f32 { body }
    /// Whether the skin of the face, the hands (bare) are seen; false hides the face (full helmet).
    fn bare_face(&self) -> bool { true }
    fn color(&self, p: V, m: V, id: u8, s: &Shade) -> V;
    /// Fine structure.
    fn bump(&self, _p: V, _id: u8, n: V) -> V { n }
    /// See-through things of its own (ids from 60).
    fn glass(&self, _p: V) -> (f32, u8) { (9.0, 0) }
    fn clear(&self, _p: V, _id: u8, _l: &Lamp) -> (V, f32) { (WHITE, 0.1) }
    fn bends(&self, _id: u8) -> f32 { 1.0 }
    fn cloud(&self, _p: V, _id: u8) -> (V, f32) { (WHITE, 0.0) }
    /// Paint on the face: from the colour of the skin to another (a beard shadow, war paint).
    fn makeup(&self, _m: V, c: V) -> V { c }
    fn reach(&self) -> f32 { 0.040 }
}

/// A hero in costume. Distances to hair and to everything else are worked out once on a grid: soft shadows
/// need no more, and far away from everything a ray can use them to take large steps.
pub struct Suited<C: Costume>(pub C, Vec<[f32; 2]>);
const CUT: f32 = 0.018;
const BOX: (usize, usize, usize) = (106, 96, 106);
const FROM: V = V(-0.95, -0.06, -0.95);

impl<C: Costume> Suited<C> {
    pub fn new(c: C) -> Self {
        let mut it = Suited(c, vec![]);
        let mut all = vec![[0.0f32; 2]; BOX.0 * BOX.1 * BOX.2];
        std::thread::scope(|s| {
            for (n, part) in all.chunks_mut(BOX.0 * BOX.1 * 7).enumerate() {
                let it = &it;
                s.spawn(move || for (i, d) in part.iter_mut().enumerate() {
                    let i = i + n * BOX.0 * BOX.1 * 7;
                    let p = FROM + V((i % BOX.0) as f32, (i / BOX.0 % BOX.1) as f32, (i / BOX.0 / BOX.1) as f32) * CUT;
                    *d = [it.hair(p).0, it.things(p).0];
                });
            }
        });
        it.1 = all;
        it
    }
    /// What the grid says about this place: hair, and everything else.
    fn rough(&self, p: V) -> Option<[f32; 2]> {
        let q = (p - FROM) * (1.0 / CUT);
        let far = |v: f32, n: usize| !(v >= 0.0 && v < (n - 1) as f32);
        if far(q.0, BOX.0) || far(q.1, BOX.1) || far(q.2, BOX.2) { return None; }
        let (x, y, z) = (q.0 as usize, q.1 as usize, q.2 as usize);
        let (u, v, w) = (q.0.fract(), q.1.fract(), q.2.fract());
        let at = x + BOX.0 * (y + BOX.1 * z);
        let g = |b: usize, c: usize, k: usize| { let i = at + BOX.0 * (b + BOX.1 * c); lerp(self.1[i][k], self.1[i + 1][k], u) };
        Some([0, 1].map(|k| lerp(lerp(g(0, 0, k), g(1, 0, k), v), lerp(g(0, 1, k), g(1, 1, k), v), w)))
    }
    /// Distance to things without fur, and which it is.
    fn things(&self, p: V) -> (f32, u8) {
        let r = self.0.rig();
        let mut out = (9.0f32, 0u8);
        let mut put = |d: f32, id: u8| if d < out.0 { out = (d, id) };
        let m = r.local(p);
        if m.len() < 0.30 {
            if self.0.bare_face() {
                put(r.face(m), FACE);
                if m.0 > 0.0 { put(ball(V(m.0, m.1, m.2.abs()), r.eye, EYE_R), EYEBALL); }
            }
        } else { put(m.len() - 0.22, FACE); }
        put(r.neck(p), if self.0.bare_face() { FACE } else { SUIT });
        put(self.0.suit(p, r.body(p)), SUIT);
        for i in 0..2 {
            put(r.hand(p, i), GLOVE);
            let (b, s) = r.boot(p, i);
            put(b, BOOT);
            put(s, SOLE);
        }
        self.0.extra(p, m, &mut put);
        if !r.wires.is_empty() { put(r.wire(p), WIRE); }
        out
    }
    fn hair(&self, p: V) -> (f32, u8) {
        let r = self.0.rig();
        let m = r.local(p);
        self.0.furry(p, m)
    }
    fn flesh(&self, p: V, l: &Lamp, c: V, blush: f32, s: &Shade) -> V {
        let f = &self.0.rig().face;
        let c = mix(c, f.blush, blush);
        let sh = lerp(0.72, 1.0, self.shadow(p + l.n * 0.02, l.key));
        let nl = l.n.dot(l.key);
        let w = |k: f32| ((nl + k) / (1.0 + k)).max(0.0) * lerp(sh, 1.0, 0.18 + k * 0.45);
        let lit = V(KEY.0 * w(0.55), KEY.1 * w(0.32), KEY.2 * w(0.24)) + mix(GROUND, SKY, 0.5 + 0.5 * l.n.1) * s.hollow.max(0.40);
        let deep = step(0.45, 0.20, f.skin.0);
        c * (lit + self.torches(p, l.n)) * lerp(1.0, 1.25, deep) + mix(c, V(1.0, 0.80, 0.68), 0.5) * (s.edge.powi(3) * 0.30 * s.hollow) + WHITE * ((l.gloss(9) * 0.05 + l.gloss(40) * lerp(0.06, 0.11, deep)) * sh)
    }
    fn torches(&self, p: V, n: V) -> V {
        self.0.rig().torch.iter().fold(V(0.0, 0.0, 0.0), |s, &(at, c, r)| {
            let d = at - p;
            let x = d.len();
            s + c * ((n.dot(d * (1.0 / x)) * 0.8 + 0.2).max(0.0) / (1.0 + (x / r).powi(2) * 4.0))
        })
    }
}

impl<C: Costume> Animal for Suited<C> {
    fn view(&self) -> f32 { self.0.rig().view }
    fn zoom(&self) -> f32 { self.0.rig().zoom }
    fn density(&self) -> f32 { 135.0 }
    fn reach(&self, _p: V) -> f32 { self.0.reach() * 1.3 }
    fn skin(&self, p: V) -> f32 { match self.rough(p) { Some([d, _]) if d > 0.060 => d - 0.030, _ => self.hair(p).0 } }
    fn solid(&self, p: V) -> f32 { self.rough(p).map_or(0.15, |d| d[0].min(d[1])) }
    fn bare(&self, p: V) -> (f32, u8) {
        match self.rough(p) { Some([_, d]) if d > 0.060 => (d - 0.030, 0), _ => self.things(p) }
    }
    fn coat(&self, p: V, n: V) -> (f32, V, V) {
        let m = self.0.rig().local(p);
        let (_, id) = self.0.furry(p, m);
        self.0.comb(p, m, n, id)
    }
    fn bump(&self, p: V, id: u8, n: V) -> V { self.0.bump(p, id, n) }
    fn paint(&self, p: V, id: u8, l: &Lamp) -> V {
        let r = self.0.rig();
        let f = &r.face;
        let m = r.local(p);
        let a = V(m.0, m.1, m.2.abs());
        if id == WIRE { return r.core; }
        let hollow = self.hollow(p, l.n);
        let edge = ((l.fres - 0.04).max(0.0) / 0.96).powf(0.2);
        let lit = Lamp { n: l.n, key: l.key, rim: l.rim, r: l.r, fres: l.fres, sky: l.sky, dif: l.dif + self.torches(p, l.n) };
        let s = Shade { l: &lit, hollow, edge, p };
        match id {
            EYEBALL => {
                let i = (m.2 < 0.0) as usize;
                let g = r.gaze[i];
                let t = V(-r.out.2, 0.0, r.out.0).norm();
                let u = t.cross(r.out);
                let u = if u.1 < 0.0 { -u } else { u };
                let q = a - r.eye;
                let (x, y) = (q.dot(t), q.dot(u));
                let (ix, iy) = (x - g.dot(t) * EYE_R, y - g.dot(u) * EYE_R);
                let iris_r = f.tall.min(0.032) * 0.94;
                let k = V(ix, iy, 0.0).len() / iris_r;
                let fibres = 0.75 + 0.5 * noise(V(iy.atan2(ix) * 9.0, k * 3.0, 0.0));
                let glow = step(0.45, -0.85, iy / iris_r);
                let mut c = mix(V(0.004, 0.003, 0.003), f.iris * (lerp(0.45, 2.2, glow) * fibres), step(0.44, 0.58, k));
                c = mix(c, f.iris * 0.10, step(0.84, 1.0, k));
                c = mix(c, V(0.82, 0.80, 0.79), step(0.96, 1.06, k));
                let lid = lerp(0.45, 1.0, step(f.tall * 0.95, f.tall * 0.30, y));
                let c = (c * l.dif * 0.95 + f.iris * (glow * 0.30 * step(1.0, 0.8, k) * step(0.45, 0.6, k))) * lid;
                let sx = ix * if i == 1 { -1.0 } else { 1.0 };
                let b = iris_r / 0.029;
                let spot = step(0.0095, 0.0075, V(sx - 0.0100 * b, iy - 0.0110 * b, 0.0).len()).max(0.8 * step(0.0048, 0.0032, V(sx + 0.0100 * b, iy + 0.0120 * b, 0.0).len()));
                (c + l.sky * (l.fres * 0.35)) * (1.0 - spot) + WHITE * (2.4 * spot)
            }
            FACE => {
                let q = a - r.eye;
                let t = V(-r.out.2, 0.0, r.out.0).norm();
                // Shut eyes are a line of lashes.
                let shut = 1.0 - r.open;
                let tall = (f.tall * r.open).max(0.0058);
                let (x, y) = (q.dot(t), q.1 + 0.010 * shut + 3.5 * shut * (q.dot(t).powi(2) - 0.0005));
                let rim = (V(x / f.wide, y / tall, 0.0).len() - 1.0) * lerp(0.032, 0.012, shut);
                let near = step(0.0, 0.03, q.dot(r.out));
                let cheek = step(0.055, 0.010, V(0.0, (a.1 + 0.052) * 1.2, a.2 - 0.088).len()) * step(0.0, 0.05, a.0);
                let nose = step(0.026, 0.006, (m - V(0.182, -0.036, 0.0)).len()) * 0.40;
                let ear = step(0.138, 0.152, a.2) * 0.40;
                let c = self.0.makeup(m, f.skin * (0.97 + 0.06 * noise(p * 60.0)));
                let mut out = self.flesh(p, &lit, c, (0.38 * cheek).max(nose).max(ear), &s);
                let mouth = r.lips(m);
                if m.0 > 0.06 && (m.1 - Rig::MOUTH).abs() < 0.05 {
                    let w = r.wide();
                    let y = m.1 - Rig::MOUTH - r.bow() * m.2 * m.2 - f.smirk * m.2;
                    // Lips: more colour on a woman.
                    let on = step(0.0130 + 0.010 * f.mouth, 0.0085 + 0.010 * f.mouth, (y + 0.003 + 0.007 * f.mouth).abs() * (1.0 + 14.0 * (m.2.abs() - w * 0.4).max(0.0))) * step(w * 1.08, w * 0.80, m.2.abs());
                    out = mix(out, self.flesh(p, &lit, f.lip, 0.0, &s) + WHITE * (l.gloss(20) * 0.06), on * if r.build.woman { 0.85 } else { 0.42 });
                    let depth = -r.bust(m);
                    if mouth < 0.002 {
                        // White teeth above, dark below.
                        let low = 0.017 * f.mouth * (1.0 - (m.2 / w).powi(2)).max(0.0).sqrt();
                        let teeth = step(-low * 0.98 - 0.0010, -low * 0.78, y) * step(0.0, 0.25, f.mouth);
                        let inside = mix(V(0.075, 0.012, 0.012), V(0.86, 0.83, 0.79) * lerp(0.80, 1.0, step(0.0, -0.006, y)), teeth) * (l.dif * 0.40 + V(0.42, 0.42, 0.42));
                        out = mix(out, inside, step(0.001, 0.005, depth));
                    }
                }
                let above = step(-0.006, 0.010, y + 0.15 * x);
                let thick = if r.build.woman { 1.35 } else { 1.0 };
                let dark = near * step(0.0075 * thick, 0.0038 * thick, rim) * lerp(above, step(0.0040, 0.0, rim), shut);
                let warm = near * step(0.005, 0.0, rim) * (1.0 - above) * 0.45 * r.open;
                out = mix(out, f.lip * 0.30 * l.dif, warm);
                mix(out, V(0.022, 0.011, 0.009) + V(0.04, 0.03, 0.03) * l.gloss(8), dark * 0.95)
            }
            _ => self.0.color(p, m, id, &s),
        }
    }
    fn glass(&self, p: V) -> (f32, u8) {
        let r = self.0.rig();
        let a = self.0.glass(p);
        if r.wires.is_empty() { return a; }
        let k = (r.wire(p) - r.halo.1) * 0.9;
        if k < a.0 { (k, HALO) } else { a }
    }
    fn clear(&self, p: V, id: u8, l: &Lamp) -> (V, f32) { if id == HALO { (WHITE, 0.0) } else { self.0.clear(p, id, l) } }
    fn bends(&self, id: u8) -> f32 { if id == HALO { 1.0 } else { self.0.bends(id) } }
    fn cloud(&self, p: V, id: u8) -> (V, f32) {
        if id != HALO { return self.0.cloud(p, id); }
        let r = self.0.rig();
        let k = (1.0 - r.wire(p).max(0.0) / r.halo.1).max(0.0);
        (mix(r.halo.0, r.core, k.powi(4) * 0.6), r.halo.2 * k * k)
    }
}

/// Locks of hair in little boxes, each with a list of the locks that matter there.
pub struct Near { low: V, n: (usize, usize, usize), list: Vec<Vec<u16>>, all: Vec<u16> }
impl Near {
    const CELL: f32 = 0.040;
    pub fn new(locks: &[(V, V, f32, f32)]) -> Near {
        let pick = |f: fn(f32, f32) -> f32, s: f32, w: f32| locks.iter().flat_map(|l| [l.0, l.1]).fold(V(s, s, s), |m, p| V(f(m.0, p.0), f(m.1, p.1), f(m.2, p.2))) + V(w, w, w);
        let (low, high) = (pick(f32::min, 9.0, -0.08), pick(f32::max, -9.0, 0.08));
        let c = |x: f32| (x / Self::CELL).ceil() as usize + 1;
        let n = (c(high.0 - low.0), c(high.1 - low.1), c(high.2 - low.2));
        let list = (0..n.0 * n.1 * n.2).map(|i| {
            let p = low + V((i % n.0) as f32 + 0.5, (i / n.0 % n.1) as f32 + 0.5, (i / n.0 / n.1) as f32 + 0.5) * Self::CELL;
            let d: Vec<f32> = locks.iter().map(|l| limb(p, l.0, l.1, l.2, l.3)).collect();
            let most = d.iter().fold(9.0f32, |a, &b| a.min(b)) + Self::CELL * 1.7321 + 0.010;
            (0..locks.len()).filter(|&i| d[i] < most).map(|i| i as u16).collect()
        }).collect();
        Near { low, n, list, all: (0..locks.len() as u16).collect() }
    }
    /// The numbers of the locks near this point.
    pub fn at(&self, m: V) -> &[u16] {
        let q = (m - self.low) * (1.0 / Self::CELL);
        if q.0 < 0.0 || q.1 < 0.0 || q.2 < 0.0 || q.0 >= self.n.0 as f32 || q.1 >= self.n.1 as f32 || q.2 >= self.n.2 as f32 { return &self.all; }
        &self.list[q.0 as usize + self.n.0 * (q.1 as usize + self.n.1 * q.2 as usize)]
    }
}
