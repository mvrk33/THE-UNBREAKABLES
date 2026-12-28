//! Draws a character standing still in a window of the app: on the tour, on the first
//! page and in Settings. The one that visits the taskbar is in pet.rs.

use crate::film::{self, Film};
#[cfg(test)]
use tiny_skia::Pixmap;
use tiny_skia::PixmapMut;

/// The size all places in here are given in.
const W: f32 = 240.0;
const H: f32 = 260.0;
/// How wide a whole picture is in that size.
fn film_width(id: &str) -> f32 {
    match id {
        "dog" | "cat" | "eagle" | "elephant" => 292.0,
        // Heroes who stand on two legs.
        _ => 315.0,
    }
}

/// Where the face of a character made of pictures is: ahead of the middle and above the
/// floor, as shares of the width of a whole picture.
pub fn face(p: &crate::story::Person) -> (f32, f32) {
    ((p.face.0 - 128.0) / film_width(&p.id), (247.0 - p.face.1) / film_width(&p.id))
}

pub struct Puppet {
    pub id: String,
    scale: f32,
    film: Film,
}

/// What a character is doing at this moment.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Pose {
    /// Seconds, for breathing and swaying. None keeps the puppet still.
    pub t: Option<f32>,
    /// Progress 0..1 through showing their power.
    pub act: Option<f32>,
    pub talk: bool,
    pub blink: bool,
    pub look: (f32, f32),
}

pub const ACT_SECS: f32 = 2.4;

impl Puppet {
    /// `height` is the height in pixels of the space it stands in, which is 240 to 260 wide.
    pub fn new(id: &str, height: f32) -> Self {
        let scale = height / H;
        Puppet { id: id.into(), scale, film: Film::new(id, film_width(id) * scale) }
    }

    pub fn width(&self) -> f32 {
        W * self.scale
    }

    /// Draws with the top left corner of its space at (x, y).
    pub fn draw(&self, to: &mut PixmapMut, x: f32, y: f32, p: Pose) {
        let (s, f) = (self.scale, &self.film);
        let floor = 247.0 * s;
        let (mid, wide) = match film_width(&self.id) as i32 {
            315 => (127.0, 46.0),
            _ => (116.0, 74.0),
        };
        crate::paint::shade(to, x + mid * s, y + floor, wide * s, 8.0 * s);
        let shot = film::posing(&self.id, &p);
        f.draw(to, shot, x + 128.0 * s - f.w / 2.0, y + floor - f.h * film::FLOOR, false, 1.0);
        let unit = f.w / film::UNITS;
        if let Some(a) = p.act {
            film::magic(to, &self.id, (x + 128.0 * s, y + floor), unit, a, ACT_SECS, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::IDS;
    use std::time::Instant;

    fn frame(p: &Puppet, pose: Pose) -> Pixmap {
        let mut m = Pixmap::new(222, 240).unwrap();
        p.draw(&mut m.as_mut(), 0.0, 0.0, pose);
        m
    }

    fn all(ids: &[&str]) {
        for id in ids {
            let p = Puppet::new(id, 240.0);
            let a = frame(&p, Pose::default());
            let solid = a.data().chunks(4).filter(|c| c[3] > 200).count();
            assert!(solid > 7000, "{id} looks empty: {solid}");
            assert!(frame(&p, Pose { talk: true, ..Pose::default() }) != a, "{id} cannot talk");
            assert!(frame(&p, Pose { blink: true, ..Pose::default() }) != a, "{id} cannot blink");
            assert!(frame(&p, Pose { look: (1.0, 0.0), ..Pose::default() }) != a, "{id} cannot look around");
            assert!(frame(&p, Pose { act: Some(0.4), ..Pose::default() }) != a, "{id} shows no power");
        }
    }

    // Two tests so that they run side by side.
    #[test]
    fn animals_move() {
        all(&IDS[..4])
    }
    #[test]
    fn superheroes_move() {
        all(&IDS[4..])
    }

    /// Writes a sheet of every character at rest and at two moments of their act, and
    /// timings: cargo test --release sheets -- --ignored --nocapture
    #[test]
    #[ignore]
    fn sheets() {
        let dir = std::env::var("SHEETS").expect("set SHEETS to a folder");
        let mut m = Pixmap::new(IDS.len() as u32 * 160, 3 * 170).unwrap();
        // BACK=255 for white, 30 for a dark wallpaper.
        let grey = std::env::var("BACK").ok().and_then(|v| v.parse().ok());
        m.fill(grey.map_or(tiny_skia::Color::from_rgba8(150, 175, 185, 255), |g: u8| tiny_skia::Color::from_rgba8(g, g, g, 255)));
        let (mut load, mut draw) = (0.0f64, 0.0f64);
        for (i, id) in IDS.iter().enumerate() {
            let t = Instant::now();
            let p = Puppet::new(id, 160.0);
            load = load.max(t.elapsed().as_secs_f64() * 1000.0);
            for (row, act) in [None, Some(0.45), Some(0.62)].into_iter().enumerate() {
                let t = Instant::now();
                p.draw(&mut m.as_mut(), (i * 160) as f32 + 6.0, (row * 170) as f32 + 6.0, Pose { t: Some(1.0), act, ..Pose::default() });
                draw = draw.max(t.elapsed().as_secs_f64() * 1000.0);
            }
        }
        println!("slowest load {load:.0} ms, slowest frame {draw:.1} ms");
        m.save_png(format!("{dir}/app_sets.png")).unwrap();
    }
}
