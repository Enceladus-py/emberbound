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
    /// is not the same each time: the same thing happening again, written
    /// differently each time (see [`sound`]).
    pub fn takes(self) -> usize {
        use SoundId::*;
        match self {
            // Heard without a break for as long as the weapon is carried.
            FlameBreath | BladeHit | FireHit => 6,
            BladeSwing | LightSwing | HeavySwing | Thrust | BowShot | EmberCast | BluntHit => 5,
            ShieldBash | FlailSwing | CrossbowShot | GlaiveThrow | CriticalHit | Finisher | DragonBolt => 4,
            SlimeDeath | BatDeath | GoblinDeath | WyrmlingDeath | Talk => 4,
            HeroHurt | Dash | EmberPickup | UiTap | FirePop => 3,
            _ => 1,
        }
    }

    /// The sound as mono 16-bit samples at `sample_rate`, ready to play.
    pub fn samples(self, sample_rate: u32) -> Vec<i16> {
        self.take(0, sample_rate)
    }

    /// Take number `take` of the sound (see [`SoundId::takes`]).
    pub fn take(self, take: usize, sample_rate: u32) -> Vec<i16> {
        if self.looping() {
            render_loop(&sound(self, take), sample_rate)
        } else {
            render_take(&sound(self, take), sample_rate, take as u64)
        }
    }
}

/// The recipe for take number `take` of `id`; past the last take they come
/// round again.
pub fn sound(id: SoundId, take: usize) -> Sound {
    use SoundId::*;
    let tone = SoundSpec::tone;
    match id {
        // The swings are air: noise through a band that sweeps past, rising
        // and falling softly, with no edge at either end. The hero makes one
        // several times a second, so they stay low and quiet (#467), and no
        // take is another at a different pitch: one rises, one comes back
        // the other way, one is a flick, one is heavy.
        BladeSwing => match take % 5 {
            0 => Sound::of(whoosh(0.045, 0.13, 480.0, 1_150.0, 0.75)),
            1 => Sound::of(whoosh(0.06, 0.12, 1_050.0, 430.0, 0.75)),
            2 => Sound::of(whoosh(0.05, 0.15, 380.0, 880.0, 0.7))
                .and(0.06, whoosh(0.03, 0.09, 900.0, 1_250.0, 0.35)),
            3 => Sound::of(whoosh(0.025, 0.1, 640.0, 1_250.0, 0.7)),
            _ => Sound::of(whoosh(0.07, 0.16, 340.0, 700.0, 0.85)),
        },
        LightSwing => match take % 5 {
            0 => Sound::of(whoosh(0.02, 0.07, 800.0, 1_400.0, 0.65)),
            1 => Sound::of(whoosh(0.03, 0.07, 1_250.0, 480.0, 0.7)),
            // Two quick cuts.
            2 => Sound::of(whoosh(0.012, 0.045, 900.0, 1_300.0, 0.55))
                .and(0.05, whoosh(0.012, 0.05, 750.0, 1_150.0, 0.5)),
            3 => Sound::of(whoosh(0.035, 0.08, 600.0, 1_000.0, 0.72)),
            _ => Sound::of(whoosh(0.015, 0.13, 1_000.0, 950.0, 0.55)),
        },
        HeavySwing => match take % 5 {
            0 => Sound::of(whoosh(0.09, 0.2, 240.0, 620.0, 0.85)),
            1 => Sound::of(whoosh(0.11, 0.18, 580.0, 220.0, 0.85)),
            // The weight of it comes through.
            2 => Sound::of(whoosh(0.08, 0.24, 200.0, 460.0, 0.85))
                .and(0.05, tone(Wave::Sine, 92.0, swell(0.04, 0.18)).slide(60.0).volume(0.2)),
            3 => Sound::of(whoosh(0.05, 0.1, 300.0, 460.0, 0.75))
                .and(0.11, whoosh(0.05, 0.18, 520.0, 800.0, 0.5)),
            _ => Sound::of(whoosh(0.06, 0.26, 360.0, 300.0, 0.85)),
        },
        Thrust => match take % 5 {
            0 => Sound::of(whoosh(0.03, 0.09, 620.0, 1_100.0, 0.7)),
            1 => Sound::of(whoosh(0.02, 0.07, 820.0, 1_250.0, 0.62)),
            2 => Sound::of(whoosh(0.045, 0.11, 450.0, 820.0, 0.78)),
            3 => Sound::of(whoosh(0.02, 0.08, 1_050.0, 600.0, 0.66)),
            // Out, and drawn back.
            _ => Sound::of(whoosh(0.02, 0.06, 600.0, 1_050.0, 0.62))
                .and(0.075, whoosh(0.03, 0.07, 700.0, 420.0, 0.4)),
        },
        ShieldBash => match take % 4 {
            0 => Sound::of(whoosh(0.03, 0.09, 320.0, 520.0, 0.6)).and(0.03, thump(170.0, 95.0, 0.12, 0.24)),
            1 => Sound::of(whoosh(0.04, 0.08, 540.0, 300.0, 0.6)).and(0.035, thump(145.0, 80.0, 0.15, 0.28)),
            // The rim catches.
            2 => Sound::of(whoosh(0.025, 0.08, 380.0, 600.0, 0.55))
                .and(0.03, thump(190.0, 110.0, 0.1, 0.22))
                .and(0.035, tone(Wave::Sine, 430.0, soft(0.11)).volume(0.09)),
            _ => {
                Sound::of(whoosh(0.05, 0.12, 260.0, 440.0, 0.65)).and(0.045, thump(155.0, 100.0, 0.09, 0.22))
            }
        },
        FlailSwing => match take % 4 {
            0 => Sound::of(whoosh(0.12, 0.16, 380.0, 640.0, 0.65)),
            1 => Sound::of(whoosh(0.07, 0.15, 600.0, 240.0, 0.75)),
            // Links of the chain, rattling.
            2 => Sound::of(whoosh(0.13, 0.12, 460.0, 520.0, 0.55))
                .and(0.05, tone(Wave::Triangle, 690.0, soft(0.035)).volume(0.09))
                .and(0.09, tone(Wave::Triangle, 610.0, soft(0.035)).volume(0.1))
                .and(0.14, tone(Wave::Triangle, 740.0, soft(0.05)).volume(0.08)),
            _ => Sound::of(whoosh(0.06, 0.1, 330.0, 520.0, 0.55))
                .and(0.12, whoosh(0.06, 0.13, 420.0, 680.0, 0.6)),
        },
        // The string's low note, and the arrow leaving.
        BowShot => {
            match take % 5 {
                0 => Sound::of(string(235.0, 170.0, 0.13, 0.24))
                    .and(0.01, whoosh(0.015, 0.1, 1_300.0, 700.0, 0.4)),
                1 => Sound::of(string(210.0, 165.0, 0.17, 0.26))
                    .and(0.015, whoosh(0.03, 0.09, 1_000.0, 640.0, 0.4)),
                2 => Sound::of(string(262.0, 185.0, 0.09, 0.22))
                    .and(0.005, whoosh(0.01, 0.13, 1_200.0, 520.0, 0.42)),
                // The string slaps the bracer.
                3 => Sound::of(string(228.0, 176.0, 0.12, 0.2))
                    .and(0.02, whoosh(0.006, 0.03, 800.0, 520.0, 0.4))
                    .and(0.02, whoosh(0.02, 0.1, 1_150.0, 760.0, 0.34)),
                _ => Sound::of(string(198.0, 180.0, 0.11, 0.24))
                    .and(0.0, whoosh(0.05, 0.08, 780.0, 1_150.0, 0.42)),
            }
        }
        // A wooden knock and the bolt's push of air.
        CrossbowShot => {
            match take % 4 {
                0 => Sound::of(string(165.0, 80.0, 0.1, 0.4))
                    .and(0.01, whoosh(0.015, 0.12, 1_100.0, 500.0, 0.45)),
                1 => Sound::of(string(148.0, 84.0, 0.13, 0.42))
                    .and(0.015, whoosh(0.025, 0.1, 850.0, 460.0, 0.48)),
                // The latch, then the bow.
                2 => Sound::of(string(290.0, 210.0, 0.03, 0.16))
                    .and(0.03, string(160.0, 78.0, 0.1, 0.4))
                    .and(0.04, whoosh(0.015, 0.11, 1_050.0, 560.0, 0.42)),
                _ => Sound::of(string(182.0, 92.0, 0.08, 0.38))
                    .and(0.005, whoosh(0.04, 0.13, 600.0, 980.0, 0.42)),
            }
        }
        // Two turns of the disc going by.
        GlaiveThrow => match take % 4 {
            0 => Sound::of(whoosh(0.04, 0.09, 560.0, 1_150.0, 0.65))
                .and(0.1, whoosh(0.04, 0.12, 520.0, 1_000.0, 0.45)),
            1 => Sound::of(whoosh(0.025, 0.06, 900.0, 480.0, 0.62))
                .and(0.09, whoosh(0.025, 0.06, 820.0, 440.0, 0.5))
                .and(0.18, whoosh(0.03, 0.08, 740.0, 400.0, 0.36)),
            2 => Sound::of(whoosh(0.06, 0.14, 440.0, 900.0, 0.7))
                .and(0.14, whoosh(0.04, 0.1, 620.0, 950.0, 0.35)),
            _ => Sound::of(whoosh(0.02, 0.06, 820.0, 1_250.0, 0.6))
                .and(0.08, whoosh(0.05, 0.17, 1_000.0, 520.0, 0.5)),
        },
        // A soft puff of flame over a warm falling note.
        EmberCast => match take % 5 {
            0 => Sound::of(whoosh(0.03, 0.2, 420.0, 900.0, 0.6))
                .and(0.0, tone(Wave::Sine, 330.0, soft(0.2)).slide(205.0).volume(0.2)),
            1 => Sound::of(whoosh(0.05, 0.18, 800.0, 400.0, 0.6))
                .and(0.0, tone(Wave::Sine, 262.0, swell(0.03, 0.2)).slide(330.0).volume(0.18)),
            2 => Sound::of(whoosh(0.02, 0.12, 520.0, 780.0, 0.55))
                .and(0.07, whoosh(0.04, 0.16, 420.0, 700.0, 0.4))
                .and(0.0, tone(Wave::Sine, 294.0, soft(0.22)).slide(196.0).volume(0.2)),
            3 => Sound::of(whoosh(0.03, 0.22, 340.0, 640.0, 0.68))
                .and(0.0, tone(Wave::Triangle, 220.0, soft(0.18)).slide(147.0).volume(0.18)),
            // Two sparks of it ahead of the flame.
            _ => Sound::of(tone(Wave::Sine, 440.0, soft(0.09)).slide(330.0).volume(0.14))
                .and(0.04, tone(Wave::Sine, 349.0, soft(0.16)).slide(220.0).volume(0.16))
                .and(0.02, whoosh(0.04, 0.18, 480.0, 860.0, 0.58)),
        },
        FlameBreath => match take % 6 {
            0 => Sound::of(whoosh(0.05, 0.12, 380.0, 640.0, 0.55)),
            1 => Sound::of(whoosh(0.07, 0.11, 600.0, 360.0, 0.55)),
            2 => Sound::of(whoosh(0.04, 0.15, 300.0, 460.0, 0.62)),
            3 => Sound::of(whoosh(0.06, 0.14, 460.0, 760.0, 0.48)),
            4 => Sound::of(whoosh(0.03, 0.08, 420.0, 560.0, 0.45))
                .and(0.06, whoosh(0.04, 0.1, 380.0, 620.0, 0.42)),
            _ => Sound::of(whoosh(0.08, 0.13, 330.0, 330.0, 0.6)),
        },
        // The hits are a short low thump, with a little of what was hit
        // over it.
        BladeHit => {
            match take % 6 {
                0 => Sound::of(thump(250.0, 115.0, 0.09, 0.3))
                    .and(0.0, whoosh(0.006, 0.05, 1_300.0, 700.0, 0.34)),
                1 => Sound::of(thump(205.0, 100.0, 0.11, 0.32))
                    .and(0.0, whoosh(0.008, 0.065, 850.0, 520.0, 0.36)),
                // It cuts through: a slip of air after the knock.
                2 => Sound::of(thump(235.0, 130.0, 0.07, 0.28))
                    .and(0.015, whoosh(0.02, 0.08, 700.0, 1_150.0, 0.34)),
                // Leather.
                3 => Sound::of(thump(180.0, 120.0, 0.08, 0.32))
                    .and(0.0, whoosh(0.006, 0.035, 620.0, 420.0, 0.42)),
                4 => Sound::of(thump(270.0, 105.0, 0.12, 0.28))
                    .and(0.0, whoosh(0.006, 0.03, 1_150.0, 800.0, 0.3))
                    .and(0.035, whoosh(0.008, 0.045, 900.0, 520.0, 0.24)),
                // Bone, dull.
                _ => Sound::of(thump(215.0, 90.0, 0.1, 0.28))
                    .and(0.0, tone(Wave::Triangle, 390.0, soft(0.04)).slide(300.0).volume(0.12))
                    .and(0.0, whoosh(0.006, 0.04, 980.0, 600.0, 0.28)),
            }
        }
        BluntHit => match take % 5 {
            0 => Sound::of(thump(185.0, 75.0, 0.14, 0.4)).and(0.0, whoosh(0.006, 0.06, 520.0, 280.0, 0.34)),
            1 => Sound::of(thump(155.0, 68.0, 0.17, 0.42)).and(0.0, whoosh(0.01, 0.08, 380.0, 220.0, 0.38)),
            2 => Sound::of(thump(210.0, 95.0, 0.1, 0.38))
                .and(0.0, tone(Wave::Triangle, 310.0, soft(0.045)).slide(215.0).volume(0.14))
                .and(0.0, whoosh(0.006, 0.04, 700.0, 400.0, 0.32)),
            // It lands, and what it landed on gives.
            3 => Sound::of(thump(170.0, 82.0, 0.09, 0.4))
                .and(0.05, thump(120.0, 64.0, 0.12, 0.26))
                .and(0.0, whoosh(0.006, 0.09, 460.0, 260.0, 0.34)),
            _ => Sound::of(thump(195.0, 66.0, 0.2, 0.36)).and(0.02, whoosh(0.03, 0.09, 300.0, 480.0, 0.32)),
        },
        FireHit => match take % 6 {
            0 => Sound::of(thump(210.0, 105.0, 0.1, 0.28)).and(0.0, whoosh(0.01, 0.1, 700.0, 380.0, 0.34)),
            1 => Sound::of(thump(180.0, 95.0, 0.12, 0.28)).and(0.0, whoosh(0.03, 0.12, 420.0, 680.0, 0.36)),
            2 => Sound::of(thump(235.0, 120.0, 0.08, 0.26)).and(0.0, whoosh(0.008, 0.06, 900.0, 520.0, 0.32)),
            // It catches, crackling once or twice.
            3 => Sound::of(thump(195.0, 110.0, 0.09, 0.26))
                .and(0.0, whoosh(0.01, 0.05, 620.0, 440.0, 0.3))
                .and(0.05, whoosh(0.004, 0.018, 900.0, 700.0, 0.3))
                .and(0.085, whoosh(0.004, 0.02, 760.0, 600.0, 0.26)),
            4 => Sound::of(thump(165.0, 88.0, 0.14, 0.3)).and(0.0, whoosh(0.02, 0.16, 520.0, 260.0, 0.36)),
            _ => Sound::of(thump(222.0, 98.0, 0.1, 0.24)).and(0.02, whoosh(0.04, 0.09, 560.0, 860.0, 0.32)),
        },
        // A fuller thump, and a small round chime rather than a ping: it
        // must be heard over any other hit.
        CriticalHit => {
            let (body, crack, chime) = match take % 4 {
                0 => ((280.0, 95.0, 0.13), (0.07, 1_500.0, 700.0), (880.0, 0.0)),
                1 => ((250.0, 85.0, 0.16), (0.09, 1_100.0, 560.0), (784.0, 0.0)),
                2 => ((300.0, 105.0, 0.12), (0.06, 1_400.0, 900.0), (659.0, 988.0)),
                _ => ((265.0, 80.0, 0.18), (0.08, 900.0, 1_300.0), (587.0, 880.0)),
            };
            let struck = Sound::of(thump(body.0, body.1, body.2, 0.42))
                .and(0.0, whoosh(0.006, crack.0, crack.1, crack.2, 0.38))
                .and(0.015, tone(Wave::Sine, chime.0, soft(0.17)).volume(0.12));
            if chime.1 > 0.0 {
                struck.and(0.05, tone(Wave::Sine, chime.1, soft(0.16)).volume(0.09))
            } else {
                struck
            }
        }
        Finisher => match take % 4 {
            0 => Sound::of(thump(150.0, 52.0, 0.22, 0.42)).and(0.0, whoosh(0.04, 0.2, 420.0, 1_050.0, 0.4)),
            1 => Sound::of(thump(130.0, 48.0, 0.27, 0.44)).and(0.0, whoosh(0.07, 0.2, 900.0, 320.0, 0.42)),
            2 => Sound::of(thump(165.0, 58.0, 0.16, 0.4))
                .and(0.08, thump(110.0, 46.0, 0.2, 0.3))
                .and(0.0, whoosh(0.03, 0.18, 500.0, 900.0, 0.38)),
            _ => Sound::of(thump(140.0, 60.0, 0.24, 0.42))
                .and(0.0, whoosh(0.05, 0.12, 380.0, 700.0, 0.38))
                .and(0.09, whoosh(0.04, 0.16, 700.0, 1_050.0, 0.26)),
        },
        // A dull knock and a short groan: it must be heard, not hurt (#479).
        HeroHurt => {
            let (from, to, release, knock) = match take % 3 {
                0 => (290.0, 95.0, 0.2, 900.0),
                1 => (250.0, 120.0, 0.24, 700.0),
                _ => (320.0, 105.0, 0.16, 800.0),
            };
            Sound::of(tone(Wave::Saw, from, soft(release)).slide(to).lowpass(760.0).volume(0.6))
                .and(0.0, whoosh(0.006, 0.08, knock, 420.0, 0.5))
        }
        // The hero's own rush of air, over as soon as the dash is.
        Dash => match take % 3 {
            0 => Sound::of(whoosh(0.05, 0.13, 380.0, 900.0, 0.8)),
            1 => Sound::of(whoosh(0.07, 0.12, 820.0, 380.0, 0.8)),
            _ => Sound::of(whoosh(0.03, 0.1, 460.0, 820.0, 0.7))
                .and(0.06, whoosh(0.03, 0.1, 360.0, 640.0, 0.4)),
        },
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
        // A small two-note chime: every kill drops an ember. The takes ring
        // differently on the same first note, for a run of them is a tune
        // (`crates/audio/src/cues.rs`).
        EmberPickup => {
            let first = tone(Wave::Triangle, EMBER_NOTE, soft(0.08)).volume(0.2);
            match take % 3 {
                0 => Sound::of(first)
                    .and(0.035, tone(Wave::Triangle, EMBER_NOTE * 1.5, soft(0.12)).volume(0.17)),
                1 => Sound::of(first).and(0.03, tone(Wave::Sine, EMBER_NOTE * 2.0, soft(0.16)).volume(0.13)),
                _ => Sound::of(tone(Wave::Sine, EMBER_NOTE, soft(0.15)).volume(0.24))
                    .and(0.0, tone(Wave::Sine, EMBER_NOTE * 1.5, soft(0.09)).volume(0.1)),
            }
        }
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
            let squelch = |from, to, release, wobble, hz| {
                tone(Wave::Sine, from, soft(release)).slide(to).vibrato(wobble, hz)
            };
            match take % 4 {
                0 => Sound::of(squelch(290.0, 65.0, 0.22, 0.2, 18.0).volume(0.42)),
                1 => Sound::of(squelch(240.0, 80.0, 0.17, 0.15, 24.0).volume(0.42))
                    .and(0.0, whoosh(0.01, 0.09, 500.0, 300.0, 0.28)),
                // Two bubbles, the second rising as it bursts.
                2 => Sound::of(squelch(270.0, 110.0, 0.12, 0.1, 20.0).volume(0.4))
                    .and(0.09, squelch(150.0, 290.0, 0.1, 0.0, 0.0).volume(0.26)),
                _ => Sound::of(squelch(330.0, 60.0, 0.27, 0.25, 13.0).volume(0.4)),
            }
        }
        BatDeath => match take % 4 {
            0 => Sound::of(tone(Wave::Triangle, 980.0, soft(0.13)).slide(430.0).volume(0.24)),
            1 => Sound::of(
                tone(Wave::Triangle, 820.0, soft(0.16)).slide(360.0).vibrato(0.05, 26.0).volume(0.25),
            ),
            2 => Sound::of(tone(Wave::Triangle, 900.0, soft(0.06)).slide(700.0).volume(0.22))
                .and(0.06, tone(Wave::Triangle, 760.0, soft(0.12)).slide(350.0).volume(0.22)),
            // Hardly a squeak: the wings folding.
            _ => Sound::of(tone(Wave::Sine, 860.0, soft(0.11)).slide(380.0).volume(0.22))
                .and(0.02, whoosh(0.02, 0.1, 700.0, 400.0, 0.3)),
        },
        GoblinDeath => {
            let groan = |from, to, release| tone(Wave::Saw, from, soft(release)).slide(to).lowpass(850.0);
            match take % 4 {
                0 => Sound::of(groan(380.0, 135.0, 0.19).volume(0.42)),
                1 => Sound::of(groan(310.0, 150.0, 0.24).vibrato(0.05, 11.0).volume(0.42)),
                2 => Sound::of(groan(340.0, 260.0, 0.08).volume(0.4))
                    .and(0.08, groan(270.0, 110.0, 0.17).volume(0.4)),
                _ => Sound::of(groan(420.0, 120.0, 0.15).volume(0.38))
                    .and(0.05, thump(120.0, 70.0, 0.13, 0.24)),
            }
        }
        WyrmlingDeath => {
            let (from, to, release, wobble) = match take % 4 {
                0 => (240.0, 80.0, 0.28, 12.0),
                1 => (205.0, 95.0, 0.33, 8.0),
                2 => (270.0, 72.0, 0.24, 17.0),
                _ => (185.0, 66.0, 0.36, 14.0),
            };
            let ash = if take.is_multiple_of(2) { (520.0, 260.0) } else { (300.0, 480.0) };
            Sound::of(
                tone(Wave::Saw, from, soft(release))
                    .slide(to)
                    .vibrato(0.08, wobble)
                    .lowpass(800.0)
                    .volume(0.42),
            )
            .and(0.0, whoosh(0.01 + 0.03 * (take % 4) as f32, 0.18, ash.0, ash.1, 0.4))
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
        // As soft as the hero's own blows: a grown dragon spits all fight long.
        DragonBolt => match take % 4 {
            0 => Sound::of(whoosh(0.02, 0.13, 800.0, 380.0, 0.5))
                .and(0.0, tone(Wave::Triangle, 420.0, soft(0.1)).slide(210.0).volume(0.14)),
            1 => Sound::of(whoosh(0.04, 0.12, 460.0, 820.0, 0.5))
                .and(0.0, tone(Wave::Triangle, 340.0, soft(0.12)).slide(190.0).volume(0.14)),
            2 => Sound::of(whoosh(0.015, 0.09, 680.0, 460.0, 0.46))
                .and(0.05, whoosh(0.03, 0.11, 560.0, 340.0, 0.36))
                .and(0.0, tone(Wave::Sine, 390.0, soft(0.09)).slide(240.0).volume(0.15)),
            _ => Sound::of(whoosh(0.03, 0.16, 600.0, 320.0, 0.54))
                .and(0.01, tone(Wave::Sine, 300.0, soft(0.13)).slide(170.0).volume(0.15)),
        },
        Heartbeat => Sound::of(tone(Wave::Sine, 70.0, Envelope::blip(0.12)).slide(45.0).volume(0.9))
            .and(0.18, tone(Wave::Sine, 62.0, Envelope::blip(0.14)).slide(40.0).volume(0.7)),
        // A fingertip on wood, with a little of the old blip over it.
        UiTap => {
            let (knock, blip) = [(330.0, 740.0), (300.0, 784.0), (350.0, 698.0)][take % 3];
            Sound::of(tone(Wave::Triangle, blip, soft(0.045)).slide(blip * 1.12).volume(0.24))
                .and(0.0, thump(knock, knock * 0.7, 0.035, 0.24))
        }
        // A low gulp, then a bubbling rise.
        Drink => Sound::of(tone(Wave::Sine, 220.0, soft(0.12)).slide(140.0).volume(0.6)).and(
            0.1,
            tone(Wave::Triangle, 600.0, Envelope::blip(0.25)).slide(1_400.0).vibrato(0.05, 14.0).volume(0.35),
        ),
        // Counted out in threes, the last the brightest.
        Coins => Sound::of(tone(Wave::Triangle, 1_568.0, soft(0.07)).volume(0.24))
            .and(0.08, tone(Wave::Triangle, 1_760.0, soft(0.07)).volume(0.24))
            .and(0.16, tone(Wave::Triangle, 2_093.0, soft(0.2)).volume(0.26))
            .and(0.16, tone(Wave::Sine, 1_047.0, soft(0.16)).volume(0.1)),
        Gale => Sound::of(air(0.7, 1.3).band(240.0, 520.0).volume(0.7))
            .and(0.4, air(0.5, 1.0).band(420.0, 200.0).volume(0.5)),
        Thunder => Sound::of(air(0.006, 0.18).band(900.0, 260.0).volume(0.5))
            .and(0.02, tone(Wave::Sine, 88.0, soft(0.6)).slide(42.0).volume(0.34))
            .and(0.08, air(0.05, 0.6).band(220.0, 120.0).volume(0.6)),
        // A few syllables, in another melody each time.
        Talk => {
            let words: &[(f32, f32, f32)] = match take % 4 {
                0 => &[(330.0, 290.0, 0.07), (390.0, 420.0, 0.06), (300.0, 250.0, 0.1)],
                1 => &[(300.0, 330.0, 0.06), (350.0, 270.0, 0.12)],
                2 => &[(370.0, 350.0, 0.05), (310.0, 320.0, 0.06), (340.0, 360.0, 0.06), (300.0, 240.0, 0.1)],
                _ => &[(290.0, 300.0, 0.08), (330.0, 390.0, 0.07), (380.0, 330.0, 0.1)],
            };
            let mut said = Sound { layers: Vec::new() };
            let mut at = 0.0;
            for &(from, to, release) in words {
                said = said.and(at, tone(Wave::Triangle, from, soft(release)).slide(to).volume(0.46));
                at += release + 0.015;
            }
            said
        }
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
        FirePop => {
            let (hiss, ember) = [(2_600.0, 210.0), (1_900.0, 170.0), (3_200.0, 250.0)][take % 3];
            Sound::of(tone(Wave::Noise, hiss, Envelope::blip(0.022)).lowpass(1_500.0).volume(0.34))
                .and(0.0, tone(Wave::Sine, ember, Envelope::blip(0.03)).slide(ember * 0.57).volume(0.08))
        }
    }
}

/// The first note of an ember's chime, in Hz.
const EMBER_NOTE: f32 = 880.0;

/// [`air`] whose pitch goes from `from` to `to`, `volume` loud: a swing.
const fn whoosh(attack: f32, release: f32, from: f32, to: f32, volume: f32) -> SoundSpec {
    air(attack, release).band(from, to).volume(volume)
}

/// A low knock falling from `from` to `to`: the body of a hit.
const fn thump(from: f32, to: f32, release: f32, volume: f32) -> SoundSpec {
    SoundSpec::tone(Wave::Sine, from, soft(release)).slide(to).volume(volume)
}

/// A bowstring let go.
const fn string(from: f32, to: f32, release: f32, volume: f32) -> SoundSpec {
    SoundSpec::tone(Wave::Triangle, from, soft(release)).slide(to).volume(volume)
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

    const RATE: u32 = 22_050;

    #[test]
    fn every_sound_is_short_audible_and_unclipped() {
        for (id, take) in SoundId::ALL.into_iter().flat_map(|id| (0..id.takes()).map(move |take| (id, take)))
        {
            let samples = id.take(take, RATE);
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
            }
        }
    }

    /// How loud a recipe is, in decibels, in each of ten bands of pitch and
    /// four stretches of time, over several draws of its noise.
    fn picture(sound: &Sound, draws: std::ops::Range<u64>) -> Vec<f32> {
        let takes: Vec<Vec<i16>> = draws.map(|draw| render_take(sound, RATE, draw)).collect();
        let stretch = RATE as usize * 60 / 1000;
        let mut out = Vec::new();
        for (from, band) in (0..4).flat_map(|at| (0..10).map(move |band| (at * stretch, band))) {
            let turn = std::f32::consts::TAU * 90.0 * 1.5f32.powi(band) / RATE as f32;
            let mut power = 0.0;
            for samples in &takes {
                let (mut a, mut b) = (0.0, 0.0);
                for (i, &sample) in samples.iter().skip(from).take(stretch).enumerate() {
                    let (sin, cos) = (turn * i as f32).sin_cos();
                    a += sample as f32 / 32_768.0 * cos;
                    b += sample as f32 / 32_768.0 * sin;
                }
                power += (a * a + b * b) / takes.len() as f32;
            }
            out.push(10.0 * (power + 1.0).log10());
        }
        out
    }

    #[test]
    fn the_takes_of_a_blow_are_different_sounds() {
        let apart = |a: &[f32], b: &[f32]| {
            (a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>() / a.len() as f32).sqrt()
        };
        for id in SoundId::ALL.into_iter().filter(|id| id.attack() || id.death()) {
            assert!(id.takes() >= 4, "{id:?}");
            let takes: Vec<Vec<f32>> = (0..id.takes()).map(|take| picture(&sound(id, take), 0..12)).collect();
            for (i, one) in takes.iter().enumerate() {
                let itself = apart(one, &picture(&sound(id, i), 12..24));
                for (j, other) in takes.iter().enumerate().filter(|(j, _)| *j != i) {
                    let far = apart(one, other);
                    assert!(
                        far > 1.15 * itself && far > 1.0,
                        "{id:?} {i} and {j}: {far} dB apart, itself {itself}"
                    );
                }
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
