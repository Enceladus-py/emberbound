//! The game's sounds, each a short recipe for the synth.

use crate::synth::{Envelope, Sound, SoundSpec, Wave, render, render_loop};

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
    /// The camp's night sounds (#449), each heard once in a long while.
    WindGust,
    Owl,
    LeafRustle,
    LogSettle,
    /// The Hearth's low, soft bed, made to loop.
    FireBed,
    /// One pop of the Hearth's fire, played over its bed at uneven times.
    FirePop,
}

impl SoundId {
    pub const ALL: [SoundId; 27] = [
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
        SoundId::WindGust,
        SoundId::Owl,
        SoundId::LeafRustle,
        SoundId::LogSettle,
        SoundId::FireBed,
        SoundId::FirePop,
    ];

    /// Made to loop, its end flowing into its start.
    pub fn looping(self) -> bool {
        self == SoundId::FireBed
    }

    /// The sound as mono 16-bit samples at `sample_rate`, ready to play.
    pub fn samples(self, sample_rate: u32) -> Vec<i16> {
        if self.looping() {
            render_loop(&sound(self), sample_rate)
        } else {
            render(&sound(self), sample_rate)
        }
    }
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
        // The camp's sounds are soft, low and far off: they sit under the
        // music (#449).
        // A breath of wind that swells and dies away.
        WindGust => {
            Sound::of(tone(Wave::Noise, 1_500.0, swell(1.7, 2.6)).slide(2_600.0).lowpass(420.0).volume(0.24))
                .and(
                    0.9,
                    tone(Wave::Noise, 3_000.0, swell(1.2, 2.2)).slide(1_600.0).lowpass(700.0).volume(0.14),
                )
        }
        // Two hoots, the second longer and falling.
        Owl => {
            let hoot = |hz, release| {
                tone(Wave::Sine, hz, Envelope { attack: 0.07, decay: 0.06, sustain: 0.8, hold: 0.1, release })
                    .slide(hz * 0.94)
                    .vibrato(0.008, 5.0)
            };
            Sound::of(hoot(330.0, 0.22).volume(0.085)).and(0.62, hoot(318.0, 0.6).volume(0.1))
        }
        // Three brushes of leaf on leaf.
        LeafRustle => Sound::of(tone(Wave::Noise, 3_800.0, swell(0.35, 0.6)).lowpass(1_100.0).volume(0.14))
            .and(0.5, tone(Wave::Noise, 3_200.0, swell(0.25, 0.7)).lowpass(900.0).volume(0.17))
            .and(1.15, tone(Wave::Noise, 3_500.0, swell(0.3, 1.0)).lowpass(1_000.0).volume(0.11)),
        // A burnt log slumps: a dull knock, a smaller one, a trickle of ash.
        LogSettle => Sound::of(tone(Wave::Sine, 120.0, Envelope::blip(0.16)).slide(62.0).volume(0.22))
            .and(0.0, tone(Wave::Noise, 700.0, Envelope::blip(0.07)).lowpass(600.0).volume(0.2))
            .and(0.17, tone(Wave::Sine, 98.0, Envelope::blip(0.12)).slide(58.0).volume(0.14))
            .and(0.2, tone(Wave::Noise, 1_800.0, swell(0.08, 0.7)).lowpass(700.0).volume(0.09)),
        // A low, even rumble with nothing in it for the ear to hold on to:
        // the pops come on their own ([`FirePop`]).
        FireBed => Sound::of(
            tone(
                Wave::Noise,
                4_000.0,
                Envelope { attack: 0.0, decay: 0.0, sustain: 1.0, hold: 10.0, release: 0.0 },
            )
            .lowpass(450.0)
            .volume(0.1),
        ),
        // A single soft pop.
        FirePop => Sound::of(tone(Wave::Noise, 2_600.0, Envelope::blip(0.022)).lowpass(1_500.0).volume(0.34))
            .and(0.0, tone(Wave::Sine, 210.0, Envelope::blip(0.03)).slide(120.0).volume(0.08)),
    }
}

/// A slow rise over `attack` seconds and a slower fall over `release`.
const fn swell(attack: f32, release: f32) -> Envelope {
    Envelope { attack, decay: 0.0, sustain: 1.0, hold: 0.0, release }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::night::NIGHT_SOUNDS;

    const RATE: u32 = 22_050;

    #[test]
    fn every_sound_is_short_audible_and_unclipped() {
        for id in SoundId::ALL {
            let samples = render(&sound(id), RATE);
            let seconds = samples.len() as f32 / RATE as f32;
            let longest = match id {
                SoundId::FireBed => 10.0,
                SoundId::WindGust => 5.0,
                SoundId::LeafRustle => 3.0,
                _ => 2.0,
            };
            assert!(seconds > 0.02 && seconds <= longest, "{id:?} lasts {seconds} s");
            let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
            // The camp's own sounds are meant to be faint.
            let ambience = id.looping() || id == SoundId::FirePop || NIGHT_SOUNDS.contains(&id);
            let quietest = if ambience { 1_000 } else { 2_000 };
            assert!(peak > quietest, "{id:?} is too quiet ({peak})");
            assert!(!ambience || peak < 13_000, "{id:?} is too loud for the camp ({peak})");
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
