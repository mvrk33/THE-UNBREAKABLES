//! The app window: a first tour, then Home, My day, Settings and Privacy in one place.
//! It uses ordinary Windows controls, so the keyboard and screen readers work as
//! they do everywhere else.

use crate::card::{self, heading};
use crate::engine::{Kind, Rule, KINDS};
use crate::paint::{self, Look, Rgb};
use crate::puppet::{Pose, Puppet, ACT_SECS};
use crate::story::Person;
use crate::{app, sense, startup, store, story};
use tiny_skia::Pixmap;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Globalization::{GetLocaleInfoEx, LOCALE_SLIST};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Accessibility::{CAccPropServices, IAccPropServices, LiveSetting_Property_GUID, NotifyWinEvent, PROPID_ACC_NAME};
use windows::Win32::UI::Controls::Dialogs::{GetSaveFileNameW, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW};
use windows::Win32::UI::Controls::{IsDlgButtonChecked, SetScrollInfo, CDDS_PREPAINT, CDIS_FOCUS, CDRF_DODEFAULT, CDRF_SKIPDEFAULT, DRAWITEMSTRUCT, EM_LIMITTEXT, EM_SETMARGINS, EM_SETSEL, NMCUSTOMDRAW, NMHDR, NM_CUSTOMDRAW};
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, GetFocus, SetFocus, VK_DOWN, VK_UP};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const CLASS: PCWSTR = w!("UnbreakablesForm");
/// Every page has the same size, so the window never jumps. It fits a 1366 x 768 laptop.
const W: f32 = 840.0;
const H: f32 = 640.0;
const SIDE: f32 = 28.0;
const WIDE: f32 = W - 2.0 * SIDE;
const BAND: f32 = 110.0;
/// Where a page starts in the tour, and where it starts below the tabs.
const TOP: f32 = 140.0;
const BELOW: f32 = 192.0;
/// Where the buttons at the foot of a page start.
const FOOT: f32 = H - 60.0;
const GAP: f32 = 16.0;
/// Two cards side by side, and four.
const HALF: f32 = (WIDE - GAP) / 2.0;
const QUARTER: f32 = (WIDE - 3.0 * GAP) / 4.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    /// Steps 0 to 4: the team, how a break works, privacy, settings, "this is set".
    Tour(u8),
    Home,
    Day,
    Settings,
    Privacy,
}

const TABS: [(Page, &str); 4] = [(Page::Home, "Home"), (Page::Day, "My day"), (Page::Settings, "Settings"), (Page::Privacy, "Privacy")];
const STEPS: u8 = 5;
const SET_UP: u8 = 3;

const CLOSE: i32 = 2;
const TAB: i32 = 10; // to 13
const EXPORT: i32 = 21;
const FOLDER: i32 = 22;
const DELETE: i32 = 23;
const LICENCES: i32 = 24;
const CHIME: i32 = 30;
const MOVES: i32 = 31;
const DESK: i32 = 32;
const STARTUP: i32 = 33;
const CAST: i32 = 40; // to 42, one per choice of characters
const CASTS: i32 = story::CHOICES.len() as i32;
const NEXT: i32 = 60;
const BACK: i32 = 61;
const SKIP: i32 = 62;
const TOUR: i32 = 63;
const QUIET: i32 = 64;
const QUIT: i32 = 65;
const GO: i32 = 70; // to 73, one per break
const STATUS: i32 = 80; // to 83, the live lines on Home
const STATE: i32 = 84;
/// Added to a number box's id: its minus and plus buttons.
const LESS: i32 = 1000;
const MORE: i32 = 2000;
const RULE: i32 = 100; // +10 per break: 0 on, 1 every, 2 length, 3 heavy

/// Tells the window to change page once the pressed button has finished its work.
const TURN: u32 = WM_APP + 1;
const MOVE: usize = 1;

/// One or two characters on a panel in the colours of the first.
struct Hero {
    /// Each with the point of the drawing (0 to 1) that sits in the middle of their share.
    cast: Vec<(Rc<Puppet>, (f32, f32))>,
    look: Look,
    /// Panel, in units of the 100% scale.
    at: Box4,
    size: f32,
    /// Fades while this break is switched off.
    rule: Option<usize>,
    back: RefCell<Option<Pixmap>>,
}

/// The whole figure in the middle, or only the face.
const WHOLE: (f32, f32) = (0.5, 0.5);
fn face(p: &Person) -> (f32, f32) {
    (p.face.0 / 240.0, p.face.1 / 260.0)
}

type Box4 = (f32, f32, f32, f32);

/// What a page is made of, apart from the controls.
enum Item {
    Card(Box4),
    Hero(Hero),
    /// The rounded field around a number box.
    Field(Box4, i32),
    Mark(f32, f32, bool),
    /// A quiet upright line between two halves of a card.
    Rule(f32, f32, f32),
    /// How far along the tour is.
    Beads(u8),
}

/// What lies behind a piece of text.
#[derive(Clone, Copy, PartialEq)]
enum On {
    Page,
    Band,
    Paper,
}

struct Form {
    hwnd: HWND,
    page: Page,
    /// The scale of the screen, and the one the page is drawn at: see `suit`.
    real: u32,
    dpi: u32,
    look: Look,
    page_back: Rgb,
    texts: Vec<(HWND, On, bool)>,
    host: Option<(Rc<Puppet>, (f32, f32))>,
    items: Vec<Item>,
    /// The finished background of the page.
    sheet: Option<Pixmap>,
    tiles: Vec<Pixmap>,
    cast: Vec<(String, Rc<Puppet>)>,
    fonts: [HFONT; FONTS],
    /// Page, band, paper.
    brushes: [HBRUSH; 3],
    height: i32,
    scroll: i32,
    building: bool,
    /// When the page was made.
    built: u64,
    /// Title and first line of the page.
    heads: [HWND; 2],
    focus: isize,
    /// What My day shows: when this is out of date the page is made again.
    news: News,
    /// Who is pictured on Home for each break.
    shown: Option<[&'static Person; 4]>,
}

/// The day, how many breaks are written down, and what went wrong.
type News = (String, usize, Option<String>);
fn news() -> News {
    app(|a| (store::stamp().0, a.store.today().len(), a.trouble()))
}

const FONTS: usize = 8;
const TITLE: usize = 0;
const BODY: usize = 1;
const STRONG: usize = 2;
const HEAD: usize = 3;
const QUOTE: usize = 4;
const SMALL: usize = 5;
const BIG: usize = 6;
const KEY: usize = 7;

thread_local!(static FORMS: RefCell<Vec<Form>> = const { RefCell::new(vec![]) });

fn with<R>(h: HWND, f: impl FnOnce(&mut Form) -> R) -> Option<R> {
    FORMS.with(|v| v.try_borrow_mut().ok()?.iter_mut().find(|x| x.hwnd == h).map(f))
}

pub fn windows() -> Vec<HWND> {
    FORMS.with(|v| v.borrow().iter().map(|f| f.hwnd).collect())
}

/// Opens the app window, or brings it to the front, at a page. Until the tour
/// has been finished every way in leads to the tour.
pub fn open(page: Page) {
    let page = match page {
        Page::Tour(_) => page,
        _ if app(|a| a.store.settings.toured) => page,
        _ => Page::Tour(0),
    };
    if let Some(&h) = windows().first() {
        let now = with(h, |f| f.page);
        if now != Some(page) && !matches!((now, page), (Some(Page::Tour(_)), Page::Tour(0))) {
            turn(h, page, 0);
        }
        unsafe {
            if IsIconic(h).as_bool() {
                let _ = ShowWindow(h, SW_RESTORE);
            }
            let _ = SetForegroundWindow(h);
        }
        return;
    }
    unsafe {
        let Ok(h) = CreateWindowExW(WS_EX_CONTROLPARENT, CLASS, w!("The Unbreakables"), WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_VSCROLL | WS_CLIPCHILDREN, CW_USEDEFAULT, CW_USEDEFAULT, 640, 480, None, None, crate::instance(), None) else { return };
        let real = crate::dev_dpi().unwrap_or(GetDpiForWindow(h));
        let dpi = suit(h, real);
        FORMS.with(|v| {
            v.borrow_mut().push(Form {
                hwnd: h,
                page,
                real,
                dpi,
                look: Look::plain(),
                page_back: paint::PAGE,
                texts: vec![],
                host: None,
                items: vec![],
                sheet: None,
                tiles: vec![],
                cast: vec![],
                fonts: Default::default(),
                brushes: Default::default(),
                height: 0,
                scroll: 0,
                building: true,
                built: 0,
                heads: Default::default(),
                focus: 0,
                news: Default::default(),
                shown: None,
            })
        });
        build(h);
        fit(h, true);
        let _ = ShowWindow(h, if crate::dev_hidden() { SW_SHOWNOACTIVATE } else { SW_SHOW });
        if !crate::dev_hidden() {
            let _ = SetForegroundWindow(h);
            settle_focus(h);
        }
    }
}

/// Changes the page inside the window.
///
/// `keep` is a control to stay on: the page is only drawn anew, at the same height.
fn turn(h: HWND, page: Page, keep: i32) {
    let scroll = with(h, |f| {
        f.page = page;
        f.scroll
    });
    build(h);
    if keep != 0 {
        scroll_to(h, scroll.unwrap_or(0));
        if let Ok(c) = unsafe { GetDlgItem(h, keep) } {
            let _ = unsafe { SetFocus(c) };
            with(h, |f| f.focus = c.0 as isize);
        }
        return;
    }
    if unsafe { GetForegroundWindow() } == h {
        settle_focus(h);
        // In the tour the keyboard goes from Next to Next: say what the new page is about.
        if let (Page::Tour(_), Some(t)) = (page, with(h, |f| f.heads)) {
            t.into_iter().for_each(heard);
        }
    }
}

/// After a page change the keyboard is on the current tab, or on Next in the tour.
fn settle_focus(h: HWND) {
    let id = match with(h, |f| f.page) {
        Some(Page::Tour(_)) => NEXT,
        Some(p) => TAB + TABS.iter().position(|t| t.0 == p).unwrap_or(0) as i32,
        None => return,
    };
    unsafe {
        if let Ok(c) = GetDlgItem(h, id) {
            let _ = SetFocus(c);
            // Already noted, so a new page starts at its top on a small screen too.
            with(h, |f| f.focus = c.0 as isize);
        }
    }
}

/// The usable part of the screen a window is on.
fn area(h: HWND) -> RECT {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let _ = unsafe { GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut i) };
    i.rcWork
}

/// The size of the whole window for a content of this size.
fn outside(h: HWND, w: i32, hh: i32, real: u32) -> (i32, i32) {
    let mut r = RECT { left: 0, top: 0, right: w, bottom: hh };
    unsafe {
        let style = WINDOW_STYLE(GetWindowLongW(h, GWL_STYLE) as u32) & !WS_VSCROLL;
        let _ = AdjustWindowRectExForDpi(&mut r, style, false, WS_EX_CONTROLPARENT, real);
    }
    (r.right - r.left, r.bottom - r.top)
}

/// The scale to draw a page at. A small screen with large scaling gets it a little
/// smaller, so that nothing is cut off.
fn suit(h: HWND, real: u32) -> u32 {
    let (a, (w, hh)) = (area(h), outside(h, 0, 0, real));
    suited(real, a.right - a.left - w, a.bottom - a.top - hh, unsafe { GetSystemMetricsForDpi(SM_CXVSCROLL, real) })
}

/// `wide` and `tall` are the room on the screen, `bar` the width of a scroll bar. The width
/// always fits. For the height a page shrinks by a fifth at most; then it scrolls instead.
fn suited(real: u32, wide: i32, tall: i32, bar: i32) -> u32 {
    let at = |room: i32, size: f32| (room.max(0) as f32 * 96.0 / size) as u32;
    let all = real.min(at(wide, W)).min(at(tall, H));
    let least = (real * 4).div_ceil(5);
    if all >= least { all } else { least.min(at(wide - bar, W)).max(all).max(48) }
}

/// Sizes the window to a page, or to the screen with a scroll bar.
fn fit(h: HWND, place: bool) {
    let Some((real, dpi, content)) = with(h, |f| (f.real, f.dpi, f.height)) else { return };
    unsafe {
        let a = area(h);
        let (mut w, mut hh) = outside(h, (W * dpi as f32 / 96.0) as i32, content, real);
        if hh > a.bottom - a.top {
            hh = a.bottom - a.top;
            w += GetSystemMetricsForDpi(SM_CXVSCROLL, real);
        }
        w = w.min(a.right - a.left);
        let (x, y) = if crate::dev_hidden() { (-9000, 50) } else { (a.left + (a.right - a.left - w) / 2, a.top + (a.bottom - a.top - hh) / 2) };
        let flags = SWP_NOZORDER | SWP_NOACTIVATE | if place { Default::default() } else { SWP_NOMOVE };
        let _ = SetWindowPos(h, None, x, y, w, hh, flags);
    }
    bars(h);
}

fn client_height(h: HWND) -> i32 {
    let mut r = RECT::default();
    let _ = unsafe { GetClientRect(h, &mut r) };
    r.bottom
}

fn bars(h: HWND) {
    let Some((height, pos)) = with(h, |f| (f.height, f.scroll)) else { return };
    let page = client_height(h);
    let si = SCROLLINFO { cbSize: size_of::<SCROLLINFO>() as u32, fMask: SIF_ALL, nMin: 0, nMax: height - 1, nPage: page.max(0) as u32, nPos: pos, nTrackPos: 0 };
    unsafe { SetScrollInfo(h, SB_VERT, &si, true) };
    scroll_to(h, pos);
}

fn scroll_to(h: HWND, to: i32) {
    let page = client_height(h);
    let Some(d) = with(h, |f| {
        let to = to.clamp(0, (f.height - page).max(0));
        let d = f.scroll - to;
        f.scroll = to;
        d
    }) else {
        return;
    };
    if d != 0 {
        unsafe {
            let _ = ScrollWindowEx(h, 0, d, None, None, None, None, SW_SCROLLCHILDREN | SW_INVALIDATE | SW_ERASE);
            let si = SCROLLINFO { cbSize: size_of::<SCROLLINFO>() as u32, fMask: SIF_POS, nPos: with(h, |f| f.scroll).unwrap_or(0), ..Default::default() };
            SetScrollInfo(h, SB_VERT, &si, true);
        }
    }
}

#[cfg(feature = "dev")]
pub fn scale(h: HWND) -> f32 {
    with(h, |f| f.dpi).unwrap_or(96) as f32 / 96.0
}
/// Every colour of the window belongs to the same choice of colours.
#[cfg(feature = "dev")]
pub fn readable(h: HWND) -> bool {
    let on = paint::high_contrast();
    with(h, |f| f.look.contrast == on && f.page_back == if on { f.look.back } else { paint::PAGE } && f.look.ink != f.page_back) == Some(true)
}
#[cfg(feature = "dev")]
pub fn scrolled(h: HWND) -> i32 {
    with(h, |f| f.scroll).unwrap_or(-1)
}

/// Keeps whatever has the keyboard focus in view.
pub fn follow_focus() {
    for h in windows() {
        unsafe {
            let c = GetFocus();
            if c.is_invalid() || GetParent(c).unwrap_or_default() != h || with(h, |f| std::mem::replace(&mut f.focus, c.0 as isize)) == Some(c.0 as isize) {
                continue;
            }
            let mut r = RECT::default();
            let _ = GetWindowRect(c, &mut r);
            let mut p = [POINT { x: 0, y: r.top }, POINT { x: 0, y: r.bottom }];
            MapWindowPoints(HWND_DESKTOP, h, &mut p);
            let (page, now) = (client_height(h), with(h, |f| f.scroll).unwrap_or(0));
            if p[0].y < 0 {
                scroll_to(h, now + p[0].y - 24);
            } else if p[1].y > page {
                scroll_to(h, now + p[1].y - page + 24);
            }
        }
    }
}

// ---------- building ----------
struct Maker {
    h: HWND,
    dpi: u32,
    fonts: [HFONT; FONTS],
    /// The chosen set of characters.
    set: String,
    on: Cell<On>,
}

impl Maker {
    fn px(&self, v: f32) -> i32 {
        (v * self.dpi as f32 / 96.0).round() as i32
    }

    fn child(&self, class: PCWSTR, text: &str, style: u32, id: i32, font: usize, (x, y, w, h): Box4) -> HWND {
        let t = paint::wide(text);
        unsafe {
            let c = CreateWindowExW(Default::default(), class, PCWSTR(t.as_ptr()), WINDOW_STYLE(style) | WS_CHILD | WS_VISIBLE, self.px(x), self.px(y), self.px(w), self.px(h), self.h, HMENU(id as _), crate::instance(), None).unwrap_or_default();
            SendMessageW(c, WM_SETFONT, WPARAM(self.fonts[font].0 as _), LPARAM(0));
            c
        }
    }

    fn label(&self, text: &str, id: i32, font: usize, at: Box4) -> HWND {
        let c = self.child(w!("STATIC"), text, 0x80, id, font, at);
        with(self.h, |f| f.texts.push((c, self.on.get(), font == SMALL)));
        c
    }

    fn tall(&self, text: &str, font: usize, width: f32) -> f32 {
        (paint::tall(text, self.fonts[font], self.px(width)) + 1) as f32 * 96.0 / self.dpi as f32
    }

    /// Text that may take several lines; gives back its height.
    fn text(&self, text: &str, font: usize, x: f32, y: f32, w: f32) -> f32 {
        let h = self.tall(text, font, w);
        self.label(text, -1, font, (x, y, w, h));
        h
    }

    fn button(&self, text: &str, id: i32, x: f32, y: f32, w: f32) {
        self.child(w!("BUTTON"), text, BS_OWNERDRAW as u32 | WS_TABSTOP.0 | WS_GROUP.0, id, KEY, (x, y, w, 46.0));
    }

    /// A real check box, drawn as a switch.
    fn switch(&self, text: &str, id: i32, on: bool, font: usize, at: Box4) {
        let c = self.child(w!("BUTTON"), text, BS_AUTOCHECKBOX as u32 | WS_TABSTOP.0 | WS_GROUP.0, id, font, at);
        unsafe { SendMessageW(c, BM_SETCHECK, WPARAM(on as usize), LPARAM(0)) };
    }

    fn item(&self, i: Item) {
        with(self.h, |f| f.items.push(i));
    }

    /// Text placed after this sits on the card.
    fn card(&self, x: f32, y: f32, w: f32, h: f32) {
        self.item(Item::Card((x, y, w, h)));
        self.on.set(On::Paper);
    }

    /// A number with minus and plus. Several boxes say "Every", so for screen readers each
    /// also gets the name of its break.
    fn number(&self, whose: Kind, before: &str, value: u32, after: &str, id: i32, x: f32, y: f32) {
        self.label(before, -1, SMALL, (x + 4.0, y, FIELD, 18.0));
        self.item(Item::Field((x, y + 20.0, FIELD, 32.0), id));
        let e = self.child(w!("EDIT"), &value.to_string(), ES_NUMBER as u32 | ES_CENTER as u32 | WS_TABSTOP.0, id, STRONG, (x + 26.0, y + 25.0, FIELD - 52.0, 22.0));
        unsafe {
            SendMessageW(e, EM_LIMITTEXT, WPARAM(3), LPARAM(0));
            // Three figures need all of the room.
            SendMessageW(e, EM_SETMARGINS, WPARAM(3), LPARAM(0));
        }
        let whose = story_name(whose);
        spoken_name(e, Some(&format!("{whose}: {}, in {after}", before.to_lowercase())));
        let before = format!("{whose}: {}", before.to_lowercase());
        // The keyboard uses the arrow keys in the box, so these two are not tab stops.
        self.child(w!("BUTTON"), &format!("{before}, less"), BS_OWNERDRAW as u32, id + LESS, SMALL, (x + 6.0, y + 26.0, 20.0, 20.0));
        self.child(w!("BUTTON"), &format!("{before}, more"), BS_OWNERDRAW as u32, id + MORE, SMALL, (x + FIELD - 26.0, y + 26.0, 20.0, 20.0));
        self.label(after, -1, SMALL, (x + 4.0, y + 55.0, FIELD + 2.0, 18.0));
    }

    /// A character from this window's own cast; each one is prepared only once.
    fn puppet(&self, id: &str, height: f32) -> Rc<Puppet> {
        let tall = self.px(height);
        let key = format!("{id} {tall}");
        if let Some(p) = with(self.h, |f| f.cast.iter().find(|c| c.0 == key).map(|c| c.1.clone())).flatten() {
            return p;
        }
        let p = Rc::new(Puppet::new(id, tall as f32));
        with(self.h, |f| f.cast.push((key, p.clone())));
        p
    }

    /// Whole figures or faces on one panel.
    fn hero(&self, who: &[&Person], at: Box4, size: f32, whole: bool, rule: Option<Kind>) -> Hero {
        Hero { cast: who.iter().map(|p| (self.puppet(&p.id, size), if whole { WHOLE } else { face(p) })).collect(), look: Look::of(who[0]), at, size, rule: rule.map(|k| k as usize), back: RefCell::new(None) }
    }

    /// Who stands for this kind of break on a page.
    fn next(&self, k: Kind) -> &'static Person {
        story::faces(&self.set, app(|a| a.turns))[k as usize]
    }

    /// The choice of characters, as picture tiles.
    fn choice(&self, x: f32, y: f32, w: f32) {
        let mut tiles = vec![];
        let who: [&[&str]; 3] = [&["dog"], &["jetstride"], &["stormwell", "elephant"]];
        for (i, (id, name)) in story::CHOICES.iter().enumerate() {
            let cast: Vec<_> = who[i].iter().map(|p| story::person(p)).collect();
            tiles.extend(panel(&self.hero(&cast, (0.0, 0.0, w - 12.0, 74.0), if cast.len() > 1 { 126.0 } else { 160.0 }, false, None), self.dpi, None, paint::WHITE));
            let first = if i == 0 { WS_GROUP.0 | WS_TABSTOP.0 } else { 0 };
            let c = self.child(w!("BUTTON"), name, BS_AUTORADIOBUTTON as u32 | first, CAST + i as i32, SMALL, (x + i as f32 * (w + 6.0), y, w, 106.0));
            if *id == self.set {
                unsafe { SendMessageW(c, BM_SETCHECK, WPARAM(1), LPARAM(0)) };
            }
        }
        with(self.h, |f| f.tiles = tiles);
    }
}

const FIELD: f32 = 84.0;

/// Gives a control the name a screen reader says, or takes it back before the control goes.
fn spoken_name(h: HWND, name: Option<&str>) {
    thread_local!(static NAMES: Option<IAccPropServices> = unsafe { CoCreateInstance(&CAccPropServices, None, CLSCTX_INPROC_SERVER) }.ok());
    NAMES.with(|s| {
        let Some(s) = s else { return };
        let what = OBJID_CLIENT.0 as u32;
        let _ = unsafe {
            match name {
                Some(n) => s.SetHwndPropStr(h, what, CHILDID_SELF, PROPID_ACC_NAME, PCWSTR(paint::wide(n).as_ptr())),
                None => s.ClearHwndProps(h, what, CHILDID_SELF, &[PROPID_ACC_NAME]),
            }
        };
    });
}

/// Asks a screen reader to read this text out whenever it changes, once it has finished
/// what it is saying. `false` takes that back before the control goes.
pub fn read_out(h: HWND, on: bool) {
    let Ok(s) = (unsafe { CoCreateInstance::<_, IAccPropServices>(&CAccPropServices, None, CLSCTX_INPROC_SERVER) }) else { return };
    const POLITE: i32 = 1;
    let what = OBJID_CLIENT.0 as u32;
    let _ = unsafe {
        if on { s.SetHwndProp(h, what, CHILDID_SELF, LiveSetting_Property_GUID, &POLITE.into()) } else { s.ClearHwndProps(h, what, CHILDID_SELF, &[LiveSetting_Property_GUID]) }
    };
}

/// The words of this text are new.
pub fn heard(h: HWND) {
    unsafe { NotifyWinEvent(EVENT_OBJECT_LIVEREGIONCHANGED, h, OBJID_CLIENT.0, CHILDID_SELF as i32) };
}

/// Before the controls of a page go.
fn forget_names(h: HWND) {
    for t in with(h, |f| std::mem::take(&mut f.heads)).into_iter().flatten().filter(|t| !t.is_invalid()) {
        read_out(t, false);
    }
    for id in TAB..TAB + TABS.len() as i32 {
        if let Ok(c) = unsafe { GetDlgItem(h, id) } {
            spoken_name(c, None);
        }
    }
    for id in RULE..RULE + 40 {
        if let Ok(c) = unsafe { GetDlgItem(h, id) } {
            spoken_name(c, None);
        }
    }
}

fn quarter(k: Kind) -> f32 {
    SIDE + k as usize as f32 * (QUARTER + GAP)
}

fn minutes(n: u32) -> String {
    if n == 1 { "minute".into() } else { format!("{n} minutes") }
}

/// "Every 20 minutes, for 20 seconds": a rule in plain words.
pub fn in_words(k: Kind, r: &Rule) -> String {
    if !r.on {
        return "Off".into();
    }
    let long = if r.secs % 60 == 0 { if r.secs == 60 { "1 minute".into() } else { format!("{} minutes", r.secs / 60) } } else { format!("{} seconds", r.secs) };
    match k {
        Kind::Eyes => format!("Every {}, for {long}", minutes(r.every)),
        Kind::Walk if r.heavy > 0 && r.heavy < r.every => format!("Every {}, or {} if busy, for {long}", minutes(r.every), r.heavy),
        Kind::Walk => format!("Every {}, for {long}", minutes(r.every)),
        Kind::Water => format!("Every {} at the desk", minutes(r.every)),
        Kind::Stretch => format!("After {} busy minute{}, for {long}", r.every, if r.every == 1 { "" } else { "s" }),
    }
}

fn on_off(b: bool) -> &'static str {
    if b { "on" } else { "off" }
}

fn build(h: HWND) {
    let visible = unsafe { IsWindowVisible(h) }.as_bool();
    let Some((page, dpi)) = with(h, |f| {
        f.building = true;
        f.scroll = 0;
        f.focus = 0;
        f.texts.clear();
        f.items.clear();
        (f.page, f.dpi)
    }) else {
        return;
    };
    let news = news();
    let set = app(|a| a.store.settings.cast.clone());
    let (host, title, quote) = match page {
        Page::Tour(0) => (0, "Meet your break team", story::about(&set)),
        Page::Tour(1) => (1, "How a break works", "A character comes in and asks. You choose. Breaks make you strong."),
        Page::Tour(2) => (2, "What the app can notice", "This is all of it. It isn't much, and that's on purpose."),
        Page::Tour(3) => (3, "Set your breaks", "Suggested times are filled in. Change anything you like."),
        Page::Tour(_) => (4, "This is what's set", "Take breaks. Don't break. You can change all of this later."),
        Page::Home => (0, "The Unbreakables", "Take a break now, or I'll come by when it's time."),
        Page::Day if app(|a| a.store.today().is_empty()) => (1, "My day", "No breaks here yet today. That's fine."),
        Page::Day => (1, "My day", "Today's breaks. The app shows them only on this computer."),
        Page::Settings if news.2.is_some() => (2, "Settings", news.2.as_deref().unwrap_or("")),
        Page::Settings => (2, "Settings", "Every break can be changed or switched off. Changes are saved at once."),
        Page::Privacy => (3, "What the app can notice", "Not what you type, not your screen, not what you say in calls."),
    };
    let name = match page {
        Page::Tour(n) => format!("{title} (step {} of {STEPS}) - The Unbreakables", n + 1),
        Page::Home => "Home - The Unbreakables".into(),
        _ => format!("{title} - The Unbreakables"),
    };
    unsafe {
        if visible {
            SendMessageW(h, WM_SETREDRAW, WPARAM(0), LPARAM(0));
        }
        paint::set_text(h, &name);
        forget_names(h);
        while let Ok(c) = GetWindow(h, GW_CHILD) {
            if DestroyWindow(c).is_err() {
                break;
            }
        }
        let fonts = [paint::headline(31.0, dpi), paint::font(15.5, 400, dpi), paint::font(16.0, 600, dpi), paint::headline(21.0, dpi), paint::font(16.0, 600, dpi), paint::font(13.0, 400, dpi), paint::headline(38.0, dpi), paint::headline(17.0, dpi)];
        let who = story::host(&set, host);
        let look = Look::of(who);
        // Windows' high contrast may have been switched since the last page.
        let page_back = if look.contrast { look.back } else { paint::PAGE };
        let old = with(h, |f| {
            (f.look, f.page_back) = (look, page_back);
            let brushes = [page_back, look.back, look.paper].map(|c| CreateSolidBrush(paint::gdi(c)));
            (std::mem::replace(&mut f.fonts, fonts), std::mem::replace(&mut f.brushes, brushes))
        });
        if let Some((fonts, brushes)) = old {
            for f in fonts.into_iter().filter(|f| !f.is_invalid()) {
                let _ = DeleteObject(f);
            }
            for b in brushes.into_iter().filter(|b| !b.is_invalid()) {
                let _ = DeleteObject(b);
            }
        }
        let m = Maker { h, dpi, fonts, set, on: Cell::new(On::Band) };
        let host = Some((m.puppet(&who.id, 172.0), face(who)));
        with(h, |f| f.host = host);
        let ah = m.text(title, TITLE, 152.0, 16.0, W - 190.0);
        m.text(quote, QUOTE, 153.0, 17.0 + ah, W - 190.0);
        if let Some(heads) = with(h, |f| [f.texts[0].0, f.texts[1].0]) {
            heads.into_iter().for_each(|t| read_out(t, true));
            with(h, |f| f.heads = heads);
        }
        m.on.set(On::Page);
        if let Page::Tour(n) = page {
            match n {
                0 => team(&m),
                1 => how(&m),
                2 => privacy(&m, TOP),
                3 => settings(&m, TOP),
                _ => summary(&m),
            }
            m.on.set(On::Page);
            if n > 0 {
                m.button("Back", BACK, SIDE - 4.0, FOOT, 110.0);
            }
            if n < SET_UP {
                m.button("Skip to the settings", SKIP, if n > 0 { SIDE + 112.0 } else { SIDE - 4.0 }, FOOT, 190.0);
            }
            m.item(Item::Beads(n));
            m.label(&format!("Step {} of {STEPS}", n + 1), -1, SMALL, (W / 2.0 + 24.0, FOOT + 25.0, 80.0, 18.0));
            m.button(if n + 1 == STEPS { "Start" } else { "Next" }, NEXT, W - SIDE - 156.0, FOOT, 160.0);
        } else {
            m.item(Item::Card((SIDE, 134.0, WIDE, 44.0)));
            let w = (WIDE - 20.0) / 4.0;
            for (i, (p, t)) in TABS.iter().enumerate() {
                let c = m.child(w!("BUTTON"), t, BS_OWNERDRAW as u32 | WS_TABSTOP.0, TAB + i as i32, KEY, (SIDE + 10.0 + i as f32 * w, 136.0, w, 40.0));
                if *p == page {
                    spoken_name(c, Some(&format!("{t}, current page")));
                }
            }
            match page {
                Page::Home => home(&m),
                Page::Day => day(&m),
                Page::Settings => settings(&m, BELOW),
                _ => {
                    privacy(&m, BELOW);
                    m.button("Show the tour again", TOUR, SIDE - 4.0, FOOT + 4.0, 190.0);
                    m.button("Licences", LICENCES, SIDE + 194.0, FOOT + 4.0, 130.0);
                    m.on.set(On::Page);
                    m.text("To remove the app: press Delete everything on My day, quit the app, then delete the file Unbreakables.exe.", SMALL, SIDE + 344.0, FOOT + 8.0, WIDE - 350.0);
                }
            }
        }
        with(h, |f| {
            f.height = m.px(H);
            compose(f, None);
            f.building = false;
            f.built = sense::now();
            f.news = news;
            // Characters of other pages stay prepared, but not without end.
            if f.cast.len() > 24 {
                f.cast.retain(|c| Rc::strong_count(&c.1) > 1);
            }
        });
        refresh();
        bars(h);
        // Characters move only while they are introducing themselves.
        if lively(page) {
            SetTimer(h, MOVE, 100, None);
        } else {
            let _ = KillTimer(h, MOVE);
        }
        if visible {
            SendMessageW(h, WM_SETREDRAW, WPARAM(1), LPARAM(0));
        }
        let _ = RedrawWindow(h, None, None, RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN);
    }
}

// ---------- the tour ----------
fn team(m: &Maker) {
    let does = ["You look far away for a moment.", "Gets you away from the desk for a bit.", "Reminds you to have some water.", "A short stretch for arms and shoulders."];
    for k in KINDS {
        let x = quarter(k);
        let who = story::team(&m.set, k);
        m.card(x, TOP, QUARTER, 300.0);
        m.item(Item::Hero(m.hero(&[m.next(k)], (x + 10.0, TOP + 10.0, QUARTER - 20.0, 170.0), 164.0, true, None)));
        let y = TOP + 187.0;
        m.text(&m.next(k).name, KEY, x + 16.0, y + 2.0, QUARTER - 24.0);
        let more = match who.iter().filter(|p| p.id != m.next(k).id).collect::<Vec<_>>()[..] {
            [] => story_name(k),
            [p] => format!("With {}", p.name),
            [_, ..] => format!("With {} others", who.len() - 1),
        };
        m.text(&more, SMALL, x + 16.0, y + 26.0, QUARTER - 20.0);
        m.text(does[k as usize], BODY, x + 16.0, y + 47.0, QUARTER - 30.0);
    }
    let y = TOP + 316.0;
    m.card(SIDE, y, WIDE, 118.0);
    m.text("Who should come?", HEAD, SIDE + 18.0, y + 16.0, 260.0);
    m.text("Pick the characters you like. You can change them any time in Settings.", BODY, SIDE + 18.0, y + 46.0, 290.0);
    m.choice(SIDE + 342.0, y + 6.0, 138.0);
}

fn how(m: &Maker) {
    let who = [m.next(Kind::Eyes), m.next(Kind::Stretch)];
    m.card(SIDE, TOP, 350.0, 252.0);
    m.item(Item::Hero(m.hero(&who, (SIDE + 10.0, TOP + 10.0, 330.0, 192.0), 176.0, true, None)));
    m.text("One of us comes in and asks.", STRONG, SIDE + 18.0, TOP + 214.0, 320.0);
    let x = SIDE + 350.0 + GAP;
    let w = W - SIDE - x;
    for (i, (t, d)) in [("Let's go", "The break starts. For water, the button says \u{201c}I drank\u{201d}."), ("In 5 min", "It asks again in five minutes."), ("Can't now", "It skips this one. That's always fine.")].iter().enumerate() {
        let y = TOP + i as f32 * 88.0;
        m.card(x, y, w, 76.0);
        m.text(t, HEAD, x + 20.0, y + 10.0, w - 40.0);
        m.text(d, BODY, x + 20.0, y + 38.0, w - 40.0);
    }
    let y = TOP + 268.0;
    for (i, (t, d)) in [("It tries not to interrupt", "It waits up to three minutes for a pause. It stays quiet while your microphone or camera is on or something is full screen, and never takes the keyboard from your work."), ("It notices when you've been away", "Five minutes without keyboard or mouse counts as your walk and goes into your diary. Calls, and anything over three hours, are not written down.")].iter().enumerate() {
        let x = SIDE + i as f32 * (HALF + GAP);
        m.card(x, y, HALF, 142.0);
        m.text(t, HEAD, x + 18.0, y + 14.0, HALF - 36.0);
        m.text(d, BODY, x + 18.0, y + 44.0, HALF - 36.0);
    }
}

fn summary(m: &Maker) {
    let s = app(|a| a.store.settings.clone());
    for k in KINDS {
        let x = quarter(k);
        m.card(x, TOP, QUARTER, 300.0);
        m.item(Item::Hero(m.hero(&[m.next(k)], (x + 10.0, TOP + 10.0, QUARTER - 20.0, 180.0), 172.0, true, Some(k))));
        m.text(&story_name(k), HEAD, x + 16.0, TOP + 198.0, QUARTER - 32.0);
        m.text(&in_words(k, &s.rules[k as usize]), BODY, x + 16.0, TOP + 226.0, QUARTER - 30.0);
    }
    let y = TOP + 316.0;
    m.card(SIDE, y, WIDE, 112.0);
    let cast = story::CHOICES.iter().find(|t| t.0 == s.cast).map_or("", |t| t.1);
    let tall = m.text(&format!("Characters: {cast}. They walk in: {}. They move: {}. Chime: {}. Start with Windows: {}.", on_off(s.desktop), on_off(s.movement), on_off(s.chime), on_off(startup::is_on())), STRONG, SIDE + 18.0, y + 8.0, WIDE - 36.0);
    let after = if startup::is_on() { "" } else { " After a restart, open the app again, or switch on Start with Windows." };
    m.text(&format!("Press Start and the timers begin. You can close the window: the app stays by the clock as a gold coin. If you don't see it, click the small arrow (^) near the clock.{after}"), BODY, SIDE + 18.0, y + 11.0 + tall, WIDE - 36.0);
}

// ---------- the pages ----------
fn home(m: &Maker) {
    let act = ["Rest my eyes", "Go for a walk", "Drink water", "Stretch"];
    with(m.h, |f| f.shown = Some(KINDS.map(|k| m.next(k))));
    for k in KINDS {
        let x = quarter(k);
        m.card(x, BELOW, QUARTER, 334.0);
        m.item(Item::Hero(m.hero(&[m.next(k)], (x + 10.0, BELOW + 10.0, QUARTER - 20.0, 184.0), 174.0, true, Some(k))));
        m.text(&story_name(k), HEAD, x + 16.0, BELOW + 202.0, QUARTER - 32.0);
        m.label("", STATUS + k as i32, BODY, (x + 16.0, BELOW + 230.0, QUARTER - 28.0, 44.0));
        m.button(act[k as usize], GO + k as i32, x + 8.0, BELOW + 279.0, QUARTER - 16.0);
    }
    let y = BELOW + 350.0;
    m.card(SIDE, y, WIDE, 66.0);
    m.label("", STATE, STRONG, (SIDE + 18.0, y + 22.0, 360.0, 24.0));
    m.button("Pause breaks for 1 hour", QUIET, W - SIDE - 380.0, y + 10.0, 226.0);
    m.button("Quit the app", QUIT, W - SIDE - 150.0, y + 10.0, 138.0);
}

/// Keeps the live lines on Home up to date. Called once a second.
pub fn refresh() {
    for h in windows() {
        // A break has been written down, or it is a new day.
        if with(h, |f| f.page == Page::Day && !f.building).unwrap_or(false) && with(h, |f| f.news.clone()) != Some(news()) {
            let here = unsafe { GetForegroundWindow() } == h;
            stay_on(h, Page::Day, if here { unsafe { GetDlgCtrlID(GetFocus()) }.max(0) } else { 0 });
        }
        // Something about the files has changed.
        if with(h, |f| f.page == Page::Settings && !f.building && f.news.2 != news().2).unwrap_or(false) {
            stay_on(h, Page::Settings, unsafe { GetDlgCtrlID(GetFocus()) }.max(0));
        }
        if with(h, |f| f.page == Page::Home && !f.building) != Some(true) {
            continue;
        }
        let now = sense::now();
        let (lines, quiet, busy, none) = app(|a| {
            let s = &a.store.settings;
            (KINDS.map(|k| next_line(k, &s.rules[k as usize], a.engine.left(k, &s.rules[k as usize]), a.engine.snoozed(k))), a.quiet_until.saturating_sub(now), a.engine.held, s.rules.iter().all(|r| !r.on))
        });
        let state = match quiet {
            _ if none => "All breaks are switched off.".into(),
            0 if busy => "Call or full screen: a break is waiting.".into(),
            0 => "All set. You can close this window.".into(),
            q => format!("Breaks are paused for {}.", card::spoken_minutes(q.div_ceil(60_000) as u32)),
        };
        let say = |id: i32, t: &str| {
            if let Ok(c) = unsafe { GetDlgItem(h, id) } {
                paint::set_text(c, t);
            }
        };
        for k in KINDS {
            say(STATUS + k as i32, &lines[k as usize]);
        }
        say(STATE, &state);
        say(QUIET, if quiet > 0 { "Resume breaks" } else { "Pause breaks for 1 hour" });
    }
}

fn next_line(k: Kind, r: &Rule, left: Option<u32>, snoozed: bool) -> String {
    match left {
        _ if !r.on => "Off".into(),
        Some(0) => "Ready when you are".into(),
        Some(n) if k == Kind::Stretch && !snoozed => format!("After {n} more busy minute{}", if n == 1 { "" } else { "s" }),
        Some(n) => format!("In about {}", card::spoken_minutes(n)),
        None => "Off".into(),
    }
}

fn privacy(m: &Maker, top: f32) {
    let lists: [(&str, &[&str]); 2] = [
        ("The app can notice", &["how long since your last typing or mouse use", "where the pointer is", "if the computer is locked or asleep", "if something is full screen or presenting", "if a microphone or camera is in use, yes or no", "the edges of a window, so a character can stand on it, but not which app it is"]),
        ("It never sees", &["what you type or click", "your screen or window titles", "which apps you use", "sound or pictures"]),
    ];
    for (i, (title, items)) in lists.iter().enumerate() {
        let x = SIDE + i as f32 * (HALF + GAP);
        m.card(x, top, HALF, 230.0);
        m.text(title, HEAD, x + 18.0, top + 12.0, HALF - 36.0);
        let mut y = top + 46.0;
        for t in *items {
            m.item(Item::Mark(x + 28.0, y + 10.5, i == 0));
            y += m.text(t, BODY, x + 48.0, y, HALF - 62.0) + if i == 0 { 5.0 } else { 14.0 };
        }
    }
    let y = top + 242.0;
    let dir = app(|a| a.store.dir.display().to_string());
    m.card(SIDE, y, WIDE, 144.0);
    m.text("Your diary stays here", HEAD, SIDE + 18.0, y + 8.0, WIDE - 36.0);
    m.text(&format!("It is only on this computer, in {dir}.\nIt holds the breaks you take and, as walks, the times you are away for 5 minutes to 3 hours. Breaks you skip are not written down. Nothing is sent to anyone, not even your manager. IT staff who manage this computer may be able to open the files."), BODY, SIDE + 18.0, y + 34.0, WIDE - 36.0);
}

fn day(m: &Maker) {
    let (list, problem) = app(|a| (a.store.today().to_vec(), a.trouble()));
    for k in KINDS {
        let n = list.iter().filter(|e| e.kind == k).count();
        let x = quarter(k);
        m.card(x, BELOW, QUARTER, 88.0);
        m.item(Item::Hero(m.hero(&[m.next(k)], (x + 10.0, BELOW + 10.0, 68.0, 68.0), 150.0, false, None)));
        m.text(&n.to_string(), BIG, x + 92.0, BELOW + 8.0, 80.0);
        m.text(&story_name(k), SMALL, x + 93.0, BELOW + 56.0, 84.0);
    }
    let y = BELOW + 104.0;
    // A message that needs more than one line takes the room from the list.
    let less = problem.as_ref().map_or(0.0, |p| (m.tall(p, STRONG, WIDE) - 26.0).clamp(0.0, 120.0));
    m.card(SIDE, y, WIDE, 244.0 - less);
    m.text("Today's breaks", HEAD, SIDE + 18.0, y + 12.0, 300.0);
    let l = m.child(w!("LISTBOX"), "Today's breaks", WS_VSCROLL.0 | WS_TABSTOP.0 | LBS_NOINTEGRALHEIGHT as u32 | LBS_NOSEL as u32, 50, BODY, (SIDE + 16.0, y + 44.0, WIDE - 32.0, 188.0 - less));
    let rows: Vec<String> = if list.is_empty() { vec!["Nothing written down yet today.".into()] } else { list.iter().rev().map(|e| format!("{}   {}, {}", e.time, story_name(e.kind), e.how)).collect() };
    for r in rows {
        let t = paint::wide(&r);
        unsafe { SendMessageW(l, LB_ADDSTRING, WPARAM(0), LPARAM(t.as_ptr() as _)) };
    }
    m.on.set(On::Page);
    match problem {
        Some(p) => m.text(&p, STRONG, SIDE + 4.0, y + 254.0 - less, WIDE),
        None => m.text("Your diary is kept for 90 days, on this computer only. Export shows all of them.", BODY, SIDE + 4.0, y + 254.0, WIDE),
    };
    for (i, (t, id)) in [("Export...", EXPORT), ("Open the folder", FOLDER), ("Delete everything", DELETE)].into_iter().enumerate() {
        m.button(t, id, SIDE - 4.0 + i as f32 * 178.0, FOOT + 4.0, 172.0);
    }
}

fn story_name(k: Kind) -> String {
    ["Eyes", "Walk", "Water", "Stretch"][k as usize].into()
}

fn settings(m: &Maker, top: f32) {
    let s = app(|a| a.store.settings.clone());
    for k in KINDS {
        let (r, id) = (&s.rules[k as usize], RULE + 10 * k as i32);
        let (x, y) = (SIDE + (k as usize % 2) as f32 * (HALF + GAP), top + (k as usize / 2) as f32 * 138.0);
        m.card(x, y, HALF, 126.0);
        m.item(Item::Hero(m.hero(&[m.next(k)], (x + 10.0, y + 10.0, 92.0, 106.0), 200.0, false, Some(k))));
        let x = x + 114.0;
        m.switch(&story_name(k), id, r.on, HEAD, (x, y + 8.0, HALF - 126.0, 32.0));
        let at = |n: usize| x + n as f32 * (FIELD + 4.0);
        let y = y + 43.0;
        match k {
            Kind::Eyes => {
                m.number(k, "Every", r.every, "minutes", id + 1, at(0), y);
                m.number(k, "Look far away", r.secs, "seconds", id + 2, at(1), y);
            }
            Kind::Walk => {
                m.number(k, "Every", r.every, "minutes", id + 1, at(0), y);
                m.number(k, "Or, if busy", r.heavy, "minutes", id + 3, at(1), y);
                m.number(k, "Walk for", r.secs / 60, "minutes", id + 2, at(2), y);
            }
            Kind::Water => {
                m.number(k, "Every", r.every, "minutes", id + 1, at(0), y);
                m.text("You say when: click \u{201c}I drank\u{201d} once you've had some.", SMALL, at(1) + 6.0, y + 18.0, 150.0);
            }
            Kind::Stretch => {
                m.number(k, "After", r.every, "busy minutes", id + 1, at(0), y);
                m.number(k, "Stretch for", r.secs, "seconds", id + 2, at(1), y);
            }
        }
        able(m.h, k as usize, r.on);
    }
    let y = top + 276.0;
    m.card(SIDE, y, WIDE, 156.0);
    m.text("Characters", HEAD, SIDE + 18.0, y + 8.0, 200.0);
    m.choice(SIDE + 14.0, y + 36.0, 144.0);
    m.item(Item::Rule(SIDE + 474.0, y + 18.0, 120.0));
    let x = SIDE + 494.0;
    let w = WIDE - 494.0 - 16.0;
    m.switch("Characters walk in", DESK, s.desktop, STRONG, (x, y + 6.0, w, 30.0));
    m.switch("Characters move", MOVES, s.movement, STRONG, (x, y + 38.0, w, 30.0));
    m.switch("Chime after a break", CHIME, s.chime, STRONG, (x, y + 70.0, w, 30.0));
    m.switch("Start with Windows", STARTUP, startup::is_on(), STRONG, (x, y + 102.0, w, 30.0));
    m.text("\u{201c}Busy\u{201d} means steady keyboard or mouse use.", SMALL, x + 2.0, y + 134.0, w);
}

/// A break that is off has quiet, inactive numbers.
fn able(h: HWND, k: usize, on: bool) {
    for i in 1..4 {
        for id in [0, LESS, MORE] {
            if let Ok(c) = unsafe { GetDlgItem(h, RULE + 10 * k as i32 + i + id) } {
                let _ = unsafe { EnableWindow(c, on) };
            }
        }
    }
}

// ---------- drawing ----------
fn lively(page: Page) -> bool {
    matches!(page, Page::Tour(0 | 1)) && app(|a| a.store.settings.movement) && paint::movement_allowed()
}

/// One character panel, on the colour of what lies behind it.
fn panel(a: &Hero, dpi: u32, moving: Option<(f32, Option<f32>)>, behind: Rgb) -> Option<Pixmap> {
    let s = dpi as f32 / 96.0;
    let (w, h) = (a.at.2 * s, a.at.3 * s);
    let mut back = a.back.borrow_mut();
    if back.is_none() {
        let mut m = Pixmap::new(w as u32, h as u32)?;
        paint::backdrop(&mut m.as_mut(), w, h, (w / 2.0, h * 0.5), h * 0.82, s * 0.8, &a.look);
        *back = Some(m);
    }
    let mut m = back.clone()?;
    let (t, act) = moving.map_or((None, None), |(t, act)| (Some(t), act));
    let n = a.cast.len() as f32;
    for (i, (p, (fx, fy))) in a.cast.iter().enumerate() {
        let x = w * (i as f32 + 0.5) / n - p.width() * fx;
        p.draw(&mut m.as_mut(), x, h / 2.0 - a.size * s * fy, Pose { t, act, ..Pose::default() });
    }
    if a.rule.is_some_and(|k| !app(|x| x.store.settings.rules[k].on)) {
        for (i, v) in m.data_mut().iter_mut().enumerate() {
            let to = [behind.0, behind.1, behind.2, 255][i % 4] as u32;
            *v = ((*v as u32 * 3 + to * 7) / 10) as u8;
        }
    }
    paint::round_off(&mut m, 12.0 * s);
    let mut out = Pixmap::new(w as u32, h as u32)?;
    paint::fill(&mut out, behind);
    out.draw_pixmap(0, 0, m.as_ref(), &Default::default(), Default::default(), None);
    Some(out)
}

/// Paints everything on the page except the controls. `focus` is the number box in use.
fn compose(f: &mut Form, focus: Option<i32>) {
    let s = f.dpi as f32 / 96.0;
    let Some(mut m) = Pixmap::new((W * s) as u32, (H * s) as u32) else { return };
    paint::fill(&mut m, f.page_back);
    if let Some(mut b) = paint::banner(W * s, BAND * s, s, &f.look) {
        if let Some((p, (fx, fy))) = &f.host {
            let r = paint::FACE_R * s;
            if let Some(mut m) = Pixmap::new((2.0 * r) as u32, (2.0 * r) as u32) {
                paint::fill(&mut m, if f.look.contrast { f.look.paper } else { f.look.dots });
                p.draw(&mut m.as_mut(), r - p.width() * fx, r - p.width() * 260.0 / 240.0 * fy, Pose::default());
                paint::round_off(&mut m, r);
                let (x, y) = (paint::FACE[0] * s, paint::FACE[1] * s);
                paint::disc(&mut b.as_mut(), x, y, r + 3.0 * s, if f.look.contrast || f.look.comic { f.look.ink } else { paint::WHITE });
                b.draw_pixmap((x - r) as i32, (y - r) as i32, m.as_ref(), &Default::default(), Default::default(), None);
            }
        }
        m.draw_pixmap(0, 0, b.as_ref(), &Default::default(), Default::default(), None);
        // The words in the banner are painted on a copy of it.
        let old = std::mem::replace(&mut f.brushes[1], paint::pattern(&b));
        let _ = unsafe { DeleteObject(old) };
    }
    let by = |(x, y, w, h): Box4| (x * s, y * s, w * s, h * s);
    let look = f.look;
    for i in &f.items {
        match i {
            Item::Card(at) => paint::card(&mut m.as_mut(), by(*at), s, &look),
            Item::Hero(a) => {
                if let Some(p) = panel(a, f.dpi, None, look.paper) {
                    m.draw_pixmap((a.at.0 * s) as i32, (a.at.1 * s) as i32, p.as_ref(), &Default::default(), Default::default(), None);
                }
            }
            Item::Field(at, id) => {
                let here = focus == Some(*id);
                let edge = if look.contrast { look.ink } else if here { paint::ACCENT } else { paint::OUTLINE };
                paint::boxed(&mut m.as_mut(), by(*at), 16.0 * s, f.page_back, edge, if here { 2.5 } else { 1.0 } * s);
            }
            Item::Mark(x, y, yes) => paint::mark(&mut m.as_mut(), x * s, y * s, s, *yes, &look),
            Item::Rule(x, y, h) => paint::bar(&mut m.as_mut(), x * s, y * s, 1.5 * s, h * s, if look.contrast { look.ink } else { paint::EDGE }),
            Item::Beads(n) => {
                for i in 0..STEPS {
                    let (x, y) = ((W / 2.0 + 14.0 + i as f32 * 20.0) * s, (FOOT + 14.0) * s);
                    let (edge, face) = if look.contrast { (look.ink, look.paper) } else { (paint::GOLD_DEEP, paint::WHITE) };
                    paint::disc(&mut m.as_mut(), x, y, if i == *n { 8.0 } else { 6.0 } * s, edge);
                    if i > *n {
                        paint::disc(&mut m.as_mut(), x, y, 4.2 * s, face);
                    } else if i == *n && !look.contrast {
                        paint::disc(&mut m.as_mut(), x, y, 6.0 * s, paint::GOLD);
                    }
                }
            }
        }
    }
    f.sheet = Some(m);
}

/// Repaints the page after something on it has changed.
fn repaint(h: HWND) {
    let focus = unsafe { GetFocus() };
    let id = unsafe { GetDlgCtrlID(focus) };
    with(h, |f| compose(f, Some(id)));
    let _ = unsafe { InvalidateRect(h, None, false) };
}

/// On the tour the heroes show their powers, one after the other.
fn animate(f: &Form, dc: HDC) {
    let s = f.dpi as f32 / 96.0;
    let now = sense::now() % 3_600_000;
    let beat = (ACT_SECS * 1000.0) as u64 + 600;
    let heroes: Vec<&Hero> = f.items.iter().filter_map(|i| if let Item::Hero(h) = i { Some(h) } else { None }).collect();
    for (i, a) in heroes.iter().enumerate() {
        let mine = now / beat % heroes.len() as u64 == i as u64;
        let act = mine.then(|| (now % beat) as f32 / 1000.0 / ACT_SECS).filter(|v| *v < 1.0);
        if let Some(p) = panel(a, f.dpi, Some((now as f32 / 1000.0, act)), f.look.paper) {
            paint::blit(dc, &p, (a.at.0 * s) as i32, (a.at.1 * s) as i32 - f.scroll);
        }
    }
}

/// Draws our check boxes as switches and the sets of characters as picture tiles. They stay
/// real check boxes and radio buttons for the keyboard and screen readers.
/// In high contrast Windows draws them itself.
fn custom(h: HWND, d: &NMCUSTOMDRAW) -> Option<LRESULT> {
    let id = d.hdr.idFrom as i32;
    let tile = (CAST..CAST + CASTS).contains(&id);
    if !tile && !(CHIME..=STARTUP).contains(&id) && !((RULE..RULE + 40).contains(&id) && (id - RULE) % 10 == 0) {
        return None;
    }
    let on = unsafe { SendMessageW(d.hdr.hwndFrom, BM_GETCHECK, None, None) }.0 == 1;
    let text = paint::text_of(d.hdr.hwndFrom);
    let focus = d.uItemState.0 & CDIS_FOCUS.0 != 0;
    let mut r = RECT::default();
    let _ = unsafe { GetClientRect(d.hdr.hwndFrom, &mut r) };
    with(h, |f| {
        if f.look.contrast {
            return None;
        }
        if d.dwDrawStage != CDDS_PREPAINT {
            return Some(LRESULT(CDRF_DODEFAULT as isize));
        }
        let s = f.dpi as f32 / 96.0;
        let (w, hh) = (r.right as f32, r.bottom as f32);
        let mut m = Pixmap::new(r.right as u32, r.bottom as u32)?;
        paint::fill(&mut m, paint::WHITE);
        if focus {
            paint::boxed(&mut m.as_mut(), (0.0, 0.0, w, hh), if tile { 16.0 } else { 10.0 } * s, paint::WHITE, paint::INK, 2.0 * s);
        }
        let (font, ink, area, how);
        if tile {
            let g = 2.5 * s;
            if on {
                paint::boxed(&mut m.as_mut(), (g, g, w - 2.0 * g, hh - 2.0 * g), 14.0 * s, paint::mix(paint::WHITE, paint::ACCENT, 0.12), paint::ACCENT, 2.5 * s);
            }
            if let Some(p) = f.tiles.get((id - CAST) as usize) {
                let mut p = p.clone();
                paint::round_off(&mut p, 12.0 * s);
                m.draw_pixmap(((w - p.width() as f32) / 2.0) as i32, (6.0 * s) as i32, p.as_ref(), &Default::default(), Default::default(), None);
            }
            if on {
                paint::disc(&mut m.as_mut(), w - 17.0 * s, 17.0 * s, 11.0 * s, paint::WHITE);
                paint::mark(&mut m.as_mut(), w - 17.0 * s, 17.0 * s, s, true, &f.look);
            }
            (font, ink, how) = (f.fonts[SMALL], paint::INK, DT_CENTER);
            area = RECT { top: (80.0 * s) as i32, bottom: r.bottom - (4.0 * s) as i32, ..r };
        } else {
            paint::switch(&mut m.as_mut(), w - 50.0 * s, (hh - 24.0 * s) / 2.0, s, on);
            let font_id = if id >= RULE { HEAD } else { STRONG };
            (font, ink, how) = (f.fonts[font_id], if on { paint::INK } else { paint::QUIET }, DT_LEFT);
            area = RECT { left: (4.0 * s) as i32, right: r.right - (54.0 * s) as i32, ..r };
        }
        paint::blit(d.hdc, &m, 0, 0);
        paint::write(d.hdc, &text, font, ink, area, how);
        Some(LRESULT(CDRF_SKIPDEFAULT as isize))
    })
    .flatten()
}

// ---------- answering ----------
fn number(h: HWND, id: i32) -> Option<u32> {
    unsafe { GetDlgItem(h, id) }.ok().and_then(|c| paint::text_of(c).parse().ok())
}

/// Reads one rule's boxes. Empty or silly numbers are left until the box loses focus.
fn read_rule(h: HWND, id: i32) {
    let k = ((id - RULE) / 10) as usize;
    let on = unsafe { IsDlgButtonChecked(h, RULE + 10 * k as i32) } == 1;
    let (every, len, heavy) = (number(h, RULE + 10 * k as i32 + 1), number(h, RULE + 10 * k as i32 + 2), number(h, RULE + 10 * k as i32 + 3));
    app(|a| {
        let r = &mut a.store.settings.rules[k];
        let again = on && !r.on;
        r.on = on;
        if let Some(v) = every.filter(|v| (1..=600).contains(v)) {
            r.every = v;
        }
        if let Some(v) = heavy.filter(|v| (1..=600).contains(v)) {
            r.heavy = v;
        }
        let len = if k == Kind::Walk as usize { len.map(|v| v * 60) } else { len };
        if let Some(v) = len.filter(|v| (5..=3600).contains(v)) {
            r.secs = v;
        }
        if again {
            a.engine.renew(KINDS[k]);
        }
        a.save_settings();
    });
}

/// Shows the number that is really in use.
fn settle(h: HWND, id: i32) {
    let (k, what) = (((id - RULE) / 10) as usize, (id - RULE) % 10);
    let r = app(|a| a.store.settings.rules[k].clone());
    let v = match what {
        1 => r.every,
        2 if k == Kind::Walk as usize => r.secs.div_ceil(60),
        2 => r.secs,
        _ => r.heavy,
    };
    if number(h, id) != Some(v) {
        if let Ok(c) = unsafe { GetDlgItem(h, id) } {
            paint::set_text(c, &v.to_string());
        }
    }
}

/// Minus, plus, or the arrow keys in a number box.
fn nudge(h: HWND, id: i32, up: bool) {
    let (k, what) = ((id - RULE) / 10, (id - RULE) % 10);
    let v = number(h, id).unwrap_or(0);
    let v = nudged(v, up, k == Kind::Walk as i32 && what == 2, what == 2 && k != Kind::Walk as i32);
    if let Ok(c) = unsafe { GetDlgItem(h, id) } {
        paint::set_text(c, &v.to_string());
    }
}

/// Steps of five, or of one when small. A walk's length goes minute by minute.
fn nudged(v: u32, up: bool, ones: bool, secs: bool) -> u32 {
    let (low, high) = if ones { (1, 60) } else if secs { (5, 995) } else { (1, 600) };
    let small = ones || (!secs && (v < 5 || v == 5 && !up));
    let v = match (small, up) {
        (true, true) => v + 1,
        (true, false) => v.saturating_sub(1),
        (_, true) => (v / 5 + 1) * 5,
        (_, false) => (v.max(1) - 1) / 5 * 5,
    };
    v.clamp(low, high)
}

/// Up and down in a number box of our own window. Everything else goes its usual way.
pub fn arrow(m: &MSG) -> bool {
    let up = m.wParam.0 == VK_UP.0 as usize;
    if m.message != WM_KEYDOWN || !(up || m.wParam.0 == VK_DOWN.0 as usize) {
        return false;
    }
    let id = unsafe { GetDlgCtrlID(m.hwnd) };
    let Ok(h) = (unsafe { GetParent(m.hwnd) }) else { return false };
    if !windows().contains(&h) || !(RULE..RULE + 40).contains(&id) || (id - RULE) % 10 == 0 {
        return false;
    }
    nudge(h, id, up);
    true
}

fn go_to(h: HWND, page: Page) {
    stay_on(h, page, 0);
}

/// Like `go_to`, with the keyboard on control `keep` afterwards.
fn stay_on(h: HWND, page: Page, keep: i32) {
    let (kind, n) = match page {
        Page::Tour(n) => (0, n as usize),
        p => (1, TABS.iter().position(|t| t.0 == p).unwrap_or(0)),
    };
    let _ = unsafe { PostMessageW(h, TURN, WPARAM(kind | (keep as usize) << 8), LPARAM(n as isize)) };
}

fn command(h: HWND, id: i32, code: u32) {
    let Some((false, page, built)) = with(h, |f| (f.building, f.page, f.built)) else { return };
    // Fast clicks on plus and minus all count. For every other button the second half of
    // a double click means nothing, or it would undo what the first half did.
    let code = if code == BN_DOUBLECLICKED && (RULE + LESS..RULE + MORE + 40).contains(&id) { BN_CLICKED } else { code };
    if code != BN_CLICKED && !(RULE..RULE + 40).contains(&id) {
        return;
    }
    // The same in the tour, where the second click would land on the button of the next step.
    // "Quit the app" lies where "Start" was.
    let fresh = sense::now() - built;
    if matches!(page, Page::Tour(_)) && [NEXT, BACK, SKIP].contains(&id) && fresh < 300 || id == QUIT && fresh < 600 {
        return;
    }
    let step = if let Page::Tour(n) = page { n } else { 0 };
    match id {
        CLOSE => unsafe {
            let _ = PostMessageW(h, WM_CLOSE, None, None);
        },
        _ if (TAB..TAB + 4).contains(&id) && code == BN_CLICKED => go_to(h, TABS[(id - TAB) as usize].0),
        NEXT if step + 1 < STEPS => go_to(h, Page::Tour(step + 1)),
        NEXT => {
            crate::started();
            go_to(h, Page::Home);
        }
        BACK => go_to(h, Page::Tour(step.saturating_sub(1))),
        SKIP => go_to(h, Page::Tour(SET_UP)),
        TOUR => go_to(h, Page::Tour(0)),
        QUIET => {
            crate::toggle_quiet();
            refresh();
        }
        QUIT => crate::quit(),
        _ if (GO..GO + 4).contains(&id) && code == BN_CLICKED => {
            let i = (id - GO) as usize;
            crate::take(KINDS[i], with(h, |f| f.shown).flatten().map(|s| s[i]));
        }
        EXPORT => export(h),
        LICENCES => {
            // Next to the diary, because a text needs a file to be shown by Windows.
            let file = app(|a| a.store.dir.join("licences.txt"));
            let made = std::fs::create_dir_all(file.parent().unwrap_or(&file)).and_then(|_| std::fs::write(&file, include_str!("../assets/licences.txt")));
            if let Err(e) = made {
                let t = paint::wide(&format!("The file could not be saved: {e}"));
                unsafe { MessageBoxW(h, PCWSTR(t.as_ptr()), w!("Licences"), MB_OK | MB_ICONWARNING) };
                return;
            }
            let d = paint::wide(&file.display().to_string());
            unsafe { ShellExecuteW(h, w!("open"), PCWSTR(d.as_ptr()), None, None, SW_SHOWNORMAL) };
        }
        FOLDER => {
            let dir = app(|a| a.store.dir.clone());
            let _ = std::fs::create_dir_all(&dir);
            // With the last stroke it can only be the folder, never a program of the same name.
            let d = paint::wide(&format!("{}\\", dir.display()));
            unsafe { ShellExecuteW(h, w!("open"), PCWSTR(d.as_ptr()), None, None, SW_SHOWNORMAL) };
        }
        DELETE => {
            let sure = unsafe { MessageBoxW(h, w!("Delete your diary and settings from this computer?\n\nFiles you exported stay where you saved them. The app keeps running with the suggested times, but no longer starts with Windows. This cannot be undone."), w!("Delete everything"), MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) };
            if sure == IDYES {
                let link = startup::set(false);
                let r = app(|a| {
                    a.problem = [None, None];
                    let was = a.store.settings.rules.clone().map(|r| r.on);
                    let r = a.store.delete_all();
                    a.renew(was);
                    r
                });
                let t = paint::wide(&match r {
                    Ok(()) if link.is_err() => "Your diary and settings have been deleted. The app may still start with Windows: switch that off in Settings.".into(),
                    Ok(()) => "Your diary and settings have been deleted.\n\nTo remove the app too: quit it, then delete the file Unbreakables.exe.".into(),
                    Err(e) => format!("Some files could not be deleted: {e}"),
                });
                unsafe { MessageBoxW(h, PCWSTR(t.as_ptr()), w!("Delete everything"), MB_OK) };
                go_to(h, Page::Day);
            }
        }
        _ if (RULE + LESS..RULE + LESS + 40).contains(&id) && code == BN_CLICKED => nudge(h, id - LESS, false),
        _ if (RULE + MORE..RULE + MORE + 40).contains(&id) && code == BN_CLICKED => nudge(h, id - MORE, true),
        STARTUP => {
            let on = unsafe { IsDlgButtonChecked(h, id) } == 1;
            if let Err(e) = startup::set(on) {
                let t = paint::wide(&format!("Windows did not allow this change: {e}"));
                unsafe { MessageBoxW(h, PCWSTR(t.as_ptr()), w!("Start with Windows"), MB_OK | MB_ICONWARNING) };
            }
            if let Ok(c) = unsafe { GetDlgItem(h, id) } {
                unsafe { SendMessageW(c, BM_SETCHECK, WPARAM(startup::is_on() as usize), LPARAM(0)) };
            }
        }
        CHIME | MOVES | DESK => {
            let on = unsafe { IsDlgButtonChecked(h, id) } == 1;
            app(|a| {
                let s = &mut a.store.settings;
                *(match id {
                    CHIME => &mut s.chime,
                    DESK => &mut s.desktop,
                    _ => &mut s.movement,
                }) = on;
                a.save_settings();
            });
            if id == CHIME && on {
                card::ring();
            }
        }
        _ if (CAST..CAST + CASTS).contains(&id) && code == BN_CLICKED => {
            let name = story::CHOICES[(id - CAST) as usize].0;
            let changed = app(|a| {
                let c = a.store.settings.cast != name;
                a.store.settings.cast = name.into();
                a.save_settings();
                c
            });
            if changed {
                stay_on(h, page, id);
            }
        }
        _ if (RULE..RULE + 40).contains(&id) => match ((id - RULE) % 10, code) {
            (0, BN_CLICKED) => {
                read_rule(h, id);
                let k = ((id - RULE) / 10) as usize;
                able(h, k, app(|a| a.store.settings.rules[k].on));
                repaint(h);
            }
            (1..=3, EN_CHANGE) => read_rule(h, id),
            (1..=3, EN_KILLFOCUS) => {
                settle(h, id);
                repaint(h);
            }
            (1..=3, EN_SETFOCUS) => unsafe {
                if let Ok(c) = GetDlgItem(h, id) {
                    let _ = PostMessageW(c, EM_SETSEL, WPARAM(0), LPARAM(-1));
                }
                repaint(h);
            },
            _ => {}
        },
        _ => {}
    }
}

/// Whoever closes the tour before Start would wait for breaks that never come, so ask.
fn may_close(h: HWND) -> bool {
    if app(|a| a.store.settings.toured) {
        return true;
    }
    let ask = w!("Breaks have not started yet.\n\nStart them now, with the settings as they are?\n\nOtherwise nothing will remind you. To set it up later, click the gold coin by the clock.");
    match unsafe { MessageBoxW(h, ask, w!("The Unbreakables"), MB_YESNOCANCEL | MB_ICONQUESTION) } {
        IDYES => {
            crate::started();
            true
        }
        r => r == IDNO,
    }
}

/// What stands between the columns in the user's country, so that a spreadsheet opens the
/// file as a table: a comma, or a semicolon where the comma is in the numbers.
fn between() -> char {
    let mut b = [0u16; 8];
    let n = unsafe { GetLocaleInfoEx(PCWSTR::null(), LOCALE_SLIST, Some(&mut b)) };
    if n == 2 && b[0] == ';' as u16 { ';' } else { ',' }
}

fn export(h: HWND) {
    let mut name = paint::wide("My breaks.csv");
    name.resize(1024, 0);
    let mut o = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: h,
        lpstrFilter: w!("Spreadsheet (*.csv)\0*.csv\0"),
        lpstrFile: PWSTR(name.as_mut_ptr()),
        nMaxFile: name.len() as u32,
        lpstrDefExt: w!("csv"),
        // Otherwise Windows would keep the chosen folder in use for as long as the app runs.
        Flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    if !unsafe { GetSaveFileNameW(&mut o) }.as_bool() {
        return;
    }
    let end = name.iter().position(|c| *c == 0).unwrap_or(0);
    let path = String::from_utf16_lossy(&name[..end]);
    if let Err(e) = std::fs::write(&path, app(|a| a.store.csv(between()))) {
        let t = paint::wide(&format!("The file could not be saved: {e}"));
        unsafe { MessageBoxW(h, PCWSTR(t.as_ptr()), w!("Export"), MB_OK | MB_ICONWARNING) };
    }
}

pub extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                with(h, |f| {
                    let mut r = RECT::default();
                    let _ = GetClientRect(h, &mut r);
                    if let Some(m) = &f.sheet {
                        // Only the rows that have to be drawn: a small change stays a small job.
                        let row = |y: i32| (y + f.scroll).clamp(0, m.height() as i32) as u32;
                        paint::blit_rows(dc, m, row(ps.rcPaint.top), row(ps.rcPaint.bottom), -f.scroll);
                        // Whatever a wide or tall window shows beside the page.
                        for spare in [RECT { left: m.width() as i32, ..r }, RECT { top: m.height() as i32 - f.scroll, ..r }] {
                            if spare.left < spare.right && spare.top < spare.bottom {
                                FillRect(dc, &spare, f.brushes[0]);
                            }
                        }
                    }
                });
                let _ = EndPaint(h, &ps);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_TIMER if wp.0 == MOVE => {
                // Nobody is watching a window behind others.
                if GetForegroundWindow() == h && with(h, |f| f.page).is_some_and(lively) {
                    let dc = GetDC(h);
                    with(h, |f| animate(f, dc));
                    ReleaseDC(h, dc);
                }
                LRESULT(0)
            }
            DM_GETDEFID => crate::enter_presses(),
            TURN => {
                turn(h, if wp.0 & 0xff == 0 { Page::Tour(lp.0 as u8) } else { TABS[lp.0 as usize % TABS.len()].0 }, (wp.0 >> 8) as i32);
                LRESULT(0)
            }
            WM_COMMAND => {
                command(h, (wp.0 & 0xffff) as i32, (wp.0 >> 16) as u32);
                LRESULT(0)
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN | WM_CTLCOLOREDIT => {
                let dc = HDC(wp.0 as _);
                let mut at = RECT::default();
                let _ = GetWindowRect(HWND(lp.0 as _), &mut at);
                let mut at = [POINT { x: at.left, y: at.top }];
                MapWindowPoints(HWND_DESKTOP, h, &mut at);
                with(h, |f| {
                    let known = f.texts.iter().find(|t| t.0 .0 as isize == lp.0);
                    // Number boxes lie in fields of the page's colour; switches lie on cards.
                    let is_box = msg == WM_CTLCOLOREDIT || (RULE..RULE + 40).contains(&GetDlgCtrlID(HWND(lp.0 as _)));
                    let (on, quiet) = known.map_or((if is_box { On::Page } else { On::Paper }, is_box && msg != WM_CTLCOLOREDIT), |t| (t.1, t.2));
                    let (b, c, i) = match on {
                        On::Page => (f.page_back, f.look.ink, 0),
                        On::Band => (f.look.back, f.look.text, 1),
                        On::Paper => (f.look.paper, f.look.ink, 2),
                    };
                    if on == On::Band {
                        SetBkMode(dc, TRANSPARENT);
                        let _ = SetBrushOrgEx(dc, -at[0].x, -at[0].y - f.scroll, None);
                    }
                    SetBkColor(dc, paint::gdi(b));
                    SetTextColor(dc, paint::gdi(if quiet && !f.look.contrast { paint::QUIET } else { c }));
                    LRESULT(f.brushes[i].0 as isize)
                })
                .unwrap_or_else(|| DefWindowProcW(h, msg, wp, lp))
            }
            WM_NOTIFY => {
                let n = &*(lp.0 as *const NMHDR);
                let drawn = if n.code == NM_CUSTOMDRAW { custom(h, &*(lp.0 as *const NMCUSTOMDRAW)) } else { None };
                drawn.unwrap_or_else(|| DefWindowProcW(h, msg, wp, lp))
            }
            WM_DRAWITEM => {
                let d = &*(lp.0 as *const DRAWITEMSTRUCT);
                if let Some((look, back, dpi, page)) = with(h, |f| (Look { text: f.look.ink, ..f.look }, f.page_back, f.dpi, f.page)) {
                    let id = d.CtlID as i32;
                    if let Some(t) = usize::try_from(id - TAB).ok().and_then(|i| TABS.get(i)) {
                        paint::tab(d, &look, t.0 == page, dpi);
                    } else if id > LESS {
                        paint::nudger(d, &look, back, id > MORE, dpi);
                    } else {
                        let on_card = id >= GO || id == QUIET || id == QUIT;
                        paint::button(d, &look, if on_card { look.paper } else { back }, id == NEXT, dpi);
                    }
                }
                LRESULT(1)
            }
            WM_VSCROLL => {
                let (page, now) = (client_height(h), with(h, |f| f.scroll).unwrap_or(0));
                let mut si = SCROLLINFO { cbSize: size_of::<SCROLLINFO>() as u32, fMask: SIF_TRACKPOS, ..Default::default() };
                let _ = GetScrollInfo(h, SB_VERT, &mut si);
                scroll_to(h, match SCROLLBAR_COMMAND((wp.0 & 0xffff) as i32) {
                    SB_LINEUP => now - 40,
                    SB_LINEDOWN => now + 40,
                    SB_PAGEUP => now - page,
                    SB_PAGEDOWN => now + page,
                    SB_THUMBTRACK | SB_THUMBPOSITION => si.nTrackPos,
                    _ => now,
                });
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let d = (wp.0 >> 16) as i16 as i32;
                scroll_to(h, with(h, |f| f.scroll).unwrap_or(0) - d);
                LRESULT(0)
            }
            WM_SIZE => {
                bars(h);
                LRESULT(0)
            }
            // Back from another program or a message: the keyboard is where it was.
            WM_ACTIVATE => {
                let shown = wp.0 >> 16 & 0xffff == 0;
                if wp.0 as u32 & 0xffff != WA_INACTIVE && shown {
                    let c = HWND(with(h, |f| f.focus).unwrap_or(0) as _);
                    if !c.is_invalid() && GetParent(c).is_ok_and(|p| p == h) {
                        let _ = SetFocus(c);
                    } else {
                        settle_focus(h);
                    }
                }
                LRESULT(0)
            }
            // Other colours, or high contrast on or off: the same page once more.
            WM_SYSCOLORCHANGE | WM_THEMECHANGED | WM_SETTINGCHANGE => {
                if msg != WM_SETTINGCHANGE || wp.0 as u32 == SPI_SETHIGHCONTRAST.0 {
                    if let Some((false, page)) = with(h, |f| (f.building, f.page)) {
                        let c = GetFocus();
                        let keep = if GetParent(c).is_ok_and(|p| p == h) { GetDlgCtrlID(c) } else { 0 };
                        stay_on(h, page, keep);
                    }
                }
                DefWindowProcW(h, msg, wp, lp)
            }
            WM_DPICHANGED if crate::dev_dpi().is_none() => {
                let r = &*(lp.0 as *const RECT);
                with(h, |f| {
                    f.real = (wp.0 & 0xffff) as u32;
                    f.cast.clear();
                });
                let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                let dpi = suit(h, (wp.0 & 0xffff) as u32);
                with(h, |f| f.dpi = dpi);
                build(h);
                fit(h, false);
                LRESULT(0)
            }
            WM_CLOSE => {
                if may_close(h) {
                    let _ = DestroyWindow(h);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                forget_names(h);
                let f = FORMS.with(|v| {
                    let mut v = v.borrow_mut();
                    v.iter().position(|f| f.hwnd == h).map(|i| v.remove(i))
                });
                if let Some(f) = f {
                    for x in f.fonts {
                        let _ = DeleteObject(x);
                    }
                    for b in f.brushes {
                        let _ = DeleteObject(b);
                    }
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(h, msg, wp, lp),
        }
    }
}

/// For the tray menu: "Eyes: look far away for 20 seconds".
pub fn menu_name(k: Kind) -> String {
    let secs = app(|a| a.store.settings.rules[k as usize].secs);
    format!("{}: {}", story_name(k), heading(k, secs))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::default_rules;

    #[test]
    fn minus_and_plus() {
        let min = |v, up| nudged(v, up, false, false);
        assert_eq!([min(20, true), min(20, false), min(22, true), min(22, false), min(5, false), min(5, true), min(4, true), min(1, false), min(600, true)], [25, 15, 25, 20, 4, 10, 5, 1, 600]);
        assert_eq!([nudged(5, true, true, false), nudged(1, false, true, false), nudged(60, true, true, false)], [6, 1, 60]);
        assert_eq!([nudged(20, true, false, true), nudged(5, false, false, true), nudged(0, true, false, true)], [25, 5, 5]);
    }

    #[test]
    fn rules_in_plain_words() {
        let mut r = default_rules();
        assert_eq!(KINDS.map(|k| in_words(k, &r[k as usize])), ["Every 20 minutes, for 20 seconds", "Every 50 minutes, or 40 if busy, for 5 minutes", "Every 60 minutes at the desk", "After 25 busy minutes, for 40 seconds"]);
        r[1].heavy = 50;
        r[1].secs = 60;
        r[0].every = 1;
        r[2].on = false;
        assert_eq!(in_words(Kind::Walk, &r[1]), "Every 50 minutes, for 1 minute");
        assert_eq!(in_words(Kind::Eyes, &r[0]), "Every minute, for 20 seconds");
        assert_eq!(in_words(Kind::Water, &r[2]), "Off");
        assert_eq!(next_line(Kind::Water, &r[2], None, false), "Off");
        assert_eq!(next_line(Kind::Eyes, &r[0], Some(1), false), "In about 1 minute");
        assert_eq!(next_line(Kind::Stretch, &r[3], Some(3), false), "After 3 more busy minutes");
        // "In 5 min" means five ordinary minutes.
        assert_eq!(next_line(Kind::Stretch, &r[3], Some(5), true), "In about 5 minutes");
    }

    /// Common screens: width, height, scale. The taskbar takes 48, the title about 39.
    #[test]
    fn pages_fit_the_screen() {
        for (w, h, scale) in [(1366, 768, 100), (1366, 768, 125), (1366, 768, 150), (1366, 768, 175), (1366, 768, 200), (1280, 720, 150), (1280, 800, 200), (1920, 1080, 100), (1920, 1080, 150), (1920, 1080, 175), (1920, 1080, 200), (1920, 1200, 200), (2880, 1800, 200), (3840, 2160, 200)] {
            let real = 96 * scale / 100;
            let px = |v: u32| (v * real / 96) as i32;
            let (wide, tall) = (w - px(4), h - px(48) - px(39));
            let dpi = suited(real, wide, tall, px(17));
            let (pw, ph) = ((W * dpi as f32 / 96.0) as i32, (H * dpi as f32 / 96.0) as i32);
            let scrolls = ph > tall;
            assert!(pw + if scrolls { px(17) } else { 0 } <= wide, "{w} x {h} at {scale}%: {pw} of {wide}");
            assert!(dpi <= real && (!scrolls || dpi <= (real * 4).div_ceil(5)));
            // The usual laptops need no scrolling at all.
            if ![(768, 150), (768, 175), (768, 200), (720, 150), (800, 200)].contains(&(h, scale)) && (h, scale) != (1080, 200) {
                assert!(!scrolls, "{w} x {h} at {scale}% scrolls");
            }
        }
    }
}
