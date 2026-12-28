//! Not used any more: this was app/src/fx.rs, for the superheroes of the first version.
//! What moves in the air while a superhero shows a power: light, water, sparks. The
//! hero is a finished picture (see film.rs); these few shapes are drawn over it.

use crate::film::spot;
use tiny_skia::{Color, FillRule, GradientStop, LineCap, LineJoin, Paint, PathBuilder, PixmapMut, Point, RadialGradient, SpreadMode, Stroke, Transform};
use std::f32::consts::TAU;

// Where things are when a power is at its height, in units of the scene from the
// middle of the floor: to the right and up. Measured in the pictures.
const GOGGLES: [(f32, f32); 2] = [(0.010, 1.180), (0.120, 1.185)];
const LANTERN: (f32, f32) = (-0.150, 0.960);
const CLOCK: (f32, f32) = (0.075, 0.835);
const GLASS: (f32, f32) = (0.200, 1.050);
const TANK: (f32, f32) = (-0.150, 0.860);
const PLUGS: [(f32, f32); 5] = [(-0.300, 1.300), (-0.285, 1.445), (0.250, 1.420), (0.355, 1.430), (0.335, 1.290)];
const PHONE: (f32, f32) = (-0.180, 1.080);
const BULB: (f32, f32) = (0.020, 1.445);

/// A number of its own for each `i`, always the same one, from 0 to 1.
fn own(i: usize, k: usize) -> f32 {
    let mut h = (i as u32 * 8 + k as u32).wrapping_mul(0x9e37_79b1);
    h = (h ^ h >> 15).wrapping_mul(0x85eb_ca6b);
    h = (h ^ h >> 13).wrapping_mul(0xc2b2_ae35);
    ((h ^ h >> 16) & 0xffff) as f32 / 65_536.0
}

struct Air<'a, 'b> {
    m: &'a mut PixmapMut<'b>,
    x: f32,
    y: f32,
    unit: f32,
    left: bool,
}

impl Air<'_, '_> {
    fn at(&self, p: (f32, f32)) -> (f32, f32) {
        (self.x + if self.left { -p.0 } else { p.0 } * self.unit, self.y - p.1 * self.unit)
    }
    fn dot(&mut self, p: (f32, f32), r: f32, c: (u8, u8, u8), alpha: f32) {
        let (x, y) = self.at(p);
        spot(self.m, x, y, r * self.unit, r * self.unit, c, alpha);
    }
    /// Soft light, strongest in the middle.
    fn glow(&mut self, p: (f32, f32), r: f32, c: (u8, u8, u8), alpha: f32) {
        let ((x, y), r) = (self.at(p), (r * self.unit).max(1.0));
        let Some(path) = PathBuilder::from_circle(x, y, r) else { return };
        let stop = |at: f32, a: f32| GradientStop::new(at, Color::from_rgba8(c.0, c.1, c.2, ((alpha * a).clamp(0.0, 1.0) * 255.0) as u8));
        let Some(light) = RadialGradient::new(Point::from_xy(x, y), 0.0, Point::from_xy(x, y), r, vec![stop(0.0, 1.0), stop(0.35, 0.62), stop(0.7, 0.2), stop(1.0, 0.0)], SpreadMode::Pad, Transform::identity()) else { return };
        self.m.fill_path(&path, &Paint { anti_alias: true, shader: light, ..Default::default() }, FillRule::Winding, Transform::identity(), None);
    }
    /// A bright line with a darker, wider one below it, to be seen on white as well.
    fn lit(&mut self, points: &[(f32, f32)], wide: f32, c: (u8, u8, u8), under: (u8, u8, u8), alpha: f32) {
        self.line(points, wide * 2.1, under, alpha * 0.62);
        self.line(points, wide, c, alpha);
    }
    fn line(&mut self, points: &[(f32, f32)], wide: f32, c: (u8, u8, u8), alpha: f32) {
        let mut b = PathBuilder::new();
        for (i, p) in points.iter().enumerate() {
            let (x, y) = self.at(*p);
            if i == 0 { b.move_to(x, y) } else { b.line_to(x, y) }
        }
        let Some(path) = b.finish() else { return };
        let mut paint = Paint { anti_alias: true, ..Default::default() };
        paint.set_color_rgba8(c.0, c.1, c.2, (alpha.clamp(0.0, 1.0) * 255.0) as u8);
        let s = Stroke { width: (wide * self.unit).max(0.6), line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        self.m.stroke_path(&path, &paint, &s, Transform::identity(), None);
    }
    /// A beam from `p` towards the angle `a`, `half` wide to each side.
    fn beam(&mut self, p: (f32, f32), a: f32, half: f32, long: f32, c: (u8, u8, u8), alpha: f32) {
        let (x, y) = self.at(p);
        let reach = long * self.unit;
        for i in 1..=4 {
            let k = half * i as f32 / 4.0;
            let mut b = PathBuilder::new();
            b.move_to(x, y);
            for j in -3..=3 {
                let g = a + k * j as f32 / 3.0;
                let (x, y) = self.at((p.0 + long * g.cos(), p.1 + long * g.sin()));
                b.line_to(x, y);
            }
            b.close();
            let Some(path) = b.finish() else { return };
            let mut paint = Paint { anti_alias: true, ..Default::default() };
            // Bright at the lamp, nothing at the end.
            let stop = |at: f32, a: f32| GradientStop::new(at, Color::from_rgba8(c.0, c.1, c.2, (alpha * a / 4.0 * 255.0) as u8));
            let Some(light) = RadialGradient::new(Point::from_xy(x, y), 0.0, Point::from_xy(x, y), reach.max(1.0), vec![stop(0.0, 1.5), stop(0.45, 0.8), stop(1.0, 0.0)], SpreadMode::Pad, Transform::identity()) else { return };
            paint.shader = light;
            self.m.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }
}

/// (x, y) is the middle of the floor under the hero, `unit` one unit of the scene in
/// pixels, `t` the time in seconds and `on` how far the power has risen, 0 to 1.
pub fn power(m: &mut PixmapMut, id: &str, (x, y): (f32, f32), unit: f32, t: f32, on: f32, left: bool) {
    // Nothing before the arm is nearly up.
    let on = ((on - 0.6) / 0.4).clamp(0.0, 1.0);
    if on <= 0.0 {
        return;
    }
    let mut air = Air { m, x, y, unit, left };
    let slow = 0.5 + 0.5 * (t * 2.1).sin();
    match id {
        // Two beams that look far away, and a glint in each lens.
        "longview" => {
            for g in GOGGLES {
                let a = 0.30 + 0.10 * (t * 0.9).sin();
                air.beam(g, a, 0.15, 0.64 * on, (236, 150, 20), 0.46 * on);
                air.beam(g, a, 0.09, 0.62 * on, (255, 226, 140), 0.50 * on);
                air.glow(g, 0.070, (255, 236, 170), 0.80 * on);
                let r = 0.030 + 0.022 * slow;
                air.lit(&[(g.0 - r, g.1), (g.0 + r, g.1)], 0.006, (255, 255, 245), (226, 146, 30), 0.9 * on);
                air.lit(&[(g.0, g.1 - r), (g.0, g.1 + r)], 0.006, (255, 255, 245), (226, 146, 30), 0.9 * on);
            }
        }
        // Lantern light that sweeps the floor, and a few fireflies.
        "porter" => {
            let a = -2.42 + 0.30 * (t * 1.5).sin();
            air.beam(LANTERN, a, 0.28, 0.98, (232, 142, 24), 0.42 * on);
            air.beam(LANTERN, a, 0.18, 0.94, (255, 216, 130), 0.44 * on);
            air.glow(LANTERN, 0.22 + 0.02 * slow, (255, 178, 60), 0.70 * on);
            for i in 0..9 {
                let (a, r) = (t * (0.5 + 0.7 * own(i, 0)) + own(i, 1) * TAU, 0.20 + 0.24 * own(i, 2));
                // On the outer side of the lantern, not in front of the face.
                let p = (LANTERN.0 - 0.06 - r * (0.5 + 0.5 * a.cos()), LANTERN.1 + 0.6 * r * (a * 1.3).sin() + 0.05);
                let blink = 0.35 + 0.65 * (t * 3.0 + own(i, 3) * TAU).sin().max(0.0);
                air.glow(p, 0.034, (240, 160, 30), 0.9 * on * blink);
                air.dot(p, 0.008, (255, 244, 190), on * blink);
            }
        }
        // Rings go out from the clock.
        "tomorrow" => {
            for i in 0..3 {
                let k = (t * 0.45 + i as f32 / 3.0).fract();
                let r = 0.08 + 0.62 * k;
                let ring: Vec<_> = (0..=48).map(|j| { let a = j as f32 / 48.0 * TAU; (CLOCK.0 + r * a.cos(), CLOCK.1 + r * a.sin()) }).collect();
                air.lit(&ring, 0.011 * (1.0 - 0.5 * k), (170, 250, 200), (22, 122, 70), 0.85 * on * (1.0 - k));
                for j in 0..12 {
                    let a = j as f32 / 12.0 * TAU - t * 0.5;
                    let (c, s) = (a.cos(), a.sin());
                    air.lit(&[(CLOCK.0 + (r - 0.018) * c, CLOCK.1 + (r - 0.018) * s), (CLOCK.0 + (r + 0.018) * c, CLOCK.1 + (r + 0.018) * s)], 0.007, (225, 255, 236), (22, 122, 70), 0.75 * on * (1.0 - k));
                }
            }
        }
        // Water leaves the tank, swirls round her and falls into the glass from above.
        "refill" => {
            let bow = |k: f32| {
                let (a, b, c, d) = ((1.0 - k).powi(3), 3.0 * k * (1.0 - k).powi(2), 3.0 * k * k * (1.0 - k), k * k * k);
                (a * TANK.0 - b * 0.62 + c * 0.86 + d * GLASS.0, a * TANK.1 + b * 0.02 + c * 1.72 + d * GLASS.1)
            };
            // The stream itself, a little uneven, and drops around it.
            let stream: Vec<_> = (0..=30).map(|j| {
                let k = j as f32 / 30.0 * on;
                let (x, y) = bow(k);
                let sway = 0.012 * (k * 19.0 - t * 9.0).sin();
                (x + sway, y + sway)
            }).collect();
            air.line(&stream, 0.052, (52, 146, 214), 0.45 * on);
            air.line(&stream, 0.030, (120, 200, 238), 0.70 * on);
            air.line(&stream, 0.009, (240, 252, 255), 0.85 * on);
            for i in 0..60 {
                let k = (t * 0.75 + own(i, 0)).fract();
                if k > on * 1.2 {
                    continue;
                }
                let loose = 0.115 * (k * (1.0 - k) * 4.0);
                let q = bow(k);
                let q = (q.0 + loose * (own(i, 1) - 0.5), q.1 + loose * (own(i, 2) - 0.5));
                let r = 0.006 + 0.010 * own(i, 3);
                let c = [(236, 250, 255), (96, 184, 232), (52, 146, 214)][i % 3];
                air.dot(q, r, c, 0.80 * on);
            }
            for i in 0..14 {
                let k = (t * 1.6 + own(i, 4)).fract();
                let v = (own(i, 5) - 0.5) * 0.34;
                air.dot((GLASS.0 + v * k, GLASS.1 + 0.34 * k - 0.42 * k * k), 0.007, (214, 242, 255), 0.85 * on * (1.0 - k));
            }
        }
        // Sparks jump between the plugs.
        "voltage" => {
            let tick = (t * 11.0) as usize;
            for (n, (a, b)) in [(0, 1), (1, 2), (3, 4), (2, 3)].into_iter().enumerate() {
                if own(tick / 2 + n * 31, 0) < 0.30 {
                    continue;
                }
                let (p, q) = (PLUGS[a], PLUGS[b]);
                let steps = 9;
                let far = (q.0 - p.0).abs() + (q.1 - p.1).abs();
                let path: Vec<_> = (0..=steps).map(|j| {
                    let k = j as f32 / steps as f32;
                    let loose = 0.20 * far * (k * (1.0 - k) * 4.0).sqrt();
                    (lerp(p.0, q.0, k) + loose * (own(tick * 16 + j + n * 97, 1) - 0.5), lerp(p.1, q.1, k) + loose * (own(tick * 16 + j + n * 97, 2) - 0.5))
                }).collect();
                air.line(&path, 0.036, (110, 180, 255), 0.30 * on);
                air.line(&path, 0.019, (30, 104, 214), 0.80 * on);
                air.line(&path, 0.008, (236, 248, 255), 0.95 * on);
            }
            for (i, p) in PLUGS.into_iter().enumerate() {
                air.glow(p, 0.05 + 0.02 * own(tick + i, 3), (84, 160, 255), 0.75 * on);
            }
            air.glow(PHONE, 0.13, (70, 224, 124), 0.45 * on);
        }
        // The bulb is lit.
        "reach" => {
            air.glow(BULB, 0.25 + 0.02 * slow, (255, 190, 40), 0.75 * on);
            air.glow(BULB, 0.10, (255, 246, 200), 0.80 * on);
            for i in 0..12 {
                let a = i as f32 / 12.0 * TAU + t * 0.25;
                let (r, l) = (0.085, if i % 2 == 0 { 0.075 } else { 0.045 } * (0.8 + 0.3 * slow));
                air.lit(&[(BULB.0 + r * a.cos(), BULB.1 + r * a.sin()), (BULB.0 + (r + l) * a.cos(), BULB.1 + (r + l) * a.sin())], 0.011, (255, 232, 130), (222, 138, 16), 0.90 * on);
            }
        }
        // Petals drift up, very slowly.
        "paperweight" => {
            for i in 0..12 {
                let k = (t * 0.16 + own(i, 0)).fract();
                let p = (0.85 * (own(i, 1) - 0.5) + 0.05 * (t * 1.1 + own(i, 2) * TAU).sin(), 0.35 + 0.95 * k);
                let c = [(236, 124, 96), (176, 132, 226), (246, 208, 96), (242, 168, 190)][i % 4];
                let (x, y) = air.at(p);
                let turn = (t * 1.4 + own(i, 3) * TAU).sin();
                spot(air.m, x, y, (0.007 + 0.017 * turn.abs()) * unit, 0.016 * unit, c, 0.9 * on * (k * std::f32::consts::PI).sin());
            }
        }
        _ => {}
    }
}

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
