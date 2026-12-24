//! When the camp's small sounds play: the fire's pops, and a night sound
//! now and then. Neither is ever a loop: every gap, pitch and loudness is
//! drawn afresh, from random numbers the caller brings (`0..1`).

use crate::SoundId;

/// The night's sounds, heard one at a time and far apart.
pub const NIGHT_SOUNDS: [SoundId; 4] =
    [SoundId::WindGust, SoundId::Owl, SoundId::LeafRustle, SoundId::LogSettle];

/// Seconds from coming to the camp to its first night sound, and from one
/// night sound to the next: at least, at most.
const FIRST_GAP: (f32, f32) = (7.0, 16.0);
const NIGHT_GAP: (f32, f32) = (14.0, 38.0);
/// Seconds between the fire's pops: mostly apart, now and then a flurry.
const POP_GAP: (f32, f32) = (0.35, 2.4);
const FLURRY_GAP: (f32, f32) = (0.04, 0.22);
const FLURRY_SHARE: f32 = 0.3;

/// A sound to play now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Play {
    pub id: SoundId,
    /// Times its own pitch.
    pub pitch: f32,
    /// Times its own loudness, at most `1`.
    pub loudness: f32,
}

fn between((low, high): (f32, f32), random: &mut impl FnMut() -> f32) -> f32 {
    low + (high - low) * random()
}

/// The wind, an owl, leaves, a log: one at a time, at no set beat and never
/// the same twice in a row.
#[derive(Debug, Clone, Default)]
pub struct NightSounds {
    wait: Option<f32>,
    last: Option<SoundId>,
}

impl NightSounds {
    /// Lets `seconds` pass, and says what plays now, if anything.
    pub fn tick(&mut self, seconds: f32, random: &mut impl FnMut() -> f32) -> Option<Play> {
        let wait = self.wait.get_or_insert_with(|| between(FIRST_GAP, random));
        *wait -= seconds;
        if *wait > 0.0 {
            return None;
        }
        self.wait = Some(between(NIGHT_GAP, random));
        let others: Vec<SoundId> = NIGHT_SOUNDS.into_iter().filter(|id| Some(*id) != self.last).collect();
        let id = others[((random() * others.len() as f32) as usize).min(others.len() - 1)];
        self.last = Some(id);
        Some(Play { id, pitch: between((0.88, 1.12), random), loudness: between((0.55, 1.0), random) })
    }
}

/// The fire's pops over its low bed.
#[derive(Debug, Clone, Default)]
pub struct FirePops {
    wait: f32,
}

impl FirePops {
    /// Lets `seconds` pass, and says what plays now, if anything.
    pub fn tick(&mut self, seconds: f32, random: &mut impl FnMut() -> f32) -> Option<Play> {
        self.wait -= seconds;
        if self.wait > 0.0 {
            return None;
        }
        let gap = if random() < FLURRY_SHARE { FLURRY_GAP } else { POP_GAP };
        self.wait = between(gap, random);
        // Most pops are faint, a few are not.
        let strength = random();
        Some(Play {
            id: SoundId::FirePop,
            pitch: between((0.6, 1.5), random),
            loudness: 0.2 + 0.8 * strength * strength,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dice(mut state: u64) -> impl FnMut() -> f32 {
        move || {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (state >> 40) as f32 / (1u64 << 24) as f32
        }
    }

    /// When each sound plays over `seconds`, at 60 frames a second.
    fn heard(
        seconds: f32,
        mut tick: impl FnMut(f32, &mut dyn FnMut() -> f32) -> Option<Play>,
    ) -> Vec<(f32, Play)> {
        let mut random = dice(7);
        (0..(seconds * 60.0) as usize)
            .filter_map(|frame| Some((frame as f32 / 60.0, tick(1.0 / 60.0, &mut random)?)))
            .collect()
    }

    #[test]
    fn night_sounds_are_far_apart_irregular_and_never_the_same_twice_in_a_row() {
        let mut night = NightSounds::default();
        let plays = heard(3_600.0, |dt, mut random| night.tick(dt, &mut random));
        assert!((FIRST_GAP.0..FIRST_GAP.1 + 0.1).contains(&plays[0].0), "{:?}", plays[0]);
        let gaps: Vec<f32> = plays.windows(2).map(|pair| pair[1].0 - pair[0].0).collect();
        assert!(gaps.iter().all(|gap| (NIGHT_GAP.0 - 0.1..NIGHT_GAP.1 + 0.1).contains(gap)), "{gaps:?}");
        let (shortest, longest) = gaps.iter().fold((f32::MAX, 0f32), |(a, b), &gap| (a.min(gap), b.max(gap)));
        assert!(longest - shortest > 15.0, "no fixed beat: {shortest} to {longest}");
        assert!(plays.windows(2).all(|pair| pair[0].1.id != pair[1].1.id));
        for id in NIGHT_SOUNDS {
            assert!(plays.iter().any(|(_, play)| play.id == id), "{id:?} is never heard");
        }
        assert!(plays.iter().all(|(_, play)| play.loudness <= 1.0 && (play.pitch - 1.0).abs() < 0.13));
    }

    #[test]
    fn the_fire_pops_a_little_and_unevenly() {
        let mut pops = FirePops::default();
        let plays = heard(300.0, |dt, mut random| pops.tick(dt, &mut random));
        let per_second = plays.len() as f32 / 300.0;
        assert!((0.6..2.0).contains(&per_second), "{per_second} a second");
        assert!(plays.iter().all(|(_, play)| play.loudness <= 1.0));
    }
}
