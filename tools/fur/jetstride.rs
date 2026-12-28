//! Jetstride: the walk hero. Sleek flying armour, always one step ahead.
use super::*;
use super::rig::*;
use super::moves::*;
use std::f32::consts::TAU;

const PEARL: u8 = 30;
const BLUE: u8 = 31;
const INK: u8 = 32;
const GLOW: u8 = 33;
const STEEL: u8 = 34;
const HELM: u8 = 35;
const FIN: u8 = 36;
const FIRE: u8 = 60;
const STREAK: u8 = 61;

const WHITEC: V = V(0.80, 0.81, 0.86);
const COBALT: V = V(0.012, 0.075, 0.420);
const DARK: V = V(0.012, 0.017, 0.042);
const AMBER: V = V(1.75, 0.165, 0.006);

/// A bone with a direction that is its front (knee cap, back of the hand).
#[derive(Clone, Copy)]
struct Bone { a: V, u: V, l: f32, f: V, s: V }
impl Bone {
    fn new(a: V, b: V, front: V, out: V) -> Bone {
        let d = b - a;
        let u = d.norm();
        let f = (front - u * front.dot(u)).norm();
        let s = u.cross(f);
        Bone { a, u, l: d.len(), f, s: if s.dot(out) < 0.0 { -s } else { s } }
    }
    /// Forward, along (0 to 1), and outward.
    fn at(&self, p: V) -> V { let q = p - self.a; V(q.dot(self.f), q.dot(self.u) / self.l, q.dot(self.s)) }
}
/// Below zero inside a block with flat faces; `f` holds the way each face looks and how far out it is.
fn gem(q: V, f: &[(V, f32)], k: f32) -> f32 { f.iter().fold(-9.0f32, |d, &(n, o)| smax(d, q.dot(n) / n.len() - o, k)) }

struct Jet { a: V, d: V, r: f32, l: f32, kind: u8 }

pub struct Stride { r: Rig, thigh: [Bone; 2], shin: [Bone; 2], upper: [Bone; 2], fore: [Bone; 2], jets: Vec<Jet>, palm: (V, V), flick: V }

impl Stride {
    pub fn new(m: &Move) -> Self {
        let face = Face { skin: V(0.700, 0.375, 0.225), blush: V(0.84, 0.24, 0.15), iris: V(0.07, 0.36, 0.13), mouth: 1.25, grin: 0.7, smirk: -0.06, neat: 1.0, jaw: 0.75, lean: 0.12, wide: 0.047, tall: 0.0345, ..FAIR };
        let mut r = Rig::posed(MAN, face, 0.94, m);
        let out = |i: usize| if i == 0 { V(0.0, 0.0, 1.0) } else { V(0.0, 0.0, -1.0) };
        let bones = |a: [V; 3], i: usize| { let (u, f) = ((a[1] - a[0]).norm(), (a[2] - a[1]).norm()); let _ = i; (u, f) };
        let thigh = [0, 1].map(|i| { let (u, f) = bones(r.legs[i], i); Bone::new(r.legs[i][0], r.legs[i][1], r.feet[i] * 0.3 - (f - u * f.dot(u)), out(i)) });
        let shin = [0, 1].map(|i| { let (u, f) = bones(r.legs[i], i); Bone::new(r.legs[i][1], r.legs[i][2], r.feet[i] * 0.5 + (u - f * f.dot(u)), out(i)) });
        let upper = [0, 1].map(|i| Bone::new(r.arms[i][0], r.arms[i][1], out(i) + V(0.0, 0.4, 0.0), V(1.0, 0.0, 0.0)));
        let fore = [0, 1].map(|i| Bone::new(r.arms[i][1], r.arms[i][2], -r.hands[i].1, V(1.0, 0.0, 0.0)));
        let palm = (r.held(0, 0.026), r.grip(0).2);
        let flying = m.view < 0.6;
        let warm = m.on * if flying { 0.35 } else { 1.0 };
        // The flames flicker.
        let live = |i: usize| m.on * (1.0 + 0.13 * ((m.t * 2.0 + 0.37 * i as f32) * TAU).sin());
        let mut jets = vec![Jet { a: palm.0 + palm.1 * 0.012, d: palm.1, r: 0.056, l: 0.40 * live(0), kind: 0 }];
        for i in 0..2 {
            let q = r.foot(V(0.0, 0.0, 0.0), i);
            let x = r.feet[i];
            let z = V(-x.2, 0.0, x.0).norm();
            let y = z.cross(x);
            let y = if y.1 < 0.0 { -y } else { y };
            let _ = q;
            let base = r.legs[i][2] - y * 0.105;
            let down = (y * -1.0 + (if i == 0 { V(-0.20, -0.30, 0.45) } else { V(-0.25, 0.0, 0.10) }) * if flying { 0.0 } else { 1.0 }).norm();
            jets.push(Jet { a: base + x * 0.020 - y * 0.004, d: down, r: 0.078, l: if i == 0 { 0.38 } else { 0.33 } * live(1 + i), kind: 0 });
            r.torch.push((base + down * 0.12, V(3.4, 0.60, 0.05) * warm, 0.20));
        }
        r.torch.push((palm.0 + palm.1 * 0.09, V(3.4, 0.60, 0.05) * warm, 0.18));
        // Streaks of speed, straight behind.
        let back = V(-m.view.cos(), -0.10, m.view.sin()).norm();
        let side = V(m.view.sin(), 0.0, m.view.cos());
        if m.on > 0.3 {
            for (k, (x, y, n, l, w)) in [(-0.14, 1.13, 0.09, 0.50, 0.015), (-0.34, 1.02, 0.02, 0.40, 0.009), (-0.34, 0.62, 0.02, 0.52, 0.013), (-0.34, 0.50, -0.10, 0.40, 0.017), (-0.38, 0.38, -0.12, 0.42, 0.009)].into_iter().enumerate() {
                let f = (m.t + k as f32 * 0.37).fract();
                let a = V(-back.0 * x, y, -back.2 * x) + side * n + back * (0.30 * f - 0.10);
                jets.push(Jet { a, d: back, r: w * (f * std::f32::consts::PI).sin().powf(0.5) * m.on, l, kind: 1 });
            }
        }
        Stride { r, thigh, shin, upper, fore, jets, palm, flick: V((m.t * TAU).cos(), (m.t * TAU).sin(), 0.0) * 1.1 }
    }
    /// Two chevrons that point forwards (to the viewer's right).
    fn sign(x: f32, y: f32) -> f32 {
        let c = |x: f32| { let k = x + y.abs() * 0.85; (k.abs() - 0.0105).max(y.abs() - 0.034) };
        c(x - 0.030).min(c(x + 0.004))
    }
    /// The dark field it sits on.
    fn field(x: f32, y: f32) -> f32 { ((x + 0.004).abs() * 0.86 + y.abs() * 0.5 - 0.058).max(y.abs() - 0.046) }
    /// How far into the opening of the helmet, seen from the front.
    fn opening(m: V) -> f32 {
        let z = m.2.abs();
        poly(z, m.1, &[(-0.05, 0.068), (0.0, 0.068), (0.050, 0.092), (0.100, 0.082), (0.124, 0.030), (0.124, -0.030), (0.100, -0.062), (0.092, -0.105), (0.064, -0.200), (-0.05, -0.200)])
    }
    fn torso(&self, p: V, put: &mut dyn FnMut(f32, u8)) {
        let r = &self.r;
        let q = r.torso_at(p);
        let far = egg(q, V(0.0, 0.86, 0.0), V(0.16, 0.25, 0.22));
        if far > 0.05 { put(far, INK); return; }
        let d = r.parts(p)[0];
        let a = V(q.0, q.1 - 0.930, q.2.abs());
        // Breastplate with flat faces, open under the arms.
        let flat = gem(a, &[(V(0.87, 0.40, 0.26), 0.143), (V(0.85, -0.42, 0.28), 0.142), (V(0.50, 0.05, 0.84), 0.192), (V(-1.0, 0.1, 0.2), 0.13)], 0.006);
        let mut k = smax(d - 0.036, flat, 0.006);
        k = smax(k, 0.842 + 0.42 * a.2 - q.1, 0.006);
        k = smax(k, q.1 - 1.030 + 0.25 * a.2, 0.006);
        k = smax(k, 0.084 - (V(0.0, (q.1 - 0.955) * 0.62, a.2 - r.build.shoulder - 0.034)).len(), 0.006);
        put(k, PEARL);
        // The emblem.
        if q.0 > 0.0 {
            let (x, y) = (-q.2, q.1 - 0.925);
            put(smax(smax(q.0 - 0.153, 0.06 - q.0, 0.004), Self::field(x, y), 0.004), INK);
        }
        // Stomach: plates like chevrons, and a pair along the sides.
        let v = (q.1 - 0.695 - 0.30 * a.2) / 0.050;
        let row = v - v.floor();
        let gap = (row - 0.5).abs() * 0.050 - 0.0205;
        let band = (0.700 - q.1 + 0.30 * a.2).max(q.1 - 0.880);
        let front = smax(smax(d - 0.012, gap, 0.004), band.max(a.2 - 0.060).max(0.003 - a.2).max(-q.0), 0.004);
        put(front, BLUE);
        let v = (q.1 - 0.670 + 0.55 * a.2) / 0.075;
        let row = v - v.floor();
        let side = smax(smax(d - 0.015, (row - 0.5).abs() * 0.075 - 0.032, 0.004), (0.700 - q.1).max(q.1 - 0.900).max(0.076 - a.2 + 0.0 * q.0), 0.004);
        put(side, PEARL);
        // Belt and buckle.
        put(smax(d - 0.014, (q.1 - 0.672).abs() - 0.021, 0.005), INK);
        put(gem(V(q.0 - 0.112, (q.1 - 0.672).abs(), q.2), &[(V(0.0, 1.0, 0.0), 0.027), (V(0.0, -1.0, 0.0), 0.027), (V(0.0, 0.6, 1.0), 0.042), (V(0.0, 0.6, -1.0), 0.042), (V(1.0, 0.0, 0.45), 0.016), (V(1.0, 0.0, -0.45), 0.016), (V(-1.0, 0.0, 0.0), 0.03)], 0.004), PEARL);
        // Collar.
        let c = r.chest + V(0.004, 0.055, 0.0);
        put(smax(drum(p - c, V(0.18, 1.0, -0.10).norm(), 0.082, 0.024, 0.008), 0.066 - (V(p.0 - c.0, 0.0, p.2 - c.2)).len(), 0.005), BLUE);
    }
    fn limbs(&self, p: V, put: &mut dyn FnMut(f32, u8)) {
        let r = &self.r;
        for i in 0..2 {
            let s = if i == 0 { 1.0 } else { -1.0 };
            let o = r.t.2 * s;
            // Shoulders: a big block with flat faces, a wing on top, a second plate below.
            let c = r.arms[i][0] + o * 0.012;
            if (p - c).len() < 0.24 {
                let q = p - c;
                let q = V(q.dot(r.t.0), q.dot(r.t.1), q.dot(o));
                let f = [(V(0.0, 0.92, 0.38), 0.083), (V(0.0, 0.35, 0.94), 0.092), (V(0.80, 0.42, 0.42), 0.088), (V(-0.80, 0.42, 0.42), 0.088), (V(0.92, -0.25, 0.10), 0.084), (V(-0.92, -0.25, 0.10), 0.084), (V(0.0, -0.75, 0.66), 0.082), (V(0.0, -1.0, 0.30), 0.060), (V(0.0, 0.1, -1.0), 0.062)];
                let g = gem(q, &f, 0.007);
                put(smax(g, -0.004 - q.1 + 0.25 * q.0.abs(), 0.004), PEARL);
                put(smax(g + 0.007, -0.022 - q.1 + 0.25 * q.0.abs(), 0.003), GLOW);
                put(smax(smax(g + 0.002, q.1 + 0.020 - 0.25 * q.0.abs(), 0.004), -0.070 - q.1 + 0.5 * q.0.abs(), 0.004), BLUE);
                let w = V(q.0, q.1 - 0.060, q.2 - 0.052);
                put(smax(poly(w.0, w.1, &[(0.070, -0.010), (0.0, 0.044), (-0.125, 0.078), (-0.080, 0.012), (-0.070, -0.03)]), (w.2 + 0.25 * w.1).abs() - 0.0065, 0.004), BLUE);
            } else { put((p - c).len() - 0.18, PEARL); }
            // Upper arm.
            let b = &self.upper[i];
            let mid = b.a + b.u * (b.l * 0.62);
            if (p - mid).len() < 0.16 {
                let v = b.at(p);
                let d = r.parts(p)[1 + i];
                put(smax(d - 0.009, (0.50 - v.1).max(v.1 - 0.84 + 1.2 * v.2.abs()) * b.l, 0.004), BLUE);
            } else { put((p - mid).len() - 0.10, BLUE); }
            // Gauntlets with a blade that runs back over the elbow.
            let b = &self.fore[i];
            let mid = b.a + b.u * (b.l * 0.5);
            if (p - mid).len() < 0.24 {
                let v = b.at(p);
                let x = V(v.0, 0.0, v.2);
                let y = v.1;
                let rad = lerp(0.066, 0.051, step(0.15, 0.95, y));
                let oct = (x.0.abs().max(x.2.abs())).max((x.0.abs() + x.2.abs()) * 0.74);
                let l = b.l;
                let k = smax(oct - rad, ((0.20 - y).max(y - 0.70)) * l, 0.006);
                put(k, PEARL);
                put(smax(oct - rad + 0.005, ((0.66 - y).max(y - 0.80)) * l, 0.004), GLOW);
                put(smax(oct - rad - 0.003, ((0.78 - y).max(y - 1.00)) * l, 0.006), BLUE);
                put(smax(poly(y * l, x.0, &[(0.135, 0.040), (0.130, 0.066), (-0.060, 0.112), (0.010, 0.040)]), x.2.abs() - 0.009, 0.004), BLUE);
            } else { put((p - mid).len() - 0.18, BLUE); }
        }
        // The thruster in the palm.
        let (c, n) = self.palm;
        put(ring(p - c, n, 0.030, 0.0065), STEEL);
        put(drum(p - c, n, 0.027, 0.004, 0.003), GLOW);
    }
    fn legs(&self, p: V, put: &mut dyn FnMut(f32, u8)) {
        let r = &self.r;
        for i in 0..2 {
            let b = &self.thigh[i];
            let mid = b.a + b.u * (b.l * 0.55);
            if (p - mid).len() < 0.26 {
                let v = b.at(p);
                let d = r.parts(p)[3 + i];
                let l = b.l;
                // Hip plate, then the long plate of the thigh.
                put(smax(smax(d - 0.020, ((0.06 - v.1).max(v.1 - 0.34 - 1.6 * v.0.abs().min(0.06) * -1.0)) * l, 0.004), 0.030 - v.2 + 0.0 * v.0, 0.006), PEARL);
                put(smax(smax(d - 0.013, ((0.27 - v.1 - 1.2 * v.2).max(v.1 - 0.86 + 1.0 * v.2.abs())) * l, 0.005), 0.004 - v.0 - 0.35 * v.2, 0.006), BLUE);
            } else { put((p - mid).len() - 0.19, BLUE); }
            let b = &self.shin[i];
            let mid = b.a + b.u * (b.l * 0.5);
            if (p - mid).len() < 0.28 {
                let v = b.at(p);
                let l = b.l;
                let y = v.1;
                // Knee.
                let q = V(v.0 - 0.030, y * l + 0.004, v.2);
                put(gem(q, &[(V(1.0, 0.45, 0.0), 0.034), (V(1.0, -0.45, 0.0), 0.034), (V(0.75, 0.0, 0.70), 0.040), (V(0.75, 0.0, -0.70), 0.040), (V(0.0, -1.0, 0.55), 0.058), (V(0.0, -1.0, -0.55), 0.058), (V(0.0, 1.0, 0.8), 0.050), (V(0.0, 1.0, -0.8), 0.050), (V(-1.0, 0.0, 0.0), 0.03)], 0.005), PEARL);
                // A shin guard with an edge down the middle, wide below like a boot of a racer.
                let x = V(v.0 + 0.004, 0.0, v.2);
                let rad = lerp(0.071, 0.058, step(0.10, 0.62, y)) + 0.010 * step(0.70, 1.0, y);
                let hex = (x.0 * 0.86 + x.2.abs() * 0.56).max(x.2.abs() * 0.97).max(-x.0 * 0.90 + x.2.abs() * 0.40);
                let top = 0.17 - 1.2 * (v.0 - 0.02).max(0.0);
                put(smax(hex - rad, ((top - y).max(y - 0.92)) * l, 0.006), PEARL);
                put(smax(hex - rad - 0.004, ((0.80 - y).max(y - 0.98)) * l, 0.005), BLUE);
                put(smax(hex - rad - 0.002, (v.2.abs() - 0.0065).max((0.36 - y).max(y - 0.74) * l).max(-v.0), 0.003), GLOW);
                // Fins at the calf.
                put(smax(poly(y * l, -v.0, &[(0.190, 0.040), (0.165, 0.074), (-0.010, 0.118), (0.050, 0.040)]), v.2.abs() - 0.009, 0.004), BLUE);
            } else { put((p - mid).len() - 0.22, BLUE); }
            // Plates of the boot.
            let q = r.foot(p, i);
            if (q - V(0.05, 0.05, 0.0)).len() < 0.17 {
                let a = V(q.0, q.1, q.2.abs());
                let g = gem(a, &[(V(0.45, 0.95, 0.0), 0.127), (V(0.80, 0.60, 0.25), 0.166), (V(0.80, 0.0, 0.62), 0.150), (V(0.15, 0.35, 0.90), 0.081), (V(0.0, 0.0, 1.0), 0.061), (V(-1.0, 0.15, 0.25), 0.066), (V(0.0, -1.0, 0.0), -0.012)], 0.006);
                put(smax(g, 0.052 - q.0 - 0.4 * q.1, 0.004), PEARL);
                put(smax(g + 0.004, q.0 + 0.4 * q.1 - 0.048, 0.004), BLUE);
                put(smax(g + 0.006, (q.0 + 0.4 * q.1 - 0.050).abs() - 0.008, 0.002), GLOW);
            } else { put((q - V(0.05, 0.05, 0.0)).len() - 0.13, BLUE); }
            // Nozzle below the sole.
            let j = &self.jets[1 + i];
            put(smax(drum(p - j.a, j.d, 0.046, 0.014, 0.004), -drum(p - j.a - j.d * 0.012, j.d, 0.036, 0.014, 0.002), 0.003), STEEL);
            put(drum(p - j.a, j.d, 0.037, 0.006, 0.002), GLOW);
        }
    }
    fn helmet(&self, m: V, put: &mut dyn FnMut(f32, u8)) {
        let r = &self.r;
        let a = V(m.0, m.1, m.2.abs());
        let b = r.bust(m).min(egg(m, V(-0.020, 0.050, 0.0), V(0.165, 0.145, 0.146)));
        let mut k = smax(b - 0.024, gem(a, &[(V(0.0, 0.90, 0.60), 0.200), (V(0.55, 0.85, 0.42), 0.200), (V(-0.55, 0.60, 0.55), 0.194), (V(-0.85, -0.10, 0.50), 0.178), (V(0.30, 0.10, 0.95), 0.152), (V(-0.45, 0.0, 0.88), 0.158)], 0.012), 0.010);
        // Cheek guards, an edge over the brow.
        k = smin(k, egg(a, V(0.020, -0.060, 0.118), V(0.078, 0.075, 0.034)), 0.02);
        let o = Self::opening(m);
        let cut = if m.0 > 0.0 { -o } else { -o.max(-m.0 * 2.0) };
        k = smax(k, cut * 0.8, 0.005);
        k = smax(k, -0.135 - a.1 + 0.5 * (-m.0).max(0.0), 0.008);
        put(k, HELM);
        // Fin: short and swept back.
        let q = V(m.0, m.1, m.2);
        put(smax(poly(q.0, q.1, &[(0.150, 0.110), (0.110, 0.196), (-0.030, 0.254), (-0.250, 0.282), (-0.200, 0.120), (0.0, 0.10)]), a.2 - lerp(0.024, 0.008, step(0.16, 0.26, q.1)), 0.005) * 0.95, FIN);
        // Discs over the ears, with a blade.
        let e = a - V(-0.005, -0.004, 0.168);
        put(drum(e, V(0.0, 0.0, 1.0), 0.046, 0.012, 0.005), BLUE);
        put(ring(e - V(0.0, 0.0, 0.012), V(0.0, 0.0, 1.0), 0.028, 0.0055), GLOW);
        put(smax(poly(e.0, e.1, &[(0.034, 0.000), (0.000, 0.052), (-0.215, 0.150), (-0.070, -0.020)]), (e.2 - 0.004).abs() - 0.007, 0.004), PEARL);
    }
}

impl Costume for Stride {
    fn rig(&self) -> &Rig { &self.r }
    fn reach(&self) -> f32 { 0.012 }
    fn furry(&self, _p: V, m: V) -> (f32, u8) {
        if m.len() > 0.30 { return (m.len() - 0.24, 1); }
        let a = V(m.0, m.1, m.2.abs());
        (limb(a, self.r.front(0.056, 0.024), self.r.front(0.070, 0.064), 0.0065, 0.0060).min(limb(a, self.r.front(0.070, 0.064), self.r.front(0.056, 0.096), 0.0060, 0.0028)), 1)
    }
    fn comb(&self, _p: V, m: V, n: V, _id: u8) -> (f32, V, V) { let c = self.r.world(V(0.0, 0.2, m.2.signum())); (0.007, V(0.075, 0.032, 0.014), (c - n * c.dot(n)).norm()) }
    fn extra(&self, p: V, m: V, put: &mut dyn FnMut(f32, u8)) {
        if m.len() < 0.42 { self.helmet(m, put); } else { put(m.len() - 0.36, HELM); }
        self.torso(p, put);
        self.limbs(p, put);
        self.legs(p, put);
    }
    fn color(&self, p: V, m: V, id: u8, s: &Shade) -> V {
        let r = &self.r;
        let q = r.torso_at(p);
        let pearl = |c: V| s.enamel(mix(c, V(0.62, 0.72, 0.95), 0.45 * s.edge));
        let seam = |c: V, d: f32| mix(c, DARK, line(d, 0.0032) * 0.85);
        match id {
            SUIT => {
                let (i, v, a) = r.place(p);
                if i == 0 && q.0 > -0.03 && (q.2.abs() - 0.068).abs() < 0.0065 && v > 0.69 && v < 0.90 { return s.light(AMBER); }
                if i == 1 || i == 2 { let b = self.upper[i - 1].at(p); if b.0 > 0.0 && b.2.abs() < 0.0055 && v < 1.0 { return s.light(AMBER); } }
                if i > 2 { let b = self.thigh[i - 3].at(p); if v < 1.0 && b.2 > 0.0 && (b.0 - 0.004).abs() < 0.007 && b.1 > 0.30 { return s.light(AMBER); } }
                let _ = a;
                s.stretch(DARK * 2.0)
            }
            GLOVE | BOOT => {
                if id == BOOT { let i = ((p - r.legs[1][2]).len() < (p - r.legs[0][2]).len()) as usize; let f = r.foot(p, i); return if f.0 > 0.090 { pearl(seam(WHITEC, f.0 - 0.092)) } else { s.enamel(COBALT) }; }
                let i = ((p - r.arms[1][2]).len() < (p - r.arms[0][2]).len()) as usize;
                let (d, _, n) = r.grip(i);
                let v = p - r.arms[i][2];
                if v.dot(n) < -0.008 && v.dot(d) < 0.075 { s.enamel(COBALT) } else { pearl(WHITEC * 0.92) }
            }
            SOLE => s.leather(DARK),
            GLOW => s.light(AMBER),
            STEEL => s.metal(V(0.52, 0.55, 0.62)),
            INK => {
                let (x, y) = (-q.2, q.1 - 0.925);
                if q.0 > 0.05 && y.abs() < 0.05 && x.abs() < 0.07 && Self::sign(x, y) < 0.0 { return s.light(AMBER); }
                s.enamel(DARK)
            }
            BLUE => s.enamel(COBALT),
            FIN => { let e = (m.1 - 0.222 - 0.13 * (-m.0 - 0.02)).abs(); if e < 0.008 && m.0 < 0.06 { s.light(AMBER) } else { s.enamel(COBALT) } }
            HELM => {
                let o = Self::opening(m);
                if m.0 > 0.0 && o < 0.012 { return s.enamel(COBALT); }
                // A cobalt stripe over the top, lines round the sides.
                let c = if m.2.abs() < 0.036 { COBALT } else { WHITEC };
                let c = seam(c, m.2.abs() - 0.038);
                let c = seam(c, m.0 + 0.035 + 0.35 * m.1);
                pearl(c)
            }
            PEARL => {
                let mut c = WHITEC;
                if q.1 > 0.84 && q.1 < 1.04 && q.2.abs() < 0.19 && q.0 > 0.0 { let g = seg(q.2.abs(), q.1, (0.066, 0.925), (0.092, 0.925)).min(seg(q.2.abs(), q.1, (0.092, 0.925), (0.112, 1.010))); if g < 0.0052 { return s.light(AMBER); } c = seam(c, g - 0.0075); }
                pearl(c)
            }
            _ => s.metal(V(0.6, 0.6, 0.65)),
        }
    }
    fn glass(&self, p: V) -> (f32, u8) {
        let mut o = (9.0f32, 0u8);
        for j in &self.jets {
            if j.l < 0.02 || j.r < 0.001 { continue; }
            let (t, c) = Self::on(j, p);
            let d = ((p - c).len() - j.r * Self::width(j, t)) * 0.7;
            // Short steps inside a flame, or it shows rings.
            let d = if d < 0.0 { d * 0.35 } else { d };
            if d < o.0 { o = (d, if j.kind == 0 { FIRE } else { STREAK }); }
        }
        o
    }
    fn clear(&self, _p: V, _id: u8, _l: &Lamp) -> (V, f32) { (WHITE, 0.0) }
    fn cloud(&self, p: V, id: u8) -> (V, f32) {
        let mut o = (WHITE, 0.0f32);
        for j in &self.jets {
            if (j.kind == 0) != (id == FIRE) || j.l < 0.02 || j.r < 0.001 { continue; }
            let (t, c) = Self::on(j, p);
            let k = 1.0 - (p - c).len() / (j.r * Self::width(j, t));
            if k <= 0.0 { continue; }
            if j.kind == 1 { let d = 110.0 * k * (1.0 - t).powf(1.2) * step(0.0, 0.10, t); if d > o.1 { o = (mix(V(1.9, 0.32, 0.03), V(2.6, 0.9, 0.2), step(0.5, 1.0, k)), d); } continue; }
            let n = noise(V(p.0 * 34.0, p.1 * 34.0, p.2 * 34.0) - j.d * (t * 4.0) + self.flick);
            let hot = step(0.20, 0.85, k * 0.98 - 0.70 * t + 0.15 * (n - 0.5));
            let d = 62.0 * k * (1.0 - t).powf(0.7) * (0.65 + 0.7 * n);
            if d > o.1 { o = (mix(V(1.9, 0.150, 0.006), V(3.2, 1.55, 0.30), hot), d); }
        }
        o
    }
}
impl Stride {
    fn on(j: &Jet, p: V) -> (f32, V) { let t = ((p - j.a).dot(j.d) / j.l).clamp(0.0, 1.0); (t, j.a + j.d * (t * j.l)) }
    fn width(j: &Jet, t: f32) -> f32 { if j.kind == 1 { return (1.0 - t).max(0.03).powf(0.6); } lerp(0.72, 1.0, step(0.0, 0.20, t)) * (1.0 - t).max(0.02).powf(0.75) * (1.0 + 0.10 * (t * 26.0).sin()) }
}

pub fn rest(yaw: f32) -> Move {
    let mut m = stand(yaw);
    m.wrist = [V(0.090, 0.700, 0.240), V(0.090, 0.700, -0.240)];
    m
}
pub fn power(t: f32) -> Move {
    let mut m = rest(0.10);
    let k = 0.012 * (t * TAU).sin();
    (m.nod, m.tip) = (0.03, 0.05);
    (m.by, m.twist, m.pitch, m.roll) = (V(0.0, k, 0.0), -0.16, -0.20, 0.12);
    m.wrist = [V(-0.180, 0.770 + k, 0.400), V(0.420, 1.060 + k, -0.330)];
    m.elbow = [V(-0.7, 0.2, 0.7), V(-0.2, -0.8, -0.6)];
    m.point = [V(-0.30, -0.10, 1.0), V(1.0, 0.16, -0.10)];
    m.palm = [V(-0.15, -1.0, 0.05), V(0.0, -1.0, 0.1)];
    m.curl = [0.12, 1.45];
    m.ankle = [V(-0.340, 0.330 + k, 0.190), V(0.130, 0.360 + k, -0.190)];
    m.knee = [V(1.0, 0.0, 0.3), V(1.0, 0.5, -0.1)];
    m.toe = [V(0.72, -0.50, 0.42), V(0.95, 0.10, -0.30)];
    (m.on, m.t) = (1.0, t);
    m
}
/// He does not run: he flies.
pub fn going(t: f32, run: bool) -> Move {
    if !run { return walk(t, false, 0.200); }
    let mut m = power(t);
    let k = 0.016 * (t * TAU).sin();
    (m.view, m.yaw, m.nod, m.tip) = (0.42, 0.34, 0.10, 0.0);
    (m.by, m.twist, m.pitch, m.roll) = (V(-0.12, 0.08 + k, 0.0), 0.10, -0.85, 0.0);
    m.wrist = [V(-0.08, 0.660 + k, 0.330), V(0.640, 1.060 + k, -0.150)];
    m.elbow = [V(-0.3, 0.8, 0.8), V(-0.2, -0.8, -0.8)];
    m.point = [V(-0.55, -0.60, 0.45), V(1.0, 0.10, 0.0)];
    m.palm = [V(-0.75, -0.55, 0.10), V(0.0, -1.0, 0.1)];
    m.ankle = [V(-0.560, 0.500 + k, 0.110), V(-0.440, 0.360 + k, -0.090)];
    m.knee = [V(0.3, -1.0, 0.2), V(0.6, -1.0, -0.1)];
    m.toe = [V(0.14, -0.98, 0.06), V(0.22, -0.96, -0.05)];
    m
}
