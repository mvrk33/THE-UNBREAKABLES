//! The character on the desktop. When a break is due it walks in along the taskbar (the
//! eagle flies), sits down, shows its power, and then the speech bubble from `card` opens
//! beside it. It stays for the whole break and goes again afterwards. While it waits for
//! a pause in typing it may leap onto the edge of a window. A small cross sends it away;
//! once the bubble is open, the buttons in there do that.
//! It never takes the keyboard, and clicks go through it everywhere except on itself.
//!
//! It knows the pointer, the work area of the screen, and the edges of the one
//! window it wants to sit on. It never asks which program that window belongs to.

use crate::film::{self, highest, rise, spot, Film, Shot, FLOOR, UNITS};
use crate::puppet::{Pose, ACT_SECS};
use crate::{sense, story};
use tiny_skia::{Color, LineCap, Paint, PathBuilder, Pixmap, PixmapMut, Stroke, Transform};
use std::cell::RefCell;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::*;

pub const CLASS: PCWSTR = w!("UnbreakablesPet");
/// Width of a whole picture at 100%; the dog itself is about 175 high.
const WIDTH: f32 = 262.0;
/// The window is larger than the picture: room for dust and streaks.
const ROOM: (f32, f32) = (2.6, 1.25);
const LEAP: f32 = 0.75;
/// The small cross: how far behind the middle and how high up, in units of the scene.
const CROSS: (f32, f32) = (0.70, 1.22);

/// What differs between them.
#[derive(Clone, Copy)]
struct Ways {
    name: PCWSTR,
    size: f32,
    /// Ground covered in one full step, in units of the scene (see tools/fur), and its time.
    step: f32,
    pace: f32,
    run: f32,
    /// Milliseconds of its power, if that is done on the spot.
    power: u64,
    /// Its power starts and ends as it sits (or stands at ease), without getting up first.
    seated: bool,
    flies: bool,
    /// Width of its shadow.
    shade: f32,
}

fn ways(id: &str) -> Ways {
    match id {
        "eagle" => Ways { name: w!("The Eagle"), size: 1.22, step: 0.22 / 0.60, pace: 0.62, run: 300.0, power: 0, seated: true, flies: true, shade: 0.75 },
        "elephant" => Ways { name: w!("The Elephant"), size: 1.20, step: 0.27 / 0.68, pace: 0.95, run: 230.0, power: 3_800, seated: true, flies: false, shade: 1.0 },
        "cat" => Ways { name: w!("The Cat"), size: 1.08, step: 0.34 / 0.62, pace: 0.80, run: 420.0, power: 3_600, seated: false, flies: false, shade: 1.0 },
        "jetstride" => Ways { name: w!("Jetstride"), size: 1.10, step: 0.36 / 0.62, pace: 0.88, run: 1000.0, power: 4_200, seated: true, flies: false, shade: 0.62 },
        "farglow" => Ways { name: w!("Farglow"), size: 1.10, step: 0.36 / 0.62, pace: 0.94, run: 820.0, power: 4_400, seated: true, flies: false, shade: 0.62 },
        "skyline" => Ways { name: w!("Skyline"), size: 1.10, step: 0.36 / 0.62, pace: 0.88, run: 860.0, power: 4_200, seated: true, flies: false, shade: 0.62 },
        "stormwell" => Ways { name: w!("Stormwell"), size: 1.10, step: 0.36 / 0.62, pace: 1.00, run: 780.0, power: 4_400, seated: true, flies: false, shade: 0.62 },
        "daybreak" => Ways { name: w!("Daybreak"), size: 1.10, step: 0.36 / 0.62, pace: 0.92, run: 820.0, power: 4_400, seated: true, flies: false, shade: 0.62 },
        "timeout" => Ways { name: w!("Baron Timeout"), size: 1.10, step: 0.36 / 0.62, pace: 1.06, run: 760.0, power: 4_400, seated: true, flies: false, shade: 0.62 },
        _ => Ways { name: w!("The Dog"), size: 1.0, step: 0.36 / 0.62, pace: 0.78, run: 760.0, power: 0, seated: true, flies: false, shade: 1.0 },
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Doing {
    Walk { to: f32 },
    SitDown,
    GetUp,
    Sit,
    Happy,
    /// Off the screen, or the power of the Dog: a run that leaves streaks of light behind.
    Run { to: f32 },
    /// Any other power shown on the spot, before the bubble opens.
    Power,
    /// The same, shorter, while the bubble is open.
    Act,
    /// A leap, or the eagle's flight.
    Leap { from: (f32, f32), to: (f32, f32), secs: f32, high: f32 },
    Fall { speed: f32 },
    Held,
}

struct Pet {
    id: String,
    ways: Ways,
    /// How far the visit has come: 0 just in, 1 on a window, 2 power, 3 over.
    stage: u8,
    /// The bubble is open: it stays where it is.
    host: bool,
    /// Walks (or flies) in and off. Otherwise it is simply there, and simply gone.
    walks: bool,
    /// No movement at all, only one quiet picture.
    still: bool,
    /// Moves its mouth until then.
    talk: u64,
    /// Looks into the distance instead of at the pointer.
    gaze: bool,
    /// When it last thought of leaping onto a window while it waits.
    hop: u64,
    /// What it does once it has stood up.
    plan: Option<Doing>,
    /// Someone asked to see it, no break is due: it goes off by itself.
    guest: bool,
    leaving: bool,
    over: bool,
    /// Tests move it by hand.
    script: bool,
    hwnd: HWND,
    film: Film,
    s: f32,
    /// Where the feet are, in pixels of the desktop.
    x: f32,
    y: f32,
    left: bool,
    doing: Doing,
    since: u64,
    last: u64,
    until: u64,
    /// The window it sits on or is going to, and where that was.
    perch: Option<(HWND, RECT)>,
    goal: Option<(HWND, RECT, f32)>,
    area: RECT,
    gone: f32,
    turn: f32,
    tilt: f32,
    blink: u64,
    stroked: u64,
    trail: Vec<(f32, f32, Shot, u64)>,
    puffs: Vec<(f32, f32, u64)>,
    grab: (i32, i32),
    pressed: (i32, i32),
    chance: u64,
    canvas: Pixmap,
    dc: HDC,
    bitmap: HBITMAP,
    bits: *mut u8,
    shown: Option<(i32, i32, Shot, bool, usize)>,
}

thread_local!(static PET: RefCell<Option<Pet>> = const { RefCell::new(None) });

fn with<R>(f: impl FnOnce(&mut Pet) -> R) -> Option<R> {
    PET.with(|p| p.try_borrow_mut().ok()?.as_mut().map(f))
}

pub fn window() -> Option<HWND> {
    with(|p| p.hwnd)
}

/// The usable part of the screen around a point: its floor is the top of the taskbar.
pub fn screen(x: i32, y: i32) -> (RECT, u32) {
    unsafe {
        let m = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(m, &mut i);
        let (mut a, mut b) = (96, 96);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut a, &mut b);
        (i.rcWork, crate::dev_dpi().unwrap_or(a))
    }
}

/// From which side to come or by which to go: the wished one, unless another screen lies
/// there and the other side is free. Otherwise it would be seen on the wrong screen.
fn side(wish_left: bool, free: (bool, bool)) -> bool {
    match free {
        (true, false) => true,
        (false, true) => false,
        _ => wish_left,
    }
}

/// Whether nothing lies left and right of the screen that holds this area.
fn free(a: &RECT) -> (bool, bool) {
    unsafe {
        let y = (a.top + a.bottom) / 2;
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(MonitorFromPoint(POINT { x: (a.left + a.right) / 2, y }, MONITOR_DEFAULTTONEAREST), &mut i);
        let none = |x: i32| MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONULL).is_invalid();
        (none(i.rcMonitor.left - 20), none(i.rcMonitor.right + 20))
    }
}

/// Where the character is, for the bubble: the point of its head it speaks from, the box
/// it needs for everything it does on the spot, and its screen. In pixels of the desktop.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Place {
    pub head: (f32, f32),
    /// The box of the character at rest: left, top, right and bottom. The top is that of
    /// its power, if that is higher.
    pub rest: (f32, f32, f32, f32),
    pub body: (f32, f32, f32, f32),
    pub area: RECT,
    pub s: f32,
}

pub fn place() -> Option<Place> {
    with(|p| p.host.then(|| p.place())).flatten()
}

/// The bubble opens: `id` is there and stays. It keeps its place if it has come in
/// already; otherwise it stands at the right end of the taskbar at once. False if it has
/// no pictures or Windows would not give us a window.
pub fn host(id: &str, walks: bool, still: bool) -> bool {
    if !film::exists(id) {
        leave();
        return false;
    }
    let here = with(|p| p.id == id && !still && !(p.leaving && p.over) && p.in_view() && !matches!(p.doing, Doing::Leap { .. } | Doing::Fall { .. })) == Some(true);
    if !here {
        leave();
        arrive(id, false, false, still);
    }
    let now = sense::now();
    with(|p| {
        (p.host, p.leaving, p.over, p.walks, p.still) = (true, false, false, walks, still);
        (p.goal, p.plan) = (None, None);
        if matches!(p.doing, Doing::Walk { .. } | Doing::Run { .. } | Doing::GetUp) {
            p.start(Doing::SitDown, now);
        }
    })
    .is_some()
}

/// It says something that takes `ms` to read out.
pub fn talk(ms: u64) {
    let now = sense::now();
    with(|p| p.talk = now + ms);
}

/// Shows its power on the spot.
pub fn act() {
    let now = sense::now();
    with(|p| {
        if !p.still && !matches!(p.doing, Doing::Held | Doing::Fall { .. } | Doing::Leap { .. }) {
            p.start(Doing::Act, now);
        }
    });
}

/// Is pleased.
pub fn cheer() {
    let now = sense::now();
    with(|p| {
        if !p.still && !matches!(p.doing, Doing::Held | Doing::Fall { .. } | Doing::Leap { .. }) {
            p.start(Doing::Happy, now);
        }
    });
}

/// Looks into the distance, or at the pointer again.
pub fn gaze(far: bool) {
    with(|p| p.gaze = far);
}

/// The break is over: it goes the way it came.
pub fn off() {
    let now = sense::now();
    if with(|p| {
        p.host = false;
        if p.walks {
            p.go_off(now);
        }
        p.walks
    }) == Some(false)
    {
        leave();
    }
}

/// What it is called, in the middle of a sentence.
pub fn name() -> Option<String> {
    let n = with(|p| unsafe { p.ways.name.to_string() }.unwrap_or_default())?;
    Some(n.replacen("The", "the", 1))
}

/// Whether it is in the middle of a leap or a fall.
pub fn airborne() -> bool {
    with(|p| matches!(p.doing, Doing::Leap { .. } | Doing::Fall { .. })) == Some(true)
}

/// Movement was switched off: whoever carries a break stands still, anyone else goes.
pub fn freeze() {
    let now = sense::now();
    let goes = with(|p| {
        if p.host && !p.still {
            (p.still, p.walks, p.perch, p.goal, p.plan) = (true, false, None, None, None);
            p.y = p.area.bottom as f32;
            p.trail.clear();
            p.puffs.clear();
            p.start(Doing::Sit, now);
        }
        !p.host
    });
    if goes == Some(true) {
        leave();
    }
}

/// Sends it away at once.
pub fn leave() {
    if let Some(h) = window() {
        let _ = unsafe { DestroyWindow(h) };
    }
}

/// Its show is over but the user is typing: it stays until there is a pause.
pub fn linger() {
    let now = sense::now();
    with(|p| {
        (p.over, p.stage, p.until) = (false, 2, now + 300);
        // After a while it passes the time on the edge of a window.
        if p.hop == 0 {
            p.hop = now;
        } else if now - p.hop > 8_000 && p.perch.is_none() {
            p.hop = now;
            p.look_for_a_window(now);
        }
    });
}

/// Lets one come in. False if Windows would not give us a window.
pub fn visit(id: &str, guest: bool) -> bool {
    leave();
    arrive(id, guest, true, false);
    window().is_some()
}

fn arrive(id: &str, guest: bool, walks: bool, still: bool) {
    let ways = ways(id);
    let (px, py) = sense::pointer();
    let (area, dpi) = screen(px, py);
    let s = dpi as f32 / 96.0;
    let film = Film::new(id, WIDTH * ways.size * s);
    let (w, h) = ((film.w * ROOM.0) as i32, (film.h * ROOM.1) as i32);
    let now = sense::now();
    unsafe {
        let Ok(hwnd) = CreateWindowExW(WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW, CLASS, ways.name, WS_POPUP, -9000, 0, w, h, None, None, crate::instance(), None) else { return };
        let dc = CreateCompatibleDC(None);
        let head = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let (Ok(bitmap), Some(canvas)) = (CreateDIBSection(dc, &head, DIB_RGB_COLORS, &mut bits, None, 0), Pixmap::new(w as u32, h as u32)) else {
            let _ = DeleteDC(dc);
            let _ = DestroyWindow(hwnd);
            return;
        };
        SelectObject(dc, bitmap);
        // It comes in from the side that is farther from the pointer.
        let left = !side(px >= (area.left + area.right) / 2, free(&area));
        let x = if left { area.right as f32 + film.w * 0.5 } else { area.left as f32 - film.w * 0.5 };
        let mut p = Pet { id: id.into(), ways, stage: 0, host: !walks, walks, still, talk: 0, gaze: false, hop: 0, plan: None, guest, leaving: false, over: false, script: true, hwnd, s, x, y: area.bottom as f32, left, doing: Doing::Sit, since: now, last: now, until: 0, perch: None, goal: None, area, gone: 0.0, turn: 0.0, tilt: 0.0, blink: now + 3000, stroked: 0, trail: vec![], puffs: vec![], grab: (0, 0), pressed: (0, 0), chance: now | 1, canvas, dc, bitmap, bits: bits as *mut u8, shown: None, film };
        let far = p.film.w + p.some(0.05, 0.12) * (area.right - area.left) as f32;
        let to = |far: f32| if left { x - far } else { x + far };
        if !walks {
            // Far enough from the edge for the bubble above it.
            p.left = true;
            p.x = crate::dev("--stand").and_then(|v| v.parse().ok()).unwrap_or(area.right as f32 - 150.0 * s).max(area.left as f32 + p.film.w * 0.36);
        } else if ways.flies {
            let y = area.bottom as f32 - (area.bottom - area.top) as f32 * 0.45;
            let to = (to(far * 1.8), area.bottom as f32);
            p.y = y;
            p.start(Doing::Leap { from: (x, y), to, secs: 2.4, high: 0.0 }, now);
        } else {
            p.start(Doing::Walk { to: to(far) }, now);
        }
        PET.with(|v| *v.borrow_mut() = Some(p));
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetTimer(hwnd, 1, 33, None);
    }
    beat();
}

impl Pet {
    /// A number between `a` and `b`, a different one each time.
    fn some(&mut self, a: f32, b: f32) -> f32 {
        self.chance ^= self.chance << 13;
        self.chance ^= self.chance >> 7;
        self.chance ^= self.chance << 17;
        a + (b - a) * ((self.chance >> 20) % 10_000) as f32 / 10_000.0
    }

    fn start(&mut self, d: Doing, now: u64) {
        match d {
            Doing::Walk { to } | Doing::Run { to } => self.left = to < self.x,
            Doing::Leap { to, .. } => self.left = to.0 < self.x,
            // Long enough to look at the pointer, not long enough to get in the way.
            Doing::Sit => self.until = now + if self.stage < 2 { 2_600 } else { 1_300 },
            _ => {}
        }
        self.doing = d;
        self.since = now;
        self.gone = 0.0;
    }

    /// How far it may walk here: along the window it is on, or along the taskbar.
    fn range(&self) -> (f32, f32) {
        let half = self.film.w * 0.36;
        match &self.perch {
            Some((_, r)) => (r.left.max(self.area.left) as f32 + half, r.right.min(self.area.right) as f32 - half),
            None => (self.area.left as f32 + half, self.area.right as f32 - half),
        }
    }

    /// Rested. Next comes its power, then the bubble. Someone who only came to be seen
    /// tries the edge of a window first, and goes off afterwards.
    fn go_on(&mut self, now: u64) {
        self.stage += 1;
        if self.stage == 1 {
            if self.guest && self.some(0.0, 1.0) < 0.6 && self.look_for_a_window(now) {
                return;
            }
            self.stage = 2;
        }
        if self.stage == 2 {
            return self.power(now);
        }
        if !self.guest {
            self.over = true;
            return;
        }
        self.go_off(now);
    }

    /// Off by the nearer side of the screen.
    fn go_off(&mut self, now: u64) {
        self.leaving = true;
        self.goal = None;
        self.perch = None;
        let (a, b) = (self.area.left as f32 - self.film.w * 0.6, self.area.right as f32 + self.film.w * 0.6);
        let to = if side(self.x - a < b - self.x, free(&self.area)) { a } else { b };
        if self.ways.flies || self.y < self.area.bottom as f32 - 1.0 {
            let secs = ((to - self.x).abs() / (420.0 * self.s)).max(1.0);
            return self.start(Doing::Leap { from: (self.x, self.y), to: (to, self.area.bottom as f32 - 200.0 * self.s), secs, high: 60.0 * self.s }, now);
        }
        self.plan = Some(Doing::Run { to });
        self.start(Doing::GetUp, now);
    }

    /// The way through the air to a place.
    fn jump(&self, to: (f32, f32)) -> Doing {
        let up = (self.y - to.1).abs();
        let (secs, high) = if self.ways.flies { (1.7, 30.0 * self.s) } else { (LEAP, up * 0.18 + 70.0 * self.s) };
        Doing::Leap { from: (self.x, self.y), to, secs, high }
    }

    fn power(&mut self, now: u64) {
        if self.ways.power > 0 {
            if self.ways.seated {
                return self.start(Doing::Power, now);
            }
            self.plan = Some(Doing::Power);
            return self.start(Doing::GetUp, now);
        }
        if self.ways.flies {
            // A wide curve over the screen and down on the other side.
            let half = self.film.w * 0.5;
            let (a, b) = (self.area.left as f32 + half, self.area.right as f32 - half);
            let to = if self.x - a > b - self.x { a.max(self.x - 950.0 * self.s) } else { b.min(self.x + 950.0 * self.s) };
            let high = (self.y - self.area.top as f32 - self.film.h).clamp(20.0 * self.s, 330.0 * self.s);
            self.perch = None;
            return self.start(Doing::Leap { from: (self.x, self.y), to: (to, self.area.bottom as f32), secs: 3.4, high }, now);
        }
        let (a, b) = self.range();
        // To whichever side has more room.
        let to = if self.x - a > b - self.x { a.max(self.x - 900.0 * self.s) } else { b.min(self.x + 900.0 * self.s) };
        if (to - self.x).abs() < 120.0 * self.s {
            return self.start(Doing::Happy, now);
        }
        self.start(Doing::Run { to }, now);
    }

    /// How far into its power it is, 0 to 1.
    fn up(&self, ms: u64) -> f32 {
        rise(ms as f32 / self.ways.power.max(1) as f32, film::HEIGHT.0, film::HEIGHT.1)
    }

    /// The cross is there whenever the animal is not in the air or in a hurry.
    fn closable(&self) -> bool {
        !self.host && !self.leaving && !matches!(self.doing, Doing::Run { .. } | Doing::Leap { .. } | Doing::Fall { .. } | Doing::Held)
    }
    /// Its middle, seen from the feet: behind the animal, at the height of its head.
    fn cross(&self) -> (f32, f32) {
        let unit = self.film.w / UNITS;
        (if self.left { CROSS.0 } else { -CROSS.0 } * unit, -CROSS.1 * unit)
    }
    /// Whether a point of its window is on the cross.
    fn on_cross(&self, p: (f32, f32)) -> bool {
        let (f, c) = (self.foot(), self.cross());
        self.closable() && (p.0 - f.0 - c.0).hypot(p.1 - f.1 - c.1) <= 13.0 * self.s
    }
    /// On its screen with all of itself.
    fn in_view(&self) -> bool {
        let half = self.film.w * 0.36;
        self.x >= self.area.left as f32 + half && self.x <= self.area.right as f32 - half
    }
    fn place(&self) -> Place {
        let side = if self.left { -1.0 } else { 1.0 };
        let box_of = |v: &[Shot]| {
            let r = self.film.room(v);
            let (a, b) = ((r.0 - self.film.w / 2.0) * side, (r.2 - self.film.w / 2.0) * side);
            let up = self.y - self.film.h * FLOOR;
            (self.x + a.min(b), up + r.1, self.x + a.max(b), up + r.3)
        };
        let sit = [Shot::Sit(0, 0, false)];
        let mut all = vec![Shot::Sit(-3, 0, false), Shot::Sit(3, 1, false), Shot::Happy(0), Shot::Happy(3)];
        all.extend(sit);
        // Everything `act` can show.
        let acts: Vec<_> = (0..24).map(|i| film::posing(&self.id, &Pose { act: Some(i as f32 / 24.0), ..Pose::default() })).collect();
        // The point of the bubble keeps clear of an arm that goes up.
        let mut rest = box_of(&sit);
        rest.1 = rest.1.min(box_of(&acts).1);
        all.extend(acts);
        if story::comic(story::person(&self.id)) {
            all.extend((0..16).map(Shot::Power));
        }
        let (ahead, high) = crate::puppet::face(story::person(&self.id));
        let head = (self.x + ahead * self.film.w * side, self.y - high * self.film.w);
        Place { head, rest, body: box_of(&all), area: self.area, s: self.s }
    }
    /// Where in its window the animal stands.
    fn foot(&self) -> (f32, f32) {
        (self.canvas.width() as f32 / 2.0, self.canvas.height() as f32 - 9.0 * self.s)
    }

    /// Tries a few points on the screen for a window with a free top edge.
    fn look_for_a_window(&mut self, now: u64) -> bool {
        let (a, tall) = (self.area, self.film.h);
        for _ in 0..12 {
            let x = (self.x + self.some(-700.0, 700.0) * self.s) as i32;
            let y = self.some(a.top as f32 + tall, a.bottom as f32 - 40.0 * self.s) as i32;
            if x <= a.left || x >= a.right {
                continue;
            }
            let Some((h, r)) = sense::window_at(x, y).filter(|w| w.0 != self.hwnd) else { continue };
            let half = self.film.w * 0.4;
            let (from, to) = ((r.left.max(a.left)) as f32 + half, (r.right.min(a.right)) as f32 - half);
            let roomy = r.top as f32 > a.top as f32 + tall * 1.02 && (r.top as f32) < a.bottom as f32 - 70.0 * self.s;
            if !roomy || to - from < half {
                continue;
            }
            let land = (x as f32).clamp(from, to);
            // The edge must be in view, not behind something else.
            if sense::window_at(land as i32, r.top + (8.0 * self.s) as i32).map(|w| w.0) != Some(h) {
                continue;
            }
            self.goal = Some((h, r, land));
            if self.ways.flies {
                self.perch = None;
                self.start(self.jump((land, r.top as f32)), now);
                return true;
            }
            let start = land + if self.x < land { -130.0 } else { 130.0 } * self.s;
            let (lo, hi) = self.range();
            self.plan = Some(Doing::Walk { to: start.min(hi).max(lo) });
            self.start(Doing::GetUp, now);
            return true;
        }
        false
    }

    /// Moves everything on by one moment.
    fn live(&mut self, now: u64) {
        let dt = ((now - self.last) as f32 / 1000.0).min(0.1);
        self.last = now;
        let unit = self.film.w / UNITS;
        self.trail.retain(|t| now - t.3 < 320);
        self.puffs.retain(|t| now - t.2 < 620);
        if self.doing != Doing::Held {
            self.keep_footing(now);
        }
        match self.doing {
            Doing::Walk { to } => {
                let v = self.ways.step * unit / self.ways.pace;
                self.go(to, v * dt);
                if (to - self.x).abs() < 1.0 {
                    if let Some((h, r, x)) = self.goal.take() {
                        // Has the window moved or closed meanwhile?
                        if sense::edges(h) == Some(r) {
                            self.perch = None;
                            self.puff(now);
                            self.goal = Some((h, r, x));
                            return self.start(self.jump((x, r.top as f32)), now);
                        }
                    }
                    self.start(Doing::SitDown, now);
                }
            }
            Doing::Run { to } => {
                let ramp = ((now - self.since) as f32 / 350.0).min(1.0);
                self.go(to, self.ways.run * self.s * ramp * dt);
                let shot = self.shot(now);
                if self.ways.power == 0 {
                    self.trail.push((self.x, self.y, shot, now));
                }
                if (to - self.x).abs() < 1.0 {
                    if self.leaving {
                        self.over = true;
                        return;
                    }
                    self.puff(now);
                    self.left = !self.left;
                    self.start(Doing::SitDown, now);
                }
            }
            Doing::SitDown if now - self.since > 360 => self.start(Doing::Sit, now),
            Doing::GetUp if now - self.since > 300 => {
                let next = self.plan.take().unwrap_or(Doing::SitDown);
                self.start(next, now);
            }
            Doing::Power if now - self.since > self.ways.power => {
                self.start(if self.ways.seated { Doing::Sit } else { Doing::SitDown }, now);
            }
            Doing::Act if now - self.since > (ACT_SECS * 1000.0) as u64 => self.start(Doing::Sit, now),
            Doing::Happy if now - self.since > 2_000 => self.start(Doing::Sit, now),
            Doing::Sit => {
                self.watch(now, dt);
                if now > self.until && self.script && !self.host {
                    self.go_on(now);
                }
            }
            Doing::Leap { from, to, secs, high } => {
                let mut a = ((now - self.since) as f32 / 1000.0 / secs).min(1.0);
                if self.ways.flies {
                    // Gathers speed and slows down before it lands.
                    a = a * a * (3.0 - 2.0 * a);
                }
                self.x = from.0 + (to.0 - from.0) * a;
                self.y = from.1 + (to.1 - from.1) * a - high * 4.0 * a * (1.0 - a);
                let shot = self.shot(now);
                self.trail.push((self.x, self.y, shot, now));
                if a >= 1.0 {
                    if self.leaving {
                        self.over = true;
                        return;
                    }
                    self.perch = self.goal.take().filter(|g| sense::edges(g.0) == Some(g.1)).map(|g| (g.0, g.1));
                    self.puff(now);
                    let d = if self.perch.is_none() && self.y < self.area.bottom as f32 - 1.0 { Doing::Fall { speed: 0.0 } } else { Doing::SitDown };
                    self.start(d, now);
                }
            }
            Doing::Fall { speed } => {
                let speed = speed + 2600.0 * self.s * dt;
                self.y += speed * dt;
                self.doing = Doing::Fall { speed };
                if self.y >= self.area.bottom as f32 {
                    self.y = self.area.bottom as f32;
                    self.puff(now);
                    self.start(Doing::SitDown, now);
                }
            }
            Doing::Held => {
                let p = sense::pointer();
                self.x = (p.0 + self.grab.0) as f32;
                self.y = (p.1 + self.grab.1) as f32;
            }
            _ => {}
        }
        if now > self.blink + 140 {
            self.blink = now + self.some(2_200.0, 5_500.0) as u64;
        }
    }

    fn go(&mut self, to: f32, by: f32) {
        let d = (to - self.x).clamp(-by, by);
        self.x += d;
        self.gone += d.abs();
    }

    fn puff(&mut self, now: u64) {
        self.puffs.push((self.x, self.y, now));
    }

    /// Rides along with its window, and falls if that goes away.
    fn keep_footing(&mut self, now: u64) {
        let Some((h, old)) = self.perch else {
            if !matches!(self.doing, Doing::Leap { .. } | Doing::Fall { .. }) {
                if (now / 33) % 30 == 0 {
                    // Its own screen, also while it is still coming in from beyond the edge.
                    self.area = screen((self.x as i32).clamp(self.area.left, self.area.right.max(self.area.left + 1) - 1), self.area.bottom - 1).0;
                    // The screen has become smaller or is gone.
                    let beyond = self.x < self.area.left as f32 || self.x > self.area.right as f32;
                    if beyond && !self.leaving && !matches!(self.doing, Doing::Walk { .. } | Doing::Run { .. }) {
                        let (a, b) = self.range();
                        self.x = self.x.min(b).max(a);
                    }
                }
                self.y = self.area.bottom as f32;
            }
            return;
        };
        let covered = || (now / 33) % 15 == 0 && sense::window_at(self.x as i32, old.top + (8.0 * self.s) as i32).is_some_and(|w| w.0 != h && w.0 != self.hwnd);
        match sense::edges(h) {
            Some(r) if r.top as f32 > self.area.top as f32 + self.film.h * 0.7 && !covered() => {
                let by = (r.left - old.left) as f32;
                self.x += by;
                self.y = r.top as f32;
                if let Doing::Walk { to } = &mut self.doing {
                    *to += by;
                }
                self.perch = Some((h, r));
                let (a, b) = self.range();
                if self.x < a - self.film.w * 0.4 || self.x > b + self.film.w * 0.4 {
                    self.lose_footing(now);
                }
            }
            _ => self.lose_footing(now),
        }
    }

    /// Falls to the floor of the screen it is on now; its window may have gone to another one.
    fn lose_footing(&mut self, now: u64) {
        self.perch = None;
        self.area = screen(self.x as i32, self.y as i32).0;
        self.start(Doing::Fall { speed: 0.0 }, now);
    }

    /// Lets go of the hand that carried it.
    fn drop_down(&mut self, now: u64) {
        if self.doing != Doing::Held {
            return;
        }
        self.area = screen(self.x as i32, self.y as i32).0;
        if self.still {
            self.y = self.area.bottom as f32;
            self.start(Doing::Sit, now);
        } else {
            self.start(Doing::Fall { speed: 0.0 }, now);
        }
    }

    /// Turns the head towards the pointer, a little at a time.
    fn watch(&mut self, now: u64, dt: f32) {
        if self.gaze {
            // To its own front and up.
            (self.turn, self.tilt) = if self.still { (-3.0, 1.0) } else { (ease(self.turn, -3.0, 6.0 * dt), ease(self.tilt, 1.0, 3.0 * dt)) };
            return;
        }
        if self.still {
            (self.turn, self.tilt) = (0.0, 0.0);
            return;
        }
        if now < self.talk {
            // It speaks to whoever is in front of the screen.
            (self.turn, self.tilt) = (ease(self.turn, 0.0, 13.0 * dt), ease(self.tilt, 0.0, 5.0 * dt));
            return;
        }
        let p = sense::pointer();
        let (dx, dy) = ((p.0 as f32 - self.x) / self.s, (p.1 as f32 - (self.y - self.film.h * 0.72)) / self.s);
        let turn = (dx / 260.0).clamp(-1.0, 1.0) * 3.0;
        // The pictures show it facing right; turning towards its own front is negative.
        let turn = if self.left { turn } else { -turn };
        let tilt = if dy < -170.0 { 1.0 } else if dy > 25.0 { -1.0 } else { 0.0 };
        self.turn = ease(self.turn, turn, 13.0 * dt);
        self.tilt = ease(self.tilt, tilt, 5.0 * dt);
    }

    fn shot(&self, now: u64) -> Shot {
        let ms = now - self.since;
        let unit = self.film.w / UNITS;
        if self.still {
            return Shot::Sit(self.turn.round() as i32, self.tilt.round() as i32, false);
        }
        match self.doing {
            Doing::Walk { .. } => Shot::Walk((self.gone / (self.ways.step * unit) * 16.0) as usize),
            Doing::Run { .. } => Shot::Run((ms / 38) as usize),
            Doing::SitDown => Shot::Down((ms / 90) as usize),
            Doing::GetUp => Shot::Down(3 - (ms / 75).min(3) as usize),
            // The mouth moves while it speaks.
            Doing::Sit if now < self.talk && !self.gaze && self.turn.abs() < 0.5 && (now / 130) % 2 == 0 => Shot::Happy((now / 200) as usize),
            Doing::Sit => Shot::Sit(self.turn.round() as i32, self.tilt.round() as i32, now >= self.blink),
            Doing::Happy => Shot::Happy((ms / 80) as usize),
            Doing::Act => film::posing(&self.id, &Pose { act: Some((ms as f32 / 1000.0 / ACT_SECS).min(1.0)), ..Pose::default() }),
            Doing::Power => match film::power(&self.id, ms as f32 / self.ways.power.max(1) as f32, self.ways.power as f32 / 1000.0) {
                // An animal still moves a little at the height of its power.
                Shot::Power(n) if n == highest(&self.id) as usize && self.up(ms) >= 1.0 && (ms / 170) % 2 == 0 => Shot::Power(n - 1),
                s => s,
            },
            Doing::Leap { .. } => Shot::Run(if self.ways.flies || self.id == "jetstride" { (ms / 48) as usize } else if ms < 480 { 5 } else { 1 }),
            Doing::Fall { .. } | Doing::Held => Shot::Run((ms / 90) as usize),
        }
    }

    /// How far below its place it is drawn. Jetstride's flight is high up in his pictures:
    /// he takes off and lands without a jump.
    fn sink(&self, now: u64) -> f32 {
        if self.id != "jetstride" {
            return 0.0;
        }
        let gap = (self.film.h * FLOOR - self.film.room(&[Shot::Run(0)]).3).max(0.0);
        let secs = (now - self.since) as f32 / 1000.0;
        let up = match self.doing {
            Doing::Run { .. } => secs / 0.25,
            Doing::Leap { secs: all, .. } => (secs / 0.2).min((all - secs) / 0.2),
            Doing::Fall { .. } | Doing::Held => 0.0,
            _ => 1.0,
        };
        gap * (1.0 - up.clamp(0.0, 1.0))
    }

    /// Draws the character and shows it at its place.
    fn show(&mut self, now: u64) {
        let shot = self.shot(now);
        let fx = self.trail.len() + self.puffs.len() + matches!(self.doing, Doing::Power | Doing::Act) as usize;
        let what = (self.x.round() as i32, self.y.round() as i32, shot, self.left, fx);
        if fx == 0 && self.shown == Some(what) {
            return;
        }
        self.shown = Some(what);
        let (foot, sink) = (self.foot(), self.sink(now));
        let corner = self.closable().then(|| self.cross());
        self.canvas.fill(Color::TRANSPARENT);
        let mut m = self.canvas.as_mut();
        let place = |x: f32, y: f32| (foot.0 + x - self.x - self.film.w / 2.0, foot.1 + y - self.y - self.film.h * FLOOR);
        // Streaks of light behind a run or a leap.
        // In the air they start behind the bird, not under it.
        for (x, y, _, t) in self.trail.iter().filter(|t| !self.ways.flies || now - t.3 > 110) {
            let age = (now - t) as f32 / 320.0;
            for (k, (up, c)) in [(0.24, (255, 196, 64)), (0.42, (255, 226, 140)), (0.58, (120, 214, 220))].into_iter().enumerate() {
                let (a, b) = (foot.0 + x - self.x, foot.1 + y - self.y - self.film.h * up);
                let r = (6.5 - k as f32) * self.s * (1.0 - age);
                spot(&mut m, a, b, r * 2.6, r, c, 0.34 * (1.0 - age));
            }
        }
        let ghosts: &[usize] = if self.ways.flies { &[] } else { &[3, 6] };
        for i in ghosts {
            if let Some((x, y, s, t)) = self.trail.len().checked_sub(*i).and_then(|i| self.trail.get(i)) {
                let (a, b) = place(*x, *y);
                self.film.draw(&mut m, *s, a, b, self.left, 0.26 * (1.0 - (now - t) as f32 / 320.0));
            }
        }
        if !matches!(self.doing, Doing::Held | Doing::Fall { .. } | Doing::Leap { .. }) {
            for (r, a) in [(0.33, 0.10), (0.27, 0.12), (0.20, 0.13)] {
                spot(&mut m, foot.0, foot.1 - 2.0 * self.s, self.film.w * r * self.ways.shade, 5.5 * self.s * r / 0.27, (0, 0, 0), a);
            }
        }
        for (x, y, t) in &self.puffs {
            let age = (now - t) as f32 / 620.0;
            for k in 0..7 {
                let k = k as f32 - 3.0;
                spot(&mut m, foot.0 + x - self.x + k * (9.0 + 13.0 * age) * self.s, foot.1 + y - self.y - (4.0 + (3.5 - k.abs()) * 5.0 * age) * self.s, (5.0 + 5.0 * age) * self.s, (4.0 + 4.0 * age) * self.s, (236, 226, 210), 0.42 * (1.0 - age));
            }
        }
        let (a, b) = place(self.x, self.y + sink);
        self.film.draw(&mut m, shot, a, b, self.left, 1.0);
        let whole = match self.doing {
            Doing::Power => self.ways.power as f32 / 1000.0,
            Doing::Act => ACT_SECS,
            _ => 0.0,
        };
        if whole > 0.0 {
            film::magic(&mut m, &self.id, foot, self.film.w / UNITS, (now - self.since) as f32 / 1000.0 / whole, whole, self.left);
        }
        if let Some((x, y)) = corner {
            cross(&mut m, foot.0 + x, foot.1 + y, 10.0 * self.s);
        }
        self.present(foot);
    }

    fn present(&self, foot: (f32, f32)) {
        let (w, h) = (self.canvas.width(), self.canvas.height());
        // SAFETY: the bitmap was made with exactly this size, four bytes a pixel.
        let out = unsafe { std::slice::from_raw_parts_mut(self.bits, (w * h * 4) as usize) };
        for (o, i) in out.chunks_exact_mut(4).zip(self.canvas.data().chunks_exact(4)) {
            (o[0], o[1], o[2], o[3]) = (i[2], i[1], i[0], i[3]);
        }
        let hide = if crate::dev_hidden() { 20_000 } else { 0 };
        let at = POINT { x: (self.x - foot.0).round() as i32 - hide, y: (self.y - foot.1).round() as i32 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        let _ = unsafe { UpdateLayeredWindow(self.hwnd, None, Some(&at), Some(&SIZE { cx: w as i32, cy: h as i32 }), self.dc, Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA) };
    }
}

/// From `a` towards `b`, by no more than `v`.
fn ease(a: f32, b: f32, v: f32) -> f32 {
    a + (b - a).clamp(-v, v)
}

/// The small cross that sends it away.
fn cross(m: &mut PixmapMut, x: f32, y: f32, r: f32) {
    spot(m, x, y, r * 1.18, r * 1.18, (60, 60, 66), 0.55);
    spot(m, x, y, r, r, (255, 255, 255), 1.0);
    let k = r * 0.36;
    let mut b = PathBuilder::new();
    b.move_to(x - k, y - k);
    b.line_to(x + k, y + k);
    b.move_to(x + k, y - k);
    b.line_to(x - k, y + k);
    let Some(p) = b.finish() else { return };
    let mut paint = Paint { anti_alias: true, ..Default::default() };
    paint.set_color_rgba8(50, 50, 56, 255);
    m.stroke_path(&p, &paint, &Stroke { width: r * 0.22, line_cap: LineCap::Round, ..Default::default() }, Transform::identity(), None);
}

fn beat() {
    let now = sense::now();
    let pace = with(|p| {
        p.live(now);
        p.show(now);
        if p.over {
            return None;
        }
        // Sitting on the taskbar needs far fewer looks round.
        Some(if p.still && p.doing != Doing::Held {
            200
        } else if p.doing == Doing::Sit && p.perch.is_none() && p.puffs.is_empty() { 66 } else { 33 })
    });
    match (pace, window()) {
        (Some(None), _) => crate::visit_over(),
        (Some(Some(ms)), Some(h)) => {
            unsafe { SetTimer(h, 1, ms, None) };
            crate::card::follow();
        }
        _ => {}
    }
}

pub extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TIMER => beat(),
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_SETCURSOR => {
                SetCursor(LoadCursorW(None, IDC_HAND).unwrap_or_default());
                return LRESULT(1);
            }
            WM_LBUTTONDOWN => {
                let p = sense::pointer();
                let at = ((lp.0 & 0xffff) as i16 as f32, (lp.0 >> 16 & 0xffff) as i16 as f32);
                if with(|d| d.on_cross(at)) == Some(true) {
                    crate::send_away();
                    return LRESULT(0);
                }
                with(|d| {
                    d.pressed = p;
                    d.grab = (d.x as i32 - p.0, d.y as i32 - p.1);
                });
                SetCapture(h);
            }
            WM_MOUSEMOVE => {
                let p = sense::pointer();
                let now = sense::now();
                with(|d| {
                    let far = (p.0 - d.pressed.0).abs().max((p.1 - d.pressed.1).abs());
                    if wp.0 & 1 != 0 && far > 6 && d.doing != Doing::Held {
                        (d.perch, d.goal, d.plan) = (None, None, None);
                        d.start(Doing::Held, now);
                    } else if wp.0 & 1 == 0 && d.doing == Doing::Sit && !d.still {
                        // Stroking: the pointer moves over it for a moment.
                        d.stroked += 1;
                        if d.stroked > 14 {
                            d.stroked = 0;
                            d.start(Doing::Happy, now);
                        }
                    }
                });
            }
            WM_LBUTTONUP => {
                // Letting go of the mouse drops it, see below.
                let held = with(|d| d.doing == Doing::Held) == Some(true);
                let _ = ReleaseCapture();
                let now = sense::now();
                with(|d| {
                    if held {
                        d.drop_down(now);
                    } else if d.host {
                        if !d.still && matches!(d.doing, Doing::Sit | Doing::Happy) {
                            d.start(Doing::Act, now);
                        }
                    } else if !d.leaving && matches!(d.doing, Doing::Sit | Doing::Walk { .. } | Doing::Happy) {
                        (d.goal, d.plan, d.stage) = (None, None, 2);
                        d.power(now);
                    }
                });
            }
            // Also when the computer is locked, or a menu opens, in the middle of a drag.
            WM_CAPTURECHANGED => {
                let now = sense::now();
                with(|d| d.drop_down(now));
            }
            WM_RBUTTONUP => crate::menu(crate::app(|a| a.window), None),
            WM_DESTROY => {
                if let Some(p) = PET.with(|p| p.borrow_mut().take()) {
                    let _ = DeleteDC(p.dc);
                    let _ = DeleteObject(p.bitmap);
                }
            }
            _ => return DefWindowProcW(h, msg, wp, lp),
        }
        LRESULT(0)
    }
}

/// For tests: what it is doing, where it stands, and a copy of its picture.
#[cfg(feature = "dev")]
pub fn canvas() -> Option<(Pixmap, i32, i32)> {
    with(|p| (p.canvas.clone(), (p.x - p.foot().0).round() as i32, (p.y - p.foot().1).round() as i32))
}
/// The window it is about to leap onto.
#[cfg(feature = "dev")]
pub fn goal() -> Option<HWND> {
    with(|p| p.goal.map(|g| g.0)).flatten()
}
#[cfg(feature = "dev")]
pub fn hosts() -> bool {
    with(|p| p.host) == Some(true)
}
#[cfg(feature = "dev")]
pub fn drag(x: f32, y: f32) {
    with(|p| (p.x, p.y, p.doing) = (x, y, Doing::Fall { speed: 0.0 }));
}
#[cfg(feature = "dev")]
pub fn peek() -> Option<(Doing, f32, f32, Pixmap)> {
    with(|p| (p.doing, p.x, p.y, p.canvas.clone()))
}
#[cfg(feature = "dev")]
pub fn poke(power: bool) -> bool {
    let now = sense::now();
    with(|p| {
        p.script = false;
        if power { p.power(now); true } else { p.look_for_a_window(now) }
    })
    .unwrap_or(false)
}
/// Where the cross is in its window.
#[cfg(feature = "dev")]
pub fn cross_at() -> Option<(i32, i32)> {
    with(|p| p.closable().then(|| ((p.foot().0 + p.cross().0) as i32, (p.foot().1 + p.cross().1) as i32))).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comes_from_a_side_without_another_screen() {
        for wish in [true, false] {
            assert_eq!([side(wish, (true, true)), side(wish, (false, false)), side(wish, (true, false)), side(wish, (false, true))], [wish, wish, true, false]);
        }
    }
}
