//! The realistic characters: finished pictures made by tools/fur. Each one is
//! unpacked the first time it is needed, at the size of the screen.

use tiny_skia::{FillRule, IntSize, Paint, PathBuilder, Pixmap, PixmapMut, PixmapPaint, Rect, Transform};
use std::cell::RefCell;
use std::f32::consts::TAU;
use std::rc::Rc;

fn pack(id: &str) -> Option<&'static [u8]> {
    Some(match id {
        "eagle" => include_bytes!("../../art/pets/eagle.pack"),
        "dog" => include_bytes!("../../art/pets/dog.pack"),
        "elephant" => include_bytes!("../../art/pets/elephant.pack"),
        "cat" => include_bytes!("../../art/pets/cat.pack"),
        "jetstride" => include_bytes!("../../art/pets/jetstride.pack"),
        "farglow" => include_bytes!("../../art/pets/farglow.pack"),
        "skyline" => include_bytes!("../../art/pets/skyline.pack"),
        "stormwell" => include_bytes!("../../art/pets/stormwell.pack"),
        "daybreak" => include_bytes!("../../art/pets/daybreak.pack"),
        "timeout" => include_bytes!("../../art/pets/timeout.pack"),
        _ => return None,
    })
}

/// How far down the picture the floor is, and how many pictures wide the scene of
/// 1.9 units is: one unit is about the length of the dog. See tools/fur.
pub const FLOOR: f32 = 1.50 / 1.56;
pub const UNITS: f32 = 1.90;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shot {
    Walk(usize),
    Run(usize),
    /// 0 to 3, from standing to sitting.
    Down(usize),
    /// Head turned -3 (to its own front) to 3, tilted -1 (down) to 1, eyes closed.
    Sit(i32, i32, bool),
    Happy(usize),
    /// The power, from the first picture to its height; the Dog has none, it runs. The
    /// superheroes have eight more after that: the power itself, as a loop.
    Power(usize),
}

struct Cell {
    pix: Pixmap,
    at: (f32, f32),
}

pub struct Film {
    data: &'static [u8],
    /// Where each picture starts, and the first picture of each kind.
    at: Vec<usize>,
    first: [usize; 8],
    scale: f32,
    pub w: f32,
    pub h: f32,
    seen: RefCell<Vec<Option<Rc<Cell>>>>,
}

pub fn exists(id: &str) -> bool {
    pack(id).is_some()
}

fn u16_at(d: &[u8], i: usize) -> usize {
    d[i] as usize | (d[i + 1] as usize) << 8
}

impl Film {
    /// `width` is the width in pixels of a whole picture on the screen.
    pub fn new(id: &str, width: f32) -> Self {
        let d = pack(id).expect("a character with pictures");
        let (w, h) = (u16_at(d, 4), u16_at(d, 6));
        let mut first = [0; 8];
        for i in 0..7 {
            first[i + 1] = first[i] + u16_at(d, 8 + 2 * i);
        }
        let mut at = vec![];
        let mut i = 22;
        for _ in 0..first[7] {
            at.push(i);
            i += 12 + (u16_at(d, i + 8) | u16_at(d, i + 10) << 16);
        }
        let scale = width / w as f32;
        Film { data: d, seen: RefCell::new((0..at.len()).map(|_| None).collect()), at, first, scale, w: width, h: h as f32 * scale }
    }

    fn number(&self, s: Shot) -> usize {
        let (kind, n) = match s {
            Shot::Walk(n) => (0, n),
            Shot::Run(n) => (1, n),
            Shot::Down(n) => (2, n.min(3)),
            Shot::Sit(turn, tilt, shut) => (3 + shut as usize, ((tilt.clamp(-1, 1) + 1) * 7 + turn.clamp(-3, 3) + 3) as usize),
            Shot::Happy(n) => (5, n),
            Shot::Power(n) => (6, n.min((self.first[7] - self.first[6]).saturating_sub(1))),
        };
        self.first[kind] + n % (self.first[kind + 1] - self.first[kind]).max(1)
    }

    fn cell(&self, s: Shot) -> Option<Rc<Cell>> {
        let n = self.number(s);
        if let Some(c) = &self.seen.borrow()[n] {
            return Some(c.clone());
        }
        let i = self.at[n];
        let v: Vec<usize> = (0..4).map(|k| u16_at(self.data, i + 2 * k)).collect();
        let long = u16_at(self.data, i + 8) | u16_at(self.data, i + 10) << 16;
        let mut r = image_webp::WebPDecoder::new(std::io::Cursor::new(&self.data[i + 12..i + 12 + long])).ok()?;
        let (w, h) = r.dimensions();
        let deep = if r.has_alpha() { 4 } else { 3 };
        let mut raw = vec![0; r.output_buffer_size()?];
        r.read_image(&mut raw).ok()?;
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        for p in raw.chunks_exact(deep) {
            let a = if deep == 4 { p[3] } else { 255 };
            px.extend(p[..3].iter().map(|c| ((*c as u32 * a as u32 + 127) / 255) as u8));
            px.push(a);
        }
        let (x, y) = (v[0] as f32 * self.scale, v[1] as f32 * self.scale);
        let c = Rc::new(Cell { pix: resize(&px, w as usize, h as usize, self.scale, x.fract(), y.fract())?, at: (x.floor(), y.floor()) });
        self.seen.borrow_mut()[n] = Some(c.clone());
        Some(c)
    }

    /// The edges of what these pictures show: left, top, right and bottom, in pixels of
    /// the screen from the corner of the whole picture. Nothing is unpacked for it.
    pub fn room(&self, shots: &[Shot]) -> (f32, f32, f32, f32) {
        shots.iter().fold((f32::MAX, f32::MAX, 0.0, 0.0), |r, s| {
            let i = self.at[self.number(*s)];
            let v = |k: usize| u16_at(self.data, i + 2 * k) as f32 * self.scale;
            (r.0.min(v(0)), r.1.min(v(1)), r.2.max(v(0) + v(2)), r.3.max(v(1) + v(3)))
        })
    }

    /// Draws with the picture's top left corner at (x, y), mirrored if it faces left.
    pub fn draw(&self, m: &mut PixmapMut, s: Shot, x: f32, y: f32, left: bool, opacity: f32) {
        let Some(c) = self.cell(s) else { return };
        let (x, y) = (x.round(), y.round());
        let t = if left { Transform::from_row(-1.0, 0.0, 0.0, 1.0, x + self.w.round() - c.at.0, y + c.at.1) } else { Transform::from_translate(x + c.at.0, y + c.at.1) };
        m.draw_pixmap(0, 0, c.pix.as_ref(), &PixmapPaint { opacity, ..Default::default() }, t, None);
    }
}

/// Smooth scaling: every new pixel is the average of what it covers.
fn resize(px: &[u8], w: usize, h: usize, k: f32, dx: f32, dy: f32) -> Option<Pixmap> {
    let (nw, nh) = (((w as f32 * k + dx).ceil() as usize).max(1), ((h as f32 * k + dy).ceil() as usize).max(1));
    // How much of each old row or column falls on each new one.
    let shares = |n: usize, old: usize, d: f32| -> Vec<Vec<(usize, f32)>> {
        (0..n)
            .map(|i| {
                if k >= 1.0 {
                    // Larger: blend the two nearest.
                    let c = (i as f32 + 0.5 - d) / k - 0.5;
                    let a = c.floor();
                    let f = c - a;
                    return [(a, 1.0 - f), (a + 1.0, f)].into_iter().filter(|(p, _)| *p >= 0.0 && *p < old as f32).map(|(p, s)| (p as usize, s)).collect();
                }
                let (a, b) = (((i as f32 - d) / k).max(0.0), ((i as f32 + 1.0 - d) / k).min(old as f32));
                (a as usize..(b.max(0.0).ceil() as usize).min(old)).map(|j| (j, ((j as f32 + 1.0).min(b) - (j as f32).max(a)).max(0.0) * k)).collect()
            })
            .collect()
    };
    let (xs, ys) = (shares(nw, w, dx), shares(nh, h, dy));
    let mut mid = vec![0f32; nw * h * 4];
    for y in 0..h {
        for (x, s) in xs.iter().enumerate() {
            for (j, f) in s {
                for c in 0..4 {
                    mid[(y * nw + x) * 4 + c] += px[(y * w + j) * 4 + c] as f32 * f;
                }
            }
        }
    }
    let mut out = vec![0u8; nw * nh * 4];
    for (y, s) in ys.iter().enumerate() {
        for x in 0..nw {
            let mut v = [0f32; 4];
            for (j, f) in s {
                for c in 0..4 {
                    v[c] += mid[(j * nw + x) * 4 + c] * f;
                }
            }
            let a = v[3].round().min(255.0);
            for c in 0..4 {
                out[(y * nw + x) * 4 + c] = v[c].round().min(a) as u8;
            }
        }
    }
    Pixmap::from_vec(out, IntSize::from_wh(nw as u32, nh as u32)?)
}

/// The number of the last picture of a power.
pub fn highest(id: &str) -> f32 {
    if id == "cat" { 9.0 } else { 7.0 }
}

/// When a power has risen, and when it begins to fall, as shares of its time.
pub const HEIGHT: (f32, f32) = (0.22, 0.78);

/// The picture of a power at `a`, 0 to 1, of the `secs` it takes. At its height a
/// superhero goes through the loop a whole number of times: light flickers, capes blow.
pub fn power(id: &str, a: f32, secs: f32) -> Shot {
    let (from, to) = HEIGHT;
    if a > from && a < to && crate::story::comic(crate::story::person(id)) {
        let times = ((to - from) * secs / 0.8).round().max(1.0);
        return Shot::Power(8 + ((a - from) / (to - from) * times * 8.0) as usize % 8);
    }
    Shot::Power((rise(a, from, to) * highest(id)).round() as usize)
}

/// Up, a while at the top, and down again, as `a` goes from 0 to 1.
pub fn rise(a: f32, up: f32, down: f32) -> f32 {
    let x = if a < up { a / up } else if a > down { (1.0 - a) / (1.0 - down) } else { 1.0 }.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Where the raised trunk ends, in units of the scene from the middle of the floor.
const TRUNK: (f32, f32) = (0.345, 1.375);

/// The elephant's fountain. (x, y) is the middle of the floor under it, `unit` one unit
/// of the scene in pixels, `secs` the time since the water started and `stop` when it ends.
fn fountain(m: &mut PixmapMut, x: f32, y: f32, unit: f32, secs: f32, stop: f32, left: bool) {
    const DROPS: usize = 130;
    const LIFE: f32 = 0.95;
    for i in 0..DROPS {
        // Numbers of its own for each drop, always the same ones.
        let own = |k: usize| {
            let mut h = (i as u32 * 4 + k as u32).wrapping_mul(0x9e37_79b1);
            h = (h ^ h >> 15).wrapping_mul(0x85eb_ca6b);
            h = (h ^ h >> 13).wrapping_mul(0xc2b2_ae35);
            ((h ^ h >> 16) & 0xffff) as f32 / 65_536.0
        };
        // Each drop starts again and again, but not once the water has stopped.
        let age = (secs - own(0) * LIFE).rem_euclid(LIFE);
        let born = secs - age;
        if born < 0.0 || born > stop {
            continue;
        }
        let (vx, vy) = (0.12 + 0.42 * (own(1) + own(3) - 1.0) + 0.25 * (own(1) - 0.5), 0.95 + 0.50 * own(2));
        let (dx, up) = (TRUNK.0 + vx * age, TRUNK.1 + vy * age - 2.75 * age * age);
        if up < 0.0 {
            continue;
        }
        let r = unit * (0.007 + 0.013 * own(3) * own(3)) * (1.0 + 0.5 * age);
        let c = if i % 3 == 0 { (240, 250, 255) } else if i % 3 == 1 { (120, 196, 232) } else { (74, 160, 214) };
        let px = x + if left { -dx } else { dx } * unit;
        spot(m, px, y - up * unit, r, r * (1.15 + (vy - 5.5 * age).abs() * 0.25), c, 0.85 * (1.0 - (age / LIFE).powi(3)));
    }
}

/// What a power adds around the character: the water of the elephant.
/// (x, y) is the middle of the floor under it, `unit` one unit of the scene in pixels,
/// `a` the progress of the power from 0 to 1 and `secs` how long all of it takes.
pub fn magic(m: &mut PixmapMut, id: &str, (x, y): (f32, f32), unit: f32, a: f32, secs: f32, left: bool) {
    match id {
        "elephant" => fountain(m, x, y, unit, (a - 0.20) * secs, 0.42 * secs, left),
        // The powers of the superheroes are in their pictures.
        _ => {}
    }
}

/// A soft oval.
pub fn spot(m: &mut PixmapMut, x: f32, y: f32, a: f32, b: f32, c: (u8, u8, u8), alpha: f32) {
    let Some(p) = Rect::from_xywh(x - a, y - b, 2.0 * a, 2.0 * b).and_then(PathBuilder::from_oval) else { return };
    let mut paint = Paint::default();
    paint.set_color_rgba8(c.0, c.1, c.2, (alpha.clamp(0.0, 1.0) * 255.0) as u8);
    m.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
}

/// Which picture fits what a character on a card is doing.
pub fn posing(id: &str, p: &crate::puppet::Pose) -> Shot {
    if let Some(a) = p.act {
        let last = highest(id);
        return match id {
            "dog" => Shot::Happy((a * 24.0) as usize),
            // The cat has to stand up first.
            "cat" if a < 0.10 => Shot::Down(3 - (a * 40.0) as usize),
            "cat" if a > 0.92 => Shot::Down(((a - 0.92) * 50.0) as usize),
            "cat" => Shot::Power((rise((a - 0.10) / 0.82, 0.28, 0.72) * last).round() as usize),
            _ => power(id, a, crate::puppet::ACT_SECS),
        };
    }
    if p.talk {
        return Shot::Happy((p.t.unwrap_or(0.0) * 5.0) as usize);
    }
    // Looks round a little by itself.
    let own = p.t.map_or(0.0, |t| 0.7 * (t / 7.3 * TAU).sin());
    let turn = if p.look.0 == 0.0 { own } else { -p.look.0 * 3.0 };
    Shot::Sit(turn.round() as i32, (-p.look.1 * 1.6).round() as i32, p.blink)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loop_of_a_power_has_no_jumps() {
        for secs in [crate::puppet::ACT_SECS, 4.2, 4.4] {
            let v: Vec<_> = (0..=2000).map(|i| match power("stormwell", i as f32 / 2000.0, secs) { Shot::Power(n) => n, _ => 99 }).collect();
            for w in v.windows(2) {
                // The first and the last picture of the loop follow the last one of the rise.
                let next = w[0] == w[1] || w[0] < 8 && w[1] < 8 && w[0].abs_diff(w[1]) == 1 || w[0] >= 8 && w[1] >= 8 && (w[1] - 8) == (w[0] - 7) % 8;
                assert!(next || (w[0], w[1]) == (7, 8) || (w[0], w[1]) == (15, 7), "{secs}: {w:?}");
            }
        }
    }

    #[test]
    fn every_picture_opens_and_stands_on_the_floor() {
        let heroes = ["jetstride", "farglow", "skyline", "stormwell", "daybreak", "timeout"];
        let animals = [("dog", 0), ("eagle", 8), ("elephant", 8), ("cat", 10)];
        let both = animals.into_iter().flat_map(|(id, n)| [(id, 170.0, n), (id, 520.0, n)]);
        for (id, width, powers) in both.chain(heroes.into_iter().map(|id| (id, 190.0, 16))) {
            let f = Film::new(id, width);
            let mut all: Vec<Shot> = (0..16).map(Shot::Walk).chain((0..10).map(Shot::Run)).chain((0..4).map(Shot::Down)).chain((0..6).map(Shot::Happy)).chain((0..powers).map(Shot::Power)).collect();
            assert!(powers == 0 || highest(id) as usize == if powers == 16 { 7 } else { powers - 1 });
            for turn in -3..=3 {
                for tilt in -1..=1 {
                    all.extend([Shot::Sit(turn, tilt, false), Shot::Sit(turn, tilt, true)]);
                }
            }
            assert_eq!(all.len(), f.at.len());
            for s in all {
                let c = f.cell(s).unwrap_or_else(|| panic!("{id} {s:?} does not open"));
                let foot = (c.at.1 + c.pix.height() as f32) / f.h;
                assert!(c.pix.data().chunks(4).filter(|p| p[3] > 200).count() as f32 > 0.07 * f.w * f.h, "{id} {s:?} looks empty");
                // These two fly above the floor.
                if ["eagle", "jetstride"].contains(&id) && matches!(s, Shot::Run(_)) {
                    continue;
                }
                assert!((FLOOR - 0.10..FLOOR + 0.05).contains(&foot), "{id} {s:?} ends at {foot}");
            }
        }
    }
}
