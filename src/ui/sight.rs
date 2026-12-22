//! Which part of a picture is seen, and how big. All in pixels of the screen.

/// Whole steps, so that every pixel of a picture is as big as the others.
const LEVELS: [f32; 15] =
    [0.125, 0.25, 0.5, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0, 48.0, 64.0];
const ONE: usize = 3;

pub struct Sight {
    level: usize,
    /// The point of the picture in the middle.
    centre: (f32, f32),
    /// As big as fits, until someone turns the wheel.
    pub fit: bool,
    /// Left, top, width, height of the place on the screen.
    pub area: [i32; 4],
}

impl Default for Sight {
    fn default() -> Sight {
        Sight { level: ONE, centre: (0.0, 0.0), fit: true, area: [0, 0, 1, 1] }
    }
}

impl Sight {
    pub fn zoom(&self) -> f32 {
        LEVELS[self.level]
    }

    pub fn has(&self, (x, y): (i32, i32)) -> bool {
        let [l, t, w, h] = self.area;
        x >= l && x < l + w && y >= t && y < t + h
    }

    /// Where the left top corner of the picture is.
    pub fn corner(&self) -> (i32, i32) {
        let [l, t, w, h] = self.area;
        let at =
            |start: i32, size: i32, centre: f32| start + size / 2 - (centre * self.zoom()).round() as i32;
        (at(l, w, self.centre.0), at(t, h, self.centre.1))
    }

    /// The point of the picture under a point of the screen.
    pub fn point(&self, (x, y): (i32, i32)) -> (f32, f32) {
        let (left, top) = self.corner();
        ((x - left) as f32 / self.zoom(), (y - top) as f32 / self.zoom())
    }

    /// Before every drawing: the window may have another size now.
    pub fn place(&mut self, area: [i32; 4], picture: (usize, usize)) {
        self.area = area;
        if self.fit {
            let (w, h) = (picture.0 as f32, picture.1 as f32);
            let fits = |z: f32| w * z <= area[2] as f32 - 8.0 && h * z <= area[3] as f32 - 8.0;
            // Not bigger than 32, or a dot would look like a wall.
            self.level = (0..13).rev().find(|&i| fits(LEVELS[i])).unwrap_or(0);
            self.centre = (w / 2.0, h / 2.0);
        }
    }

    /// Bigger or smaller around a point of the screen, which stays where it is.
    pub fn turn(&mut self, at: (i32, i32), steps: i32) {
        let before = self.point(at);
        self.level = (self.level as i32 + steps).clamp(0, LEVELS.len() as i32 - 1) as usize;
        self.fit = false;
        let after = self.point(at);
        self.centre.0 += before.0 - after.0;
        self.centre.1 += before.1 - after.1;
    }

    pub fn middle(&self) -> (i32, i32) {
        let [l, t, w, h] = self.area;
        (l + w / 2, t + h / 2)
    }

    pub fn pull(&mut self, by: (i32, i32), picture: (usize, usize)) {
        self.fit = false;
        let limit = |n: f32, all: usize| n.clamp(0.0, all as f32);
        self.centre.0 = limit(self.centre.0 - by.0 as f32 / self.zoom(), picture.0);
        self.centre.1 = limit(self.centre.1 - by.1 as f32 / self.zoom(), picture.1);
    }
}
