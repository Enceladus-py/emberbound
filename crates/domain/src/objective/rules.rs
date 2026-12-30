//! How objectives are drawn: the rules read from
//! `assets/data/objectives.ron`, and their checks.

use serde::{Deserialize, Serialize};

use super::{EliteTrait, MAX_BEACONS, MAX_HOPS, MAX_SHARDS, ObjectiveKind};
use crate::bestiary::MonsterSpec;
use crate::chunk::CHUNK_SIZE;
use crate::profile::RealmId;
use crate::progression::Progress;
use crate::tuning::{TuningError, check_numbers};

/// How objectives are drawn, as read from `assets/data/objectives.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectiveRules {
    /// The kinds a run draws from, each with its weight in the draw.
    pub kinds: Vec<KindWeight>,
    /// How many a run draws, each of a different kind.
    pub per_run: u32,
    /// How many open objectives the player may trade for others each time a
    /// boss falls (#708; left out: none).
    #[serde(default)]
    pub swaps: u32,
    /// How far from the start a relic lies, in tiles: least and most.
    pub relic_distance: (f32, f32),
    /// Spots tried for anything placed on the ground (a relic, a shrine, a
    /// beacon, the ember) before the objective is left out.
    pub relic_tries: u32,
    /// How many tiles the places of two objectives keep between them, where
    /// that can be had.
    pub apart: f32,
    /// How many monsters a Hunter objective asks for: least and most.
    pub hunter_count: (u32, u32),
    /// The ember shrine.
    pub shrine: ShrineRules,
    /// The beacons.
    pub beacons: BeaconRules,
    /// The ember to carry home.
    pub homecoming: HomecomingRules,
    /// Seconds in a row without a hit an Untouched objective asks for.
    pub untouched_seconds: (u32, u32),
    /// The killing frenzy.
    pub frenzy: FrenzyRules,
    /// Critical hits a Keen objective asks for.
    pub keen_count: (u32, u32),
    /// Minutes of the run within which a Reckoning's elder dragon must fall.
    pub reckoning_minutes: (u32, u32),
    /// Embers an Embers objective asks for.
    pub embers: (u32, u32),
    /// The level to reach in time.
    pub ascent: AscentRules,
    /// The marked ring to slay monsters in (left out: the shipped numbers).
    #[serde(default)]
    pub cull: CullRules,
    /// The far stone to reach in time (left out: the shipped numbers).
    #[serde(default)]
    pub sprint: SprintRules,
    /// One kind of monster to slay in time (left out: the shipped numbers).
    #[serde(default)]
    pub purge: PurgeRules,
    /// The ground to cover on foot (left out: the shipped numbers).
    #[serde(default)]
    pub wander: WanderRules,
    /// The scattered pieces (left out: the shipped numbers).
    #[serde(default)]
    pub shards: ShardRules,
    /// The caged eagle (left out: the shipped numbers).
    #[serde(default)]
    pub captive: CaptiveRules,
    /// The guarded hoard (left out: the shipped numbers).
    #[serde(default)]
    pub cache: CacheRules,
    /// The marsh light (left out: the shipped numbers).
    #[serde(default)]
    pub wisp: WispRules,
    /// Each objective done gives this share of the embers the hero's next
    /// level needs, at once.
    pub reward: f32,
    /// What sets an elite apart from its kind, and when it comes.
    pub elite: EliteRules,
}

/// One kind a run may draw, and how likely: a kind is drawn with its weight
/// over the sum of the weights still in the pool. Weight 0 leaves it out.
/// One with a `realm` is only drawn there.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindWeight {
    pub kind: ObjectiveKind,
    pub weight: u32,
    #[serde(default)]
    pub realm: Option<RealmId>,
}

impl KindWeight {
    /// A kind every realm may draw.
    pub fn anywhere(kind: ObjectiveKind, weight: u32) -> Self {
        Self { kind, weight, realm: None }
    }
}

/// The ember shrine: kindled by standing in its ring.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShrineRules {
    /// How far from the start it stands, in tiles: least and most.
    pub distance: (f32, f32),
    /// Seconds in the ring that kindle it: least and most.
    pub seconds: (u32, u32),
    /// The ring's radius, in world units.
    pub radius: f32,
}

/// The beacons scattered around the start.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BeaconRules {
    /// How many: least and most (at most 4).
    pub count: (u32, u32),
    /// How far from the start each stands, in tiles: least and most.
    pub distance: (f32, f32),
}

/// The ember carried home.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomecomingRules {
    /// How far from the start the ember lies, in tiles: least and most.
    pub distance: (f32, f32),
    /// How near the start (world units) counts as home.
    pub radius: f32,
}

/// The killing frenzy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrenzyRules {
    /// Kills in the chain: least and most.
    pub count: (u32, u32),
    /// The longest gap between two kills of the chain, in seconds: least
    /// and most.
    pub gap: (u32, u32),
}

/// The level reached in time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AscentRules {
    /// The level: least and most.
    pub level: (u32, u32),
    /// Minutes of the run to reach it in: least and most.
    pub minutes: (u32, u32),
}

/// The marked ring to slay monsters in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CullRules {
    /// How far from the start its centre lies, in tiles: least and most.
    pub distance: (f32, f32),
    /// The ring's radius, in world units.
    pub radius: f32,
    /// Monsters to slay inside it: least and most.
    pub count: (u32, u32),
}

impl Default for CullRules {
    fn default() -> Self {
        Self { distance: (40.0, 62.0), radius: 64.0, count: (15, 25) }
    }
}

/// The far stone to reach in time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SprintRules {
    /// How far from the start it stands, in tiles: least and most.
    pub distance: (f32, f32),
    /// Minutes of the run to reach it in: least and most.
    pub minutes: (u32, u32),
}

impl Default for SprintRules {
    fn default() -> Self {
        Self { distance: (65.0, 90.0), minutes: (1, 2) }
    }
}

/// One kind of monster to slay in time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PurgeRules {
    /// How many: least and most.
    pub count: (u32, u32),
    /// Minutes of the run to slay them in: least and most.
    pub minutes: (u32, u32),
}

impl Default for PurgeRules {
    fn default() -> Self {
        Self { count: (10, 18), minutes: (5, 8) }
    }
}

/// The ground to cover on foot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WanderRules {
    /// Tiles of distance, in all: least and most.
    pub tiles: (u32, u32),
}

impl Default for WanderRules {
    fn default() -> Self {
        Self { tiles: (300, 500) }
    }
}

/// The pieces scattered round one spot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShardRules {
    /// How many: least and most (at most 6).
    pub count: (u32, u32),
    /// How far from the start the spot they lie round is, in tiles: least
    /// and most.
    pub distance: (f32, f32),
    /// How far from that spot each lies, in tiles: least and most.
    pub spread: (f32, f32),
}

impl Default for ShardRules {
    fn default() -> Self {
        Self { count: (4, 6), distance: (42.0, 65.0), spread: (3.0, 9.0) }
    }
}

/// The caged eagle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptiveRules {
    /// How far from the start the cage stands, in tiles: least and most.
    pub distance: (f32, f32),
    /// Seconds beside it without a blow that open it: least and most.
    pub seconds: (u32, u32),
    /// How near counts as beside it, in world units.
    pub radius: f32,
}

impl Default for CaptiveRules {
    fn default() -> Self {
        Self { distance: (38.0, 65.0), seconds: (5, 8), radius: 48.0 }
    }
}

/// The guarded hoard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CacheRules {
    /// How far from the start it lies, in tiles: least and most.
    pub distance: (f32, f32),
    /// The ring round it, in world units: stepping in rouses the guards,
    /// and only kills made from inside count.
    pub radius: f32,
    /// Guards that rise, and so kills that open it: least and most.
    pub guards: (u32, u32),
    /// How far from the hoard its guards rise, in world units: least and
    /// most.
    pub spread: (f32, f32),
}

impl Default for CacheRules {
    fn default() -> Self {
        Self { distance: (38.0, 65.0), radius: 72.0, guards: (8, 14), spread: (20.0, 60.0) }
    }
}

/// The marsh light that leads on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WispRules {
    /// The places it leads through: least and most (at most 5).
    pub hops: (u32, u32),
    /// How far from the start the first is, in tiles: least and most.
    pub distance: (f32, f32),
    /// How far each next is from the last, in tiles: least and most.
    pub step: (f32, f32),
    /// The most it turns aside between two places, in radians.
    pub turn: f32,
}

impl Default for WispRules {
    fn default() -> Self {
        Self { hops: (4, 5), distance: (28.0, 38.0), step: (10.0, 14.0), turn: 1.2 }
    }
}

/// The most common monsters a Splitting elite may break into.
pub const MAX_SPLITS: u32 = 32;

/// How an elite differs from the common monster of its kind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EliteRules {
    /// Seconds of fighting before the elite comes (onto the spawn ring).
    pub arrives_after: f32,
    /// Its health, times its kind's at the difficulty it comes at.
    pub health: f32,
    /// Its size (body and sprite), times its kind's.
    pub size: f32,
    /// The experience it gives, times its kind's.
    pub xp: f32,
    /// A Swift elite's speed, times its kind's.
    pub swift_speed: f32,
    /// Armour a Shielded elite adds to its kind's (taken off every blow).
    pub shield_armor: f32,
    /// Common monsters of its kind a Splitting elite breaks into on death.
    pub splits_into: u32,
}

impl EliteRules {
    /// The elite's stats, from `base` (its kind's at the run's difficulty)
    /// and its `quirk`.
    pub fn spec(&self, base: &MonsterSpec, quirk: EliteTrait) -> MonsterSpec {
        let mut spec = *base;
        spec.max_health *= self.health;
        spec.radius *= self.size;
        spec.xp_reward = (spec.xp_reward as f32 * self.xp).round() as u32;
        match quirk {
            EliteTrait::Swift => spec.speed *= self.swift_speed,
            EliteTrait::Shielded => spec.armor += self.shield_armor,
            EliteTrait::Splitting => {}
        }
        spec
    }

    /// How many common monsters an elite with `quirk` leaves when it dies.
    pub fn splits(&self, quirk: EliteTrait) -> u32 {
        if quirk == EliteTrait::Splitting { self.splits_into } else { 0 }
    }

    fn validate(&self) -> Result<(), TuningError> {
        if self.splits_into > MAX_SPLITS {
            return Err(TuningError(format!(
                "objectives.elite: splits_into must be at most {MAX_SPLITS}, got {}",
                self.splits_into
            )));
        }
        check_numbers(
            "objectives.elite",
            &[
                ("arrives_after", self.arrives_after, false),
                ("health", self.health, true),
                ("size", self.size, true),
                ("xp", self.xp, false),
                ("swift_speed", self.swift_speed, true),
                ("shield_armor", self.shield_armor, false),
            ],
        )
    }
}

/// The shipped objectives file, embedded in every build.
pub const SHIPPED_OBJECTIVES: &str = include_str!("../../../../assets/data/objectives.ron");

impl Default for ObjectiveRules {
    fn default() -> Self {
        Self::shipped()
    }
}

/// Chunks of ground loaded on each side of the start's chunk (on a copy of
/// an endless realm's ground) before anything is placed: ground that is
/// not loaded reads as trees, so a place drawn past it never is walkable.
pub const PLANNING_CHUNKS: i32 = 3;

/// The farthest from the start anything may be placed, in tiles: the
/// ground loaded for planning reaches this far in every direction,
/// wherever in its chunk the start lies.
pub const PLANNING_REACH: f32 = (PLANNING_CHUNKS * CHUNK_SIZE) as f32;

/// Checks a range of tiles runs from a least, 0 or more, to a most no
/// farther than the ground loaded for planning ([`PLANNING_REACH`]).
fn distances(name: &str, (near, far): (f32, f32)) -> Result<(), TuningError> {
    check_numbers(name, &[("least", near, false), ("most", far, false)])?;
    if near > far {
        return Err(TuningError(format!("{name} must run from least to most")));
    }
    if far > PLANNING_REACH {
        return Err(TuningError(format!(
            "{name} must be at most {PLANNING_REACH} tiles (the ground loaded to place things on), got {far}"
        )));
    }
    Ok(())
}

/// Checks a range of counts runs from a least of at least `fewest` to a
/// most.
fn counts(name: &str, (least, most): (u32, u32), fewest: u32) -> Result<(), TuningError> {
    if least < fewest || least > most {
        return Err(TuningError(format!(
            "{name} must be at least {fewest} and run from least to most, got ({least}, {most})"
        )));
    }
    Ok(())
}

impl ObjectiveRules {
    /// The rules every build ships with. Its tests make sure they load.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_OBJECTIVES)
            .unwrap_or_else(|error| panic!("assets/data/objectives.ron: {error}"))
    }

    /// Reads and validates an objectives file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let rules: ObjectiveRules = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        rules.validate()?;
        Ok(rules)
    }

    /// The kinds that can be drawn (weight above 0), in the file's order.
    pub fn pool(&self) -> Vec<(ObjectiveKind, u32)> {
        self.kinds.iter().filter(|entry| entry.weight > 0).map(|entry| (entry.kind, entry.weight)).collect()
    }

    /// These rules as a run in `realm` draws by them: without the kinds
    /// that belong to another realm.
    pub fn in_realm(&self, realm: RealmId) -> Self {
        let mut rules = self.clone();
        rules.kinds.retain(|entry| entry.realm.is_none_or(|home| home == realm));
        rules
    }

    /// The embers an objective done gives a hero at `progress`.
    pub fn reward_embers(&self, progress: &Progress) -> u32 {
        (progress.xp_to_next() as f32 * self.reward).round() as u32
    }

    /// Checks the kinds are distinct and enough for a run, and every range
    /// runs from a least to a most.
    pub fn validate(&self) -> Result<(), TuningError> {
        let mut kinds: Vec<ObjectiveKind> = self.kinds.iter().map(|entry| entry.kind).collect();
        kinds.sort();
        kinds.dedup();
        if kinds.len() != self.kinds.len() {
            return Err(TuningError("objectives: kinds must not repeat".into()));
        }
        // A realm's own kinds are none another can count on.
        let drawable = self.kinds.iter().filter(|entry| entry.weight > 0 && entry.realm.is_none()).count();
        if self.per_run as usize > drawable {
            return Err(TuningError(format!(
                "objectives: per_run is {}, but only {drawable} kinds any realm can draw have a weight above 0",
                self.per_run
            )));
        }
        if self.kinds.iter().map(|entry| u64::from(entry.weight)).sum::<u64>() > u64::from(u16::MAX) {
            return Err(TuningError("objectives: the weights must add up to at most 65535".into()));
        }
        distances("objectives: relic_distance", self.relic_distance)?;
        check_numbers("objectives", &[("apart", self.apart, false)])?;
        if self.relic_tries == 0 {
            return Err(TuningError("objectives: relic_tries must be above 0".into()));
        }
        counts("objectives: hunter_count", self.hunter_count, 1)?;
        distances("objectives: shrine.distance", self.shrine.distance)?;
        counts("objectives: shrine.seconds", self.shrine.seconds, 1)?;
        check_numbers("objectives.shrine", &[("radius", self.shrine.radius, true)])?;
        counts("objectives: beacons.count", self.beacons.count, 1)?;
        if self.beacons.count.1 as usize > MAX_BEACONS {
            return Err(TuningError(format!("objectives: beacons.count must be at most {MAX_BEACONS}")));
        }
        distances("objectives: beacons.distance", self.beacons.distance)?;
        distances("objectives: homecoming.distance", self.homecoming.distance)?;
        check_numbers("objectives.homecoming", &[("radius", self.homecoming.radius, true)])?;
        counts("objectives: untouched_seconds", self.untouched_seconds, 1)?;
        counts("objectives: frenzy.count", self.frenzy.count, 2)?;
        counts("objectives: frenzy.gap", self.frenzy.gap, 1)?;
        counts("objectives: keen_count", self.keen_count, 1)?;
        counts("objectives: reckoning_minutes", self.reckoning_minutes, 1)?;
        counts("objectives: embers", self.embers, 1)?;
        counts("objectives: ascent.level", self.ascent.level, 2)?;
        counts("objectives: ascent.minutes", self.ascent.minutes, 1)?;
        distances("objectives: cull.distance", self.cull.distance)?;
        check_numbers("objectives.cull", &[("radius", self.cull.radius, true)])?;
        counts("objectives: cull.count", self.cull.count, 1)?;
        distances("objectives: sprint.distance", self.sprint.distance)?;
        counts("objectives: sprint.minutes", self.sprint.minutes, 1)?;
        counts("objectives: purge.count", self.purge.count, 1)?;
        counts("objectives: purge.minutes", self.purge.minutes, 1)?;
        counts("objectives: wander.tiles", self.wander.tiles, 1)?;
        counts("objectives: shards.count", self.shards.count, 1)?;
        if self.shards.count.1 as usize > MAX_SHARDS {
            return Err(TuningError(format!("objectives: shards.count must be at most {MAX_SHARDS}")));
        }
        distances("objectives: shards.spread", self.shards.spread)?;
        let (near, far) = self.shards.distance;
        distances("objectives: shards.distance", (near, far))?;
        distances("objectives: shards.distance and spread", (near, far + self.shards.spread.1))?;
        distances("objectives: captive.distance", self.captive.distance)?;
        counts("objectives: captive.seconds", self.captive.seconds, 1)?;
        check_numbers("objectives.captive", &[("radius", self.captive.radius, true)])?;
        distances("objectives: cache.distance", self.cache.distance)?;
        counts("objectives: cache.guards", self.cache.guards, 1)?;
        let (least, most) = self.cache.spread;
        check_numbers(
            "objectives.cache",
            &[("radius", self.cache.radius, true), ("spread", least, false), ("spread", most - least, false)],
        )?;
        counts("objectives: wisp.hops", self.wisp.hops, 1)?;
        if self.wisp.hops.1 as usize > MAX_HOPS {
            return Err(TuningError(format!("objectives: wisp.hops must be at most {MAX_HOPS}")));
        }
        distances("objectives: wisp.distance", self.wisp.distance)?;
        distances("objectives: wisp.step", self.wisp.step)?;
        let farthest = self.wisp.distance.1 + self.wisp.step.1 * (self.wisp.hops.1 - 1) as f32;
        distances("objectives: wisp.distance and every step", (0.0, farthest))?;
        check_numbers("objectives.wisp", &[("turn", self.wisp.turn, false)])?;
        check_numbers("objectives", &[("reward", self.reward, false)])?;
        if self.reward > 10.0 {
            return Err(TuningError(format!("objectives: reward must be at most 10, got {}", self.reward)));
        }
        self.elite.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_rules_load_with_every_kind() {
        let rules = ObjectiveRules::shipped();
        assert_eq!(rules.per_run, 3);
        let kinds: Vec<ObjectiveKind> = rules.pool().into_iter().map(|(kind, _)| kind).collect();
        assert_eq!(kinds, ObjectiveKind::ALL, "every kind can be drawn, in the file's order");
    }

    /// Whatever tile of its chunk the start is on, every tile within
    /// `PLANNING_REACH` of it is loaded for planning, so no place drawn in
    /// range reads as the trees of unloaded ground.
    #[test]
    fn the_planning_reach_lies_on_loaded_ground() {
        let reach = PLANNING_REACH as i32;
        for start in [(0, 0), (CHUNK_SIZE - 1, CHUNK_SIZE - 1), (5, CHUNK_SIZE - 1), (-1, 17)] {
            let mut world = crate::chunk::ChunkedWorld::new(1, 4);
            world.load_around(start.0, start.1, PLANNING_CHUNKS);
            for (dx, dy) in [(-reach, 0), (reach, 0), (0, -reach), (0, reach), (-reach, reach)] {
                let (x, y) = (start.0 + dx, start.1 + dy);
                assert!(
                    world.is_loaded(x.div_euclid(CHUNK_SIZE), y.div_euclid(CHUNK_SIZE)),
                    "{start:?} + {:?}",
                    (dx, dy)
                );
            }
            let past = start.0 - reach - CHUNK_SIZE;
            assert!(!world.is_loaded(past.div_euclid(CHUNK_SIZE), start.1.div_euclid(CHUNK_SIZE)));
        }
    }

    #[test]
    fn the_reward_is_a_share_of_the_next_level() {
        let rules = ObjectiveRules { reward: 0.5, ..ObjectiveRules::shipped() };
        let progress = crate::progression::Progression::shipped().progress();
        assert_eq!(rules.reward_embers(&progress), (progress.xp_to_next() as f32 * 0.5).round() as u32);
        assert_eq!(ObjectiveRules { reward: 0.0, ..rules }.reward_embers(&progress), 0);
    }

    #[test]
    fn malformed_files_are_refused_with_a_clear_error() {
        let refused = |from: &str, to: &str| {
            let text = SHIPPED_OBJECTIVES.replace(from, to);
            assert_ne!(text, SHIPPED_OBJECTIVES, "{from}");
            ObjectiveRules::from_ron(&text).unwrap_err().0
        };
        assert!(refused("(kind: Hunter,", "(kind: Relic,").contains("repeat"));
        assert!(refused("per_run: 3", "per_run: 20").contains("per_run"));
        assert!(
            refused("relic_distance: (45.0, 70.0)", "relic_distance: (80.0, 70.0)")
                .contains("relic_distance")
        );
        assert!(refused("relic_distance: (45.0, 70.0)", "relic_distance: (-1.0, 40.0)").contains("least"));
        assert!(refused("relic_tries: 32", "relic_tries: 0").contains("relic_tries"));
        assert!(refused("hunter_count: (20, 40)", "hunter_count: (0, 40)").contains("hunter_count"));
        assert!(refused("hunter_count: (20, 40)", "hunter_count: (41, 40)").contains("hunter_count"));
        assert!(
            ObjectiveRules::from_ron(&SHIPPED_OBJECTIVES.replace("per_run: 3", "per_run: 3, boss: 1"))
                .is_err()
        );
        assert!(refused("radius: 40.0", "radius: 0.0").contains("radius"));
        assert!(refused("seconds: (10, 20)", "seconds: (0, 20)").contains("shrine.seconds"));
        assert!(refused("count: (2, 4)", "count: (2, 5)").contains("beacons.count"));
        assert!(refused("count: (2, 4)", "count: (0, 4)").contains("beacons.count"));
        assert!(refused("distance: (32.0, 55.0)", "distance: (55.0, 32.0)").contains("beacons.distance"));
        assert!(refused("distance: (32.0, 55.0)", "distance: (32.0, 97.0)").contains("at most 96 tiles"));
        assert!(
            refused("relic_distance: (45.0, 70.0)", "relic_distance: (25.0, 200.0)")
                .contains("relic_distance must be at most 96")
        );
        assert!(
            ObjectiveRules::from_ron(
                &SHIPPED_OBJECTIVES.replace("relic_distance: (45.0, 70.0)", "relic_distance: (25.0, 96.0)")
            )
            .is_ok(),
            "the planning reach itself is fine"
        );
        assert!(refused("radius: 32.0", "radius: -1.0").contains("radius"));
        assert!(refused("untouched_seconds: (25, 45)", "untouched_seconds: (45, 25)").contains("untouched"));
        assert!(refused("gap: (2, 3)", "gap: (0, 3)").contains("frenzy.gap"));
        assert!(refused("count: (15, 30)", "count: (1, 30)").contains("frenzy.count"));
        assert!(refused("keen_count: (10, 20)", "keen_count: (0, 20)").contains("keen_count"));
        assert!(refused("reckoning_minutes: (5, 8)", "reckoning_minutes: (0, 8)").contains("reckoning"));
        assert!(refused("embers: (200, 400)", "embers: (400, 200)").contains("embers"));
        assert!(refused("level: (7, 10)", "level: (1, 10)").contains("ascent.level"));
        assert!(refused("reward: 0.25", "reward: -0.25").contains("reward"));
        assert!(refused("reward: 0.25", "reward: 11.0").contains("reward"));
        assert!(refused("weight: 3)", "weight: 70000)").contains("weights"));
        assert!(refused("health: 6.0", "health: 0.0").contains("health"));
        assert!(refused("arrives_after: 30.0", "arrives_after: -1.0").contains("arrives_after"));
        assert!(refused("swift_speed: 1.6", "swift_speed: inf").contains("swift_speed"));
        assert!(refused("splits_into: 3", "splits_into: 33").contains("splits_into"));
        assert!(refused("distance: (40.0, 62.0)", "distance: (62.0, 40.0)").contains("cull.distance"));
        assert!(refused("radius: 64.0", "radius: 0.0").contains("cull"));
        assert!(refused("count: (15, 25)", "count: (0, 25)").contains("cull.count"));
        assert!(refused("distance: (65.0, 90.0)", "distance: (32.0, 97.0)").contains("sprint.distance"));
        assert!(refused("minutes: (1, 2)", "minutes: (0, 2)").contains("sprint.minutes"));
        assert!(refused("count: (10, 18)", "count: (18, 10)").contains("purge.count"));
        assert!(refused("(10, 18), minutes: (5, 8)", "(10, 18), minutes: (0, 8)").contains("purge.minutes"));
        assert!(refused("tiles: (300, 500)", "tiles: (0, 500)").contains("wander.tiles"));
        assert!(refused("count: (4, 6)", "count: (4, 7)").contains("shards.count"));
        assert!(refused("spread: (3.0, 9.0)", "spread: (3.0, 40.0)").contains("shards.distance and spread"));
        assert!(refused("seconds: (5, 8)", "seconds: (0, 8)").contains("captive.seconds"));
        assert!(refused("guards: (8, 14)", "guards: (14, 8)").contains("cache.guards"));
        assert!(refused("spread: (20.0, 60.0)", "spread: (60.0, 20.0)").contains("spread"));
        assert!(refused("hops: (4, 5)", "hops: (4, 6)").contains("wisp.hops"));
        assert!(refused("step: (10.0, 14.0)", "step: (7.0, 20.0)").contains("every step"));
    }

    #[test]
    fn a_realms_own_kind_is_drawn_there_and_nowhere_else() {
        let rules = ObjectiveRules::shipped();
        let has = |realm| rules.in_realm(realm).pool().iter().any(|(kind, _)| *kind == ObjectiveKind::Wisp);
        for &realm in RealmId::ALL {
            assert_eq!(has(realm), realm == RealmId::Marsh, "{realm:?}");
            assert!(rules.in_realm(realm).validate().is_ok());
        }
    }

    /// A file from before the Cull, Sprint, Purge and Wander kinds (#371)
    /// still loads: their blocks take the shipped numbers, and with no
    /// weight they are never drawn.
    #[test]
    fn an_older_file_without_the_newer_kinds_still_loads() {
        let start = SHIPPED_OBJECTIVES.find("    cull:").expect("the cull block");
        let end = SHIPPED_OBJECTIVES.find("    reward:").expect("the reward");
        let mut older = SHIPPED_OBJECTIVES[..start].to_owned() + &SHIPPED_OBJECTIVES[end..];
        for kind in ["Cull", "Sprint", "Purge", "Wander", "Shards", "Captive", "Cache", "Wisp"] {
            let entry = SHIPPED_OBJECTIVES
                .lines()
                .find(|line| line.contains(&format!("(kind: {kind},")))
                .expect("its weight");
            older = older.replace(&format!("{entry}\n"), "");
        }
        let rules = ObjectiveRules::from_ron(&older).unwrap();
        let shipped = ObjectiveRules::shipped();
        assert_eq!(rules.cull, CullRules::default());
        assert_eq!(rules.purge, PurgeRules::default());
        assert_eq!(
            (&shipped.shards, &shipped.captive, &shipped.cache, &shipped.wisp),
            (&rules.shards, &rules.captive, &rules.cache, &rules.wisp)
        );
        assert_eq!(rules.pool().len(), 12);
        assert_eq!(
            (&shipped.cull, &shipped.sprint, &shipped.purge, &shipped.wander),
            (&rules.cull, &rules.sprint, &rules.purge, &rules.wander),
            "the shipped numbers are the defaults"
        );
    }

    #[test]
    fn kinds_left_at_weight_0_are_not_enough_for_a_run() {
        let mut rules = ObjectiveRules::shipped();
        for entry in rules.kinds.iter_mut().skip(2) {
            entry.weight = 0;
        }
        assert!(rules.validate().unwrap_err().0.contains("per_run"));
        rules.per_run = 2;
        assert_eq!(rules.validate(), Ok(()));
    }

    fn goblin() -> MonsterSpec {
        crate::bestiary::Bestiary::shipped().monster(crate::bestiary::MonsterKind::Goblin, 1.0)
    }

    #[test]
    fn an_elite_is_tougher_and_larger_than_its_kind_and_its_quirk_shows() {
        let rules = ObjectiveRules::shipped().elite;
        let base = goblin();
        for quirk in EliteTrait::ALL {
            let elite = rules.spec(&base, quirk);
            assert_eq!(elite.kind, base.kind);
            assert_eq!(elite.max_health, base.max_health * rules.health);
            assert_eq!(elite.radius, base.radius * rules.size);
            assert!(elite.xp_reward > base.xp_reward);
            assert_eq!(elite.speed > base.speed, quirk == EliteTrait::Swift, "{quirk:?}");
            assert_eq!(elite.armor > base.armor, quirk == EliteTrait::Shielded, "{quirk:?}");
            assert_eq!(rules.splits(quirk) > 0, quirk == EliteTrait::Splitting, "{quirk:?}");
        }
    }
}
