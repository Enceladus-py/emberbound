//! The Hearth: the bonfire behind the main menu. A classic "Doom fire" heat
//! grid (each cell takes the heat of the cell below it, a little cooler and
//! nudged sideways by a random wind) fed by a log pile at the bottom
//! centre, with sparks rising out of it. Deterministic for a seed, and
//! cheap: one step touches every cell once.

use crate::canvas::{CLEAR, Rgba};
use crate::palette::{BARK, BARK_DARK, COAL, CORAL, CREAM, GOLD, MAROON, ORANGE, RED, WHITE};

/// Hottest a cell gets.
pub const MAX_HEAT: u8 = 36;
/// Heat mapped to colour, coolest first; heat 0 is transparent.
const RAMP: [Rgba; 8] = [COAL, MAROON, RED, CORAL, ORANGE, GOLD, CREAM, WHITE];
/// At most this many sparks are in the air.
const MAX_SPARKS: usize = 64;

/// A spark rising from the fire, in grid cells.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Spark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    /// Steps left to live, and how many it started with.
    life: u16,
    lifetime: u16,
}

/// The fire simulation and its sparks.
#[derive(Debug, Clone)]
pub struct Hearth {
    width: usize,
    height: usize,
    heat: Vec<u8>,
    sparks: Vec<Spark>,
    rng: u64,
    steps: u64,
    /// Extra fuel, `0..=1`: the fire flares up while it is above zero, and it
    /// dies down on its own (see [`Hearth::flare`]).
    flare: f32,
}

impl Hearth {
    /// A cold hearth of `width` x `height` cells; it catches within a few
    /// dozen steps.
    pub fn new(width: usize, height: usize, seed: u64) -> Self {
        assert!(width >= 8 && height >= 8, "the hearth needs room to burn");
        Hearth {
            width,
            height,
            heat: vec![0; width * height],
            sparks: Vec::with_capacity(MAX_SPARKS),
            rng: seed | 1,
            steps: 0,
            flare: 0.0,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Heat of a cell, `0..=MAX_HEAT`; row 0 is the top.
    pub fn heat(&self, x: usize, y: usize) -> u8 {
        self.heat[y * self.width + x]
    }

    /// Sparks in the air.
    pub fn spark_count(&self) -> usize {
        self.sparks.len()
    }

    /// Throws fuel on the fire: it burns higher and wider for a moment.
    pub fn flare(&mut self) {
        self.flare = 1.0;
    }

    /// A puff of `count` sparks from the fire.
    pub fn burst(&mut self, count: usize) {
        for _ in 0..count {
            self.spawn_spark(2.0);
        }
    }

    /// Advances the fire by one step (the menu runs about 30 a second).
    pub fn step(&mut self) {
        self.steps += 1;
        self.feed();
        self.spread();
        self.flare = (self.flare - 1.0 / 12.0).max(0.0);
        self.move_sparks();
        // A steady trickle of sparks, more while flaring.
        let chance = 0.35 + self.flare;
        if self.random() < chance {
            self.spawn_spark(1.0);
        }
    }

    /// Feeds the bottom row: hottest over the middle of the log pile,
    /// fading towards its ends, flickering.
    fn feed(&mut self) {
        let (width, bottom) = (self.width, (self.height - 1) * self.width);
        let centre = width as f32 / 2.0;
        let half = width as f32 * (0.13 + 0.07 * self.flare);
        for x in 0..width {
            let distance = ((x as f32 + 0.5 - centre).abs() / half).min(1.0);
            let fuel = if distance < 0.55 { 1.0 } else { 1.0 - (distance - 0.55) / 0.45 };
            let flicker = (self.random() * 6.0) as u8;
            let heat = (f32::from(MAX_HEAT) * fuel) as u8;
            self.heat[bottom + x] = heat.saturating_sub(flicker * u8::from(heat > 0 && fuel < 1.0));
        }
    }

    /// Every cell above the bottom row takes the heat of the one below,
    /// slightly cooled and carried sideways by the wind.
    fn spread(&mut self) {
        let width = self.width;
        // Cools a little more slowly while flaring, so the flames reach higher.
        let cool_odds = 0.72 - 0.3 * self.flare;
        for y in 1..self.height {
            for x in 0..width {
                let source = self.heat[y * width + x];
                let below_top = (y - 1) * width;
                if source == 0 {
                    self.heat[below_top + x] = 0;
                    continue;
                }
                let wind = (self.random() * 3.0) as usize; // 0, 1 or 2
                let to = (x + width + 1 - wind) % width;
                let cool = u8::from(self.random() < cool_odds) + u8::from(self.random() < 0.15);
                self.heat[below_top + to] = source.saturating_sub(cool);
            }
        }
    }

    fn spawn_spark(&mut self, vigour: f32) {
        if self.sparks.len() >= MAX_SPARKS {
            return;
        }
        let half = self.width as f32 * 0.1;
        let x = self.width as f32 / 2.0 + (self.random() * 2.0 - 1.0) * half;
        let y = self.height as f32 * (0.75 - 0.15 * self.random());
        let lifetime = (30.0 + self.random() * 45.0 * vigour) as u16;
        let vx = (self.random() - 0.5) * 0.5 * vigour;
        let vy = -(0.35 + self.random() * 0.45) * vigour;
        self.sparks.push(Spark { x, y, vx, vy, life: lifetime, lifetime });
    }

    fn move_sparks(&mut self) {
        let t = self.steps as f32;
        for (i, spark) in self.sparks.iter_mut().enumerate() {
            // Sway, each spark in its own rhythm; the climb slows as it cools.
            spark.vx = spark.vx * 0.94 + (t * 0.15 + i as f32 * 1.7).sin() * 0.03;
            spark.vy *= 0.985;
            spark.x += spark.vx;
            spark.y += spark.vy;
            spark.life = spark.life.saturating_sub(1);
        }
        let (width, height) = (self.width as f32, self.height as f32);
        self.sparks.retain(|spark| {
            spark.life > 0 && spark.y >= 0.0 && spark.x >= 0.0 && spark.x < width && spark.y < height
        });
    }

    /// Draws the fire, the log pile and the sparks as RGBA8 pixels into `out`
    /// (`width * height * 4` bytes, row-major, top row first). Cold cells
    /// are transparent.
    pub fn render(&self, out: &mut [u8]) {
        assert_eq!(out.len(), self.width * self.height * 4, "the output must match the hearth");
        for (cell, pixel) in self.heat.iter().zip(out.as_chunks_mut::<4>().0) {
            *pixel = heat_color(*cell);
        }
        self.draw_logs(out);
        for spark in &self.sparks {
            let age = 1.0 - f32::from(spark.life) / f32::from(spark.lifetime);
            let color = match age {
                a if a < 0.25 => CREAM,
                a if a < 0.55 => GOLD,
                a if a < 0.8 => ORANGE,
                _ => RED,
            };
            let index = (spark.y as usize * self.width + spark.x as usize) * 4;
            out[index..index + 4].copy_from_slice(&color);
        }
    }

    /// Two crossed logs and a few coals at the bottom centre.
    fn draw_logs(&self, out: &mut [u8]) {
        let centre = self.width as i32 / 2;
        let half = (self.width as f32 * 0.1) as i32;
        let bottom = self.height as i32 - 1;
        let mut put = |x: i32, y: i32, color: Rgba| {
            if (0..self.width as i32).contains(&x) && (0..self.height as i32).contains(&y) {
                let index = (y as usize * self.width + x as usize) * 4;
                out[index..index + 4].copy_from_slice(&color);
            }
        };
        for i in -half..=half {
            // Each log rises gently towards its far end.
            let lift = (half - i.abs()) / 6;
            put(centre + i, bottom - 1 - lift, BARK);
            put(centre + i, bottom - lift, BARK_DARK);
            put(centre - i, bottom - 2 - lift / 2, BARK_DARK);
        }
    }

    /// xorshift64*, in `0..1`.
    fn random(&mut self) -> f32 {
        self.rng ^= self.rng >> 12;
        self.rng ^= self.rng << 25;
        self.rng ^= self.rng >> 27;
        (self.rng.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// The colour of a cell at `heat`.
fn heat_color(heat: u8) -> Rgba {
    if heat == 0 {
        return CLEAR;
    }
    let level = usize::from(heat.min(MAX_HEAT)) * RAMP.len() / (usize::from(MAX_HEAT) + 1);
    RAMP[level]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn burning(seed: u64) -> Hearth {
        let mut hearth = Hearth::new(160, 90, seed);
        for _ in 0..120 {
            hearth.step();
        }
        hearth
    }

    fn total_heat(hearth: &Hearth) -> u32 {
        hearth.heat.iter().map(|&heat| u32::from(heat)).sum()
    }

    /// The top row with any heat in it.
    fn flame_top(hearth: &Hearth) -> usize {
        (0..hearth.height()).find(|&y| (0..hearth.width()).any(|x| hearth.heat(x, y) > 0)).unwrap()
    }

    #[test]
    fn the_same_seed_burns_the_same_fire() {
        let (a, b) = (burning(7), burning(7));
        assert_eq!(a.heat, b.heat);
        assert_eq!(a.sparks, b.sparks);
        assert_ne!(a.heat, burning(8).heat);
    }

    #[test]
    fn the_fire_burns_in_the_middle_and_rises_but_not_off_the_top() {
        let hearth = burning(3);
        let top = flame_top(&hearth);
        assert!(top > 5 && top < hearth.height() * 2 / 3, "flames reach row {top}");
        let bottom = hearth.height() - 1;
        assert_eq!(hearth.heat(hearth.width() / 2, bottom), MAX_HEAT);
        assert_eq!((hearth.heat(0, bottom), hearth.heat(hearth.width() - 1, bottom)), (0, 0));
        assert!(hearth.heat.iter().all(|&heat| heat <= MAX_HEAT));
    }

    #[test]
    fn a_flare_makes_the_fire_bigger_for_a_moment() {
        let mut calm = burning(5);
        let mut flared = calm.clone();
        flared.flare();
        for _ in 0..8 {
            calm.step();
            flared.step();
        }
        assert!(total_heat(&flared) > total_heat(&calm));
        for _ in 0..200 {
            flared.step();
        }
        assert_eq!(flared.flare, 0.0, "the flare dies down by itself");
    }

    #[test]
    fn sparks_rise_burst_and_are_capped() {
        let mut hearth = burning(9);
        let before = hearth.spark_count();
        hearth.burst(20);
        assert!(hearth.spark_count() > before);
        hearth.burst(500);
        assert_eq!(hearth.spark_count(), MAX_SPARKS);
        let heights: f32 = hearth.sparks.iter().map(|spark| spark.y).sum();
        hearth.step();
        let risen: f32 = hearth.sparks.iter().map(|spark| spark.y).sum();
        assert!(risen < heights, "sparks climb");
    }

    #[test]
    fn rendering_fills_the_buffer_with_palette_colours() {
        let hearth = burning(11);
        let mut pixels = vec![0; hearth.width() * hearth.height() * 4];
        hearth.render(&mut pixels);
        let opaque = pixels.as_chunks::<4>().0.iter().filter(|pixel| pixel[3] == 255).count();
        assert!(opaque > 500, "the fire is visible ({opaque} pixels)");
        assert!(pixels.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 0 || pixel[3] == 255));
        // Top corners are night sky.
        assert_eq!(pixels[..4], CLEAR);
    }

    #[test]
    fn heat_maps_through_the_whole_ramp() {
        assert_eq!(heat_color(0), CLEAR);
        assert_eq!(heat_color(1), COAL);
        assert_eq!(heat_color(MAX_HEAT), WHITE);
    }
}
