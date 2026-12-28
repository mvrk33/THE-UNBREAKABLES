//! The speech bubble of a break: the prompt, the guided break and the goodbye. The
//! character itself stands beside it, in the window of `pet`; the bubble follows it.
//! It appears without taking the keyboard focus from whatever the user is doing.
//!
//! Two windows: the cloud with its soft edges and its puffs is a picture that clicks go
//! through, and on top of it lies an ordinary window with real words and buttons, for the
//! keyboard and screen readers.

use crate::engine::{Answer, Kind};
use crate::paint::{self, Look};
use crate::pet::{self, Place};
use crate::story::Person;
use crate::{app, forms::heard, sense, story};
use tiny_skia::Pixmap;
use std::cell::RefCell;
use std::f32::consts::TAU;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::Win32::UI::Accessibility::NotifyWinEvent;
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const CLASS: PCWSTR = w!("UnbreakablesCard");
/// The inside of the cloud at 100%. Its height depends on what it says, up to TALLEST.
const W: f32 = 212.0;
const TALLEST: f32 = 184.0;
const GUIDE: f32 = 106.0;
const ROUND: f32 = 20.0;
/// Room round the bubble for its shade and its point.
const ROOM: f32 = 52.0;
/// From the inside of the cloud to the character, and to the edge of the screen. The
/// curls of the cloud reach into both.
const GAP: f32 = 35.0;
const MARGIN: f32 = paint::CURL + 5.0;
/// The clock ring: centre and radius, and the room for its digits.
const RING: (f32, f32, f32) = (38.0, GUIDE / 2.0, 28.0);
const CLOCK: (f32, f32) = (46.0, 22.0);
const HEADING: (f32, f32) = (W - 8.0, 23.0);
/// Room for the words, for those beside the clock, and for the small line at the end.
const WORDS: (f32, f32) = (W - 14.0, 60.0);
const BESIDE: (f32, f32) = (W - 82.0, 60.0);
const AFTER: (f32, f32) = (W - 8.0, 19.0);
/// A break closed sooner than this by something else was not a break: it is not written down.
const NO_BREAK: u64 = 10_000;
/// The second half of a double click comes within this time.
const TWICE: u64 = 400;
const YES: i32 = 1;
const NO: i32 = 2;
const LATER: i32 = 3;
/// A prompt nobody answers goes away by itself.
const PATIENCE: u64 = 90_000;
/// The pointer must rest this long before a paused countdown carries on.
const STILL: u64 = 1_500;
/// A goodbye goes after this long, even with the pointer on it.
const LONGEST: u64 = 25_000;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Offer,
    Guide,
    Bye,
}

/// Where the bubble is, and its point: where that starts on the edge and where it ends,
/// both seen from the corner of the bubble.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Seat {
    at: (i32, i32),
    point: Option<((f32, f32), (f32, f32))>,
}

struct Card {
    hwnd: HWND,
    /// The picture of the bubble behind it.
    back: HWND,
    seat: Option<Seat>,
    /// Without a character: the usable part of the screen.
    area: RECT,
    kind: Kind,
    mode: Mode,
    dpi: u32,
    look: Look,
    who: &'static Person,
    base: Pixmap,
    frame: Pixmap,
    /// How high the cloud is now, at 100%.
    high: f32,
    /// words, heading, clock or what comes next
    texts: [HWND; 3],
    buttons: [HWND; 3],
    fonts: Vec<HFONT>,
    /// Behind words.
    brush: HBRUSH,
    since: u64,
    total: f32,
    left_secs: f32,
    tick: u64,
    pointer: (i32, i32),
    rest_at: u64,
    paused: bool,
    line: usize,
    hush: u64,
    /// When it began to show what it shows now: the prompt, the break or the goodbye.
    began: u64,
    /// How long the goodbye stays up, when it opened, and whether the pointer has moved
    /// since: only then does resting on it keep it open.
    stay: u64,
    opened: u64,
    stirred: bool,
    /// How full the ring was when it was last drawn, in steps of half a pixel.
    seen_ring: i32,
}

impl Card {
    fn s(&self) -> f32 {
        self.dpi as f32 / 96.0
    }
    /// How far the window with the words lies inside the edge of the bubble, in pixels.
    fn inset(&self) -> i32 {
        (3.0 * self.s()).ceil() as i32
    }
}

thread_local!(static CARD: RefCell<Option<Card>> = const { RefCell::new(None) });

#[cfg(feature = "dev")]
thread_local!(pub static DRAWN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });

fn with<R>(f: impl FnOnce(&mut Card) -> R) -> Option<R> {
    CARD.with(|c| c.try_borrow_mut().ok()?.as_mut().map(f))
}

pub fn is_open() -> bool {
    CARD.with(|c| c.borrow().is_some())
}

#[cfg(feature = "dev")]
pub fn who() -> Option<&'static str> {
    with(|c| c.who.id.as_str())
}

#[cfg(feature = "dev")]
pub fn scale() -> f32 {
    with(|c| c.dpi).unwrap_or(96) as f32 / 96.0
}

pub fn window() -> Option<HWND> {
    with(|c| c.hwnd)
}

/// Where a bubble of this size goes: above the character, or else beside it, on the side
/// with more room. Never over the character, never beyond its screen. None if it fits
/// nowhere. Without a character it takes the bottom right corner.
fn seat(p: Option<&Place>, area: &RECT, (w, h): (f32, f32), s: f32) -> Option<Seat> {
    let (gap, edge) = (GAP * s, MARGIN * s);
    let (left, top, right, bottom) = (area.left as f32 + edge, area.top as f32 + edge, area.right as f32 - edge - w, area.bottom as f32 - edge - h);
    if right < left || bottom < top {
        return None;
    }
    let Some(p) = p else { return Some(Seat { at: (right as i32, bottom as i32), point: None }) };
    let corner = (ROUND + 14.0) * s;
    let y = p.body.1 - gap - h;
    if y >= top {
        // From the middle of its lower edge down to the head, or as near as that gets.
        let y = y.min(bottom);
        let x = (p.head.0 - w / 2.0).clamp(left, right).round();
        let y = y.round();
        let from = (p.head.0 - x).clamp(corner, w - corner);
        let long = (p.rest.1 - 4.0 * s - y - h).clamp(gap * 0.8, (ROOM - 6.0) * s);
        let to = (p.head.0 - x).clamp(from - 24.0 * s, from + 24.0 * s);
        return Some(Seat { at: (x as i32, y as i32), point: Some(((from, h), (to, h + long))) });
    }
    let (on_left, on_right) = (p.body.0 - gap - w, p.body.2 + gap);
    let fits = (on_left >= left, on_right <= right);
    let go_left = match fits {
        (true, true) => p.body.0 - area.left as f32 > area.right as f32 - p.body.2,
        (l, r) if l || r => l,
        _ => return None,
    };
    let x = if go_left { on_left } else { on_right }.round();
    let y = (p.body.3 - h).clamp(top, bottom).round();
    let from = (p.head.1 - y).clamp(corner, h - corner);
    let to = (p.head.1 - y).clamp(from - 24.0 * s, from + 24.0 * s);
    let away = if go_left { p.rest.0 - x - w } else { x - p.rest.2 };
    let long = (away - 4.0 * s).clamp(gap * 0.8, (ROOM - 6.0) * s);
    let point = if go_left { ((w, from), (w + long, to)) } else { ((0.0, from), (-long, to)) };
    Some(Seat { at: (x as i32, y as i32), point: Some(point) })
}

/// The largest scale at which every form of the bubble finds a place.
fn fitting(p: Option<&Place>, area: &RECT, wish: u32) -> u32 {
    let mut dpi = wish;
    while dpi > 60 {
        let s = dpi as f32 / 96.0;
        if seat(p, area, (W * s, TALLEST * s), s).is_some() {
            break;
        }
        dpi -= 4;
    }
    dpi
}

/// Opens the bubble with whoever's turn it is.
pub fn show(kind: Kind, mode: Mode) -> bool {
    let (who, before) = app(|a| {
        let t = a.turns[kind as usize];
        a.turns[kind as usize] += 1;
        story::next(&a.store.settings.cast, kind, t)
    });
    show_with(kind, mode, who, before)
}

/// Opens the bubble with this character, who has come `before` times and has a new line each
/// time. Returns false if Windows would not give us a window.
pub fn show_with(kind: Kind, mode: Mode, who: &'static Person, before: usize) -> bool {
    shut();
    let (secs, walks) = app(|a| (a.store.settings.rules[kind as usize].secs, a.store.settings.desktop));
    let moves = crate::may_move();
    // One that has no pictures yet only speaks.
    pet::host(&who.id, walks && moves, !moves);
    let spot = pet::place();
    let (px, py) = sense::pointer();
    let (area, wish) = spot.map_or_else(|| pet::screen(px, py), |p| (p.area, (p.s * 96.0).round() as u32));
    let dpi = fitting(spot.as_ref(), &area, wish);
    let look = Look::of(who);
    let words = &who.offer[before % who.offer.len()];
    let title = paint::wide(&format!("{}: {}", who.name, heading(kind, secs)));
    let (hwnd, back) = unsafe {
        let quiet = WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
        let back = CreateWindowExW(quiet | WS_EX_LAYERED | WS_EX_TRANSPARENT, w!("STATIC"), None, WS_POPUP, -9000, 0, 10, 10, None, None, crate::instance(), None);
        let front = CreateWindowExW(quiet | WS_EX_CONTROLPARENT, CLASS, PCWSTR(title.as_ptr()), WS_POPUP | WS_CLIPCHILDREN, -9000, 0, 10, 10, None, None, crate::instance(), None);
        match (front, back) {
            (Ok(f), Ok(b)) => (f, b),
            (f, b) => {
                f.into_iter().chain(b).for_each(|h| {
                    let _ = DestroyWindow(h);
                });
                pet::leave();
                return false;
            }
        }
    };
    let fonts = vec![paint::font(14.0, 600, dpi), paint::headline(16.0, dpi), paint::headline(15.0, dpi), paint::headline(16.0, dpi), paint::font(12.5, 400, dpi)];
    let child = |class: PCWSTR, text: &str, style: u32, id: i32, f: HFONT| unsafe {
        let t = paint::wide(text);
        let h = CreateWindowExW(Default::default(), class, PCWSTR(t.as_ptr()), WINDOW_STYLE(WS_CHILD.0 | style), 0, 0, 10, 10, hwnd, HMENU(id as _), crate::instance(), None).unwrap_or_default();
        SendMessageW(h, WM_SETFONT, WPARAM(f.0 as _), LPARAM(0));
        h
    };
    const CENTER: u32 = 1 | 0x80; // centred, no ampersand shortcuts
    let texts = [child(w!("STATIC"), words, CENTER, 12, fonts[0]), child(w!("STATIC"), &brief(kind, secs), CENTER, 13, fonts[1]), child(w!("STATIC"), "", CENTER, 14, fonts[3])];
    let owner = BS_OWNERDRAW as u32 | WS_TABSTOP.0;
    let buttons = [child(w!("BUTTON"), if kind == Kind::Water { "I drank" } else { "Let's go" }, owner, YES, fonts[2]), child(w!("BUTTON"), "In 5 min", owner, LATER, fonts[2]), child(w!("BUTTON"), "Can't now", owner, NO, fonts[2])];
    let now = sense::now();
    let empty = || Pixmap::new(1, 1).expect("one pixel");
    let card = Card {
        hwnd,
        back,
        seat: None,
        area,
        kind,
        mode: Mode::Offer,
        dpi,
        look,
        who,
        high: TALLEST,
        base: empty(),
        frame: empty(),
        texts,
        buttons,
        fonts,
        brush: unsafe { CreateSolidBrush(paint::gdi(look.paper)) },
        since: now,
        total: secs.max(1) as f32,
        left_secs: secs.max(1) as f32,
        tick: now,
        pointer: sense::pointer(),
        rest_at: 0,
        paused: false,
        line: usize::MAX,
        hush: 0,
        began: 0,
        stay: 0,
        opened: now,
        stirred: false,
        seen_ring: -1,
    };
    CARD.with(|c| *c.borrow_mut() = Some(card));
    texts[..2].iter().for_each(|t| crate::forms::read_out(*t, true));
    layout();
    if mode == Mode::Guide {
        yes();
    } else {
        speak(words);
    }
    unsafe {
        let _ = ShowWindow(back, SW_SHOWNOACTIVATE);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = SetTimer(hwnd, 1, 100, None);
        // Lets a screen reader mention the prompt without moving the focus.
        NotifyWinEvent(EVENT_SYSTEM_ALERT, hwnd, 0, 0);
    }
    if mode == Mode::Offer {
        texts[..2].iter().for_each(|t| heard(*t));
    }
    true
}

/// The plain instruction, always with the length the user has chosen.
pub fn heading(k: Kind, secs: u32) -> String {
    let long = if secs % 60 == 0 { format!("{}-minute", secs / 60) } else { format!("{secs}-second") };
    match k {
        Kind::Eyes => format!("Look far away for {}", spoken(secs)),
        Kind::Walk => format!("Take a {long} walk"),
        Kind::Water => "Time for some water".into(),
        Kind::Stretch => format!("Stretch for {}", spoken(secs)),
    }
}

/// The same in a few words, for the bubble.
fn brief(k: Kind, secs: u32) -> String {
    match k {
        Kind::Eyes => format!("Look far away: {}", spoken(secs)),
        Kind::Walk if secs % 60 == 0 => format!("A {}-minute walk", secs / 60),
        Kind::Walk => format!("A {secs}-second walk"),
        Kind::Water => "Time for some water".into(),
        Kind::Stretch => format!("Stretch for {}", spoken(secs)),
    }
}

pub fn spoken_minutes(n: u32) -> String {
    spoken(n * 60)
}

fn spoken(secs: u32) -> String {
    match (secs % 60, secs / 60) {
        (0, 1) => "1 minute".into(),
        (0, m) => format!("{m} minutes"),
        _ => format!("{secs} seconds"),
    }
}

/// The character has moved; the bubble goes with it.
pub fn follow() {
    arrange(false);
}

/// Puts the bubble beside its character. `anew` draws it again too.
fn arrange(anew: bool) {
    if !is_open() {
        return;
    }
    let place = pet::place();
    let Some((moved, redrawn, hwnd, back, inset, size)) = with(|c| {
        let s = c.s();
        let (w, h) = ((W * s).round(), (c.high * s).round());
        let area = place.map_or(c.area, |p| p.area);
        // Dragged to a corner where it fits nowhere: it keeps its place.
        let Some(seat) = seat(place.as_ref(), &area, (w, h), s).or(c.seat) else { return Default::default() };
        let old = c.seat.replace(seat);
        let redrawn = (anew || old.map(|o| o.point) != Some(seat.point)).then(|| {
            let (r, i) = ((ROOM * s).ceil(), c.inset());
            let mut m = Pixmap::new((w + 2.0 * r) as u32, (h + 2.0 * r) as u32)?;
            let shift = |(x, y): (f32, f32)| (x + r, y + r);
            paint::speech(&mut m.as_mut(), (r, r, w, h), seat.point.map(|(a, b)| (shift(a), shift(b))), s, &c.look);
            if anew {
                let (a, b) = (w as u32 - 2 * i as u32, h as u32 - 2 * i as u32);
                c.base = Pixmap::new(a, b)?;
                paint::fill(&mut c.base, c.look.paper);
                c.frame = Pixmap::new(a, b)?;
                c.seen_ring = -1;
            }
            Some(m)
        });
        (Some(seat.at).filter(|a| anew || old.map(|o| o.at) != Some(*a)), redrawn.flatten(), c.hwnd, c.back, c.inset(), (w as i32, h as i32, (ROUND * s) as i32, (ROOM * s).ceil() as i32))
    }) else {
        return;
    };
    if moved.is_none() && redrawn.is_none() {
        return;
    }
    let Some((x, y)) = with(|c| c.seat.map(|s| s.at)).flatten() else { return };
    let x = if crate::dev_hidden() { x - 20_000 } else { x };
    let (w, h, round, room) = size;
    unsafe {
        if anew {
            // Rounded a little inside the drawn edge, where both have the same colour.
            let r = 2 * (round - inset).max(1);
            let _ = SetWindowRgn(hwnd, CreateRoundRectRgn(0, 0, w - 2 * inset + 1, h - 2 * inset + 1, r, r), true);
        }
        match redrawn {
            Some(m) => paint::layer(back, &m, x - room, y - room),
            None => {
                let _ = SetWindowPos(back, None, x - room, y - room, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER);
            }
        }
        let _ = SetWindowPos(hwnd, None, x + inset, y + inset, w - 2 * inset, h - 2 * inset, SWP_NOACTIVATE | SWP_NOZORDER);
    }
}

/// Puts every control where the current mode wants it, and draws the bubble.
fn layout() {
    let Some((mode, dpi, inset, texts, buttons, hwnd, fonts, paused)) = with(|c| (c.mode, c.dpi, c.inset(), c.texts, c.buttons, c.hwnd, (c.fonts[0], c.fonts[1], c.fonts[3], c.fonts[4]), c.paused)) else { return };
    let px = |v: f32| (v * dpi as f32 / 96.0) as i32;
    let put = |h: HWND, r: Option<(f32, f32, f32, f32)>| unsafe {
        match r {
            Some((x, y, w, hh)) => {
                let _ = SetWindowPos(h, None, px(x) - inset, px(y) - inset, px(w), px(hh), SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOCOPYBITS);
            }
            None => {
                let _ = ShowWindow(h, SW_HIDE);
            }
        }
    };
    let tall = |h: HWND, font: HFONT, w: f32| paint::tall(&paint::text_of(h), font, px(w)) as f32 * 96.0 / dpi as f32 + 1.0;
    let guide = mode == Mode::Guide;
    unsafe {
        // Beside the clock the words start at the left; elsewhere they are centred.
        for (t, f) in [(texts[0], fonts.0), (texts[1], if guide { fonts.0 } else { fonts.1 })] {
            let style = GetWindowLongW(t, GWL_STYLE);
            SetWindowLongW(t, GWL_STYLE, if guide { style & !1 } else { style | 1 });
            SendMessageW(t, WM_SETFONT, WPARAM(f.0 as _), LPARAM(1));
        }
        SendMessageW(texts[2], WM_SETFONT, WPARAM(if guide { fonts.2 } else { fonts.3 }.0 as _), LPARAM(1));
    }
    let high = if guide {
        // The words, or why the clock stands still.
        let (now, other) = if paused { (texts[1], texts[0]) } else { (texts[0], texts[1]) };
        let t = tall(now, fonts.0, BESIDE.0);
        put(other, None);
        put(now, Some((76.0, 6.0 + (BESIDE.1 - t) / 2.0, BESIDE.0, t)));
        put(texts[2], Some((RING.0 - CLOCK.0 / 2.0, RING.1 - 12.0, CLOCK.0, CLOCK.1)));
        put(buttons[0], None);
        put(buttons[1], None);
        put(buttons[2], Some((71.0, 66.0, 112.0, 36.0)));
        paint::set_text(buttons[2], "Finish early");
        GUIDE
    } else {
        let t = tall(texts[0], fonts.0, WORDS.0);
        // As narrow as they can be without another line, so that no word is left alone.
        let mut w = WORDS.0;
        while w > 90.0 && tall(texts[0], fonts.0, w - 4.0) <= t {
            w -= 4.0;
        }
        put(texts[0], Some(((W - w) / 2.0, 9.0, w, t)));
        let mut y = 9.0 + t + 3.0;
        put(texts[1], Some((4.0, y, HEADING.0, HEADING.1)));
        y += HEADING.1;
        let next = mode == Mode::Bye && !paint::text_of(texts[2]).is_empty();
        put(texts[2], next.then_some((4.0, y, AFTER.0, AFTER.1)));
        y += if next { AFTER.1 + 2.0 } else { 2.0 };
        if mode == Mode::Offer {
            // One clear next step, and two equal ways to say "not now".
            put(buttons[0], Some((4.0, y, W - 8.0, 43.0)));
            put(buttons[1], Some((4.0, y + 42.0, 101.0, 38.0)));
            put(buttons[2], Some((107.0, y + 42.0, 101.0, 38.0)));
            y + 83.0
        } else {
            put(buttons[0], None);
            put(buttons[1], None);
            put(buttons[2], Some(((W - 100.0) / 2.0, y, 100.0, 38.0)));
            paint::set_text(buttons[2], "Close");
            y + 41.0
        }
    };
    with(|c| c.high = high);
    arrange(true);
    // The words have changed and moved: all of it is drawn afresh and at once, or pieces of
    // the old words would stay on the screen.
    unsafe {
        let _ = RedrawWindow(hwnd, None, None, RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW);
    }
}

/// The character says it: about as long as it takes to read out.
fn speak(text: &str) {
    pet::talk(text.len() as u64 * 45);
}

/// Changes the words in the bubble.
fn say(text: &str) {
    if let Some(h) = with(|c| c.texts[0]) {
        paint::set_text(h, text);
        speak(text);
    }
}

/// "Let's go", or "I drank".
fn yes() {
    let Some(kind) = with(|c| c.kind) else { return };
    if kind == Kind::Water {
        return finish("done");
    }
    app(|a| a.engine.start(kind));
    let had = has_focus();
    with(|c| {
        c.mode = Mode::Guide;
        c.tick = sense::now();
        c.pointer = sense::pointer();
        // Time to let go of the mouse after clicking.
        c.hush = c.tick + 1500;
        c.began = c.tick;
        c.line = 0;
    });
    // The clock is there before the bubble is drawn, which leaves room for it.
    clock();
    say(&story::guide(kind)[0]);
    pet::act();
    // During the eyes break the character looks into the distance too.
    pet::gaze(kind == Kind::Eyes);
    layout();
    step();
    refocus(had);
    if let Some(t) = with(|c| c.texts[0]) {
        heard(t);
    }
}

fn finish(how: &str) {
    let Some((kind, who, turn)) = with(|c| (c.kind, c.who, c.since as usize)) else { return };
    let (chime, next) = app(|a| {
        a.engine.answer(kind, Answer::Done, sense::now());
        a.record(kind, how);
        (a.store.settings.chime, a.engine.next(&a.store.settings.rules))
    });
    // Not into a call that has begun meanwhile.
    if chime && !sense::in_call() && !sense::presenting() {
        ring();
    }
    let head = match (kind, how) {
        (Kind::Water, _) => "One drink, written down",
        (_, "done") => "Break done",
        _ => "That counts too",
    };
    bye(&who.done[turn % who.done.len()], head, &next.map_or(String::new(), after), true);
}

fn decline(a: Answer) {
    let Some((kind, who)) = with(|c| (c.kind, c.who)) else { return };
    app(|x| x.engine.answer(kind, a, sense::now()));
    match a {
        Answer::Later => bye(&who.later, "Back in 5 minutes", "", false),
        _ => bye(&who.no, "That's fine", "", false),
    }
}

/// "Next: walk, in about 25 min"
fn after((k, minutes): (Kind, u32)) -> String {
    let what = ["eyes", "walk", "water", "stretch"][k as usize];
    match minutes {
        0 => format!("Next: {what}, soon"),
        n => format!("Next: {what}, in about {n} min"),
    }
}

fn bye(words: &str, head: &str, next: &str, proud: bool) {
    let had = has_focus();
    let Some(texts) = with(|c| {
        c.mode = Mode::Bye;
        c.since = sense::now();
        (c.opened, c.pointer, c.stirred) = (c.since, sense::pointer(), false);
        c.began = c.since;
        c.stay = if proud { 9_000 } else { 6_000 };
        c.texts
    }) else {
        return;
    };
    pet::gaze(false);
    if proud {
        pet::cheer();
    }
    say(words);
    paint::set_text(texts[1], head);
    paint::set_text(texts[2], next);
    if let Some((h, who)) = with(|c| (c.hwnd, c.who)) {
        paint::set_text(h, &format!("{}: {head}", who.name));
    }
    layout();
    refocus(had);
    texts[..2].iter().for_each(|t| heard(*t));
}

pub fn ring() {
    use std::sync::LazyLock;
    static WAV: LazyLock<Vec<u8>> = LazyLock::new(paint::chime_wav);
    let _ = unsafe { PlaySoundW(PCWSTR(WAV.as_ptr() as _), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT) };
}

fn has_focus() -> bool {
    window().is_some_and(|h| unsafe { GetForegroundWindow() } == h)
}

/// Keeps the keyboard where it was, but only if the user had already come to the card.
fn refocus(had: bool) {
    if had {
        focus();
    }
}

/// Called when the user chooses "Answer the break prompt" in the tray menu.
pub fn focus() {
    let Some((hwnd, b)) = with(|c| (c.hwnd, if c.mode == Mode::Offer { c.buttons[0] } else { c.buttons[2] })) else { return };
    unsafe {
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(b);
    }
}

/// Only the bubble goes.
pub fn shut() {
    if let Some(h) = window() {
        let _ = unsafe { DestroyWindow(h) };
    }
}

/// Bubble and character are gone at once.
pub fn close() {
    shut();
    pet::leave();
}

/// The bubble closes and the character goes its way.
fn part() {
    shut();
    pet::off();
}

/// Someone sent the character away: that is an answer too.
pub fn dismiss() {
    match with(|c| c.mode) {
        Some(Mode::Offer) => decline(Answer::No),
        Some(Mode::Guide) => finish("ended early"),
        Some(Mode::Bye) => part(),
        None => {}
    }
}

/// The same break with the same character is already on: another click changes nothing.
pub fn is_on(kind: Kind, who: Option<&Person>) -> bool {
    let mode = if kind == Kind::Water { Mode::Offer } else { Mode::Guide };
    with(|c| c.kind == kind && c.mode == mode && who.map_or(true, |w| w.id == c.who.id)) == Some(true)
}

/// A goodbye does not stay for a call or a full screen. The break itself is over. After a
/// break taken in the middle of a call there is still a moment to read it.
pub fn cut_short() {
    if with(|c| c.mode == Mode::Bye && sense::now() - c.opened > 3_000) == Some(true) {
        close();
    }
}

/// Close from outside: a call began or the user walked away. Guided breaks stay.
pub fn withdraw() {
    if with(|c| c.mode == Mode::Offer) == Some(true) {
        close();
    }
}

/// Writes the time that is left.
fn clock() {
    if let Some((h, left)) = with(|c| (c.texts[2], c.left_secs.max(0.0).ceil() as u32)) {
        paint::set_text(h, &format!("{}:{:02}", left / 60, left % 60));
    }
}

enum Next {
    Nothing,
    Close,
    GiveUp,
    Done,
    /// The next line of a guided break, and whether the character shows its power.
    Guide(String, bool),
}

fn step() {
    let now = sense::now();
    let at = sense::pointer();
    let Some((next, head, hwnd, texts)) = with(|c| {
        let mut next = Next::Nothing;
        let mut head = None;
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(c.hwnd, &mut r) };
        let over = at.0 >= r.left && at.0 < r.right && at.1 >= r.top && at.1 < r.bottom;
        let front = unsafe { GetForegroundWindow() } == c.hwnd;
        match c.mode {
            Mode::Offer => {
                c.stirred |= (at.0 - c.pointer.0).abs().max((at.1 - c.pointer.1).abs()) > 3;
                // Someone is about to answer: it does not go from under their hand.
                if (front || over && c.stirred) && sense::idle() < 60_000 {
                    c.since = c.since.max(now.saturating_sub(PATIENCE - 15_000));
                } else if now - c.since > PATIENCE {
                    next = Next::GiveUp;
                }
            }
            Mode::Bye => {
                let stay = c.stay;
                c.stirred |= (at.0 - c.pointer.0).abs().max((at.1 - c.pointer.1).abs()) > 3;
                let read = over && c.stirred && now - c.opened < LONGEST;
                if read || front {
                    c.since = c.since.max(now.saturating_sub(stay - 3_000));
                } else if now - c.since > stay {
                    next = Next::Close;
                }
            }
            Mode::Guide => {
                let far = (at.0 - c.pointer.0).abs().max((at.1 - c.pointer.1).abs()) > 3;
                if far {
                    c.pointer = at;
                    if now > c.hush {
                        c.rest_at = now + STILL;
                    }
                }
                let paused = now < c.rest_at;
                if !paused {
                    c.left_secs -= (now - c.tick) as f32 / 1000.0;
                }
                c.tick = now;
                if paused != c.paused {
                    c.paused = paused;
                    head = Some(if paused { "Paused until the mouse is still".to_string() } else { brief(c.kind, c.total as u32) });
                }
                if c.left_secs <= 0.0 {
                    next = Next::Done;
                } else {
                    let guide = story::guide(c.kind);
                    let i = (((1.0 - c.left_secs / c.total) * guide.len() as f32) as usize).min(guide.len() - 1);
                    if i > c.line && !paused {
                        c.line = i;
                        next = Next::Guide(guide[i].clone(), i % 2 == 0);
                    }
                }
            }
        }
        (next, head, c.hwnd, c.texts)
    }) else {
        return;
    };
    if with(|c| c.mode == Mode::Guide) == Some(true) {
        clock();
    }
    if let Some(t) = head {
        paint::set_text(texts[1], &t);
        layout();
        heard(texts[1]);
    }
    match next {
        Next::Nothing => {}
        Next::Close => return part(),
        Next::GiveUp => {
            if let Some(k) = with(|c| c.kind) {
                // Who has just left has not seen it: it stays due.
                let unseen = sense::idle() >= 60_000;
                app(|a| if unseen { a.engine.missed(now) } else { a.engine.answer(k, Answer::No, now) });
            }
            return part();
        }
        Next::Done => return finish("done"),
        Next::Guide(t, power) => {
            say(&t);
            if let Some(h) = with(|c| c.texts[0]) {
                heard(h);
            }
            if power {
                pet::act();
            }
            layout();
        }
    }
    // Only the ring is ever drawn again, and only when it has changed.
    let rows = with(|c| {
        let s = c.s();
        let ring = (c.left_secs / c.total * RING.2 * s * TAU * 2.0) as i32;
        if c.mode != Mode::Guide || ring == c.seen_ring {
            return None;
        }
        c.seen_ring = ring;
        let (i, r) = (c.inset() as f32, RING.2 + 6.0);
        Some(RECT { left: 0, top: ((RING.1 - r) * s - i) as i32, right: ((RING.0 + r) * s - i) as i32, bottom: ((RING.1 + r) * s - i).ceil() as i32 })
    });
    if let Some(r) = rows.flatten() {
        let _ = unsafe { InvalidateRect(hwnd, Some(&r), false) };
    }
}

/// Draws the part of the bubble that Windows asks for.
fn draw(dc: HDC, part: &RECT) {
    #[cfg(feature = "dev")]
    DRAWN.set(DRAWN.get() + 1);
    with(|c| {
        let s = c.s();
        let (top, end) = (part.top.max(0) as u32, (part.bottom.max(0) as u32).min(c.frame.height()));
        if top >= end {
            return;
        }
        let line = c.frame.width() as usize * 4;
        let rows = top as usize * line..end as usize * line;
        c.frame.data_mut()[rows.clone()].copy_from_slice(&c.base.data()[rows]);
        if c.mode == Mode::Guide {
            let (look, i) = (c.look, c.inset() as f32);
            let (track, full) = if look.contrast { (look.paper, look.ink) } else if c.paused { (paint::PAGE, paint::GOLD) } else { (paint::PAGE, paint::ACCENT) };
            paint::ring(&mut c.frame.as_mut(), RING.0 * s - i, RING.1 * s - i, RING.2 * s, 5.5 * s, c.left_secs / c.total, track, full);
        }
        paint::blit_rows(dc, &c.frame, top, end, 0);
    });
}

/// The bubble as it was drawn last, and where it is: for pictures of all of it.
#[cfg(feature = "dev")]
pub fn picture() -> Option<(Pixmap, (i32, i32), HWND, i32)> {
    with(|c| {
        let s = c.s();
        let (w, h) = (c.base.width() as f32 + 2.0 * c.inset() as f32, c.base.height() as f32 + 2.0 * c.inset() as f32);
        let r = (ROOM * s).ceil();
        let seat = c.seat?;
        let mut m = Pixmap::new((w + 2.0 * r) as u32, (h + 2.0 * r) as u32)?;
        paint::speech(&mut m.as_mut(), (r, r, w, h), seat.point.map(|(a, b)| ((a.0 + r, a.1 + r), (b.0 + r, b.1 + r))), s, &c.look);
        Some((m, (seat.at.0 - r as i32, seat.at.1 - r as i32), c.hwnd, r as i32 + c.inset()))
    })
    .flatten()
}

pub extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                draw(dc, &ps.rcPaint);
                let _ = EndPaint(h, &ps);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            // Other colours, or high contrast on or off.
            WM_SYSCOLORCHANGE | WM_THEMECHANGED | WM_SETTINGCHANGE => {
                if msg != WM_SETTINGCHANGE || wp.0 as u32 == SPI_SETHIGHCONTRAST.0 {
                    let old = with(|c| {
                        c.look = Look::of(c.who);
                        std::mem::replace(&mut c.brush, CreateSolidBrush(paint::gdi(c.look.paper)))
                    });
                    if let Some(b) = old {
                        let _ = DeleteObject(b);
                        layout();
                    }
                }
                DefWindowProcW(h, msg, wp, lp)
            }
            DM_GETDEFID => crate::enter_presses(),
            WM_MOUSEACTIVATE if GetForegroundWindow() != h => LRESULT(MA_NOACTIVATE as isize),
            WM_TIMER => {
                step();
                LRESULT(0)
            }
            WM_COMMAND => {
                // The second half of a double click finds other buttons in the same place.
                let mode = with(|c| c.mode).filter(|_| (wp.0 >> 16) as u32 == BN_CLICKED && with(|c| sense::now() - c.began > TWICE) == Some(true));
                match (mode, (wp.0 & 0xffff) as i32) {
                    (Some(Mode::Offer), YES) => yes(),
                    (Some(Mode::Offer), LATER) => decline(Answer::Later),
                    (Some(Mode::Offer), NO) => decline(Answer::No),
                    (Some(Mode::Guide), YES | NO) => finish("ended early"),
                    (Some(Mode::Bye), YES | NO) => part(),
                    _ => {}
                }
                LRESULT(0)
            }
            WM_CTLCOLORSTATIC => {
                let dc = HDC(wp.0 as _);
                with(|c| {
                    SetBkColor(dc, paint::gdi(c.look.paper));
                    SetTextColor(dc, paint::gdi(c.look.ink));
                    LRESULT(c.brush.0 as isize)
                })
                .unwrap_or_else(|| DefWindowProcW(h, msg, wp, lp))
            }
            WM_DRAWITEM => {
                let d = &*(lp.0 as *const DRAWITEMSTRUCT);
                // Ending a break early is possible, but it is not what the bubble suggests.
                if let Some((look, dpi, only)) = with(|c| (c.look, c.dpi, c.mode == Mode::Bye)) {
                    paint::button(d, &Look { text: look.ink, ..look }, look.paper, d.CtlID as i32 == YES || only, dpi);
                }
                LRESULT(1)
            }
            // Alt+F4, or closed by Windows. The app must know, or it would wait for an answer for ever.
            WM_CLOSE => {
                if let Some((Mode::Offer, k)) = with(|c| (c.mode, c.kind)) {
                    app(|a| a.engine.answer(k, Answer::No, sense::now()));
                }
                part();
                LRESULT(0)
            }
            WM_DESTROY => {
                if let Some(c) = CARD.with(|c| c.borrow_mut().take()) {
                    if c.mode == Mode::Guide {
                        // Closed from outside in the middle of a break: it still happened,
                        // unless it had only just begun.
                        let now = sense::now();
                        app(|a| {
                            if now - c.began >= NO_BREAK.min((c.total * 500.0) as u64) {
                                a.engine.answer(c.kind, Answer::Done, now);
                                a.record(c.kind, "ended early");
                            } else {
                                a.engine.answer(c.kind, Answer::No, now);
                            }
                        });
                    }
                    c.texts[..2].iter().for_each(|t| crate::forms::read_out(*t, false));
                    for f in c.fonts {
                        let _ = DeleteObject(f);
                    }
                    let _ = DeleteObject(c.brush);
                    let _ = DestroyWindow(c.back);
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(h, msg, wp, lp),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every line the bubble can show, measured at five Windows scale settings and at the
    /// smaller ones it shrinks to on small screens.
    #[test]
    fn all_words_fit() {
        for dpi in [72, 84, 96, 120, 144, 168, 192] {
            let px = |v: f32| (v * dpi as f32 / 96.0) as i32;
            let (words, small) = (paint::font(14.0, 600, dpi), paint::font(12.5, 400, dpi));
            let fits = |t: &str, f, room: (f32, f32)| {
                let h = paint::tall(t, f, px(room.0));
                assert!(h <= px(room.1), "at {dpi} dpi this needs {h} of {} pixels: {t}", px(room.1));
            };
            for k in crate::engine::KINDS {
                for p in story::team("both", k) {
                    for t in p.offer.iter().chain(&p.done).chain([&p.later, &p.no]) {
                        fits(t, words, WORDS);
                    }
                }
                for t in story::guide(k) {
                    fits(t, words, BESIDE);
                }
                fits(&after((k, 600)), small, AFTER);
            }
            let head = paint::headline(16.0, dpi);
            for k in crate::engine::KINDS {
                for secs in [5, 40, 90, 300, 995, 3600] {
                    fits(&brief(k, secs), head, HEADING);
                }
            }
            for t in ["60:00", "48:48", "0:20"] {
                fits(t, paint::headline(16.0, dpi), CLOCK);
            }
            for t in ["Back in 5 minutes", "That's fine", "One drink, written down", "That counts too"] {
                fits(t, head, HEADING);
            }
            fits("Paused until the mouse is still", words, BESIDE);
        }
    }

    /// A character of ordinary size that stands at `x` on the floor of this screen.
    fn standing(x: f32, floor: f32, area: RECT, s: f32) -> Place {
        Place { head: (x + 40.0 * s, floor - 145.0 * s), rest: (x - 80.0 * s, floor - 195.0 * s, x + 85.0 * s, floor + 3.0 * s), body: (x - 105.0 * s, floor - 220.0 * s, x + 110.0 * s, floor + 3.0 * s), area, s }
    }

    #[test]
    fn the_bubble_finds_its_place() {
        let mut besides = 0;
        // Ordinary screens, one to the left of the first, and small ones; 100% to 200%.
        for (l, t, r, b) in [(0, 0, 1920, 1152), (-1280, 100, 0, 1084), (0, 0, 1366, 728), (0, 0, 1280, 680), (0, 0, 1024, 560)] {
            let area = RECT { left: l, top: t, right: r, bottom: b };
            for wish in [96, 120, 144, 168, 192] {
                let s = wish as f32 / 96.0;
                for i in 0..=20 {
                    let x = l as f32 + 95.0 * s + (r as f32 - l as f32 - 190.0 * s) * i as f32 / 20.0;
                    // On the taskbar, or on the edge of a window.
                    for floor in [b as f32, b as f32 - 220.0] {
                        if floor - 220.0 * s < t as f32 {
                            continue;
                        }
                        let p = standing(x, floor, area, s);
                        let dpi = fitting(Some(&p), &area, wish);
                        let s = dpi as f32 / 96.0;
                        let mut spots = vec![];
                        for h in [TALLEST, GUIDE, 90.0, 130.0] {
                            let size = (W * s, h * s);
                            let e = format!("{area:?} at {wish}, drawn at {dpi}, x {x}, floor {floor}, high {h}");
                            let Some(q) = seat(Some(&p), &area, size, s) else { panic!("no place: {e}") };
                            let (x0, y0) = (q.at.0 as f32, q.at.1 as f32);
                            assert!(x0 >= l as f32 && y0 >= t as f32 && x0 + size.0 <= r as f32 && y0 + size.1 <= b as f32, "beyond the screen: {e}");
                            let apart = x0 + size.0 <= p.body.0 || x0 >= p.body.2 || y0 + size.1 <= p.body.1 || y0 >= p.body.3;
                            assert!(apart, "covers the character: {e}");
                            // The point starts on the edge and ends outside, inside the drawn picture.
                            let (from, to) = q.point.unwrap();
                            let on_edge = from.0 == 0.0 || from.0 == size.0 || from.1 == size.1;
                            let out = (-to.0).max(to.0 - size.0).max(to.1 - size.1);
                            assert!(on_edge && out > 0.0 && out <= ROOM * s, "the point is wrong, {q:?}: {e}");
                            spots.push(q);
                            besides += (from.1 != size.1) as u32;
                        }
                        if wish == 96 {
                            assert_eq!(dpi, 96, "shrunk without need at {x}");
                        }
                    }
                }
            }
        }
        assert!(besides > 0, "it was never beside the character");
    }

    #[test]
    fn beside_the_character_it_takes_the_roomier_side() {
        let area = RECT { left: 0, top: 0, right: 1366, bottom: 340 };
        for (x, left) in [(300.0, false), (1000.0, true)] {
            let q = seat(Some(&standing(x, 340.0, area, 1.0)), &area, (W, 180.0), 1.0).unwrap();
            assert_eq!((q.at.0 as f32) < x, left);
            // The point is on the side of the character.
            assert_eq!(q.point.unwrap().0 .0, if left { W } else { 0.0 });
        }
        // Without a character: bottom right, without a point.
        let q = seat(None, &area, (W, 180.0), 1.0).unwrap();
        assert_eq!((q.at, q.point), ((1366 - MARGIN as i32 - W as i32, 340 - MARGIN as i32 - 180), None));
    }

    #[test]
    fn headings_follow_the_settings() {
        assert_eq!(heading(Kind::Eyes, 20), "Look far away for 20 seconds");
        assert_eq!(heading(Kind::Walk, 300), "Take a 5-minute walk");
        assert_eq!(heading(Kind::Stretch, 40), "Stretch for 40 seconds");
        assert_eq!(heading(Kind::Walk, 90), "Take a 90-second walk");
        assert_eq!(heading(Kind::Eyes, 60), "Look far away for 1 minute");
        assert_eq!(heading(Kind::Stretch, 120), "Stretch for 2 minutes");
    }
}
