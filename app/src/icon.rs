//! The application icon, drawn here so that no file is read. The source is `docs/brand/mark.svg`.

use eframe::egui::IconData;

/// Width and height of the drawing, in its own units.
const VIEW: i64 = 128;

/// Samples along each side of a pixel.
const SAMPLES: i64 = 8;

const NAVY: [u8; 3] = [0x22, 0x30, 0x4a];
const BLUE: [u8; 3] = [0x61, 0xaf, 0xef];
const WHITE: [u8; 3] = [0xff, 0xff, 0xff];
const GREEN: [u8; 3] = [0x98, 0xc3, 0x79];

/// A rectangle with rounded corners.
struct Rounded {
    x: i64,
    y: i64,
    w: i64,
    h: i64,
    r: i64,
}

const fn rounded(x: i64, y: i64, w: i64, h: i64, r: i64) -> Rounded {
    Rounded { x, y, w, h, r }
}

const TILE: Rounded = rounded(0, 0, VIEW, VIEW, 28);
const FOLDER: Rounded = rounded(24, 42, 80, 58, 8);
/// Only the part left of the slope, which runs from (52, 32) to (62, 42), is drawn.
const TAB: Rounded = rounded(24, 32, 56, 28, 8);
const TAB_SLOPE: i64 = 20;
const SLOT: Rounded = rounded(32, 58, 64, 28, 14);
const USED: Rounded = rounded(37, 63, 36, 18, 9);
const FREE: Rounded = rounded(77, 63, 14, 18, 7);

impl Rounded {
    /// Whether the point lies inside, with `unit` steps of `x` and `y` to one unit of the drawing.
    fn contains(&self, x: i64, y: i64, unit: i64) -> bool {
        let beyond = |at: i64, start: i64, length: i64| {
            let low = (start + self.r) * unit;
            let high = (start + length - self.r) * unit;
            (low - at).max(at - high).max(0)
        };
        let dx = beyond(x, self.x, self.w);
        let dy = beyond(y, self.y, self.h);
        dx * dx + dy * dy <= (self.r * unit).pow(2)
    }
}

fn colour(x: i64, y: i64, unit: i64) -> Option<[u8; 3]> {
    let inside = |shape: &Rounded| shape.contains(x, y, unit);
    if !inside(&TILE) {
        None
    } else if inside(&USED) {
        Some(WHITE)
    } else if inside(&FREE) {
        Some(GREEN)
    } else if inside(&SLOT) {
        Some(NAVY)
    } else if inside(&FOLDER) || (inside(&TAB) && x - y <= TAB_SLOPE * unit) {
        Some(BLUE)
    } else {
        Some(NAVY)
    }
}

/// The icon at `size` pixels square, smoothed at the edges. Integers keep it the same everywhere.
pub fn draw(size: u32) -> IconData {
    let side = i64::from(size);
    let unit = 2 * side * SAMPLES;
    let centre = |pixel: i64, sample: i64| (2 * (pixel * SAMPLES + sample) + 1) * VIEW;
    let mut rgba = Vec::with_capacity((side * side * 4) as usize);
    for row in 0..side {
        for column in 0..side {
            let mut sum = [0; 3];
            let mut hits = 0;
            for sample in 0..SAMPLES * SAMPLES {
                let x = centre(column, sample % SAMPLES);
                let y = centre(row, sample / SAMPLES);
                if let Some(colour) = colour(x, y, unit) {
                    hits += 1;
                    for (sum, part) in sum.iter_mut().zip(colour) {
                        *sum += u32::from(part);
                    }
                }
            }
            if hits == 0 {
                rgba.extend([0; 4]);
            } else {
                rgba.extend(sum.map(|sum| ((sum + hits / 2) / hits) as u8));
                let all = (SAMPLES * SAMPLES) as u32;
                rgba.push(((hits * 255 + all / 2) / all) as u8);
            }
        }
    }
    IconData {
        rgba,
        width: size,
        height: size,
    }
}

#[cfg(test)]
mod tests;
