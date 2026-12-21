//! Roster context: who the player can be. Each hero has a body (health,
//! speed, armour), a signature move and an armory of three weapons; each
//! weapon has its own blow.
//!
//! What a hero or weapon *is* (the armory, the signature, the attack pattern)
//! stays in code. The numbers are data: [`Roster`] is read from
//! `assets/data/heroes.ron`, which every build embeds. A hero is playable once
//! the roster lists it and its starting weapon; [`Roster::resolve`] turns any
//! pick into a playable one.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::profile::{HeroId, slug_id};
use crate::tuning::TuningError;

mod heroes;
#[cfg(test)]
mod tests;
mod validate;
mod weapons;

pub use self::heroes::{Bulwark, FlameNova, HeroSpec, Movement, Rally, VolleyRoll};
pub use self::weapons::{
    ArcPattern, CrescentWave, DashCut, GroundPattern, Patterns, ShotPattern, Slam, WeaponSpec,
};

slug_id! {
    /// A weapon in one hero's armory.
    WeaponId {
        /// The Warrior's wide sword arc. Today's sword.
        #[default]
        Longsword => "longsword",
        Greatsword => "greatsword",
        Spear => "spear",
        TwinDaggers => "twin_daggers",
        Katana => "katana",
        ThrowingKnives => "throwing_knives",
        EmberStaff => "ember_staff",
        FlameTome => "flame_tome",
        MeteorRod => "meteor_rod",
        Longbow => "longbow",
        Crossbow => "crossbow",
        Glaive => "glaive",
        ShieldMace => "shield_mace",
        Warhammer => "warhammer",
        Halberd => "halberd",
        BoneStaff => "bone_staff",
        DragonWhistle => "dragon_whistle",
        ChainFlail => "chain_flail",
    }
}

/// A hero's signature move, which takes the place of the dash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Signature {
    /// A quick dash with mercy frames.
    Dash,
    /// A dash through enemies; the next hit crits.
    Shadowstep,
    /// A ring of fire that knocks back what is close.
    FlameNova,
    /// A roll backward that fires a fan of arrows.
    VolleyRoll,
    /// A short block that reflects projectiles.
    Bulwark,
    /// The dragon attacks twice as fast for a while.
    Rally,
}

impl Signature {
    /// Whether the move carries the hero somewhere (a dash, a step, a
    /// roll), as opposed to one cast where they stand.
    pub fn carries_the_hero(self) -> bool {
        matches!(self, Signature::Dash | Signature::Shadowstep | Signature::VolleyRoll)
    }
}

/// How a weapon strikes. Several weapons share a pattern, with their own numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponPattern {
    /// A sweep around the hero's facing.
    Arc,
    /// A straight line ahead.
    Thrust,
    /// A short cone ahead.
    Cone,
    /// Something thrown or shot.
    Projectile,
    /// Circles the hero.
    Orbit,
    /// An impact on the ground at a distance.
    Ground,
    /// Hits everything the hero dashes through.
    DashCut,
    /// No attack of its own: the dragon fights harder instead.
    Companion,
}

impl HeroId {
    /// The hero's three weapons; the first is unlocked with the hero.
    pub fn armory(self) -> [WeaponId; 3] {
        use WeaponId::*;
        match self {
            HeroId::Warrior => [Longsword, Greatsword, Spear],
            HeroId::Duelist => [TwinDaggers, Katana, ThrowingKnives],
            HeroId::Emberseer => [EmberStaff, FlameTome, MeteorRod],
            HeroId::Ranger => [Longbow, Crossbow, Glaive],
            HeroId::Bastion => [ShieldMace, Warhammer, Halberd],
            HeroId::Wyrmcaller => [BoneStaff, DragonWhistle, ChainFlail],
        }
    }

    /// The weapon the hero comes with.
    pub fn starting_weapon(self) -> WeaponId {
        self.armory()[0]
    }

    /// Gold to unlock the hero; the Warrior comes free. Placeholder prices
    /// from the roster design until the economy (#64) tunes them.
    pub fn price(self) -> u64 {
        match self {
            HeroId::Warrior => 0,
            HeroId::Duelist => 1_500,
            HeroId::Emberseer | HeroId::Ranger => 2_500,
            HeroId::Bastion => 4_000,
            HeroId::Wyrmcaller => 6_000,
        }
    }

    /// The hero's signature move.
    pub fn signature(self) -> Signature {
        match self {
            HeroId::Warrior => Signature::Dash,
            HeroId::Duelist => Signature::Shadowstep,
            HeroId::Emberseer => Signature::FlameNova,
            HeroId::Ranger => Signature::VolleyRoll,
            HeroId::Bastion => Signature::Bulwark,
            HeroId::Wyrmcaller => Signature::Rally,
        }
    }
}

impl WeaponId {
    /// The hero whose armory holds this weapon.
    pub fn hero(self) -> HeroId {
        HeroId::ALL.iter().copied().find(|hero| hero.armory().contains(&self)).unwrap_or_default()
    }

    /// Gold to unlock the weapon once its hero is unlocked; the starting
    /// weapon comes with the hero. Placeholder prices until the economy (#64)
    /// tunes them.
    pub fn price(self) -> u64 {
        let hero = self.hero();
        match hero.armory().iter().position(|weapon| *weapon == self) {
            Some(0) | None => 0,
            Some(1) => 800,
            Some(_) => 1_200,
        }
    }

    /// Whether its shots fly out and back, hitting on both ways (the Glaive).
    pub fn returns(self) -> bool {
        self == WeaponId::Glaive
    }

    /// Whether its shots seek the nearest enemy as they fly (the Ember Staff).
    pub fn homes(self) -> bool {
        self == WeaponId::EmberStaff
    }

    /// How the weapon strikes.
    pub fn pattern(self) -> WeaponPattern {
        use WeaponId::*;
        match self {
            Longsword | Greatsword | Halberd => WeaponPattern::Arc,
            Spear | TwinDaggers | BoneStaff => WeaponPattern::Thrust,
            FlameTome | ShieldMace => WeaponPattern::Cone,
            ThrowingKnives | EmberStaff | Longbow | Crossbow | Glaive => WeaponPattern::Projectile,
            ChainFlail => WeaponPattern::Orbit,
            MeteorRod | Warhammer => WeaponPattern::Ground,
            Katana => WeaponPattern::DashCut,
            DragonWhistle => WeaponPattern::Companion,
        }
    }
}

/// The most a companion weapon may hasten the dragon.
pub const MAX_DRAGON_HASTE: f32 = 5.0;

/// The furthest an orbit weapon's ball may fly in one gameplay step, in
/// its own radii: any further and it could skip past what it meets.
const MAX_ORBIT_STEP: f32 = 2.0;

/// One gameplay step, in seconds.
const STEP_SECONDS: f32 = 1.0 / 60.0;

/// The most shots one blow may loose.
pub const MAX_SHOTS: u32 = 16;

/// Every playable hero and weapon, as read from `assets/data/heroes.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roster {
    pub heroes: BTreeMap<HeroId, HeroSpec>,
    pub weapons: BTreeMap<WeaponId, WeaponSpec>,
    /// Dashes, lunges and knockback (left out, the shipped numbers).
    #[serde(default)]
    pub movement: Movement,
    /// How each weapon pattern strikes (left out, the shipped numbers).
    #[serde(default)]
    pub patterns: Patterns,
}

/// The shipped roster file, embedded in every build.
pub const SHIPPED_ROSTER: &str = include_str!("../../../assets/data/heroes.ron");

impl Default for Roster {
    fn default() -> Self {
        Self::shipped()
    }
}

impl Roster {
    /// The roster every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_ROSTER).unwrap_or_else(|error| panic!("assets/data/heroes.ron: {error}"))
    }

    /// Reads and validates a roster file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let roster: Roster = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        roster.validate()?;
        Ok(roster)
    }

    /// Whether `hero` can be played: the roster lists it.
    pub fn is_playable(&self, hero: HeroId) -> bool {
        self.heroes.contains_key(&hero)
    }

    /// The hero and weapon a run with this pick plays: the Warrior in place
    /// of a hero the roster does not list, and the hero's starting weapon in
    /// place of a weapon that is not in their armory or not listed.
    pub fn resolve(&self, hero: HeroId, weapon: WeaponId) -> (HeroId, WeaponId) {
        let hero = if self.is_playable(hero) { hero } else { HeroId::Warrior };
        let weapon = if hero.armory().contains(&weapon) && self.weapons.contains_key(&weapon) {
            weapon
        } else {
            hero.starting_weapon()
        };
        (hero, weapon)
    }

    /// What the Rally does: the numbers of the hero whose signature it is
    /// (none when the roster does not list her).
    pub fn rally(&self) -> Option<Rally> {
        self.heroes.values().find_map(|hero| hero.rally)
    }

    /// What the Bulwark does: the numbers of the hero whose signature it is,
    /// else the shipped ones.
    pub fn bulwark(&self) -> Bulwark {
        self.heroes.values().find_map(|hero| hero.bulwark).unwrap_or_default()
    }

    /// What the Flame Nova does: the numbers of the hero whose signature it
    /// is, else the shipped ones.
    pub fn flame_nova(&self) -> FlameNova {
        self.heroes.values().find_map(|hero| hero.flame_nova).unwrap_or_default()
    }

    /// What the Volley Roll looses: the numbers of the hero whose signature
    /// it is, else the shipped ones.
    pub fn volley_roll(&self) -> VolleyRoll {
        self.heroes.values().find_map(|hero| hero.volley_roll).unwrap_or_default()
    }

    /// The specs of a pick, after [`Roster::resolve`].
    pub fn specs(&self, hero: HeroId, weapon: WeaponId) -> (&HeroSpec, &WeaponSpec) {
        let (hero, weapon) = self.resolve(hero, weapon);
        (&self.heroes[&hero], &self.weapons[&weapon])
    }
}
