//! Bestiary context: what lives in the valley and how dangerous it is.
//!
//! The numbers are data: [`Bestiary`] is read from
//! `assets/data/bestiary.ron`, which every build embeds, and tools such as
//! `sim --data` can load another copy without a rebuild.

use serde::{Deserialize, Serialize};

pub mod ai;

pub use self::ai::MonsterAi;
pub use crate::tuning::TuningError;

mod boss_rules;
pub use boss_rules::{
    BossRules, BruteRules, BurrowerRules, DragonRules, HydraRules, SentinelRules, SummonerRules,
};

mod bosses;
mod monsters;
mod slain;
#[cfg(test)]
mod tests;
mod validate;

pub use self::bosses::{
    Beam, Blizzard, BossKind, BossPattern, BossSpec, BrutePattern, BurrowerPattern, Calls, DragonPattern,
    DragonPhase, HydraPattern, IceWalls, LavaCracks, LavaFloor, Meteors, Portals, SentinelPattern,
    SummonerPattern, VenomPools,
};
pub use self::monsters::{
    Behavior, Burst, Drum, Evade, IceTrail, MAX_BEAMS, MAX_CRACKS, MAX_HEADS, MAX_ISLANDS, MAX_METEORS,
    MAX_PACK, MAX_PORTALS, MAX_SPLIT, MonsterKind, MonsterSpec, Shield, Split, Venom,
};

pub use self::slain::{Foe, Slain};

/// How monster stats grow with difficulty, per point above 1.0.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyScaling {
    /// Extra speed, as a fraction of the base speed.
    pub speed: f32,
    /// Extra contact damage, as a fraction of the base damage.
    pub contact_damage: f32,
}

/// Every monster and dragon, as read from `assets/data/bestiary.ron`.
/// Monster stats are the ones at difficulty 1.0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bestiary {
    pub difficulty: DifficultyScaling,
    /// The numbers every lesser monster's behaviour shares (left out, the
    /// shipped numbers).
    #[serde(default)]
    pub ai: MonsterAi,
    pub monsters: Vec<MonsterSpec>,
    pub dragons: Vec<BossSpec>,
    /// What every boss of a pattern shares (left out, the shipped numbers).
    #[serde(default)]
    pub boss_rules: BossRules,
}

/// The shipped bestiary file, embedded in every build.
pub const SHIPPED_BESTIARY: &str = include_str!("../../../assets/data/bestiary.ron");

impl Default for Bestiary {
    fn default() -> Self {
        Self::shipped()
    }
}

impl Bestiary {
    /// The bestiary every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_BESTIARY).unwrap_or_else(|error| panic!("assets/data/bestiary.ron: {error}"))
    }

    /// Reads and validates a bestiary file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let bestiary: Bestiary = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        bestiary.validate()?;
        Ok(bestiary)
    }

    /// `kind`'s stats at `difficulty` (1.0 is the start of a run).
    pub fn monster(&self, kind: MonsterKind, difficulty: f32) -> MonsterSpec {
        let base =
            self.monsters.iter().find(|spec| spec.kind == kind).expect("validated: every monster kind");
        base.at(difficulty, &self.difficulty)
    }

    pub fn dragon(&self, kind: BossKind) -> BossSpec {
        *self.dragons.iter().find(|spec| spec.kind == kind).expect("validated: every dragon kind")
    }
}
