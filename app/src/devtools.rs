//! Pictures and checks of the real windows, off screen. Not in the released app.
//!   --data DIR --shot FILE.png --show offer:eyes|guide:walk|done:water|later:eyes|intro|day|settings [--dpi 192] [--wait MS]
//!     with --asis 1: on the screen, exactly as it stands there
//!     breaks: --stand X puts the character there, --whole 1 shows the full width of the screen
//!   --data DIR --check REPORT.txt
//!   --data DIR --fit REPORT.txt     whether all words fit, and what is left behind
//!   --data DIR --cost REPORT.txt    processor use of an open bubble with its character

use crate::engine::{Kind, KINDS};
use crate::forms::Page;
use crate::{app, card, dev, forms, paint, sense};
use tiny_skia::Pixmap;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, IsWindowEnabled, SetFocus};
use windows::Win32::UI::Shell::{Shell_NotifyIconGetRect, NIM_DELETE, NIN_SELECT, NOTIFYICONIDENTIFIER};
use windows::Win32::UI::WindowsAndMessaging::*;

thread_local!(static NOTES: std::cell::RefCell<(u32, String)> = const { std::cell::RefCell::new((0, String::new())) });

/// Counts the app's one-second checks and keeps what they decided.
pub fn note(events: &[crate::engine::Event]) {
    NOTES.with(|n| {
        let mut n = n.borrow_mut();
        n.0 += 1;
        if !events.is_empty() {
            let line = format!("     check {} at {}: {events:?}\n", n.0, sense::now());
            n.1 += &line;
        }
    });
}

pub fn pump(ms: u64) {
    let end = sense::now() + ms;
    let mut m = MSG::default();
    while sense::now() < end {
        unsafe {
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

fn snap(h: HWND, file: &str) {
    shoot(h).save_png(file).unwrap();
}

fn shoot(h: HWND) -> Pixmap {
    unsafe {
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        let (w, hh) = (r.right - r.left, r.bottom - r.top);
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, w, hh);
        SelectObject(dc, bmp);
        let _ = PrintWindow(h, dc, PRINT_WINDOW_FLAGS(if dev("--asis").is_some() { 2 } else { 0 }));
        let mut bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: w, biHeight: -hh, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut m = Pixmap::new(w as u32, hh as u32).unwrap();
        GetDIBits(dc, bmp, 0, hh as u32, Some(m.data_mut().as_mut_ptr() as _), &mut bi, DIB_RGB_COLORS);
        for p in m.data_mut().chunks_exact_mut(4) {
            p.swap(0, 2);
            p[3] = 255;
        }
        let _ = (DeleteDC(dc), DeleteObject(bmp), ReleaseDC(None, screen));
        m
    }
}

/// Character and bubble together, as they stand on the screen, on a plain desktop with
/// a strip of taskbar. `whole` shows the full width of the screen.
fn scene(whole: bool) -> Pixmap {
    let bubble = card::picture();
    let pet = crate::pet::canvas();
    let (x, y) = pet.as_ref().map(|p| (p.1 + p.0.width() as i32 / 2, p.2)).unwrap_or(sense::pointer());
    let area = crate::pet::screen(x, y).0;
    let mut boxes = vec![];
    boxes.extend(pet.as_ref().map(|(m, x, y)| (*x, *y, x + m.width() as i32, y + m.height() as i32)));
    boxes.extend(bubble.as_ref().map(|(m, (x, y), ..)| (*x, *y, x + m.width() as i32, y + m.height() as i32)));
    let mut r = boxes.iter().fold((i32::MAX, i32::MAX, i32::MIN, area.bottom), |r, b| (r.0.min(b.0), r.1.min(b.1), r.2.max(b.2), r.3));
    (r.0, r.1, r.2) = (r.0.max(area.left), r.1.max(area.top), r.2.min(area.right));
    if whole {
        (r.0, r.2) = (area.left, area.right);
    }
    let bar = 40;
    let mut m = Pixmap::new((r.2 - r.0) as u32, (r.3 - r.1 + bar) as u32).unwrap();
    paint::fill(&mut m, (0x7f, 0xa3, 0xbd));
    let (w, h) = (m.width() as f32, m.height() as f32);
    paint::bar(&mut m.as_mut(), 0.0, h - bar as f32, w, bar as f32, (0xe9, 0xec, 0xf1));
    let mut lay = |p: &Pixmap, x: i32, y: i32| m.draw_pixmap(x - r.0, y - r.1, p.as_ref(), &Default::default(), Default::default(), None);
    if let Some((p, x, y)) = &pet {
        lay(p, *x, *y);
    }
    if let Some((p, (x, y), hwnd, inset)) = &bubble {
        lay(p, *x, *y);
        let mut front = shoot(*hwnd);
        // Only what the shape of the window lets through.
        unsafe {
            let shape = CreateRectRgn(0, 0, 0, 0);
            let _ = GetWindowRgn(*hwnd, shape);
            let w = front.width() as usize;
            for (i, p) in front.data_mut().chunks_exact_mut(4).enumerate() {
                if !PtInRegion(shape, (i % w) as i32, (i / w) as i32).as_bool() {
                    p.fill(0);
                }
            }
            let _ = DeleteObject(shape);
        }
        lay(&front, x + inset, y + inset);
    }
    m
}

fn kind(s: &str) -> Kind {
    KINDS.into_iter().find(|k| k.id() == s).expect("eyes, walk, water or stretch")
}

fn press(h: HWND, id: i32) {
    unsafe {
        let b = GetDlgItem(h, id).unwrap();
        SendMessageW(b, WM_LBUTTONDOWN, WPARAM(1), LPARAM(5 | 5 << 16));
        SendMessageW(b, WM_LBUTTONUP, WPARAM(0), LPARAM(5 | 5 << 16));
    }
}

/// How many pixels of a window differ on the screen from what they are after everything
/// in it has been drawn afresh. More than a few: something old was left standing.
fn stale(h: HWND) -> usize {
    let seen = || unsafe {
        let mut r = RECT::default();
        let _ = GetClientRect(h, &mut r);
        let from = GetDCEx(h, None, DCX_CACHE);
        let dc = CreateCompatibleDC(from);
        let bmp = CreateCompatibleBitmap(from, r.right, r.bottom);
        SelectObject(dc, bmp);
        let _ = BitBlt(dc, 0, 0, r.right, r.bottom, from, 0, 0, SRCCOPY);
        let mut bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: r.right, biHeight: -r.bottom, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut v = vec![0u8; (r.right * r.bottom * 4) as usize];
        GetDIBits(dc, bmp, 0, r.bottom as u32, Some(v.as_mut_ptr() as _), &mut bi, DIB_RGB_COLORS);
        let _ = (DeleteDC(dc), DeleteObject(bmp), ReleaseDC(h, from));
        v
    };
    let a = seen();
    unsafe {
        let _ = RedrawWindow(h, None, None, RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW);
    }
    let b = seen();
    // An empty picture would prove nothing.
    if b.iter().all(|c| *c == b[0]) {
        return usize::MAX;
    }
    a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) > 24)).count()
}

/// Enter on a button, by the way a real key takes.
fn enter(h: HWND, id: i32) {
    unsafe {
        let b = GetDlgItem(h, id).unwrap();
        let _ = SetFocus(b);
        let m = MSG { hwnd: b, message: WM_KEYDOWN, wParam: WPARAM(0x0d), lParam: LPARAM(1), ..Default::default() };
        let _ = IsDialogMessageW(h, &m);
    }
}

fn check(file: &str) {
    let mut out = String::new();
    let mut ok = |good: bool, what: &str| out += &format!("{} {what}\n", if good { "ok  " } else { "FAIL" });
    let front = unsafe { GetForegroundWindow() };
    let count = |k: Kind| app(|a| a.store.today().iter().filter(|e| e.kind == k).count());

    card::show(Kind::Water, card::Mode::Offer);
    let h = card::window().unwrap();
    pump(300);
    ok(unsafe { GetForegroundWindow() } != h, "a new prompt does not take the focus");
    ok(crate::pet::hosts(), "its character stands beside it");
    press(h, 1);
    pump(300);
    ok(unsafe { GetForegroundWindow() } != h, "clicking its button does not take the focus either");
    // Whoever sits at the computer may switch windows meanwhile; what counts is that none of ours comes to the front.
    let now = unsafe { GetForegroundWindow() };
    let mut whose = 0;
    unsafe { GetWindowThreadProcessId(now, Some(&mut whose)) };
    ok(front == now || whose != std::process::id(), &format!("none of our windows came to the front; the one in front is the same: {}", front == now));
    ok(count(Kind::Water) == 1, "\"I drank\" is written down");
    pump(300);
    press(h, 2);
    pump(100);
    ok(!card::is_open(), "Close closes");
    let t = sense::now();
    while crate::pet::window().is_some() && sense::now() - t < 12_000 {
        pump(50);
    }
    ok(crate::pet::window().is_none(), &format!("and the character goes off by itself, in {:.1} s", (sense::now() - t) as f32 / 1000.0));

    // The second half of a double click lands on whatever button is there by then.
    card::show(Kind::Walk, card::Mode::Offer);
    let h = card::window().unwrap();
    press(h, 1);
    press(h, 2);
    pump(100);
    ok(card::is_on(Kind::Walk, None) && count(Kind::Walk) == 0, "a double click on \"Let's go\" does not end the break at once");
    card::close();
    card::show(Kind::Walk, card::Mode::Offer);
    let h = card::window().unwrap();
    press(h, 2);
    press(h, 2);
    pump(100);
    ok(card::is_open() && count(Kind::Walk) == 0, "a double click on \"Can't now\" leaves the goodbye there to read");
    card::close();

    app(|a| {
        a.store.settings.rules[Kind::Eyes as usize].secs = 5;
        a.store.settings.chime = false;
    });
    card::show(Kind::Eyes, card::Mode::Offer);
    let h = card::window().unwrap();
    press(h, 1);
    let t = sense::now();
    let clock = |h: HWND| unsafe { paint::text_of(GetDlgItem(h, 14).unwrap()) };
    let mut seen = vec![];
    let (from, mut moved) = (sense::pointer(), false);
    while count(Kind::Eyes) == 0 && sense::now() - t < 30_000 {
        pump(50);
        moved |= sense::pointer() != from;
        let c = clock(h);
        if seen.last() != Some(&c) {
            seen.push(c);
        }
    }
    let took = sense::now() - t;
    ok(count(Kind::Eyes) == 1 && took >= 4_900, &format!("a guided break runs its full time ({took} ms) and is written down; the mouse was moved meanwhile: {moved}"));
    ok(seen.first().is_some_and(|c| c == "0:05") && seen.iter().any(|c| c == "0:01"), "the clock counts down");
    card::close();

    card::show(Kind::Stretch, card::Mode::Offer);
    let h = card::window().unwrap();
    press(h, 3);
    pump(100);
    ok(unsafe { paint::text_of(GetDlgItem(h, 13).unwrap()) }.contains("5 minutes") && count(Kind::Stretch) == 0, "\"In 5 min\" records nothing");
    card::show(Kind::Stretch, card::Mode::Offer);
    let h = card::window().unwrap();
    press(h, 2);
    pump(100);
    ok(unsafe { paint::text_of(GetDlgItem(h, 13).unwrap()) }.contains("fine") && count(Kind::Stretch) == 0, "\"Can't now\" is fine");
    card::close();

    // What is on the screen after each change is what belongs there, and nothing older.
    let mut left = vec![];
    for k in KINDS {
        for (first, last) in [(1, 2), (2, 2), (3, 2)] {
            card::show(k, card::Mode::Offer);
            let h = card::window().unwrap();
            pump(150);
            left.push((format!("{k:?} prompt"), stale(h)));
            press(h, first);
            pump(150);
            left.push((format!("{k:?} after button {first}"), stale(h)));
            if first == 1 && k != Kind::Water {
                press(h, last);
                pump(150);
                left.push((format!("{k:?} goodbye"), stale(h)));
            }
            card::close();
        }
    }
    let bad: Vec<_> = left.iter().filter(|l| l.1 > 60).collect();
    ok(bad.is_empty(), &format!("nothing old is left standing in the cloud, looked at {} times; most: {:?} {bad:?}", left.len(), left.iter().map(|l| l.1).max()));
    app(|a| {
        a.store.diary = Default::default();
        KINDS.iter().for_each(|k| a.engine.renew(*k));
    });


    // By keyboard. "In 5 min" for water is taken back below.
    let says = |h: HWND| unsafe { paint::text_of(GetDlgItem(h, 13).unwrap()) };
    for (id, word, name) in [(2, "fine", "Can't now"), (3, "5 minutes", "In 5 min")] {
        card::show(Kind::Water, card::Mode::Offer);
        let h = card::window().unwrap();
        enter(h, id);
        pump(100);
        ok(card::is_open() && says(h).contains(word) && count(Kind::Water) == 0, &format!("Enter on \"{name}\" does what it says"));
        // A goodbye makes way for a call, but not in the first moments.
        card::cut_short();
        ok(card::is_open(), "a goodbye can be read for a moment");
        if id == 3 {
            pump(3_200);
            card::cut_short();
            ok(!card::is_open() && crate::pet::window().is_none(), "and is gone when a call begins");
        }
        card::close();
    }
    app(|a| a.engine.renew(Kind::Water));
    card::show(Kind::Walk, card::Mode::Offer);
    let h = card::window().unwrap();
    enter(h, 1);
    pump(100);
    ok(clock(h).contains(':'), "Enter on \"Let's go\" starts the break");
    crate::pet::freeze();
    pump(300);
    let a = crate::pet::canvas();
    pump(1_000);
    ok(crate::pet::hosts() && a.map(|a| (a.0.data().to_vec(), a.1, a.2)) == crate::pet::canvas().map(|a| (a.0.data().to_vec(), a.1, a.2)), "movement switched off in the middle of a break: it stands still at once");
    app(|a| a.engine.answer(Kind::Walk, crate::engine::Answer::No, sense::now()));
    card::close();

    // First start: the tour comes first, whatever is asked for.
    forms::open(Page::Home);
    let h = forms::windows()[0];
    let there = |id: i32| unsafe { GetDlgItem(h, id) }.is_ok();
    ok(paint::text_of(h).contains("step 1 of 5") && there(62) && !there(10), "a first start opens the tour");
    let toured = || app(|a| a.store.settings.toured);
    let leave = |answer: MESSAGEBOX_RESULT| {
        let t = answer_box(answer);
        unsafe { SendMessageW(forms::windows()[0], WM_CLOSE, None, None) };
        t.join().unwrap()
    };
    ok(leave(IDCANCEL) && forms::windows() == [h] && !toured(), "closing the tour early asks first; Cancel stays");
    ok(leave(IDNO) && forms::windows().is_empty() && !toured(), "No closes it and nothing starts");
    forms::open(Page::Home);
    ok(leave(IDYES) && forms::windows().is_empty() && toured(), "Yes closes it and breaks start");
    app(|a| a.store.settings.toured = false);
    forms::open(Page::Home);
    let h = forms::windows()[0];
    let there = |id: i32| unsafe { GetDlgItem(h, id) }.is_ok();
    let go = |id: i32| {
        // In the tour a click right after a new step does not count.
        pump(if paint::text_of(h).contains("(step") { 350 } else { 0 });
        press(h, id);
        pump(150);
    };
    pump(350);
    press(h, 60);
    press(h, 60);
    pump(50);
    press(h, 60);
    pump(150);
    ok(paint::text_of(h).contains("step 2 of 5"), "a fast second click on Next does not skip a step");
    go(61);
    go(60);
    go(60);
    go(61);
    ok(paint::text_of(h).contains("step 2 of 5"), "Next and Back work");
    go(62);
    ok(paint::text_of(h).contains("step 4 of 5") && there(101), "skipping leads to the settings, never past them");
    unsafe { paint::set_text(GetDlgItem(h, 121).unwrap(), "45") };
    go(60);
    let mut words = String::new();
    let mut c = unsafe { GetWindow(h, GW_CHILD) }.unwrap_or_default();
    while !c.is_invalid() {
        words += &paint::text_of(c);
        c = unsafe { GetWindow(c, GW_HWNDNEXT) }.unwrap_or_default();
    }
    ok(words.contains("Every 45 minutes at the desk"), "the last step shows what is set");
    ok(!app(|a| a.store.settings.toured), "nothing has started before Start");
    go(60);
    ok(app(|a| a.store.settings.toured) && paint::text_of(h).starts_with("Home"), "Start begins and opens Home");
    press(h, 65);
    pump(100);
    ok(unsafe { IsWindow(app(|a| a.window)) }.as_bool(), "the second half of a double click on Start does not quit the app");
    let due = unsafe { paint::text_of(GetDlgItem(h, 82).unwrap()) };
    ok(due == "In about 45 minutes", &format!("Home shows when the next break is due: {due}"));
    enter(h, 11);
    pump(150);
    ok(paint::text_of(h).starts_with("My day"), "Enter on a tab opens its page");
    enter(h, 10);
    pump(150);
    ok(paint::text_of(h).starts_with("Home"), "and back to Home");
    go(64);
    ok(app(|a| a.quiet_until) > sense::now() && unsafe { paint::text_of(GetDlgItem(h, 64).unwrap()) } == "Resume breaks", "prompts can be paused on Home");
    go(64);
    go(73);
    ok(card::is_open(), "a break can be started on Home");
    card::close();
    // Whoever is pictured comes, also when their button is pressed again and again.
    let (cast, turns, diary) = app(|a| (std::mem::replace(&mut a.store.settings.cast, "unbreakables".into()), a.turns, std::mem::take(&mut a.store.diary)));
    let mut wrong = vec![];
    for day in 0..4 {
        app(|a| a.turns = [day; 4]);
        go(11);
        go(10);
        let shown = crate::story::faces("unbreakables", [day; 4]).map(|p| p.id.as_str());
        for k in KINDS {
            for time in 0..4 {
                // A break that comes by itself in between takes a turn.
                if time == 2 {
                    card::show(k, card::Mode::Offer);
                }
                go(70 + k as i32);
                if card::who() != Some(shown[k as usize]) {
                    wrong.push((day, k, time, card::who()));
                }
            }
        }
    }
    card::close();
    let written = app(|a| a.store.today().len());
    ok(written == 0, &format!("breaks started and left at once are not written down: {written}"));
    ok(wrong.is_empty(), &format!("the one in the picture comes, every time {wrong:?}"));
    app(|a| {
        (a.store.settings.cast, a.turns, a.store.diary) = (cast, turns, diary);
        KINDS.iter().for_each(|k| a.engine.renew(*k));
    });
    go(11);
    go(10);
    let mut old = vec![("Home", stale(h))];
    go(64);
    old.push(("Home, paused", stale(h)));
    go(64);
    old.push(("Home, resumed", stale(h)));
    for (i, t) in ["Home", "My day", "Settings", "What the app"].iter().enumerate() {
        go(10 + i as i32);
        old.push((*t, stale(h)));
        ok(paint::text_of(h).starts_with(t) && forms::windows().len() == 1, &format!("tab {} opens {t} in the same window", i + 1));
    }
    ok(old.iter().all(|o| o.1 < 200), &format!("nothing old is left standing in the main window: {old:?}"));
    // High contrast switched on and off while the window is open.
    let plain = shoot(h);
    let look = |on: bool| {
        paint::CONTRAST.store(on, std::sync::atomic::Ordering::Relaxed);
        unsafe { SendMessageW(h, WM_SYSCOLORCHANGE, None, None) };
        pump(300);
        (forms::readable(h), shoot(h))
    };
    let (dark, back) = (look(true), look(false));
    ok(dark.0 && back.0 && dark.1.data() != plain.data() && back.1.data() == plain.data(), &format!("high contrast can be switched while a page is open: {} {} {} {}", dark.0, back.0, dark.1.data() != plain.data(), back.1.data() == plain.data()));
    go(12);
    ok(forms::scrolled(h) == 0, "a page starts at its top");
    pump(200);
    unsafe {
        paint::set_text(GetDlgItem(h, 101).unwrap(), "33");
        pump(50);
        ok(app(|a| a.store.settings.rules[0].every) == 33, "typing a number changes the setting");
        // Off to another program and back.
        let on = GetDlgItem(h, 102).unwrap();
        let _ = SetFocus(on);
        forms::follow_focus();
        SendMessageW(h, WM_ACTIVATE, WPARAM(0), None);
        let _ = SetFocus(h);
        SendMessageW(h, WM_ACTIVATE, WPARAM(1), None);
        ok(GetFocus() == on, "coming back to the window, the keyboard is where it was");
        paint::set_text(GetDlgItem(h, 101).unwrap(), "0");
        pump(50);
        ok(app(|a| a.store.settings.rules[0].every) == 33, "zero is not accepted");
        press(h, 1101);
        ok(app(|a| a.store.settings.rules[0].every) == 1, "minus never goes below one");
        paint::set_text(GetDlgItem(h, 101).unwrap(), "30");
        press(h, 2101);
        ok(app(|a| a.store.settings.rules[0].every) == 35, "plus adds five");
        press(h, 1101);
        press(h, 1101);
        ok(app(|a| a.store.settings.rules[0].every) == 25 && paint::text_of(GetDlgItem(h, 101).unwrap()) == "25", "minus takes five off");
        paint::set_text(GetDlgItem(h, 101).unwrap(), "33");
        press(h, 100);
        pump(50);
        ok(!app(|a| a.store.settings.rules[0].on) && !IsWindowEnabled(GetDlgItem(h, 101).unwrap()).as_bool(), "a break can be switched off, and its numbers go quiet");
        press(h, 41);
        pump(150);
        ok(app(|a| a.store.settings.cast.clone()) == "unbreakables" && GetFocus() == GetDlgItem(h, 41).unwrap(), "the characters can be changed, and the keyboard stays there");
        // Every box, button and list must have a name a screen reader can say.
        let mut c = GetWindow(h, GW_CHILD).unwrap_or_default();
        let (mut before, mut unnamed, mut boxes) = (String::new(), 0, 0);
        while !c.is_invalid() {
            let mut b = [0u16; 32];
            let n = GetClassNameW(c, &mut b);
            let class = String::from_utf16_lossy(&b[..n as usize]);
            let t = paint::text_of(c);
            match class.as_str() {
                "Edit" => {
                    boxes += 1;
                    unnamed += before.is_empty() as i32;
                }
                "Button" => unnamed += t.is_empty() as i32,
                _ => {}
            }
            before = t;
            c = GetWindow(c, GW_HWNDNEXT).unwrap_or_default();
        }
        ok(boxes == 8 && unnamed == 0, &format!("{boxes} number boxes, {unnamed} controls without a name"));
    }
    // Names as a screen reader gets them.
    let names: Vec<String> = [101, 102, 111, 113, 112, 121, 131, 132].iter().map(|id| unsafe { spoken(GetDlgItem(h, *id).unwrap()) }).collect();
    let mut different = names.clone();
    different.sort();
    different.dedup();
    ok(names[0] == "Eyes: every, in minutes" && different.len() == 8, &format!("every number box has its own name: {}", names.join("; ")));
    // The switch for starting with Windows. Tests use a folder of their own.
    use crate::startup;
    let checked = |id: i32| unsafe { SendMessageW(GetDlgItem(h, id).unwrap(), BM_GETCHECK, None, None) }.0 == 1;
    ok(!startup::is_on() && !checked(33), "it does not start with Windows by itself");
    press(h, 33);
    pump(100);
    let here = std::env::current_exe().unwrap();
    ok(startup::is_on() && checked(33) && startup::target().as_ref() == Some(&here), &format!("the switch makes a shortcut to {:?}", startup::target()));
    startup::mend();
    press(h, 33);
    pump(100);
    ok(!startup::is_on() && !checked(33), "and removes it again");
    // A break card that is closed in another way than with its buttons.
    app(|a| {
        a.record(Kind::Water, "done");
        a.engine.opened(Kind::Eyes);
    });
    card::show(Kind::Eyes, card::Mode::Offer);
    let n = app(|a| a.store.today().len());
    unsafe { SendMessageW(card::window().unwrap(), WM_SYSCOMMAND, WPARAM(SC_CLOSE as usize), None) };
    ok(!card::is_open() && !app(|a| a.engine.waits_for_an_answer()) && app(|a| a.store.today().len()) == n, "Alt+F4 on a prompt means \"Can't now\"");
    go(11);
    let rows = || unsafe { SendMessageW(GetDlgItem(h, 50).unwrap(), LB_GETCOUNT, None, None).0 as usize };
    let before = rows();
    crate::take(Kind::Walk, None);
    pump(200);
    let first = card::window();
    crate::take(Kind::Walk, None);
    ok(first.is_some() && card::window() == first, "asked for again while it runs, a break goes on");
    pump(10_200);
    crate::take(Kind::Water, None);
    ok(app(|a| a.store.today().len()) == n + 1, "a break that gives way to another one is written down");
    card::close();
    forms::refresh();
    pump(200);
    ok(rows() == before + 1 && before == n, "My day shows it while it is open");
    let dir = app(|a| a.store.dir.clone());
    let again = crate::store::Store::open(dir);
    ok(again.settings.rules[0].every == 33 && again.settings.cast == "unbreakables" && again.diary.days.len() == 1, "settings and diary are on disk");
    ok(sense::unlocked(), "Windows can say that the computer is not locked");
    let calls = sense::Calls::new();
    let (mic, cam) = calls.watching();
    ok(mic, "the microphone check is available");
    ok(cam, "the camera check is available");
    let t = std::time::Instant::now();
    let on = calls.microphone();
    out += &format!("info microphone in use: {on} (asked in {:.1} ms), camera in use: {}, full screen: {}, idle {} ms\n", t.elapsed().as_secs_f64() * 1000.0, calls.camera(), sense::presenting(), sense::idle());
    std::fs::write(file, out).unwrap();
}

/// Answers the next question box of this program, from a thread of its own.
fn answer_box(answer: MESSAGEBOX_RESULT) -> std::thread::JoinHandle<bool> {
    std::thread::spawn(move || unsafe {
        for _ in 0..200 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            let mut id = 0;
            if let Ok(b) = FindWindowW(windows::core::w!("#32770"), windows::core::w!("The Unbreakables")) {
                GetWindowThreadProcessId(b, Some(&mut id));
                if id == std::process::id() {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    return PostMessageW(b, WM_COMMAND, WPARAM(answer.0 as usize), None).is_ok();
                }
            }
        }
        false
    })
}

/// The name Windows gives to screen readers.
fn spoken(h: HWND) -> String {
    use windows::core::Interface;
    use windows::Win32::UI::Accessibility::{AccessibleObjectFromWindow, IAccessible};
    unsafe {
        let mut p = std::ptr::null_mut();
        if AccessibleObjectFromWindow(h, OBJID_CLIENT.0 as u32, &IAccessible::IID, &mut p).is_err() || p.is_null() {
            return String::new();
        }
        IAccessible::from_raw(p).get_accName(&windows::core::VARIANT::from(0i32)).map(|b| b.to_string()).unwrap_or_default()
    }
}

/// Every page and card with ordinary and with the largest settings, for every set of
/// characters: do all words fit? Then what stays behind.
fn fit(file: &str) {
    use windows::Win32::System::Threading::{GetGuiResources, GR_GDIOBJECTS, GR_USEROBJECTS};
    let mut out = String::new();
    app(|a| (a.store.settings.toured, a.store.settings.chime) = (true, false));
    let pages = [Page::Tour(0), Page::Tour(1), Page::Tour(2), Page::Tour(3), Page::Tour(4), Page::Home, Page::Day, Page::Settings, Page::Privacy];
    for big in [false, true] {
        if big {
            app(|a| {
                for r in &mut a.store.settings.rules {
                    (r.every, r.secs, r.heavy) = (595, 995, 590);
                }
                a.store.settings.rules[Kind::Walk as usize].secs = 3600;
                a.problem[1] = Some("Your settings could not be saved: another program is using the file".into());
            });
            let _ = crate::startup::set(true);
        }
        for (set, _) in crate::story::CHOICES {
            // In four turns every superhero comes, and Baron Timeout for each break.
            for turn in 0..4 {
                app(|a| (a.store.settings.cast, a.turns) = (set.into(), [turn; 4]));
                for p in pages {
                    if let Some(&h) = forms::windows().first() {
                        let _ = unsafe { DestroyWindow(h) };
                    }
                    forms::open(p);
                    let h = forms::windows()[0];
                    tight(h, &format!("{p:?} {set} {turn} largest {big}"), forms::scale(h), 840.0, 640.0, &mut out);
                }
            }
        }
        for k in KINDS {
            for m in [card::Mode::Offer, card::Mode::Guide] {
                if k == Kind::Water && m == card::Mode::Guide {
                    continue;
                }
                card::show(k, m);
                tight(card::window().unwrap(), &format!("bubble {k:?} {m:?} largest {big}"), card::scale(), 206.0, if m == card::Mode::Offer { 178.0 } else { 100.0 }, &mut out);
            }
        }
        card::close();
    }
    let _ = crate::startup::set(false);
    out = if out.is_empty() { "ok   all words fit, nothing overlaps or sticks out\n".into() } else { out };
    app(|a| (a.store.settings.rules, a.problem) = (crate::engine::default_rules(), [None, None]));
    let objects = || unsafe { (GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS), GetGuiResources(GetCurrentProcess(), GR_USEROBJECTS)) };
    let round = || {
        for _ in 0..4 {
            pages.iter().for_each(|p| forms::open(*p));
            pump(10);
        }
        for k in KINDS {
            card::show(k, card::Mode::Offer);
            pump(120);
            card::close();
        }
        for id in ["dog", "eagle", "jetstride"] {
            crate::pet::visit(id, false);
            pump(120);
            crate::pet::leave();
        }
        objects()
    };
    let first = round();
    let last = (0..4).map(|_| round()).last().unwrap();
    out += &format!("{} drawing objects and windows after one round {first:?}, after five {last:?}\n", if last.0 <= first.0 + 2 && last.1 <= first.1 + 2 { "ok  " } else { "FAIL" });
    std::fs::write(file, out).unwrap();
}
unsafe extern "system" fn gather(h: HWND, l: LPARAM) -> BOOL {
    (*(l.0 as *mut Vec<HWND>)).push(h);
    true.into()
}
/// Words that do not fit their control, controls that overlap or stick out of the page.
fn tight(top: HWND, name: &str, dpi: f32, w: f32, h: f32, out: &mut String) {
    let mut v: Vec<HWND> = vec![];
    unsafe { let _ = EnumChildWindows(top, Some(gather), LPARAM(&mut v as *mut _ as isize)); }
    let mut rects = vec![];
    for c in v {
        unsafe {
            if GetWindowLongW(c, GWL_STYLE) as u32 & WS_VISIBLE.0 == 0 { continue; }
            let mut r = RECT::default();
            let _ = GetWindowRect(c, &mut r);
            let mut p = [POINT { x: r.left, y: r.top }, POINT { x: r.right, y: r.bottom }];
            MapWindowPoints(HWND_DESKTOP, top, &mut p);
            let t = paint::text_of(c);
            let mut cl = [0u16; 32];
            let n = GetClassNameW(c, &mut cl);
            let class = String::from_utf16_lossy(&cl[..n as usize]);
            let f = HFONT(SendMessageW(c, WM_GETFONT, None, None).0 as _);
            let (ww, hh) = (p[1].x - p[0].x, p[1].y - p[0].y);
            let id = GetDlgCtrlID(c);
            if class == "Static" && !t.is_empty() {
                let need = paint::tall(&t, f, ww);
                let words = t.split_whitespace().map(|w| width(w, f)).max().unwrap_or(0);
                if need > hh + 1 || words > ww { *out += &format!("TIGHT {name}: \"{t}\" needs {need}h/{words}w of {hh}h/{ww}w\n"); }
            }
            if class == "Edit" {
                let mut r = RECT::default();
                SendMessageW(c, windows::Win32::UI::Controls::EM_GETRECT, WPARAM(0), LPARAM(&mut r as *mut _ as isize));
                if width("600", f) > r.right - r.left { *out += &format!("TIGHT {name}: a number of three figures needs {} of {}\n", width("600", f), r.right - r.left); }
            }
            if class == "Button" && !t.is_empty() && !(1000..2999).contains(&id) {
                let room = if (30..=33).contains(&id) || (100..140).contains(&id) { ww - (58.0 * dpi) as i32 } else { ww - (20.0 * dpi) as i32 };
                if width(&t, f) > room && !(40..43).contains(&id) { *out += &format!("TIGHT {name}: button \"{t}\" {} of {room}\n", width(&t, f)); }
                if (40..43).contains(&id) && width(&t, f) > ww { *out += &format!("TIGHT {name}: tile \"{t}\"\n"); }
            }
            if p[1].x as f32 > w * dpi + 1.0 || p[1].y as f32 > h * dpi + 1.0 || p[0].x < 0 { *out += &format!("OUTSIDE {name}: \"{t}\"\n"); }
            rects.push((t, p, id));
        }
    }
    for (i, a) in rects.iter().enumerate() {
        for b in &rects[i + 1..] {
            let (x, y) = (a.1[1].x.min(b.1[1].x) - a.1[0].x.max(b.1[0].x), a.1[1].y.min(b.1[1].y) - a.1[0].y.max(b.1[0].y));
            if x > 2 && y > 2 { *out += &format!("OVERLAP {name}: \"{}\" and \"{}\" by {x}x{y}\n", a.0, b.0); }
        }
    }
}
fn width(t: &str, f: HFONT) -> i32 {
    let mut w: Vec<u16> = t.encode_utf16().collect();
    let mut r = RECT::default();
    unsafe {
        let dc = GetDC(None);
        let old = SelectObject(dc, f);
        DrawTextW(dc, &mut w, &mut r, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(dc, old);
        ReleaseDC(None, dc);
    }
    r.right
}

/// What an open bubble and its character cost. They must really be on the screen: elsewhere Windows
/// asks for no drawing.
fn cost(file: &str) {
    let mut out = String::new();
    app(|a| a.store.settings.chime = false);
    work();
    let mut look = |what: &str, ms: u64| {
        let (c, n) = (work(), card::DRAWN.get());
        pump(ms);
        out += &format!("info {what}: {:.1}% of one processor core, drawn {:.1} times a second\n", (work() - c) * 100.0 / ms as f64, (card::DRAWN.get() - n) as f64 * 1000.0 / ms as f64);
    };
    for (set, k) in [("unbreakables", Kind::Walk), ("unbreakables", Kind::Stretch), ("animals", Kind::Walk)] {
        app(|a| (a.store.settings.cast, a.turns) = (set.into(), [0; 4]));
        card::show(k, card::Mode::Offer);
        look(&format!("{set} {k:?} prompt"), 2500);
        card::show(k, card::Mode::Guide);
        look(&format!("{set} {k:?} guided, showing the power"), 2300);
        pump(700);
        look(&format!("{set} {k:?} guided, after that"), 3500);
    }
    card::close();
    std::fs::write(file, out).unwrap();
}

/// Processor time in milliseconds from the processor's own counter. The ordinary one
/// moves in steps of 16 ms and misses short bursts of work.
fn work() -> f64 {
    use windows::Win32::System::WindowsProgramming::QueryProcessCycleTime;
    fn cycles() -> u64 {
        let mut n = 0;
        let _ = unsafe { QueryProcessCycleTime(GetCurrentProcess(), &mut n) };
        n
    }
    thread_local!(static A_MS: f64 = {
        let (t, c) = (std::time::Instant::now(), cycles());
        while t.elapsed().as_millis() < 200 {}
        (cycles() - c) as f64 / 200.0
    });
    A_MS.with(|m| cycles() as f64 / m)
}

/// Processor time used so far, in milliseconds.
fn cpu() -> u64 {
    let mut t = [FILETIME::default(); 4];
    let [a, b, c, d] = &mut t;
    unsafe { GetProcessTimes(GetCurrentProcess(), a, b, c, d) }.unwrap();
    t[2..].iter().map(|f| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) / 10_000).sum()
}

/// The whole app as the user has it, for up to five minutes: tray icon, timers, a
/// prompt that comes by itself, locking, and how much processor time it takes.
/// Someone must be using the computer, or the app rightly stays silent.
fn live(main: HWND, file: &str) {
    let mut out = String::new();
    let mut say = |t: String| {
        out += &t;
        out += "\n";
        std::fs::write(file, &out).unwrap();
    };
    let word = |g: bool| if g { "ok  " } else { "FAIL" };
    app(|a| {
        a.store.settings.toured = true;
        a.store.settings.chime = false;
        for k in KINDS {
            a.store.settings.rules[k as usize].on = k == Kind::Eyes;
        }
        a.store.settings.rules[0].every = 1;
    });
    crate::begin(main);
    let id = NOTIFYICONIDENTIFIER { cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32, hWnd: main, uID: 1, ..Default::default() };
    pump(500);
    say(format!("{} Windows shows the tray icon", word(unsafe { Shell_NotifyIconGetRect(&id) }.is_ok())));
    forms::windows().into_iter().for_each(|h| unsafe { SendMessageW(h, WM_CLOSE, None, None); });
    say(format!("{} the window closes and the app stays", word(forms::windows().is_empty())));
    unsafe { SendMessageW(main, crate::TRAY, WPARAM(0), LPARAM(NIN_SELECT as isize)) };
    say(format!("{} clicking the tray icon opens the window", word(forms::windows().len() == 1)));
    forms::windows().into_iter().for_each(|h| unsafe { SendMessageW(h, WM_CLOSE, None, None); });
    unsafe { SendMessageW(main, crate::HELLO, None, None) };
    say(format!("{} starting the app twice opens the window", word(forms::windows().len() == 1)));
    forms::windows().into_iter().for_each(|h| unsafe { SendMessageW(h, WM_CLOSE, None, None); });
    let (c, t) = (cpu(), sense::now());
    let front = unsafe { GetForegroundWindow() };
    let mut quietest = 0;
    // Once due, the app waits up to three minutes for a three-second pause in input.
    let (mut due, mut pause, mut trace, mut last) = (None, 0, String::new(), String::new());
    while !card::is_open() && sense::now() - t < 85_000 {
        pump(100);
        let idle = sense::idle();
        quietest = quietest.max(idle);
        let left = app(|a| a.engine.left(Kind::Eyes, &a.store.settings.rules[0]));
        if left == Some(0) {
            due.get_or_insert(sense::now());
            pause = pause.max(idle);
        }
        let state = format!("minutes left {left:?}, full screen {}, call {}, away {}, locked {}", sense::presenting(), sense::in_call(), idle >= 120_000, app(|a| a.locked));
        if state != last {
            trace += &format!("     {:>5.1} s: {state}\n", (sense::now() - t) as f32 / 1000.0);
            last = state;
        }
    }
    let (checks, notes) = NOTES.with(|n| n.borrow().clone());
    say(format!("info {checks} checks; decisions:\n{notes}     engine: {}\n     card open: {}, started {t}, now {}", app(|a| a.engine.inside()), card::is_open(), sense::now()));
    say(format!("info what the app saw:\n{}", trace.trim_end()));
    if let Some(d) = due {
        say(format!("info it was due for {:.1} s before it showed; longest pause in input meanwhile {:.1} s", (sense::now() - d) as f32 / 1000.0, pause as f32 / 1000.0));
    }
    say(format!("info waiting {} s took {} ms of processor time; longest pause in input {} s; same window in front: {}", (sense::now() - t) / 1000, cpu() - c, quietest / 1000, front == unsafe { GetForegroundWindow() }));
    if !unsafe { IsWindow(main) }.as_bool() {
        say("info someone quit this copy from the tray meanwhile, so the next line says nothing about the app".into());
    }
    say(format!("{} a prompt came by itself after a minute at the desk", word(card::is_open())));
    if let Some(h) = card::window() {
        say(format!("{} it did not take the keyboard focus", word(unsafe { GetForegroundWindow() } != h)));
        let c = cpu();
        pump(10_000);
        say(format!("info an open, moving prompt took {} ms of processor time in 10 s", cpu() - c));
        unsafe { SendMessageW(main, WM_WTSSESSION_CHANGE, WPARAM(WTS_SESSION_LOCK as usize), None) };
        pump(1_500);
        say(format!("{} locking the computer takes the prompt away", word(!card::is_open())));
        // The message that the computer was unlocked is left out on purpose.
        pump(6_500);
        say(format!("{} the app notices by itself that the computer is not locked", word(!app(|a| a.locked))));
        say(format!("{} no break was written down for it", word(app(|a| a.store.today().is_empty()))));
    }
    card::close();
    crate::tray(main, NIM_DELETE);
}

/// A whole visit as it happens when a break is due: it comes in, its bubble opens, the
/// break runs, it says goodbye and goes. Then the other ways a visit can end, and a visit
/// without any movement.
fn visit_test(file: &str, who: &str) {
    use crate::{film, pet, story};
    let mut out = String::new();
    let mut ok = |good: bool, t: String| out += &format!("{} {who}: {t}\n", if good { "ok  " } else { "FAIL" });
    let wish = dev("--break");
    let k = KINDS.into_iter().find(|k| story::comes_for(story::person(who), *k) && wish.as_deref().is_none_or(|w| w == k.id())).expect("a break");
    // Whoever is asked for must be the one whose turn it is.
    let turn = story::turn_of("both", k, who);
    let due = |wait: u64| {
        app(|a| {
            a.store.settings.cast = "both".into();
            a.store.settings.chime = false;
            a.store.settings.rules[k as usize].secs = 5;
            a.turns = [turn; 4];
            a.engine.opened(k);
            a.coming = Some((k, sense::now(), sense::now() + wait));
        })
    };
    let until = |secs: u64, f: &dyn Fn() -> bool| {
        let t = sense::now();
        while !f() && sense::now() - t < secs * 1000 {
            pump(30);
        }
        f()
    };
    // Bubble and character do not touch, and both are on the screen.
    let apart = || {
        let (Some(p), Some((m, (x, y), _, inset))) = (pet::place(), card::picture()) else { return false };
        let room = inset - (3.0 * card::scale()).ceil() as i32;
        let (l, t, r, b) = ((x + room) as f32, (y + room) as f32, (x + m.width() as i32 - room) as f32, (y + m.height() as i32 - room) as f32);
        let a = p.area;
        l >= a.left as f32 && t >= a.top as f32 && r <= a.right as f32 && b <= a.bottom as f32 && (r <= p.body.0 || l >= p.body.2 || b <= p.body.1 || t >= p.body.3)
    };
    let written = || app(|a| a.store.today().len());

    let (c, t) = (cpu(), sense::now());
    due(25_000);
    ok(pet::visit(who, false) && !card::is_open(), "comes in before it speaks".into());
    let me = pet::window();
    ok(until(45, &card::is_open), format!("then its bubble opens, after {:.1} s and {} ms of processor time", (sense::now() - t) as f32 / 1000.0, cpu() - c));
    ok(me.is_some() && pet::window() == me && pet::hosts(), "it is still the same character that came in".into());
    ok(app(|a| a.coming.is_none()), "no visit is left over".into());
    pump(600);
    ok(apart(), "the bubble is on the screen and does not cover it".into());
    ok(pet::cross_at().is_none(), "it has no cross while the bubble has its buttons".into());
    let bubble = card::window().unwrap();
    // Dragged to other places, it takes the bubble along.
    if let Some(p) = pet::place() {
        let before = card::picture().map(|b| b.1);
        let mut good = true;
        for x in [p.area.left as f32 + 10.0, (p.area.left + p.area.right) as f32 / 2.0, p.area.right as f32 - 90.0] {
            pet::drag(x, p.area.bottom as f32 - 160.0);
            pump(1_500);
            good &= apart();
        }
        ok(good && card::picture().map(|b| b.1) != before && card::window() == Some(bubble), "dragged to the edges and the middle, it takes the bubble along".into());
    }
    press(bubble, 1);
    pump(200);
    ok(pet::window() == me && card::window() == Some(bubble), "the break runs in the same bubble, with the same character".into());
    ok(until(30, &|| written() == 1), "the break is written down".into());
    pump(450);
    ok(pet::window() == me && card::is_open(), "it stays to say goodbye".into());
    press(bubble, 2);
    ok(!card::is_open() && pet::window() == me, "the bubble closes first".into());
    let t = sense::now();
    ok(until(14, &|| pet::window().is_none()), format!("then it goes off by itself, in {:.1} s", (sense::now() - t) as f32 / 1000.0));

    due(0);
    pet::visit(who, false);
    ok(until(8, &|| pet::cross_at().is_some()), "has a cross on the way in".into());
    if let (Some((x, y)), Some(h)) = (pet::cross_at(), pet::window()) {
        unsafe { SendMessageW(h, WM_LBUTTONDOWN, WPARAM(1), LPARAM(((y as isize) << 16) | x as isize)) };
    }
    pump(300);
    ok(pet::window().is_none() && !card::is_open() && app(|a| a.coming.is_none()), "a click on the cross closes it, and no bubble follows".into());
    let waits = || app(|a| a.engine.waits_for_an_answer());

    due(0);
    crate::bring(k);
    crate::send_away();
    ok(card::is_open() && !waits() && written() == 1, "sent away from the menu while it asks: that means \"Can't now\"".into());
    card::close();
    ok(pet::window().is_none(), "bubble and character are gone at once when a call begins".into());

    app(|a| a.store.settings.movement = false);
    due(0);
    crate::bring(k);
    pump(400);
    let a = pet::canvas();
    pump(1_200);
    ok(pet::hosts() && apart() && a.map(|a| (a.0.data().to_vec(), a.1, a.2)) == pet::canvas().map(|a| (a.0.data().to_vec(), a.1, a.2)), "without movement it stands beside its bubble at once, and nothing moves".into());
    crate::send_away();
    pump(450);
    press(card::window().unwrap(), 2);
    ok(pet::window().is_none() && !card::is_open(), "and it is simply gone afterwards".into());
    app(|a| (a.store.settings.movement, a.store.settings.desktop) = (true, false));
    due(0);
    crate::bring(k);
    crate::send_away();
    pump(450);
    press(card::window().unwrap(), 2);
    ok(pet::window().is_none(), "with walking in switched off it does not walk off either".into());
    app(|a| a.store.settings.desktop = true);

    if let Some(p) = KINDS.into_iter().flat_map(|k| story::team("both", k)).find(|p| !film::exists(&p.id)) {
        let k = KINDS.into_iter().find(|k| story::comes_for(p, *k)).unwrap();
        app(|a| a.turns = [story::turn_of("both", k, &p.id); 4]);
        ok(card::show(k, card::Mode::Offer) && pet::window().is_none() && card::picture().is_some(), format!("{} has no pictures yet and only speaks", p.name));
        card::close();
    }
    pet::visit(who, true);
    pump(300);
    ok(pet::window().is_some(), "comes when asked to".into());
    pet::leave();
    ok(pet::window().is_none(), "leaves at once when a call begins".into());
    std::fs::write(file, out).unwrap();
}

/// The animal on its own: it comes in, sits, shows its power, leaps onto a small test
/// window, rides along with it and falls when that closes. Writes a report and a strip
/// of pictures. The animal itself stays off screen; the test window is real.
fn pet_test(file: &str, who: &str) {
    use crate::pet::{self, Doing};
    let mut out = String::new();
    let mut ok = |good: bool, t: String| out += &format!("{} {who}: {t}\n", if good { "ok  " } else { "FAIL" });
    let mut strip = vec![];
    // Set if the character is the active window at any look, about 30 times a second.
    let active = std::cell::Cell::new(false);
    let (c, t) = (cpu(), sense::now());
    pet::visit(who, false);
    let h = pet::window().expect("a window");
    // Lets time pass until something is true; keeps a picture now and then.
    let mut until = |secs: u64, every: usize, f: &dyn Fn(Doing) -> bool| -> bool {
        let t = sense::now();
        let mut n = 0;
        while sense::now() - t < secs * 1000 {
            pump(30);
            active.set(active.get() || unsafe { GetForegroundWindow() } == h);
            let Some((d, _, _, m)) = pet::peek() else { return false };
            if every > 0 && n % every == 0 {
                strip.push(m);
            }
            n += 1;
            if f(d) {
                return true;
            }
        }
        false
    };
    ok(until(20, 40, &|d| matches!(d, Doing::Sit)), "it comes in and sits down".into());
    let (_, _, floor, _) = pet::peek().unwrap();
    ok(true, format!("walking in took {} ms of processor time in {} ms", cpu() - c, sense::now() - t));
    let c = cpu();
    until(2, 60, &|_| false);
    ok(true, format!("sitting took {} ms of processor time in 2 s", cpu() - c));
    let c = cpu();
    pet::poke(true);
    let power = |d: Doing| matches!(d, Doing::Run { .. } | Doing::Power | Doing::Leap { .. });
    ok(until(2, 0, &power), "it shows its power".into());
    until(3, 9, &|d| !power(d));
    ok(until(6, 0, &|d| matches!(d, Doing::Sit)), format!("and sits again; {} ms of processor time", cpu() - c));
    let (_, x, ..) = pet::peek().unwrap();
    unsafe {
        let style = WS_POPUP | WS_VISIBLE | WS_BORDER;
        let w = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW, windows::core::w!("EDIT"), windows::core::w!("test"), style, x as i32 - 210, floor as i32 - 330, 420, 200, None, None, crate::instance(), None).unwrap();
        let _ = ShowWindow(w, SW_SHOWNOACTIVATE);
        // Other windows of whoever sits at this computer do not count.
        let found = (0..400).any(|_| pet::poke(false) && pet::goal() == Some(w));
        ok(found, "it finds a window to sit on".into());
        ok(until(9, 0, &|d| matches!(d, Doing::Leap { .. })) && until(3, 8, &|d| !matches!(d, Doing::Leap { .. })), "it leaps".into());
        until(3, 0, &|d| matches!(d, Doing::Sit));
        let on = sense::edges(w).map_or(0.0, |r| r.top as f32);
        let mine = pet::peek().unwrap().2 == on;
        ok(mine, format!("it stands on the edge of the test window: {} and {on}", pet::peek().unwrap().2));
        let _ = SetWindowPos(w, None, x as i32 - 170, floor as i32 - 300, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        pump(200);
        ok(mine && pet::peek().unwrap().2 == on + 30.0, "it rides along when the window moves".into());
        let _ = DestroyWindow(w);
        ok(until(3, 0, &|d| matches!(d, Doing::Fall { .. })) && until(4, 8, &|d| matches!(d, Doing::Sit)) && pet::peek().unwrap().2 == floor, "it drops back to the taskbar when the window closes".into());
        // A click makes it run; it must not take the keyboard.
        SendMessageW(h, WM_LBUTTONDOWN, WPARAM(1), LPARAM(0));
        SendMessageW(h, WM_LBUTTONUP, WPARAM(0), LPARAM(0));
        ok(matches!(pet::peek().unwrap().0, Doing::Run { .. } | Doing::Happy | Doing::Power | Doing::GetUp | Doing::Leap { .. }), "a click shows its power".into());
        until(1, 0, &|_| false);
        ok(!active.get(), "it was never the active window".into());
        ok(SendMessageW(h, WM_MOUSEACTIVATE, None, None).0 == MA_NOACTIVATE as isize, "a real click would not make it the active window".into());
    }
    let (w, hh) = (strip[0].width(), strip[0].height());
    let n = strip.len().min(20) as u32;
    let mut all = Pixmap::new(w * 4, hh * n.div_ceil(4)).unwrap();
    paint::fill(&mut all, (0x8f, 0xb0, 0xc8));
    for (i, m) in strip.iter().take(20).enumerate() {
        let i = i as i32;
        all.draw_pixmap(i % 4 * w as i32, i / 4 * hh as i32, m.as_ref(), &Default::default(), Default::default(), None);
    }
    all.save_png(file.replace(".txt", ".png")).unwrap();
    std::fs::write(file, out).unwrap();
}

/// The tray coin as an .ico file for the program itself.
fn write_icon(file: &str) {
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 128, 256];
    let pngs: Vec<Vec<u8>> = sizes.iter().map(|s| paint::coin(*s).encode_png().unwrap()).collect();
    let mut out = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut at = 6 + 16 * sizes.len() as u32;
    for (s, p) in sizes.iter().zip(&pngs) {
        out.extend([*s as u8, *s as u8, 0, 0, 1, 0, 32, 0]);
        out.extend((p.len() as u32).to_le_bytes());
        out.extend(at.to_le_bytes());
        at += p.len() as u32;
    }
    pngs.iter().for_each(|p| out.extend(p));
    std::fs::write(file, out).unwrap();
}

/// Returns true if it did its work and the program should end.
/// One visit as a row of pictures, for the guide: it comes in, asks, and the break begins.
/// Each file is named after its time in milliseconds.
fn film_visit(dir: &str, who: &str) {
    use crate::{pet, story};
    std::fs::create_dir_all(dir).unwrap();
    let k = KINDS.into_iter().find(|k| story::comes_for(story::person(who), *k)).expect("a break");
    app(|a| {
        a.store.settings.cast = "both".into();
        a.store.settings.chime = false;
        a.turns = [story::turn_of("both", k, who); 4];
        a.engine.opened(k);
        a.coming = Some((k, sense::now(), sense::now() + 25_000));
    });
    pet::visit(who, false);
    let (t, mut asked, mut going) = (sense::now(), None, None);
    while sense::now() - t < 40_000 {
        let now = sense::now();
        if card::is_open() && asked.is_none() {
            asked = Some(now);
        }
        if asked.is_some_and(|a| now - a > 2_500) && going.is_none() {
            press(card::window().unwrap(), 1);
            going = Some(now);
        }
        if going.is_some_and(|g| now - g > 5_000) {
            break;
        }
        scene(true).save_png(format!("{dir}/{:05}.png", now - t)).unwrap();
        pump(60);
    }
}

pub fn dev_run(main: HWND) -> bool {
    if let Some(f) = dev("--check") {
        check(&f);
        return true;
    }
    if let Some(f) = dev("--fit") {
        fit(&f);
        return true;
    }
    if let Some(f) = dev("--cost") {
        cost(&f);
        return true;
    }
    if let Some(f) = dev("--live") {
        live(main, &f);
        return true;
    }
    if let Some(f) = dev("--pet") {
        pet_test(&f, &dev("--who").unwrap_or("dog".into()));
        return true;
    }
    if let Some(f) = dev("--visit") {
        visit_test(&f, &dev("--who").unwrap_or("dog".into()));
        return true;
    }
    if let Some(f) = dev("--ico") {
        write_icon(&f);
        return true;
    }
    if let Some(d) = dev("--film") {
        film_visit(&d, &dev("--who").unwrap_or("dog".into()));
        return true;
    }
    let Some(file) = dev("--shot") else { return false };
    let show = dev("--show").unwrap_or("offer:eyes".into());
    if let Some(s) = dev("--cast") {
        app(|a| a.store.settings.cast = s);
    }
    app(|a| {
        // No sound with a picture, but Settings shows what is usual.
        a.store.settings.chime = ["tour", "settings"].iter().any(|s| show.starts_with(s));
        a.store.settings.toured = true;
        a.turns = [dev("--turn").and_then(|v| v.parse().ok()).unwrap_or(0); 4];
    });
    let (what, k) = show.split_once(':').unwrap_or((&show, "eyes"));
    if let Some(who) = dev("--who") {
        app(|a| a.turns = [crate::story::turn_of(&a.store.settings.cast, kind(k), &who); 4]);
    }
    match what {
        "tour" => forms::open(Page::Tour(k.parse().unwrap_or(0))),
        "home" => forms::open(Page::Home),
        "day" => forms::open(Page::Day),
        "settings" => forms::open(Page::Settings),
        "privacy" => forms::open(Page::Privacy),
        "offer" => assert!(card::show(kind(k), card::Mode::Offer)),
        "guide" => assert!(card::show(kind(k), card::Mode::Guide)),
        _ => {
            card::show(kind(k), if k == "water" { card::Mode::Offer } else { card::Mode::Guide });
            // The end of a power first, as in a break that ran its time.
            pump(2600);
            press(card::window().unwrap(), if k == "water" { 1 } else { 2 });
        }
    }
    if let Some(id) = dev("--focus") {
        let _ = unsafe { SetFocus(GetDlgItem(forms::windows()[0], id.parse().unwrap()).unwrap()) };
    }
    pump(dev("--wait").and_then(|w| w.parse().ok()).unwrap_or(2200));
    if card::is_open() {
        scene(dev("--whole").is_some()).save_png(&file).unwrap();
    } else {
        snap(forms::windows()[0], &file);
    }
    true
}
