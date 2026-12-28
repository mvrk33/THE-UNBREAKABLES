//! How a superhero stands, walks, runs, waves and gets ready for a power. A `Move` says where
//! hands, feet, trunk and head are; a hero turns it into a body (`Rig::posed`) and dresses it.
//! Of two values the first belongs to the hero's left (+z), the second to the right (-z).

use super::*;
use std::f32::consts::{PI, TAU};

/// From where a hero is seen when standing: a little to the right of the front.
pub const FRONT: f32 = 1.12;

#[derive(Clone, Copy)]
pub struct Move {
    pub view: f32,
    /// Where the hips move to, and how the trunk turns and leans (pitch < 0 forwards, roll > 0 to -z).
    pub by: V, pub twist: f32, pub pitch: f32, pub roll: f32,
    /// The head: the way it looks, up, and to the side.
    pub yaw: f32, pub nod: f32, pub tip: f32,
    /// How open the eyes are, and how much more open the mouth is than at rest.
    pub open: f32, pub mouth: f32,
    /// Wrists, the way the elbows go, the way the fingers point, the palms, and how closed the hands are.
    pub wrist: [V; 2], pub elbow: [V; 2], pub point: [V; 2], pub palm: [V; 2], pub curl: [f32; 2],
    /// Extra curl of single fingers.
    pub fingers: [[f32; 4]; 2],
    /// Ankles, the way the knees go, the way the feet point.
    pub ankle: [V; 2], pub knee: [V; 2], pub toe: [V; 2],
    /// How far a cape blows to the viewer's left, and how far back.
    pub wind: f32, pub back: f32,
    /// The thing they carry (0 gone, 1 there), and how far the power is on.
    pub prop: f32, pub on: f32,
    /// Time within a loop, 0 to 1.
    pub t: f32,
}

fn two(a: [V; 2], b: [V; 2], t: f32) -> [V; 2] { [mix(a[0], b[0], t), mix(a[1], b[1], t)] }

impl Move {
    pub fn to(&self, b: &Move, t: f32) -> Move {
        let f = |x: f32, y: f32| lerp(x, y, t);
        let mut fingers = self.fingers;
        for i in 0..2 { for k in 0..4 { fingers[i][k] = f(self.fingers[i][k], b.fingers[i][k]); } }
        Move {
            view: f(self.view, b.view), by: mix(self.by, b.by, t), twist: f(self.twist, b.twist), pitch: f(self.pitch, b.pitch), roll: f(self.roll, b.roll),
            yaw: f(self.yaw, b.yaw), nod: f(self.nod, b.nod), tip: f(self.tip, b.tip), open: f(self.open, b.open), mouth: f(self.mouth, b.mouth),
            wrist: two(self.wrist, b.wrist, t), elbow: two(self.elbow, b.elbow, t), point: two(self.point, b.point, t), palm: two(self.palm, b.palm, t),
            curl: [f(self.curl[0], b.curl[0]), f(self.curl[1], b.curl[1])], fingers,
            ankle: two(self.ankle, b.ankle, t), knee: two(self.knee, b.knee, t), toe: two(self.toe, b.toe, t),
            wind: f(self.wind, b.wind), back: f(self.back, b.back), prop: f(self.prop, b.prop), on: f(self.on, b.on), t: f(self.t, b.t),
        }
    }
    /// The angle of the wind in the axes of the head (0 is straight ahead). It always blows to the viewer's
    /// left, but never hair into a face.
    pub fn stream(&self) -> f32 {
        let a = self.view.sin().atan2(-self.view.cos()) - self.yaw;
        a.clamp(1.45, 2.75)
    }
}

/// Feet apart, fists on the hips. Heroes change what they like.
pub fn stand(yaw: f32) -> Move {
    Move {
        view: FRONT, by: V(0.0, 0.0, 0.0), twist: 0.08 + 0.10 * (yaw - 0.4), pitch: 0.02, roll: 0.0, yaw, nod: 0.02, tip: 0.0, open: 1.0, mouth: 0.0,
        wrist: [V(0.085, 0.690, 0.215), V(0.085, 0.690, -0.215)], elbow: [V(-0.5, 0.0, 1.0), V(-0.5, 0.0, -1.0)],
        point: [V(0.55, -0.45, -0.60), V(0.55, -0.45, 0.60)], palm: [V(-0.5, -0.5, -0.5), V(-0.5, -0.5, 0.5)], curl: [1.40; 2], fingers: [[0.0; 4]; 2],
        ankle: [V(-0.015, 0.105, 0.165), V(0.020, 0.105, -0.160)], knee: [V(1.0, 0.0, 0.3), V(1.0, 0.0, -0.25)], toe: [V(0.82, 0.0, 0.57), V(0.88, 0.0, -0.46)],
        wind: 1.0, back: 0.0, prop: 0.0, on: 0.0, t: 0.0,
    }
}

/// An arm that hangs down, a little away from the body.
pub fn hang(m: &mut Move, i: usize) {
    let s = if i == 0 { 1.0 } else { -1.0 };
    m.wrist[i] = V(0.055, 0.610, 0.330 * s);
    m.elbow[i] = V(-0.5, 0.0, 1.0 * s);
    m.point[i] = V(0.15, -1.0, 0.05 * s);
    m.palm[i] = V(0.0, 0.0, -1.0 * s);
    m.curl[i] = 1.30;
    m.fingers[i] = [0.0; 4];
}

/// The hand up and open. `w` goes to and fro.
pub fn wave(m: &mut Move, i: usize, w: f32) {
    let s = if i == 0 { 1.0 } else { -1.0 };
    m.wrist[i] = V(0.110, 1.190 - w.abs() * 0.05, (0.395 + w * 0.40) * s);
    m.elbow[i] = V(-0.1, -1.0, 0.6 * s);
    m.point[i] = V(0.10, 1.0, (0.15 + w * 2.2) * s);
    m.palm[i] = V(0.92, 0.0, 0.40);
    m.curl[i] = 0.10;
    m.fingers[i] = [0.0; 4];
}

/// One step with each foot as `t` goes from 0 to 1. `wide` is half the space between the shoulders.
pub fn walk(t: f32, run: bool, wide: f32) -> Move {
    let (stride, lift, stance) = if run { (0.62, 0.20, 0.36) } else { (0.36, 0.060, 0.62) };
    let bob = if run { 0.030 * (t * 2.0 * TAU + 0.6).sin() - 0.030 } else { 0.011 * (t * 2.0 * TAU + 0.8).cos() - 0.022 };
    let swing = (t * TAU).cos();
    let mut m = stand(0.42 + 0.02 * swing);
    m.view = 0.42;
    m.by = V(if run { -0.06 } else { -0.01 }, bob, 0.0);
    m.pitch = if run { -0.26 } else { -0.05 };
    m.twist = 0.10 + if run { 0.20 } else { 0.10 } * swing;
    m.nod = if run { 0.0 } else { 0.02 };
    m.tip = 0.02 * swing;
    let chest = V(m.by.0 - 0.36 * m.pitch.sin(), 0.985 + bob - if run { 0.012 } else { 0.0 }, 0.0);
    for i in 0..2 {
        let z = if i == 0 { 1.0f32 } else { -1.0 };
        let u = (t + 0.5 * i as f32).rem_euclid(1.0);
        let (dx, dy) = tread(u, stance);
        // Heel first, then flat, then off the toes.
        let k = u / stance;
        let tilt = if k < 1.0 { 0.30 * step(0.30, 0.0, k) - 0.70 * step(0.55, 1.0, k) } else { let v = (u - stance) / (1.0 - stance); lerp(-0.70, 0.30, step(0.15, 0.95, v)) - if run { 0.60 * (v * PI).sin() } else { 0.0 } };
        let back = (-tilt).max(0.0);
        m.ankle[i] = V(m.by.0 + dx * stride - 0.015, 0.105 + dy * lift + back * 0.075, 0.088 * z);
        m.knee[i] = V(1.0, 0.0, 0.10 * z);
        m.toe[i] = V(tilt.cos(), tilt.sin(), 0.12 * z);
        // Each arm goes with the other leg.
        let w = -swing * z;
        let (a, b, out) = if run { (-0.05 + 0.80 * w, 1.40 + 0.05 * w, 0.30) } else { (0.02 + 0.45 * w, 0.42 + 0.18 * w, 0.26) };
        let d = |a: f32, o: f32| V(a.sin(), -a.cos(), o * z).norm();
        let s = chest + V(-m.twist * wide * z, 0.0, wide * z);
        let e = s + d(a, out) * 0.212;
        m.wrist[i] = e + d(a + b, 0.02) * 0.196;
        m.elbow[i] = e - s - (m.wrist[i] - s) * 0.5;
        m.point[i] = d(a + b + 0.1, 0.0);
        m.palm[i] = V(0.0, 0.0, -z);
        m.curl[i] = if run { 1.45 } else { 1.25 };
    }
    m.wind = 0.0;
    m.back = if run { 1.0 } else { 0.55 };
    m.t = t;
    m
}

/// Turns hair round the head with the wind: what is close to the head stays, the tips go all the way by `a`.
pub fn blown(p: V, a: f32) -> V {
    let q = p - V(-0.04, p.1, 0.0);
    let k = a * step(0.13, 0.30, V(q.0, (p.1 - 0.05) * 0.6, q.2).len());
    let (s, c) = k.sin_cos();
    V(-0.04 + q.0 * c - q.2 * s, p.1, q.0 * s + q.2 * c)
}
/// The angle between the wind now and the wind a hero's hair was drawn for, with the head turned by `yaw`.
pub fn gust(m: &Move, yaw: f32) -> f32 { m.stream() - (FRONT.sin().atan2(-FRONT.cos()) - yaw) }
