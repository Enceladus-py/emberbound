//! The game's sounds, each a short recipe for the synth.

use crate::synth::{Envelope, Sound, SoundSpec, Wave};

/// Every sound in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundId {
    SwordSwing,
    SwordHit,
    CriticalHit,
    HeroHurt,
    Dash,
    /// The Emberseer's ring of fire bursting out.
    FlameNova,
    /// The Bastion's shield coming up.
    Bulwark,
    /// The Wyrmcaller's call to her dragon.
    Rally,
    /// Played higher the more embers are picked up in a row.
    EmberPickup,
    LevelUp,
    BoonPick,
    SlimeDeath,
    BatDeath,
    GoblinDeath,
    WyrmlingDeath,
    DragonRoar,
    /// Kivo's fire bolt.
    DragonBolt,
    /// One double beat; repeated while the hero is close to death.
    Heartbeat,
    UiTap,
    /// A potion drunk in a run (#421): a gulp and a bright fizz.
    Drink,
    /// Someone of the camp speaking (#424): three soft syllables, played at
    /// each one's own pitch.
    Talk,
    /// The camp at night (#424): crickets over a breath of wind, made to loop.
    NightCamp,
    /// The Hearth's crackle, made to loop.
    FireCrackle,
}

impl SoundId {
    pub const ALL: [SoundId; 23] = [
        SoundId::SwordSwing,
        SoundId::SwordHit,
        SoundId::CriticalHit,
        SoundId::HeroHurt,
        SoundId::Dash,
        SoundId::FlameNova,
        SoundId::Bulwark,
        SoundId::Rally,
        SoundId::EmberPickup,
        SoundId::LevelUp,
        SoundId::BoonPick,
        SoundId::SlimeDeath,
        SoundId::BatDeath,
        SoundId::GoblinDeath,
        SoundId::WyrmlingDeath,
        SoundId::DragonRoar,
        SoundId::DragonBolt,
        SoundId::Heartbeat,
        SoundId::UiTap,
        SoundId::Drink,
        SoundId::Talk,
        SoundId::NightCamp,
        SoundId::FireCrackle,
    ];
}

const SQUARE: Wave = Wave::Square { duty: 0.5 };
const THIN: Wave = Wave::Square { duty: 0.25 };

/// The recipe for `id`.
pub fn sound(id: SoundId) -> Sound {
    use SoundId::*;
    let tone = SoundSpec::tone;
    match id {
        // A short airy whoosh, falling.
        SwordSwing => Sound::of(
            tone(Wave::Noise, 3_000.0, Envelope::blip(0.12)).slide(900.0).lowpass(2_400.0).volume(0.35),
        ),
        // A dull thud under a bright click.
        SwordHit => Sound::of(tone(Wave::Noise, 1_800.0, Envelope::blip(0.07)).slide(400.0).volume(0.5))
            .and(0.0, tone(SQUARE, 180.0, Envelope::blip(0.08)).slide(70.0).crush(6).volume(0.45)),
        CriticalHit => Sound::of(tone(Wave::Noise, 2_400.0, Envelope::blip(0.09)).slide(500.0).volume(0.55))
            .and(0.0, tone(SQUARE, 220.0, Envelope::blip(0.1)).slide(60.0).volume(0.5))
            .and(0.03, tone(THIN, 1_400.0, Envelope::blip(0.16)).slide(2_200.0).volume(0.3)),
        HeroHurt => {
            Sound::of(tone(Wave::Saw, 320.0, Envelope::blip(0.22)).slide(90.0).lowpass(1_600.0).volume(0.6))
                .and(0.0, tone(Wave::Noise, 900.0, Envelope::blip(0.1)).volume(0.35))
        }
        Dash => Sound::of(
            tone(Wave::Noise, 600.0, Envelope::blip(0.18)).slide(4_000.0).lowpass(3_000.0).volume(0.4),
        ),
        // A low whump of fire rushing outward.
        FlameNova => Sound::of(
            tone(Wave::Noise, 300.0, Envelope::blip(0.35)).slide(1_400.0).lowpass(1_800.0).volume(0.55),
        )
        .and(0.0, tone(Wave::Saw, 110.0, Envelope::blip(0.25)).slide(55.0).lowpass(900.0).volume(0.45)),
        // A metallic clang: a short ring over a knock.
        Bulwark => Sound::of(tone(SQUARE, 620.0, Envelope::blip(0.22)).vibrato(0.01, 30.0).volume(0.3))
            .and(0.0, tone(THIN, 1_550.0, Envelope::blip(0.16)).volume(0.2))
            .and(0.0, tone(Wave::Noise, 900.0, Envelope::blip(0.05)).lowpass(1_500.0).volume(0.45)),
        // A rising two-note call, like a horn.
        Rally => Sound::of(tone(Wave::Triangle, 392.0, Envelope::blip(0.14)).volume(0.45))
            .and(0.1, tone(Wave::Triangle, 587.0, Envelope::blip(0.3)).vibrato(0.02, 6.0).volume(0.5))
            .and(0.1, tone(SQUARE, 587.0, Envelope::blip(0.2)).lowpass(1_200.0).volume(0.15)),
        // A bright two-note chime.
        EmberPickup => Sound::of(tone(Wave::Triangle, 1_320.0, Envelope::blip(0.06)).volume(0.45))
            .and(0.035, tone(Wave::Triangle, 1_760.0, Envelope::blip(0.09)).volume(0.4)),
        // A rising arpeggio.
        LevelUp => Sound::of(tone(SQUARE, 523.0, Envelope::blip(0.12)).volume(0.35))
            .and(0.08, tone(SQUARE, 659.0, Envelope::blip(0.12)).volume(0.35))
            .and(0.16, tone(SQUARE, 784.0, Envelope::blip(0.12)).volume(0.35))
            .and(0.24, tone(SQUARE, 1_047.0, Envelope::blip(0.35)).vibrato(0.02, 7.0).volume(0.4)),
        BoonPick => Sound::of(tone(Wave::Triangle, 660.0, Envelope::blip(0.25)).slide(1_320.0).volume(0.5))
            .and(0.05, tone(Wave::Sine, 1_980.0, Envelope::blip(0.3)).vibrato(0.01, 9.0).volume(0.3)),
        SlimeDeath => Sound::of(
            tone(Wave::Sine, 300.0, Envelope::blip(0.25)).slide(60.0).vibrato(0.2, 18.0).volume(0.6),
        ),
        BatDeath => Sound::of(tone(THIN, 2_000.0, Envelope::blip(0.15)).slide(700.0).volume(0.35)),
        GoblinDeath => {
            Sound::of(tone(Wave::Saw, 420.0, Envelope::blip(0.22)).slide(140.0).lowpass(1_800.0).volume(0.5))
        }
        WyrmlingDeath => {
            Sound::of(tone(Wave::Saw, 260.0, Envelope::blip(0.3)).slide(80.0).vibrato(0.08, 12.0).volume(0.5))
                .and(0.0, tone(Wave::Noise, 700.0, Envelope::blip(0.2)).lowpass(1_200.0).volume(0.35))
        }
        // A long, growling sweep down.
        DragonRoar => Sound::of(
            tone(
                Wave::Saw,
                150.0,
                Envelope { attack: 0.08, decay: 0.2, sustain: 0.7, hold: 0.5, release: 0.6 },
            )
            .slide(55.0)
            .vibrato(0.06, 23.0)
            .lowpass(900.0)
            .volume(0.8),
        )
        .and(
            0.0,
            tone(
                Wave::Noise,
                400.0,
                Envelope { attack: 0.1, decay: 0.3, sustain: 0.5, hold: 0.4, release: 0.6 },
            )
            .lowpass(700.0)
            .volume(0.5),
        ),
        DragonBolt => Sound::of(
            tone(Wave::Noise, 1_200.0, Envelope::blip(0.14)).slide(300.0).lowpass(2_000.0).volume(0.3),
        )
        .and(0.0, tone(THIN, 700.0, Envelope::blip(0.08)).slide(300.0).volume(0.15)),
        Heartbeat => Sound::of(tone(Wave::Sine, 70.0, Envelope::blip(0.12)).slide(45.0).volume(0.9))
            .and(0.18, tone(Wave::Sine, 62.0, Envelope::blip(0.14)).slide(40.0).volume(0.7)),
        UiTap => Sound::of(tone(Wave::Triangle, 880.0, Envelope::blip(0.04)).slide(1_100.0).volume(0.4)),
        // A low gulp, then a bubbling rise.
        Drink => Sound::of(tone(Wave::Sine, 220.0, Envelope::blip(0.12)).slide(140.0).volume(0.6)).and(
            0.1,
            tone(Wave::Triangle, 600.0, Envelope::blip(0.25)).slide(1_400.0).vibrato(0.05, 14.0).volume(0.35),
        ),
        Talk => Sound::of(tone(Wave::Triangle, 330.0, Envelope::blip(0.07)).slide(290.0).volume(0.5))
            .and(0.08, tone(Wave::Triangle, 390.0, Envelope::blip(0.06)).slide(420.0).volume(0.45))
            .and(0.16, tone(Wave::Triangle, 300.0, Envelope::blip(0.1)).slide(250.0).volume(0.5)),
        // Two crickets chirping in turn; the wind is level from end to end,
        // so it loops without a click.
        NightCamp => {
            let chirp =
                |pitch| tone(Wave::Sine, pitch, Envelope::blip(0.045)).vibrato(0.02, 60.0).volume(0.16);
            let wind = tone(
                Wave::Noise,
                140.0,
                Envelope { attack: 0.0, decay: 0.0, sustain: 1.0, hold: 2.0, release: 0.0 },
            )
            .lowpass(320.0)
            .volume(0.14);
            [0.2, 0.27, 0.34, 1.25, 1.32, 1.39].into_iter().fold(Sound::of(wind), |night, at| {
                night.and(at, chirp(if at < 1.0 { 3_900.0 } else { 3_300.0 }))
            })
        }
        // Two seconds of pops over a low, soft rumble; level from end to end,
        // so it loops without a click.
        FireCrackle => Sound::of(
            tone(
                Wave::Crackle { density: 14.0 },
                1.0,
                Envelope { attack: 0.0, decay: 0.0, sustain: 1.0, hold: 2.0, release: 0.0 },
            )
            .lowpass(3_500.0)
            .volume(0.5),
        )
        .and(
            0.0,
            tone(
                Wave::Noise,
                180.0,
                Envelope { attack: 0.0, decay: 0.0, sustain: 1.0, hold: 2.0, release: 0.0 },
            )
            .lowpass(250.0)
            .volume(0.12),
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::synth::render;

    const RATE: u32 = 22_050;

    #[test]
    fn every_sound_is_short_audible_and_unclipped() {
        for id in SoundId::ALL {
            let samples = render(&sound(id), RATE);
            let seconds = samples.len() as f32 / RATE as f32;
            assert!(seconds > 0.03 && seconds <= 2.0, "{id:?} lasts {seconds} s");
            let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
            assert!(peak > 2_000, "{id:?} is too quiet ({peak})");
            let clipped = samples.iter().filter(|s| s.unsigned_abs() >= i16::MAX as u16).count();
            assert!(clipped * 100 < samples.len(), "{id:?} clips on {clipped} samples");
        }
    }

    #[test]
    fn the_whole_catalogue_is_quick_to_synthesise() {
        let start = Instant::now();
        let samples: usize = SoundId::ALL.iter().map(|&id| render(&sound(id), RATE).len()).sum();
        let elapsed = start.elapsed();
        assert!(samples > 0);
        // A phone is several times slower than this machine; even an
        // unoptimised test build must leave plenty of room under 100 ms.
        assert!(elapsed.as_millis() < 400, "took {elapsed:?}");
    }
}
