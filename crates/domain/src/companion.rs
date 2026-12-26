//! Companion context: the bonded dragon that grows with the hero, and the
//! roster of dragon friends to pick from.
//!
//! What a dragon *is* (its element, its breath and its bond perk) stays in
//! code. How its breath flies is data: [`Companions`] is read from
//! `assets/data/dragons.ron`, which every build embeds. A dragon is
//! playable once the file lists it; [`Companions::resolve`] turns any pick
//! into a playable one.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::profile::{DragonId, HeroId};
use crate::tuning::{TuningError, check_numbers};

/// What a dragon is made of: its look and the flavour of its breath.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Element {
    Fire,
    Frost,
    Storm,
    Earth,
    Shadow,
    Radiant,
}

/// What a dragon's volleys do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Breath {
    /// Fire bolts (Cinder's).
    FireBolts,
    /// Shards that slow what they hit.
    FrostShards,
    /// Lightning that chains on to more enemies.
    ChainLightning,
    /// Slow spore lobs that leave a healing patch for the hero.
    SporeLobs,
    /// Bolts that lay a stacking curse: the cursed take more damage.
    CurseBolts,
    /// A beam that sweeps an arc.
    SweepingBeam,
}

/// What being bonded to a dragon gives the hero, all run long.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BondPerk {
    /// Nothing beyond the dragon itself (Cinder).
    None,
    /// The hero takes less contact damage.
    ContactWard,
    /// The hero moves faster.
    Swiftness,
    /// The hero slowly regains health.
    Regrowth,
    /// Slain enemies sometimes drop double embers.
    DoubleEmbers,
    /// The run's one revive is free and automatic.
    FreeRevive,
}

impl DragonId {
    pub fn element(self) -> Element {
        match self {
            DragonId::Cinder => Element::Fire,
            DragonId::Rime => Element::Frost,
            DragonId::Volta => Element::Storm,
            DragonId::Mossback => Element::Earth,
            DragonId::Umbra => Element::Shadow,
            DragonId::Aurelion => Element::Radiant,
        }
    }

    pub fn breath(self) -> Breath {
        match self {
            DragonId::Cinder => Breath::FireBolts,
            DragonId::Rime => Breath::FrostShards,
            DragonId::Volta => Breath::ChainLightning,
            DragonId::Mossback => Breath::SporeLobs,
            DragonId::Umbra => Breath::CurseBolts,
            DragonId::Aurelion => Breath::SweepingBeam,
        }
    }

    pub fn bond_perk(self) -> BondPerk {
        match self {
            DragonId::Cinder => BondPerk::None,
            DragonId::Rime => BondPerk::ContactWard,
            DragonId::Volta => BondPerk::Swiftness,
            DragonId::Mossback => BondPerk::Regrowth,
            DragonId::Umbra => BondPerk::DoubleEmbers,
            DragonId::Aurelion => BondPerk::FreeRevive,
        }
    }

    /// Gold to unlock the dragon; Cinder comes free. Placeholder prices from
    /// the roster design until the economy (#64) tunes them.
    pub fn price(self) -> u64 {
        match self {
            DragonId::Cinder => 0,
            DragonId::Rime => 1_500,
            DragonId::Volta | DragonId::Mossback => 2_500,
            DragonId::Umbra => 4_000,
            DragonId::Aurelion => 10_000,
        }
    }
}

/// How a dragon's breath flies, as read from `assets/data/dragons.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompanionSpec {
    /// World units per second.
    pub bolt_speed: f32,
    pub knockback: f32,
    pub bolt_radius: f32,
    /// Seconds a bolt flies.
    pub bolt_lifetime: f32,
    /// Angle between neighbouring bolts of one volley, in radians.
    pub spread: f32,
    /// How many foes a bolt burns through before it stops (Cinder's, #621),
    /// besides what the hero's kuts add.
    #[serde(default)]
    pub pierce: u32,
    /// How a frost breath slows what it hits (Rime's); none for the others.
    #[serde(default)]
    pub chill: Option<Chill>,
    /// The share of every touch's damage the bond takes off the hero
    /// (Rime's [`BondPerk::ContactWard`]), `0.0..1.0`.
    #[serde(default)]
    pub contact_ward: f32,
    /// How a storm breath leaps on from what it hits (Volta's); none for
    /// the others.
    #[serde(default)]
    pub chain: Option<Chain>,
    /// How much faster the bond has the hero walk (Volta's
    /// [`BondPerk::Swiftness`]), as a share of their speed.
    #[serde(default)]
    pub swiftness: f32,
    /// What an earth breath's spores leave where they land (Mossback's);
    /// none for the others.
    #[serde(default)]
    pub bloom: Option<Bloom>,
    /// Health a second the bond restores to the hero (Mossback's
    /// [`BondPerk::Regrowth`]), on top of any regeneration of their own.
    #[serde(default)]
    pub regrowth: f32,
    /// How a shadow breath curses what it hits (Umbra's); none for the
    /// others.
    #[serde(default)]
    pub curse: Option<Curse>,
    /// The chance, `0.0..=1.0`, that a slain monster drops its embers twice
    /// (Umbra's [`BondPerk::DoubleEmbers`]).
    #[serde(default)]
    pub double_embers: f32,
    /// How a radiant breath sweeps (Aurelion's beam, in place of bolts);
    /// none for the others.
    #[serde(default)]
    pub beam: Option<Beam>,
    /// The share of health the bond's free revive restores, once a run,
    /// when a blow would slay the hero (Aurelion's [`BondPerk::FreeRevive`]);
    /// `0.0` for none.
    #[serde(default)]
    pub free_revive: f32,
}

/// A breath that sweeps: in place of bolts the dragon breathes a beam
/// `reach` world units long and `width` wide, which turns through `arc`
/// radians (per bolt of the volley, so it widens as the dragon grows) in
/// `seconds` (likewise), centred on its target. It strikes each foe it
/// touches once per sweep.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beam {
    pub reach: f32,
    pub width: f32,
    pub arc: f32,
    pub seconds: f32,
}

/// A breath that curses: every hit lays one more stack on what it hits, up
/// to `stacks`, and each stack makes it take `per_stack` more damage (a
/// share of every blow). The curse lifts `seconds` after the last hit.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Curse {
    pub per_stack: f32,
    pub stacks: u32,
    pub seconds: f32,
}

/// A breath that blooms: where a spore lands (on a foe, or at the end of
/// its flight) a patch of moss grows `radius` world units wide for
/// `seconds`. While the hero stands in one, they heal `heal` health a
/// second (patches that overlap don't add up).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bloom {
    pub radius: f32,
    pub seconds: f32,
    pub heal: f32,
}

/// A breath that leaps: after a hit it strikes the nearest foe not yet
/// struck within `range` world units of the last one, up to `leaps` times,
/// with the same blow.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chain {
    pub leaps: u32,
    pub range: f32,
}

/// A breath that slows: what it hits moves `slow` slower (a share of its
/// speed, `0.0..1.0`) for `seconds`. A new hit starts it afresh.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chill {
    pub slow: f32,
    pub seconds: f32,
}

/// Every playable dragon friend, as read from `assets/data/dragons.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Companions {
    pub dragons: BTreeMap<DragonId, CompanionSpec>,
    /// How every dragon friend flies at the hero's side (left out, the
    /// shipped numbers).
    #[serde(default)]
    pub flight: Flight,
    /// How every dragon friend grows with the hero's level (left out, the
    /// shipped numbers).
    #[serde(default)]
    pub growth: Growth,
    /// How little a breath does to a boss the hero is not fighting (left
    /// out: as much as ever).
    #[serde(default)]
    pub alone: Alone,
}

/// A dragon friend is a partner: to a boss its breath does only the share
/// `bosses` of its damage, unless the hero has struck a boss themselves within
/// the last `together` seconds. A companion weapon (the Dragon Whistle), whose
/// blows are the dragon's, always counts as fighting together.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alone {
    pub bosses: f32,
    pub together: f32,
}

impl Default for Alone {
    fn default() -> Self {
        Self { bosses: 1.0, together: 0.0 }
    }
}

/// How a dragon friend flies at the hero's side, the same for every
/// dragon. It starts at `spawn_offset` from the hero's spawn point. It
/// rests `side_distance` behind the hero's back and `side_height` up,
/// flying a figure-eight `wander` wide (x, y) round that point at
/// `wander_speed` (radians a second; y at twice the rate), drawn there by a
/// spring of `spring_stiffness` damped by `spring_damping`. It hovers
/// `hover_height` above that ground point, rising and falling by
/// `hover_bob` at `hover_bob_speed` (radians a second). Its breath leaves
/// from where it hovers, so all of these change where its bolts start and
/// what it sees.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flight {
    #[serde(default = "Flight::default_spawn_offset")]
    pub spawn_offset: (f32, f32),
    #[serde(default = "Flight::default_side_distance")]
    pub side_distance: f32,
    #[serde(default = "Flight::default_side_height")]
    pub side_height: f32,
    #[serde(default = "Flight::default_wander")]
    pub wander: (f32, f32),
    #[serde(default = "Flight::default_wander_speed")]
    pub wander_speed: f32,
    #[serde(default = "Flight::default_spring_stiffness")]
    pub spring_stiffness: f32,
    #[serde(default = "Flight::default_spring_damping")]
    pub spring_damping: f32,
    #[serde(default = "Flight::default_hover_height")]
    pub hover_height: f32,
    #[serde(default = "Flight::default_hover_bob")]
    pub hover_bob: f32,
    #[serde(default = "Flight::default_hover_bob_speed")]
    pub hover_bob_speed: f32,
}

impl Flight {
    fn default_spawn_offset() -> (f32, f32) {
        (-14.0, 6.0)
    }
    fn default_side_distance() -> f32 {
        16.0
    }
    fn default_side_height() -> f32 {
        5.0
    }
    fn default_wander() -> (f32, f32) {
        (7.0, 3.0)
    }
    fn default_wander_speed() -> f32 {
        1.3
    }
    fn default_spring_stiffness() -> f32 {
        42.0
    }
    fn default_spring_damping() -> f32 {
        8.5
    }
    fn default_hover_height() -> f32 {
        11.0
    }
    fn default_hover_bob() -> f32 {
        1.5
    }
    fn default_hover_bob_speed() -> f32 {
        3.1
    }
}

impl Default for Flight {
    fn default() -> Self {
        Self {
            spawn_offset: Self::default_spawn_offset(),
            side_distance: Self::default_side_distance(),
            side_height: Self::default_side_height(),
            wander: Self::default_wander(),
            wander_speed: Self::default_wander_speed(),
            spring_stiffness: Self::default_spring_stiffness(),
            spring_damping: Self::default_spring_damping(),
            hover_height: Self::default_hover_height(),
            hover_bob: Self::default_hover_bob(),
            hover_bob_speed: Self::default_hover_bob_speed(),
        }
    }
}

/// How a dragon friend grows with the hero's level, the same for every
/// dragon: a Hatchling until `fledgling_level`, a Fledgling until
/// `drake_level`, then a Drake (the Wyrmcaller's a stage ahead, see
/// [`Growth::stage_for`]). Each stage, in that order, breathes `bolts` a
/// volley (or sweeps that much wider), strikes with `damage` times the
/// hero's `companion_damage` and sees `sight` world units.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growth {
    #[serde(default = "Growth::default_fledgling_level")]
    pub fledgling_level: u32,
    #[serde(default = "Growth::default_drake_level")]
    pub drake_level: u32,
    #[serde(default = "Growth::default_bolts")]
    pub bolts: (u32, u32, u32),
    #[serde(default = "Growth::default_damage")]
    pub damage: (f32, f32, f32),
    #[serde(default = "Growth::default_sight")]
    pub sight: (f32, f32, f32),
}

/// The most bolts a dragon may breathe in one volley.
pub const MAX_BOLTS: u32 = 16;

impl Growth {
    fn default_fledgling_level() -> u32 {
        4
    }
    fn default_drake_level() -> u32 {
        8
    }
    fn default_bolts() -> (u32, u32, u32) {
        (1, 2, 3)
    }
    fn default_damage() -> (f32, f32, f32) {
        (1.0, 1.3, 1.7)
    }
    fn default_sight() -> (f32, f32, f32) {
        (90.0, 110.0, 130.0)
    }

    /// The stage a dragon is at when the hero is at `level`.
    pub fn stage(&self, level: u32) -> GrowthStage {
        if level >= self.drake_level {
            GrowthStage::Drake
        } else if level >= self.fledgling_level {
            GrowthStage::Fledgling
        } else {
            GrowthStage::Hatchling
        }
    }

    /// The stage of `hero`'s dragon at `level`: the Wyrmcaller's dragon is
    /// one stage ahead of everyone else's (a Drake stays a Drake).
    pub fn stage_for(&self, hero: HeroId, level: u32) -> GrowthStage {
        let stage = self.stage(level);
        if hero == HeroId::Wyrmcaller { stage.next() } else { stage }
    }

    fn pick<T: Copy>(stage: GrowthStage, (hatchling, fledgling, drake): (T, T, T)) -> T {
        match stage {
            GrowthStage::Hatchling => hatchling,
            GrowthStage::Fledgling => fledgling,
            GrowthStage::Drake => drake,
        }
    }

    /// Bolts spat per volley at `stage`.
    pub fn bolts(&self, stage: GrowthStage) -> u32 {
        Self::pick(stage, self.bolts)
    }

    /// What the hero's `companion_damage` is multiplied by at `stage`.
    pub fn damage(&self, stage: GrowthStage) -> f32 {
        Self::pick(stage, self.damage)
    }

    /// How far the dragon can see targets at `stage`, in world units.
    pub fn sight(&self, stage: GrowthStage) -> f32 {
        Self::pick(stage, self.sight)
    }
}

impl Default for Growth {
    fn default() -> Self {
        Self {
            fledgling_level: Self::default_fledgling_level(),
            drake_level: Self::default_drake_level(),
            bolts: Self::default_bolts(),
            damage: Self::default_damage(),
            sight: Self::default_sight(),
        }
    }
}

/// The shipped dragons file, embedded in every build.
pub const SHIPPED_COMPANIONS: &str = include_str!("../../../assets/data/dragons.ron");

impl Default for Companions {
    fn default() -> Self {
        Self::shipped()
    }
}

impl Companions {
    /// The dragons every build ships with. Its tests make sure they load.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_COMPANIONS).unwrap_or_else(|error| panic!("assets/data/dragons.ron: {error}"))
    }

    /// Reads and validates a dragons file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let companions: Companions = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        companions.validate()?;
        Ok(companions)
    }

    /// Checks Cinder is listed and no number is out of range.
    pub fn validate(&self) -> Result<(), TuningError> {
        if !self.dragons.contains_key(&DragonId::Cinder) {
            return Err(TuningError("dragons: Cinder must be listed".into()));
        }
        self.validate_alone()?;
        self.validate_flight()?;
        self.validate_growth()?;
        for (dragon, spec) in &self.dragons {
            check_numbers(
                &format!("dragons.{dragon:?}"),
                &[
                    ("bolt_speed", spec.bolt_speed, true),
                    ("knockback", spec.knockback, false),
                    ("bolt_radius", spec.bolt_radius, true),
                    ("bolt_lifetime", spec.bolt_lifetime, true),
                    ("spread", spec.spread, false),
                    ("contact_ward", spec.contact_ward, false),
                    ("swiftness", spec.swiftness, false),
                    ("regrowth", spec.regrowth, false),
                    ("double_embers", spec.double_embers, false),
                    ("free_revive", spec.free_revive, false),
                ],
            )?;
            if spec.free_revive > 1.0 {
                return Err(TuningError(format!("dragons.{dragon:?}.free_revive must be at most 1")));
            }
            if let Some(beam) = spec.beam {
                check_numbers(
                    &format!("dragons.{dragon:?}.beam"),
                    &[
                        ("reach", beam.reach, true),
                        ("width", beam.width, true),
                        ("arc", beam.arc, false),
                        ("seconds", beam.seconds, true),
                    ],
                )?;
            }
            if spec.contact_ward >= 1.0 {
                return Err(TuningError(format!("dragons.{dragon:?}.contact_ward must be below 1")));
            }
            if let Some(chain) = spec.chain {
                check_numbers(&format!("dragons.{dragon:?}.chain"), &[("range", chain.range, true)])?;
            }
            if spec.double_embers > 1.0 {
                return Err(TuningError(format!("dragons.{dragon:?}.double_embers must be at most 1")));
            }
            if let Some(curse) = spec.curse {
                check_numbers(
                    &format!("dragons.{dragon:?}.curse"),
                    &[("per_stack", curse.per_stack, true), ("seconds", curse.seconds, true)],
                )?;
                if curse.stacks == 0 {
                    return Err(TuningError(format!("dragons.{dragon:?}.curse.stacks must be at least 1")));
                }
            }
            if let Some(bloom) = spec.bloom {
                check_numbers(
                    &format!("dragons.{dragon:?}.bloom"),
                    &[
                        ("radius", bloom.radius, true),
                        ("seconds", bloom.seconds, true),
                        ("heal", bloom.heal, true),
                    ],
                )?;
            }
            if let Some(chill) = spec.chill {
                check_numbers(
                    &format!("dragons.{dragon:?}.chill"),
                    &[("slow", chill.slow, true), ("seconds", chill.seconds, true)],
                )?;
                if chill.slow >= 1.0 {
                    return Err(TuningError(format!("dragons.{dragon:?}.chill.slow must be below 1")));
                }
            }
        }
        Ok(())
    }

    fn validate_alone(&self) -> Result<(), TuningError> {
        let Alone { bosses, together } = self.alone;
        check_numbers("alone", &[("bosses", bosses, false), ("together", together, false)])?;
        if bosses > 1.0 {
            return Err(TuningError(format!("alone: bosses must be at most 1, got {bosses}")));
        }
        Ok(())
    }

    fn validate_flight(&self) -> Result<(), TuningError> {
        let flight = &self.flight;
        let finite = [
            ("spawn_offset", flight.spawn_offset.0),
            ("spawn_offset", flight.spawn_offset.1),
            ("side_height", flight.side_height),
        ];
        if let Some((field, value)) = finite.into_iter().find(|(_, value)| !value.is_finite()) {
            return Err(TuningError(format!("flight: {field} must be a number, got {value}")));
        }
        check_numbers(
            "flight",
            &[
                ("side_distance", flight.side_distance, false),
                ("wander", flight.wander.0, false),
                ("wander", flight.wander.1, false),
                ("wander_speed", flight.wander_speed, false),
                ("spring_stiffness", flight.spring_stiffness, true),
                ("spring_damping", flight.spring_damping, false),
                ("hover_height", flight.hover_height, false),
                ("hover_bob", flight.hover_bob, false),
                ("hover_bob_speed", flight.hover_bob_speed, false),
            ],
        )
    }

    fn validate_growth(&self) -> Result<(), TuningError> {
        let growth = &self.growth;
        let (fledgling, drake) = (growth.fledgling_level, growth.drake_level);
        if fledgling == 0 || fledgling > drake {
            return Err(TuningError(format!(
                "growth: levels must be 1 <= fledgling_level <= drake_level, got {fledgling} and {drake}"
            )));
        }
        let (hatchling, fledgling, drake) = growth.bolts;
        if [hatchling, fledgling, drake].iter().any(|bolts| !(1..=MAX_BOLTS).contains(bolts)) {
            return Err(TuningError(format!(
                "growth: bolts must be between 1 and {MAX_BOLTS} at every stage, got ({hatchling}, {fledgling}, {drake})"
            )));
        }
        let (hatchling, fledgling, drake) = growth.damage;
        check_numbers(
            "growth",
            &[("damage", hatchling, true), ("damage", fledgling, true), ("damage", drake, true)],
        )?;
        let (hatchling, fledgling, drake) = growth.sight;
        check_numbers(
            "growth",
            &[("sight", hatchling, true), ("sight", fledgling, true), ("sight", drake, true)],
        )
    }

    /// Whether `dragon` can be played: the file lists it.
    pub fn is_playable(&self, dragon: DragonId) -> bool {
        self.dragons.contains_key(&dragon)
    }

    /// The dragon a run with this pick plays: Cinder in place of a dragon
    /// the file does not list.
    pub fn resolve(&self, dragon: DragonId) -> DragonId {
        if self.is_playable(dragon) { dragon } else { DragonId::Cinder }
    }

    /// The spec of a pick, after [`Companions::resolve`].
    pub fn spec(&self, dragon: DragonId) -> &CompanionSpec {
        &self.dragons[&self.resolve(dragon)]
    }
}

/// The companion grows as the hero levels up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GrowthStage {
    Hatchling,
    Fledgling,
    Drake,
}

impl GrowthStage {
    /// The stage after this one; a Drake is fully grown.
    pub fn next(self) -> Self {
        match self {
            GrowthStage::Hatchling => GrowthStage::Fledgling,
            GrowthStage::Fledgling | GrowthStage::Drake => GrowthStage::Drake,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_with_level_and_never_shrinks() {
        let growth = Companions::shipped().growth;
        assert_eq!(growth.stage(1), GrowthStage::Hatchling);
        assert_eq!(growth.stage(3), GrowthStage::Hatchling);
        assert_eq!(growth.stage(4), GrowthStage::Fledgling);
        assert_eq!(growth.stage(7), GrowthStage::Fledgling);
        assert_eq!(growth.stage(8), GrowthStage::Drake);
        assert!((1..40).all(|l| growth.stage(l + 1) >= growth.stage(l)));
    }

    #[test]
    fn the_wyrmcallers_dragon_is_a_stage_ahead() {
        let growth = Companions::shipped().growth;
        assert_eq!(growth.stage_for(HeroId::Wyrmcaller, 1), GrowthStage::Fledgling);
        assert_eq!(growth.stage_for(HeroId::Wyrmcaller, 4), GrowthStage::Drake);
        assert_eq!(growth.stage_for(HeroId::Wyrmcaller, 20), GrowthStage::Drake);
        for hero in [HeroId::Warrior, HeroId::Ranger, HeroId::Bastion] {
            assert!((1..40).all(|l| growth.stage_for(hero, l) == growth.stage(l)));
        }
    }

    /// The flight and the growth are data; a file without their blocks
    /// plays exactly as the shipped one.
    #[test]
    fn flight_and_growth_are_data_with_the_old_numbers_as_defaults() {
        let companions = Companions::shipped();
        assert_eq!(companions.flight, Flight::default());
        assert_eq!(companions.growth, Growth::default());
        assert_eq!(
            Flight::default(),
            Flight {
                spawn_offset: (-14.0, 6.0),
                side_distance: 16.0,
                side_height: 5.0,
                wander: (7.0, 3.0),
                wander_speed: 1.3,
                spring_stiffness: 42.0,
                spring_damping: 8.5,
                hover_height: 11.0,
                hover_bob: 1.5,
                hover_bob_speed: 3.1,
            }
        );
        assert_eq!(
            Growth::default(),
            Growth {
                fledgling_level: 4,
                drake_level: 8,
                bolts: (1, 2, 3),
                damage: (1.0, 1.3, 1.7),
                sight: (90.0, 110.0, 130.0),
            }
        );
        let growth = Growth::default();
        assert_eq!(
            [GrowthStage::Hatchling, GrowthStage::Fledgling, GrowthStage::Drake].map(|stage| (
                growth.bolts(stage),
                growth.damage(stage),
                growth.sight(stage)
            )),
            [(1, 1.0, 90.0), (2, 1.3, 110.0), (3, 1.7, 130.0)]
        );

        // The shipped file without them.
        let start = SHIPPED_COMPANIONS.find("    // How every dragon friend flies").expect("a flight block");
        let text = format!("{})\n", &SHIPPED_COMPANIONS[..start]);
        assert!(!["    flight:", "    growth:", "    alone:"].iter().any(|key| text.contains(key)));
        // Nor the rule about bosses: a breath bites them in full then.
        let alone = Alone::default();
        assert_eq!(Companions::from_ron(&text), Ok(Companions { alone, ..companions.clone() }));

        // A partial block keeps the shipped numbers it leaves out.
        let partial = SHIPPED_COMPANIONS.replacen("hover_bob_speed: 3.1,", "", 1).replacen(
            "sight: (90.0, 110.0, 130.0),",
            "",
            1,
        );
        assert!(!partial.contains("hover_bob_speed:") && !partial.contains("sight:"));
        assert_eq!(Companions::from_ron(&partial), Ok(companions));
    }

    #[test]
    fn flight_and_growth_numbers_are_checked() {
        let refused = |edit: fn(&mut Companions)| {
            let mut companions = Companions::shipped();
            edit(&mut companions);
            companions.validate().unwrap_err().0
        };
        assert_eq!(
            refused(|c| c.flight.spring_stiffness = 0.0),
            "flight: spring_stiffness must be above 0, got 0"
        );
        assert!(refused(|c| c.flight.hover_height = -1.0).starts_with("flight: hover_height"));
        assert!(refused(|c| c.flight.wander = (f32::NAN, 3.0)).starts_with("flight: wander"));
        assert_eq!(
            refused(|c| c.flight.spawn_offset = (f32::INFINITY, 6.0)),
            "flight: spawn_offset must be a number, got inf"
        );
        assert_eq!(
            refused(|c| c.growth.fledgling_level = 9),
            "growth: levels must be 1 <= fledgling_level <= drake_level, got 9 and 8"
        );
        assert!(refused(|c| c.growth.fledgling_level = 0).starts_with("growth: levels"));
        assert!(refused(|c| c.growth.bolts = (0, 2, 3)).starts_with("growth: bolts"));
        assert!(refused(|c| c.growth.bolts = (1, 2, 17)).starts_with("growth: bolts"));
        assert_eq!(refused(|c| c.growth.damage = (1.0, 0.0, 1.7)), "growth: damage must be above 0, got 0");
        assert!(refused(|c| c.growth.sight = (90.0, 110.0, f32::NAN)).starts_with("growth: sight"));
        let unknown = SHIPPED_COMPANIONS.replacen("hover_bob: 1.5,", "hover_bob: 1.5, flap: 2.0,", 1);
        assert!(Companions::from_ron(&unknown).is_err());
    }

    /// Regression: Cinder breathes today's fire bolts, number for number.
    #[test]
    fn cinder_keeps_todays_bolts() {
        let companions = Companions::shipped();
        assert_eq!(
            *companions.spec(DragonId::Cinder),
            CompanionSpec {
                bolt_speed: 150.0,
                knockback: 40.0,
                bolt_radius: 4.0,
                bolt_lifetime: 1.2,
                spread: 0.16,
                chill: None,
                pierce: 1,
                contact_ward: 0.0,
                chain: None,
                swiftness: 0.0,
                bloom: None,
                regrowth: 0.0,
                curse: None,
                double_embers: 0.0,
                beam: None,
                free_revive: 0.0,
            }
        );
        assert_eq!(DragonId::Cinder.breath(), Breath::FireBolts);
        assert_eq!(DragonId::Cinder.bond_perk(), BondPerk::None);
        assert_eq!(DragonId::Cinder.element(), Element::Fire);
    }

    #[test]
    fn a_dragon_not_listed_yet_plays_cinder() {
        // Every dragon is listed now; one dropped from the file stands in
        // for a dragon still to come.
        let mut companions = Companions::shipped();
        companions.dragons.remove(&DragonId::Aurelion);
        assert!(companions.is_playable(DragonId::Cinder));
        assert!(!companions.is_playable(DragonId::Aurelion));
        assert_eq!(companions.resolve(DragonId::Aurelion), DragonId::Cinder);
        assert_eq!(companions.spec(DragonId::Aurelion), companions.spec(DragonId::Cinder));
    }

    #[test]
    fn every_dragon_is_distinct_and_only_cinder_is_free() {
        use std::collections::HashSet;
        let all = DragonId::ALL;
        assert_eq!(all.iter().map(|d| d.element()).collect::<HashSet<_>>().len(), all.len());
        assert_eq!(all.iter().map(|d| d.breath()).collect::<HashSet<_>>().len(), all.len());
        assert_eq!(all.iter().map(|d| d.bond_perk()).collect::<HashSet<_>>().len(), all.len());
        assert!(all.iter().all(|&d| (d.price() == 0) == (d == DragonId::Cinder)));
    }

    #[test]
    fn rime_breathes_slowing_shards_and_wards_the_hero() {
        let companions = Companions::shipped();
        assert!(companions.is_playable(DragonId::Rime));
        let rime = companions.spec(DragonId::Rime);
        assert_eq!(rime.chill, Some(Chill { slow: 0.35, seconds: 2.0 }));
        assert_eq!(rime.contact_ward, 0.1);
        assert_eq!(DragonId::Rime.breath(), Breath::FrostShards);
        assert_eq!(DragonId::Rime.bond_perk(), BondPerk::ContactWard);
    }

    #[test]
    fn volta_breathes_chaining_lightning_and_quickens_the_hero() {
        let companions = Companions::shipped();
        assert!(companions.is_playable(DragonId::Volta));
        let volta = companions.spec(DragonId::Volta);
        assert_eq!(volta.chain, Some(Chain { leaps: 2, range: 48.0 }));
        assert_eq!(volta.swiftness, 0.1);
        assert_eq!((volta.chill, volta.contact_ward), (None, 0.0));
        assert_eq!(DragonId::Volta.breath(), Breath::ChainLightning);
        assert_eq!(DragonId::Volta.bond_perk(), BondPerk::Swiftness);
    }

    #[test]
    fn mossback_lobs_blooming_spores_and_mends_the_hero() {
        let companions = Companions::shipped();
        assert!(companions.is_playable(DragonId::Mossback));
        let mossback = companions.spec(DragonId::Mossback);
        assert_eq!(mossback.bloom, Some(Bloom { radius: 18.0, seconds: 4.0, heal: 3.0 }));
        assert_eq!(mossback.regrowth, 0.2);
        assert!(mossback.bolt_speed < companions.spec(DragonId::Cinder).bolt_speed, "a slow lob");
        assert_eq!(
            (mossback.chill, mossback.chain, mossback.contact_ward, mossback.swiftness),
            (None, None, 0.0, 0.0)
        );
        assert_eq!(DragonId::Mossback.breath(), Breath::SporeLobs);
        assert_eq!(DragonId::Mossback.bond_perk(), BondPerk::Regrowth);
    }

    #[test]
    fn umbra_curses_what_she_hits_and_doubles_embers() {
        let companions = Companions::shipped();
        assert!(companions.is_playable(DragonId::Umbra));
        let umbra = companions.spec(DragonId::Umbra);
        assert_eq!(umbra.curse, Some(Curse { per_stack: 0.08, stacks: 5, seconds: 4.0 }));
        assert_eq!(umbra.double_embers, 0.05);
        assert_eq!((umbra.chill, umbra.chain, umbra.bloom), (None, None, None));
        assert_eq!((umbra.contact_ward, umbra.swiftness, umbra.regrowth), (0.0, 0.0, 0.0));
        assert_eq!(DragonId::Umbra.breath(), Breath::CurseBolts);
        assert_eq!(DragonId::Umbra.bond_perk(), BondPerk::DoubleEmbers);
    }

    #[test]
    fn malformed_files_are_refused_with_a_clear_error() {
        let no_cinder = SHIPPED_COMPANIONS.replace("Cinder:", "Rime:");
        assert!(Companions::from_ron(&no_cinder).unwrap_err().0.contains("Cinder must be listed"));
        let slow = SHIPPED_COMPANIONS.replace("bolt_speed: 150.0", "bolt_speed: 0.0");
        assert!(Companions::from_ron(&slow).unwrap_err().0.contains("bolt_speed"));
        let unknown = SHIPPED_COMPANIONS.replace("spread: 0.16", "spread: 0.16, wings: 2");
        assert!(Companions::from_ron(&unknown).is_err());
        let frozen = SHIPPED_COMPANIONS.replace("slow: 0.3", "slow: 1.0");
        assert!(Companions::from_ron(&frozen).unwrap_err().0.contains("slow"));
        let warded = SHIPPED_COMPANIONS.replace("contact_ward: 0.1", "contact_ward: 1.5");
        assert!(Companions::from_ron(&warded).unwrap_err().0.contains("contact_ward"));
        let short = SHIPPED_COMPANIONS.replace("range: 48.0", "range: 0.0");
        assert!(Companions::from_ron(&short).unwrap_err().0.contains("range"));
        let sluggish = SHIPPED_COMPANIONS.replace("swiftness: 0.1", "swiftness: -0.5");
        assert!(Companions::from_ron(&sluggish).unwrap_err().0.contains("swiftness"));
        let barren = SHIPPED_COMPANIONS.replace("heal: 3.0", "heal: 0.0");
        assert!(Companions::from_ron(&barren).unwrap_err().0.contains("heal"));
        let withering = SHIPPED_COMPANIONS.replace("regrowth: 0.2", "regrowth: -1.0");
        assert!(Companions::from_ron(&withering).unwrap_err().0.contains("regrowth"));
        let hexless = SHIPPED_COMPANIONS.replace("stacks: 5", "stacks: 0");
        assert!(Companions::from_ron(&hexless).unwrap_err().0.contains("stacks"));
        let greedy = SHIPPED_COMPANIONS.replace("double_embers: 0.05", "double_embers: 1.5");
        assert!(Companions::from_ron(&greedy).unwrap_err().0.contains("double_embers"));
        let blind = SHIPPED_COMPANIONS.replace("reach: 80.0", "reach: 0.0");
        assert!(Companions::from_ron(&blind).unwrap_err().0.contains("reach"));
        let instant = SHIPPED_COMPANIONS.replace("seconds: 0.3", "seconds: 0.0");
        assert!(Companions::from_ron(&instant).unwrap_err().0.contains("seconds"));
        let overhealed = SHIPPED_COMPANIONS.replace("free_revive: 0.3", "free_revive: 1.5");
        assert!(Companions::from_ron(&overhealed).unwrap_err().0.contains("free_revive"));
    }

    #[test]
    fn aurelion_sweeps_a_beam_and_revives_the_hero_for_free() {
        let companions = Companions::shipped();
        assert!(companions.is_playable(DragonId::Aurelion));
        let aurelion = companions.spec(DragonId::Aurelion);
        assert_eq!(aurelion.beam, Some(Beam { reach: 80.0, width: 6.0, arc: 0.6, seconds: 0.3 }));
        assert_eq!(aurelion.free_revive, 0.3);
        assert_eq!(
            (aurelion.chill, aurelion.chain, aurelion.bloom, aurelion.curse),
            (None, None, None, None)
        );
        assert_eq!((aurelion.contact_ward, aurelion.swiftness, aurelion.regrowth), (0.0, 0.0, 0.0));
        assert_eq!(aurelion.double_embers, 0.0);
        assert_eq!(DragonId::Aurelion.breath(), Breath::SweepingBeam);
        assert_eq!(DragonId::Aurelion.bond_perk(), BondPerk::FreeRevive);
        // No other dragon sweeps or revives.
        for (dragon, spec) in &companions.dragons {
            if *dragon != DragonId::Aurelion {
                assert_eq!((spec.beam, spec.free_revive), (None, 0.0), "{dragon:?}");
            }
        }
    }
}
