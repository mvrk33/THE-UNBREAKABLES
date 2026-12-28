//! Colours, fonts, rounded shapes and getting pictures onto the screen.

use tiny_skia::{Color, FillRule, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, PixmapMut, Rect, Stroke, Transform};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_DISABLED, ODS_FOCUS, ODS_SELECTED};
use windows::Win32::UI::WindowsAndMessaging::*;

pub type Rgb = (u8, u8, u8);
pub const INK: Rgb = (0x24, 0x1c, 0x26);
pub const GOLD: Rgb = (0xf6, 0xb9, 0x2b);
pub const WHITE: Rgb = (255, 255, 255);
/// The page behind the cards, quiet text, soft edges, and the colour of "on" and "here".
pub const PAGE: Rgb = (0xf7, 0xf2, 0xe8);
pub const QUIET: Rgb = (0x5d, 0x55, 0x60);
pub const EDGE: Rgb = (0xe3, 0xd9, 0xc6);
/// Round something to fill in: it has to be seen without looking for it.
pub const OUTLINE: Rgb = (0x8c, 0x80, 0x6a);
pub const GOLD_DEEP: Rgb = (0xc9, 0x86, 0x0c);
pub const ACCENT: Rgb = (0x1b, 0x6a, 0x78);
pub const LEAF: Rgb = (0x1b, 0x7f, 0x5c);
const NEVER: Rgb = (0xb9, 0x38, 0x2f);

pub fn hex(s: &str) -> Rgb {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0);
    ((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

pub fn gdi(c: Rgb) -> COLORREF {
    COLORREF(c.0 as u32 | (c.1 as u32) << 8 | (c.2 as u32) << 16)
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn system(i: SYS_COLOR_INDEX) -> Rgb {
    let c = unsafe { GetSysColor(i) };
    (c as u8, (c >> 8) as u8, (c >> 16) as u8)
}

/// The colours of one window. Windows' high-contrast themes win over ours.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    pub back: Rgb,
    pub text: Rgb,
    pub paper: Rgb,
    pub ink: Rgb,
    pub main: Rgb,
    pub main_text: Rgb,
    pub contrast: bool,
    /// Comic book: rays, dots and ink lines. Otherwise a calm floor and a soft light.
    pub comic: bool,
    pub rays: Rgb,
    pub dots: Rgb,
}

/// For tests: as if it had been switched on in Windows.
#[cfg(feature = "dev")]
pub static CONTRAST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn high_contrast() -> bool {
    if crate::dev("--contrast").is_some() {
        return true;
    }
    #[cfg(feature = "dev")]
    if CONTRAST.load(std::sync::atomic::Ordering::Relaxed) {
        return true;
    }
    let mut h = HIGHCONTRASTW { cbSize: size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
    unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, h.cbSize, Some(&mut h as *mut _ as _), Default::default()) }.is_ok() && h.dwFlags.contains(HCF_HIGHCONTRASTON)
}

/// False when the user has turned animations off in Windows.
pub fn movement_allowed() -> bool {
    let mut on = windows::Win32::Foundation::BOOL(1);
    let _ = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as _), Default::default()) };
    on.as_bool()
}

impl Look {
    /// Colours for a page or card with this character on it.
    pub fn of(p: &crate::story::Person) -> Self {
        let mut l = Look::plain();
        if !l.contrast {
            (l.back, l.rays, l.dots) = (hex(&p.colors[0]), hex(&p.colors[1]), hex(&p.colors[2]));
            l.text = if p.light { INK } else { WHITE };
            l.comic = crate::story::comic(p);
        }
        l
    }

    pub fn plain() -> Self {
        if high_contrast() {
            let (b, t) = (system(COLOR_WINDOW), system(COLOR_WINDOWTEXT));
            return Look { back: b, text: t, paper: b, ink: t, main: system(COLOR_HIGHLIGHT), main_text: system(COLOR_HIGHLIGHTTEXT), contrast: true, comic: false, rays: b, dots: b };
        }
        Look { back: INK, text: WHITE, paper: WHITE, ink: INK, main: GOLD, main_text: INK, contrast: false, comic: false, rays: INK, dots: INK }
    }
}

pub fn font(size: f32, weight: i32, dpi: u32) -> HFONT {
    let h = -(size * dpi as f32 / 96.0).round() as i32;
    unsafe { CreateFontW(h, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET.0 as u32, OUT_DEFAULT_PRECIS.0 as u32, CLIP_DEFAULT_PRECIS.0 as u32, CLEARTYPE_QUALITY.0 as u32, 0, w!("Segoe UI")) }
}

/// The round headline letters: Baloo 2 by Ek Type, SIL Open Font Licence, built in
/// and used by this program only.
pub fn headline(size: f32, dpi: u32) -> HFONT {
    static ONCE: std::sync::Once = std::sync::Once::new();
    static FONT: &[u8] = include_bytes!("../assets/headline.ttf");
    let h = -(size * dpi as f32 / 96.0).round() as i32;
    unsafe {
        ONCE.call_once(|| {
            let n = 0u32;
            AddFontMemResourceEx(FONT.as_ptr() as _, FONT.len() as u32, None, &n);
        });
        CreateFontW(h, 0, 0, 0, 700, 0, 0, 0, DEFAULT_CHARSET.0 as u32, OUT_DEFAULT_PRECIS.0 as u32, CLIP_DEFAULT_PRECIS.0 as u32, CLEARTYPE_QUALITY.0 as u32, 0, w!("Unbreakables Headline"))
    }
}

/// `a` with a share of `b` mixed in.
pub fn mix(a: Rgb, b: Rgb, share: f32) -> Rgb {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * share) as u8;
    (f(a.0, b.0), f(a.1, b.1), f(a.2, b.2))
}

/// A white card with a soft edge below it.
pub fn card(m: &mut PixmapMut, (x, y, w, h): (f32, f32, f32, f32), s: f32, look: &Look) {
    if look.contrast {
        return boxed(m, (x, y, w, h), 16.0 * s, look.paper, look.ink, 1.5 * s);
    }
    boxed(m, (x, y + 3.0 * s, w, h), 18.0 * s, EDGE, EDGE, 0.0);
    boxed(m, (x, y, w, h), 18.0 * s, WHITE, mix(EDGE, WHITE, 0.4), 1.0 * s);
}

/// Cuts a picture to a rounded shape.
pub fn round_off(m: &mut Pixmap, r: f32) {
    let (w, h) = (m.width(), m.height());
    if let (Some(mut k), Some(p)) = (Mask::new(w, h), rounded(0.0, 0.0, w as f32, h as f32, r)) {
        k.fill_path(&p, FillRule::Winding, true, Transform::identity());
        m.apply_mask(&k);
    }
}

pub fn stroke(m: &mut PixmapMut, points: &[(f32, f32)], width: f32, c: Rgb) {
    let mut b = PathBuilder::new();
    for (i, p) in points.iter().enumerate() {
        if i == 0 {
            b.move_to(p.0, p.1);
        } else {
            b.line_to(p.0, p.1);
        }
    }
    if let Some(p) = b.finish() {
        m.stroke_path(&p, &paint(c), &Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }, Transform::identity(), None);
    }
}

/// A round tick or cross.
pub fn mark(m: &mut PixmapMut, x: f32, y: f32, s: f32, yes: bool, look: &Look) {
    let c = if look.contrast { look.ink } else if yes { LEAF } else { NEVER };
    disc(m, x, y, 9.0 * s, c);
    let d = |a: f32, b: f32| (x + a * s, y + b * s);
    if yes {
        stroke(m, &[d(-4.0, 0.3), d(-1.2, 3.2), d(4.2, -3.2)], 2.2 * s, look.paper);
    } else {
        stroke(m, &[d(-3.0, -3.0), d(3.0, 3.0)], 2.2 * s, look.paper);
        stroke(m, &[d(-3.0, 3.0), d(3.0, -3.0)], 2.2 * s, look.paper);
    }
}

/// What lies behind a character. Comic: rays from `at` and dots rising from the
/// floor. Calm: a soft light and a floor that starts at `ground`.
pub fn backdrop(m: &mut PixmapMut, w: f32, h: f32, at: (f32, f32), ground: f32, s: f32, look: &Look) {
    bar(m, 0.0, 0.0, w, h, look.back);
    if look.contrast {
        return;
    }
    if !look.comic {
        disc(m, at.0, at.1, (ground * 0.44).min(w * 0.44), look.dots);
        return oval(m, (-0.3 * w, ground, 1.6 * w, h * 0.7), look.rays);
    }
    rays(m, w, h, at, look);
    for y in 0..9 {
        let r = (3.9 - y as f32 * 0.42) * s;
        let shift = if y % 2 == 0 { 0.0 } else { 5.5 * s };
        for x in 0..(w / (11.0 * s)) as i32 + 2 {
            disc(m, x as f32 * 11.0 * s + shift, h - (2.0 + y as f32 * 9.5) * s, r, mix(look.back, look.dots, 0.6));
        }
    }
}

fn rays(m: &mut PixmapMut, w: f32, h: f32, at: (f32, f32), look: &Look) {
    let far = w + h;
    let step = std::f32::consts::TAU / 18.0;
    let mut b = PathBuilder::new();
    for i in 0..18 {
        let a = i as f32 * step + 0.1;
        b.move_to(at.0, at.1);
        b.line_to(at.0 + far * a.cos(), at.1 + far * a.sin());
        b.line_to(at.0 + far * (a + step / 2.0).cos(), at.1 + far * (a + step / 2.0).sin());
        b.close();
    }
    if let Some(p) = b.finish() {
        m.fill_path(&p, &paint(look.rays), FillRule::Winding, Transform::identity(), None);
    }
}

/// The top of a page, with a round window for the character's face.
pub fn banner(w: f32, h: f32, s: f32, look: &Look) -> Option<Pixmap> {
    let mut m = Pixmap::new(w as u32, h as u32)?;
    fill(&mut m, look.back);
    let mut p = m.as_mut();
    if look.contrast {
        bar(&mut p, 0.0, h - 2.0 * s, w, 2.0 * s, look.ink);
    } else if look.comic {
        rays(&mut p, w, h, FACE.map(|v| v * s).into(), look);
        bar(&mut p, 0.0, h - 3.0 * s, w, 3.0 * s, INK);
    } else {
        oval(&mut p, (w * 0.62, h * 0.30, w * 0.6, h * 1.6), mix(look.back, look.rays, 0.45));
        oval(&mut p, (-0.2 * w, h * 0.72, w * 0.8, h), mix(look.back, look.rays, 0.45));
    }
    Some(m)
}

/// The middle of the round window in the banner, and its radius.
pub const FACE: [f32; 2] = [82.0, 57.0];
pub const FACE_R: f32 = 44.0;

/// An on/off switch. The knob's side shows the state, not only the colour.
pub fn switch(m: &mut PixmapMut, x: f32, y: f32, s: f32, on: bool) {
    let c = if on { ACCENT } else { (0x8d, 0x7c, 0x92) };
    boxed(m, (x, y, 44.0 * s, 24.0 * s), 12.0 * s, if on { c } else { WHITE }, c, 2.0 * s);
    disc(m, x + if on { 32.0 } else { 12.0 } * s, y + 12.0 * s, if on { 8.0 } else { 6.5 } * s, if on { WHITE } else { c });
    if on {
        stroke(m, &[(x + 10.0 * s, y + 12.5 * s), (x + 13.5 * s, y + 16.0 * s), (x + 19.0 * s, y + 9.0 * s)], 2.0 * s, WHITE);
    }
}

/// Writes one line of text on top of a drawing.
pub fn write(dc: HDC, text: &str, font: HFONT, c: Rgb, mut r: RECT, how: DRAW_TEXT_FORMAT) {
    let mut t = wide(text);
    t.pop();
    unsafe {
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, gdi(c));
        let old = SelectObject(dc, font);
        DrawTextW(dc, &mut t, &mut r, how | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(dc, old);
    }
}

fn paint(c: Rgb) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(Color::from_rgba8(c.0, c.1, c.2, 255));
    p.anti_alias = true;
    p
}

pub fn fill(m: &mut Pixmap, c: Rgb) {
    m.fill(Color::from_rgba8(c.0, c.1, c.2, 255));
}

fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    let k = r * 0.5523;
    let mut b = PathBuilder::new();
    b.move_to(x + r, y);
    b.line_to(x + w - r, y);
    b.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    b.line_to(x + w, y + h - r);
    b.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    b.line_to(x + r, y + h);
    b.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    b.line_to(x, y + r);
    b.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    b.close();
    b.finish()
}

/// A rounded box with an inner outline `line` wide.
pub fn boxed(m: &mut PixmapMut, (x, y, w, h): (f32, f32, f32, f32), r: f32, face: Rgb, edge: Rgb, line: f32) {
    let i = line / 2.0;
    if let Some(p) = rounded(x + i, y + i, w - line, h - line, r - i) {
        m.fill_path(&p, &paint(face), FillRule::Winding, Transform::identity(), None);
        if line > 0.0 {
            m.stroke_path(&p, &paint(edge), &Stroke { width: line, ..Default::default() }, Transform::identity(), None);
        }
    }
}

pub fn disc(m: &mut PixmapMut, x: f32, y: f32, r: f32, c: Rgb) {
    if let Some(p) = PathBuilder::from_circle(x, y, r) {
        m.fill_path(&p, &paint(c), FillRule::Winding, Transform::identity(), None);
    }
}

pub fn bar(m: &mut PixmapMut, x: f32, y: f32, w: f32, h: f32, c: Rgb) {
    if let Some(r) = Rect::from_xywh(x, y, w, h) {
        m.fill_rect(r, &paint(c), Transform::identity(), None);
    }
}

pub fn oval(m: &mut PixmapMut, (x, y, w, h): (f32, f32, f32, f32), c: Rgb) {
    if let Some(p) = Rect::from_xywh(x, y, w, h).and_then(PathBuilder::from_oval) {
        m.fill_path(&p, &paint(c), FillRule::Winding, Transform::identity(), None);
    }
}

/// A soft shadow on the floor.
pub fn shade(m: &mut PixmapMut, x: f32, y: f32, a: f32, b: f32) {
    for k in [1.0, 0.8, 0.6] {
        if let Some(p) = Rect::from_xywh(x - a * k, y - b * k, 2.0 * a * k, 2.0 * b * k).and_then(PathBuilder::from_oval) {
            let mut c = paint(INK);
            c.set_color_rgba8(INK.0, INK.1, INK.2, 34);
            m.fill_path(&p, &c, FillRule::Winding, Transform::identity(), None);
        }
    }
}

/// How far the curls of a cloud reach beyond its inside.
pub const CURL: f32 = 11.0;

/// A small cloud round the box (x, y, w, h), where the words go, with a soft shade and an
/// outline. Two puffs lead from `foot` on the edge of the box to `tip`, by the character.
pub fn speech(m: &mut PixmapMut, (x, y, w, h): (f32, f32, f32, f32), point: Option<((f32, f32), (f32, f32))>, s: f32, look: &Look) {
    let (edge, line) = if look.contrast { (look.ink, 2.0 * s) } else if look.comic { (INK, 2.5 * s) } else { (mix(look.back, INK, 0.22), 1.75 * s) };
    let mut b = PathBuilder::new();
    if let Some(r) = Rect::from_xywh(x, y, w, h) {
        b.push_rect(r);
    }
    // Curls along each side; all go round the same way, so that together they are one shape.
    let (r, corner) = (25.0 * s, 15.0 * s);
    let reach = [CURL, 8.5, 10.5, 7.5, 10.0];
    let mut n = 0;
    for (ax, ay, bx, by, out) in [
        (x + corner, y, x + w - corner, y, (0.0, -1.0)),
        (x + w, y + corner, x + w, y + h - corner, (1.0, 0.0)),
        (x + w - corner, y + h, x + corner, y + h, (0.0, 1.0)),
        (x, y + h - corner, x, y + corner, (-1.0, 0.0)),
    ] {
        let long: f32 = (bx - ax).abs() + (by - ay).abs();
        let parts = (long / (38.0 * s)).round().max(1.0);
        for i in 0..parts as i32 {
            let k = (i as f32 + 0.5) / parts;
            // Seen from the edge, the middle of a curl lies inside.
            let deep = r - reach[n % reach.len()] * s;
            n += 1;
            b.push_circle(ax + (bx - ax) * k - out.0 * deep, ay + (by - ay) * k - out.1 * deep, r);
        }
    }
    for (cx, cy) in [(x, y), (x + w, y), (x, y + h), (x + w, y + h)] {
        let (dx, dy) = ((x + w / 2.0 - cx).signum(), (y + h / 2.0 - cy).signum());
        b.push_circle(cx + dx * 13.0 * s, cy + dy * 13.0 * s, 20.0 * s);
    }
    if let Some(((ax, ay), (bx, by))) = point {
        let long = (bx - ax).hypot(by - ay).max(1.0);
        // The last one ends at the tip, the first one sits just off the curls.
        for (r, at) in [(5.2 * s, (CURL + 7.0) * s), (3.0 * s, long - 3.0 * s)] {
            let k = at.max(0.0) / long;
            b.push_circle(ax + (bx - ax) * k, ay + (by - ay) * k, r);
        }
    }
    let Some(shape) = b.finish() else { return };
    let round = |width: f32| Stroke { width, line_join: LineJoin::Round, ..Default::default() };
    if !look.contrast {
        let down = Transform::from_translate(0.0, 3.0 * s);
        for k in 1..6 {
            let mut c = paint(INK);
            c.set_color_rgba8(INK.0, INK.1, INK.2, 12);
            m.stroke_path(&shape, &c, &round(2.0 * line + k as f32 * 3.0 * s), down, None);
        }
    }
    m.stroke_path(&shape, &paint(edge), &round(2.0 * line), Transform::identity(), None);
    m.fill_path(&shape, &paint(look.paper), FillRule::Winding, Transform::identity(), None);
}

/// The ring round the clock: `left` of 1 is a full ring, 0 an empty one.
pub fn ring(m: &mut PixmapMut, x: f32, y: f32, r: f32, width: f32, left: f32, track: Rgb, c: Rgb) {
    let arc = |share: f32| -> Vec<(f32, f32)> {
        (0..=(share * 72.0).ceil() as i32)
            .map(|i| {
                let a = (i as f32 / 72.0).min(share) * std::f32::consts::TAU;
                (x - r * a.sin(), y - r * a.cos())
            })
            .collect()
    };
    stroke(m, &arc(1.0), width, track);
    if left > 0.0 {
        stroke(m, &arc(left.min(1.0)), width, c);
    }
}

/// A gold coin with two bars: a pause button, and the mark that ends a verse.
pub fn coin(size: u32) -> Pixmap {
    let mut m = Pixmap::new(size, size).expect("icon size");
    let s = size as f32 / 32.0;
    disc(&mut m.as_mut(), 16.0 * s, 16.0 * s, 15.5 * s, INK);
    disc(&mut m.as_mut(), 16.0 * s, 16.0 * s, 13.0 * s, GOLD);
    for x in [10.2, 17.8] {
        boxed(&mut m.as_mut(), (x * s, 8.5 * s, 4.0 * s, 15.0 * s), 2.0 * s, INK, INK, 0.0);
    }
    m
}

fn bgra(m: &Pixmap) -> Vec<u8> {
    swapped(m.data())
}

fn swapped(d: &[u8]) -> Vec<u8> {
    let mut d = d.to_vec();
    for p in d.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    d
}

fn header(w: u32, h: u32) -> BITMAPINFO {
    BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w as i32, biHeight: -(h as i32), biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() }
}

pub fn blit(dc: HDC, m: &Pixmap, x: i32, y: i32) {
    let (w, h) = (m.width(), m.height());
    let d = bgra(m);
    unsafe { SetDIBitsToDevice(dc, x, y, w, h, 0, 0, 0, h, d.as_ptr() as _, &header(w, h), DIB_RGB_COLORS) };
}

/// Gives a layered window its picture and its place.
pub fn layer(h: HWND, m: &Pixmap, x: i32, y: i32) {
    use windows::Win32::Foundation::{POINT, SIZE};
    let size = SIZE { cx: m.width() as i32, cy: m.height() as i32 };
    unsafe {
        let mut bits = std::ptr::null_mut();
        let Ok(b) = CreateDIBSection(None, &header(m.width(), m.height()), DIB_RGB_COLORS, &mut bits, None, 0) else { return };
        let d = bgra(m);
        // SAFETY: the bitmap has exactly this size, four bytes a pixel.
        std::ptr::copy_nonoverlapping(d.as_ptr(), bits as *mut u8, d.len());
        let dc = CreateCompatibleDC(None);
        let old = SelectObject(dc, b);
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        let _ = UpdateLayeredWindow(h, None, Some(&POINT { x, y }), Some(&size), dc, Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA);
        SelectObject(dc, old);
        let _ = DeleteDC(dc);
        let _ = DeleteObject(b);
    }
}

/// Only the rows from `top` to just before `end`, at the same place.
pub fn blit_rows(dc: HDC, m: &Pixmap, top: u32, end: u32, shift: i32) {
    let (w, line) = (m.width(), m.width() as usize * 4);
    if top >= end || end > m.height() {
        return;
    }
    let d = swapped(&m.data()[top as usize * line..end as usize * line]);
    let h = end - top;
    unsafe { SetDIBitsToDevice(dc, 0, top as i32 + shift, w, h, 0, 0, 0, h, d.as_ptr() as _, &header(w, h), DIB_RGB_COLORS) };
}

/// A brush that repeats a picture, so that words can lie on it.
pub fn pattern(m: &Pixmap) -> HBRUSH {
    unsafe {
        let mut bits = std::ptr::null_mut();
        let Ok(b) = CreateDIBSection(None, &header(m.width(), m.height()), DIB_RGB_COLORS, &mut bits, None, 0) else { return HBRUSH::default() };
        let d = bgra(m);
        std::ptr::copy_nonoverlapping(d.as_ptr(), bits as *mut u8, d.len());
        let brush = CreatePatternBrush(b);
        let _ = DeleteObject(b);
        brush
    }
}

pub fn icon(m: &Pixmap) -> HICON {
    unsafe {
        let mut bits = std::ptr::null_mut();
        let Ok(color) = CreateDIBSection(None, &header(m.width(), m.height()), DIB_RGB_COLORS, &mut bits, None, 0) else { return HICON::default() };
        // Icons want colours that are not multiplied by their transparency.
        let mut d = bgra(m);
        for p in d.chunks_exact_mut(4) {
            let a = p[3] as u32;
            if a > 0 {
                for c in &mut p[..3] {
                    *c = (*c as u32 * 255 / a).min(255) as u8;
                }
            }
        }
        std::ptr::copy_nonoverlapping(d.as_ptr(), bits as *mut u8, d.len());
        let mask = CreateBitmap(m.width() as i32, m.height() as i32, 1, 1, None);
        let i = CreateIconIndirect(&ICONINFO { fIcon: true.into(), hbmMask: mask, hbmColor: color, ..Default::default() });
        let _ = DeleteObject(color);
        let _ = DeleteObject(mask);
        i.unwrap_or_default()
    }
}

pub fn text_of(h: HWND) -> String {
    let mut b = [0u16; 512];
    let n = unsafe { GetWindowTextW(h, &mut b) };
    String::from_utf16_lossy(&b[..n as usize])
}

/// Draws one of our pill buttons, with a clear ring when it has the keyboard focus.
pub fn button(d: &DRAWITEMSTRUCT, look: &Look, behind: Rgb, main: bool, dpi: u32) {
    let s = dpi as f32 / 96.0;
    let r = d.rcItem;
    let (w, h) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
    let Some(mut m) = Pixmap::new(w as u32, h as u32) else { return };
    fill(&mut m, behind);
    let (face, text) = if main { (look.main, look.main_text) } else { (look.paper, look.ink) };
    let lip = if look.contrast { look.ink } else if main { GOLD_DEEP } else { (0xa8, 0x74, 0x0f) };
    let down = d.itemState.0 & ODS_SELECTED.0 != 0;
    let ring = 4.0 * s;
    if d.itemState.0 & ODS_FOCUS.0 != 0 {
        boxed(&mut m.as_mut(), (0.0, 0.0, w, h), h / 2.0, behind, if look.contrast { look.ink } else { look.text }, 2.5 * s);
    }
    // A raised key: the darker lip shows below the face until it is pressed.
    let (w2, h2) = (w - 2.0 * ring, h - 2.0 * ring);
    let sink = if down { 2.0 * s } else { 0.0 };
    boxed(&mut m.as_mut(), (ring, ring, w2, h2), h / 2.0, lip, lip, 0.0);
    boxed(&mut m.as_mut(), (ring, ring + sink, w2, h2 - 3.0 * s), h / 2.0, face, lip, if main && !look.contrast { 0.0 } else { 1.5 * s });
    blit(d.hDC, &m, r.left, r.top);
    let font = HFONT(unsafe { SendMessageW(d.hwndItem, WM_GETFONT, None, None) }.0 as _);
    let shift = (sink - 1.0 * s) as i32;
    write(d.hDC, &text_of(d.hwndItem), font, text, RECT { top: r.top + shift, bottom: r.bottom + shift, ..r }, DT_CENTER);
}

/// One tab of the strip at the top of the window.
pub fn tab(d: &DRAWITEMSTRUCT, look: &Look, here: bool, dpi: u32) {
    let s = dpi as f32 / 96.0;
    let r = d.rcItem;
    let (w, h) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
    let Some(mut m) = Pixmap::new(w as u32, h as u32) else { return };
    fill(&mut m, look.paper);
    let (face, text) = if !here { (look.paper, look.ink) } else if look.contrast { (look.main, look.main_text) } else { (ACCENT, WHITE) };
    if d.itemState.0 & ODS_FOCUS.0 != 0 {
        boxed(&mut m.as_mut(), (0.0, 0.0, w, h), h / 2.0, look.paper, look.ink, 2.0 * s);
    }
    boxed(&mut m.as_mut(), (3.5 * s, 3.5 * s, w - 7.0 * s, h - 7.0 * s), h / 2.0, face, face, 0.0);
    blit(d.hDC, &m, r.left, r.top);
    let font = HFONT(unsafe { SendMessageW(d.hwndItem, WM_GETFONT, None, None) }.0 as _);
    write(d.hDC, &text_of(d.hwndItem), font, text, r, DT_CENTER);
}

/// The round minus and plus beside a number.
pub fn nudger(d: &DRAWITEMSTRUCT, look: &Look, behind: Rgb, plus: bool, dpi: u32) {
    let s = dpi as f32 / 96.0;
    let r = d.rcItem;
    let (w, h) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
    let Some(mut m) = Pixmap::new(w as u32, h as u32) else { return };
    fill(&mut m, behind);
    let off = d.itemState.0 & ODS_DISABLED.0 != 0;
    let down = d.itemState.0 & ODS_SELECTED.0 != 0;
    let (face, sign) = match (look.contrast, off, down) {
        (true, ..) => (look.paper, look.ink),
        (_, true, _) => (WHITE, EDGE),
        (_, _, true) => (GOLD_DEEP, WHITE),
        _ => (GOLD, INK),
    };
    disc(&mut m.as_mut(), w / 2.0, h / 2.0, w / 2.0 - 0.5, face);
    let a = 4.2 * s;
    stroke(&mut m.as_mut(), &[(w / 2.0 - a, h / 2.0), (w / 2.0 + a, h / 2.0)], 2.2 * s, sign);
    if plus {
        stroke(&mut m.as_mut(), &[(w / 2.0, h / 2.0 - a), (w / 2.0, h / 2.0 + a)], 2.2 * s, sign);
    }
    blit(d.hDC, &m, r.left, r.top);
}

/// Height in pixels of a text when wrapped to a width.
pub fn tall(text: &str, font: HFONT, width: i32) -> i32 {
    let mut t = wide(text);
    t.pop();
    let mut r = RECT { right: width, ..Default::default() };
    unsafe {
        let dc = GetDC(None);
        let old = SelectObject(dc, font);
        DrawTextW(dc, &mut t, &mut r, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
        SelectObject(dc, old);
        ReleaseDC(None, dc);
    }
    r.bottom
}

pub fn set_text(h: HWND, s: &str) {
    if text_of(h) != s {
        let t = wide(s);
        let _ = unsafe { SetWindowTextW(h, PCWSTR(t.as_ptr())) };
    }
}

/// Three soft bell notes, made here so that no sound file is needed.
pub fn chime_wav() -> Vec<u8> {
    const RATE: u32 = 22_050;
    let n = RATE as usize * 22 / 10;
    let mut pcm = vec![0f32; n];
    for (f, at) in [(392.0f32, 0.0f32), (587.33, 0.28), (783.99, 0.56)] {
        for (i, v) in pcm.iter_mut().enumerate() {
            let t = i as f32 / RATE as f32 - at;
            if t > 0.0 {
                let env = (t / 0.02).min(1.0) * (-3.4 * t).exp();
                *v += env * 0.17 * ((f * t * std::f32::consts::TAU).sin() + 0.25 * (2.0 * f * t * std::f32::consts::TAU).sin() * (-4.0 * t).exp());
            }
        }
    }
    let size = (n * 2) as u32;
    let mut w = Vec::with_capacity(44 + n * 2);
    w.extend(b"RIFF");
    w.extend((36 + size).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(RATE.to_le_bytes());
    w.extend((RATE * 2).to_le_bytes());
    w.extend(2u16.to_le_bytes());
    w.extend(16u16.to_le_bytes());
    w.extend(b"data");
    w.extend(size.to_le_bytes());
    for (i, v) in pcm.iter().enumerate() {
        // Fade the very end so that it stops without a click.
        let k = ((n - i) as f32 / 2000.0).min(1.0);
        w.extend(((v * k * 32767.0) as i16).to_le_bytes());
    }
    w
}
