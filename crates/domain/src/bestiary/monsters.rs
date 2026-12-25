//! The lesser monsters: their kinds, how each moves and fights, and their
//! stats at a difficulty.

use serde::{Deserialize, Serialize};

use super::DifficultyScaling;

/// How a lesser monster moves and fights.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Behavior {
    /// Walks straight at the hero.
    Chase,
    /// Flies over terrain, weaving erratically towards the hero.
    Swoop,
    /// Keeps its distance and throws projectiles.
    Skirmish { preferred_distance: f32, shot_cooldown: f32, shot_damage: f32, shot_speed: f32 },
    /// Pauses to wind up, then lunges in a straight line. A touch while
    /// lunging shoves the hero `knockback` far (world units per second of
    /// impulse) instead of the usual contact shove, if given.
    Lunge {
        windup: f32,
        lunge_speed: f32,
        lunge_time: f32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        knockback: Option<f32>,
    },
    /// Hunts in a pack of `size.0` to `size.1` that arrives together,
    /// circles the hero `circle_distance` away for `circle_time` seconds,
    /// then rushes in all at once at `rush_speed` for `rush_time` seconds,
    /// and falls back to circle again.
    Pack { size: (u32, u32), circle_distance: f32, circle_time: f32, rush_speed: f32, rush_time: f32 },
    /// Dives under the ground and tracks the hero as a moving mound at
    /// `burrow_speed`, out of reach of every blow; once beneath them it
    /// stops for `windup` seconds (the mound trembles), bursts up there,
    /// and fights above ground for `surface_time` seconds before it dives
    /// again.
    Burrow { burrow_speed: f32, windup: f32, surface_time: f32 },
    /// Drifts at the hero for `rest` seconds, then fades out over `fade`
    /// seconds (out of reach of every blow, and harmless), reappears
    /// `distance` from the hero, fades back in over `fade` seconds and
    /// strikes: it darts at where the hero is then at `strike_speed` for
    /// `strike_time` seconds.
    Blink { rest: f32, fade: f32, distance: f32, strike_speed: f32, strike_time: f32 },
}

impl Behavior {
    /// How many of this kind arrive together, at least and at most: only a
    /// pack hunter comes in a group of its own.
    pub fn pack_size(&self) -> Option<(u32, u32)> {
        match *self {
            Behavior::Pack { size, .. } => Some(size),
            _ => None,
        }
    }
}

/// A trail of ice a monster leaves where it goes: a patch `radius` wide
/// every `every` seconds, lasting `seconds`, that chills the hero standing
/// on it (they walk `slow` slower, a share of their speed).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IceTrail {
    pub every: f32,
    pub radius: f32,
    pub seconds: f32,
    pub slow: f32,
}

/// A venomous touch: a monster with one poisons the hero it touches, who
/// then loses `per_second` health a second for `seconds` (a new sting
/// starts the time afresh). Venom wears the hero down but never kills: it
/// stops at 1 health, since its slow drain gives no mercy window.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Venom {
    pub per_second: f32,
    pub seconds: f32,
}

/// A shield borne in front: blows that come from within `arc` degrees of
/// where its bearer faces (either side) are blunted: only `through` of
/// their damage (a share, never less than 1 damage) gets past it. The
/// bearer turns to face the hero at only `turn` degrees a second, so a
/// quick hero can get round it and strike for all of it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shield {
    pub arc: f32,
    pub turn: f32,
    pub through: f32,
}

/// What a monster that splits when it dies breaks into: `into` smaller
/// ones of its kind where it fell, each `size` its size (body and sprite)
/// and with `health` its health (both shares). The splits drop nothing,
/// count as no kill (the one that split was the kill) and never split
/// again.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Split {
    pub into: u32,
    pub size: f32,
    pub health: f32,
}

/// The most a monster may split into when it dies.
pub const MAX_SPLIT: u32 = 4;

/// A monster that blinks away when struck: a blow that lands sets it
/// fading out over `fade` seconds (out of reach of every blow, and
/// harmless), it reappears `distance` further from the hero, fades back
/// in over `fade` seconds, and cannot blink again for `rest` seconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evade {
    pub distance: f32,
    pub fade: f32,
    pub rest: f32,
}

/// A monster that goes off (#598): once within `within` of the hero it
/// stops, and `fuse` seconds later it bursts and is gone, dealing `damage` to
/// the hero and to every other monster within `radius`. Felled sooner, it
/// never does.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Burst {
    pub within: f32,
    pub fuse: f32,
    pub radius: f32,
    pub damage: f32,
    pub knockback: f32,
}

/// A monster whose drum drives the others on (#598): those within `radius`
/// of it move `haste` times as fast. It beats every `every` seconds, which
/// shows how far it carries.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drum {
    pub radius: f32,
    pub haste: f32,
    pub every: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MonsterKind {
    Slime,
    Bat,
    Goblin,
    Wyrmling,
    Boar,
    Drummer,
    // Buzkar's (#191).
    FrostSlime,
    IceBat,
    Yeti,
    SnowWolf,
    IceThrower,
    FrostSprite,
    // Kumsar's (#193).
    Scarab,
    MummyArcher,
    DuneScorpion,
    SandWurm,
    Vulture,
    BurstBeetle,
    // Sazkara's (#194).
    BogToad,
    Leech,
    DrownedKnight,
    Wisp,
    Mosquito,
    Crocodile,
    // Kulzar's (#195).
    MagmaSlime,
    Imp,
    ObsidianGolem,
    AshWraith,
    EmberHound,
    CinderBomb,
}

/// The largest pack a pack hunter (or swarm) may come in.
pub const MAX_PACK: u32 = 12;

/// The most heads a hydra may rise with.
pub const MAX_HEADS: u32 = 7;

/// The most beams a sentinel may sweep at once.
pub const MAX_BEAMS: u32 = 6;
/// Most cracks of lava a brute's slam splits.
pub const MAX_CRACKS: u32 = 8;
/// Most portals a summoner steps between.
pub const MAX_PORTALS: u32 = 6;
/// Most meteors a dragon calls down at once, and most rings of cool stone
/// in its lava floor.
pub const MAX_METEORS: u32 = 8;
pub const MAX_ISLANDS: u32 = 6;

/// Concrete numbers for one monster at a given difficulty.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonsterSpec {
    pub kind: MonsterKind,
    pub max_health: f32,
    /// World units per second.
    pub speed: f32,
    pub contact_damage: f32,
    pub armor: f32,
    pub xp_reward: u32,
    /// Collision radius in world units.
    pub radius: f32,
    pub flies: bool,
    pub behavior: Behavior,
    /// The ice this monster leaves behind, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ice_trail: Option<IceTrail>,
    /// The venom of its touch, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venom: Option<Venom>,
    /// A swarm of this kind arrives together, at least `.0` and at most
    /// `.1` of them, each hunting on its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swarm: Option<(u32, u32)>,
    /// Whether its touch latches on: it clings to the hero, its bite put
    /// away, and drains them by its `venom` until a dash or a blow shakes
    /// it off.
    #[serde(default, skip_serializing_if = "is_false")]
    pub latches: bool,
    /// The shield it bears in front, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shield: Option<Shield>,
    /// What it splits into when it dies, if it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub splits: Option<Split>,
    /// How it blinks away when struck, if it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evades: Option<Evade>,
    /// How it bursts near the hero, if it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bursts: Option<Burst>,
    /// The drum it drives the others on with, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drums: Option<Drum>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl MonsterKind {
    pub const ALL: [MonsterKind; 30] = [
        MonsterKind::Slime,
        MonsterKind::Bat,
        MonsterKind::Goblin,
        MonsterKind::Wyrmling,
        MonsterKind::Boar,
        MonsterKind::Drummer,
        MonsterKind::FrostSlime,
        MonsterKind::IceBat,
        MonsterKind::Yeti,
        MonsterKind::SnowWolf,
        MonsterKind::IceThrower,
        MonsterKind::FrostSprite,
        MonsterKind::Scarab,
        MonsterKind::MummyArcher,
        MonsterKind::DuneScorpion,
        MonsterKind::SandWurm,
        MonsterKind::Vulture,
        MonsterKind::BurstBeetle,
        MonsterKind::BogToad,
        MonsterKind::Leech,
        MonsterKind::DrownedKnight,
        MonsterKind::Wisp,
        MonsterKind::Mosquito,
        MonsterKind::Crocodile,
        MonsterKind::MagmaSlime,
        MonsterKind::Imp,
        MonsterKind::ObsidianGolem,
        MonsterKind::AshWraith,
        MonsterKind::EmberHound,
        MonsterKind::CinderBomb,
    ];
}

impl MonsterSpec {
    /// What one of the monsters it splits into is, if it splits: its kind,
    /// smaller and weaker by the split's shares, with no reward of its own
    /// and no split of its own.
    pub fn split_child(&self) -> Option<MonsterSpec> {
        let split = self.splits?;
        Some(MonsterSpec {
            max_health: (self.max_health * split.health).round().max(1.0),
            radius: self.radius * split.size,
            xp_reward: 0,
            splits: None,
            ..*self
        })
    }

    /// How many of this kind arrive together, at least and at most: a pack
    /// hunter's pack or a swarm. Every other kind comes alone (or in the
    /// director's ordinary packs).
    pub fn group_size(&self) -> Option<(u32, u32)> {
        self.behavior.pack_size().or(self.swarm)
    }

    /// These stats (the ones at difficulty 1.0, the start of a run) at
    /// `difficulty`. Health and damage scale with difficulty; speed only
    /// creeps up so fights stay readable.
    pub fn at(&self, difficulty: f32, scaling: &DifficultyScaling) -> MonsterSpec {
        let d = difficulty.max(1.0);
        let speed_scale = 1.0 + (d - 1.0) * scaling.speed;
        let behavior = match self.behavior {
            Behavior::Skirmish { preferred_distance, shot_cooldown, shot_damage, shot_speed } => {
                Behavior::Skirmish {
                    preferred_distance,
                    shot_cooldown,
                    shot_damage: shot_damage * d,
                    shot_speed,
                }
            }
            other => other,
        };
        let harder = 1.0 + (d - 1.0) * scaling.contact_damage;
        MonsterSpec {
            max_health: (self.max_health * d).round(),
            speed: self.speed * speed_scale,
            contact_damage: (self.contact_damage * harder).round(),
            behavior,
            bursts: self.bursts.map(|burst| Burst { damage: (burst.damage * harder).round(), ..burst }),
            ..*self
        }
    }
}
