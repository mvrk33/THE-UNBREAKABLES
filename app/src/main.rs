//! The Unbreakables. Take breaks. Don't break.
//! A tray program: once a second it asks `sense` how things are, lets `engine`
//! decide. When it is a good moment a character from `pet` comes in, and its speech
//! bubble from `card` asks.

#![cfg_attr(not(test), windows_subsystem = "windows")]
#![cfg_attr(test, allow(dead_code))]

mod card;
mod engine;
mod film;
mod forms;
mod paint;
mod pet;
mod puppet;
mod sense;
mod startup;
mod store;
mod story;

use engine::{Engine, Event, Input, Kind, KINDS};
use forms::Page;
use std::cell::RefCell;
use store::Store;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::HBRUSH;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{WTSRegisterSessionNotification, WTSUnRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::{InitCommonControlsEx, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct App {
    pub store: Store,
    pub engine: Engine,
    pub turns: [usize; 4],
    /// The settings, and the diary, could not be saved.
    pub problem: [Option<String>; 2],
    pub locked: bool,
    /// When it was locked, or last checked.
    locked_at: u64,
    pub quiet_until: u64,
    icon: HICON,
    window: HWND,
    /// A break is due and its character is on the way in: since when, and until when the
    /// bubble may wait for a pause in typing.
    coming: Option<(Kind, u64, u64)>,
    guest: usize,
    /// How many breaks were started on Home.
    asked: std::collections::HashMap<&'static str, usize>,
    /// The icon is by the clock.
    in_tray: bool,
}

impl App {
    pub fn save_settings(&mut self) {
        self.problem[0] = self.store.save_settings().err().map(|e| format!("Your settings could not be saved: {e}"));
    }
    pub fn record(&mut self, k: Kind, how: &str) {
        self.problem[1] = self.store.record(k, how).err().map(|e| format!("Your diary could not be saved: {e}"));
    }
    /// Once more, if the last time went wrong.
    pub fn save_again(&mut self) {
        if self.problem[0].is_some() {
            self.save_settings();
        }
        if self.problem[1].is_some() {
            self.problem[1] = self.store.save_diary().err().map(|e| format!("Your diary could not be saved: {e}"));
        }
    }
    /// Breaks that have been switched on since `was` start a new round.
    pub fn renew(&mut self, was: [bool; 4]) {
        for k in KINDS {
            if !was[k as usize] && self.store.settings.rules[k as usize].on {
                self.engine.renew(k);
            }
        }
    }
    /// What the user should know about their files. Shown in My day and Settings.
    pub fn trouble(&self) -> Option<String> {
        self.problem.iter().flatten().chain(&self.store.news).next().cloned()
    }
}

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

/// Short access to the shared state. Never open, close or message windows inside `f`.
pub fn app<R>(f: impl FnOnce(&mut App) -> R) -> R {
    APP.with(|a| f(a.borrow_mut().as_mut().expect("app is running")))
}

pub fn instance() -> HINSTANCE {
    unsafe { GetModuleHandleW(None) }.map(|m| m.into()).unwrap_or_default()
}

// Developer switches exist only in builds made with `--features dev`.
#[cfg(feature = "dev")]
fn dev(name: &str) -> Option<String> {
    let mut a = std::env::args();
    a.by_ref().find(|x| x == name)?;
    a.next()
}
#[cfg(not(feature = "dev"))]
fn dev(_: &str) -> Option<String> {
    None
}
pub fn dev_dpi() -> Option<u32> {
    dev("--dpi")?.parse().ok()
}
pub fn dev_hidden() -> bool {
    dev("--shot").filter(|_| dev("--asis").is_none()).or(dev("--offscreen")).or(dev("--live")).or(dev("--pet")).or(dev("--visit")).is_some()
}

const TRAY: u32 = WM_APP + 1;
/// Sent by a second copy of the app before it ends.
const HELLO: u32 = WM_APP + 2;
const TICK: usize = 1;

const MENU_ANSWER: usize = 1;
const MENU_OPEN: usize = 2;
const MENU_QUIET: usize = 4;
const MENU_QUIT: usize = 6;
const MENU_AWAY: usize = 7;
const MENU_GUEST: usize = 8;
const MENU_BREAK: usize = 10;

fn tray(h: HWND, what: NOTIFY_ICON_MESSAGE) {
    let tip = if app(|a| a.store.settings.toured) { "The Unbreakables: take breaks, don't break" } else { "The Unbreakables: breaks have not started yet. Click to set them up." };
    let mut n = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP, uCallbackMessage: TRAY, hIcon: app(|a| a.icon), ..Default::default() };
    for (d, s) in n.szTip.iter_mut().zip(tip.encode_utf16()) {
        *d = s;
    }
    n.Anonymous.uVersion = NOTIFYICON_VERSION_4;
    unsafe {
        // It may be there already: then it only has to be brought up to date.
        let done = Shell_NotifyIconW(what, &n).as_bool() || what == NIM_ADD && Shell_NotifyIconW(NIM_MODIFY, &n).as_bool();
        if what == NIM_ADD {
            app(|a| a.in_tray = done);
            let _ = Shell_NotifyIconW(NIM_SETVERSION, &n);
        }
    }
}

/// The user pressed Start.
pub fn started() {
    app(|a| {
        // The time on the first tour was not desk time, and not time away. Whoever looks at
        // the tour again keeps the timers.
        if !std::mem::replace(&mut a.store.settings.toured, true) {
            a.engine = Engine::default();
        }
        a.save_settings();
    });
    sense::watch_calls();
    tray(app(|a| a.window), NIM_MODIFY);
}

/// `at`: where the icon is, when Windows says so.
fn menu(h: HWND, at: Option<(i32, i32)>) {
    let now = sense::now();
    let (quiet, held) = app(|a| (a.quiet_until > now, a.engine.held && a.quiet_until <= now));
    let names = KINDS.map(forms::menu_name);
    unsafe {
        let (Ok(m), Ok(sub)) = (CreatePopupMenu(), CreatePopupMenu()) else { return };
        let add = |m: HMENU, flags: MENU_ITEM_FLAGS, id: usize, t: &str| {
            let t = paint::wide(t);
            let _ = AppendMenuW(m, flags, id, PCWSTR(t.as_ptr()));
        };
        if held {
            add(m, MF_STRING | MF_GRAYED, 0, "Call or full screen: a break is waiting");
        }
        if card::is_open() || app(|a| a.coming.is_some()) {
            add(m, MF_STRING, MENU_ANSWER, "&Go to the break");
        }
        if let Some(who) = pet::name() {
            add(m, MF_STRING, MENU_AWAY, &format!("&Send {who} away"));
        }
        for (i, n) in names.iter().enumerate() {
            add(sub, MF_STRING, MENU_BREAK + i, n);
        }
        add(m, MF_STRING, MENU_OPEN, "&Open The Unbreakables");
        let _ = SetMenuDefaultItem(m, MENU_OPEN as u32, 0);
        add(m, MF_POPUP, sub.0 as usize, "Take a &break now");
        if !card::is_open() && pet::window().is_none() && may_move() && !sense::presenting() && !sense::in_call() {
            add(m, MF_STRING, MENU_GUEST, "S&how me a character");
        }
        add(m, MF_STRING | if quiet { MF_CHECKED } else { MF_UNCHECKED }, MENU_QUIET, "&Pause breaks for 1 hour");
        add(m, MF_SEPARATOR, 0, "");
        add(m, MF_STRING, MENU_QUIT, "&Quit");
        let (x, y) = at.unwrap_or_else(sense::pointer);
        // Needed so that the menu closes when the user clicks elsewhere.
        let _ = SetForegroundWindow(h);
        let id = TrackPopupMenuEx(m, (TPM_RETURNCMD | TPM_RIGHTBUTTON).0, x, y, h, None).0 as usize;
        let _ = PostMessageW(h, WM_NULL, None, None);
        let _ = DestroyMenu(m);
        chosen(id);
    }
}

/// Enter presses the button that has the keyboard. Our buttons draw themselves, so Windows
/// does not know which one that is and would always press the first.
pub fn enter_presses() -> LRESULT {
    const HAS_ONE: isize = 0x534b;
    match unsafe { GetDlgCtrlID(windows::Win32::UI::Input::KeyboardAndMouse::GetFocus()) } {
        id if id > 0 => LRESULT(HAS_ONE << 16 | id as isize),
        _ => LRESULT(0),
    }
}

fn chosen(id: usize) {
    match id {
        MENU_ANSWER => {
            if let Some((k, ..)) = app(|a| a.coming) {
                bring(k);
            }
            card::focus();
        }
        MENU_AWAY => send_away(),
        // A break may have come while the menu was open.
        MENU_GUEST if card::is_open() || pet::window().is_some() => {}
        MENU_GUEST => {
            let n = app(|a| {
                a.guest += 1;
                a.guest
            });
            pet::visit(GUESTS[n % GUESTS.len()], true);
        }
        MENU_OPEN => forms::open(Page::Home),
        MENU_QUIET => toggle_quiet(),
        MENU_QUIT => quit(),
        _ if (MENU_BREAK..MENU_BREAK + 4).contains(&id) => take(KINDS[id - MENU_BREAK], None),
        _ => {}
    }
}

pub fn toggle_quiet() {
    app(|a| {
        let now = sense::now();
        a.quiet_until = if a.quiet_until > now { 0 } else { now + 3_600_000 };
        // Whether a break waits for a call is found out anew at the next tick.
        a.engine.held = false;
    });
}

/// Ends the app once the current click has been dealt with.
pub fn quit() {
    unsafe {
        let _ = PostMessageW(app(|a| a.window), WM_CLOSE, None, None);
    }
}

/// A break the user asked for. They came by mouse or keyboard, so the bubble may have the focus.
/// On Home they clicked below the picture of `who`: that one comes, and it uses up no turn.
pub fn take(k: Kind, who: Option<&'static story::Person>) {
    if card::is_on(k, who) {
        return card::focus();
    }
    card::shut();
    app(|a| {
        a.coming = None;
        a.engine.opened(k)
    });
    let mode = if k == Kind::Water { card::Mode::Offer } else { card::Mode::Guide };
    let open = match who {
        Some(p) => {
            let n = app(|a| {
                let n = a.asked.entry(&p.id).or_insert(0);
                *n += 1;
                *n
            });
            card::show_with(k, mode, p, n)
        }
        None => card::show(k, mode),
    };
    if open {
        card::focus();
    } else {
        app(|a| a.engine.missed(sense::now()));
    }
}

fn tick() {
    let now = sense::now();
    // After a slow start of Windows the place by the clock may not have been ready.
    if !app(|a| a.in_tray) {
        tray(app(|a| a.window), NIM_ADD);
    }
    if now / 1000 % 10 == 0 {
        app(|a| {
            // The file is free again: what was written down meanwhile goes into it.
            let was = a.store.settings.rules.clone().map(|r| r.on);
            if a.store.look_again() {
                a.renew(was);
                a.problem = [None, Some(String::new())];
            }
            a.save_again();
        });
    }
    // Nothing starts before the user has seen what is set and pressed Start.
    if !app(|a| a.store.settings.toured) {
        return;
    }
    // If Windows' word that the computer was unlocked never arrived, ask again, or
    // the app would stay silent for good.
    if app(|a| a.locked && now - a.locked_at > 5_000) {
        let open = sense::unlocked();
        app(|a| (a.locked, a.locked_at) = (!open, now));
    }
    let busy = sense::presenting() || sense::in_call();
    let events = app(|a| {
        let i = Input { now, idle: sense::idle(), locked: a.locked, call: busy, busy: busy || now < a.quiet_until };
        let rules = a.store.settings.rules.clone();
        a.engine.tick(i, &rules)
    });
    #[cfg(feature = "dev")]
    devtools::note(&events);
    for e in events {
        match e {
            Event::Offer(k) => {
                // The last goodbye, if someone still has the keyboard on it.
                card::shut();
                // The character for this break comes in, and then its bubble opens.
                let who = app(|a| story::next(&a.store.settings.cast, k, a.turns[k as usize]).0);
                if may_walk_in() && film::exists(&who.id) && pet::visit(&who.id, false) {
                    // The app may already have waited for a pause as long as it should.
                    app(|a| a.coming = Some((k, now, a.engine.due_since + engine::WAIT_FOR_LULL)));
                } else {
                    bring(k);
                }
            }
            Event::Withdraw => {
                app(|a| a.coming = None);
                if !card::is_open() {
                    pet::leave();
                }
                card::withdraw();
            }
            Event::Walked => app(|a| {
                if a.store.settings.rules[Kind::Walk as usize].on {
                    a.record(Kind::Walk, "away from the desk");
                }
            }),
        }
    }
    if let Some((k, since, until)) = app(|a| a.coming) {
        // Whatever happens to it, the prompt still comes.
        let gone = pet::window().is_none() || !may_walk_in();
        let late = until.max(since + 45_000);
        // In the middle of a leap it may land first.
        if now > late + if pet::airborne() { 6_000 } else { 0 } || gone && calm(until) {
            bring(k);
        } else if gone {
            pet::leave();
        }
    } else if busy || app(|a| a.locked) {
        card::cut_short();
        if !card::is_open() {
            pet::leave();
        }
    }
    if !may_move() {
        pet::freeze();
    }
    forms::refresh();
}

/// The order in which they come when someone asks to see one.
const GUESTS: [&str; 10] = ["cat", "jetstride", "eagle", "stormwell", "dog", "farglow", "daybreak", "elephant", "skyline", "timeout"];

fn may_move() -> bool {
    app(|a| a.store.settings.movement) && paint::movement_allowed()
}
fn may_walk_in() -> bool {
    app(|a| a.store.settings.desktop) && may_move()
}

/// A good moment for the bubble: a pause in input, or it has waited long enough.
fn calm(until: u64) -> bool {
    sense::idle() >= engine::LULL || sense::now() >= until
}

/// Shows the prompt for a break that is due.
fn bring(k: Kind) {
    app(|a| a.coming = None);
    if !card::show(k, card::Mode::Offer) {
        app(|a| a.engine.missed(sense::now()));
    }
}

/// The character has shown what it can do, or has left the screen.
pub fn visit_over() {
    match app(|a| a.coming) {
        Some((k, _, until)) if calm(until) => bring(k),
        Some(_) => pet::linger(),
        None => pet::leave(),
    }
}

/// The user closed it. That is "Can't now", or the end of a break that has begun.
pub fn send_away() {
    if card::is_open() {
        return card::dismiss();
    }
    pet::leave();
    app(|a| {
        if let Some((k, ..)) = a.coming.take() {
            a.engine.answer(k, engine::Answer::No, sense::now());
        }
    });
}

extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    thread_local!(static RESTARTED: u32 = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
    unsafe {
        match msg {
            WM_TIMER if wp.0 == TICK => tick(),
            TRAY => {
                let e = (lp.0 & 0xffff) as u32;
                if e == NIN_SELECT | 1 && card::is_open() {
                    // By keyboard: this is the short way to a break that is asking.
                    card::focus();
                } else if e == NIN_SELECT || e == NIN_SELECT | 1 {
                    forms::open(Page::Home);
                } else if e == WM_CONTEXTMENU {
                    menu(h, Some(((wp.0 & 0xffff) as i16 as i32, (wp.0 >> 16 & 0xffff) as i16 as i32)));
                }
            }
            HELLO => forms::open(Page::Home),
            WM_WTSSESSION_CHANGE => match wp.0 as u32 {
                WTS_SESSION_LOCK => app(|a| (a.locked, a.locked_at) = (true, sense::now())),
                WTS_SESSION_UNLOCK => app(|a| a.locked = false),
                _ => {}
            },
            WM_DESTROY => {
                pet::leave();
                card::close();
                app(App::save_again);
                tray(h, NIM_DELETE);
                let _ = WTSUnRegisterSessionNotification(h);
                PostQuitMessage(0);
            }
            // Explorer restarted: put the icon back.
            m if m == RESTARTED.with(|r| *r) => tray(h, NIM_ADD),
            _ => return DefWindowProcW(h, msg, wp, lp),
        }
        LRESULT(0)
    }
}

fn register(class: PCWSTR, f: WNDPROC, icon: HICON) {
    unsafe {
        let c = WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: f, hInstance: instance(), hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), hIcon: icon, hIconSm: icon, hbrBackground: HBRUSH::default(), lpszClassName: class, ..Default::default() };
        RegisterClassExW(&c);
    }
}

fn main() {
    unsafe {
        // One copy at a time. A second start asks the first one to open its window.
        let _one = CreateMutexW(None, true, w!("Local\\UnbreakablesOneCopy"));
        if GetLastError() == ERROR_ALREADY_EXISTS && dev("--data").is_none() {
            if by_itself() {
                return;
            }
            if let Ok(first) = FindWindowW(w!("UnbreakablesMain"), None) {
                let mut id = 0;
                GetWindowThreadProcessId(first, Some(&mut id));
                let _ = AllowSetForegroundWindow(id);
                let _ = PostMessageW(first, HELLO, None, None);
            }
            return;
        }
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _ = InitCommonControlsEx(&INITCOMMONCONTROLSEX { dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32, dwICC: ICC_STANDARD_CLASSES });
        let small = GetSystemMetrics(SM_CXSMICON).max(16) as u32;
        let store = Store::open(dev("--data").map(Into::into).unwrap_or_else(store::folder));
        let icon = paint::icon(&paint::coin(small));
        // Another character and another line first on each day of the month.
        let day = store::stamp().0[8..].parse().unwrap_or(0);
        APP.with(|a| *a.borrow_mut() = Some(App { store, engine: Engine::default(), turns: [day; 4], problem: [None, None], locked: false, locked_at: 0, quiet_until: 0, icon, window: HWND::default(), coming: None, guest: 0, asked: Default::default(), in_tray: false }));
        let big = paint::icon(&paint::coin(GetSystemMetrics(SM_CXICON).max(32) as u32));
        register(w!("UnbreakablesMain"), Some(wndproc), big);
        register(card::CLASS, Some(card::wndproc), big);
        register(forms::CLASS, Some(forms::wndproc), big);
        register(pet::CLASS, Some(pet::wndproc), big);
        let Ok(h) = CreateWindowExW(Default::default(), w!("UnbreakablesMain"), w!("The Unbreakables"), WS_OVERLAPPED, 0, 0, 0, 0, None, None, instance(), None) else { return };
        app(|a| a.window = h);
        #[cfg(feature = "dev")]
        if dev_run(h) {
            return;
        }
        begin(h);
        run();
    }
}

/// Icon by the clock, lock messages, call watching, the one-second timer and the window.
fn begin(h: HWND) {
    tray(h, NIM_ADD);
    unsafe {
        let _ = WTSRegisterSessionNotification(h, NOTIFY_FOR_THIS_SESSION);
        // Not before the user has read what the app can notice.
        if app(|a| a.store.settings.toured) {
            sense::watch_calls();
        }
        SetTimer(h, TICK, 1000, None);
    }
    startup::mend();
    // Started by Windows, it only takes its place by the clock.
    if !(by_itself() && app(|a| a.store.settings.toured)) {
        forms::open(Page::Home);
    }
}

/// Whether the shortcut in the Startup folder started the app.
fn by_itself() -> bool {
    std::env::args().any(|a| a == startup::TRAY_ONLY)
}

/// Enter held down presses one button, not one after the other: Windows marks the repeats.
fn held_enter(m: &MSG) -> bool {
    m.message == WM_KEYDOWN && m.wParam.0 == 0x0d && m.lParam.0 >> 30 & 1 == 1
}

fn run() {
    let mut m = MSG::default();
    unsafe {
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if held_enter(&m) {
                continue;
            }
            let ours = forms::arrow(&m) || forms::windows().into_iter().chain(card::window()).any(|w| IsDialogMessageW(w, &m).as_bool());
            if !ours {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            forms::follow_focus();
        }
    }
}

#[cfg(feature = "dev")]
mod devtools;
#[cfg(feature = "dev")]
use devtools::dev_run;
