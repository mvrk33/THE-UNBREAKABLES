//! Renders the characters: soft 3D bodies with real strands of fur, one picture per pose.
//! No libraries and no graphics card:  rustc -O --edition 2021 fur.rs && fur ANIMAL OUT_FOLDER SIZE NAME...
//! Writes raw premultiplied RGBA files; make_pet.py packs them.
//! This file holds what they all share; each character has a file of its own.

mod cast;
mod cat;
mod commuter;
mod daybreak;
mod timeout;
mod dog;
mod eagle;
mod elephant;
mod hero;
mod jetstride;
mod moves;
mod farglow;
mod paperweight;
mod rig;
mod skyline;
mod stormwell;

use std::ops::*;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy, Debug)]
struct V(f32, f32, f32);
impl Add for V { type Output = V; fn add(self, o: V) -> V { V(self.0 + o.0, self.1 + o.1, self.2 + o.2) } }
impl Sub for V { type Output = V; fn sub(self, o: V) -> V { V(self.0 - o.0, self.1 - o.1, self.2 - o.2) } }
impl Mul<f32> for V { type Output = V; fn mul(self, k: f32) -> V { V(self.0 * k, self.1 * k, self.2 * k) } }
impl Mul<V> for V { type Output = V; fn mul(self, o: V) -> V { V(self.0 * o.0, self.1 * o.1, self.2 * o.2) } }
impl Neg for V { type Output = V; fn neg(self) -> V { V(-self.0, -self.1, -self.2) } }
impl V {
    fn dot(self, o: V) -> f32 { self.0 * o.0 + self.1 * o.1 + self.2 * o.2 }
    fn cross(self, o: V) -> V { V(self.1 * o.2 - self.2 * o.1, self.2 * o.0 - self.0 * o.2, self.0 * o.1 - self.1 * o.0) }
    fn len(self) -> f32 { self.dot(self).sqrt() }
    fn norm(self) -> V { self * (1.0 / self.len().max(1e-9)) }
}
fn mix(a: V, b: V, t: f32) -> V { a * (1.0 - t) + b * t }
fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
fn step(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
fn smin(a: f32, b: f32, k: f32) -> f32 { let h = (k - (a - b).abs()).max(0.0) / k; a.min(b) - h * h * k * 0.25 }
fn smax(a: f32, b: f32, k: f32) -> f32 { -smin(-a, -b, k) }

// ---------- shapes ----------
fn ball(p: V, c: V, r: f32) -> f32 { (p - c).len() - r }
fn egg(p: V, c: V, r: V) -> f32 {
    let q = p - c;
    let a = V(q.0 / r.0, q.1 / r.1, q.2 / r.2).len();
    let b = V(q.0 / (r.0 * r.0), q.1 / (r.1 * r.1), q.2 / (r.2 * r.2)).len();
    if b < 1e-6 { -r.0.min(r.1).min(r.2) } else { a * (a - 1.0) / b }
}
/// A limb that is `ra` thick at `a` and `rb` thick at `b`.
fn limb(p: V, a: V, b: V, ra: f32, rb: f32) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.dot(ab).max(1e-9)).clamp(0.0, 1.0);
    (p - a - ab * t).len() - lerp(ra, rb, t)
}

// ---------- noise ----------
fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6b343) ^ (y as u32).wrapping_mul(0xd8163841) ^ (z as u32).wrapping_mul(0xcb1ab31f);
    h ^= h >> 13; h = h.wrapping_mul(0x5bd1e995); h ^= h >> 15; h = h.wrapping_mul(0x27d4eb2d); h ^= h >> 16;
    (h & 0xffffff) as f32 / 16777215.0
}
fn noise(p: V) -> f32 {
    let (x, y, z) = (p.0.floor(), p.1.floor(), p.2.floor());
    let f = |v: f32| v * v * (3.0 - 2.0 * v);
    let (u, v, w) = (f(p.0 - x), f(p.1 - y), f(p.2 - z));
    let (x, y, z) = (x as i32, y as i32, z as i32);
    let e = |a, b| lerp(lerp(hash(x, y + a, z + b), hash(x + 1, y + a, z + b), u), 0.0, 0.0);
    lerp(lerp(e(0, 0), e(1, 0), v), lerp(e(0, 1), e(1, 1), v), w)
}
/// Distance to the nearest strand root, and a number that belongs to that strand.
fn strand(p: V) -> (f32, f32) {
    let (x, y, z) = (p.0.floor() as i32, p.1.floor() as i32, p.2.floor() as i32);
    let (mut best, mut id) = (9.0, 0.0);
    for i in -1..=1 { for j in -1..=1 { for k in -1..=1 {
        let (a, b, c) = (x + i, y + j, z + k);
        let q = V(a as f32 + hash(a, b, c), b as f32 + hash(b, c, a + 7), c as f32 + hash(c, a + 3, b)) - p;
        let d = q.dot(q);
        if d < best { best = d; id = hash(a + 11, b, c); }
    } } }
    (best.sqrt(), id)
}

// ---------- limbs ----------
#[derive(Clone, Copy)]
struct Leg { top: V, mid: V, low: V, paw: V, hind: bool }

impl Leg {
    fn mix(&self, o: &Leg, t: f32) -> Leg {
        Leg { top: mix(self.top, o.top, t), mid: mix(self.mid, o.mid, t), low: mix(self.low, o.low, t), paw: mix(self.paw, o.paw, t), hind: self.hind }
    }
}

/// Two bones from `a` to `b`; the joint bends towards `bend` along x.
fn knee(a: V, b: V, l1: f32, l2: f32, bend: f32) -> V {
    let d = b - a;
    let n = d.len().clamp(0.02, l1 + l2 - 0.002);
    let along = (l1 * l1 - l2 * l2 + n * n) / (2.0 * n);
    let out = (l1 * l1 - along * along).max(0.0).sqrt();
    let u = d.norm();
    let side = V(-u.1, u.0, 0.0).norm();
    a + u * along + side * (out * if side.0 * bend > 0.0 { 1.0 } else { -1.0 })
}

fn turned(yaw: f32, pitch: f32, roll: f32) -> (V, V, V) {
    let (sy, cy, sp, cp, sr, cr) = (yaw.sin(), yaw.cos(), pitch.sin(), pitch.cos(), roll.sin(), roll.cos());
    let f = V(cp * cy, sp, cp * sy);
    let s0 = V(-sy, 0.0, cy);
    let u0 = s0.cross(f);
    (f, u0 * cr + s0 * sr, s0 * cr - u0 * sr)
}

/// The axes of a head on the way from one pose to another.
fn turning(a: (V, V), b: (V, V), t: f32) -> (V, V, V) {
    let f = mix(a.0, b.0, t).norm();
    let u = mix(a.1, b.1, t);
    let u = (u - f * u.dot(f)).norm();
    (f, u, f.cross(u))
}
/// Where a foot is in its step: forward (0.5 to -0.5) and up (0 to 1).
fn tread(u: f32, stance: f32) -> (f32, f32) {
    let u = u.rem_euclid(1.0);
    if u < stance { return (0.5 - u / stance, 0.0); }
    let v = (u - stance) / (1.0 - stance);
    (v * v * (3.0 - 2.0 * v) - 0.5, (v * std::f32::consts::PI).sin())
}
/// Cuts the opening between the lids into a head. `out` is the way the eye points.
fn lids(k: f32, q: V, out: V, wide: f32, tall: f32, lean: f32) -> f32 {
    let a = q.dot(out);
    if a <= 0.0 { return k; }
    let v = q - out * a;
    let (x, y) = (v.dot(V(-out.2, 0.0, out.0).norm()), v.1);
    let tall = tall.max(0.0006);
    let hole = (V((x + y * lean) / wide, (y - x * lean) / tall, 0.0).len() - 1.0) * tall.min(0.05);
    smax(k, -hole, 0.012)
}

// ---------- light ----------
const KEY: V = V(1.42, 1.26, 1.04);
const SKY: V = V(0.33, 0.38, 0.47);
const GROUND: V = V(0.20, 0.155, 0.12);
const WHITE: V = V(1.0, 1.0, 1.0);

/// The light on one point of something without fur.
struct Lamp { n: V, key: V, rim: V, r: V, fres: f32, sky: V, dif: V }

impl Lamp {
    /// A big soft window above, for reflections in wet things.
    fn window(&self, soft: f32) -> f32 {
        let x = self.key.cross(V(0.0, 1.0, 0.0)).norm();
        let (u, v) = (self.r.dot(x), self.r.dot(x.cross(self.key).norm()));
        if self.r.dot(self.key) > 0.0 { step(0.24 + soft, 0.24 - soft, u.abs()) * step(0.30 + soft, 0.30 - soft, v.abs()) } else { 0.0 }
    }
    fn gloss(&self, k: i32) -> f32 { self.r.dot(self.key).max(0.0).powi(k) }
    /// An eye. `q` is the point and `look` the way it looks, both in the head's axes;
    /// `a` is the angle between them, stretched by the animal if its pupil is a slit.
    fn eye(&self, a: f32, pupil: f32, iris: V, white: V, glow: f32, lid: f32) -> V {
        let mut c = mix(V(0.003, 0.002, 0.002), iris, step(pupil - 0.07, pupil + 0.07, a));
        c = mix(c, V(0.012, 0.006, 0.004), step(0.92, 1.05, a));
        c = mix(c, white, step(1.16, 1.28, a));
        (c * self.dif * 1.1 + iris * glow) * lid + self.sky * self.fres * 0.5 + WHITE * (self.window(0.03) * 1.25) + V(0.5, 0.6, 0.8) * (0.35 * step(0.90, 0.97, self.r.dot(self.rim)))
    }
}

/// What the renderer needs to know about an animal.
trait Animal: Sync {
    /// Distance to the skin the fur grows on.
    fn skin(&self, p: V) -> f32;
    /// Distance to things without fur, and which thing it is.
    fn bare(&self, p: V) -> (f32, u8);
    /// Fur at a point close to the skin: length, colour, and the way it is combed.
    fn coat(&self, p: V, n: V) -> (f32, V, V);
    fn paint(&self, p: V, id: u8, l: &Lamp) -> V;
    /// From where it is seen.
    fn view(&self) -> f32;
    /// How much larger than life it is drawn; the feet stay where they are.
    fn zoom(&self) -> f32 { 1.0 }
    fn bump(&self, _p: V, _id: u8, n: V) -> V { n }
    /// Everything that keeps light away.
    fn solid(&self, p: V) -> f32 { self.skin(p) }
    /// No hair near this point is longer than this.
    fn reach(&self, _p: V) -> f32 { 0.125 }
    /// Strands per unit of length.
    fn density(&self) -> f32 { 88.0 }
    /// Distance to the surface of see-through things (below zero inside), and which thing it is (not 0).
    fn glass(&self, _p: V) -> (f32, u8) { (9.0, 0) }
    /// Colour of such a surface and how much of what is behind it it hides.
    fn clear(&self, _p: V, _id: u8, _l: &Lamp) -> (V, f32) { (WHITE, 0.1) }
    /// How strongly it bends light.
    fn bends(&self, _id: u8) -> f32 { 1.0 }
    /// What clouds the inside of it: a colour, and how much per unit of length.
    fn cloud(&self, _p: V, _id: u8) -> (V, f32) { (WHITE, 0.0) }

    fn normal(&self, p: V) -> V {
        let e = 0.0035;
        let k = [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)];
        k.iter().fold(V(0.0, 0.0, 0.0), |n, &v| n + v * self.skin(p + v * e)).norm()
    }
    fn shadow(&self, p: V, l: V) -> f32 {
        let (mut t, mut k) = (0.10, 1.0f32);
        for _ in 0..22 {
            let d = self.solid(p + l * t);
            k = k.min(0.6 + 8.0 * d / t);
            if k <= 0.12 || t > 1.3 { break; }
            t += d.clamp(0.025, 0.12);
        }
        k.clamp(0.12, 1.0)
    }
    fn hollow(&self, p: V, n: V) -> f32 {
        let mut o = 0.0;
        for (r, w) in [(0.05, 1.3), (0.12, 1.0), (0.24, 0.55)] {
            o += (r - self.solid(p + n * r)).max(0.0) * w / r * 0.36;
        }
        (1.0 - o).clamp(0.08, 1.0) * lerp(0.55, 1.0, step(-0.05, 0.30, p.1))
    }
    fn shade_glass(&self, p: V, id: u8, dir: V, key: V, rim: V) -> (V, f32, V) {
        let e = 0.0015;
        let k = [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)];
        let out = k.iter().fold(V(0.0, 0.0, 0.0), |n, &v| n + v * self.glass(p + v * e).0).norm();
        let n = if out.dot(dir) > 0.0 { -out } else { out };
        let r = dir - n * (2.0 * dir.dot(n));
        let fres = 0.04 + 0.96 * (1.0 - (-dir).dot(n).max(0.0)).powi(5);
        let dif = KEY * (n.dot(key).max(0.0) * 0.8) + mix(GROUND, SKY, 0.5 + 0.5 * n.1) * 0.9;
        let (c, a) = self.clear(p, id, &Lamp { n, key, rim, r, fres, sky: mix(GROUND, SKY, 0.5 + 0.5 * r.1), dif });
        (c, a.clamp(0.0, 1.0), out)
    }
    fn shade_bare(&self, p: V, id: u8, dir: V, key: V, rim: V) -> V {
        let e = 0.0015;
        let k = [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)];
        let n = k.iter().fold(V(0.0, 0.0, 0.0), |n, &v| n + v * self.bare(p + v * e).0).norm();
        let n = self.bump(p, id, n);
        let r = dir - n * (2.0 * dir.dot(n));
        let fres = 0.04 + 0.96 * (1.0 - (-dir).dot(n).max(0.0)).powi(5);
        let dif = KEY * (n.dot(key).max(0.0) * self.shadow(p + n * 0.02, key)) + mix(GROUND, SKY, 0.5 + 0.5 * n.1) * 0.9;
        self.paint(p, id, &Lamp { n, key, rim, r, fres, sky: mix(GROUND, SKY, 0.5 + 0.5 * r.1), dif })
    }

    /// One ray: colour with its share of the pixel.
    fn ray(&self, mut o: V, mut dir: V, dither: f32, key: V, rim: V, room: &mut f32) -> (V, f32) {
        let mut t = 0.0;
        let far = 7.0;
        // The glass it last went through, and where.
        let (mut last, mut was) = (0u8, 0.0f32);
        let (mut col, mut a) = (V(0.0, 0.0, 0.0), 0.0f32);
        let mut first = true;
        while t < far && a < 0.99 {
            let p = o + dir * t;
            let d = self.skin(p);
            let (b, id) = self.bare(p);
            let (g, pane) = self.glass(p);
            *room = room.min(d).min(b).min(g);
            if g < 0.0 {
                let (c, k) = self.cloud(p, pane);
                let k = (1.0 - (-(t - was) * k).exp()) * (1.0 - a);
                col = col + c * k;
                a += k;
            }
            was = t;
            // Small steps near glass, so that no surface is missed.
            let near = if pane == 0 { 9.0 } else { (g.abs() * 0.85).max(0.0014) };
            if g.abs() < 0.0012 && pane != last && b >= 0.0012 {
                last = pane;
                let (c, k, out) = self.shade_glass(p, pane, dir, key, rim);
                col = col + c * (k * (1.0 - a));
                a += k * (1.0 - a);
                let q = self.bends(pane);
                if q > 1.0 {
                    let (n, q) = if out.dot(dir) < 0.0 { (out, 1.0 / q) } else { (-out, q) };
                    let c = -n.dot(dir);
                    let s = 1.0 - q * q * (1.0 - c * c);
                    if s > 0.0 { dir = (dir * q + n * (q * c - s.sqrt())).norm(); }
                    o = p;
                    t = 0.0;
                    was = 0.0;
                }
            } else if g.abs() > 0.003 {
                last = 0;
            }
            if b < 0.0012 {
                col = col + self.shade_bare(p, id, dir, key, rim) * (1.0 - a);
                return (col, 1.0);
            }
            let reach = self.reach(p);
            if d > reach {
                t += (d - reach + 0.004).min(b * 0.9).max(0.003).min(near);
                continue;
            }
            let n = self.normal(p);
            let (long, base, comb) = self.coat(p, n);
            if d > long * 1.25 {
                t += ((d - long * 1.25) * 0.7).max(0.004).min((b * 0.9).max(0.0015)).min(near);
                continue;
            }
            if first { t += dither * long * 0.05; first = false; }
            let h = (d / long).max(0.0);
            // Walk back along the bent strand to where it leaves the skin.
            let lean = comb * (long * (0.55 * h + 0.75 * h * h));
            let clump = V(noise(p * 30.0) - 0.5, noise(p * 30.0 + V(7.0, 3.0, 1.0)) - 0.5, noise(p * 30.0 + V(2.0, 8.0, 5.0)) - 0.5) * (0.020 * h);
            let root = p - n * d.max(0.0) - lean + clump;
            let (s, tone) = strand(root * self.density());
            let tuft = noise(root * 24.0);
            let tip = (0.42 + 0.44 * tuft + 0.30 * tone).min(1.1);
            let left = (1.0 - h / tip).max(0.0);
            let thick = if h < 0.12 { 0.95 } else { 0.62 * left.powf(0.62) };
            let solid = if d < 0.0015 { 1.0 } else if left <= 0.0 { 0.0 } else { step(thick, thick * 0.45, s) };
            let dt = (long * 0.045).clamp(0.0010, 0.0032).min((b * 0.8).max(0.001)).min(near);
            if solid > 0.01 {
                let tan = (n * (1.0 - 0.55 * h) + comb * (0.55 + 1.1 * h)).norm();
                let (shadow, hollow) = (self.shadow(p + n * (long * 0.5), key), self.hollow(p, n));
                let along = |l: V| (1.0 - tan.dot(l).powi(2)).max(0.0).sqrt();
                let facing = |l: V| (n.dot(l) * 0.62 + 0.38).clamp(0.0, 1.0);
                let deep = 0.34 + 0.66 * step(0.0, 0.62, h + tuft * 0.15);
                let tint = base * (0.70 + 0.52 * tone + 0.12 * tuft) ;
                let spec = |l: V, k: f32| { let half = (l - dir).norm(); (1.0 - (tan.dot(half) + 0.08 * (tone - 0.5)).powi(2)).max(0.0).sqrt().powf(k) };
                let lit = KEY * (along(key) * facing(key) * shadow);
                let amb = mix(GROUND, SKY, 0.5 + 0.5 * n.1) * (hollow * 0.95);
                let edge = (1.0 + dir.dot(n)).clamp(0.0, 1.0).powi(2);
                let back = V(0.95, 0.95, 1.05) * (along(rim) * (n.dot(rim) * 0.7 + 0.3).max(0.0) * (0.35 + 0.9 * edge) * hollow);
                let c = tint * (lit + amb + back * 0.75) * deep
                    + mix(V(1.0, 0.95, 0.88), base, 0.35) * ((0.16 * spec(key, 46.0) * shadow * facing(key) + 0.05 * spec(rim, 22.0) * edge) * h.min(1.0));
                let k = (solid * (dt / 0.0030)).min(1.0);
                let k = if d < 0.0015 { 1.0 } else { 1.0 - (1.0 - 0.85 * k).max(0.0) };
                col = col + c * (k * (1.0 - a));
                a += k * (1.0 - a);
            }
            t += dt;
        }
        if a >= 0.99 { (col * (1.0 / a), 1.0) } else { (col, a) }
    }
}

fn film(c: V) -> [f32; 3] {
    let f = |x: f32| { let x = x * 1.02; let y = (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14); y.clamp(0.0, 1.0).powf(1.0 / 2.2) };
    [f(c.0), f(c.1), f(c.2)]
}

/// The picture shows x -0.95..0.95 and y -0.06..1.50 of the scene, `size` pixels wide.
fn render(it: &dyn Animal, size: usize, samples: usize) -> Vec<u8> {
    let view = it.view();
    let near = 1.0 / it.zoom();
    let (w, h) = (size, size * 156 / 190);
    let (sy, cy) = (view.sin(), view.cos());
    // The camera goes round the animal; the light stays with the camera.
    let right = V(cy, 0.0, -sy);
    let tilt = 0.07f32;
    let to = V(-sy * tilt.cos(), -tilt.sin(), -cy * tilt.cos());
    let up = right.cross(to);
    let key = (right * -0.50 + V(0.0, 0.80, 0.0) - to * 0.62).norm();
    let rim = (right * 0.72 + V(0.0, 0.62, 0.0) + to * 0.62).norm();
    let mut out = vec![0u8; w * h * 4];
    let rows: Vec<_> = out.chunks_mut(w * 4).enumerate().map(|(y, r)| std::sync::Mutex::new((y, r))).collect();
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get().saturating_sub(4).max(1)) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(row) = rows.get(i) else { break };
                let (y, row) = &mut *row.lock().unwrap();
                for x in 0..w {
                    let (mut c, mut a) = ([0.0f32; 3], 0.0f32);
                    // How far the first ray stayed away from everything: if it was far, the others will miss too.
                    let mut room = 9.0f32;
                    // The corners come first: where they agree, the rest would too.
                    let all = samples * samples;
                    let (mut low, mut high, mut done) = ([9.0f32; 4], [-9.0f32; 4], all);
                    for n in 0..all {
                        let k = if samples == 3 { [0, 8, 2, 6, 4, 1, 3, 5, 7][n] } else { n };
                        if samples == 3 && n == 4 && (0..4).all(|i| high[i] - low[i] < 0.045) { done = 4; break; }
                        if n == 1 && a == 0.0 && room > 0.030 + 4.0 / size as f32 { done = all; break; }
                        let j = |n: i32| hash(x as i32 * 7 + n, *y as i32, k as i32);
                        let (fx, fy) = ((x as f32 + ((k % samples) as f32 + j(1)) / samples as f32) / w as f32, (*y as f32 + ((k / samples) as f32 + j(2)) / samples as f32) / h as f32);
                        let (px, py) = ((-0.95 + 1.90 * fx) * near, (1.50 - 1.56 * fy) * near);
                        // A long lens: nearly parallel rays.
                        let aim = V(0.0, 0.66, 0.0) + right * px + up * (py - 0.66);
                        let eye = V(0.0, 0.66, 0.0) - to * 9.0;
                        let dir = (aim - eye).norm();
                        let start = eye + dir * 7.6;
                        let (col, al) = it.ray(start, dir, j(3), key, rim, &mut room);
                        if al > 0.003 {
                            let f = film(col * (1.0 / al));
                            for n in 0..3 { c[n] += f[n] * al; }
                            a += al;
                        }
                        let f = if al > 0.003 { film(col * (1.0 / al)) } else { [0.0; 3] };
                        for (i, v) in [f[0] * al, f[1] * al, f[2] * al, al].into_iter().enumerate() { low[i] = low[i].min(v); high[i] = high[i].max(v); }
                    }
                    let n = done as f32;
                    for m in 0..3 { row[x * 4 + m] = (c[m] / n * 255.0 + 0.5) as u8; }
                    row[x * 4 + 3] = (a / n * 255.0 + 0.5) as u8;
                }
            });
        }
    });
    drop(rows);
    out
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (who, dir, size) = (a[0].as_str(), &a[1], a[2].parse::<usize>().unwrap());
    let samples = std::env::var("SAMPLES").ok().and_then(|s| s.parse().ok()).unwrap_or(4);
    for name in &a[3..] {
        // "walk:3/16", "run:2/10", "power:1/12", "down:0.5" (sitting down), "sit:YAW,PITCH,OPEN,WAG,MOUTH"
        let (what, v) = name.split_once(':').unwrap();
        let v: Vec<f32> = match v.split_once('/') {
            Some((i, n)) => vec![i.parse::<f32>().unwrap() / n.parse::<f32>().unwrap()],
            None => v.split(',').map(|x| x.parse().unwrap()).collect(),
        };
        let it: Box<dyn Animal> = match who {
            "dog" => Box::new(dog::pose(what, &v)),
            "cat" => Box::new(cat::pose(what, &v)),
            "commuter" => Box::new(commuter::pose(what, &v)),
            "elephant" => Box::new(elephant::pose(what, &v)),
            "eagle" => Box::new(eagle::pose(what, &v)),
            "paperweight" => Box::new(paperweight::pose(what, &v)),
            "longview" | "porter" | "tomorrow" | "refill" | "voltage" | "reach" => Box::new(hero::pose(who, what, &v)),
            _ => cast::pose(who, what, &v),
        };
        let t = std::time::Instant::now();
        let px = render(&*it, size, samples);
        let file = name.replace([':', '/', ','], "_");
        std::fs::write(format!("{dir}/{file}.rgba"), px).unwrap();
        println!("{file} {:.1} s", t.elapsed().as_secs_f32());
    }
}
