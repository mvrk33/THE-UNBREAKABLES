//! Six superheroes on the Commuter's bones: Long View, The Night Porter, Captain Tomorrow,
//! The Refill, Lady Voltage and Full Reach. Each has a face, a costume, a thing to
//! hold and a power of its own.

use super::*;
use super::commuter::{between as halfway, block, stand, walk as steps, Commuter, BOOT, EYE, EYE_R, HEAD, SOLE};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq)]
enum Who { LongView, Porter, Tomorrow, Refill, Voltage, Reach }
use Who::*;

const LINKS: usize = 9;
const CABLES: usize = 7;

/// What the Commuter's pose does not have.
#[derive(Clone)]
struct More {
    /// Which way the palms look, and how closed the hands are.
    palms: [V; 2],
    curl: [f32; 2],
    /// The thing they carry: its middle and its way up.
    prop: V, axis: V,
    cape: [V; LINKS],
    cables: [[V; LINKS]; CABLES],
    /// Long View's goggles: 0 on the forehead, 1 over the eyes.
    goggles: f32,
    /// How far the power is on.
    on: f32,
}
#[derive(Clone)]
struct Pose { b: commuter::Pose, m: More }

fn between(a: &Pose, b: &Pose, t: f32) -> Pose {
    let mut p = Pose { b: halfway(&a.b, &b.b, t), m: a.m.clone() };
    let (x, y, m) = (&a.m, &b.m, &mut p.m);
    for i in 0..2 {
        m.palms[i] = mix(x.palms[i], y.palms[i], t).norm();
        m.curl[i] = lerp(x.curl[i], y.curl[i], t);
    }
    for k in 0..LINKS {
        m.cape[k] = mix(x.cape[k], y.cape[k], t);
        for c in 0..CABLES { m.cables[c][k] = mix(x.cables[c][k], y.cables[c][k], t); }
    }
    (m.prop, m.axis) = (mix(x.prop, y.prop, t), mix(x.axis, y.axis, t).norm());
    (m.goggles, m.on) = (lerp(x.goggles, y.goggles, t), lerp(x.on, y.on, t));
    p
}

/// An arm to a wrist at `to`; the elbow goes towards `hint`, the hand towards `d`.
fn bent(s: V, to: V, hint: V, d: V, near: bool) -> Leg { stretched(s, to, hint, d, near, 1.0) }
/// The same with longer arms.
fn stretched(s: V, to: V, hint: V, d: V, near: bool, long: f32) -> Leg {
    let (l1, l2) = (0.170 * long, 0.150 * long);
    let v = to - s;
    let n = v.len().clamp(0.08, l1 + l2 - 0.002);
    let u = v.norm();
    let along = (l1 * l1 - l2 * l2 + n * n) / (2.0 * n);
    let h = (hint - u * hint.dot(u)).norm();
    let low = s + u * n;
    Leg { top: s, mid: s + u * along + h * (l1 * l1 - along * along).max(0.0).sqrt(), low, paw: low + d.norm() * 0.085, hind: near }
}
/// The palm of the near hand if the thumb points to `w`.
fn thumb(d: V, w: V) -> V { let d = d.norm(); let w = (w - d * w.dot(d)).norm(); w.cross(d) }
/// Where something sits that the near hand holds.
fn held(a: &Leg, palm: V, off: f32) -> V { let d = (a.paw - a.low).norm(); a.low + d * 0.062 + palm * off }

/// Long View's cape hangs from the shoulders; `wind` 1 lifts it level.
fn cape(p: &commuter::Pose, wind: f32, t: f32) -> [V; LINKS] {
    let mut out = [p.chest + V(-0.088, 0.105, 0.0); LINKS];
    let mut a = lerp(-1.40, -0.62, wind);
    for i in 1..LINKS {
        let f = i as f32;
        a += lerp(-0.012, 0.030, wind) + (0.02 + 0.11 * wind) * (t * TAU - f * 0.85).sin();
        out[i] = out[i - 1] + V(-a.cos(), a.sin(), 0.0) * 0.077;
    }
    out
}

/// Lady Voltage's cables grow from the hair. `live` 0 they hang, 1 they rise and spread.
fn cables(p: &commuter::Pose, live: f32, t: f32, back: f32) -> [[V; LINKS]; CABLES] {
    const ROOT: [V; CABLES] = [V(0.040, 0.158, 0.046), V(0.030, 0.160, -0.052), V(-0.040, 0.168, 0.030), V(-0.050, 0.160, -0.040), V(-0.085, 0.110, 0.082), V(-0.085, 0.110, -0.082), V(-0.125, 0.070, 0.0)];
    let mut n = 0;
    ROOT.map(|r| {
        let k = n as f32;
        n += 1;
        let to = |v: V| p.fwd * v.0 + p.up * v.1 + p.side * v.2;
        let out = (r - V(0.0, 0.03, 0.0)).norm();
        let mut d = to(out + V(-0.10, lerp(0.50, 0.05, live), 0.55 * out.2.signum() * (out.2.abs() > 0.1) as i32 as f32)).norm();
        let aim = (to(V(out.0 * 1.0 - 0.10, 0.0, out.2 * 2.6)) + V(0.0, 0.10, 0.0)).norm();
        let mut l = [p.head + to(r) * (HEAD * 0.93); LINKS];
        for i in 1..LINKS {
            let f = i as f32;
            let wag = V((t * TAU + k * 1.7 - f * 0.7).sin(), 0.0, (t * TAU + k * 2.3 - f * 0.6).cos()) * lerp(0.05, 0.20, live);
            let down = V(-back, -1.0, 0.0).norm() + to(V(-0.18, 0.0, out.2 * 0.35));
            d = mix(mix(d, down, 0.27), mix(d, aim, 0.18), live).norm();
            d = (d + wag * 0.5).norm();
            // The last link turns up a little, like a cable does.
            l[i] = l[i - 1] + d * lerp(0.037, 0.034, live);
        }
        l
    })
}

impl Who {
    /// The Commuter's pose with this hero's shoulders, hands, and thing to hold.
    fn dress(self, mut b: commuter::Pose, wind: f32, t: f32, going: bool) -> Pose {
        let wide = self.look().wide;
        for (a, z) in b.arms.iter_mut().zip([1.0f32, -1.0]) {
            let s = V(0.0, 0.0, 0.134 * (wide - 1.0) * z);
            (a.top, a.mid, a.low, a.paw) = (a.top + s, a.mid + s, a.low + s, a.paw + s);
        }
        let mut m = More { palms: [V(0.0, 0.0, -1.0), V(0.0, 0.0, 1.0)], curl: [0.85; 2], prop: V(0.0, 9.0, 0.0), axis: V(0.0, 1.0, 0.0), cape: [V(0.0, 0.0, 0.0); LINKS], cables: [[V(0.0, 0.0, 0.0); LINKS]; CABLES], goggles: 0.0, on: 0.0 };
        if self == LongView { m.cape = cape(&b, wind, t); }
        if self == Voltage { m.cables = cables(&b, 0.0, t, wind * 0.8); }
        let mut p = Pose { b, m };
        let bob = if going { 0.012 * (t * 2.0 * TAU + 0.4).sin() } else { 0.0 };
        if self == Tomorrow {
            p.m.prop = if going { p.b.chest + V(lerp(0.300, 0.400, step(0.5, 1.0, wind)), lerp(0.150, 0.235, step(0.5, 1.0, wind)) + 2.0 * bob, -0.060) } else { p.b.chest + V(0.235, 0.190, -0.215) };
            p.m.axis = V(0.20, 0.98, -0.10 + 4.0 * bob).norm();
        }
        let (to, d, up) = match (self, going) {
            (Porter, false) => (V(0.030, 0.030, 0.345), V(0.40, 0.10, 0.90), V(0.0, 1.0, 0.0)),
            (Porter, true) => (V(0.185, 0.045, 0.175), V(0.95, 0.10, 0.20), V(0.0, 1.0, 0.0)),
            // The water in front of the dark suit, where it can be seen.
            (Refill, false) => (V(0.215, -0.030, 0.190), V(0.74, 0.14, -0.50), V(0.0, 1.0, 0.0)),
            (Reach, false) => (V(0.030, 0.000, 0.350), V(0.55, 0.20, 0.75), V(0.0, 1.0, 0.0)),
            (Refill | Reach, true) => (V(0.165, -0.050, 0.170), V(0.98, 0.10, 0.10), V(0.0, 1.0, 0.0)),
            (Voltage, false) => (V(0.030, 0.020, 0.300), V(0.05, 0.95, 0.28), V(0.0, 0.0, 0.0)),
            (Voltage, true) => (V(0.160, -0.010, 0.170), V(0.30, 0.95, 0.10), V(0.0, 0.0, 0.0)),
            _ => return p,
        };
        self.carry(&mut p, V(to.0, to.1 + bob, to.2), d, up, V(0.04 * (t * TAU).sin() * going as i32 as f32, 0.0, 0.0));
        p
    }
    /// Puts the near wrist at `to`, seen from the chest, and the thing into that hand.
    fn carry(self, p: &mut Pose, to: V, d: V, up: V, tilt: V) {
        let s = p.b.arms[0].top;
        let a = bent(s, p.b.chest + to, V(-0.35, -1.0, 0.25), d, true);
        let palm = if self == Voltage { let d = d.norm(); let v = if p.b.view < 0.6 { V(0.50, 0.0, 0.85) } else { V(0.66, 0.0, 0.75) }; (v - d * v.dot(d)).norm() } else { thumb(d, up) };
        (p.b.arms[0], p.m.palms[0]) = (a, palm);
        let w = a.paw - a.low;
        let w = w.norm().cross(palm);
        match self {
            Porter => {
                p.m.curl[0] = 1.10;
                p.m.axis = (V(0.0, 1.0, 0.0) + tilt).norm();
                p.m.prop = held(&a, palm, 0.022) - p.m.axis * 0.135;
            }
            Voltage => {
                p.m.curl[0] = 0.16;
                p.m.axis = (a.paw - a.low).norm();
                p.m.prop = held(&a, palm, 0.026) + p.m.axis * 0.034;
            }
            _ => {
                p.m.curl[0] = 0.95;
                p.m.axis = (w + tilt).norm();
                p.m.prop = held(&a, palm, 0.040);
            }
        }
    }

    fn at_ease(self, yaw: f32, pitch: f32, open: f32, wave: Option<f32>, mouth: f32) -> Pose {
        let w = wave.unwrap_or(0.0);
        // The hood would hide her face if she looked far to the side.
        let yaw = if self == Refill { lerp(0.75, yaw, 0.74) } else { yaw };
        // Those with their hands free wave.
        let free = matches!(self, LongView | Tomorrow);
        let b = stand(yaw, pitch, open, if free { wave } else { None }, mouth);
        let mut p = self.dress(b, 0.0, 0.2 + w, false);
        if self == Porter && wave.is_none() && open < 2.0 { p.m.curl[1] = 0.9; }
        let Some(w) = wave else { return p };
        let up = V(0.0, 1.0, 0.0);
        match self {
            LongView => { p.m.palms[0] = V(1.0, 0.0, 0.0); p.m.curl[0] = 0.12; }
            Tomorrow => {
                p.m.palms[0] = V(0.85, 0.0, 0.35).norm();
                p.m.curl[0] = 0.12;
                p.m.prop = p.m.prop + V(0.0, 0.10 * w, 0.0);
                p.m.axis = V(0.2 + w, 0.95, -0.1).norm();
            }
            Porter => self.carry(&mut p, V(0.060, 0.115, 0.295), V(0.40, 0.25, 0.85), up, V(0.9 * w, 0.0, -0.8 * w)),
            Voltage => self.carry(&mut p, V(0.055, 0.085 + 0.1 * w, 0.265), V(0.05, 0.95, 0.20 + w), up, V(0.0, 0.0, 0.0)),
            Refill => self.carry(&mut p, V(0.225, 0.020 + 0.1 * w, 0.190), V(0.72, 0.32, -0.45), up, V(0.5 * w, 0.0, 0.0)),
            _ => self.carry(&mut p, V(0.050, 0.120 + 0.1 * w, 0.310), V(0.62, 0.35, 0.65), up, V(0.5 * w, 0.0, 0.0)),
        }
        p
    }

    /// The power, from standing (0) to its height (1).
    fn power(self, u: f32) -> Pose {
        let a = self.at_ease(0.75, 0.12, 1.0, None, 0.0);
        let e = step(0.0, 1.0, u);
        let up = V(0.0, 1.0, 0.0);
        match self {
            LongView => {
                // One hand takes the goggles from the forehead, then shades the eyes.
                let head = |yaw: f32, pitch: f32| { let mut p = self.at_ease(yaw, pitch, 1.0, None, 0.0); p.m.cape = cape(&p.b, 0.0, 0.2); p };
                let hand = |p: &mut Pose, at: V, d: V, palm: V| {
                    let b = &mut p.b;
                    let to = |v: V| b.fwd * v.0 + b.up * v.1 + b.side * v.2;
                    let (tip, d) = (b.head + to(at) * HEAD, to(d).norm());
                    b.arms[0].top = b.arms[0].top + V(0.0, 0.022, 0.0);
                    b.arms[0] = bent(b.arms[0].top, tip - d * 0.095, V(-0.25, -0.35, 1.0), d, true);
                    p.m.palms[0] = to(palm).norm();
                    p.m.curl[0] = 0.35;
                };
                let mut k1 = head(0.72, 0.05);
                hand(&mut k1, V(0.110, 0.105, 0.105), V(0.10, 0.90, -0.45), V(0.0, -0.3, -1.0));
                let mut k2 = head(0.66, 0.12);
                hand(&mut k2, V(0.140, 0.030, 0.108), V(0.10, 0.90, -0.45), V(0.0, -0.3, -1.0));
                k2.m.goggles = 1.0;
                let mut k3 = head(0.55, 0.22);
                hand(&mut k3, V(0.165, 0.082, 0.060), V(0.30, 0.42, -0.85), V(-0.2, -1.0, -0.3));
                k3.m.curl[0] = 0.12;
                (k3.m.goggles, k3.m.on, k3.b.mouth) = (1.0, 1.0, 0.25);
                k3.m.cape = cape(&k3.b, 0.55, 0.55);
                if u < 0.40 { between(&a, &k1, step(0.0, 0.40, u)) } else if u < 0.65 { between(&k1, &k2, (u - 0.40) / 0.25) } else { between(&k2, &k3, step(0.65, 1.0, u)) }
            }
            Porter => {
                let mut b = self.at_ease(1.00, 0.22, 1.0, None, 0.35);
                b.b.arms[0].top = b.b.arms[0].top + V(0.0, 0.018, 0.0);
                self.carry(&mut b, V(0.060, 0.260, 0.285), V(0.30, 0.35, 0.90), up, V(0.0, 0.0, 0.10));
                b.m.on = 1.0;
                between(&a, &b, e)
            }
            Tomorrow => {
                let mut b = self.at_ease(0.62, 0.15, 1.0, Some(0.05), 0.25);
                b.m.prop = a.m.prop + V(0.020, 0.075, -0.015);
                b.m.axis = V(-0.70, -0.32, 0.64).norm();
                b.m.on = 1.0;
                // The cup turns over by its side, not through its own middle.
                let mut p = between(&a, &b, e);
                let t = step(0.15, 0.9, u);
                let side = V(-0.74, 0.0, 0.67);
                let g = lerp(0.2, 1.95, t);
                p.m.axis = (up * g.cos() + side * g.sin()).norm();
                p
            }
            Refill => {
                let mut b = self.at_ease(0.95, 0.30, 1.0, None, 0.45);
                b.b.arms[0].top = b.b.arms[0].top + V(0.0, 0.018, 0.0);
                // Held out in front, clear of the face, where the water can fall into it.
                self.carry(&mut b, V(0.330, 0.110, 0.130), V(0.92, 0.35, -0.10), up, V(0.0, 0.0, 0.0));
                b.m.on = 1.0;
                between(&a, &b, e)
            }
            Voltage => {
                let mut b = self.at_ease(0.75, 0.20, 1.0, None, 0.35);
                self.carry(&mut b, V(0.050, 0.165, 0.275), V(0.00, 0.95, 0.35), up, V(0.0, 0.0, 0.0));
                b.m.cables = cables(&b.b, 1.0, 0.3, 0.0);
                b.m.on = 1.0;
                between(&a, &b, e)
            }
            Reach => {
                let mut b = self.at_ease(0.80, 0.34, 1.0, None, 0.5);
                // Grows from the toes to the fingertips.
                let (l1, l2) = (0.014, 0.026);
                b.b.hip = b.b.hip + V(0.0, l1, 0.0);
                b.b.chest = b.b.chest + V(0.0, l2, 0.0);
                b.b.head = b.b.head + V(0.0, -0.004, 0.0);
                for l in &mut b.b.legs {
                    l.top = l.top + V(0.0, l1, 0.0);
                    l.low = l.low + V(0.004, 0.034, 0.0);
                    l.paw = l.paw + V(-0.006, 0.0, 0.0);
                    l.mid = knee(l.top, l.low, 0.225, 0.225, 1.0);
                }
                // Both hands hold the bulb above the head.
                let at = V(b.b.head.0 + 0.010, 1.372, 0.0);
                for (i, z) in [1.0f32, -1.0].into_iter().enumerate() {
                    let s = b.b.arms[i].top + V(0.0, l2 + 0.026, -0.012 * z);
                    b.b.arms[i] = stretched(s, at + V(-0.018, -0.052, 0.076 * z), V(-0.15, 0.0, z), V(0.12, 0.90, -0.38 * z), i == 0, 1.26);
                    b.m.palms[i] = V(0.0, 0.0, -z);
                    b.m.curl[i] = 0.42;
                }
                b.m.axis = up;
                b.m.prop = at;
                b.m.on = 1.0;
                between(&a, &b, e)
            }
        }
    }

    fn look(self) -> Look {
        let l = Look {
            skin: V(0.62, 0.36, 0.235), blush: V(0.70, 0.27, 0.19), lip: V(0.56, 0.20, 0.165), iris: V(0.17, 0.085, 0.035),
            hair: (V(0.030, 0.017, 0.011), V(0.085, 0.045, 0.026)), brow: V(0.030, 0.016, 0.010),
            jaw: 1.0, chin: 1.0, nose: 1.0, lips: 1.0, lash: 0.92, tall: 1.0, broad: 1.0, eye: 0.0160, slant: 0.14, tip: 0.0, wide: 1.0, slim: 1.0, arms: 1.0,
            suit: V(0.2, 0.2, 0.2), deep: V(0.1, 0.1, 0.1), mark: WHITE, belt: V(0.8, 0.5, 0.085), clasp: V(0.95, 0.62, 0.20), boot: V(0.1, 0.1, 0.1), band: WHITE, glove: V(0.1, 0.1, 0.1),
        };
        match self {
            LongView => Look {
                skin: V(0.225, 0.100, 0.052), blush: V(0.36, 0.115, 0.065), lip: V(0.30, 0.095, 0.075), iris: V(0.13, 0.060, 0.022),
                hair: (V(0.010, 0.008, 0.008), V(0.030, 0.024, 0.022)), brow: V(0.012, 0.008, 0.007), nose: 1.25, lips: 1.35, jaw: 1.03, tall: 1.03, broad: 0.97, eye: 0.0165,
                suit: V(0.135, 0.050, 0.215), deep: V(0.062, 0.022, 0.110), mark: V(0.88, 0.52, 0.075), belt: V(0.80, 0.47, 0.070), clasp: V(0.86, 0.84, 0.78),
                boot: V(0.040, 0.016, 0.066), band: V(0.82, 0.48, 0.070), glove: V(0.046, 0.018, 0.076), wide: 1.05, ..l
            },
            Porter => Look {
                skin: V(0.66, 0.375, 0.265), blush: V(0.70, 0.23, 0.165), lip: V(0.64, 0.25, 0.21), iris: V(0.16, 0.27, 0.36),
                hair: (V(0.46, 0.45, 0.44), V(0.88, 0.87, 0.85)), brow: V(0.62, 0.60, 0.58), nose: 1.30, jaw: 1.05, lash: 0.80, broad: 1.03, eye: 0.0142, slant: 0.02, tip: 0.008,
                suit: V(0.165, 0.012, 0.028), deep: V(0.020, 0.018, 0.024), mark: V(0.86, 0.52, 0.085), belt: V(0.150, 0.010, 0.022), clasp: V(0.95, 0.60, 0.17),
                boot: V(0.014, 0.013, 0.016), band: V(0.014, 0.013, 0.016), glove: V(0.80, 0.77, 0.71), slim: 1.12, wide: 1.03, ..l
            },
            Tomorrow => Look {
                skin: V(0.520, 0.285, 0.170), hair: (V(0.024, 0.013, 0.009), V(0.080, 0.043, 0.027)), jaw: 1.16, chin: 1.55, lips: 0.90, tall: 1.06, broad: 0.98, eye: 0.0148, slant: 0.10, tip: 0.004,
                suit: V(0.62, 0.65, 0.68), deep: V(0.015, 0.105, 0.052), mark: V(0.015, 0.105, 0.052), belt: V(0.018, 0.120, 0.060), clasp: V(0.80, 0.83, 0.86),
                boot: V(0.014, 0.098, 0.050), band: V(0.70, 0.73, 0.76), glove: V(0.014, 0.098, 0.050), wide: 1.09, ..l
            },
            Refill => Look {
                skin: V(0.170, 0.076, 0.041), blush: V(0.230, 0.070, 0.042), lip: V(0.240, 0.072, 0.066), iris: V(0.095, 0.044, 0.018),
                brow: V(0.008, 0.006, 0.006), nose: 1.20, lips: 1.40, jaw: 0.92, lash: 1.0, tall: 0.98, broad: 1.0, eye: 0.0182, slant: 0.18, tip: -0.006,
                suit: V(0.030, 0.140, 0.430), deep: V(0.012, 0.050, 0.170), mark: V(0.90, 0.92, 0.94), belt: V(0.86, 0.87, 0.86), clasp: V(0.55, 0.78, 0.90),
                boot: V(0.84, 0.84, 0.81), band: V(0.40, 0.66, 0.80), glove: V(0.84, 0.84, 0.81), wide: 0.97, ..l
            },
            Voltage => Look {
                skin: V(0.640, 0.365, 0.235), lip: V(0.60, 0.105, 0.085), iris: V(0.12, 0.26, 0.17),
                hair: (V(0.40, 0.080, 0.010), V(0.80, 0.215, 0.024)), brow: V(0.230, 0.062, 0.014), jaw: 0.80, chin: 0.72, nose: 0.82, lips: 1.25, lash: 1.0, tall: 1.0, broad: 0.93, eye: 0.0182, slant: 0.26, tip: -0.005,
                suit: V(0.036, 0.039, 0.050), deep: V(0.020, 0.022, 0.030), mark: V(1.00, 0.270, 0.020), belt: V(0.92, 0.235, 0.018), clasp: V(0.62, 0.64, 0.68),
                boot: V(0.88, 0.225, 0.018), band: V(0.030, 0.032, 0.042), glove: V(0.88, 0.225, 0.018), wide: 0.89, slim: 0.86, arms: 0.88, ..l
            },
            Reach => Look {
                skin: V(0.570, 0.315, 0.195), hair: (V(0.034, 0.018, 0.011), V(0.110, 0.058, 0.034)), brow: V(0.030, 0.016, 0.010), jaw: 1.12, nose: 1.12, tall: 0.98, broad: 1.06, eye: 0.0150, slant: 0.08, tip: 0.005, iris: V(0.19, 0.105, 0.040),
                suit: V(0.640, 0.110, 0.042), deep: V(0.250, 0.030, 0.016), mark: V(0.92, 0.91, 0.88), belt: V(0.030, 0.044, 0.060), clasp: V(0.86, 0.84, 0.78),
                boot: V(0.028, 0.042, 0.058), band: V(0.84, 0.82, 0.77), glove: V(0.028, 0.042, 0.058), wide: 1.16, slim: 1.10, arms: 1.14, ..l
            },
        }
    }
}

struct Look {
    skin: V, blush: V, lip: V, iris: V, hair: (V, V), brow: V,
    jaw: f32, chin: f32, nose: f32, lips: f32, lash: f32,
    /// The head's height and width, the eyes' opening, their slant, and the length of the nose.
    tall: f32, broad: f32, eye: f32, slant: f32, tip: f32,
    wide: f32, slim: f32, arms: f32,
    suit: V, deep: V, mark: V, belt: V, clasp: V, boot: V, band: V, glove: V,
}

// What a point can belong to. BOOT and SOLE are the Commuter's.
const EYEBALL: u8 = 1;
const FACE: u8 = 2;
const TEETH: u8 = 4;
const INSIDE: u8 = 5;
const SUIT: u8 = 6;
const BELT: u8 = 7;
const CLASP: u8 = 8;
const GLOVE: u8 = 10;
const BROW: u8 = 14;
const CAPE: u8 = 16;
const COAT: u8 = 17;
const GOLD: u8 = 18;
const BLACK: u8 = 19;
const CAP: u8 = 20;
const HOOD: u8 = 21;
const DIAL: u8 = 22;
const CABLE: u8 = 23;
const PLUG: u8 = 24;
const PHONE: u8 = 25;
const FLAME: u8 = 26;
const CUP: u8 = 27;
const COFFEE: u8 = 28;
const PLATE: u8 = 29;
const NECK: u8 = 30;
const FRAME: u8 = 31;
// See-through things.
const TUMBLER: u8 = 40;
const WATER: u8 = 41;
const TANK: u8 = 42;
const LEMON: u8 = 60;
const LENS: u8 = 43;
const BULB: u8 = 44;
const PANE: u8 = 45;

/// A round bar of half length `h` along `u` with rounded edges.
fn drum(q: V, u: V, r: f32, h: f32, soft: f32) -> f32 {
    let y = q.dot(u);
    let x = (q - u * y).len();
    let d = (x - r + soft, y.abs() - h + soft);
    V(d.0.max(0.0), d.1.max(0.0), 0.0).len() + d.0.max(d.1).min(0.0) - soft
}
fn ring(q: V, u: V, r: f32, thick: f32) -> f32 {
    let y = q.dot(u);
    V((q - u * y).len() - r, y, 0.0).len() - thick
}

pub struct Hero { b: Commuter, m: More, who: Who, look: Look }

impl Hero {
    /// A point in the head's own axes and size.
    fn local(&self, p: V) -> V { let m = self.b.local(p); V(m.0, m.1 / self.look.tall, m.2 / self.look.broad) }
    fn bust(&self, m: V) -> f32 {
        let l = &self.look;
        let mut k = egg(m, V(-0.014, 0.038, 0.0), V(0.130, 0.130, 0.112));
        k = smin(k, egg(m, V(0.030, -0.046, 0.0), V(0.086, 0.082, 0.063 * l.jaw)), 0.070);
        k = smin(k, egg(m, V(0.068, -0.036, 0.044), V(0.040, 0.034, 0.036)), 0.040);
        k = smin(k, egg(m, V(0.084, -0.110, 0.0), V(0.026, 0.024, 0.026 * l.chin)), 0.050);
        k = smin(k, egg(m, V(0.016, -0.066, 0.046 * l.jaw), V(0.040, 0.030, 0.022)), 0.045);
        smin(k, egg(m, V(0.090, 0.056, 0.036), V(0.030, 0.018, 0.042)), 0.030)
    }
    fn smile(&self, z: f32) -> f32 { -0.0770 + 9.0 * z * z }
    fn face(&self, m: V) -> f32 {
        let (s, l) = (&self.b.p, &self.look);
        let mut k = self.bust(m);
        k = smin(k, limb(m, V(0.108, 0.018, 0.0), V(0.136 + l.tip, -0.024, 0.0), 0.012, 0.0155), 0.022);
        k = smin(k, egg(m, V(0.142 + l.tip, -0.027, 0.0), V(0.0135, 0.0135, 0.0135 * l.nose)), 0.010);
        k = smin(k, ball(m, V(0.128, -0.034, 0.0135 * l.nose), 0.0095), 0.008);
        k = smax(k, -egg(m, V(0.136, -0.0445, 0.0072 * l.nose), V(0.007, 0.0035, 0.0040)), 0.004);
        let y = self.smile(m.2);
        let fade = step(0.043, 0.010, m.2);
        k = smin(k, egg(V(m.0, m.1 - y, m.2), V(0.108, 0.0075, 0.0), V(0.0165, 0.0085 * l.lips, 0.032)), 0.010);
        k = smin(k, egg(V(m.0, m.1 - y, m.2), V(0.106, -0.0100 - 0.022 * s.mouth, 0.0), V(0.0165, 0.0100 * l.lips, 0.026)), 0.010);
        let gap = 0.0011 + 0.0125 * s.mouth * fade;
        let cut = smax((m.1 - y + 0.011 * s.mouth).abs() - gap, smax(m.2 - 0.038, 0.072 - m.0, 0.004), 0.004);
        k = smax(k, -cut, 0.004);
        if self.who != Refill {
            let e = V(0.96 * (m.0 + 0.012) + 0.28 * (m.1 + 0.004), 0.96 * (m.1 + 0.004) - 0.28 * (m.0 + 0.012), m.2 - 0.112);
            let mut ear = egg(e, V(0.0, 0.0, 0.004), V(0.022, 0.036, 0.013));
            ear = smax(ear, -egg(e, V(0.004, 0.003, 0.016), V(0.013, 0.024, 0.009)), 0.006);
            ear = smin(ear, egg(e, V(0.013, -0.004, 0.006), V(0.006, 0.010, 0.006)), 0.004);
            k = smin(k, ear, 0.010);
        }
        k = smin(k, ball(m, EYE, EYE_R + 0.004), 0.016);
        if s.open < 0.05 { return k; }
        lids(k, m - EYE + V(0.0, 0.0025, 0.0), self.b.eye, 0.0345, l.eye * s.open, l.slant * s.open)
    }
    fn scalp(&self, m: V) -> f32 {
        if self.who == Refill { return 0.0; }
        let line = if m.0 > 0.022 { 0.108 - 0.040 * step(0.045, 0.100, m.2) } else { lerp(0.040, -0.058, step(0.010, -0.050, m.0)) };
        let side = step(0.034, 0.018, m.0) * step(-0.004, 0.008, m.0) * step(0.080, 0.095, m.2);
        step(line - 0.006, line + 0.016, m.1).max(side * step(-0.030, -0.015, m.1))
    }
    /// Where the beard grows, 0 to 1.
    fn beard(&self, m: V) -> f32 {
        if !matches!(self.who, Porter | Reach) { return 0.0; }
        // Down from the ears, over the jaw and round the mouth.
        let cheek = lerp(-0.050, -0.012, step(0.040, 0.088, m.2));
        let mut k = step(cheek + 0.006, cheek - 0.010, m.1) * step(-0.030, 0.004, m.0);
        k = k.max(step(0.040, 0.026, m.0) * step(-0.010, 0.006, m.0) * step(0.080, 0.092, m.2) * step(0.030, 0.012, m.1));
        // The lips stay free.
        let o = self.b.p.mouth;
        let y = m.1 - self.smile(m.2) + 0.004 + 0.012 * o;
        let lips = V(m.2 / 0.040, y / (0.0145 + 0.012 * o), 0.0).len();
        k *= step(0.86, 1.16, lips) + step(0.06, 0.04, m.0);
        // And the nose.
        k.min(1.0) * step(0.010, 0.017, V(m.0 - 0.140, (m.1 + 0.028) * 0.8, m.2 * 0.8).len())
    }
    /// What hair and beard grow out of.
    fn locks(&self, p: V) -> f32 {
        if self.who == Refill { return 9.0; }
        let m = self.local(p);
        if m.len() > 0.32 { return (m.len() - 0.20) * HEAD; }
        let m = V(m.0, m.1, m.2.abs());
        let high = match self.who { LongView => 0.004, Porter => 0.0, Voltage => 0.010, _ => 0.012 } * step(0.105, 0.165, m.1);
        let hair = self.bust(m) + lerp(0.010, -0.002 - high, self.scalp(m));
        let hair = smax(hair, 0.075 - (m - V(0.095, -0.085, 0.0)).len(), 0.01);
        let on = self.beard(m);
        let hair = if on > 0.0 {
            let lip = smin(self.bust(m), egg(m, V(0.104, -0.063, 0.0), V(0.018, 0.012, 0.036)), 0.012);
            hair.min(lip + lerp(0.010, -0.003, on))
        } else { hair };
        hair * HEAD * 0.80
    }

    fn body(&self, p: V) -> f32 {
        let s = &self.b.p;
        let (w, n) = (self.look.wide, self.look.slim);
        let (f, u) = self.b.spine();
        let q = |c: V| { let d = p - c; V(d.dot(f), d.dot(u), d.2) };
        let c = q(s.chest);
        let mut k = egg(c, V(0.004, 0.010, 0.0), V(0.082, 0.120, 0.122 * w));
        k = smin(k, egg(V(c.0, c.1, p.2.abs()), V(0.034, if self.who == Voltage { 0.016 } else { 0.030 }, 0.050 * w), V(0.050, 0.050, 0.056)), 0.040);
        k = smin(k, egg(q(mix(s.hip, s.chest, 0.48)), V(0.0, 0.0, 0.0), V(0.070 * n, 0.105, 0.088 * n)), 0.060);
        smin(k, egg(q(s.hip), V(-0.006, 0.0, 0.0), V(0.082, 0.078, 0.100)), 0.060)
    }
    fn suit(&self, p: V, body: f32) -> f32 {
        let s = &self.b.p;
        let a = self.look.arms;
        let mut k = body;
        for l in &s.arms {
            let m = smin(limb(p, l.top, l.mid, 0.047 * a, 0.036 * a), limb(p, l.mid, mix(l.mid, l.low, 0.72), 0.036 * a, 0.029), 0.018);
            k = smin(k, m, 0.034);
        }
        let mut legs = 9.0f32;
        for l in &s.legs {
            let calf = mix(l.mid, l.low, 0.32) - (l.paw - l.low).norm() * 0.012;
            let m = smin(limb(p, l.top, l.mid, if self.who == Porter { 0.050 } else { 0.070 }, 0.047), limb(p, l.mid, l.low, 0.046, 0.033), 0.020);
            legs = legs.min(smin(m, ball(p, calf, 0.044), 0.030));
        }
        smin(k, legs, 0.034)
    }
    fn hand(&self, p: V, i: usize) -> f32 {
        let a = &self.b.p.arms[i];
        let far = (p - a.low).len() - 0.16;
        if far > 0.04 { return far; }
        let d = (a.paw - a.low).norm();
        let fore = (a.low - a.mid).norm();
        let palm = self.m.palms[i];
        let palm = (palm - d * palm.dot(d)).norm();
        // Towards the thumb.
        let w = if i == 0 { d.cross(palm) } else { palm.cross(d) };
        let q = p - a.low - d * 0.034;
        let mut k = block(V(q.dot(d), q.dot(w), q.dot(palm)), V(0.034, 0.030, 0.0165), 0.0155);
        let (curl, open) = (self.m.curl[i], step(0.5, 0.1, self.m.curl[i]));
        for n in 0..4 {
            let y = (n as f32 - 1.5) * 0.0145;
            let long = [0.031, 0.040, 0.043, 0.037][n];
            let r = a.low + d * 0.064 + w * y;
            let j = r + (d * curl.cos().max(0.12) + palm * curl.sin() * 0.7 + w * (y * 5.0 * open)).norm() * (long * 0.55);
            let e = j + (d * (curl * 1.9).cos() + palm * (curl * 1.9).sin() + w * (y * 5.0 * open)).norm() * (long * 0.55);
            k = smin(k, smin(limb(p, r, j, 0.0098, 0.0092), limb(p, j, e, 0.0092, 0.0080), 0.004), 0.006);
        }
        let r = a.low + d * 0.022 + w * 0.024;
        let fold = step(0.6, 1.0, curl);
        let j = r + (d * 0.75 + w * lerp(0.65, 0.35, fold) + palm * lerp(0.35, 0.8, fold)).norm() * 0.028;
        k = smin(k, limb(p, r, j, 0.0125, 0.0105), 0.010);
        k = smin(k, limb(p, j, j + (d * 0.95 + w * 0.25 * (1.0 - fold) + palm * 0.35 * (1.0 - open)).norm() * 0.022, 0.0105, 0.0085), 0.005);
        let cuff = limb(p, a.low - fore * 0.048, a.low + fore * 0.004, 0.0385, 0.0300);
        let cuff = smax(cuff, (-(p - a.low + fore * 0.052).dot(fore)).max((p - a.low).dot(fore) - 0.010), 0.005);
        smin(k, cuff, 0.010)
    }

    fn cape(&self, p: V) -> f32 {
        let c = &self.m.cape;
        let far = (p - c[LINKS / 2]).len() - 0.52;
        if far > 0.05 { return far; }
        let z = p.2;
        // How far down the cloth, then its curve round the back.
        let find = |x: f32| {
            let (mut best, mut at) = (9.0f32, 0.0);
            let q = V(x, p.1, 0.0);
            for i in 0..LINKS - 1 {
                let ab = c[i + 1] - c[i];
                let t = ((q - c[i]).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0);
                let d = (q - c[i] - ab * t).len();
                if d < best { best = d; at = i as f32 + t; }
            }
            (best, at / (LINKS - 1) as f32)
        };
        let (_, s) = find(p.0);
        let wrap = lerp(4.6, 0.35, step(0.0, 0.30, s)) * z * z;
        let fold = (0.002 + 0.020 * s) * ((z * 44.0 + 1.2 * (s * 5.0).sin()).sin() + 0.35 * (z * 90.0 + 2.0).sin());
        let (d, s) = find(p.0 - wrap - fold);
        let wide = lerp(0.146, 0.320, step(0.0, 0.9, s)) + 0.02 * s;
        (smax(d - 0.0045, z.abs() - wide, 0.006)) * 0.55
    }
    /// The skirt of the Porter's long coat.
    fn skirt(&self, p: V) -> f32 {
        let s = &self.b.p;
        let top = s.hip.1 + 0.060;
        let long = 0.335;
        let u = ((top - p.1) / long).clamp(0.0, 1.0);
        let far = (p.1 - top - 0.05).max(top - long - p.1);
        if far > 0.05 { return far; }
        let (a, b) = (s.legs[0].mid.0, s.legs[1].mid.0);
        let back = (s.chest.0 - s.hip.0).max(0.0) * 0.30;
        let x = s.hip.0 + u * ((a + b) * 0.5 - s.hip.0) * 0.8 - u * back;
        let spread = u * (a - b).abs() * 0.66;
        let (rx, rz) = (0.086 + 0.056 * u + spread.min(0.20), 0.113 + 0.056 * u);
        let q = V((p.0 - x) / rx, p.2 / rz, 0.0);
        let ang = p.2.atan2(p.0 - x);
        let fold = 0.010 * u * ((ang * 7.0).sin() + 0.4 * (ang * 13.0 + 1.0).sin());
        let shell = ((q.len() - 1.0) * rx.min(rz) - fold).abs() - 0.0055;
        // It parts in front.
        let slit = 0.006 + 0.050 * u - p.2.abs();
        let slit = if p.0 > x { slit } else { -1.0 };
        smax(smax(shell, slit, 0.008), (p.1 - top).max(top - long - p.1), 0.006) * 0.70
    }
    /// The hood: a shell round the head that leaves the face free.
    fn hood(&self, m: V) -> f32 {
        let mut k = self.bust(m - V(0.008, 0.0, 0.0));
        k = smin(k, egg(m, V(-0.052, 0.066, 0.0), V(0.092, 0.100, 0.080)), 0.045);
        k = smin(k, egg(m, V(-0.020, -0.115, 0.0), V(0.092, 0.070, 0.092)), 0.060);
        let k = k - 0.021 - 0.0022 * (m.1 * 30.0 + m.0 * 45.0 + noise(m * 12.0) * 3.0).sin() * step(0.05, -0.06, m.0);
        let shell = (k + 0.005).abs() - 0.006;
        // The rim is rolled. It runs from the forehead back over the cheeks and under the
        // chin, so that the face also shows when the head is turned away.
        let o = V((m.0 - 0.130).min(0.0) / 0.135, (m.1 + 0.004) / 0.124, m.2 / 0.175).len();
        let cut = (1.0 - o) * 0.124;
        let open = if m.0 > 0.0 { cut } else { -0.1 };
        let rim = V(k - 0.001, (o - 1.03) * 0.124, 0.0).len() - 0.0105;
        let rim = if m.0 > 0.0 { rim } else { 9.0 };
        smin(smax(shell, open, 0.006), rim, 0.006) * 0.80
    }

    /// Long View's goggles: the middle of a lens (for z above 0) and the way it looks.
    fn lens(&self) -> (V, V) {
        let g = self.m.goggles;
        let at = mix(V(0.094, 0.128, 0.048), V(0.128, 0.012, 0.049), g) + V(0.022 * (g * PI).sin(), 0.0, 0.0);
        (at, mix(V(0.66, 0.72, 0.20), V(0.95, 0.0, 0.26), g).norm())
    }
    fn goggles(&self, m: V) -> f32 {
        let (c, n) = self.lens();
        let q = m - c;
        let y = q.dot(n);
        let r = (q - n * y).len();
        let mut k = V((r - 0.0385).abs() - 0.0045, (y + 0.006).abs() - 0.013, 0.0);
        k = V(k.0.max(0.0), k.1.max(0.0), 0.0);
        let mut k = k.len() - 0.0035;
        // The bridge, and the strap round the head.
        k = k.min(limb(m, V(c.0 + 0.010, c.1, 0.0), V(c.0 + 0.012, c.1, 0.013), 0.0062, 0.0062));
        let back = V(-0.140, 0.050, 0.0);
        let up = { let d = V(c.0 - back.0, c.1 - back.1, 0.0).norm(); V(-d.1, d.0, 0.0) };
        let band = smax((self.bust(m) - 0.0110).abs() - 0.0040, (m - back).dot(up).abs() - 0.0125, 0.003);
        let band = smax(band, 0.040 - r, 0.003);
        k.min(band)
    }

    fn props(&self, p: V, put: &mut dyn FnMut(f32, u8)) {
        let (c, u) = (self.m.prop, self.m.axis);
        let q = p - c;
        let room = if self.who == Tomorrow { 0.30 } else { 0.17 };
        if q.len() > room { return put(q.len() - room + 0.02, PLATE); }
        match self.who {
            Porter => {
                // Base, roof with a chimney, four posts, a ring, and the flame.
                put(drum(q + u * 0.047, u, 0.036, 0.008, 0.004), BLACK);
                put(drum(q - u * 0.042, u, 0.037, 0.005, 0.003), BLACK);
                put(limb(p, c + u * 0.046, c + u * 0.070, 0.030, 0.010), BLACK);
                put(drum(q - u * 0.078, u, 0.010, 0.006, 0.003), BLACK);
                let x = V(0.0, 0.0, 1.0).cross(u).norm();
                let z = x.cross(u);
                for (a, b) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                    let o = (x * a + z * b) * 0.0225;
                    put(limb(p, c + o - u * 0.045, c + o + u * 0.042, 0.0032, 0.0032), BLACK);
                }
                let r = q - u * 0.112;
                put(ring(r, z, 0.028, 0.0036), BLACK);
                put(egg(V(q.dot(x), q.dot(u), q.dot(z)), V(0.0, -0.006, 0.0), V(0.0125, 0.026, 0.0125)), FLAME);
                put(drum(q + u * 0.035, u, 0.013, 0.008, 0.003), PLATE);
            }
            Voltage => {
                let n = { let v = self.m.palms[0]; (v - u * v.dot(u)).norm() };
                let w = u.cross(n);
                put(block(V(q.dot(u), q.dot(w), q.dot(n)), V(0.062, 0.031, 0.0052), 0.0050), PHONE);
            }
            Tomorrow => {
                let y = q.dot(u);
                let side = (q - u * y).len();
                let r = lerp(0.028, 0.037, ((y + 0.048) / 0.096).clamp(0.0, 1.0));
                // A paper cup without its lid.
                put(smax(smax(side - r, y.abs() - 0.048, 0.003), -smax(side - r + 0.004, 0.040 - y - 0.03, 0.002), 0.002) * 0.9, CUP);
                put(V(side - 0.0375, y - 0.048, 0.0).len() - 0.0032, CUP);
                let on = step(0.45, 1.0, self.m.on);
                put(drum(q - u * 0.026, u, 0.032, 0.002, 0.002), COFFEE);
                if on > 0.02 {
                    // The coffee has left the cup and hangs in the air.
                    let e = c + u * 0.052;
                    let d = (u + V(0.0, -0.55, 0.0)).norm();
                    let w = 0.10 * on;
                    let mut k = limb(p, e - u * 0.030, e + d * w * 0.55, 0.020, 0.0125);
                    k = smin(k, limb(p, e + d * w * 0.5, e + d * w + V(0.0, -0.030 * on, 0.0), 0.0130, 0.0100), 0.020);
                    k = smin(k, ball(p, e + d * w * 1.1 + V(0.004, -0.050 * on, 0.004), 0.0125 * on), 0.012);
                    for (a, b, z, r) in [(1.55, -0.055, 0.030, 0.0100), (0.95, -0.080, -0.035, 0.0075), (1.35, 0.012, -0.012, 0.0080), (1.75, -0.100, 0.004, 0.0068), (0.55, -0.045, 0.040, 0.0060)] {
                        k = k.min(ball(p, e + d * (w * a) + V(z * 0.6, b * on, -z), r * on));
                    }
                    put(k, COFFEE);
                }
            }
            Reach => {
                put(drum(q + u * 0.004, u, 0.0165 + 0.0014 * (q.dot(u) * 900.0).sin(), 0.016, 0.004), CLASP);
                put(ball(p, c - u * 0.021, 0.009), BLACK);
                // The wire that glows.
                let x = V(0.0, 0.0, 1.0).cross(u).norm();
                let y = q.dot(u);
                let s = q.dot(x);
                let wave = V(y - 0.066 - 0.007 * (s * 420.0).sin(), q.dot(x.cross(u)), (s.abs() - 0.017).max(0.0)).len() * 0.5 - 0.0016;
                put(wave, FLAME);
                for z in [-1.0, 1.0] { put(limb(p, c + u * 0.012 + x * (0.006 * z), c + u * 0.065 + x * (0.017 * z), 0.0013, 0.0011), PLATE); }
            }
            _ => {}
        }
    }

    /// The Refill's tank: its middle, on the back.
    fn tank(&self) -> (V, V) { let (f, u) = self.b.spine(); (self.b.p.chest - f * 0.150 - u * 0.022, u) }

    fn cloth(&self, p: V) -> (f32, u8) {
        let s = &self.b.p;
        let who = self.who;
        let (f, u) = self.b.spine();
        let body = self.body(p);
        let mut out = (self.suit(p, body), SUIT);
        if out.0 < 0.03 { out.0 -= self.b.folds(p); }
        let mut put = |d: f32, id: u8| if d < out.0 { out = (d, id) };
        let c = p - s.chest;
        let c = V(c.dot(f), c.dot(u), c.2);
        // The neck and a collar.
        put(limb(p, s.chest + u * 0.06, s.head - s.up * 0.11, 0.047, 0.043), NECK);
        put(V(V(c.0 - 0.006, 0.0, c.2).len() - 0.052, (c.1 - 0.118 + 0.16 * c.0) * 0.8, 0.0).len() - 0.0105, SUIT);
        let q = p - s.hip;
        let (x, y) = (q.dot(f), q.dot(u) - 0.052);
        if y.abs() < 0.08 {
            let n = if who == Porter { 1.08 } else { 1.0 };
            let r = V(x / (0.083 * n), q.2 / (0.101 * n), 0.0).len();
            put(smax(((r - 1.0) * 0.083).abs() - 0.0065, y.abs() - 0.0165, 0.004), BELT);
            put(block(V(x - 0.090 * n, y, q.2), V(0.008, 0.022, 0.028), 0.006), CLASP);
        }
        for l in &s.legs { let (d, id) = self.b.boot(p, l); put(d, id); }
        for i in 0..2 { put(self.hand(p, i), GLOVE); }
        match who {
            LongView => {
                put(self.cape(p), CAPE);
                for z in [-1.0f32, 1.0] { put(egg(c, V(0.052, 0.098, 0.068 * z), V(0.012, 0.016, 0.016)), CLASP); }
            }
            Porter => {
                put(self.skirt(p), COAT);
                // Two rows of buttons.
                if c.0 > 0.0 && body < 0.03 {
                    let z = c.2.abs() - 0.046;
                    let row = ((c.1 - 0.012) / 0.050).round().clamp(-3.0, 0.0) * 0.050 + 0.012;
                    put(smax(body - 0.0085, V(z, c.1 - row, 0.0).len() - 0.0098, 0.004), GOLD);
                }
                for (a, z) in s.arms.iter().zip([1.0f32, -1.0]) {
                    // Shoulder pieces with a fringe.
                    let e = p - a.top - V(0.0, 0.034, 0.010 * z);
                    let mut k = egg(e, V(0.0, 0.0, 0.0), V(0.043, 0.0125, 0.050));
                    let g = V(e.0 / 0.043, e.2 / 0.050, 0.0).len();
                    let ang = e.2.atan2(e.0);
                    if e.2 * z > -0.012 { k = smin(k, smax((g - 0.96).abs() * 0.043 - 0.0050 - 0.0018 * (ang * 26.0).sin(), (e.1 + 0.014).abs() - 0.016, 0.004) * 0.8, 0.004); }
                    put(k, GOLD);
                    // Gold round the sleeve.
                    let fore = (a.low - a.mid).norm();
                    let w = p - a.low + fore * 0.060;
                    put(V((w - fore * w.dot(fore)).len() - 0.0355, w.dot(fore), 0.0).len() - 0.0052, GOLD);
                }
                // Bow tie.
                let t = c - V(0.064, 0.096, 0.0);
                put(egg(V(t.0, t.1, t.2.abs()), V(0.0, 0.0, 0.022), V(0.010, 0.0135 , 0.020)).min(ball(t, V(0.004, 0.0, 0.0), 0.0085)), BLACK);
                // The keys.
                let k = p - s.hip - V(0.062, 0.004, 0.134);
                if k.len() < 0.16 {
                    put(ring(k, V(0.45, 0.0, 0.9), 0.0215, 0.0030), GOLD);
                    for (i, a) in [-0.42f32, 0.02, 0.44].into_iter().enumerate() {
                        let d = V(a.sin() * 0.9, -a.cos(), -a.sin() * 0.45).norm();
                        let r = V(0.0, -0.0215, 0.0);
                        put(limb(k, r, r + d * (0.058 - 0.006 * i as f32), 0.0030, 0.0030), GOLD);
                        let e = r + d * (0.052 - 0.006 * i as f32);
                        put(limb(k, e, e + V(d.1, -d.0, 0.0) * 0.011, 0.0036, 0.0036), GOLD);
                        put(ring(k - r - d * 0.012, V(0.45, 0.0, 0.9), 0.0085, 0.0028), GOLD);
                    }
                }
            }
            Tomorrow => put(drum(c - V(0.093, 0.012, 0.0), V(0.985, 0.17, 0.0).norm(), 0.054, 0.013, 0.005), DIAL),
            Refill => {
                // A slice of lemon on the rim of the glass.
                let g = p - self.m.prop - self.m.axis * 0.122;
                if g.len() < 0.14 {
                    let out = (V(0.94, 0.0, 0.34) - self.m.axis * self.m.axis.dot(V(0.94, 0.0, 0.34))).norm();
                    put(drum(g - out * 0.058, self.m.axis.cross(out), 0.042, 0.0070, 0.004), LEMON);
                }
                // The tank's caps, and two straps over the shoulders.
                let (t, u) = self.tank();
                let e = p - t;
                put(drum(e - u * 0.112, u, 0.062, 0.013, 0.008), PLATE);
                put(drum(e - u * 0.132, u, 0.024, 0.012, 0.005), BELT);
                put(drum(e + u * 0.112, u, 0.062, 0.013, 0.008), PLATE);
                put(block(V(e.dot(f) - 0.066, e.dot(u), e.2), V(0.016, 0.10, 0.045), 0.010), BELT);
                put(smax((body - 0.005).abs() - 0.0045, (c.2.abs() - 0.088).abs() - 0.0075, 0.003).max(0.052 - c.1 - 0.10 * step(0.0, 0.03, c.0)), CLASP);
            }
            _ => {}
        }
        self.props(p, &mut put);
        out
    }

    /// Warm light from a lantern or a bulb, cold light from a phone.
    fn lamp(&self, p: V, n: V) -> V {
        let (c, at, k) = match self.who {
            Porter => (V(1.0, 0.56, 0.20), self.m.prop, 0.020 + 0.040 * self.m.on),
            Reach => (V(1.0, 0.72, 0.34), self.m.prop + self.m.axis * 0.052, 0.050 * self.m.on),
            Voltage => { let v = self.m.palms[0]; (V(0.25, 1.0, 0.55), self.m.prop + v * 0.05, 0.004 + 0.008 * self.m.on) }
            _ => return V(0.0, 0.0, 0.0),
        };
        let v = at - p;
        let d = v.dot(v);
        c * (k * (n.dot(v.norm()) * 0.8 + 0.2).max(0.0) / (d + 0.006))
    }
}

impl Animal for Hero {
    fn view(&self) -> f32 { self.b.p.view }
    fn density(&self) -> f32 { 150.0 }
    fn skin(&self, p: V) -> f32 { self.locks(p) }
    fn reach(&self, p: V) -> f32 {
        let m = self.local(p);
        if (m - V(-0.02, 0.07, 0.0)).len() < 0.27 { 0.10 } else { 0.022 }
    }
    fn solid(&self, p: V) -> f32 {
        let h = (p - self.b.p.head).len();
        let head = if h < 0.40 { let m = self.local(p); let m = V(m.0, m.1, m.2.abs()); (if self.who == Refill { self.bust(m).min(self.hood(m)) } else { self.bust(m) }) * HEAD - 0.004 } else { h - 0.24 };
        head.min(self.cloth(p).0)
    }

    fn bare(&self, p: V) -> (f32, u8) {
        let mut out = self.cloth(p);
        out.0 *= 0.85;
        let mut put = |d: f32, id: u8| if d < out.0 { out = (d, id) };
        let h = self.local(p);
        if self.who == Voltage {
            let near = (p - self.b.p.head).len() - 0.62;
            if near > 0.05 { put(near, CABLE) } else {
                for c in &self.m.cables {
                    let far = (p - c[LINKS / 2]).len() - 0.23;
                    if far > 0.02 { put(far, CABLE); continue; }
                    for i in 0..LINKS - 1 { put(limb(p, c[i], c[i + 1], 0.0108, 0.0108), CABLE); }
                    let (e, d) = (c[LINKS - 1], (c[LINKS - 1] - c[LINKS - 2]).norm());
                    let x = d.cross(V(0.3, 0.2, 1.0)).norm();
                    let q = p - e - d * 0.014;
                    put(block(V(q.dot(d), q.dot(x), q.dot(d.cross(x))), V(0.020, 0.0205, 0.0135), 0.007), PLUG);
                    for s in [-1.0, 1.0] { put(limb(p, e + d * 0.03 + x * (0.0095 * s), e + d * 0.056 + x * (0.0095 * s), 0.0031, 0.0031), PLATE); }
                }
            }
        }
        if h.len() > 0.34 {
            put((h.len() - 0.24) * HEAD, FACE);
            return out;
        }
        let m = V(h.0, h.1, h.2.abs());
        let k = 0.88 * HEAD;
        put(self.face(m) * k, FACE);
        put(ball(m, EYE, EYE_R) * k, EYEBALL);
        let low = if matches!(self.who, Tomorrow | Reach) { -0.001 } else { 0.004 };
        let thick = if matches!(self.who, Porter | Reach | LongView) { 1.25 } else if self.who == Voltage { 0.72 } else { 1.0 };
        // Brows follow the bone.
        if m.0 > 0.04 && (m.1 - 0.06).abs() < 0.06 {
            let q = V(0.0, m.1, m.2);
            let (a, b, c) = (V(0.0, 0.0600 + low, 0.019), V(0.0, 0.0690, 0.046), V(0.0, 0.0580, 0.077));
            let line = smin(limb(q, a, b, 0.0036 * thick, 0.0046 * thick), limb(q, b, c, 0.0046 * thick, 0.0006), 0.006);
            let bone = smin(self.bust(m), ball(m, EYE, EYE_R + 0.004), 0.016) - 0.0020;
            put((smax(line, bone, 0.003) + 0.0014 * noise(V(p.0 * 120.0, p.1 * 120.0, p.2 * 420.0)) - 0.0010) * k * 0.9, BROW);
        }
        match self.who {
            LongView => put(self.goggles(m) * k, FRAME),
            Refill => put(self.hood(m) * HEAD, HOOD),
            Porter => {
                // A round cap with a small peak.
                let u = V(-0.10, 0.99, 0.0).norm();
                let q = h - V(-0.014, 0.148, 0.0);
                put(drum(V(q.0 * 0.93, q.1, q.2), u, 0.121, 0.052, 0.012) * k, CAP);
                let e = q - V(0.075, -0.044, 0.0);
                put(smax(egg(e, V(0.0, 0.0, 0.0), V(0.082, 0.020, 0.098)), -egg(e, V(-0.006, -0.012, 0.0), V(0.084, 0.022, 0.100)), 0.004) * k * 0.8, BLACK);
                put(ball(q, V(0.126, 0.012, 0.0), 0.012) * k, GOLD);
            }
            _ => {}
        }
        if self.b.p.mouth > 0.05 {
            let y = self.smile(m.2);
            put(egg(m, V(0.066, -0.080, 0.0), V(0.034, 0.026, 0.036)) * k, INSIDE);
            put(smax(egg(m, V(0.072, y + 0.002, 0.0), V(0.034, 0.0105, 0.030)), y - 0.0065 - m.1, 0.002) * k, TEETH);
        }
        out
    }

    fn glass(&self, p: V) -> (f32, u8) {
        let (c, u) = (self.m.prop, self.m.axis);
        let q = p - c;
        match self.who {
            Refill => {
                let mut out = (9.0f32, TUMBLER);
                let mut put = |d: f32, id: u8| if d.abs() < out.0.abs() { out = (d, id) };
                if q.len() < 0.30 {
                    // Much larger than life, so that it can be read at a small size.
                    const BIG: f32 = 1.85;
                    let q = (q - u * 0.022) * (1.0 / BIG);
                    let y = q.dot(u);
                    let r = lerp(0.0265, 0.0345, ((y + 0.045) / 0.105).clamp(0.0, 1.0));
                    let side = (q - u * y).len();
                    put(smax(side - r, (y - 0.0075).abs() - 0.0525, 0.003) * BIG, TUMBLER);
                    put(smax(side - r + 0.0045, (y + 0.038).min(0.0).abs().max(y - lerp(0.040, 0.050, self.m.on)), 0.002).max(-0.038 - y) * BIG, WATER);
                } else { put(q.len() - 0.25, TUMBLER); }
                let (t, u) = self.tank();
                let e = p - t;
                if e.len() < 0.24 {
                    put(drum(e, u, 0.062, 0.108, 0.012), TANK);
                    let level = 0.070 - 0.055 * self.m.on;
                    let y = e.dot(u);
                    put(smax((e - u * y).len() - 0.056, (y - level).max(-0.098 - y), 0.004), WATER);
                } else { put(e.len() - 0.20, TANK); }
                out
            }
            LongView => {
                let h = self.local(p);
                if h.len() > 0.30 { return ((h.len() - 0.25) * HEAD, LENS); }
                let (c, n) = self.lens();
                let q = V(h.0, h.1, h.2.abs()) - c;
                let y = q.dot(n);
                let r = (q - n * y).len();
                (smax(r - 0.036, (y - 0.004 + r * r * 5.0).abs() - 0.0022, 0.001) * HEAD * 0.9, LENS)
            }
            Porter => (if q.len() > 0.12 { q.len() - 0.08 } else { drum(q + u * 0.002, u, 0.0275, 0.038, 0.004) }, PANE),
            Reach => {
                if q.len() > 0.16 { return (q.len() - 0.11, BULB); }
                (smin(ball(p, c + u * 0.074, 0.0465), limb(p, c + u * 0.012, c + u * 0.047, 0.0155, 0.028), 0.020), BULB)
            }
            _ => (9.0, 0),
        }
    }
    fn clear(&self, _p: V, id: u8, l: &Lamp) -> (V, f32) {
        let shine = l.window(0.05);
        let on = self.m.on;
        let edge = l.fres.min(1.0);
        match id {
            WATER => {
                // Bright by itself: it is what she is here for.
                let k = 0.86 + 0.14 * edge;
                (V(0.030, 0.42, 0.86) * l.dif * 0.80 + V(0.02, 0.30, 0.56) + l.sky * (edge * 0.7) + WHITE * (shine * 0.8), k + 0.35 * shine)
            }
            LENS => {
                // Pale blue above, gold where it is on.
                let c = mix(V(0.42, 0.72, 0.86), V(1.05, 0.78, 0.30), on);
                (c * l.dif * 0.55 + l.sky * (0.4 + edge) + WHITE * (shine * 1.1) + c * (0.35 * on), 0.34 + 0.18 * (1.0 - self.m.goggles) + 0.40 * on + 0.6 * edge + 0.7 * shine)
            }
            BULB => (mix(l.sky * (0.6 + edge) + WHITE * shine, V(1.35, 1.02, 0.42), 0.30 + 0.60 * on), 0.30 + 0.6 * edge + 0.6 * shine + 0.40 * on),
            PANE => (V(1.25, 0.72, 0.22) * (0.75 + 0.5 * on) + WHITE * (shine * 0.7), 0.28 + 0.12 * on + 0.4 * edge + 0.4 * shine),
            _ => (l.sky * (0.8 + edge) + WHITE * (shine * 1.2) + V(0.10, 0.16, 0.18), 0.17 + 0.75 * edge + 0.65 * shine),
        }
    }

    fn coat(&self, p: V, n: V) -> (f32, V, V) {
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        let (dark, light) = self.look.hair;
        let beard = self.beard(m);
        let c = mix(dark, light, noise(V(p.0 * 30.0, p.1 * 30.0, p.2 * 60.0)));
        let lock = V(noise(p * 13.0) - 0.5, noise(p * 13.0 + V(9.0, 1.0, 4.0)) - 0.5, noise(p * 13.0 + V(3.0, 7.0, 2.0)) - 0.5);
        if beard > 0.02 && h.1 < 0.030 && self.scalp(m) < 0.5 {
            // Short on the upper lip and the cheeks, longer on the chin.
            let chin = step(-0.070, -0.120, m.1) * step(0.0, 0.05, m.0);
            let lip = step(0.090, 0.105, m.0) * step(-0.074, -0.064, m.1);
            let long = lerp(0.017, 0.032, chin) * lerp(1.0, 0.62, lip);
            let way = self.b.world(V(0.25 + 0.3 * chin, -1.0, h.2.signum() * lerp(-0.15, 0.95, lip))) + lock * 0.6;
            let c = if self.who == Porter { mix(c, WHITE * 0.86, 0.45 * chin) } else { c };
            return ((long * beard * (0.8 + 0.35 * noise(p * 20.0))).max(0.0012), c, (way - n * way.dot(n)).norm());
        }
        let on = self.scalp(m);
        let top = step(0.070, 0.135, h.1);
        let front = step(0.0, 0.075, h.0) * top;
        let c = c * lerp(0.72, 1.0, step(-0.02, 0.12, h.1));
        let down = V(-0.55, -0.85, 0.0);
        let (long, way, c, wild) = match self.who {
            // Close-cropped curls.
            LongView => (lerp(0.011, 0.019, top), V(-0.3, 0.2, 0.5), c, 2.4),
            Porter => (0.017, down, c, 0.5),
            // Back from the forehead, with one white streak.
            Tomorrow => {
                let streak = step(0.026, 0.014, (h.2 - 0.052 + 0.020 * (h.0 * 14.0).sin()).abs()) * step(-0.10, -0.02, h.0) * step(0.075, 0.10, h.1);
                (lerp(0.015, 0.040, top) + 0.012 * front, mix(down, V(-0.75, 0.22 + 0.75 * front, 0.30), top), mix(c, V(0.88, 0.87, 0.85), streak), 0.35)
            }
            Voltage => (lerp(0.020, 0.030, top), V(-0.95, 0.10 + 0.25 * front, 0.15 * h.2.signum()), c, 0.25),
            _ => (lerp(0.015, 0.030, top) + 0.010 * front, mix(down, V(0.20, 0.85, -0.35), top), c, 0.9),
        };
        let long = long * on * (0.80 + 0.35 * noise(p * 16.0));
        let way = self.b.world(way) + lock * wild;
        (long.max(0.0012), c, (way - n * way.dot(n)).norm())
    }

    fn bump(&self, p: V, id: u8, n: V) -> V {
        let r = |k: f32| V(noise(p * k) - 0.5, noise(p * k + V(4.0, 4.0, 4.0)) - 0.5, noise(p * k + V(9.0, 1.0, 1.0)) - 0.5);
        let k = match id {
            FACE | NECK => {
                let m = self.local(p);
                // Laughter lines beside an older face's eyes.
                let old = if self.who == Porter { step(0.030, 0.012, (V(m.1 - 0.012, m.2.abs() - 0.092, 0.0)).len()) * ((m.1 - 0.012) * 420.0 - (m.2.abs() - 0.09) * 120.0).sin() * 0.16 } else { 0.0 };
                r(230.0) * 0.05 + self.b.p.up * old
            }
            SUIT | COAT | HOOD | CAP => r(260.0) * 0.16,
            CAPE => r(200.0) * 0.10,
            BELT => r(150.0) * 0.20,
            BOOT | GLOVE => r(130.0) * 0.10,
            BROW => r(300.0) * 0.8,
            GOLD => r(120.0) * 0.12,
            _ => return n,
        };
        (n + k).norm()
    }

    fn paint(&self, p: V, id: u8, l: &Lamp) -> V {
        let l = &Lamp { dif: l.dif + self.lamp(p, l.n), ..*l };
        let (s, k, who) = (&self.b.p, &self.look, self.who);
        let h = self.local(p);
        let m = V(h.0, h.1, h.2.abs());
        let hollow = self.hollow(p, l.n);
        let leather = |c: V, wear: f32| {
            let c = c * (0.86 + 0.28 * noise(p * 26.0)) * lerp(1.0, 0.8 + 0.4 * noise(p * 90.0), wear);
            c * l.dif * hollow.max(0.30) + l.sky * (l.fres * 0.30 + 0.012) + WHITE * (l.gloss(16) * 0.10 + l.window(0.22) * 0.05)
        };
        let metal = |c: V| c * (l.sky * 0.80 + l.dif * 0.30) + mix(c, WHITE, 0.5) * (l.window(0.12) * 0.9 + l.gloss(20) * 0.25);
        let cloth = |c: V| {
            let weave = 0.86 + 0.28 * noise(p * 210.0);
            c * l.dif * weave * hollow.max(0.28) + (c + V(0.02, 0.02, 0.02)) * (l.n.dot(l.rim).max(0.0).powi(2) * 0.38 * hollow) + l.sky * (l.fres * 0.16) + WHITE * (l.gloss(7) * 0.022 * hollow)
        };
        let (f, u) = self.b.spine();
        let q = p - s.chest;
        let (x, y, z) = (q.dot(f), q.dot(u), p.2.abs());
        let line = |d: f32, w: f32| step(w + 0.0014, w - 0.0010, d.abs());
        match id {
            EYEBALL => {
                let z = h.2.signum();
                let q = (h - V(EYE.0, EYE.1, EYE.2 * z)).norm();
                let look = V(1.0, 0.0, 0.05 * z).norm();
                let a = q.dot(look).clamp(-1.0, 1.0).acos();
                let fibres = 0.65 + 0.7 * noise(q * 34.0) * noise(q * 70.0 + V(3.0, 1.0, 2.0)).sqrt();
                let iris = mix(k.iris * 1.35, k.iris * 0.85, step(0.35, 0.62, a)) * fibres;
                let lid = step(-0.027, 0.004, -(h.1 - EYE.1) + 0.020 * s.open) * 0.55 + 0.45;
                l.eye(a * 1.86, 0.52, iris, V(0.80, 0.78, 0.76), 0.10, lid)
            }
            FACE | NECK => {
                let mut c = k.skin * (0.96 + 0.08 * noise(p * 40.0));
                let mut lip = 0.0;
                let mut hole = 1.0;
                if id == FACE {
                    let blush = step(0.060, 0.010, (m - V(0.095, -0.040, 0.058)).len()).max(0.7 * step(0.030, 0.008, (m - V(0.146, -0.027, 0.0)).len())).max(0.6 * step(0.098, 0.115, m.2));
                    c = mix(c, k.blush, if who == Porter { 0.50 } else { 0.32 } * blush);
                    // The skin under a beard is darker.
                    c = mix(c, k.hair.0 * 0.8, 0.85 * self.beard(m));
                    let y = self.smile(m.2);
                    let fat = 0.0085 * (k.lips - 1.0).max(0.0);
                    lip = step(0.017 + fat, 0.008 + fat, (m.1 - y + 0.002 + 0.011 * s.mouth).abs() - 0.010 * s.mouth) * step(0.040, 0.030, m.2) * step(0.080, 0.095, m.0);
                    c = mix(c, k.lip, if who == Voltage { 0.88 } else { 0.66 } * lip);
                    let line = step(0.0030, 0.0008, (m.1 - y).abs()) * step(0.045, 0.038, m.2) * step(0.072, 0.09, m.0) * step(0.3, 0.05, s.mouth);
                    c = mix(c, k.lip * 0.28, 0.75 * line);
                    hole = step(0.0040, 0.0082, V((m.0 - 0.136) * 0.7, m.1 + 0.0430, m.2 - 0.0074 * k.nose).len());
                    let e = m - EYE;
                    let t = (k.eye * s.open).max(0.003);
                    let rim = step(0.0062, 0.0015, ((V(e.2 / 0.035, (e.1 + 0.0025 - k.slant * s.open * e.2 - 0.004 * (1.0 - s.open) * ((e.2 / 0.03).powi(2) - 0.5)) / t, 0.0).len() - 1.0) * t).abs()) * step(0.05, 0.08, m.0);
                    let fold = step(0.0040, 0.0008, ((V(e.2 / 0.038, (e.1 - 0.0045 - k.slant * e.2) / (k.eye + 0.0035), 0.0).len() - 1.0) * k.eye).abs()) * step(0.004, 0.012, e.1) * step(0.05, 0.08, m.0);
                    c = c * (1.0 - 0.38 * fold * step(0.2, 0.6, s.open));
                    c = mix(c, V(0.020, 0.010, 0.008), rim * step(0.013, 0.019, m.2) * if e.1 > -0.002 || s.open < 0.2 { k.lash } else { 0.30 });
                }
                let sh = self.shadow(p + l.n * 0.02, l.key);
                let nl = l.n.dot(l.key);
                let w = |k: f32| ((nl + k) / (1.0 + k)).max(0.0) * lerp(sh, 1.0, k * 0.30);
                let lit = V(KEY.0 * w(0.42), KEY.1 * w(0.20), KEY.2 * w(0.13)) + mix(GROUND, SKY, 0.5 + 0.5 * l.n.1) * (0.95 * hollow.max(0.35)) + self.lamp(p, l.n);
                let rim = l.n.dot(l.rim).max(0.0).powi(2) * 0.30;
                // Dark skin shows its light in the shine.
                let deep = step(0.45, 0.10, k.skin.0);
                (c * lit * lerp(1.0, 1.22, deep) + V(0.9, 0.75, 0.65) * (rim * hollow * 0.5) + l.sky * (l.fres * 0.20) + WHITE * ((l.gloss(12) * lerp(0.060, 0.085, deep) + l.gloss(50) * (0.05 + 0.06 * deep + 0.16 * lip)) * sh)) * lerp(0.10, 1.0, hole)
            }
            TEETH => V(0.88, 0.85, 0.79) * l.dif * 0.80 + l.sky * l.fres * 0.4,
            INSIDE => V(0.22, 0.045, 0.040) * l.dif * 0.8,
            BROW => k.brow * l.dif * 0.95 + (k.brow + V(0.04, 0.03, 0.02)) * (l.gloss(8) * 0.18),
            SUIT => {
                let leg = step(0.02, -0.03, (p - s.hip).dot(u) + 0.02);
                let body = step(0.17, 0.13, z);
                let front = step(0.01, 0.03, x);
                let edge = z - 0.10 * (y + 0.10).max(0.0);
                let panel = step(0.070, 0.082, edge) * body * step(0.05, 0.0, y) * (1.0 - leg);
                let seam = step(0.0024, 0.0008, (edge - 0.076).abs()) * body * step(0.05, 0.0, y) * (1.0 - leg);
                let mut c = mix(k.suit, k.deep, panel.max(leg * 0.85));
                match who {
                    LongView => {
                        // An open eye.
                        let v = y - 0.014;
                        let rim = V(z, v.abs() + 0.052, 0.0).len() - 0.080;
                        let mark = line(rim, 0.0036).max(step(0.0128, 0.0108, V(z, v, 0.0).len())).max(line(V(z, v, 0.0).len() - 0.0190, 0.0014) * 0.8);
                        c = mix(c, k.mark, mark * front);
                    }
                    Porter => {
                        // White shirt between the lapels.
                        let v = (z - (y + 0.005).max(0.0) * 0.46) * 0.9;
                        // A knee that lifts the coat has the coat's colour.
                        let leg = leg * step(s.hip.1 - 0.262, s.hip.1 - 0.272, p.1);
                        c = mix(k.suit, k.deep, leg);
                        c = mix(c, V(0.82, 0.80, 0.74), step(0.0012, -0.0012, v) * step(-0.005, 0.004, y) * front);
                        let lapel = line(v - 0.024 + 0.004 * (y * 60.0).sin(), 0.0011) * step(-0.005, 0.004, y) * front;
                        let close = line(p.2 + 0.030, 0.0011) * step(0.006, -0.002, y) * front * (1.0 - leg);
                        c = c * (1.0 - 0.6 * lapel.max(close));
                    }
                    Tomorrow => {
                        // Green over the shoulders and down the sides.
                        let yoke = y - 0.052 + 0.55 * (z - 0.10).max(0.0) - 0.75 * (0.075 - z).max(0.0);
                        c = mix(k.suit, k.suit * 0.80, leg.max(panel));
                        c = mix(c, k.mark, step(-0.0015, 0.0015, yoke) * step(0.215, 0.205, z));
                        c = mix(c, k.mark, line(edge - 0.076, 0.0030) * body * step(0.05, 0.0, y) * (1.0 - leg));
                    }
                    Refill => {
                        // A drop.
                        let v = y + 0.004;
                        let drop = if v > 0.0 { z - 0.0350 * (1.0 - v / 0.080).max(0.0).powf(0.80) } else { V(z, v, 0.0).len() - 0.0350 };
                        c = mix(c, k.mark, step(0.0010, -0.0010, drop) * front);
                    }
                    Voltage => {
                        // A cable that ends in a funnel.
                        let t = y - 0.022;
                        let tri = smax(t - 0.012, z * 0.86 - 0.030 - t * 0.55, 0.001).max(-t - 0.050);
                        let mark = line(tri, 0.0026).max(line(z, 0.0030) * step(0.030, 0.034, t)).max(line(z, 0.0030) * step(-0.026, -0.030, t) * step(-0.070, -0.066, t));
                        c = mix(c, k.mark, (mark * front).max(line(edge - 0.076, 0.0024) * body * step(0.05, 0.0, y) * (1.0 - leg)));
                    }
                    Reach => {
                        // An arrow that points up.
                        let v = y - 0.050;
                        let mark = step(0.0068, 0.0050, z) * step(-0.095, -0.092, v) * step(0.002, -0.004, v);
                        let head = line((v + 0.90 * z) * 0.75, 0.0066) * step(0.036, 0.034, z);
                        c = mix(c, k.mark, mark.max(head) * front);
                    }
                }
                if !matches!(who, Porter | Voltage) { c = c * (1.0 - 0.45 * seam); }
                cloth(c)
            }
            COAT => {
                let hem = p.1 - (s.hip.1 + 0.060 - 0.335);
                let gold = line(hem - 0.020, 0.0050);
                if gold > 0.5 { metal(k.mark * 0.9) * hollow.max(0.4) } else { cloth(k.suit * (0.92 + 0.10 * noise(p * 9.0))) }
            }
            CAPE => cloth(V(0.92, 0.83, 0.64)) + V(0.20, 0.17, 0.115) * (0.45 + 0.55 * hollow),
            HOOD => cloth(k.suit * 0.92) + k.suit * 0.14,
            CAP => {
                let q = h - V(-0.014, 0.148, 0.0);
                let v = V(-0.10, 0.99, 0.0).norm().dot(q);
                if (v + 0.030).abs() < 0.0125 || v > 0.0465 && V(q.0 * 0.93, 0.0, q.2).len() > 0.112 { metal(k.mark) } else { cloth(k.suit) }
            }
            LEMON => {
                let g = p - self.m.prop - self.m.axis * 0.122;
                let out = (V(0.94, 0.0, 0.34) - self.m.axis * self.m.axis.dot(V(0.94, 0.0, 0.34))).norm();
                let (a, b) = ((g - out * 0.058).dot(out), g.dot(self.m.axis));
                let r = (a * a + b * b).sqrt();
                let rays = line((b.atan2(a) * 4.0).sin() * r * 0.25, 0.0016) * step(0.034, 0.031, r);
                let flesh = mix(V(0.98, 0.70, 0.05), V(1.0, 0.93, 0.62), rays);
                let c = mix(flesh, V(1.0, 0.95, 0.72), line(r - 0.0345, 0.0020));
                let c = mix(c, V(0.95, 0.56, 0.01), step(0.0365, 0.0385, r));
                c * (l.dif * 0.85) + c * 0.22 + WHITE * (l.window(0.10) * 0.10)
            }
            BELT => leather(k.belt, 0.3),
            CLASP => if k.clasp.0 > k.clasp.2 * 2.0 { metal(k.clasp) } else { leather(k.clasp, 0.1) + WHITE * (l.window(0.12) * 0.25) },
            GOLD => metal(k.mark),
            FRAME => {
                let (c, n) = self.lens();
                let q = m - c;
                if (q - n * q.dot(n)).len() < 0.050 { metal(V(0.92, 0.56, 0.12)) } else { leather(V(0.075, 0.040, 0.026), 0.6) }
            }
            BLACK => V(0.020, 0.019, 0.022) * l.dif * hollow.max(0.3) + l.sky * (l.fres * 0.6 + 0.03) + WHITE * (l.window(0.10) * 0.30 + l.gloss(18) * 0.12),
            BOOT => {
                let band = s.legs.iter().any(|a| { let shin = (a.mid - a.low).norm(); (p - a.low).len() < 0.17 && (p - a.low).dot(shin) > 0.0875 });
                let c = leather(if band { k.band } else { k.boot }, 0.25);
                if who == Porter { c + WHITE * (l.window(0.10) * 0.22) } else { c }
            }
            GLOVE => {
                let band = who != Porter && s.arms.iter().any(|a| { let fore = (a.low - a.mid).norm(); let v = (p - a.low).dot(fore); (p - a.low).len() < 0.10 && v < -0.031 });
                leather(if band { k.band } else { k.glove }, 0.2)
            }
            SOLE => V(0.045, 0.040, 0.040) * l.dif + l.sky * l.fres * 0.1,
            DIAL => {
                // Twelve marks and two hands; they go back while the power is on.
                let n = V(0.985, 0.17, 0.0).norm();
                let c = V(x - 0.093, y - 0.012, p.2);
                let v = c.1 * n.0 - c.0 * n.1;
                let r = V(v, p.2, 0.0).len();
                if r > 0.0455 || c.dot(n) < 0.008 { return metal(V(0.10, 0.36, 0.20)) + V(0.01, 0.05, 0.03) * l.dif; }
                let ang = (-p.2).atan2(v);
                let near = |a: f32| { let d = (ang - a).rem_euclid(TAU); d.min(TAU - d) };
                let back = -TAU * 1.25 * step(0.1, 1.0, self.m.on);
                let hand = |a: f32, long: f32, w: f32| step(w + 0.0008, w - 0.0008, r * near(a).sin().abs()) * step(long, long - 0.0015, r) * (near(a) < 1.5) as i32 as f32;
                let tick = (ang / (TAU / 12.0)).round() * (TAU / 12.0);
                let mark = step(0.0024, 0.0012, r * near(tick).sin().abs()) * step(0.0345, 0.0360, r) * step(0.0425, 0.0415, r);
                let ink = mark.max(hand(back - 0.52, 0.034, 0.0022)).max(hand(back / 12.0 + 0.95, 0.022, 0.0030)).max(step(0.0052, 0.0040, r));
                let c = mix(V(0.88, 0.88, 0.85), V(0.020, 0.030, 0.026), ink);
                c * l.dif * hollow.max(0.5) + V(0.10, 0.45, 0.22) * (self.m.on * 0.35 * (1.0 - ink)) + l.sky * (l.fres * 0.5 + 0.02) + WHITE * (l.window(0.06) * 0.35)
            }
            CABLE => { let c = V(0.92, 0.215, 0.016); c * l.dif * hollow.max(0.4) + l.sky * (l.fres * 0.5 + 0.015) + WHITE * (l.gloss(24) * 0.20 + l.window(0.15) * 0.12) }
            PLUG => { let c = V(0.42, 0.44, 0.48); c * l.dif * hollow.max(0.4) + l.sky * (l.fres * 0.5 + 0.02) + WHITE * (l.gloss(20) * 0.15) + V(0.55, 0.75, 1.0) * (0.35 * self.m.on) }
            PLATE => metal(V(0.74, 0.78, 0.82)) + if who == Voltage { V(0.5, 0.8, 1.2) * (0.8 * self.m.on) } else { V(0.0, 0.0, 0.0) },
            FLAME => if who == Reach { mix(V(0.30, 0.16, 0.07), V(3.0, 2.1, 0.9), 0.35 + 0.65 * self.m.on) } else {
                let v = (p - self.m.prop).dot(self.m.axis);
                mix(V(3.2, 2.5, 1.2), V(2.4, 1.05, 0.22), step(-0.02, 0.018, v))
            },
            PHONE => {
                let (c, u) = (p - self.m.prop, self.m.axis);
                let n = { let v = self.m.palms[0]; (v - u * v.dot(u)).norm() };
                let (a, b) = (c.dot(u), c.dot(u.cross(n)));
                let glass = l.sky * (l.fres * 0.6 + 0.02) + WHITE * (l.window(0.08) * 0.35);
                if l.n.dot(n) < 0.5 { return V(0.030, 0.030, 0.036) * l.dif + glass; }
                if a.abs() > 0.055 || b.abs() > 0.0265 { return V(0.010, 0.010, 0.012) * l.dif + glass; }
                // A bolt on a green screen.
                let seg = |x0: f32, y0: f32, x1: f32, y1: f32| { let (p, a, b) = (V(b, a, 0.0), V(x0, y0, 0.0), V(x1, y1, 0.0)); limb(p, a, b, 0.0, 0.0) };
                let bolt = seg(0.007, 0.026, -0.008, 0.001).min(seg(-0.008, 0.001, 0.008, 0.001)).min(seg(0.008, 0.001, -0.007, -0.026));
                mix(V(0.20, 0.78, 0.40), V(0.98, 1.0, 0.90), step(0.0044, 0.0030, bolt)) * (0.85 + 0.45 * self.m.on) * lerp(0.82, 1.1, step(-0.05, 0.05, a)) + glass * 0.6
            }
            CUP => {
                let (c, u) = (p - self.m.prop, self.m.axis);
                let v = c.dot(u);
                let sleeve = v > -0.026 && v < 0.018;
                let paper = if sleeve { V(0.36, 0.17, 0.075) * (0.90 + 0.16 * noise(p * 60.0)) } else { V(0.84, 0.82, 0.77) };
                paper * l.dif * hollow.max(0.45) + l.sky * (l.fres * 0.2 + 0.01)
            }
            COFFEE => V(0.115, 0.042, 0.014) * l.dif + V(0.05, 0.018, 0.005) + l.sky * (l.fres * 0.7 + 0.03) + WHITE * (l.window(0.06) * 0.75 + l.gloss(30) * 0.25),
            _ => V(0.2, 0.2, 0.2) * l.dif,
        }
    }
}

pub fn pose(name: &str, what: &str, v: &[f32]) -> Hero {
    let who = match name { "longview" => LongView, "porter" => Porter, "tomorrow" => Tomorrow, "refill" => Refill, "voltage" => Voltage, _ => Reach };
    let go = |t: f32, run: bool| who.dress(steps(t, run), if run { 1.0 } else { 0.45 }, t, true);
    let p = match what {
        "sit" => who.at_ease(v[0], v[1], v[2], None, v[4]),
        "wave" => who.at_ease(v[0], v[1], v[2], Some(v[3]), v[4]),
        "down" => between(&go(0.0, false), &who.at_ease(0.75, 0.10, 1.0, None, 0.0), v[0]),
        "power" => who.power(v[0]),
        _ => go(v[0], what == "run"),
    };
    let e = 0.20f32;
    Hero { b: Commuter { p: p.b, eye: V(e.cos(), 0.02, e.sin()).norm() }, m: p.m, who, look: who.look() }
}
