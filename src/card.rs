//! The achievement's card over the game, painted here pixel by pixel. On Windows it is a small
//! window of its own that takes no click and never the focus ([`show`]); PengVIn draws it itself.

use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};

use crate::mapa::achievements::Ach;
use crate::mapa::page_achievements::rarity_color;

type Rgb = [u8; 3];
/// The card's size at a screen 1080 lines high.
pub const W: f32 = 410.0;
pub const H: f32 = 104.0;
pub const FADE: f32 = 0.25;

/// A picture with its own transparency: colour and cover (0 to 1) of each point.
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[f32; 4]>,
}

impl Canvas {
    fn blend(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if a <= 0.0 || x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        let p = &mut self.px[y as usize * self.w + x as usize];
        let a = a.min(1.0);
        for i in 0..3 {
            p[i] = f32::from(c[i]) * a + p[i] * (1.0 - a);
        }
        p[3] = a + p[3] * (1.0 - a);
    }

    /// Fills where `cover` (a distance to the edge in pixels, inside above 0) says so.
    fn shape(&mut self, c: Rgb, inside: impl Fn(f32, f32) -> f32) {
        for y in 0..self.h {
            for x in 0..self.w {
                let d = inside(x as f32 + 0.5, y as f32 + 0.5);
                self.blend(x as i32, y as i32, c, (d + 0.5).clamp(0.0, 1.0));
            }
        }
    }

    /// Words from `x`, their line's top at `y`, ending in "…" where they pass `most`.
    fn words(&mut self, font: &FontRef<'_>, size: f32, x: f32, y: f32, most: f32, c: Rgb, text: &str) {
        let scaled = font.as_scaled(PxScale::from(size));
        let base = y + scaled.ascent();
        let wide = |s: &str| s.chars().map(|ch| scaled.h_advance(font.glyph_id(ch))).sum::<f32>();
        let mut text = text.to_owned();
        if wide(&text) > most {
            while !text.is_empty() && wide(&text) + wide("…") > most {
                text.pop();
            }
            text = format!("{}…", text.trim_end());
        }
        let mut at = x;
        for ch in text.chars() {
            let id = font.glyph_id(ch);
            let glyph = id.with_scale_and_position(size, point(at, base));
            at += scaled.h_advance(id);
            if let Some(o) = font.outline_glyph(glyph) {
                let b = o.px_bounds();
                o.draw(|gx, gy, cover| self.blend(b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32, c, cover));
            }
        }
    }
}

/// The distance to the edge of a rounded box, above 0 inside it.
fn rounded(px: f32, py: f32, [l, t, r, b]: [f32; 4], radius: f32) -> f32 {
    let dx = (l + radius - px).max(px - (r - radius));
    let dy = (t + radius - py).max(py - (b - radius));
    let out = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0);
    radius - out
}

pub fn paint(item: &Ach, english: bool, s: f32, left: f32) -> Canvas {
    let load = |b: &'static [u8]| FontRef::try_from_slice(b).expect("a font of the mod's own");
    let bold = load(include_bytes!("../assets/fonts/Archivo-Bold.ttf"));
    let head = load(include_bytes!("../assets/fonts/Archivo-ExtraBold.ttf"));
    let plain = load(include_bytes!("../assets/fonts/Archivo-Regular.ttf"));
    let colour = rarity_color(item.rarity);
    let accent = [colour.r(), colour.g(), colour.b()];
    let (w, h) = ((W * s).round(), (H * s).round());
    let mut c = Canvas { w: w as usize, h: h as usize, px: vec![[0.0; 4]; w as usize * h as usize] };
    c.shape(accent, |x, y| rounded(x, y, [0.0, 0.0, w, h], 16.0 * s));
    let edge = 1.8 * s;
    c.shape([24, 13, 40], |x, y| rounded(x, y, [edge, edge, w - edge, h - edge], 14.2 * s));
    // The medal: a ring with a cup in it.
    let (mx, my) = (43.0 * s, 44.0 * s);
    let far = |x: f32, y: f32, cx: f32, cy: f32| (x - cx).hypot(y - cy);
    c.shape(accent, |x, y| 27.0 * s - far(x, y, mx, my));
    c.shape([48, 28, 74], |x, y| 24.0 * s - far(x, y, mx, my));
    let at = |l: f32, t: f32, r: f32, b: f32| [mx + l * s, my + t * s, mx + r * s, my + b * s];
    // Its handles behind the bowl, then the bowl (square above, round below), the stem and the foot.
    c.shape(accent, |x, y| (2.0 * s - (far(x, y, mx, my - 6.0 * s) - 11.0 * s).abs()).min(7.0 * s - (y - (my - 6.0 * s)).abs()));
    let (bowl, stem, foot) = (at(-8.5, -13.0, 8.5, -4.0), at(-2.0, 2.0, 2.0, 10.0), at(-7.5, 9.0, 7.5, 13.0));
    c.shape(accent, |x, y| rounded(x, y, bowl, 1.5 * s).max((8.5 * s - far(x, y, mx, my - 5.0 * s)).min(y - (my - 6.0 * s))));
    c.shape(accent, |x, y| rounded(x, y, stem, 0.5 * s).max(rounded(x, y, foot, 1.5 * s)));
    let (x, most) = (84.0 * s, w - 102.0 * s);
    let first = if english { "ACHIEVEMENT UNLOCKED" } else { "CONQUISTA DESBLOQUEADA" };
    c.words(&bold, 14.0 * s, x, 13.0 * s, most, accent, &format!("{first}  ·  +{} PTS", item.points));
    c.words(&head, 21.0 * s, x, 30.0 * s, most, [255, 246, 244], &item.title);
    c.words(&plain, 15.5 * s, x, 56.0 * s, most, [198, 182, 222], &item.what);
    // How long it still stays.
    let (l, r, t) = (18.0 * s, w - 18.0 * s, h - 19.0 * s);
    c.shape([48, 30, 74], |x, y| rounded(x, y, [l, t, r, t + 4.0 * s], 2.0 * s));
    let end = l + (r - l) * left.clamp(0.0, 1.0);
    if end - l > 4.0 * s {
        c.shape(accent, |x, y| rounded(x, y, [l, t, end, t + 4.0 * s], 2.0 * s));
    }
    c
}

#[cfg(windows)]
pub use window::show;

#[cfg(windows)]
mod window {
    use std::sync::{OnceLock, mpsc};
    use std::time::{Duration, Instant};

    use windows_sys::Win32::Foundation::{HWND, POINT, SIZE};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    use super::{Ach, FADE, H, W, paint};
    use crate::mapa::page_achievements::TOAST_SECONDS;

    /// Puts a card in the queue; they show one after the other.
    pub fn show(item: Ach, english: bool) {
        static QUEUE: OnceLock<mpsc::Sender<(Ach, bool)>> = OnceLock::new();
        let queue = QUEUE.get_or_init(|| {
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                for (item, english) in rx {
                    present(&item, english);
                }
            });
            tx
        });
        let _ = queue.send((item, english));
    }

    /// Shows one card for its time, on a thread of its own.
    fn present(item: &Ach, english: bool) {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let name: Vec<u16> = "Mapa do Falkz - Conquista\0".encode_utf16().collect();
        // SAFETY: a window made, used and destroyed on this thread, terminated strings, structures of
        // the sizes these calls ask for, and GDI's objects let go after the last use.
        unsafe {
            // At the top right of the screen the game is on.
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY), &mut info);
            let m = info.rcMonitor;
            let s = ((m.bottom - m.top) as f32 / 1080.0).clamp(0.8, 2.5);
            let size = SIZE { cx: (W * s).round() as i32, cy: (H * s).round() as i32 };
            let place = POINT { x: m.right - size.cx - (24.0 * s) as i32, y: m.top + (24.0 * s) as i32 };
            let style = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
            let hwnd: HWND = CreateWindowExW(style, class.as_ptr(), name.as_ptr(), WS_POPUP, place.x, place.y, size.cx, size.cy, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null());
            if hwnd.is_null() {
                return;
            }
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            let mut head: BITMAPINFO = std::mem::zeroed();
            head.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            (head.bmiHeader.biWidth, head.bmiHeader.biHeight) = (size.cx, -size.cy);
            (head.bmiHeader.biPlanes, head.bmiHeader.biBitCount) = (1, 32);
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &head, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            if !bitmap.is_null() && !bits.is_null() {
                let old = SelectObject(dc, bitmap);
                let began = Instant::now();
                let mut shown = false;
                loop {
                    let t = began.elapsed().as_secs_f32();
                    if t >= TOAST_SECONDS {
                        break;
                    }
                    let picture = paint(item, english, s, 1.0 - t / TOAST_SECONDS);
                    let out = std::slice::from_raw_parts_mut(bits.cast::<[u8; 4]>(), (size.cx * size.cy) as usize);
                    for (to, p) in out.iter_mut().zip(&picture.px) {
                        // Already multiplied by the cover, as Windows wants it.
                        *to = [p[2] as u8, p[1] as u8, p[0] as u8, (p[3] * 255.0) as u8];
                    }
                    let alpha = (t / FADE).min((TOAST_SECONDS - t) / FADE).clamp(0.0, 1.0);
                    let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (alpha * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
                    UpdateLayeredWindow(hwnd, std::ptr::null_mut(), &place, &size, dc, &POINT { x: 0, y: 0 }, 0, &blend, ULW_ALPHA);
                    if !shown {
                        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                        shown = true;
                    }
                    let mut msg = std::mem::zeroed();
                    while PeekMessageW(&mut msg, hwnd, 0, 0, PM_REMOVE) != 0 {
                        DispatchMessageW(&msg);
                    }
                    // Quick while it fades, slow while only the bar moves.
                    std::thread::sleep(Duration::from_millis(if alpha < 1.0 { 25 } else { 100 }));
                }
                SelectObject(dc, old);
                DeleteObject(bitmap);
            }
            DeleteDC(dc);
            DestroyWindow(hwnd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_is_full_in_its_middle_and_empty_past_its_corner() {
        let b = [0.0, 0.0, 100.0, 40.0];
        assert!(rounded(50.0, 20.0, b, 10.0) > 0.5);
        assert!(rounded(50.0, 1.0, b, 10.0) > 0.5);
        assert!(rounded(0.5, 0.5, b, 10.0) < 0.0);
        assert!(rounded(120.0, 20.0, b, 10.0) < 0.0);
    }
}
