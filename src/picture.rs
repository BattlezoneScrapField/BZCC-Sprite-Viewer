//! Pictures of the game and of its mods: DDS and the usual formats.

use std::path::Path;

use crate::table::Frame;
use crate::tr;

/// Red, green, blue, alpha.
pub type Pixel = [u8; 4];

#[derive(Clone, PartialEq, Eq)]
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<Pixel>,
}

/// Endings of pictures. The game takes the first one that is there.
pub const ENDINGS: [&str; 4] = ["dds", "tga", "png", "bmp"];

/// Far beyond any sheet, so that a damaged file cannot take all memory.
const MOST: usize = 16384;

impl Picture {
    pub fn read(path: &Path) -> Result<Picture, String> {
        let data = std::fs::read(path).map_err(|e| e.to_string())?;
        if data.starts_with(b"DDS ") {
            return dds(&data).ok_or_else(|| {
                tr!("This kind of DDS is not known.", "Такой DDS программа не знает.").into()
            });
        }
        let format = image::ImageFormat::from_path(path).map_err(|e| e.to_string())?;
        let picture = image::load_from_memory_with_format(&data, format).map_err(|e| e.to_string())?;
        let picture = picture.to_rgba8();
        let (w, h) = (picture.width() as usize, picture.height() as usize);
        Ok(Picture { w, h, pixels: picture.into_raw().as_chunks().0.to_vec() })
    }

    /// The kind of file is told by its ending.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let (w, h) = (self.w as u32, self.h as u32);
        image::save_buffer(path, self.pixels.as_flattened(), w, h, image::ColorType::Rgba8)
            .map_err(|e| e.to_string())
    }

    pub fn png(&self) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        let (w, h) = (self.w as u32, self.h as u32);
        let kind = image::ImageFormat::Png;
        _ = image::write_buffer_with_format(
            &mut out,
            self.pixels.as_flattened(),
            w,
            h,
            image::ColorType::Rgba8,
            kind,
        );
        out.into_inner()
    }

    /// Pixels of a frame: left, top, right, bottom. They may lie outside.
    pub fn area(&self, [u, v, w, h, tw, th]: Frame) -> [i32; 4] {
        let at = |n: u32, all: usize, of: u16| {
            let of = (of as u64).max(1);
            ((2 * n as u64 * all as u64 + of) / (2 * of)) as i32
        };
        let (right, bottom) = (u as u32 + w as u32, v as u32 + h as u32);
        [at(u as u32, self.w, tw), at(v as u32, self.h, th), at(right, self.w, tw), at(bottom, self.h, th)]
    }

    /// The part inside of a frame, or nothing when the frame is empty.
    pub fn cut(&self, frame: Frame) -> Option<Picture> {
        let [l, t, r, b] = self.area(frame).map(|n| n as usize);
        let (r, b) = (r.min(self.w), b.min(self.h));
        if l >= r || t >= b {
            return None;
        }
        let pixels = (t..b).flat_map(|y| &self.pixels[y * self.w + l..y * self.w + r]).copied().collect();
        Some(Picture { w: r - l, h: b - t, pixels })
    }
}

/// How the pixels of a DDS are packed.
enum Packed {
    /// Blocks of 4 by 4 pixels: bytes in a block and what unpacks it.
    Blocks(usize, fn(&[u8], &mut [u8], usize)),
    /// Bytes in a pixel and the bits of red, green, blue and alpha.
    Plain(usize, [u32; 4]),
}

fn dds(data: &[u8]) -> Option<Picture> {
    let int = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?));
    let (h, w) = (int(12)? as usize, int(16)? as usize);
    if !(1..=MOST).contains(&w) || !(1..=MOST).contains(&h) {
        return None;
    }
    let (flags, code) = (int(80)?, data.get(84..88)?);
    let mut start = 128;
    let packed = if flags & 4 == 0 {
        let size = int(88)? as usize / 8;
        let mut bits = [int(92)?, int(96)?, int(100)?, if flags & 3 == 0 { 0 } else { int(104)? }];
        // Only light, no colours.
        if flags & 0x20000 != 0 {
            (bits[1], bits[2]) = (bits[0], bits[0]);
        }
        (1..=4).contains(&size).then_some(Packed::Plain(size, bits))?
    } else {
        match code {
            b"DXT1" => Packed::Blocks(8, bcdec_rs::bc1),
            b"DXT2" | b"DXT3" => Packed::Blocks(16, bcdec_rs::bc2),
            b"DXT4" | b"DXT5" => Packed::Blocks(16, bcdec_rs::bc3),
            b"DX10" => {
                start = 148;
                match int(128)? {
                    70..=72 => Packed::Blocks(8, bcdec_rs::bc1),
                    73..=75 => Packed::Blocks(16, bcdec_rs::bc2),
                    76..=78 => Packed::Blocks(16, bcdec_rs::bc3),
                    97..=99 => Packed::Blocks(16, bcdec_rs::bc7),
                    27..=29 => Packed::Plain(4, [0xFF, 0xFF00, 0xFF_0000, 0xFF00_0000]),
                    87 | 90 | 91 => Packed::Plain(4, [0xFF_0000, 0xFF00, 0xFF, 0xFF00_0000]),
                    88 | 92 | 93 => Packed::Plain(4, [0xFF_0000, 0xFF00, 0xFF, 0]),
                    _ => return None,
                }
            }
            _ => return None,
        }
    };
    let data = data.get(start..)?;
    let mut pixels = vec![[0; 4]; w * h];
    match packed {
        Packed::Plain(size, bits) => {
            let data = data.get(..w * h * size)?;
            for (to, from) in pixels.iter_mut().zip(data.chunks_exact(size)) {
                let mut all = [0; 4];
                all[..size].copy_from_slice(from);
                let all = u32::from_le_bytes(all);
                *to = bits.map(|mask| {
                    let top = (mask >> mask.trailing_zeros().min(31)) as u64;
                    let value = ((all & mask) >> mask.trailing_zeros().min(31)) as u64;
                    if mask == 0 { 0 } else { ((value * 255 + top / 2) / top) as u8 }
                });
                if bits[3] == 0 {
                    to[3] = 255;
                }
            }
        }
        Packed::Blocks(size, unpack) => {
            let across = w.div_ceil(4);
            let data = data.get(..across * h.div_ceil(4) * size)?;
            let mut block = [0u8; 64];
            for (i, from) in data.chunks_exact(size).enumerate() {
                unpack(from, &mut block, 16);
                let (left, top) = (i % across * 4, i / across * 4);
                for y in top..(top + 4).min(h) {
                    for x in left..(left + 4).min(w) {
                        let at = ((y - top) * 4 + x - left) * 4;
                        pixels[y * w + x] = block[at..at + 4].try_into().ok()?;
                    }
                }
            }
        }
    }
    Some(Picture { w, h, pixels })
}
