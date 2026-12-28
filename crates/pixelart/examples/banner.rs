//! Draws the store page's banner (Google Play's "feature graphic", 1024x500)
//! from the game's own sprites: Tamrin and Kivo by their fire, before Kulhan.
//!
//! `cargo run -p emberbound_pixelart --example banner -- target/store/banner.png`

#[path = "support/png.rs"]
mod png;

use emberbound_pixelart::{SpriteId, draw_text, sheet};
use png::Rgb;

/// The drawing's size; each of its pixels is [`SCALE`] of the banner's.
const SIZE: (usize, usize) = (256, 125);
const SCALE: usize = 4;
/// Where the ground begins.
const GROUND: i32 = 92;
/// The night of the app's icon, from the top down: the row each begins at.
const SKY: [(i32, Rgb); 4] =
    [(0, [0x1f, 0x2c, 0x5e]), (34, [0x26, 0x38, 0x73]), (60, [0x33, 0x4c, 0x94]), (80, [0x3f, 0x5f, 0xb0])];
const EARTH: [(i32, Rgb); 3] =
    [(GROUND, [0x2b, 0x5a, 0x46]), (GROUND + 3, [0x24, 0x4b, 0x3e]), (GROUND + 16, [0x1d, 0x3d, 0x37])];

struct Picture(Vec<Rgb>);

impl Picture {
    fn set(&mut self, x: i32, y: i32, color: [u8; 4]) {
        if (0..SIZE.0 as i32).contains(&x) && (0..SIZE.1 as i32).contains(&y) {
            let under = &mut self.0[y as usize * SIZE.0 + x as usize];
            for (under, over) in under.iter_mut().zip(color) {
                let alpha = u32::from(color[3]);
                *under = ((u32::from(over) * alpha + u32::from(*under) * (255 - alpha)) / 255) as u8;
            }
        }
    }

    /// Draws a frame standing on `(x, y)`, each pixel `scale` wide, looking
    /// left if `mirrored`.
    fn stand(&mut self, id: SpriteId, frame: usize, (x, y): (i32, i32), scale: i32, mirrored: bool) {
        let sheet = sheet(id);
        let (width, height) = (sheet.frame_width as i32, sheet.frame_height as i32);
        for (at, pixel) in sheet.frames[frame].chunks(4).enumerate() {
            let (column, row) = (at as i32 % width, at as i32 / width);
            let column = if mirrored { width - 1 - column } else { column };
            let (left, top) = (x + (column - width / 2) * scale, y + (row - height) * scale);
            for (dx, dy) in (0..scale * scale).map(|i| (i % scale, i / scale)) {
                self.set(left + dx, top + dy, [pixel[0], pixel[1], pixel[2], pixel[3]]);
            }
        }
    }

    /// Writes `text` with its middle at `x` and its top at `y`, on a shadow.
    fn write(&mut self, text: &str, (x, y): (i32, i32), scale: i32, color: Rgb) {
        for (offset, [r, g, b]) in [((scale + 1) / 2, [0x12, 0x10, 0x1a]), (0, color)] {
            let words = draw_text(text, [r, g, b, 0xff]);
            let left = x - words.width() as i32 * scale / 2 + offset;
            for row in 0..words.height() as i32 * scale {
                for column in 0..words.width() as i32 * scale {
                    let pixel = words.get(column / scale, row / scale);
                    self.set(left + column, y + offset + row, pixel);
                }
            }
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write, banner.png");
    let bands: Vec<(i32, Rgb)> = SKY.into_iter().chain(EARTH).collect();
    let color_of = |y: i32| bands.iter().rfind(|(from, _)| *from <= y).expect("a band from the top").1;
    let mut picture = Picture((0..SIZE.0 * SIZE.1).map(|at| color_of((at / SIZE.0) as i32)).collect());
    // Stars and embers, scattered the same way every time.
    for i in 0..90_i32 {
        let (x, y) = ((i * 97 + i * i * 13) % 256, (i * 41 + i * i * 7) % 84);
        // None behind the name.
        if (26..158).contains(&x) && (14..72).contains(&y) {
            continue;
        }
        let glow = if i % 3 == 0 { [0xfd, 0xf1, 0xb0, 0xd0] } else { [0xa3, 0xc4, 0xee, 0x90] };
        picture.set(x, y, glow);
    }
    for i in 0..26_i32 {
        picture.set(84 + (i * i * 17 + i * 5) % 70, 74 + (i * i * 11 + i * 3) % 30, [0xf7, 0xa2, 0x46, 0xe0]);
    }
    for (x, scale) in [(8, 1), (24, 1), (246, 1), (232, 1)] {
        picture.stand(SpriteId::Tree, 0, (x, GROUND + 4), scale, false);
    }
    picture.stand(SpriteId::DragonAshenTrue, 48, (198, GROUND + 18), 1, false);
    picture.stand(SpriteId::CampFire, 0, (118, GROUND + 14), 1, false);
    picture.stand(SpriteId::HeroIdle, 0, (76, GROUND + 18), 1, false);
    picture.stand(SpriteId::CompanionDrake, 0, (54, GROUND + 14), 1, false);
    picture.write("ALAZAR", (92, 18), 4, [0xf7, 0xa2, 0x46]);
    picture.write("DRAGON OF EMBERS", (92, 60), 1, [0xfd, 0xf1, 0xb0]);
    let file = png::png((SIZE.0 * SCALE, SIZE.1 * SCALE), |x, y| picture.0[y / SCALE * SIZE.0 + x / SCALE]);
    std::fs::write(&path, file).expect("a file to write");
    println!("drew {path}");
}
