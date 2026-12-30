//! Progression context: experience, levels and the hero's stats.
//! The boons that change those stats live in [`crate::boons`].
//!
//! The numbers are data: [`Progression`] is read from
//! `assets/data/progression.ron`, which every build embeds.

use serde::{Deserialize, Serialize};

use crate::boons::{Boon, BoonTable, Change, Effect, Stat};
use crate::clash::{Crash, Duet};
use crate::combat::AttackProfile;
use crate::dodge::PerfectDodge;
use crate::profile::HeroId;
use crate::ride::RideRules;
use crate::roster::{HeroSpec, Roster, WeaponId, WeaponSpec};
use crate::synergy::{Awakened, Layer};
use crate::tuning::{TuningError, check_numbers};

/// How the hero starts a run and grows, as read from
/// `assets/data/progression.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Progression {
    pub xp_curve: XpCurve,
    /// What every hero starts a run with, before any boon. Each hero's
    /// body and weapon come from the [`Roster`].
    pub hero: HeroBase,
    pub last_stand: LastStand,
    /// What a blow or a touch does to the hero (left out, the shipped
    /// numbers).
    #[serde(default)]
    pub hurt: Hurt,
    /// What a rebirth does: the Phoenix Feather's, and the mercy of
    /// Aurelion's free revive (left out, the shipped numbers).
    #[serde(default)]
    pub rebirth: Rebirth,
    /// What the Wildfire boon's burst looses (left out, the shipped numbers).
    #[serde(default)]
    pub wildfire: Wildfire,
    /// How the Ember Wake boon's burning patches lie and burn (left out, the
    /// shipped numbers).
    #[serde(default)]
    pub ember_wake: EmberWake,
    /// What the slain drop and how it reaches the hero (left out, the
    /// shipped numbers).
    #[serde(default)]
    pub loot: Loot,
    /// How the sword turns to an enemy by itself (left out, the shipped
    /// numbers).
    #[serde(default)]
    pub aim_assist: AimAssist,
    /// What a perfect dodge is and pays (#555; left out, the shipped
    /// numbers).
    #[serde(default)]
    pub perfect_dodge: PerfectDodge,
    /// What a foe knocked into something suffers (#556), and the dragon duet
    /// (#557; both left out, the shipped numbers).
    #[serde(default)]
    pub crash: Crash,
    #[serde(default)]
    pub duet: Duet,
    /// Riding the dragon friend (#591; left out, the shipped numbers).
    #[serde(default)]
    pub ride: RideRules,
    /// How many times a run may trade a boon offer for a fresh one (left
    /// out, one).
    #[serde(default = "one_reroll")]
    pub rerolls: u32,
    /// How many boons a run may strike from its offers for good (left out,
    /// one).
    #[serde(default = "one_reroll")]
    pub banishes: u32,
    /// Which levels stop the run for a kut (left out, the shipped numbers).
    #[serde(default)]
    pub kut_picks: KutPicks,
}

/// Fewer, bigger kut picks (#554): every level up to `every_until` offers a
/// kut, after that each `then_every`th, and a kut taken then counts `doses`
/// times. A level in between stops nothing and gives `boost` at once.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct KutPicks {
    pub every_until: u32,
    pub then_every: u32,
    pub doses: u32,
    pub boost: LevelBoost,
}

/// What a level without a kut gives: attack damage times `damage`, and
/// `max_health` more.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LevelBoost {
    pub damage: f32,
    pub max_health: f32,
}

impl LevelBoost {
    /// It as changes to the hero's stats.
    pub fn effects(self) -> [Effect; 2] {
        let effect = |stat, change| Effect { stat, change, at_least: None, at_most: None };
        [
            effect(Stat::Damage, Change::Times(self.damage)),
            effect(Stat::MaxHealth, Change::Plus(self.max_health)),
        ]
    }
}

impl Default for KutPicks {
    fn default() -> Self {
        Self { every_until: 8, then_every: 3, doses: 2, boost: LevelBoost { damage: 1.04, max_health: 4.0 } }
    }
}

impl KutPicks {
    /// Whether reaching `level` offers a kut.
    pub fn picks_at(&self, level: u32) -> bool {
        level <= self.every_until || (level - self.every_until).is_multiple_of(self.then_every)
    }

    /// How many kuts the levels gained up to `level` offer, the last
    /// `gained` ones.
    pub fn picks(&self, level: u32, gained: u32) -> u32 {
        (level + 1 - gained..=level).filter(|&reached| self.picks_at(reached)).count() as u32
    }

    /// How many times a kut taken at `level` counts.
    pub fn doses_at(&self, level: u32) -> u32 {
        if level > self.every_until { self.doses } else { 1 }
    }

    fn validate(&self) -> Result<(), TuningError> {
        if self.then_every == 0 || self.doses == 0 {
            return Err(TuningError("kut_picks: then_every and doses must be at least 1".into()));
        }
        self.boost.effects().iter().try_for_each(|effect| effect.validate("kut_picks"))
    }
}

fn one_reroll() -> u32 {
    1
}

/// Experience from level `L` to `L + 1`:
/// `base + per_level * L + per_level_squared * L * L`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct XpCurve {
    pub base: u32,
    pub per_level: u32,
    pub per_level_squared: u32,
}

impl XpCurve {
    /// Experience needed to go from `level` to `level + 1`.
    pub fn required(&self, level: u32) -> u32 {
        self.base
            .saturating_add(self.per_level.saturating_mul(level))
            .saturating_add(self.per_level_squared.saturating_mul(level.saturating_mul(level)))
    }
}

/// The starting values of the [`HeroStats`] that every hero shares and
/// that are not boon-only.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroBase {
    pub pickup_radius: f32,
    pub regen_per_second: f32,
    pub companion_damage: f32,
    pub companion_cooldown: f32,
    pub heart_chance: f32,
    pub heart_heal: f32,
}

/// What the Last Stand boon does: below `below` of max health the sword
/// hits `damage` times harder and the hero walks `speed` times faster.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LastStand {
    pub below: f32,
    pub damage: f32,
    pub speed: f32,
}

/// What a blow or a touch does to the hero: after a hit lands they are
/// untouchable for `mercy_seconds`; a touch of the horde shoves them with
/// `touch_knockback` (unless the monster shoves its own way), and Thornhide
/// strikes back with `thorns_knockback` times that.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hurt {
    #[serde(default = "Hurt::default_mercy_seconds")]
    pub mercy_seconds: f32,
    #[serde(default = "Hurt::default_touch_knockback")]
    pub touch_knockback: f32,
    #[serde(default = "Hurt::default_thorns_knockback")]
    pub thorns_knockback: f32,
}

impl Hurt {
    fn default_mercy_seconds() -> f32 {
        0.85
    }
    fn default_touch_knockback() -> f32 {
        170.0
    }
    fn default_thorns_knockback() -> f32 {
        0.5
    }
}

impl Default for Hurt {
    fn default() -> Self {
        Self {
            mercy_seconds: Self::default_mercy_seconds(),
            touch_knockback: Self::default_touch_knockback(),
            thorns_knockback: Self::default_thorns_knockback(),
        }
    }
}

/// A Phoenix Feather's rebirth: the hero comes back with `health` of their
/// max health, untouchable for `mercy_seconds` (Aurelion's free revive
/// too), and a frame later a blast of `blast_damage` and `blast_knockback`
/// strikes the horde within `blast_radius` world units.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rebirth {
    #[serde(default = "Rebirth::default_health")]
    pub health: f32,
    #[serde(default = "Rebirth::default_mercy_seconds")]
    pub mercy_seconds: f32,
    #[serde(default = "Rebirth::default_blast_radius")]
    pub blast_radius: f32,
    #[serde(default = "Rebirth::default_blast_damage")]
    pub blast_damage: f32,
    #[serde(default = "Rebirth::default_blast_knockback")]
    pub blast_knockback: f32,
}

impl Rebirth {
    fn default_health() -> f32 {
        0.5
    }
    fn default_mercy_seconds() -> f32 {
        2.0
    }
    fn default_blast_radius() -> f32 {
        80.0
    }
    fn default_blast_damage() -> f32 {
        40.0
    }
    fn default_blast_knockback() -> f32 {
        260.0
    }

    /// The blast that clears space around the reborn hero.
    pub fn blast(&self) -> AttackProfile {
        AttackProfile::flat(self.blast_damage, self.blast_knockback)
    }
}

impl Default for Rebirth {
    fn default() -> Self {
        Self {
            health: Self::default_health(),
            mercy_seconds: Self::default_mercy_seconds(),
            blast_radius: Self::default_blast_radius(),
            blast_damage: Self::default_blast_damage(),
            blast_knockback: Self::default_blast_knockback(),
        }
    }
}

/// The Wildfire boon's burst: `bolts` fire bolts, evenly round, each of the
/// companion's damage with `knockback`, flying at `speed` world units a
/// second for `lifetime` seconds, `radius` wide.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wildfire {
    #[serde(default = "Wildfire::default_bolts")]
    pub bolts: u32,
    #[serde(default = "Wildfire::default_speed")]
    pub speed: f32,
    #[serde(default = "Wildfire::default_radius")]
    pub radius: f32,
    #[serde(default = "Wildfire::default_lifetime")]
    pub lifetime: f32,
    #[serde(default = "Wildfire::default_knockback")]
    pub knockback: f32,
}

impl Wildfire {
    fn default_bolts() -> u32 {
        6
    }
    fn default_speed() -> f32 {
        120.0
    }
    fn default_radius() -> f32 {
        4.0
    }
    fn default_lifetime() -> f32 {
        0.7
    }
    fn default_knockback() -> f32 {
        50.0
    }
}

impl Default for Wildfire {
    fn default() -> Self {
        Self {
            bolts: Self::default_bolts(),
            speed: Self::default_speed(),
            radius: Self::default_radius(),
            lifetime: Self::default_lifetime(),
            knockback: Self::default_knockback(),
        }
    }
}

/// The Ember Wake boon's burning patches. A move that carries the hero
/// lays a trail for `trail_seconds` after it starts, a patch every
/// `patch_spacing` world units; one cast where they stand lays a patch
/// under them and `ring_patches` round them, `ring_radius` away. A patch
/// lasts `patch_seconds` and every `burn_interval` seconds burns the horde
/// within `burn_radius` (plus their own radius), with `burn_knockback`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmberWake {
    #[serde(default = "EmberWake::default_trail_seconds")]
    pub trail_seconds: f32,
    #[serde(default = "EmberWake::default_patch_spacing")]
    pub patch_spacing: f32,
    #[serde(default = "EmberWake::default_ring_patches")]
    pub ring_patches: u32,
    #[serde(default = "EmberWake::default_ring_radius")]
    pub ring_radius: f32,
    #[serde(default = "EmberWake::default_patch_seconds")]
    pub patch_seconds: f32,
    #[serde(default = "EmberWake::default_burn_interval")]
    pub burn_interval: f32,
    #[serde(default = "EmberWake::default_burn_radius")]
    pub burn_radius: f32,
    #[serde(default = "EmberWake::default_burn_knockback")]
    pub burn_knockback: f32,
}

impl EmberWake {
    fn default_trail_seconds() -> f32 {
        0.22
    }
    fn default_patch_spacing() -> f32 {
        9.0
    }
    fn default_ring_patches() -> u32 {
        8
    }
    fn default_ring_radius() -> f32 {
        16.0
    }
    fn default_patch_seconds() -> f32 {
        2.5
    }
    fn default_burn_interval() -> f32 {
        0.4
    }
    fn default_burn_radius() -> f32 {
        9.0
    }
    fn default_burn_knockback() -> f32 {
        20.0
    }
}

impl Default for EmberWake {
    fn default() -> Self {
        Self {
            trail_seconds: Self::default_trail_seconds(),
            patch_spacing: Self::default_patch_spacing(),
            ring_patches: Self::default_ring_patches(),
            ring_radius: Self::default_ring_radius(),
            patch_seconds: Self::default_patch_seconds(),
            burn_interval: Self::default_burn_interval(),
            burn_radius: Self::default_burn_radius(),
            burn_knockback: Self::default_burn_knockback(),
        }
    }
}

/// What the slain drop and how it reaches the hero. A slain monster drops
/// 1 to `monster_orbs_max` ember orbs (its embers shared between them), an
/// elder dragon `dragon_orbs` (the least and most) and `dragon_hearts`
/// hearts. Drops pop out at a speed drawn from `scatter_speed` (a
/// monster's) or `shower_speed` (a dragon's), slowing by `settle_rate` a
/// second. Within the hero's pickup radius they turn towards the hero at
/// `magnet_rate` a second, up to `magnet_speed`, and are gathered within
/// `collect_radius`. Past `max_ember_orbs` on the ground, the farthest are
/// folded into one, embers and all.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Loot {
    #[serde(default = "Loot::default_monster_orbs_max")]
    pub monster_orbs_max: u32,
    #[serde(default = "Loot::default_dragon_orbs")]
    pub dragon_orbs: (u32, u32),
    #[serde(default = "Loot::default_dragon_hearts")]
    pub dragon_hearts: u32,
    #[serde(default = "Loot::default_scatter_speed")]
    pub scatter_speed: (f32, f32),
    #[serde(default = "Loot::default_shower_speed")]
    pub shower_speed: (f32, f32),
    #[serde(default = "Loot::default_settle_rate")]
    pub settle_rate: f32,
    #[serde(default = "Loot::default_magnet_speed")]
    pub magnet_speed: f32,
    #[serde(default = "Loot::default_magnet_rate")]
    pub magnet_rate: f32,
    #[serde(default = "Loot::default_collect_radius")]
    pub collect_radius: f32,
    #[serde(default = "Loot::default_max_ember_orbs")]
    pub max_ember_orbs: u32,
    /// How fast loot that came to rest where the hero cannot walk (in water,
    /// among trees, on an islet) drifts to the nearest ground they can (#436).
    #[serde(default = "Loot::default_ashore_speed")]
    pub ashore_speed: f32,
    /// Chests a slain boss leaves where it fell: gathered, each deals a
    /// level-up's choice of rare and legendary kut only (left out, one).
    #[serde(default = "Loot::default_boss_chests")]
    pub boss_chests: u32,
    /// How rarely the slain leave a lore scroll (#548; left out, the shipped numbers).
    #[serde(default)]
    pub scrolls: ScrollDrops,
}

/// How rarely the slain leave a lore scroll (#548). These draw from the
/// field drops' own random source, never the run's.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScrollDrops {
    /// The chance a lesser monster, an elite and a boss leaves one.
    pub monster: f32,
    pub elite: f32,
    pub boss: f32,
    /// The gold one pays once every scroll of its realm is found.
    pub spare_gold: u64,
}

impl Default for ScrollDrops {
    fn default() -> Self {
        Self { monster: 0.0004, elite: 0.05, boss: 0.25, spare_gold: 60 }
    }
}

impl ScrollDrops {
    /// Whether `fallen` leaves a scroll.
    pub fn roll(&self, fallen: crate::gear::Fallen, rng: &mut dyn crate::ports::RandomSource) -> bool {
        let chance = match fallen {
            crate::gear::Fallen::Monster => self.monster,
            crate::gear::Fallen::Elite => self.elite,
            crate::gear::Fallen::Boss => self.boss,
        };
        chance > 0.0 && rng.next_f32() < chance
    }
}

impl Loot {
    fn default_monster_orbs_max() -> u32 {
        3
    }
    fn default_dragon_orbs() -> (u32, u32) {
        (10, 14)
    }
    fn default_dragon_hearts() -> u32 {
        2
    }
    fn default_scatter_speed() -> (f32, f32) {
        (25.0, 70.0)
    }
    fn default_shower_speed() -> (f32, f32) {
        (60.0, 190.0)
    }
    fn default_settle_rate() -> f32 {
        5.0
    }
    fn default_magnet_speed() -> f32 {
        210.0
    }
    fn default_magnet_rate() -> f32 {
        7.0
    }
    fn default_collect_radius() -> f32 {
        7.0
    }
    fn default_max_ember_orbs() -> u32 {
        250
    }
    fn default_ashore_speed() -> f32 {
        90.0
    }
    fn default_boss_chests() -> u32 {
        1
    }
}

impl Default for Loot {
    fn default() -> Self {
        Self {
            monster_orbs_max: Self::default_monster_orbs_max(),
            dragon_orbs: Self::default_dragon_orbs(),
            dragon_hearts: Self::default_dragon_hearts(),
            scatter_speed: Self::default_scatter_speed(),
            shower_speed: Self::default_shower_speed(),
            settle_rate: Self::default_settle_rate(),
            magnet_speed: Self::default_magnet_speed(),
            magnet_rate: Self::default_magnet_rate(),
            collect_radius: Self::default_collect_radius(),
            max_ember_orbs: Self::default_max_ember_orbs(),
            ashore_speed: Self::default_ashore_speed(),
            boss_chests: Self::default_boss_chests(),
            scrolls: ScrollDrops::default(),
        }
    }
}

/// How the sword turns to an enemy by itself when the player does not aim:
/// to one within the sword's reach plus `margin`; while moving only to one
/// within `cone_degrees` of facing, either way; standing still to any, one
/// outside that cone counting as `behind_penalty` further away.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AimAssist {
    #[serde(default = "AimAssist::default_margin")]
    pub margin: f32,
    #[serde(default = "AimAssist::default_cone_degrees")]
    pub cone_degrees: f32,
    #[serde(default = "AimAssist::default_behind_penalty")]
    pub behind_penalty: f32,
}

impl AimAssist {
    fn default_margin() -> f32 {
        12.0
    }
    fn default_cone_degrees() -> f32 {
        60.0
    }
    fn default_behind_penalty() -> f32 {
        8.0
    }
}

impl Default for AimAssist {
    fn default() -> Self {
        Self {
            margin: Self::default_margin(),
            cone_degrees: Self::default_cone_degrees(),
            behind_penalty: Self::default_behind_penalty(),
        }
    }
}

/// The shipped progression file, embedded in every build.
pub const SHIPPED_PROGRESSION: &str = include_str!("../../../assets/data/progression.ron");

impl Default for Progression {
    fn default() -> Self {
        Self::shipped()
    }
}

impl Progression {
    /// The progression every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_PROGRESSION)
            .unwrap_or_else(|error| panic!("assets/data/progression.ron: {error}"))
    }

    /// Reads and validates a progression file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let progression: Progression = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        progression.validate()?;
        Ok(progression)
    }

    /// Checks no number is out of range.
    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        if self.xp_curve.base == 0 {
            return fail("xp_curve: base must be at least 1".into());
        }
        self.kut_picks.validate()?;
        let hero = &self.hero;
        check_numbers(
            "hero",
            &[
                ("pickup_radius", hero.pickup_radius, false),
                ("regen_per_second", hero.regen_per_second, false),
                ("companion_damage", hero.companion_damage, false),
                ("companion_cooldown", hero.companion_cooldown, true),
                ("heart_chance", hero.heart_chance, false),
                ("heart_heal", hero.heart_heal, false),
            ],
        )?;
        if hero.heart_chance > 1.0 {
            return fail(format!(
                "hero: heart_chance must be between 0.0 and 1.0, got {}",
                hero.heart_chance
            ));
        }
        let LastStand { below, damage, speed } = self.last_stand;
        check_numbers(
            "last_stand",
            &[("below", below, true), ("damage", damage, true), ("speed", speed, true)],
        )?;
        if below > 1.0 {
            return fail(format!("last_stand: below must be between 0.0 and 1.0, got {below}"));
        }
        let Hurt { mercy_seconds, touch_knockback, thorns_knockback } = self.hurt;
        check_numbers(
            "hurt",
            &[
                ("mercy_seconds", mercy_seconds, false),
                ("touch_knockback", touch_knockback, false),
                ("thorns_knockback", thorns_knockback, false),
            ],
        )?;
        let rebirth = &self.rebirth;
        check_numbers(
            "rebirth",
            &[
                ("health", rebirth.health, true),
                ("mercy_seconds", rebirth.mercy_seconds, false),
                ("blast_radius", rebirth.blast_radius, false),
                ("blast_damage", rebirth.blast_damage, false),
                ("blast_knockback", rebirth.blast_knockback, false),
            ],
        )?;
        if rebirth.health > 1.0 {
            return fail(format!("rebirth: health must be between 0.0 and 1.0, got {}", rebirth.health));
        }
        let wildfire = &self.wildfire;
        if !(1..=64).contains(&wildfire.bolts) {
            return fail(format!("wildfire: bolts must be between 1 and 64, got {}", wildfire.bolts));
        }
        check_numbers(
            "wildfire",
            &[
                ("speed", wildfire.speed, true),
                ("radius", wildfire.radius, true),
                ("lifetime", wildfire.lifetime, true),
                ("knockback", wildfire.knockback, false),
            ],
        )?;
        let wake = &self.ember_wake;
        if wake.ring_patches > 64 {
            return fail(format!("ember_wake: ring_patches must be 64 or fewer, got {}", wake.ring_patches));
        }
        check_numbers(
            "ember_wake",
            &[
                ("trail_seconds", wake.trail_seconds, false),
                ("patch_spacing", wake.patch_spacing, false),
                ("ring_radius", wake.ring_radius, false),
                ("patch_seconds", wake.patch_seconds, true),
                ("burn_interval", wake.burn_interval, true),
                ("burn_radius", wake.burn_radius, false),
                ("burn_knockback", wake.burn_knockback, false),
            ],
        )?;
        let loot = &self.loot;
        if !(1..=64).contains(&loot.monster_orbs_max) {
            return fail(format!(
                "loot: monster_orbs_max must be between 1 and 64, got {}",
                loot.monster_orbs_max
            ));
        }
        let (least, most) = loot.dragon_orbs;
        if least == 0 || least > most || most > 256 {
            return fail(format!(
                "loot: dragon_orbs must be (least, most) with 1 <= least <= most <= 256, got ({least}, {most})"
            ));
        }
        if loot.dragon_hearts > 64 {
            return fail(format!("loot: dragon_hearts must be 64 or fewer, got {}", loot.dragon_hearts));
        }
        let scrolls = &loot.scrolls;
        for (name, chance) in [("monster", scrolls.monster), ("elite", scrolls.elite), ("boss", scrolls.boss)]
        {
            if !(0.0..=1.0).contains(&chance) {
                return fail(format!("loot: scrolls: {name} must be from 0 to 1, got {chance}"));
            }
        }
        if loot.boss_chests > 4 {
            return fail(format!("loot: boss_chests must be 4 or fewer, got {}", loot.boss_chests));
        }
        if loot.max_ember_orbs == 0 {
            return fail("loot: max_ember_orbs must be at least 1".into());
        }
        for (field, (slow, fast)) in
            [("scatter_speed", loot.scatter_speed), ("shower_speed", loot.shower_speed)]
        {
            check_numbers("loot", &[(field, slow, false), (field, fast, false)])?;
            if slow > fast {
                return fail(format!("loot: {field} must be (slowest, fastest), got ({slow}, {fast})"));
            }
        }
        check_numbers(
            "loot",
            &[
                ("settle_rate", loot.settle_rate, false),
                ("magnet_speed", loot.magnet_speed, true),
                ("magnet_rate", loot.magnet_rate, true),
                ("collect_radius", loot.collect_radius, true),
            ],
        )?;
        let AimAssist { margin, cone_degrees, behind_penalty } = self.aim_assist;
        check_numbers(
            "aim_assist",
            &[
                ("margin", margin, false),
                ("cone_degrees", cone_degrees, false),
                ("behind_penalty", behind_penalty, false),
            ],
        )?;
        if cone_degrees > 180.0 {
            return fail(format!("aim_assist: cone_degrees must be 180 or less, got {cone_degrees}"));
        }
        self.crash.validate()?;
        self.duet.validate()?;
        self.ride.validate()?;
        self.perfect_dodge.validate()
    }

    /// The stats a hero with this body and weapon starts a run with.
    pub fn hero_stats(&self, hero: &HeroSpec, weapon: &WeaponSpec) -> HeroStats {
        let HeroSpec { max_health, move_speed, armor, signature_cooldown, .. } = *hero;
        let WeaponSpec { attack, cooldown: attack_cooldown, reach: attack_reach, .. } = *weapon;
        let HeroBase {
            pickup_radius,
            regen_per_second,
            companion_damage,
            companion_cooldown,
            heart_chance,
            heart_heal,
        } = self.hero;
        HeroStats {
            max_health,
            move_speed,
            // Every blow built from it is the hero's own (see
            // `AttackProfile::hero_blow`).
            attack: AttackProfile { hero_blow: true, ..attack },
            attack_cooldown,
            attack_reach,
            armor,
            dash_cooldown: signature_cooldown,
            pickup_radius,
            regen_per_second,
            companion_damage,
            companion_cooldown,
            companion_pierce: 0,
            dash_trail_damage: 0.0,
            thorns: 0.0,
            crit_heal: 0.0,
            wave_every: 0,
            last_stand: false,
            last_stand_boost: self.last_stand,
            rebirths: 0,
            xp_multiplier: 1.0,
            corpse_burst_chance: 0.0,
            heart_chance,
            heart_heal,
            // Run variety: new boon stats, all off until a kut turns them on.
            lifesteal: 0.0,
            execute_below: 0.0,
            smoulder_damage: 0.0,
            chill_on_hit: 0.0,
            halo_embers: 0,
            halo_damage: 0.0,
            skyfall_damage: 0.0,
            rush_haste: 0.0,
            boss_damage: 0.0,
            ward_seconds: 0.0,
            arc_share: 0.0,
            level_heal: 0.0,
            stacks: [0; Boon::ALL.len()],
            // Run variety: synergy powers
            awakened: Awakened::NONE,
            layer: Layer::default(),
            dash_blast: 0.0,
            crit_arc: 0.0,
            thorn_burst: 0.0,
            last_light: 0.0,
            thunder_damage: 0.0,
            frost_nova_damage: 0.0,
        }
    }

    /// A level 1 hero with no experience yet.
    pub fn progress(&self) -> Progress {
        Progress { level: 1, xp: 0, curve: self.xp_curve }
    }
}

/// Experience and level of the hero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    level: u32,
    xp: u32,
    curve: XpCurve,
}

impl Default for Progress {
    /// From the shipped data, not the [`Tuning`](crate::tuning::Tables) in
    /// use: gameplay starts a hero with [`Progression::progress`].
    fn default() -> Self {
        Progression::shipped().progress()
    }
}

impl Progress {
    pub fn level(&self) -> u32 {
        self.level
    }

    pub fn xp(&self) -> u32 {
        self.xp
    }

    /// Experience needed to go from `level` to `level + 1`.
    pub fn xp_required(&self, level: u32) -> u32 {
        self.curve.required(level)
    }

    /// Swaps in another XP curve (reloaded tuning data), keeping the level
    /// and the experience gathered towards the next one.
    pub fn set_curve(&mut self, curve: XpCurve) {
        self.curve = curve;
    }

    pub fn xp_to_next(&self) -> u32 {
        self.xp_required(self.level)
    }

    /// Progress towards the next level in `0.0..=1.0`.
    pub fn fraction(&self) -> f32 {
        // A reloaded, cheaper curve can leave more XP than the next level
        // needs until the next pickup levels up.
        (self.xp as f32 / self.xp_to_next() as f32).min(1.0)
    }

    /// Adds experience and returns how many levels were gained.
    pub fn add_xp(&mut self, amount: u32) -> u32 {
        self.xp += amount;
        let mut gained = 0;
        while self.xp >= self.xp_to_next() {
            self.xp -= self.xp_to_next();
            self.level += 1;
            gained += 1;
        }
        gained
    }
}

/// Everything about the hero that boons can change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeroStats {
    pub max_health: f32,
    /// World units per second.
    pub move_speed: f32,
    pub attack: AttackProfile,
    /// Seconds between sword slashes.
    pub attack_cooldown: f32,
    /// Radius of the sword arc in world units.
    pub attack_reach: f32,
    pub armor: f32,
    /// Seconds between dashes (or the hero's signature move).
    pub dash_cooldown: f32,
    /// Distance at which embers fly to the hero.
    pub pickup_radius: f32,
    pub regen_per_second: f32,
    /// Damage of one fire bolt of the dragon companion.
    pub companion_damage: f32,
    /// Seconds between companion volleys.
    pub companion_cooldown: f32,
    /// Extra enemies each fire bolt passes through.
    pub companion_pierce: u32,
    /// Damage per burn tick of the flames a dash leaves behind (0 = none).
    pub dash_trail_damage: f32,
    /// Damage dealt back to anything that hurts the hero by touch.
    pub thorns: f32,
    /// Health restored whenever the sword lands a critical hit.
    pub crit_heal: f32,
    /// Every n-th swing also hurls a crescent of light (0 = never).
    pub wave_every: u32,
    /// Harder and faster when low on health, as `last_stand_boost` says.
    pub last_stand: bool,
    /// What [`HeroStats::last_stand`] does, from the progression data.
    pub last_stand_boost: LastStand,
    /// Times per run a fatal blow is survived instead.
    pub rebirths: u32,
    /// Multiplier on the experience of collected embers.
    pub xp_multiplier: f32,
    /// Chance that a slain monster bursts into fire bolts.
    pub corpse_burst_chance: f32,
    /// Chance that a slain monster drops a heart.
    pub heart_chance: f32,
    /// Health restored by a heart.
    pub heart_heal: f32,
    // Run variety: new boon stats. What each does lives in
    // `crate::powers`; `combat` carries it out.
    /// Share of the damage the hero's own blows deal that heals them.
    pub lifesteal: f32,
    /// A common monster the hero's own blow leaves below this share of its
    /// health falls at once (0 = never).
    pub execute_below: f32,
    /// Damage a second of the burn the hero's own blows leave (0 = none).
    pub smoulder_damage: f32,
    /// How much the hero's own blows slow the monsters they hurt, as a
    /// share of their speed (0 = not at all).
    pub chill_on_hit: f32,
    /// Embers circling the hero.
    pub halo_embers: u32,
    /// Damage of one touch of a circling ember.
    pub halo_damage: f32,
    /// Damage of the falling star that lands where the special move ends
    /// (0 = none).
    pub skyfall_damage: f32,
    /// How much faster attacks recharge for each kill of the last moments.
    pub rush_haste: f32,
    /// Extra share of damage the hero's own blows deal to elder dragons.
    pub boss_damage: f32,
    /// Seconds for the ember ward to rekindle after it turns a blow aside
    /// (0 = no ward).
    pub ward_seconds: f32,
    /// Share of a critical hit's damage that arcs to a nearby monster.
    pub arc_share: f32,
    /// Health restored on each level gained.
    pub level_heal: f32,
    /// How many times each boon was taken, indexed by `Boon as usize`.
    stacks: [u8; Boon::ALL.len()],
    // Run variety: synergy powers
    /// The synergies awake this run (see [`crate::synergy`]).
    pub(crate) awakened: Awakened,
    /// The stats the awake synergies changed, as the kuts left them (see
    /// [`crate::synergy::Layer`]).
    pub(crate) layer: Layer,
    /// Damage of the blast where each special move ends (0 = none).
    pub dash_blast: f32,
    /// Share of a critical hit's damage that arcs on to the nearest other
    /// foe (0 = none).
    pub crit_arc: f32,
    /// Damage dealt to every foe close by when the hero is hurt (0 = none).
    pub thorn_burst: f32,
    /// Share by which the wait between attacks is shorter in Last Stand
    /// (0 = none).
    pub last_light: f32,
    // More animated kut (#373, #374).
    /// Damage of Thunderhead's bolt from the sky (0 = none).
    pub thunder_damage: f32,
    /// Damage of the Frost Nova's ring (0 = none).
    pub frost_nova_damage: f32,
}

impl Default for HeroStats {
    /// The shipped Warrior with the Longsword, not the tuning in use:
    /// gameplay starts a hero with [`Tables::hero_stats`](crate::tuning::Tables::hero_stats).
    fn default() -> Self {
        let roster = Roster::shipped();
        let (hero, weapon) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
        Progression::shipped().hero_stats(hero, weapon)
    }
}

impl HeroStats {
    /// How many times `boon` has been taken this run.
    pub fn stacks(&self, boon: Boon) -> u8 {
        self.stacks[boon as usize]
    }

    /// Whether `boon` may still be offered.
    pub fn can_take(&self, boon: Boon, boons: &BoonTable) -> bool {
        boons.max_stacks(boon).is_none_or(|max| self.stacks(boon) < max)
    }

    /// Applies a boon permanently. In a run, kuts are taken with
    /// [`SynergyTable::take`](crate::synergy::SynergyTable::take), which
    /// applies them under the awake synergies' effects.
    pub fn apply(&mut self, boon: Boon, boons: &BoonTable) {
        self.stacks[boon as usize] = self.stacks[boon as usize].saturating_add(1);
        boons.bless(boon, self);
    }

    /// These stats rebuilt from other tuning data (a reload mid-run): the
    /// fresh starting stats `start` with every boon taken so far applied
    /// again, as many times as it was taken, in [`Boon::ALL`] order. Where
    /// clamps make boons not commute (a health floor reached, say), the
    /// result can differ from the order they were taken in; a dev-tool
    /// approximation.
    pub fn rebuilt(&self, start: HeroStats, boons: &BoonTable) -> HeroStats {
        let mut stats = start;
        for boon in Boon::ALL {
            for _ in 0..self.stacks(boon) {
                stats.apply(boon, boons);
            }
        }
        stats
    }

    fn in_last_stand(&self, health_fraction: f32) -> bool {
        self.last_stand && health_fraction < self.last_stand_boost.below
    }

    /// The sword blow at the given health.
    pub fn sword_attack(&self, health_fraction: f32) -> AttackProfile {
        let mut attack = self.attack;
        if self.in_last_stand(health_fraction) {
            attack.damage *= self.last_stand_boost.damage;
        }
        attack
    }

    /// Walking speed at the given health.
    pub fn speed(&self, health_fraction: f32) -> f32 {
        if self.in_last_stand(health_fraction) {
            self.move_speed * self.last_stand_boost.speed
        } else {
            self.move_speed
        }
    }

    /// Seconds between attacks at the given health: shorter in Last Stand
    /// with the Last Light synergy's power (by at most 80%).
    pub fn attack_cooldown_at(&self, health_fraction: f32) -> f32 {
        if self.last_light > 0.0 && self.in_last_stand(health_fraction) {
            self.attack_cooldown * (1.0 - self.last_light.min(0.8))
        } else {
            self.attack_cooldown
        }
    }

    /// Experience granted for embers worth `amount`.
    pub fn xp_for(&self, amount: u32) -> u32 {
        (amount as f32 * self.xp_multiplier).round() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every level early on stops for a kut, later only each third
    /// (#554, #596, #708).
    #[test]
    fn later_levels_offer_fewer_kuts_that_count_more() {
        let picks = Progression::shipped().kut_picks;
        let offered: Vec<u32> = (2..=20).filter(|&level| picks.picks_at(level)).collect();
        assert_eq!(offered, [2, 3, 4, 5, 8, 11, 14, 17, 20]);
        assert_eq!((picks.doses_at(5), picks.doses_at(8)), (1, 2));
        assert_eq!(picks.picks(4, 3), 3, "levels 2, 3 and 4 at once");
        assert_eq!(picks.picks(12, 4), 1, "of 9 to 12 only the 11th");
    }

    #[test]
    fn xp_carries_over_and_can_grant_several_levels() {
        let mut progress = Progress::default();
        assert_eq!(progress.add_xp(progress.xp_required(1) - 1), 0);
        assert_eq!(progress.add_xp(1), 1);
        assert_eq!((progress.level(), progress.xp()), (2, 0));
        let two_levels = progress.xp_required(2) + progress.xp_required(3) + 3;
        assert_eq!(progress.add_xp(two_levels), 2);
        assert_eq!((progress.level(), progress.xp()), (4, 3));
    }

    #[test]
    fn levels_get_more_expensive() {
        let progress = Progress::default();
        assert!((1..30).all(|l| progress.xp_required(l + 1) > progress.xp_required(l)));
        assert_eq!([1, 2, 10].map(|l| progress.xp_required(l)), [18, 32, 288]);
    }

    #[test]
    fn last_stand_only_helps_when_low() {
        let mut stats = HeroStats::default();
        assert_eq!(stats.sword_attack(0.1), stats.attack);
        stats.last_stand = true;
        assert_eq!(stats.sword_attack(0.9), stats.attack);
        assert!(stats.sword_attack(0.1).damage > stats.attack.damage);
        assert!(stats.speed(0.1) > stats.speed(0.9));
    }

    #[test]
    fn embers_are_worth_more_with_a_multiplier() {
        let mut stats = HeroStats::default();
        assert_eq!(stats.xp_for(4), 4);
        stats.xp_multiplier = 1.25;
        assert_eq!(stats.xp_for(4), 5);
    }

    #[test]
    fn the_shipped_progression_loads_and_reads_back() {
        let progression = Progression::shipped();
        let text = ron::ser::to_string_pretty(&progression, Default::default()).unwrap();
        assert_eq!(Progression::from_ron(&text), Ok(progression));
        let stats = HeroStats::default();
        assert_eq!((stats.max_health, stats.move_speed, stats.attack.damage), (100.0, 78.0, 15.0));
        assert_eq!((stats.attack_cooldown, stats.attack_reach, stats.dash_cooldown), (0.42, 31.0, 1.6));
        assert_eq!((stats.pickup_radius, stats.companion_damage, stats.heart_chance), (34.0, 6.0, 0.06));
        assert_eq!(stats.last_stand_boost, LastStand { below: 0.35, damage: 1.5, speed: 1.15 });
    }

    #[test]
    fn edited_progression_changes_the_hero() {
        let mut progression = Progression::shipped();
        progression.hero.pickup_radius = 50.0;
        progression.xp_curve = XpCurve { base: 1, per_level: 0, per_level_squared: 0 };
        progression.last_stand.damage = 3.0;
        let roster = Roster::shipped();
        let (hero, weapon) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
        let mut stats = progression.hero_stats(hero, weapon);
        assert_eq!(stats.pickup_radius, 50.0);
        stats.last_stand = true;
        assert_eq!(stats.sword_attack(0.1).damage, 45.0);
        let mut progress = progression.progress();
        assert_eq!(progress.add_xp(5), 5);
        assert_eq!(progress.level(), 6);
    }

    fn refused(edit: impl FnOnce(&mut Progression)) -> String {
        let mut progression = Progression::shipped();
        edit(&mut progression);
        let text = ron::ser::to_string(&progression).unwrap();
        Progression::from_ron(&text).expect_err("should be refused").0
    }

    #[test]
    fn malformed_files_are_refused_with_a_clear_error() {
        assert!(Progression::from_ron("not ron at all").is_err());
        let typo = SHIPPED_PROGRESSION.replacen("pickup_radius", "pickup_radios", 1);
        assert!(Progression::from_ron(&typo).unwrap_err().0.contains("pickup_radios"));

        assert!(refused(|p| p.xp_curve.base = 0).starts_with("xp_curve"));
        assert_eq!(refused(|p| p.hero.pickup_radius = -1.0), "hero: pickup_radius must be 0 or more, got -1");
        assert!(refused(|p| p.hero.companion_cooldown = 0.0).starts_with("hero: companion_cooldown"));
        assert!(refused(|p| p.hero.heart_chance = 1.5).starts_with("hero: heart_chance"));
        assert!(refused(|p| p.hero.heart_chance = f32::NAN).starts_with("hero: heart_chance"));
        assert!(refused(|p| p.last_stand.below = 1.2).starts_with("last_stand: below"));
        assert!(refused(|p| p.last_stand.speed = 0.0).starts_with("last_stand: speed"));
    }

    /// Mercy, rebirth and the Wildfire and Ember Wake numbers are data; a
    /// file from before they were (none of the blocks) plays exactly as the
    /// shipped one.
    #[test]
    fn mercy_rebirth_and_boon_fire_are_data_with_the_old_numbers_as_defaults() {
        let progression = Progression::shipped();
        // The shipped file and the defaults agree, bit for bit, so dropping
        // a block changes nothing.
        assert_eq!(progression.hurt, Hurt::default());
        assert_eq!(progression.rebirth, Rebirth::default());
        assert_eq!(progression.wildfire, Wildfire::default());
        assert_eq!(progression.ember_wake, EmberWake::default());
        assert_eq!(
            Hurt::default(),
            Hurt { mercy_seconds: 0.85, touch_knockback: 170.0, thorns_knockback: 0.5 }
        );
        assert_eq!(
            Rebirth::default(),
            Rebirth {
                health: 0.5,
                mercy_seconds: 2.0,
                blast_radius: 80.0,
                blast_damage: 40.0,
                blast_knockback: 260.0
            }
        );
        assert_eq!(Rebirth::default().blast(), AttackProfile::flat(40.0, 260.0));
        assert_eq!(
            Wildfire::default(),
            Wildfire { bolts: 6, speed: 120.0, radius: 4.0, lifetime: 0.7, knockback: 50.0 }
        );
        assert_eq!(
            EmberWake::default(),
            EmberWake {
                trail_seconds: 0.22,
                patch_spacing: 9.0,
                ring_patches: 8,
                ring_radius: 16.0,
                patch_seconds: 2.5,
                burn_interval: 0.4,
                burn_radius: 9.0,
                burn_knockback: 20.0,
            }
        );

        // The shipped file as it was: it ended with `last_stand`.
        let start = SHIPPED_PROGRESSION.find("    // What a blow or a touch").expect("a hurt block");
        let text = format!("{})\n", &SHIPPED_PROGRESSION[..start]);
        assert!(!["hurt", "rebirth", "wildfire", "ember_wake"].iter().any(|key| text.contains(key)));
        let old = Progression::from_ron(&text).expect("an older file still loads");
        assert_eq!(old, progression);

        // A partial block keeps the shipped numbers it leaves out.
        let partial =
            SHIPPED_PROGRESSION.replacen("blast_radius: 80.0,", "", 1).replacen("bolts: 6, ", "", 1);
        assert_ne!(partial, SHIPPED_PROGRESSION);
        assert_eq!(Progression::from_ron(&partial), Ok(progression));
    }

    /// Loot and aim assist are data; a file without their blocks plays
    /// exactly as the shipped one.
    #[test]
    fn loot_and_aim_assist_are_data_with_the_old_numbers_as_defaults() {
        let progression = Progression::shipped();
        assert_eq!(progression.loot, Loot::default());
        assert_eq!(progression.aim_assist, AimAssist::default());
        assert_eq!(
            Loot::default(),
            Loot {
                monster_orbs_max: 3,
                dragon_orbs: (10, 14),
                dragon_hearts: 2,
                scatter_speed: (25.0, 70.0),
                shower_speed: (60.0, 190.0),
                settle_rate: 5.0,
                magnet_speed: 210.0,
                magnet_rate: 7.0,
                collect_radius: 7.0,
                max_ember_orbs: 250,
                ashore_speed: 90.0,
                boss_chests: 1,
                scrolls: ScrollDrops { monster: 0.0004, elite: 0.05, boss: 0.25, spare_gold: 60 },
            }
        );
        assert_eq!(AimAssist::default(), AimAssist { margin: 12.0, cone_degrees: 60.0, behind_penalty: 8.0 });

        // The shipped file without them.
        let start = SHIPPED_PROGRESSION.find("    // What the slain drop").expect("a loot block");
        let text = format!("{})\n", &SHIPPED_PROGRESSION[..start]);
        assert!(!["loot:", "aim_assist"].iter().any(|key| text.contains(key)));
        assert_eq!(Progression::from_ron(&text), Ok(progression));

        // A partial block keeps the shipped numbers it leaves out.
        let partial = SHIPPED_PROGRESSION.replacen("magnet_speed: 210.0,", "", 1).replacen(
            ", behind_penalty: 8.0",
            "",
            1,
        );
        assert!(!partial.contains("magnet_speed:") && !partial.contains("behind_penalty:"));
        assert_eq!(Progression::from_ron(&partial), Ok(progression));
    }

    #[test]
    fn loot_and_aim_assist_numbers_are_checked() {
        assert_eq!(
            refused(|p| p.loot.monster_orbs_max = 0),
            "loot: monster_orbs_max must be between 1 and 64, got 0"
        );
        assert!(refused(|p| p.loot.dragon_orbs = (5, 4)).starts_with("loot: dragon_orbs"));
        assert!(refused(|p| p.loot.dragon_orbs = (0, 4)).starts_with("loot: dragon_orbs"));
        assert!(refused(|p| p.loot.dragon_hearts = 65).starts_with("loot: dragon_hearts"));
        assert_eq!(refused(|p| p.loot.max_ember_orbs = 0), "loot: max_ember_orbs must be at least 1");
        assert!(refused(|p| p.loot.shower_speed = (90.0, 60.0)).starts_with("loot: shower_speed"));
        assert!(refused(|p| p.loot.scatter_speed = (-1.0, 60.0)).starts_with("loot: scatter_speed"));
        assert_eq!(refused(|p| p.loot.collect_radius = 0.0), "loot: collect_radius must be above 0, got 0");
        assert!(refused(|p| p.aim_assist.margin = f32::NAN).starts_with("aim_assist: margin"));
        assert!(refused(|p| p.aim_assist.cone_degrees = 200.0).starts_with("aim_assist: cone_degrees"));
    }

    #[test]
    fn mercy_rebirth_and_boon_fire_numbers_are_checked() {
        assert_eq!(
            refused(|p| p.hurt.mercy_seconds = -0.1),
            "hurt: mercy_seconds must be 0 or more, got -0.1"
        );
        assert!(refused(|p| p.hurt.touch_knockback = f32::NAN).starts_with("hurt: touch_knockback"));
        assert_eq!(refused(|p| p.rebirth.health = 0.0), "rebirth: health must be above 0, got 0");
        assert!(refused(|p| p.rebirth.health = 1.5).starts_with("rebirth: health must be between"));
        assert!(refused(|p| p.rebirth.blast_radius = f32::INFINITY).starts_with("rebirth: blast_radius"));
        assert_eq!(refused(|p| p.wildfire.bolts = 0), "wildfire: bolts must be between 1 and 64, got 0");
        assert_eq!(refused(|p| p.wildfire.lifetime = 0.0), "wildfire: lifetime must be above 0, got 0");
        assert!(refused(|p| p.ember_wake.ring_patches = 65).starts_with("ember_wake: ring_patches"));
        assert_eq!(
            refused(|p| p.ember_wake.burn_interval = 0.0),
            "ember_wake: burn_interval must be above 0, got 0"
        );
        // Unknown fields are refused, as everywhere else.
        let typo = SHIPPED_PROGRESSION.replacen("blast_radius:", "blast_raduis:", 1);
        assert!(Progression::from_ron(&typo).unwrap_err().0.contains("blast_raduis"));
    }

    #[test]
    fn rebuilt_stats_keep_the_boons_and_take_the_new_numbers() {
        let boons = BoonTable::shipped();
        let mut stats = HeroStats::default();
        stats.apply(Boon::WardensVigor, &boons);
        stats.apply(Boon::WardensVigor, &boons);
        stats.apply(Boon::Fervor, &boons);
        assert_eq!(stats.rebuilt(HeroStats::default(), &boons), stats);

        let start = HeroStats { max_health: 200.0, ..HeroStats::default() };
        let rebuilt = stats.rebuilt(start, &boons);
        assert_eq!(rebuilt.max_health, 250.0);
        assert_eq!(rebuilt.stacks(Boon::WardensVigor), 2);
        assert_eq!(rebuilt.attack_cooldown, stats.attack_cooldown);
    }

    #[test]
    fn a_new_curve_keeps_level_and_xp() {
        let mut progress = Progress::default();
        progress.add_xp(21);
        progress.set_curve(XpCurve { base: 100, per_level: 0, per_level_squared: 0 });
        assert_eq!((progress.level(), progress.xp(), progress.xp_to_next()), (2, 3, 100));
        progress.set_curve(XpCurve { base: 1, per_level: 0, per_level_squared: 0 });
        assert_eq!(progress.fraction(), 1.0);
    }
}
