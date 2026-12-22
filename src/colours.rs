//! Colours of the pictures that are saved. The game is not touched by them.

use crate::picture::{Picture, Pixel};

/// Percent, but the hue is in degrees.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Colours {
    pub brightness: i32,
    pub contrast: i32,
    pub saturation: i32,
    pub gamma: i32,
    pub hue: i32,
    pub invert: bool,
}

impl Default for Colours {
    fn default() -> Colours {
        Colours { brightness: 100, contrast: 100, saturation: 100, gamma: 100, hue: 0, invert: false }
    }
}

impl Colours {
    pub fn on(&self, picture: &mut Picture) {
        if *self != Colours::default() {
            picture.pixels.iter_mut().for_each(|p| *p = self.pixel(*p));
        }
    }

    fn pixel(&self, [r, g, b, a]: Pixel) -> Pixel {
        let mut c = [r, g, b].map(|n| n as f32 / 255.0);
        let part = |n: i32| n as f32 / 100.0;
        // Around the middle grey, so that all sprites change alike.
        let light = |n: f32| ((n * part(self.brightness)).min(1.0) - 0.5) * part(self.contrast) + 0.5;
        c = c.map(|n| light(n).clamp(0.0, 1.0));
        let grey = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
        c = c.map(|n| (grey + (n - grey) * part(self.saturation)).clamp(0.0, 1.0));
        if self.gamma != 100 {
            c = c.map(|n| n.powf(1.0 / part(self.gamma)));
        }
        if self.hue % 360 != 0 {
            c = turn(c, self.hue as f32 / 60.0);
        }
        let [r, g, b] = c.map(|n| (n * 255.0).round() as u8);
        if self.invert { [255 - r, 255 - g, 255 - b, a] } else { [r, g, b, a] }
    }
}

/// Turns the hue by sixths of the circle; lightness and strength stay.
fn turn([r, g, b]: [f32; 3], by: f32) -> [f32; 3] {
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    let range = most - least;
    if range == 0.0 {
        return [r, g, b];
    }
    let hue = if most == r {
        (g - b) / range
    } else if most == g {
        (b - r) / range + 2.0
    } else {
        (r - g) / range + 4.0
    };
    // Red is at 0, green at 2, blue at 4 of 6.
    [0.0, 2.0, 4.0].map(|at| {
        let far = (hue + by - at).rem_euclid(6.0);
        let far = far.min(6.0 - far);
        least + range * (2.0 - far).clamp(0.0, 1.0)
    })
}
