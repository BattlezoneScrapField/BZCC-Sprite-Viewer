//! Drawing with GDI: hard pixels, no smoothing. All sizes are in units of a
//! 96 dpi screen; the canvas scales them.

use windows_sys::Win32::Foundation::{COLORREF, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;

use super::sight::Sight;
use crate::picture::Picture;

const fn rgb(hex: u32) -> COLORREF {
    (hex & 0xFF) << 16 | (hex & 0xFF00) | hex >> 16
}

pub const BACKGROUND: COLORREF = rgb(0x1A1810);
pub const SURFACE: COLORREF = rgb(0x332E22);
pub const SURFACE_RAISED: COLORREF = rgb(0x3D372A);
pub const SURFACE_ALT: COLORREF = rgb(0x453D30);
pub const BORDER_DARK: COLORREF = rgb(0x100E08);
pub const BORDER_HIGHLIGHT: COLORREF = rgb(0xF0D060);
pub const BEVEL_LIGHT: COLORREF = rgb(0x75663D);
pub const TEXT: COLORREF = rgb(0xD4C89A);
pub const TEXT_SECONDARY: COLORREF = rgb(0x9C9371);
pub const TEXT_MUTED: COLORREF = rgb(0x6E674E);
pub const ACCENT_DEEP: COLORREF = rgb(0x004C4C);
pub const DANGER_TEXT: COLORREF = rgb(0xD66464);
pub const DEEP: COLORREF = rgb(0x14120C);
/// Frames of the sprites that are not chosen.
pub const FRAME: COLORREF = rgb(0x008A8A);

/// A colour of Windows as a pixel of a picture.
fn to_bgr(color: COLORREF) -> u32 {
    (color & 0xFF) << 16 | (color & 0xFF00) | color >> 16
}

/// What is seen through a picture: grey of some lightness.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Behind {
    Squares,
    Black,
    Grey,
    White,
}

impl Behind {
    pub fn number(n: usize) -> Behind {
        [Behind::Squares, Behind::Black, Behind::Grey, Behind::White][n % 4]
    }

    /// The colour of one of the squares.
    pub fn colour(self, x: i32, y: i32) -> COLORREF {
        self.at(x << 3, y << 3) * 0x1_0101
    }

    fn at(self, x: i32, y: i32) -> u32 {
        match self {
            Behind::Squares => [0x2B, 0x55][(((x >> 3) + (y >> 3)) & 1) as usize],
            Behind::Black => 0,
            Behind::Grey => 0x80,
            Behind::White => 0xFF,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl Rect {
    pub fn new(l: i32, t: i32, w: i32, h: i32) -> Rect {
        Rect { l, t, r: l + w, b: t + h }
    }
    pub fn w(&self) -> i32 {
        self.r - self.l
    }
    pub fn h(&self) -> i32 {
        self.b - self.t
    }
    pub fn has(&self, (x, y): (i32, i32)) -> bool {
        x >= self.l && x < self.r && y >= self.t && y < self.b
    }
    pub fn inset(&self, n: i32) -> Rect {
        Rect { l: self.l + n, t: self.t + n, r: self.r - n, b: self.b - n }
    }
    /// Cuts a strip off and leaves the rest.
    pub fn top(&mut self, h: i32) -> Rect {
        let cut = Rect { b: self.t + h, ..*self };
        self.t += h;
        cut
    }
    pub fn bottom(&mut self, h: i32) -> Rect {
        let cut = Rect { t: self.b - h, ..*self };
        self.b -= h;
        cut
    }
    pub fn left(&mut self, w: i32) -> Rect {
        let cut = Rect { r: self.l + w, ..*self };
        self.l += w;
        cut
    }
    pub fn right(&mut self, w: i32) -> Rect {
        let cut = Rect { l: self.r - w, ..*self };
        self.r -= w;
        cut
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Font {
    Small,
    Normal,
    Bold,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
}

pub struct Fonts {
    pub dpi: i32,
    handles: [HFONT; 3],
}

impl Fonts {
    pub fn new(dpi: i32) -> Fonts {
        let make = |size: i32, weight: u32| {
            let face = crate::wide("Verdana");
            unsafe {
                CreateFontW(
                    -(size * dpi + 48) / 96,
                    0,
                    0,
                    0,
                    weight as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as u32,
                    OUT_DEFAULT_PRECIS as u32,
                    CLIP_DEFAULT_PRECIS as u32,
                    NONANTIALIASED_QUALITY as u32,
                    0,
                    face.as_ptr(),
                )
            }
        };
        Fonts { dpi, handles: [make(10, FW_NORMAL), make(11, FW_NORMAL), make(11, FW_BOLD)] }
    }
    pub fn get(&self, f: Font) -> HFONT {
        self.handles[f as usize]
    }
}

impl Drop for Fonts {
    fn drop(&mut self) {
        for f in self.handles {
            unsafe { DeleteObject(f) };
        }
    }
}

pub struct Canvas<'a> {
    pub dc: HDC,
    pub fonts: &'a Fonts,
}

impl Canvas<'_> {
    pub fn px(&self, n: i32) -> i32 {
        (n * self.fonts.dpi + 48).div_euclid(96)
    }
    pub fn rect(&self, r: Rect) -> RECT {
        RECT { left: self.px(r.l), top: self.px(r.t), right: self.px(r.r), bottom: self.px(r.b) }
    }

    fn fill_px(&self, r: RECT, color: COLORREF) {
        unsafe {
            SetDCBrushColor(self.dc, color);
            FillRect(self.dc, &r, GetStockObject(DC_BRUSH));
        }
    }
    pub fn fill(&self, r: Rect, color: COLORREF) {
        self.fill_px(self.rect(r), color);
    }

    fn frame_px(&self, r: RECT, width: i32, top_left: COLORREF, bottom_right: COLORREF) {
        let w = width.max(1);
        self.fill_px(RECT { bottom: r.top + w, ..r }, top_left);
        self.fill_px(RECT { right: r.left + w, ..r }, top_left);
        self.fill_px(RECT { top: r.bottom - w, ..r }, bottom_right);
        self.fill_px(RECT { left: r.right - w, ..r }, bottom_right);
    }
    pub fn raised(&self, r: Rect, face: COLORREF) {
        self.fill(r, face);
        self.frame_px(self.rect(r), self.px(2), BEVEL_LIGHT, BORDER_DARK);
    }
    pub fn sunken(&self, r: Rect, face: COLORREF) {
        self.fill(r, face);
        self.frame_px(self.rect(r), self.px(2), BORDER_DARK, BEVEL_LIGHT);
    }
    pub fn outline(&self, r: Rect, color: COLORREF) {
        self.frame_px(self.rect(r), 1, color, color);
    }

    pub fn width(&self, text: &str, font: Font) -> i32 {
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE { cx: 0, cy: 0 };
        unsafe {
            SelectObject(self.dc, self.fonts.get(font));
            GetTextExtentPoint32W(self.dc, units.as_ptr(), units.len() as i32, &mut size);
        }
        (size.cx * 96 + self.fonts.dpi - 1) / self.fonts.dpi
    }

    pub fn text(&self, r: Rect, text: &str, font: Font, color: COLORREF, align: Align) {
        self.draw_text(r, text, font, color, {
            DT_SINGLELINE
                | DT_VCENTER
                | match align {
                    Align::Left => DT_LEFT | DT_END_ELLIPSIS,
                    Align::Center => DT_CENTER | DT_END_ELLIPSIS,
                }
        });
    }
    /// Several lines, broken between words.
    pub fn paragraph(&self, r: Rect, text: &str, color: COLORREF) {
        self.draw_text(r, text, Font::Normal, color, DT_LEFT | DT_WORDBREAK | DT_END_ELLIPSIS);
    }
    fn draw_text(&self, r: Rect, text: &str, font: Font, color: COLORREF, flags: u32) {
        if r.w() <= 0 || text.is_empty() {
            return;
        }
        let mut units: Vec<u16> = text.encode_utf16().collect();
        let mut rect = self.rect(r);
        unsafe {
            SelectObject(self.dc, self.fonts.get(font));
            SetTextColor(self.dc, color);
            SetBkMode(self.dc, TRANSPARENT as i32);
            DrawTextW(self.dc, units.as_mut_ptr(), units.len() as i32, &mut rect, flags | DT_NOPREFIX);
        }
    }

    /// Frames in pixels of the screen, only inside of `area`.
    pub fn frames(&self, area: [i32; 4], frames: &[([i32; 4], COLORREF)]) {
        let [l, t, w, h] = area;
        unsafe {
            let saved = SaveDC(self.dc);
            IntersectClipRect(self.dc, l, t, l + w, t + h);
            for &([left, top, right, bottom], color) in frames {
                self.frame_px(RECT { left, top, right, bottom }, 1, color, color);
            }
            RestoreDC(self.dc, saved);
        }
    }

    /// A picture with hard pixels over what is seen behind it.
    pub fn picture(&self, sight: &Sight, picture: &Picture, behind: Behind) {
        let [left, top, w, h] = sight.area;
        if w <= 0 || h <= 0 {
            return;
        }
        let (corner, zoom) = (sight.corner(), sight.zoom());
        let (begin_x, begin_y) = (left - corner.0, top - corner.1);
        // How many pixels of the picture one of the screen shows, or the other way round.
        let (many, big) = if zoom < 1.0 { ((1.0 / zoom) as i32, 1) } else { (1, zoom as i32) };
        let from = |n: i32| if many > 1 { n * many } else { n.div_euclid(big) };
        let outside = to_bgr(DEEP);
        let mut data = vec![outside; (w * h) as usize];
        for (y, row) in data.chunks_exact_mut(w as usize).enumerate() {
            let py = from(y as i32 + begin_y);
            if py < 0 || py >= picture.h as i32 {
                continue;
            }
            for (x, to) in row.iter_mut().enumerate() {
                let px = from(x as i32 + begin_x);
                if px < 0 || px >= picture.w as i32 {
                    continue;
                }
                let back = behind.at(x as i32 + begin_x, y as i32 + begin_y);
                let (mut sum, mut alpha, mut count) = ([0u32; 3], 0u32, 0u32);
                for y in py..(py + many).min(picture.h as i32) {
                    for x in px..(px + many).min(picture.w as i32) {
                        let [r, g, b, a] = picture.pixels[y as usize * picture.w + x as usize].map(u32::from);
                        (sum[0], sum[1], sum[2]) = (sum[0] + r * a, sum[1] + g * a, sum[2] + b * a);
                        (alpha, count) = (alpha + a, count + 1);
                    }
                }
                let all = 255 * count;
                let mix = |i: usize| (sum[i] + back * (all - alpha) + all / 2) / all;
                *to = mix(0) << 16 | mix(1) << 8 | mix(2);
            }
        }
        unsafe {
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            (info.bmiHeader.biWidth, info.bmiHeader.biHeight) = (w, -h);
            (info.bmiHeader.biPlanes, info.bmiHeader.biBitCount) = (1, 32);
            let bits = data.as_ptr() as *const _;
            SetDIBitsToDevice(
                self.dc,
                left,
                top,
                w as u32,
                h as u32,
                0,
                0,
                0,
                h as u32,
                bits,
                &info,
                DIB_RGB_COLORS,
            );
        }
    }

    /// A tick made of squares inside a 13 by 13 box.
    pub fn tick(&self, r: Rect, color: COLORREF) {
        for (x, y) in [(3, 6), (4, 7), (5, 8), (6, 7), (7, 6), (8, 5), (9, 4)] {
            self.fill(Rect::new(r.l + x, r.t + y - 1, 1, 3), color);
        }
    }
}
