//! Boons context: the permanent upgrades offered on level up, how rare they
//! are, how often they can be taken and what they do to the hero.
//!
//! The numbers are data: [`BoonTable`] is read from `assets/data/boons.ron`,
//! which every build embeds. A boon's identity (its name, aspect and whether
//! it carries a curse, which the lexicon describes) stays in code.

use serde::{Deserialize, Serialize};

use crate::ports::RandomSource;
use crate::progression::HeroStats;
use crate::roster::WeaponPattern;
use crate::tuning::{TuningError, check_numbers};

/// How rare a boon is. Rarer boons change how a run plays, not just its
/// numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rarity {
    Common,
    Rare,
    Legendary,
}

/// What part of the hero's craft a boon belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Aspect {
    Blade,
    Vigor,
    Flight,
    Cinder,
    Embers,
}

/// A set of boons, such as those a run has banished: one bit for each, by
/// its place in [`Boon::ALL`]. Small and `Copy`, so run state can hold it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BoonSet(u64);

impl BoonSet {
    pub const EMPTY: Self = Self(0);

    fn bit(boon: Boon) -> u64 {
        let place = Boon::ALL.iter().position(|b| *b == boon).expect("every boon is in Boon::ALL");
        1 << place
    }

    pub fn contains(self, boon: Boon) -> bool {
        self.0 & Self::bit(boon) != 0
    }

    pub fn with(self, boon: Boon) -> Self {
        Self(self.0 | Self::bit(boon))
    }

    pub fn len(self) -> u32 {
        self.0.count_ones()
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// Kuts an offer deals more often than their rarity says: their weight counts
/// `times` as much.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lean {
    pub to: BoonSet,
    pub times: f32,
}

impl Lean {
    pub const NONE: Lean = Lean { to: BoonSet::EMPTY, times: 1.0 };
}

/// A permanent upgrade offered on level up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Boon {
    WhettedEdge,
    WardensVigor,
    Fleetfoot,
    KeenEye,
    EmberHeart,
    Wingbeat,
    Lodestone,
    Scalemail,
    SweepingArc,
    Kindling,
    Fervor,
    Stokedflame,
    EmberWake,
    Thornhide,
    SanguineEdge,
    CrescentWave,
    TwinFlame,
    LastStand,
    MoltenHeart,
    PhoenixFeather,
    EmberTithe,
    Wildfire,
    Hearthkeeper,
    // Run variety: new kut.
    ErliksThirst,
    MercyStroke,
    Smoulder,
    Rimebite,
    EmberHalo,
    TengrisWrath,
    AsenasFury,
    Dragonbane,
    EmberWard,
    Stormcall,
    SecondWind,
    RamsHorn,
    FalconsTalon,
    HeavyHand,
    BloodPact,
    WindbornPact,
    Tailwind,
    DeepRoots,
    EmberHoard,
    KinshipOfWyrms,
    ScorchingBreath,
    UmaysGrace,
    // Weapon evolutions: dealt only by a boss chest, to a hero whose weapon
    // strikes in the evolution's pattern and who holds its paired kut.
    /// The Arc's evolution (with Sweeping Arc).
    Dawnblade,
    /// The Thrust's evolution (with Keen Eye).
    Skypiercer,
    /// The Cone's evolution (with Smoulder).
    InfernoMaw,
    /// The Projectile's evolution (with Falcon's Talon).
    StormVolley,
    /// The Orbit's evolution (with Ember Halo).
    SunWheel,
    /// The Ground's evolution (with Heavy Hand).
    Earthshaker,
    /// The Dash-cut's evolution (with Wingbeat).
    ShadowRend,
    /// The Dragon Whistle's evolution (with Ember Heart).
    ElderBond,
    // More animated kut (#373, #374).
    /// Lightning strikes a monster near the hero every few seconds.
    Thunderhead,
    /// A ring of frost bursts from the hero every few seconds.
    FrostNova,
}

impl Boon {
    pub const ALL: [Boon; 55] = [
        Boon::WhettedEdge,
        Boon::WardensVigor,
        Boon::Fleetfoot,
        Boon::KeenEye,
        Boon::EmberHeart,
        Boon::Wingbeat,
        Boon::Lodestone,
        Boon::Scalemail,
        Boon::SweepingArc,
        Boon::Kindling,
        Boon::Fervor,
        Boon::Stokedflame,
        Boon::EmberWake,
        Boon::Thornhide,
        Boon::SanguineEdge,
        Boon::CrescentWave,
        Boon::TwinFlame,
        Boon::LastStand,
        Boon::MoltenHeart,
        Boon::PhoenixFeather,
        Boon::EmberTithe,
        Boon::Wildfire,
        Boon::Hearthkeeper,
        Boon::ErliksThirst,
        Boon::MercyStroke,
        Boon::Smoulder,
        Boon::Rimebite,
        Boon::EmberHalo,
        Boon::TengrisWrath,
        Boon::AsenasFury,
        Boon::Dragonbane,
        Boon::EmberWard,
        Boon::Stormcall,
        Boon::SecondWind,
        Boon::RamsHorn,
        Boon::FalconsTalon,
        Boon::HeavyHand,
        Boon::BloodPact,
        Boon::WindbornPact,
        Boon::Tailwind,
        Boon::DeepRoots,
        Boon::EmberHoard,
        Boon::KinshipOfWyrms,
        Boon::ScorchingBreath,
        Boon::UmaysGrace,
        Boon::Dawnblade,
        Boon::Skypiercer,
        Boon::InfernoMaw,
        Boon::StormVolley,
        Boon::SunWheel,
        Boon::Earthshaker,
        Boon::ShadowRend,
        Boon::ElderBond,
        Boon::Thunderhead,
        Boon::FrostNova,
    ];

    /// Whether the boon comes at a price (shown with
    /// [`Key::BoonCurse`](crate::lexicon::Key::BoonCurse)).
    pub fn is_cursed(self) -> bool {
        matches!(self, Boon::MoltenHeart | Boon::BloodPact | Boon::WindbornPact)
    }

    pub fn aspect(self) -> Aspect {
        match self {
            Boon::WhettedEdge
            | Boon::KeenEye
            | Boon::SweepingArc
            | Boon::Fervor
            | Boon::SanguineEdge
            | Boon::CrescentWave
            | Boon::MoltenHeart
            | Boon::MercyStroke
            | Boon::Rimebite
            | Boon::Dragonbane
            | Boon::Stormcall
            | Boon::RamsHorn
            | Boon::FalconsTalon
            | Boon::HeavyHand
            | Boon::BloodPact
            | Boon::Dawnblade
            | Boon::Skypiercer
            | Boon::InfernoMaw
            | Boon::StormVolley
            | Boon::SunWheel
            | Boon::Earthshaker
            | Boon::Thunderhead => Aspect::Blade,
            Boon::WardensVigor
            | Boon::Scalemail
            | Boon::Kindling
            | Boon::Thornhide
            | Boon::LastStand
            | Boon::PhoenixFeather
            | Boon::Hearthkeeper
            | Boon::ErliksThirst
            | Boon::EmberWard
            | Boon::SecondWind
            | Boon::DeepRoots
            | Boon::UmaysGrace
            | Boon::FrostNova => Aspect::Vigor,
            Boon::Fleetfoot
            | Boon::Wingbeat
            | Boon::EmberWake
            | Boon::TengrisWrath
            | Boon::AsenasFury
            | Boon::WindbornPact
            | Boon::Tailwind
            | Boon::ShadowRend => Aspect::Flight,
            Boon::EmberHeart
            | Boon::Stokedflame
            | Boon::TwinFlame
            | Boon::Wildfire
            | Boon::Smoulder
            | Boon::KinshipOfWyrms
            | Boon::ScorchingBreath
            | Boon::ElderBond => Aspect::Cinder,
            Boon::Lodestone | Boon::EmberTithe | Boon::EmberHalo | Boon::EmberHoard => Aspect::Embers,
        }
    }
}

/// A stat of the hero that a boon can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stat {
    MaxHealth,
    MoveSpeed,
    Damage,
    CritChance,
    AttackCooldown,
    AttackReach,
    Armor,
    DashCooldown,
    PickupRadius,
    RegenPerSecond,
    CompanionDamage,
    CompanionCooldown,
    CompanionPierce,
    DashTrailDamage,
    Thorns,
    CritHeal,
    WaveEvery,
    LastStand,
    Rebirths,
    XpMultiplier,
    CorpseBurstChance,
    HeartChance,
    HeartHeal,
    // Run variety: new boon stats.
    Lifesteal,
    ExecuteBelow,
    SmoulderDamage,
    ChillOnHit,
    HaloEmbers,
    HaloDamage,
    SkyfallDamage,
    RushHaste,
    BossDamage,
    WardSeconds,
    ArcShare,
    LevelHeal,
    Knockback,
    CritMultiplier,
    // Run variety: synergy powers
    DashBlast,
    CritArc,
    ThornBurst,
    LastLight,
    // More animated kut (#373, #374).
    ThunderDamage,
    FrostNovaDamage,
}

impl Stat {
    pub const ALL: [Stat; 43] = [
        Stat::MaxHealth,
        Stat::MoveSpeed,
        Stat::Damage,
        Stat::CritChance,
        Stat::AttackCooldown,
        Stat::AttackReach,
        Stat::Armor,
        Stat::DashCooldown,
        Stat::PickupRadius,
        Stat::RegenPerSecond,
        Stat::CompanionDamage,
        Stat::CompanionCooldown,
        Stat::CompanionPierce,
        Stat::DashTrailDamage,
        Stat::Thorns,
        Stat::CritHeal,
        Stat::WaveEvery,
        Stat::LastStand,
        Stat::Rebirths,
        Stat::XpMultiplier,
        Stat::CorpseBurstChance,
        Stat::HeartChance,
        Stat::HeartHeal,
        // Run variety: new boon stats.
        Stat::Lifesteal,
        Stat::ExecuteBelow,
        Stat::SmoulderDamage,
        Stat::ChillOnHit,
        Stat::HaloEmbers,
        Stat::HaloDamage,
        Stat::SkyfallDamage,
        Stat::RushHaste,
        Stat::BossDamage,
        Stat::WardSeconds,
        Stat::ArcShare,
        Stat::LevelHeal,
        Stat::Knockback,
        Stat::CritMultiplier,
        // Run variety: synergy powers
        Stat::DashBlast,
        Stat::CritArc,
        Stat::ThornBurst,
        Stat::LastLight,
        Stat::ThunderDamage,
        Stat::FrostNovaDamage,
    ];

    /// Whole-number stats (and the Last Stand switch) only take whole numbers.
    fn is_whole(self) -> bool {
        matches!(
            self,
            Stat::CompanionPierce | Stat::WaveEvery | Stat::LastStand | Stat::Rebirths | Stat::HaloEmbers
        )
    }

    /// Stats that only drive the hero's own blow: a companion weapon (the
    /// Dragon Whistle) strikes nothing, so they do nothing for it.
    pub fn drives_own_blow(self) -> bool {
        matches!(
            self,
            Stat::Damage
                | Stat::CritChance
                | Stat::CritHeal
                | Stat::AttackReach
                | Stat::AttackCooldown
                | Stat::WaveEvery
                // Run variety: new boon stats.
                | Stat::Lifesteal
                | Stat::ExecuteBelow
                | Stat::SmoulderDamage
                | Stat::ChillOnHit
                | Stat::RushHaste
                | Stat::BossDamage
                | Stat::ArcShare
                | Stat::Knockback
                | Stat::CritMultiplier
                // Run variety: synergy powers
                | Stat::CritArc
                | Stat::LastLight
        )
    }

    /// Stats that are a share of a whole (a chance, a multiplier), shown to
    /// the player as percentages: `0.05` reads 5%.
    pub fn is_share(self) -> bool {
        matches!(
            self,
            Stat::CritChance
                | Stat::XpMultiplier
                | Stat::CorpseBurstChance
                | Stat::HeartChance
                // Run variety: new boon stats.
                | Stat::Lifesteal
                | Stat::ExecuteBelow
                | Stat::ChillOnHit
                | Stat::RushHaste
                | Stat::BossDamage
                | Stat::ArcShare
                // Run variety: synergy powers
                | Stat::CritArc
                | Stat::LastLight
        )
    }

    /// This stat's value in `stats`.
    pub fn get(self, stats: &HeroStats) -> f32 {
        match self {
            Stat::MaxHealth => stats.max_health,
            Stat::MoveSpeed => stats.move_speed,
            Stat::Damage => stats.attack.damage,
            Stat::CritChance => stats.attack.crit_chance,
            Stat::AttackCooldown => stats.attack_cooldown,
            Stat::AttackReach => stats.attack_reach,
            Stat::Armor => stats.armor,
            Stat::DashCooldown => stats.dash_cooldown,
            Stat::PickupRadius => stats.pickup_radius,
            Stat::RegenPerSecond => stats.regen_per_second,
            Stat::CompanionDamage => stats.companion_damage,
            Stat::CompanionCooldown => stats.companion_cooldown,
            Stat::CompanionPierce => stats.companion_pierce as f32,
            Stat::DashTrailDamage => stats.dash_trail_damage,
            Stat::Thorns => stats.thorns,
            Stat::CritHeal => stats.crit_heal,
            Stat::WaveEvery => stats.wave_every as f32,
            Stat::LastStand => u8::from(stats.last_stand) as f32,
            Stat::Rebirths => stats.rebirths as f32,
            Stat::XpMultiplier => stats.xp_multiplier,
            Stat::CorpseBurstChance => stats.corpse_burst_chance,
            Stat::HeartChance => stats.heart_chance,
            Stat::HeartHeal => stats.heart_heal,
            // Run variety: new boon stats.
            Stat::Lifesteal => stats.lifesteal,
            Stat::ExecuteBelow => stats.execute_below,
            Stat::SmoulderDamage => stats.smoulder_damage,
            Stat::ChillOnHit => stats.chill_on_hit,
            Stat::HaloEmbers => stats.halo_embers as f32,
            Stat::HaloDamage => stats.halo_damage,
            Stat::SkyfallDamage => stats.skyfall_damage,
            Stat::RushHaste => stats.rush_haste,
            Stat::BossDamage => stats.boss_damage,
            Stat::WardSeconds => stats.ward_seconds,
            Stat::ArcShare => stats.arc_share,
            Stat::LevelHeal => stats.level_heal,
            Stat::Knockback => stats.attack.knockback,
            Stat::CritMultiplier => stats.attack.crit_multiplier,
            // Run variety: synergy powers
            Stat::DashBlast => stats.dash_blast,
            Stat::CritArc => stats.crit_arc,
            Stat::ThornBurst => stats.thorn_burst,
            Stat::LastLight => stats.last_light,
            Stat::ThunderDamage => stats.thunder_damage,
            Stat::FrostNovaDamage => stats.frost_nova_damage,
        }
    }

    pub(crate) fn set(self, stats: &mut HeroStats, value: f32) {
        let whole = value.round().max(0.0) as u32;
        match self {
            Stat::MaxHealth => stats.max_health = value,
            Stat::MoveSpeed => stats.move_speed = value,
            Stat::Damage => stats.attack.damage = value,
            Stat::CritChance => stats.attack.crit_chance = value,
            Stat::AttackCooldown => stats.attack_cooldown = value,
            Stat::AttackReach => stats.attack_reach = value,
            Stat::Armor => stats.armor = value,
            Stat::DashCooldown => stats.dash_cooldown = value,
            Stat::PickupRadius => stats.pickup_radius = value,
            Stat::RegenPerSecond => stats.regen_per_second = value,
            Stat::CompanionDamage => stats.companion_damage = value,
            Stat::CompanionCooldown => stats.companion_cooldown = value,
            Stat::CompanionPierce => stats.companion_pierce = whole,
            Stat::DashTrailDamage => stats.dash_trail_damage = value,
            Stat::Thorns => stats.thorns = value,
            Stat::CritHeal => stats.crit_heal = value,
            Stat::WaveEvery => stats.wave_every = whole,
            Stat::LastStand => stats.last_stand = whole > 0,
            Stat::Rebirths => stats.rebirths = whole,
            Stat::XpMultiplier => stats.xp_multiplier = value,
            Stat::CorpseBurstChance => stats.corpse_burst_chance = value,
            Stat::HeartChance => stats.heart_chance = value,
            Stat::HeartHeal => stats.heart_heal = value,
            // Run variety: new boon stats.
            Stat::Lifesteal => stats.lifesteal = value,
            Stat::ExecuteBelow => stats.execute_below = value,
            Stat::SmoulderDamage => stats.smoulder_damage = value,
            Stat::ChillOnHit => stats.chill_on_hit = value,
            Stat::HaloEmbers => stats.halo_embers = whole,
            Stat::HaloDamage => stats.halo_damage = value,
            Stat::SkyfallDamage => stats.skyfall_damage = value,
            Stat::RushHaste => stats.rush_haste = value,
            Stat::BossDamage => stats.boss_damage = value,
            Stat::WardSeconds => stats.ward_seconds = value,
            Stat::ArcShare => stats.arc_share = value,
            Stat::LevelHeal => stats.level_heal = value,
            Stat::Knockback => stats.attack.knockback = value,
            Stat::CritMultiplier => stats.attack.crit_multiplier = value,
            // Run variety: synergy powers
            Stat::DashBlast => stats.dash_blast = value,
            Stat::CritArc => stats.crit_arc = value,
            Stat::ThornBurst => stats.thorn_burst = value,
            Stat::LastLight => stats.last_light = value,
            Stat::ThunderDamage => stats.thunder_damage = value,
            Stat::FrostNovaDamage => stats.frost_nova_damage = value,
        }
    }
}

/// How an effect changes its stat.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Change {
    Times(f32),
    Plus(f32),
    Set(f32),
}

/// One change to one stat, applied once per stack, then clamped.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Effect {
    pub stat: Stat,
    pub change: Change,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_least: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_most: Option<f32>,
}

impl Effect {
    /// Checks the numbers make sense for the stat; `name` (the boon or item
    /// it belongs to) starts the error.
    pub(crate) fn validate(&self, name: &str) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        let stat = format!("{:?}", self.stat);
        let (kind, value) = match self.change {
            Change::Times(value) => ("Times", value),
            Change::Plus(value) => ("Plus", value),
            Change::Set(value) => ("Set", value),
        };
        let numbers = [Some(value), self.at_least, self.at_most];
        if numbers.iter().flatten().any(|number| !number.is_finite()) {
            return fail(format!("{name}: {stat} numbers must be finite"));
        }
        if kind == "Times" && value <= 0.0 {
            return fail(format!("{name}: {stat} Times must be above 0, got {value}"));
        }
        if let (Some(low), Some(high)) = (self.at_least, self.at_most)
            && low > high
        {
            return fail(format!("{name}: {stat} at_least must not be above at_most"));
        }
        if kind == "Set" && value < 0.0 {
            return fail(format!("{name}: {stat} Set must not be negative, got {value}"));
        }
        let shrinks = matches!(self.change, Change::Plus(v) if v < 0.0)
            || matches!(self.change, Change::Times(v) if v < 1.0);
        if self.stat == Stat::MaxHealth && shrinks && self.at_least.is_none_or(|floor| floor < 1.0) {
            return fail(format!("{name}: lowering MaxHealth needs at_least of 1 or more"));
        }
        if self.stat.is_whole() && numbers.iter().flatten().any(|number| number.fract() != 0.0) {
            return fail(format!("{name}: {stat} only takes whole numbers, got {kind}({value})"));
        }
        Ok(())
    }

    /// Changes `stats` by this effect, then clamps.
    pub(crate) fn apply(&self, stats: &mut HeroStats) {
        let current = self.stat.get(stats);
        let mut value = match self.change {
            Change::Times(factor) => current * factor,
            Change::Plus(amount) => current + amount,
            Change::Set(value) => value,
        };
        if let Some(floor) = self.at_least {
            value = value.max(floor);
        }
        if let Some(ceiling) = self.at_most {
            value = value.min(ceiling);
        }
        self.stat.set(stats, value);
    }
}

/// One boon's numbers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoonSpec {
    pub boon: Boon,
    pub rarity: Rarity,
    /// How many times it can be taken in one run (`None` = without limit).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_stacks: Option<u8>,
    pub effects: Vec<Effect>,
    /// A weapon evolution: never in an ordinary offer, only a boss chest's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evolves: Option<Evolution>,
}

/// What awakens a weapon evolution: a weapon that strikes in `pattern`, and
/// at least one stack of the kut it `needs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evolution {
    pub pattern: WeaponPattern,
    pub needs: Boon,
}

/// A rarity's draw weight at a hero level: `base + per_level * level`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weight {
    pub base: f32,
    pub per_level: f32,
}

/// The relative chance of drawing each rarity.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RarityWeights {
    pub common: Weight,
    pub rare: Weight,
    pub legendary: Weight,
}

impl RarityWeights {
    /// Relative chance of drawing a boon of `rarity` at a hero level.
    pub fn weight(&self, rarity: Rarity, level: u32) -> f32 {
        let weight = match rarity {
            Rarity::Common => self.common,
            Rarity::Rare => self.rare,
            Rarity::Legendary => self.legendary,
        };
        weight.base + level as f32 * weight.per_level
    }
}

/// Every boon's numbers, as read from `assets/data/boons.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoonTable {
    pub rarity_weights: RarityWeights,
    pub boons: Vec<BoonSpec>,
    /// Run variety: the most the newer kut's powers may do.
    pub limits: crate::powers::PowerLimits,
    /// Run variety: how long the newer kut's powers last, how far they
    /// reach and how hard they push (left out, the shipped numbers).
    #[serde(default)]
    pub powers: crate::powers::KutPowers,
}

/// The shipped boons file, embedded in every build.
pub const SHIPPED_BOONS: &str = include_str!("../../../assets/data/boons.ron");

impl Default for BoonTable {
    fn default() -> Self {
        Self::shipped()
    }
}

impl BoonTable {
    /// The boons every build ships with. Its tests make sure they load.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_BOONS).unwrap_or_else(|error| panic!("assets/data/boons.ron: {error}"))
    }

    /// Reads and validates a boons file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let table: BoonTable = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        table.validate()?;
        Ok(table)
    }

    /// Checks every boon is present once and no number is out of range.
    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        let RarityWeights { common, rare, legendary } = self.rarity_weights;
        for (name, weight) in [("common", common), ("rare", rare), ("legendary", legendary)] {
            check_numbers(
                &format!("rarity_weights.{name}"),
                &[("base", weight.base, true), ("per_level", weight.per_level, false)],
            )?;
        }
        self.limits.validate()?;
        self.powers.validate()?;
        for boon in Boon::ALL {
            let count = self.boons.iter().filter(|spec| spec.boon == boon).count();
            if count != 1 {
                return fail(format!("boons: {boon:?} must appear once, found {count}"));
            }
        }
        for spec in &self.boons {
            let name = format!("{:?}", spec.boon);
            if spec.max_stacks == Some(0) {
                return fail(format!("{name}: max_stacks must be at least 1 (or None for no limit)"));
            }
            if spec.effects.is_empty() {
                return fail(format!("{name}: needs at least one effect"));
            }
            for effect in &spec.effects {
                effect.validate(&name)?;
            }
            if let Some(evolution) = spec.evolves {
                if spec.max_stacks != Some(1) || spec.rarity != Rarity::Legendary {
                    return fail(format!("{name}: an evolution is Legendary with max_stacks: Some(1)"));
                }
                if self.spec(evolution.needs).evolves.is_some() {
                    return fail(format!("{name}: an evolution needs an ordinary kut"));
                }
                let twins = self
                    .boons
                    .iter()
                    .filter(|other| other.evolves.is_some_and(|e| e.pattern == evolution.pattern));
                if twins.count() != 1 {
                    return fail(format!("{name}: {:?} has more than one evolution", evolution.pattern));
                }
            }
        }
        Ok(())
    }

    /// `boon`'s numbers.
    pub fn spec(&self, boon: Boon) -> &BoonSpec {
        self.boons.iter().find(|spec| spec.boon == boon).expect("validated: every boon")
    }

    pub fn rarity(&self, boon: Boon) -> Rarity {
        self.spec(boon).rarity
    }

    /// Whether `boon` is a weapon evolution, which only a boss chest deals.
    pub fn is_evolution(&self, boon: Boon) -> bool {
        self.spec(boon).evolves.is_some()
    }

    /// Whether an ordinary offer may deal `boon` to a hero with `stats`
    /// whose weapon strikes in `pattern`.
    pub fn dealt(&self, boon: Boon, stats: &HeroStats, pattern: WeaponPattern) -> bool {
        !self.is_evolution(boon) && stats.can_take(boon, self) && self.helps(boon, pattern)
    }

    /// The evolution awake for a hero with `stats` whose weapon strikes in
    /// `pattern`: its pattern's, once the hero holds the kut it needs and
    /// has not taken it yet.
    pub fn evolution(&self, stats: &HeroStats, pattern: WeaponPattern) -> Option<Boon> {
        self.boons.iter().find_map(|spec| {
            let evolution = spec.evolves?;
            (evolution.pattern == pattern
                && stats.stacks(evolution.needs) > 0
                && stats.can_take(spec.boon, self))
            .then_some(spec.boon)
        })
    }

    /// How many times `boon` can be taken in one run (`None` = without limit).
    pub fn max_stacks(&self, boon: Boon) -> Option<u8> {
        self.spec(boon).max_stacks
    }

    /// Changes the hero's stats by one stack of `boon`. Called by
    /// [`HeroStats::apply`], which also counts the stack.
    pub(crate) fn bless(&self, boon: Boon, stats: &mut HeroStats) {
        for effect in &self.spec(boon).effects {
            effect.apply(stats);
        }
    }

    /// Whether `boon` does anything for a hero whose weapon strikes in
    /// `pattern`: with a companion weapon (the Dragon Whistle), a boon all
    /// of whose effects only drive the hero's own blow does nothing.
    pub fn helps(&self, boon: Boon, pattern: WeaponPattern) -> bool {
        if let Some(evolution) = self.spec(boon).evolves {
            // An evolution is its own pattern's alone.
            return evolution.pattern == pattern;
        }
        pattern != WeaponPattern::Companion
            || self.spec(boon).effects.iter().any(|effect| !effect.stat.drives_own_blow())
    }

    /// Draws up to `count` distinct boons the hero can still take and that
    /// help her weapon, which strikes in `pattern`, weighted by rarity at the
    /// hero's `level`.
    pub fn offer(
        &self,
        count: usize,
        stats: &HeroStats,
        pattern: WeaponPattern,
        level: u32,
        rng: &mut dyn RandomSource,
    ) -> Vec<Boon> {
        self.offer_excluding(count, stats, pattern, level, BoonSet::EMPTY, Lean::NONE, rng)
    }

    /// Like [`Self::offer`], never dealing a boon in `excluded` (the run's
    /// banished boons, and the cards already on the table) and leaning to
    /// some. With nothing excluded or leant to it draws exactly as `offer`
    /// does.
    #[allow(clippy::too_many_arguments)]
    pub fn offer_excluding(
        &self,
        count: usize,
        stats: &HeroStats,
        pattern: WeaponPattern,
        level: u32,
        excluded: BoonSet,
        lean: Lean,
        rng: &mut dyn RandomSource,
    ) -> Vec<Boon> {
        let weight = |boon: &Boon| {
            let times = if lean.to.contains(*boon) { lean.times } else { 1.0 };
            self.rarity_weights.weight(self.rarity(*boon), level) * times
        };
        let mut pool: Vec<Boon> = Boon::ALL
            .into_iter()
            .filter(|boon| !excluded.contains(*boon) && self.dealt(*boon, stats, pattern))
            .collect();
        let mut offer = Vec::with_capacity(count);
        while offer.len() < count && !pool.is_empty() {
            let total: f32 = pool.iter().map(weight).sum();
            let mut roll = rng.range(0.0, total);
            let mut picked = pool.len() - 1;
            for (index, boon) in pool.iter().enumerate() {
                let weight = weight(boon);
                if roll < weight {
                    picked = index;
                    break;
                }
                roll -= weight;
            }
            offer.push(pool.swap_remove(picked));
        }
        offer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::TestRng;

    /// A banished boon is never dealt again, and with nothing excluded
    /// the draw is the plain offer's, card for card.
    #[test]
    fn an_excluded_boon_is_never_dealt() {
        assert!(Boon::ALL.len() <= 64, "a BoonSet holds at most 64 boons");
        let table = BoonTable::shipped();
        let stats = HeroStats::default();
        let plain = table.offer(3, &stats, WeaponPattern::Arc, 5, &mut TestRng(9));
        let same = table.offer_excluding(
            3,
            &stats,
            WeaponPattern::Arc,
            5,
            BoonSet::EMPTY,
            Lean::NONE,
            &mut TestRng(9),
        );
        assert_eq!(plain, same);
        let banished = BoonSet::EMPTY.with(plain[0]).with(plain[1]);
        assert_eq!(banished.len(), 2);
        for seed in 0..200 {
            let offer = table.offer_excluding(
                3,
                &stats,
                WeaponPattern::Arc,
                5,
                banished,
                Lean::NONE,
                &mut TestRng(seed),
            );
            assert!(offer.iter().all(|boon| !banished.contains(*boon)), "seed {seed}: {offer:?}");
        }
    }

    fn offer_boons(count: usize, stats: &HeroStats, level: u32, rng: &mut TestRng) -> Vec<Boon> {
        BoonTable::shipped().offer(count, stats, WeaponPattern::Arc, level, rng)
    }

    #[test]
    fn offers_are_distinct() {
        let (stats, mut rng) = (HeroStats::default(), TestRng(42));
        for _ in 0..50 {
            let offer = offer_boons(3, &stats, 5, &mut rng);
            assert_eq!(offer.len(), 3);
            assert!(offer[0] != offer[1] && offer[1] != offer[2] && offer[0] != offer[2]);
        }
        let ordinary = Boon::ALL.into_iter().filter(|boon| !BoonTable::shipped().is_evolution(*boon)).count();
        assert_eq!(offer_boons(99, &stats, 5, &mut rng).len(), ordinary, "never an evolution");
    }

    /// Run variety: every boon that quickens the swing keeps to the same
    /// floor Asena's Fury does, and the rush's own stat is capped.
    #[test]
    fn the_swing_floor_is_one_floor() {
        let boons = BoonTable::shipped();
        let floor = boons.limits.attack_cooldown_floor;
        let quickening = boons.boons.iter().flat_map(|spec| &spec.effects).filter(|effect| {
            effect.stat == Stat::AttackCooldown && matches!(effect.change, Change::Times(x) if x < 1.0)
        });
        for effect in quickening {
            assert_eq!(effect.at_least, Some(floor), "{effect:?}");
        }
        let rush = &boons.spec(Boon::AsenasFury).effects[0];
        assert_eq!(rush.stat, Stat::RushHaste);
        assert!(rush.at_most.is_some());
    }

    #[test]
    fn every_boon_changes_the_hero() {
        for boon in Boon::ALL {
            // `bless` skips the stack counter, so any difference is the effect.
            let mut blessed = HeroStats::default();
            BoonTable::shipped().bless(boon, &mut blessed);
            assert_ne!(blessed, HeroStats::default(), "{boon:?} had no effect");
        }
    }

    /// The Dragon Whistle strikes nothing, so it is never offered the boons
    /// that only help the hero's own blow; every other weapon's offers draw
    /// from the whole pool, the same draws as ever.
    #[test]
    fn a_dragon_whistle_is_never_offered_boons_for_a_blow_it_never_strikes() {
        let boons = BoonTable::shipped();
        let useless = [
            Boon::WhettedEdge,
            Boon::KeenEye,
            Boon::SanguineEdge,
            Boon::SweepingArc,
            Boon::Fervor,
            Boon::CrescentWave,
            // Run variety: new kut that only answer the hero's own blow.
            Boon::ErliksThirst,
            Boon::MercyStroke,
            Boon::Smoulder,
            Boon::Rimebite,
            Boon::AsenasFury,
            Boon::Dragonbane,
            Boon::Stormcall,
            Boon::RamsHorn,
            Boon::FalconsTalon,
            Boon::HeavyHand,
            Boon::BloodPact,
        ];
        for boon in Boon::ALL.into_iter().filter(|boon| !boons.is_evolution(*boon)) {
            assert_eq!(boons.helps(boon, WeaponPattern::Companion), !useless.contains(&boon), "{boon:?}");
        }
        assert!(boons.helps(Boon::ElderBond, WeaponPattern::Companion));
        assert!(!boons.helps(Boon::Dawnblade, WeaponPattern::Companion));
        // Molten Heart also strengthens the dragon, so it stays.
        assert!(boons.helps(Boon::MoltenHeart, WeaponPattern::Companion));
        let stats = HeroStats::default();
        let mut rng = TestRng(5);
        let mut seen = Vec::new();
        for level in 1..=20 {
            for _ in 0..100 {
                let offer = boons.offer(3, &stats, WeaponPattern::Companion, level, &mut rng);
                assert_eq!(offer.len(), 3);
                assert!(offer.iter().all(|boon| !useless.contains(boon)), "{offer:?}");
                seen.extend(offer);
            }
        }
        assert!(seen.contains(&Boon::EmberHeart) && seen.contains(&Boon::Stokedflame));

        // Every other pattern keeps the pool, draw for draw.
        let patterns = [
            WeaponPattern::Arc,
            WeaponPattern::Thrust,
            WeaponPattern::Cone,
            WeaponPattern::Projectile,
            WeaponPattern::Orbit,
            WeaponPattern::Ground,
            WeaponPattern::DashCut,
        ];
        for pattern in patterns {
            let ordinary = Boon::ALL.into_iter().filter(|boon| !boons.is_evolution(*boon));
            assert!(ordinary.into_iter().all(|boon| boons.helps(boon, pattern)), "{pattern:?}");
            let (mut a, mut b) = (TestRng(31), TestRng(31));
            for level in 1..=20 {
                assert_eq!(
                    boons.offer(3, &stats, pattern, level, &mut a),
                    boons.offer(3, &stats, WeaponPattern::Arc, level, &mut b)
                );
            }
        }
    }

    #[test]
    fn capped_boons_stop_being_offered() {
        let mut stats = HeroStats::default();
        let mut rng = TestRng(9);
        stats.apply(Boon::PhoenixFeather, &BoonTable::shipped());
        assert!(!stats.can_take(Boon::PhoenixFeather, &BoonTable::shipped()));
        for _ in 0..200 {
            assert!(!offer_boons(3, &stats, 20, &mut rng).contains(&Boon::PhoenixFeather));
        }
        stats.apply(Boon::Thornhide, &BoonTable::shipped());
        stats.apply(Boon::Thornhide, &BoonTable::shipped());
        assert!(stats.can_take(Boon::Thornhide, &BoonTable::shipped()));
        stats.apply(Boon::Thornhide, &BoonTable::shipped());
        assert!(!stats.can_take(Boon::Thornhide, &BoonTable::shipped()));
        assert_eq!(stats.stacks(Boon::Thornhide), 3);
    }

    #[test]
    fn legendaries_are_rare_early_and_commoner_late() {
        let (stats, boons) = (HeroStats::default(), BoonTable::shipped());
        let count = |level, rng: &mut TestRng| {
            (0..2000)
                .flat_map(|_| boons.offer(3, &stats, WeaponPattern::Arc, level, rng))
                .filter(|boon| boons.rarity(*boon) == Rarity::Legendary)
                .count()
        };
        let mut rng = TestRng(77);
        let (early, late) = (count(1, &mut rng), count(15, &mut rng));
        assert!(early > 0, "legendaries must be possible from the start");
        assert!(late > early * 2, "early {early}, late {late}");
    }

    #[test]
    fn molten_heart_costs_health_but_never_all_of_it() {
        let mut stats = HeroStats::default();
        stats.apply(Boon::MoltenHeart, &BoonTable::shipped());
        assert_eq!(stats.max_health, 70.0);
        assert!(stats.attack.damage > HeroStats::default().attack.damage);
        assert!(Boon::MoltenHeart.is_cursed());
        let mut frail = HeroStats::default();
        frail.max_health = 40.0;
        BoonTable::shipped().bless(Boon::MoltenHeart, &mut frail);
        assert_eq!(frail.max_health, 30.0);
    }

    /// Run variety: the two new pacts give much and take something back.
    #[test]
    fn the_pacts_carry_their_price() {
        let (base, boons) = (HeroStats::default(), BoonTable::shipped());
        let mut blood = base;
        blood.apply(Boon::BloodPact, &boons);
        assert!(blood.attack_cooldown < base.attack_cooldown && blood.lifesteal > 0.0);
        assert!(blood.attack.damage < base.attack.damage);
        let mut wind = base;
        wind.apply(Boon::WindbornPact, &boons);
        assert!(wind.move_speed > base.move_speed && wind.dash_cooldown < base.dash_cooldown);
        assert!((wind.max_health - base.max_health * 0.8).abs() < 1e-3);
        assert!(Boon::BloodPact.is_cursed() && Boon::WindbornPact.is_cursed());
    }

    /// Run variety: Ram's Horn and Falcon's Talon change the hero's own blow,
    /// which every strike is built from, and that blow is marked as theirs.
    #[test]
    fn the_blow_itself_carries_the_new_kut() {
        let (base, boons) = (HeroStats::default(), BoonTable::shipped());
        assert!(base.sword_attack(1.0).hero_blow);
        let mut stats = base;
        stats.apply(Boon::RamsHorn, &boons);
        stats.apply(Boon::FalconsTalon, &boons);
        let blow = stats.sword_attack(1.0);
        assert!((blow.knockback - base.attack.knockback * 1.5).abs() < 1e-3);
        assert!((blow.crit_multiplier - base.attack.crit_multiplier * 1.25).abs() < 1e-3);
    }

    #[test]
    fn the_shipped_boons_load_and_read_back() {
        let boons = BoonTable::shipped();
        assert_eq!(boons.boons.len(), Boon::ALL.len());
        let text = ron::ser::to_string_pretty(&boons, Default::default()).unwrap();
        assert_eq!(BoonTable::from_ron(&text), Ok(boons));
    }

    #[test]
    fn effects_stack_and_clamp() {
        let boons = BoonTable::shipped();
        let mut stats = HeroStats::default();
        for _ in 0..10 {
            boons.bless(Boon::Wingbeat, &mut stats);
            boons.bless(Boon::KeenEye, &mut stats);
            boons.bless(Boon::TwinFlame, &mut stats);
        }
        assert_eq!(stats.dash_cooldown, 0.3);
        assert_eq!(stats.attack.crit_chance, 1.0);
        assert_eq!(stats.companion_pierce, 10);
        boons.bless(Boon::CrescentWave, &mut stats);
        boons.bless(Boon::LastStand, &mut stats);
        assert_eq!((stats.wave_every, stats.last_stand), (3, true));
        let mut hearth = HeroStats::default();
        boons.bless(Boon::Hearthkeeper, &mut hearth);
        assert_eq!((hearth.heart_chance, hearth.heart_heal), (0.06 + 0.04, 30.0));
    }

    #[test]
    fn rarities_and_caps_come_from_the_table() {
        let boons = BoonTable::shipped();
        assert_eq!(boons.rarity(Boon::CrescentWave), Rarity::Legendary);
        assert_eq!(boons.rarity(Boon::Kindling), Rarity::Rare);
        assert_eq!(boons.rarity(Boon::WhettedEdge), Rarity::Common);
        assert_eq!(boons.max_stacks(Boon::Fervor), Some(5));
        assert_eq!(boons.max_stacks(Boon::WhettedEdge), None);
        assert_eq!(boons.rarity_weights.weight(Rarity::Legendary, 10), 14.0);
        assert_eq!(boons.rarity_weights.weight(Rarity::Common, 10), 60.0);
    }

    fn spec_of(table: &mut BoonTable, boon: Boon) -> &mut BoonSpec {
        table.boons.iter_mut().find(|spec| spec.boon == boon).unwrap()
    }

    fn refused(edit: impl FnOnce(&mut BoonTable)) -> String {
        let mut boons = BoonTable::shipped();
        edit(&mut boons);
        let text = ron::ser::to_string(&boons).unwrap();
        BoonTable::from_ron(&text).expect_err("should be refused").0
    }

    #[test]
    fn malformed_files_are_refused_with_a_clear_error() {
        assert!(BoonTable::from_ron("not ron at all").is_err());
        let typo = SHIPPED_BOONS.replacen("max_stacks", "max_stack", 1);
        assert!(BoonTable::from_ron(&typo).unwrap_err().0.contains("max_stack"));

        assert_eq!(
            refused(|b| b.boons.retain(|spec| spec.boon != Boon::Fervor)),
            "boons: Fervor must appear once, found 0"
        );
        assert_eq!(
            refused(|b| {
                let copy = b.boons[0].clone();
                b.boons.push(copy);
            }),
            "boons: WhettedEdge must appear once, found 2"
        );
        assert!(refused(|b| b.rarity_weights.rare.base = 0.0).starts_with("rarity_weights.rare: base"));
        assert!(refused(|b| b.boons[0].max_stacks = Some(0)).starts_with("WhettedEdge: max_stacks"));
        assert!(refused(|b| b.boons[0].effects.clear()).starts_with("WhettedEdge: needs at least one"));
        assert_eq!(
            refused(|b| b.boons[0].effects[0].change = Change::Times(0.0)),
            "WhettedEdge: Damage Times must be above 0, got 0"
        );
        assert!(refused(|b| b.boons[0].effects[0].at_most = Some(f32::NAN)).contains("finite"));
        assert!(
            refused(|b| {
                b.boons[0].effects[0].at_least = Some(5.0);
                b.boons[0].effects[0].at_most = Some(1.0);
            })
            .contains("at_least must not be above at_most")
        );
        assert_eq!(
            refused(|b| spec_of(b, Boon::TwinFlame).effects[0].change = Change::Plus(0.5)),
            "TwinFlame: CompanionPierce only takes whole numbers, got Plus(0.5)"
        );
        assert!(
            refused(|b| spec_of(b, Boon::TwinFlame).effects[0].change = Change::Set(-1.0))
                .contains("must not be negative")
        );
        assert_eq!(
            refused(|b| spec_of(b, Boon::MoltenHeart).effects[2].at_least = None),
            "MoltenHeart: lowering MaxHealth needs at_least of 1 or more"
        );
    }

    #[test]
    fn each_pattern_has_one_evolution_that_needs_its_kut() {
        let boons = BoonTable::shipped();
        let patterns = [
            WeaponPattern::Arc,
            WeaponPattern::Thrust,
            WeaponPattern::Cone,
            WeaponPattern::Projectile,
            WeaponPattern::Orbit,
            WeaponPattern::Ground,
            WeaponPattern::DashCut,
            WeaponPattern::Companion,
        ];
        for pattern in patterns {
            let mut stats = HeroStats::default();
            assert_eq!(boons.evolution(&stats, pattern), None, "{pattern:?} needs its kut first");
            let spec = boons.boons.iter().find(|spec| spec.evolves.is_some_and(|e| e.pattern == pattern));
            let spec = spec.unwrap_or_else(|| panic!("{pattern:?} has no evolution"));
            stats.apply(spec.evolves.unwrap().needs, &boons);
            assert_eq!(boons.evolution(&stats, pattern), Some(spec.boon));
            assert!(boons.helps(spec.boon, pattern) && !boons.dealt(spec.boon, &stats, pattern));
            stats.apply(spec.boon, &boons);
            assert_eq!(boons.evolution(&stats, pattern), None, "an evolution awakens once");
        }
    }

    #[test]
    fn an_evolution_must_be_a_single_legendary() {
        let text = SHIPPED_BOONS.replace(
            "boon: Dawnblade,\n            rarity: Legendary,",
            "boon: Dawnblade,\n            rarity: Rare,",
        );
        assert_ne!(text, SHIPPED_BOONS);
        assert!(BoonTable::from_ron(&text).is_err());
    }
}
