//! Run objectives: three short side goals drawn at random when a run
//! starts (recover a relic, slay an elite, hunt a kind of monster), and
//! how a run's kills and finds move them on.
//!
//! The numbers are data: [`ObjectiveRules`] is read from
//! `assets/data/objectives.ron`, which every build embeds. The draw is pure
//! ([`ObjectivePlanner::roll`]): the same rules, roster, ground and random
//! source always give the same objectives.

use serde::{Deserialize, Serialize};

use crate::bestiary::{MonsterKind, MonsterSpec};
use crate::ports::RandomSource;
use crate::tuning::{TuningError, check_numbers};
use crate::world::{TileSource, WorldMap};

/// The kinds of objective a run can draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ObjectiveKind {
    /// Walk over a relic placed some way from the start.
    Relic,
    /// Slay one named, larger monster.
    Elite,
    /// Kill a number of one kind of monster.
    Hunter,
}

/// The extra trait that sets an elite apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EliteTrait {
    /// Moves faster than its kind.
    Swift,
    /// Splits in two when it dies.
    Splitting,
    /// Shrugs off part of every blow.
    Shielded,
}

impl EliteTrait {
    pub const ALL: [EliteTrait; 3] = [EliteTrait::Swift, EliteTrait::Splitting, EliteTrait::Shielded];
}

/// One objective, as drawn for a run.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Objective {
    /// A relic lies on the tile `at` (grid coordinates).
    Relic { at: (i32, i32) },
    /// An elite of `kind`, with `quirk`, must be slain.
    Elite { kind: MonsterKind, quirk: EliteTrait },
    /// `count` monsters of `kind` must be slain.
    Hunter { kind: MonsterKind, count: u32 },
}

impl Objective {
    pub fn kind(&self) -> ObjectiveKind {
        match self {
            Objective::Relic { .. } => ObjectiveKind::Relic,
            Objective::Elite { .. } => ObjectiveKind::Elite,
            Objective::Hunter { .. } => ObjectiveKind::Hunter,
        }
    }

    /// How much progress completes it.
    pub fn goal(&self) -> u32 {
        match self {
            Objective::Hunter { count, .. } => *count,
            Objective::Relic { .. } | Objective::Elite { .. } => 1,
        }
    }
}

/// Something that happened in a run that can move an objective on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectiveEvent {
    /// A monster of `kind` died; `elite` when it was the run's elite.
    Slain { kind: MonsterKind, elite: bool },
    /// The hero walked over the relic.
    RelicTaken,
}

/// An objective and how far the run has got with it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ObjectiveState {
    pub objective: Objective,
    pub progress: u32,
}

impl ObjectiveState {
    pub fn new(objective: Objective) -> Self {
        Self { objective, progress: 0 }
    }

    pub fn is_done(&self) -> bool {
        self.progress >= self.objective.goal()
    }

    /// Moves the objective on by `event`. Returns `true` when this event
    /// completed it; a completed objective takes no more progress.
    pub fn record(&mut self, event: ObjectiveEvent) -> bool {
        if self.is_done() {
            return false;
        }
        let counts = match (self.objective, event) {
            (Objective::Relic { .. }, ObjectiveEvent::RelicTaken) => true,
            (Objective::Elite { kind, .. }, ObjectiveEvent::Slain { kind: slain, elite: true }) => {
                kind == slain
            }
            (Objective::Hunter { kind, .. }, ObjectiveEvent::Slain { kind: slain, .. }) => kind == slain,
            _ => false,
        };
        if counts {
            self.progress += 1;
        }
        counts && self.is_done()
    }
}

/// A run's objectives, in the order they were drawn.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RunObjectives(pub Vec<ObjectiveState>);

impl RunObjectives {
    /// Moves every objective on by `event`; returns the indices of those it
    /// completed.
    pub fn record(&mut self, event: ObjectiveEvent) -> Vec<usize> {
        self.0
            .iter_mut()
            .enumerate()
            .filter_map(|(index, state)| state.record(event).then_some(index))
            .collect()
    }

    /// How many are done.
    pub fn completed(&self) -> u32 {
        self.0.iter().filter(|state| state.is_done()).count() as u32
    }

    /// The tile of the relic still to be found, if the run has one.
    pub fn open_relic(&self) -> Option<(i32, i32)> {
        self.0.iter().find_map(|state| match state.objective {
            Objective::Relic { at } if !state.is_done() => Some(at),
            _ => None,
        })
    }

    /// Whether the run drew any and every one is done.
    pub fn all_done(&self) -> bool {
        !self.0.is_empty() && self.0.iter().all(ObjectiveState::is_done)
    }
}

/// How objectives are drawn, as read from `assets/data/objectives.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectiveRules {
    /// The kinds a run draws from.
    pub kinds: Vec<ObjectiveKind>,
    /// How many a run draws, each of a different kind.
    pub per_run: u32,
    /// How far from the start a relic lies, in tiles: least and most.
    pub relic_distance: (f32, f32),
    /// Spots tried for a relic before it settles for the start.
    pub relic_tries: u32,
    /// How many monsters a Hunter objective asks for: least and most.
    pub hunter_count: (u32, u32),
    /// What sets an elite apart from its kind, and when it comes.
    pub elite: EliteRules,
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
pub const SHIPPED_OBJECTIVES: &str = include_str!("../../../assets/data/objectives.ron");

impl Default for ObjectiveRules {
    fn default() -> Self {
        Self::shipped()
    }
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

    /// Checks the kinds are distinct and enough for a run, and every range
    /// runs from a least to a most.
    pub fn validate(&self) -> Result<(), TuningError> {
        let mut kinds = self.kinds.clone();
        kinds.sort();
        kinds.dedup();
        if kinds.len() != self.kinds.len() {
            return Err(TuningError("objectives: kinds must not repeat".into()));
        }
        if self.per_run as usize > self.kinds.len() {
            return Err(TuningError(format!(
                "objectives: per_run is {}, but only {} kinds are listed",
                self.per_run,
                self.kinds.len()
            )));
        }
        let (near, far) = self.relic_distance;
        check_numbers("objectives.relic_distance", &[("least", near, false), ("most", far, false)])?;
        if near > far {
            return Err(TuningError("objectives: relic_distance must run from least to most".into()));
        }
        if self.relic_tries == 0 {
            return Err(TuningError("objectives: relic_tries must be above 0".into()));
        }
        let (fewest, most) = self.hunter_count;
        if fewest == 0 || fewest > most {
            return Err(TuningError(
                "objectives: hunter_count must be above 0 and run from least to most".into(),
            ));
        }
        self.elite.validate()
    }
}

/// Draws a run's objectives.
pub struct ObjectivePlanner;

impl ObjectivePlanner {
    /// Draws `rules.per_run` objectives of different kinds. Elites and
    /// hunts pick from `monsters` (the realm's roster; with none, those
    /// kinds are left out). A relic lies on walkable ground of `ground`,
    /// `rules.relic_distance` tiles from the start; if no spot tried is
    /// walkable, the relic is left out too.
    pub fn roll(
        rules: &ObjectiveRules,
        monsters: &[MonsterKind],
        ground: &dyn TileSource,
        rng: &mut dyn RandomSource,
    ) -> RunObjectives {
        let mut kinds = rules.kinds.clone();
        let mut drawn = Vec::new();
        while drawn.len() < rules.per_run as usize && !kinds.is_empty() {
            let kind = kinds.remove(rng.index(kinds.len()));
            let objective = match kind {
                ObjectiveKind::Relic => Self::place_relic(rules, ground, rng),
                ObjectiveKind::Elite if !monsters.is_empty() => Some(Objective::Elite {
                    kind: monsters[rng.index(monsters.len())],
                    quirk: EliteTrait::ALL[rng.index(EliteTrait::ALL.len())],
                }),
                ObjectiveKind::Hunter if !monsters.is_empty() => {
                    let kind = monsters[rng.index(monsters.len())];
                    let (fewest, most) = rules.hunter_count;
                    let count = fewest + rng.index((most - fewest + 1) as usize) as u32;
                    Some(Objective::Hunter { kind, count })
                }
                ObjectiveKind::Elite | ObjectiveKind::Hunter => None,
            };
            drawn.extend(objective.map(ObjectiveState::new));
        }
        RunObjectives(drawn)
    }

    fn place_relic(
        rules: &ObjectiveRules,
        ground: &dyn TileSource,
        rng: &mut dyn RandomSource,
    ) -> Option<Objective> {
        let (sx, sy) = WorldMap::tile_coords(ground.spawn_point().0, ground.spawn_point().1);
        let (near, far) = rules.relic_distance;
        (0..rules.relic_tries).find_map(|_| {
            let angle = rng.range(0.0, std::f32::consts::TAU);
            let distance = rng.range(near, far);
            let at =
                (sx + (angle.cos() * distance).round() as i32, sy + (angle.sin() * distance).round() as i32);
            ground.tile(at.0, at.1).is_walkable().then_some(Objective::Relic { at })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::TestRng;
    use crate::world::Tile;

    const MONSTERS: [MonsterKind; 3] = [MonsterKind::Slime, MonsterKind::Bat, MonsterKind::Goblin];

    fn meadow(size: u32) -> WorldMap {
        WorldMap::from_tiles(size, size, vec![Tile::Grass; (size * size) as usize])
    }

    fn roll(seed: u64) -> RunObjectives {
        ObjectivePlanner::roll(&ObjectiveRules::shipped(), &MONSTERS, &meadow(128), &mut TestRng(seed))
    }

    #[test]
    fn the_shipped_rules_load() {
        let rules = ObjectiveRules::shipped();
        assert_eq!(rules.per_run, 3);
        assert_eq!(rules.kinds, [ObjectiveKind::Relic, ObjectiveKind::Elite, ObjectiveKind::Hunter]);
    }

    #[test]
    fn a_run_draws_three_objectives_of_different_kinds() {
        for seed in 1..50 {
            let objectives = roll(seed);
            let mut kinds: Vec<_> = objectives.0.iter().map(|state| state.objective.kind()).collect();
            assert_eq!(kinds.len(), 3, "seed {seed}");
            kinds.sort();
            kinds.dedup();
            assert_eq!(kinds.len(), 3, "seed {seed}: a kind repeats");
            assert_eq!(objectives.completed(), 0);
        }
    }

    #[test]
    fn the_draw_is_the_same_for_the_same_seed_and_varies_between_seeds() {
        assert_eq!(roll(7), roll(7));
        let orders: std::collections::BTreeSet<Vec<ObjectiveKind>> =
            (1..40).map(|seed| roll(seed).0.iter().map(|state| state.objective.kind()).collect()).collect();
        assert!(orders.len() > 1, "the order never changes");
    }

    #[test]
    fn numbers_stay_within_the_rules() {
        let rules = ObjectiveRules::shipped();
        let map = meadow(128);
        let (sx, sy) = WorldMap::tile_coords(map.spawn_point().0, map.spawn_point().1);
        for seed in 1..200 {
            for state in roll(seed).0 {
                match state.objective {
                    Objective::Relic { at } => {
                        let distance = (((at.0 - sx).pow(2) + (at.1 - sy).pow(2)) as f32).sqrt();
                        assert!(distance >= rules.relic_distance.0 - 1.0, "{distance}");
                        assert!(distance <= rules.relic_distance.1 + 1.0, "{distance}");
                    }
                    Objective::Hunter { kind, count } => {
                        assert!(MONSTERS.contains(&kind));
                        assert!((rules.hunter_count.0..=rules.hunter_count.1).contains(&count), "{count}");
                    }
                    Objective::Elite { kind, .. } => assert!(MONSTERS.contains(&kind)),
                }
            }
        }
    }

    #[test]
    fn a_relic_lands_only_on_walkable_ground() {
        // A lake with a dry ring around the start: only the ring can hold it.
        let size = 128;
        let centre = (size / 2) as i32;
        let tiles = (0..size * size)
            .map(|i| {
                let (x, y) = ((i % size) as i32 - centre, (i / size) as i32 - centre);
                let distance = ((x * x + y * y) as f32).sqrt();
                if distance < 3.0 || (30.0..34.0).contains(&distance) { Tile::Grass } else { Tile::Water }
            })
            .collect();
        let map = WorldMap::from_tiles(size, size, tiles);
        let rules = ObjectiveRules { relic_tries: 400, ..ObjectiveRules::shipped() };
        for seed in 1..30 {
            let objectives = ObjectivePlanner::roll(&rules, &MONSTERS, &map, &mut TestRng(seed));
            let relic = objectives.0.iter().find_map(|state| match state.objective {
                Objective::Relic { at } => Some(at),
                _ => None,
            });
            let at = relic.expect("the ring has room");
            assert!(map.tile(at.0, at.1).is_walkable(), "seed {seed}: {at:?}");
        }
        // All water: the relic is left out rather than drowned.
        let lake = WorldMap::from_tiles(size, size, vec![Tile::Water; (size * size) as usize]);
        let objectives = ObjectivePlanner::roll(&rules, &MONSTERS, &lake, &mut TestRng(3));
        assert!(objectives.0.iter().all(|state| state.objective.kind() != ObjectiveKind::Relic));
        assert_eq!(objectives.0.len(), 2);
    }

    #[test]
    fn without_a_roster_only_the_relic_is_drawn() {
        let objectives =
            ObjectivePlanner::roll(&ObjectiveRules::shipped(), &[], &meadow(128), &mut TestRng(5));
        let kinds: Vec<_> = objectives.0.iter().map(|state| state.objective.kind()).collect();
        assert_eq!(kinds, [ObjectiveKind::Relic]);
    }

    #[test]
    fn kills_and_finds_move_the_right_objectives_on() {
        let mut objectives = RunObjectives(vec![
            ObjectiveState::new(Objective::Relic { at: (40, 0) }),
            ObjectiveState::new(Objective::Elite { kind: MonsterKind::Goblin, quirk: EliteTrait::Swift }),
            ObjectiveState::new(Objective::Hunter { kind: MonsterKind::Slime, count: 2 }),
        ]);
        let slime = ObjectiveEvent::Slain { kind: MonsterKind::Slime, elite: false };
        let goblin = ObjectiveEvent::Slain { kind: MonsterKind::Goblin, elite: false };
        assert!(objectives.record(goblin).is_empty(), "a common goblin is no elite");
        assert!(objectives.record(slime).is_empty());
        assert_eq!(objectives.0[2].progress, 1);
        assert_eq!(objectives.record(slime), [2]);
        assert!(objectives.record(slime).is_empty(), "a finished hunt takes no more");
        assert_eq!(objectives.0[2].progress, 2);
        assert!(!objectives.all_done());
        assert_eq!(objectives.record(ObjectiveEvent::Slain { kind: MonsterKind::Goblin, elite: true }), [1]);
        assert_eq!(objectives.open_relic(), Some((40, 0)));
        assert_eq!(objectives.record(ObjectiveEvent::RelicTaken), [0]);
        assert_eq!(objectives.open_relic(), None, "a found relic is gone");
        assert_eq!(objectives.completed(), 3);
        assert!(objectives.all_done());
        assert!(!RunObjectives::default().all_done());
    }

    #[test]
    fn an_elite_hunted_kind_counts_for_the_hunt_too() {
        let mut objectives = RunObjectives(vec![
            ObjectiveState::new(Objective::Elite { kind: MonsterKind::Bat, quirk: EliteTrait::Shielded }),
            ObjectiveState::new(Objective::Hunter { kind: MonsterKind::Bat, count: 1 }),
        ]);
        assert_eq!(objectives.record(ObjectiveEvent::Slain { kind: MonsterKind::Bat, elite: true }), [0, 1]);
    }

    #[test]
    fn malformed_files_are_refused_with_a_clear_error() {
        let refused = |from: &str, to: &str| {
            let text = SHIPPED_OBJECTIVES.replace(from, to);
            assert_ne!(text, SHIPPED_OBJECTIVES, "{from}");
            ObjectiveRules::from_ron(&text).unwrap_err().0
        };
        assert!(refused("[Relic, Elite, Hunter]", "[Relic, Relic, Hunter]").contains("repeat"));
        assert!(refused("per_run: 3", "per_run: 4").contains("per_run"));
        assert!(
            refused("relic_distance: (25.0, 40.0)", "relic_distance: (50.0, 40.0)")
                .contains("relic_distance")
        );
        assert!(refused("relic_distance: (25.0, 40.0)", "relic_distance: (-1.0, 40.0)").contains("least"));
        assert!(refused("relic_tries: 32", "relic_tries: 0").contains("relic_tries"));
        assert!(refused("hunter_count: (20, 40)", "hunter_count: (0, 40)").contains("hunter_count"));
        assert!(refused("hunter_count: (20, 40)", "hunter_count: (41, 40)").contains("hunter_count"));
        assert!(
            ObjectiveRules::from_ron(&SHIPPED_OBJECTIVES.replace("per_run: 3", "per_run: 3, boss: 1"))
                .is_err()
        );
        assert!(refused("health: 6.0", "health: 0.0").contains("health"));
        assert!(refused("arrives_after: 30.0", "arrives_after: -1.0").contains("arrives_after"));
        assert!(refused("swift_speed: 1.6", "swift_speed: inf").contains("swift_speed"));
        assert!(refused("splits_into: 3", "splits_into: 33").contains("splits_into"));
    }

    fn goblin() -> MonsterSpec {
        crate::bestiary::Bestiary::shipped().monster(MonsterKind::Goblin, 1.0)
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
