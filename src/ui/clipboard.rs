//! Copies a picture, and its name for where a text is pasted.

use windows_sys::Win32::Foundation::{GlobalFree, HWND};
use windows_sys::Win32::Graphics::Gdi::{BI_BITFIELDS, BITMAPV5HEADER, LCS_GM_IMAGES};
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::System::Memory::*;
use windows_sys::Win32::System::Ole::{CF_DIBV5, CF_UNICODETEXT};

use crate::picture::Picture;
use crate::wide;

const SRGB: u32 = 0x7352_4742;

pub fn copy(owner: HWND, picture: &Picture, name: &str) {
    let text: Vec<u8> = wide(name).iter().flat_map(|u| u.to_le_bytes()).collect();
    unsafe {
        if OpenClipboard(owner) == 0 {
            return;
        }
        EmptyClipboard();
        // Newer programs take the PNG, older ones the bitmap.
        put(RegisterClipboardFormatW(wide("PNG").as_ptr()), &picture.png());
        put(CF_DIBV5 as u32, &bitmap(picture));
        put(CF_UNICODETEXT as u32, &text);
        CloseClipboard();
    }
}

unsafe fn put(kind: u32, data: &[u8]) {
    unsafe {
        let memory = GlobalAlloc(GMEM_MOVEABLE, data.len());
        let to = GlobalLock(memory) as *mut u8;
        if to.is_null() {
            return;
        }
        std::ptr::copy_nonoverlapping(data.as_ptr(), to, data.len());
        GlobalUnlock(memory);
        // From here on it belongs to Windows, unless it was refused.
        if SetClipboardData(kind, memory).is_null() {
            GlobalFree(memory);
        }
    }
}

fn bitmap(picture: &Picture) -> Vec<u8> {
    let size = size_of::<BITMAPV5HEADER>();
    let mut head: BITMAPV5HEADER = unsafe { std::mem::zeroed() };
    head.bV5Size = size as u32;
    (head.bV5Width, head.bV5Height) = (picture.w as i32, picture.h as i32);
    (head.bV5Planes, head.bV5BitCount, head.bV5Compression) = (1, 32, BI_BITFIELDS);
    head.bV5SizeImage = (picture.pixels.len() * 4) as u32;
    (head.bV5RedMask, head.bV5GreenMask) = (0xFF_0000, 0xFF00);
    (head.bV5BlueMask, head.bV5AlphaMask) = (0xFF, 0xFF00_0000);
    (head.bV5CSType, head.bV5Intent) = (SRGB, LCS_GM_IMAGES as u32);
    let head = unsafe { std::slice::from_raw_parts(&raw const head as *const u8, size) };
    let mut data = head.to_vec();
    // The lowest row goes first.
    for row in picture.pixels.chunks_exact(picture.w).rev() {
        data.extend(row.iter().flat_map(|[r, g, b, a]| [b, g, r, a]));
    }
    data
}
