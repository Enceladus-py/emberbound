//! The game's sounds, each a short recipe for the synth.

use crate::synth::{Envelope, Sound, SoundSpec, Wave, render_loop, render_take};

/// Every sound in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundId {
    /// The blows, a sound for each way a weapon strikes (#467).
    BladeSwing,
    /// Daggers and thrown knives.
    LightSwing,
    /// A greatsword, a halberd, a warhammer.
    HeavySwing,
    /// A spear or a staff.
    Thrust,
    ShieldBash,
    /// The flail's ball coming round on its chain.
    FlailSwing,
    BowShot,
    CrossbowShot,
    /// The glaive spinning off.
    GlaiveThrow,
    /// An ember staff's orb, a meteor called.
    EmberCast,
    /// One breath of the flame tome, several a second.
    FlameBreath,
    /// What a blow meets: an edge, a weight, or fire.
    BladeHit,
    BluntHit,
    FireHit,
    CriticalHit,
    /// The combo's last blow, on top of its swing.
    Finisher,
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
    /// Coins changing hands (#558): three light clinks.
    Coins,
    /// Weather rolling in (#608): a long gust.
    Gale,
    /// Lightning coming down (#608): a crack and a low roll.
    Thunder,
    /// Someone of the camp speaking (#424): three soft syllables, played at
    /// each one's own pitch.
    Talk,
    /// The camp's night sounds (#449), each heard once in a long while.
    Owl,
    LeafRustle,
    LogSettle,
    /// The Hearth's low, soft bed, made to loop.
    FireBed,
    /// One pop of the Hearth's fire, played over its bed at uneven times.
    FirePop,
}

impl SoundId {
    pub const ALL: [SoundId; 42] = [
        SoundId::BladeSwing,
        SoundId::LightSwing,
        SoundId::HeavySwing,
        SoundId::Thrust,
        SoundId::ShieldBash,
        SoundId::FlailSwing,
        SoundId::BowShot,
        SoundId::CrossbowShot,
        SoundId::GlaiveThrow,
        SoundId::EmberCast,
        SoundId::FlameBreath,
        SoundId::BladeHit,
        SoundId::BluntHit,
        SoundId::FireHit,
        SoundId::CriticalHit,
        SoundId::Finisher,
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
        SoundId::Coins,
        SoundId::Gale,
        SoundId::Thunder,
        SoundId::Talk,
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

    /// A hero's own blow or what it meets: heard several times a second.
    pub fn attack(self) -> bool {
        matches!(
            self,
            SoundId::BladeSwing
                | SoundId::LightSwing
                | SoundId::HeavySwing
                | SoundId::Thrust
                | SoundId::ShieldBash
                | SoundId::FlailSwing
                | SoundId::BowShot
                | SoundId::CrossbowShot
                | SoundId::GlaiveThrow
                | SoundId::EmberCast
                | SoundId::FlameBreath
                | SoundId::BladeHit
                | SoundId::BluntHit
                | SoundId::FireHit
                | SoundId::CriticalHit
        )
    }

    /// A monster falling: heard by the dozen when a horde burns.
    pub fn death(self) -> bool {
        matches!(
            self,
            SoundId::SlimeDeath | SoundId::BatDeath | SoundId::GoblinDeath | SoundId::WyrmlingDeath
        )
    }

    /// How many takes there are of it, so that what is heard over and over
    /// is not the same each time.
    pub fn takes(self) -> usize {
        if self.attack() || self.death() { 4 } else { 1 }
    }

    /// The sound as mono 16-bit samples at `sample_rate`, ready to play.
    pub fn samples(self, sample_rate: u32) -> Vec<i16> {
        self.take(0, sample_rate)
    }

    /// Take number `take` of the sound (see [`SoundId::takes`]).
    pub fn take(self, take: usize, sample_rate: u32) -> Vec<i16> {
        if self.looping() {
            render_loop(&sound(self), sample_rate)
        } else {
            render_take(&sound(self), sample_rate, take as u64)
        }
    }
}

/// The recipe for `id`.
pub fn sound(id: SoundId) -> Sound {
    use SoundId::*;
    let tone = SoundSpec::tone;
    match id {
        // The swings are air: noise through a band that sweeps past, rising
        // and falling softly, with no edge at either end. The hero makes one
        // several times a second, so they stay low and quiet (#467).
        BladeSwing => Sound::of(air(0.045, 0.13).band(480.0, 1_150.0).volume(0.75)),
        LightSwing => Sound::of(air(0.02, 0.07).band(800.0, 1_400.0).volume(0.65)),
        HeavySwing => Sound::of(air(0.09, 0.2).band(240.0, 620.0).volume(0.85)),
        Thrust => Sound::of(air(0.03, 0.09).band(620.0, 1_100.0).volume(0.7)),
        ShieldBash => Sound::of(air(0.03, 0.09).band(320.0, 520.0).volume(0.6))
            .and(0.03, tone(Wave::Sine, 170.0, soft(0.12)).slide(95.0).volume(0.24)),
        FlailSwing => Sound::of(air(0.12, 0.16).band(380.0, 640.0).volume(0.65)),
        // The string's low note, and the arrow leaving.
        BowShot => Sound::of(tone(Wave::Triangle, 235.0, soft(0.13)).slide(170.0).volume(0.24))
            .and(0.01, air(0.015, 0.1).band(1_300.0, 700.0).volume(0.4)),
        // A wooden knock and the bolt's push of air.
        CrossbowShot => Sound::of(tone(Wave::Triangle, 165.0, soft(0.1)).slide(80.0).volume(0.4))
            .and(0.01, air(0.015, 0.12).band(1_100.0, 500.0).volume(0.45)),
        // Two turns of the disc going by.
        GlaiveThrow => Sound::of(air(0.04, 0.09).band(560.0, 1_150.0).volume(0.65))
            .and(0.1, air(0.04, 0.12).band(520.0, 1_000.0).volume(0.45)),
        // A soft puff of flame over a warm falling note.
        EmberCast => Sound::of(air(0.03, 0.2).band(420.0, 900.0).volume(0.6))
            .and(0.0, tone(Wave::Sine, 330.0, soft(0.2)).slide(205.0).volume(0.2)),
        FlameBreath => Sound::of(air(0.05, 0.12).band(380.0, 640.0).volume(0.55)),
        // The hits are a short low thump, with a little of what was hit
        // over it.
        BladeHit => Sound::of(tone(Wave::Sine, 250.0, soft(0.09)).slide(115.0).volume(0.3))
            .and(0.0, air(0.006, 0.05).band(1_300.0, 700.0).volume(0.34)),
        BluntHit => Sound::of(tone(Wave::Sine, 185.0, soft(0.14)).slide(75.0).volume(0.4))
            .and(0.0, air(0.006, 0.06).band(520.0, 280.0).volume(0.34)),
        FireHit => Sound::of(tone(Wave::Sine, 210.0, soft(0.1)).slide(105.0).volume(0.28))
            .and(0.0, air(0.01, 0.1).band(700.0, 380.0).volume(0.34)),
        // A fuller thump, and a small round chime rather than a ping.
        CriticalHit => Sound::of(tone(Wave::Sine, 280.0, soft(0.13)).slide(95.0).volume(0.36))
            .and(0.0, air(0.006, 0.07).band(1_500.0, 700.0).volume(0.36))
            .and(0.015, tone(Wave::Sine, 880.0, soft(0.16)).volume(0.12)),
        Finisher => Sound::of(tone(Wave::Sine, 150.0, soft(0.22)).slide(52.0).volume(0.42))
            .and(0.0, air(0.04, 0.2).band(420.0, 1_050.0).volume(0.4)),
        // A dull knock and a short groan: it must be heard, not hurt (#479).
        HeroHurt => Sound::of(tone(Wave::Saw, 290.0, soft(0.2)).slide(95.0).lowpass(800.0).volume(0.62))
            .and(0.0, air(0.006, 0.08).band(900.0, 420.0).volume(0.5)),
        // The hero's own rush of air, over as soon as the dash is.
        Dash => Sound::of(air(0.05, 0.13).band(380.0, 900.0).volume(0.8)),
        // A low whump of fire rushing outward.
        FlameNova => Sound::of(
            tone(Wave::Noise, 300.0, Envelope::blip(0.35)).slide(1_400.0).lowpass(1_800.0).volume(0.55),
        )
        .and(0.0, tone(Wave::Saw, 110.0, Envelope::blip(0.25)).slide(55.0).lowpass(900.0).volume(0.45)),
        // A shield struck like a gong: a warm ring over a knock.
        Bulwark => Sound::of(tone(Wave::Triangle, 440.0, soft(0.26)).vibrato(0.01, 30.0).volume(0.3))
            .and(0.0, tone(Wave::Sine, 663.0, soft(0.2)).volume(0.16))
            .and(0.0, tone(Wave::Sine, 150.0, soft(0.1)).slide(90.0).volume(0.3))
            .and(0.0, air(0.006, 0.05).band(900.0, 500.0).volume(0.4)),
        // A rising two-note call, like a horn, over a low note (#520).
        Rally => Sound::of(tone(Wave::Triangle, 392.0, swell(0.02, 0.2)).volume(0.24))
            .and(0.1, tone(Wave::Triangle, 587.0, swell(0.03, 0.36)).vibrato(0.012, 6.0).volume(0.24))
            .and(0.1, tone(Wave::Sine, 294.0, swell(0.03, 0.34)).volume(0.14)),
        // A small two-note chime: every kill drops an ember.
        EmberPickup => Sound::of(tone(Wave::Triangle, 1_320.0, soft(0.06)).volume(0.22))
            .and(0.035, tone(Wave::Triangle, 1_760.0, soft(0.09)).volume(0.19)),
        // A rising arpeggio, each note ringing on into the next, and a warm
        // octave under the last: a small fanfare on bells, not on a horn (#502).
        LevelUp => Sound::of(tone(Wave::Triangle, 523.0, soft(0.26)).volume(0.2))
            .and(0.08, tone(Wave::Triangle, 659.0, soft(0.26)).volume(0.2))
            .and(0.16, tone(Wave::Triangle, 784.0, soft(0.28)).volume(0.2))
            .and(0.24, tone(Wave::Triangle, 1_047.0, soft(0.55)).vibrato(0.006, 6.0).volume(0.22))
            .and(0.24, tone(Wave::Sine, 523.0, soft(0.6)).volume(0.16)),
        // A quick rise, with a glint over it.
        BoonPick => Sound::of(tone(Wave::Triangle, 660.0, soft(0.25)).slide(1_320.0).volume(0.26))
            .and(0.05, tone(Wave::Sine, 1_980.0, soft(0.3)).vibrato(0.01, 9.0).volume(0.08)),
        // The slain fall by the dozen, so each goes softly, if louder than the
        // blow that struck it (#479).
        SlimeDeath => {
            Sound::of(tone(Wave::Sine, 290.0, soft(0.22)).slide(65.0).vibrato(0.2, 18.0).volume(0.42))
        }
        BatDeath => Sound::of(tone(Wave::Triangle, 980.0, soft(0.13)).slide(430.0).volume(0.24)),
        GoblinDeath => Sound::of(tone(Wave::Saw, 380.0, soft(0.19)).slide(135.0).lowpass(900.0).volume(0.42)),
        WyrmlingDeath => Sound::of(
            tone(Wave::Saw, 240.0, soft(0.28)).slide(80.0).vibrato(0.08, 12.0).lowpass(800.0).volume(0.42),
        )
        .and(0.0, air(0.01, 0.18).band(520.0, 260.0).volume(0.4)),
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
        // As soft as the hero's own blows: a grown dragon spits all fight long.
        DragonBolt => Sound::of(air(0.02, 0.13).band(800.0, 380.0).volume(0.5))
            .and(0.0, tone(Wave::Triangle, 420.0, soft(0.1)).slide(210.0).volume(0.14)),
        Heartbeat => Sound::of(tone(Wave::Sine, 70.0, Envelope::blip(0.12)).slide(45.0).volume(0.9))
            .and(0.18, tone(Wave::Sine, 62.0, Envelope::blip(0.14)).slide(40.0).volume(0.7)),
        UiTap => Sound::of(tone(Wave::Triangle, 880.0, Envelope::blip(0.04)).slide(1_100.0).volume(0.4)),
        // A low gulp, then a bubbling rise.
        Drink => Sound::of(tone(Wave::Sine, 220.0, Envelope::blip(0.12)).slide(140.0).volume(0.6)).and(
            0.1,
            tone(Wave::Triangle, 600.0, Envelope::blip(0.25)).slide(1_400.0).vibrato(0.05, 14.0).volume(0.35),
        ),
        // Counted out in threes, the last the brightest.
        Coins => Sound::of(tone(Wave::Triangle, 1_900.0, Envelope::blip(0.06)).slide(1_800.0).volume(0.35))
            .and(0.08, tone(Wave::Triangle, 2_100.0, Envelope::blip(0.06)).slide(2_000.0).volume(0.35))
            .and(0.16, tone(Wave::Triangle, 2_600.0, Envelope::blip(0.16)).slide(2_500.0).volume(0.4)),
        Gale => Sound::of(air(0.7, 1.3).band(240.0, 520.0).volume(0.7))
            .and(0.4, air(0.5, 1.0).band(420.0, 200.0).volume(0.5)),
        Thunder => Sound::of(air(0.006, 0.18).band(900.0, 260.0).volume(0.5))
            .and(0.02, tone(Wave::Sine, 88.0, soft(0.6)).slide(42.0).volume(0.34))
            .and(0.08, air(0.05, 0.6).band(220.0, 120.0).volume(0.6)),
        Talk => Sound::of(tone(Wave::Triangle, 330.0, Envelope::blip(0.07)).slide(290.0).volume(0.5))
            .and(0.08, tone(Wave::Triangle, 390.0, Envelope::blip(0.06)).slide(420.0).volume(0.45))
            .and(0.16, tone(Wave::Triangle, 300.0, Envelope::blip(0.1)).slide(250.0).volume(0.5)),
        // The camp's sounds are soft, low and far off: they sit under the
        // music (#449).
        // Two hoots, the second longer and falling.
        Owl => {
            let hoot = |hz, release| {
                tone(Wave::Sine, hz, Envelope { attack: 0.07, decay: 0.06, sustain: 0.8, hold: 0.1, release })
                    .slide(hz * 0.94)
                    .vibrato(0.008, 5.0)
            };
            Sound::of(hoot(330.0, 0.22).volume(0.085)).and(0.62, hoot(318.0, 0.6).volume(0.1))
        }
        // Two short brushes of leaf on leaf: longer ones sound like wind.
        LeafRustle => Sound::of(tone(Wave::Noise, 3_800.0, swell(0.06, 0.16)).lowpass(1_100.0).volume(0.1))
            .and(0.2, tone(Wave::Noise, 3_200.0, swell(0.05, 0.2)).lowpass(900.0).volume(0.12)),
        // A burnt log slumps: a dull knock, a smaller one, a trickle of ash.
        LogSettle => Sound::of(tone(Wave::Sine, 120.0, Envelope::blip(0.16)).slide(62.0).volume(0.22))
            .and(0.0, tone(Wave::Noise, 700.0, Envelope::blip(0.07)).lowpass(600.0).volume(0.2))
            .and(0.17, tone(Wave::Sine, 98.0, Envelope::blip(0.12)).slide(58.0).volume(0.14))
            .and(0.2, tone(Wave::Noise, 1_800.0, swell(0.08, 0.7)).lowpass(700.0).volume(0.09)),
        // A low, even rumble with nothing in it for the ear to hold on to,
        // and barely there: any louder and it is wind (#465). The pops come
        // on their own ([`FirePop`]).
        FireBed => Sound::of(
            tone(
                Wave::Noise,
                4_000.0,
                Envelope { attack: 0.0, decay: 0.0, sustain: 1.0, hold: 10.0, release: 0.0 },
            )
            .lowpass(220.0)
            .volume(0.06),
        ),
        // A single soft pop.
        FirePop => Sound::of(tone(Wave::Noise, 2_600.0, Envelope::blip(0.022)).lowpass(1_500.0).volume(0.34))
            .and(0.0, tone(Wave::Sine, 210.0, Envelope::blip(0.03)).slide(120.0).volume(0.08)),
    }
}

/// A breath of noise that rises over `attack` seconds and dies away over
/// `release`; [`SoundSpec::band`] gives it its pitch.
const fn air(attack: f32, release: f32) -> SoundSpec {
    // At the synthesis rate and above, every sample is a new value: smooth
    // hiss, where a lower pitch would crackle.
    SoundSpec::tone(Wave::Noise, 22_000.0, swell(attack, release))
}

/// A blip whose start is too soft to click.
const fn soft(release: f32) -> Envelope {
    Envelope { attack: 0.006, decay: 0.0, sustain: 1.0, hold: 0.0, release }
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
    use crate::synth::render;

    const RATE: u32 = 22_050;

    #[test]
    fn every_sound_is_short_audible_and_unclipped() {
        for id in SoundId::ALL {
            let samples = render(&sound(id), RATE);
            let seconds = samples.len() as f32 / RATE as f32;
            let longest = match id {
                SoundId::FireBed => 10.0,
                _ => 2.0,
            };
            assert!(seconds > 0.02 && seconds <= longest, "{id:?} lasts {seconds} s");
            let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
            // The camp's own sounds are meant to be faint.
            let ambience = id.looping() || id == SoundId::FirePop || NIGHT_SOUNDS.contains(&id);
            let quietest = if ambience { 600 } else { 2_000 };
            assert!(peak > quietest, "{id:?} is too quiet ({peak})");
            assert!(!ambience || peak < 13_000, "{id:?} is too loud for the camp ({peak})");
            let clipped = samples.iter().filter(|s| s.unsigned_abs() >= i16::MAX as u16).count();
            assert!(clipped * 100 < samples.len(), "{id:?} clips on {clipped} samples");
        }
    }

    /// What is heard several times a second must not wear the ear out (#467,
    /// #479).
    #[test]
    fn what_is_heard_often_is_soft_and_varies() {
        for id in SoundId::ALL.into_iter().filter(|id| id.attack() || id.death()) {
            for take in 0..id.takes() {
                let samples = id.take(take, RATE);
                let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
                assert!(peak < 24_000, "{id:?} take {take} is too loud ({peak})");
                assert!(samples[0].unsigned_abs() < 1_500, "{id:?} take {take} starts with a click");
                // Steps between samples against the samples themselves: 2 for
                // white noise, near 0 for a low hum.
                let square = |x: i32| (x as i64).pow(2);
                let steps: i64 = samples.windows(2).map(|w| square(w[1] as i32 - w[0] as i32)).sum();
                let all: i64 = samples.iter().map(|&s| square(s as i32)).sum();
                let brightness = steps as f32 / all as f32;
                assert!(brightness < 0.35, "{id:?} take {take} is harsh ({brightness})");
                assert!(take == 0 || samples != id.take(0, RATE));
            }
        }
    }

    /// The loudness of a sound's steps: high notes weigh more, as they do to
    /// the ear.
    fn sharpness(id: SoundId) -> f32 {
        let samples = id.samples(RATE);
        samples.windows(2).map(|w| (w[1] as f32 - w[0] as f32).powi(2)).sum::<f32>().sqrt()
    }

    /// Nothing in the thick of a fight carries much more than the blows, or
    /// has its weight in the piercing range (#479).
    #[test]
    fn a_fight_has_nothing_shrill_in_it() {
        use SoundId::*;
        let blow = SoundId::ALL.into_iter().filter(|id| id.attack()).map(sharpness).fold(0.0, f32::max);
        for id in
            [SlimeDeath, BatDeath, GoblinDeath, WyrmlingDeath, EmberPickup, HeroHurt, Dash, Bulwark, Rally]
        {
            let sharp = sharpness(id);
            assert!(sharp < blow * 1.25, "{id:?} is sharp: {sharp} beside {blow}");
        }
    }

    /// A level gained and a kut picked are heard over the blows, but never
    /// over an elder dragon (#502).
    #[test]
    fn a_reward_stands_out_without_blaring() {
        let roar = sharpness(SoundId::DragonRoar);
        for id in [SoundId::LevelUp, SoundId::BoonPick] {
            let sharp = sharpness(id);
            assert!(sharp < roar, "{id:?} is sharp: {sharp} beside the roar's {roar}");
        }
        assert!(sharpness(SoundId::LevelUp) > sharpness(SoundId::BladeSwing));
    }

    #[test]
    fn the_whole_catalogue_is_quick_to_synthesise() {
        let start = Instant::now();
        let samples: usize = SoundId::ALL
            .iter()
            .flat_map(|&id| (0..id.takes()).map(move |take| id.take(take, RATE).len()))
            .sum();
        let elapsed = start.elapsed();
        assert!(samples > 0);
        // A phone is several times slower than this machine; even an
        // unoptimised test build must leave plenty of room under 100 ms.
        assert!(elapsed.as_millis() < 400, "took {elapsed:?}");
    }
}
