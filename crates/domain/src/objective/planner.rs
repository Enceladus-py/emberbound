//! Drawing a run's objectives.

use super::{
    EliteTrait, MAX_BEACONS, MAX_HOPS, MAX_SHARDS, Objective, ObjectiveKind, ObjectiveRules, ObjectiveState,
    RunObjectives,
};
use crate::bestiary::MonsterKind;
use crate::math;
use crate::ports::RandomSource;
use crate::world::{TileSource, WorldMap};

/// Draws a run's objectives.
pub struct ObjectivePlanner;

/// A whole number from `least` to `most`, both included.
fn between(rng: &mut dyn RandomSource, (least, most): (u32, u32)) -> u32 {
    least + rng.index((most.saturating_sub(least) + 1) as usize) as u32
}

/// Whether `at` lies `apart` tiles or more from each of `taken`.
pub(crate) fn clear_of(taken: &[(i32, i32)], at: (i32, i32), apart: f32) -> bool {
    taken.iter().all(|other| math::hypot((other.0 - at.0) as f32, (other.1 - at.1) as f32) >= apart)
}

impl ObjectivePlanner {
    /// Draws `rules.per_run` objectives of different kinds, each kind with
    /// its weight among those left, then its numbers and one of its titles.
    /// Elites, hunts, purges and a hoard's guards pick from `monsters` (the realm's roster;
    /// with none, those kinds are left out). Things placed on the ground (a
    /// relic, a shrine, beacons, the ember, a Cull's ring, a Sprint's stone,
    /// shards, a cage, a hoard, a marsh light) lie on walkable ground of
    /// `ground`, at their distance from the start; if no spot tried is
    /// walkable, that objective is left out too, and the draw goes on.
    pub fn roll(
        rules: &ObjectiveRules,
        monsters: &[MonsterKind],
        ground: &dyn TileSource,
        rng: &mut dyn RandomSource,
    ) -> RunObjectives {
        let mut pool = rules.pool();
        let mut drawn = Vec::new();
        while drawn.len() < rules.per_run as usize && !pool.is_empty() {
            let total: u32 = pool.iter().map(|(_, weight)| weight).sum();
            let mut pick = rng.index(total as usize) as u32;
            let index = pool
                .iter()
                .position(|&(_, weight)| {
                    if pick < weight {
                        true
                    } else {
                        pick -= weight;
                        false
                    }
                })
                .unwrap_or(pool.len() - 1);
            let (kind, _) = pool.remove(index);
            drawn.extend(Self::apart(kind, rules, monsters, ground, rng, &drawn));
        }
        RunObjectives(drawn)
    }

    /// Draws exactly `kinds`, in that order, each with its numbers and one
    /// of its titles, as [`ObjectivePlanner::roll`] would draw it; a kind
    /// this run can't have (nothing to hunt, no walkable ground for what
    /// it places) is left out. Weights and `per_run` play no part: the
    /// caller (a daily challenge's orders, say) has already chosen.
    pub fn roll_kinds(
        rules: &ObjectiveRules,
        monsters: &[MonsterKind],
        ground: &dyn TileSource,
        rng: &mut dyn RandomSource,
        kinds: &[ObjectiveKind],
    ) -> RunObjectives {
        let mut drawn = Vec::new();
        for &kind in kinds {
            drawn.extend(Self::apart(kind, rules, monsters, ground, rng, &drawn));
        }
        RunObjectives(drawn)
    }

    /// An objective of `kind` whose places lie `rules.apart` tiles or more
    /// from those of the ones `drawn` before it, or, if none of
    /// `rules.relic_tries` draws does, the last of them.
    fn apart(
        kind: ObjectiveKind,
        rules: &ObjectiveRules,
        monsters: &[MonsterKind],
        ground: &dyn TileSource,
        rng: &mut dyn RandomSource,
        drawn: &[ObjectiveState],
    ) -> Option<ObjectiveState> {
        let taken: Vec<(i32, i32)> =
            drawn.iter().flat_map(ObjectiveState::places).map(|place| place.tile()).collect();
        let mut last = None;
        for _ in 0..rules.relic_tries {
            let state = Self::titled(kind, rules, monsters, ground, rng)?;
            if state.places().iter().all(|place| clear_of(&taken, place.tile(), rules.apart)) {
                return Some(state);
            }
            last = Some(state);
        }
        last
    }

    /// One objective of `kind` with its numbers, then one of its titles,
    /// or `None` when this run can't have one.
    fn titled(
        kind: ObjectiveKind,
        rules: &ObjectiveRules,
        monsters: &[MonsterKind],
        ground: &dyn TileSource,
        rng: &mut dyn RandomSource,
    ) -> Option<ObjectiveState> {
        let objective = Self::draw(kind, rules, monsters, ground, rng)?;
        let title = rng.index(kind.titles() as usize) as u8;
        Some(ObjectiveState { title, ..ObjectiveState::new(objective) })
    }

    /// One objective of `kind`, or `None` when this run can't have one.
    fn draw(
        kind: ObjectiveKind,
        rules: &ObjectiveRules,
        monsters: &[MonsterKind],
        ground: &dyn TileSource,
        rng: &mut dyn RandomSource,
    ) -> Option<Objective> {
        let start = WorldMap::tile_coords(ground.spawn_point().0, ground.spawn_point().1);
        let tau = std::f32::consts::TAU;
        Some(match kind {
            ObjectiveKind::Relic => {
                Objective::Relic { at: Self::place(rules, ground, rng, rules.relic_distance, (0.0, tau))? }
            }
            ObjectiveKind::Elite | ObjectiveKind::Hunter | ObjectiveKind::Purge | ObjectiveKind::Cache
                if monsters.is_empty() =>
            {
                return None;
            }
            ObjectiveKind::Elite => Objective::Elite {
                kind: monsters[rng.index(monsters.len())],
                quirk: EliteTrait::ALL[rng.index(EliteTrait::ALL.len())],
            },
            ObjectiveKind::Hunter => Objective::Hunter {
                kind: monsters[rng.index(monsters.len())],
                count: between(rng, rules.hunter_count),
            },
            ObjectiveKind::Shrine => Objective::Shrine {
                at: Self::place(rules, ground, rng, rules.shrine.distance, (0.0, tau))?,
                seconds: between(rng, rules.shrine.seconds),
                radius: rules.shrine.radius,
            },
            ObjectiveKind::Beacons => {
                // Spread round the start: each in its own slice of the circle.
                let count = between(rng, rules.beacons.count).clamp(1, MAX_BEACONS as u32);
                let slice = tau / count as f32;
                let offset = rng.range(0.0, tau);
                let mut at = [start; MAX_BEACONS];
                for (index, tile) in at.iter_mut().enumerate().take(count as usize) {
                    let from = offset + slice * index as f32;
                    *tile = Self::place(rules, ground, rng, rules.beacons.distance, (from, from + slice))?;
                }
                Objective::Beacons { at, count }
            }
            ObjectiveKind::Homecoming => Objective::Homecoming {
                ember: Self::place(rules, ground, rng, rules.homecoming.distance, (0.0, tau))?,
                home: start,
                radius: rules.homecoming.radius,
            },
            ObjectiveKind::Untouched => {
                Objective::Untouched { seconds: between(rng, rules.untouched_seconds) }
            }
            ObjectiveKind::Frenzy => Objective::Frenzy {
                count: between(rng, rules.frenzy.count),
                gap: between(rng, rules.frenzy.gap),
            },
            ObjectiveKind::Keen => Objective::Keen { count: between(rng, rules.keen_count) },
            ObjectiveKind::Reckoning => {
                Objective::Reckoning { minutes: between(rng, rules.reckoning_minutes) }
            }
            ObjectiveKind::Embers => Objective::Embers { amount: between(rng, rules.embers) },
            ObjectiveKind::Ascent => Objective::Ascent {
                level: between(rng, rules.ascent.level),
                minutes: between(rng, rules.ascent.minutes),
            },
            ObjectiveKind::Cull => Objective::Cull {
                at: Self::place(rules, ground, rng, rules.cull.distance, (0.0, tau))?,
                radius: rules.cull.radius,
                count: between(rng, rules.cull.count),
            },
            ObjectiveKind::Sprint => Objective::Sprint {
                at: Self::place(rules, ground, rng, rules.sprint.distance, (0.0, tau))?,
                minutes: between(rng, rules.sprint.minutes),
            },
            ObjectiveKind::Purge => Objective::Purge {
                kind: monsters[rng.index(monsters.len())],
                count: between(rng, rules.purge.count),
                minutes: between(rng, rules.purge.minutes),
            },
            ObjectiveKind::Wander => Objective::Wander { tiles: between(rng, rules.wander.tiles) },
            ObjectiveKind::Shards => {
                // Round one spot some way off, each in its own slice of the
                // circle: one found, the rest are not far.
                let count = between(rng, rules.shards.count).clamp(1, MAX_SHARDS as u32);
                let middle = Self::place(rules, ground, rng, rules.shards.distance, (0.0, tau))?;
                let slice = tau / count as f32;
                let mut at = [middle; MAX_SHARDS];
                for (index, tile) in at.iter_mut().enumerate().take(count as usize) {
                    let from = slice * index as f32;
                    let slice = (from, from + slice);
                    *tile = Self::place_round(rules, ground, rng, middle, rules.shards.spread, slice)?;
                }
                Objective::Shards { at, count }
            }
            ObjectiveKind::Captive => Objective::Captive {
                at: Self::place(rules, ground, rng, rules.captive.distance, (0.0, tau))?,
                radius: rules.captive.radius,
                seconds: between(rng, rules.captive.seconds),
            },
            ObjectiveKind::Cache => Objective::Cache {
                at: Self::place(rules, ground, rng, rules.cache.distance, (0.0, tau))?,
                radius: rules.cache.radius,
                kind: monsters[rng.index(monsters.len())],
                count: between(rng, rules.cache.guards),
            },
            ObjectiveKind::Wisp => {
                let count = between(rng, rules.wisp.hops).clamp(1, MAX_HOPS as u32);
                let mut heading = rng.range(0.0, tau);
                let mut at = [start; MAX_HOPS];
                let mut last = start;
                for (index, tile) in at.iter_mut().enumerate().take(count as usize) {
                    let distance = if index == 0 { rules.wisp.distance } else { rules.wisp.step };
                    let way = (heading - rules.wisp.turn, heading + rules.wisp.turn);
                    *tile = Self::place_round(rules, ground, rng, last, distance, way)?;
                    heading = math::atan2((tile.1 - last.1) as f32, (tile.0 - last.0) as f32);
                    last = *tile;
                }
                Objective::Wisp { at, count }
            }
        })
    }

    /// A walkable tile `distance` tiles from the start (least and most), in
    /// a direction within `angles` (radians), or `None` if none of
    /// `rules.relic_tries` spots tried is walkable.
    fn place(
        rules: &ObjectiveRules,
        ground: &dyn TileSource,
        rng: &mut dyn RandomSource,
        distance: (f32, f32),
        angles: (f32, f32),
    ) -> Option<(i32, i32)> {
        let start = WorldMap::tile_coords(ground.spawn_point().0, ground.spawn_point().1);
        Self::place_round(rules, ground, rng, start, distance, angles)
    }

    /// Like [`ObjectivePlanner::place`], from the tile `(sx, sy)` rather
    /// than the start.
    fn place_round(
        rules: &ObjectiveRules,
        ground: &dyn TileSource,
        rng: &mut dyn RandomSource,
        (sx, sy): (i32, i32),
        (near, far): (f32, f32),
        (from, to): (f32, f32),
    ) -> Option<(i32, i32)> {
        (0..rules.relic_tries).find_map(|_| {
            let angle = rng.range(from, to);
            let distance = rng.range(near, far);
            let at = (
                sx + (math::cos(angle) * distance).round() as i32,
                sy + (math::sin(angle) * distance).round() as i32,
            );
            ground.tile(at.0, at.1).is_walkable().then_some(at)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::objective::KindWeight;
    use crate::ports::testing::TestRng;
    use crate::world::Tile;

    const MONSTERS: [MonsterKind; 3] = [MonsterKind::Slime, MonsterKind::Bat, MonsterKind::Goblin];

    fn meadow(size: u32) -> WorldMap {
        WorldMap::from_tiles(size, size, vec![Tile::Grass; (size * size) as usize])
    }

    /// A test generator from `seed`, scrambled so nearby seeds start apart.
    fn rng(seed: u64) -> TestRng {
        TestRng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn roll(seed: u64) -> RunObjectives {
        ObjectivePlanner::roll(&ObjectiveRules::shipped(), &MONSTERS, &meadow(200), &mut rng(seed))
    }

    fn kinds(objectives: &RunObjectives) -> Vec<ObjectiveKind> {
        objectives.0.iter().map(|state| state.objective.kind()).collect()
    }

    fn distance_from_start(map: &WorldMap, at: (i32, i32)) -> f32 {
        let (sx, sy) = WorldMap::tile_coords(map.spawn_point().0, map.spawn_point().1);
        (((at.0 - sx).pow(2) + (at.1 - sy).pow(2)) as f32).sqrt()
    }

    #[test]
    fn a_run_draws_three_objectives_of_different_kinds() {
        for seed in 1..200 {
            let objectives = roll(seed);
            let mut drawn = kinds(&objectives);
            assert_eq!(drawn.len(), 3, "seed {seed}");
            drawn.sort();
            drawn.dedup();
            assert_eq!(drawn.len(), 3, "seed {seed}: a kind repeats");
            assert_eq!(objectives.completed(), 0);
        }
    }

    #[test]
    fn every_kind_and_every_title_comes_up_and_the_draw_varies() {
        let draws: Vec<RunObjectives> = (1..600).map(roll).collect();
        let seen: BTreeSet<ObjectiveKind> = draws.iter().flat_map(kinds).collect();
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), ObjectiveKind::ALL, "every kind is drawn");
        for kind in ObjectiveKind::ALL {
            let titles: BTreeSet<u8> = draws
                .iter()
                .flat_map(|draw| draw.0.iter())
                .filter(|state| state.objective.kind() == kind)
                .map(|state| state.title)
                .collect();
            assert_eq!(titles.len(), kind.titles() as usize, "{kind:?} shows every title: {titles:?}");
        }
        assert_eq!(roll(7), roll(7), "the same seed draws the same");
        let sets: BTreeSet<Vec<ObjectiveKind>> = (1..40).map(|seed| kinds(&roll(seed))).collect();
        assert!(sets.len() > 20, "runs read differently: only {} draws", sets.len());
    }

    #[test]
    fn weights_shape_the_draw_and_weight_0_leaves_a_kind_out() {
        let mut rules = ObjectiveRules::shipped();
        rules.kinds = vec![
            KindWeight::anywhere(ObjectiveKind::Keen, 9),
            KindWeight::anywhere(ObjectiveKind::Embers, 1),
            KindWeight::anywhere(ObjectiveKind::Relic, 0),
            KindWeight::anywhere(ObjectiveKind::Untouched, 1),
        ];
        rules.per_run = 1;
        let firsts: Vec<ObjectiveKind> = (1..400)
            .map(|seed| ObjectivePlanner::roll(&rules, &MONSTERS, &meadow(200), &mut rng(seed)))
            .map(|draw| draw.0[0].objective.kind())
            .collect();
        let keen = firsts.iter().filter(|kind| **kind == ObjectiveKind::Keen).count();
        assert!(keen > 300, "nine in eleven draws are Keen, got {keen} of {}", firsts.len());
        assert!(firsts.contains(&ObjectiveKind::Embers) && firsts.contains(&ObjectiveKind::Untouched));
        assert!(!firsts.contains(&ObjectiveKind::Relic), "weight 0 is never drawn");
    }

    #[test]
    fn numbers_stay_within_the_rules() {
        let rules = ObjectiveRules::shipped();
        let map = meadow(200);
        let start = WorldMap::tile_coords(map.spawn_point().0, map.spawn_point().1);
        let within = |range: (u32, u32), value: u32| (range.0..=range.1).contains(&value);
        let far = |range: (f32, f32), at| {
            let distance = distance_from_start(&map, at);
            distance >= range.0 - 1.0 && distance <= range.1 + 1.0
        };
        for seed in 1..400 {
            for state in roll(seed).0 {
                assert!(state.title < state.objective.kind().titles());
                let ok = match state.objective {
                    Objective::Relic { at } => far(rules.relic_distance, at),
                    Objective::Hunter { kind, count } => {
                        MONSTERS.contains(&kind) && within(rules.hunter_count, count)
                    }
                    Objective::Elite { kind, .. } => MONSTERS.contains(&kind),
                    Objective::Shrine { at, seconds, radius } => {
                        far(rules.shrine.distance, at)
                            && within(rules.shrine.seconds, seconds)
                            && radius == rules.shrine.radius
                    }
                    Objective::Beacons { at, count } => {
                        within(rules.beacons.count, count)
                            && at[..count as usize].iter().all(|&at| far(rules.beacons.distance, at))
                    }
                    Objective::Homecoming { ember, home, radius } => {
                        far(rules.homecoming.distance, ember)
                            && home == start
                            && radius == rules.homecoming.radius
                    }
                    Objective::Untouched { seconds } => within(rules.untouched_seconds, seconds),
                    Objective::Frenzy { count, gap } => {
                        within(rules.frenzy.count, count) && within(rules.frenzy.gap, gap)
                    }
                    Objective::Keen { count } => within(rules.keen_count, count),
                    Objective::Reckoning { minutes } => within(rules.reckoning_minutes, minutes),
                    Objective::Embers { amount } => within(rules.embers, amount),
                    Objective::Ascent { level, minutes } => {
                        within(rules.ascent.level, level) && within(rules.ascent.minutes, minutes)
                    }
                    Objective::Cull { at, radius, count } => {
                        far(rules.cull.distance, at)
                            && radius == rules.cull.radius
                            && within(rules.cull.count, count)
                    }
                    Objective::Sprint { at, minutes } => {
                        far(rules.sprint.distance, at) && within(rules.sprint.minutes, minutes)
                    }
                    Objective::Purge { kind, count, minutes } => {
                        MONSTERS.contains(&kind)
                            && within(rules.purge.count, count)
                            && within(rules.purge.minutes, minutes)
                    }
                    Objective::Wander { tiles } => within(rules.wander.tiles, tiles),
                    Objective::Shards { at, count } => {
                        let mut found = at[..count as usize].to_vec();
                        found.sort();
                        found.dedup();
                        let (near, wide) = (rules.shards.distance, rules.shards.spread.1);
                        within(rules.shards.count, count)
                            && found.len() == count as usize
                            && found.iter().all(|&at| far((near.0 - wide, near.1 + wide), at))
                    }
                    Objective::Captive { at, radius, seconds } => {
                        far(rules.captive.distance, at)
                            && radius == rules.captive.radius
                            && within(rules.captive.seconds, seconds)
                    }
                    Objective::Cache { at, radius, kind, count } => {
                        far(rules.cache.distance, at)
                            && radius == rules.cache.radius
                            && MONSTERS.contains(&kind)
                            && within(rules.cache.guards, count)
                    }
                    Objective::Wisp { at, count } => {
                        let step = |pair: &[(i32, i32)]| {
                            let (dx, dy) = (pair[1].0 - pair[0].0, pair[1].1 - pair[0].1);
                            ((dx * dx + dy * dy) as f32).sqrt()
                        };
                        let steps = rules.wisp.step.0 - 1.0..=rules.wisp.step.1 + 1.0;
                        within(rules.wisp.hops, count)
                            && far(rules.wisp.distance, at[0])
                            && at[..count as usize].windows(2).all(|pair| steps.contains(&step(pair)))
                    }
                };
                assert!(ok, "seed {seed}: {state:?}");
            }
        }
    }

    /// Going to an objective is a journey, and each a journey of its own.
    #[test]
    fn places_are_far_off_and_apart() {
        let rules = ObjectiveRules::shipped();
        let map = meadow(200);
        for seed in 1..400 {
            let drawn = roll(seed).0;
            for (index, state) in drawn.iter().enumerate() {
                for place in state.places() {
                    assert!(distance_from_start(&map, place.tile()) > 26.0, "seed {seed}: {state:?}");
                    for other in &drawn[index + 1..] {
                        let theirs: Vec<_> = other.places().iter().map(|place| place.tile()).collect();
                        assert!(
                            clear_of(&theirs, place.tile(), rules.apart),
                            "seed {seed}: {state:?} {other:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn beacons_are_spread_round_the_start() {
        let rules = ObjectiveRules { per_run: 1, ..ObjectiveRules::shipped() };
        let rules = ObjectiveRules {
            kinds: vec![KindWeight::anywhere(ObjectiveKind::Beacons, 1)],
            beacons: crate::objective::BeaconRules { count: (4, 4), ..rules.beacons.clone() },
            ..rules
        };
        let map = meadow(200);
        let (sx, sy) = WorldMap::tile_coords(map.spawn_point().0, map.spawn_point().1);
        for seed in 1..30 {
            let draw = ObjectivePlanner::roll(&rules, &MONSTERS, &map, &mut rng(seed));
            let Objective::Beacons { at, count: 4 } = draw.0[0].objective else { panic!("{draw:?}") };
            let mut angles: Vec<f32> =
                at.iter().map(|&(x, y)| math::atan2((y - sy) as f32, (x - sx) as f32)).collect();
            angles.sort_by(f32::total_cmp);
            let gaps = angles.windows(2).map(|pair| pair[1] - pair[0]);
            let wrap = angles[0] + std::f32::consts::TAU - angles[3];
            // Each in its own quarter: no two leave half the circle empty.
            let most = std::f32::consts::PI + 0.2;
            assert!(gaps.chain([wrap]).all(|gap| gap <= most), "seed {seed}: {at:?}");
        }
    }

    #[test]
    fn places_land_only_on_walkable_ground() {
        // A lake with a dry ring around the start: only the ring can hold
        // anything placed.
        let size = 200;
        let centre = (size / 2) as i32;
        let tiles = (0..size * size)
            .map(|i| {
                let (x, y) = ((i % size) as i32 - centre, (i / size) as i32 - centre);
                let distance = ((x * x + y * y) as f32).sqrt();
                if distance < 3.0 || (45.0..60.0).contains(&distance) { Tile::Grass } else { Tile::Water }
            })
            .collect();
        let map = WorldMap::from_tiles(size, size, tiles);
        let rules = ObjectiveRules { relic_tries: 400, ..ObjectiveRules::shipped() };
        let mut placed = 0;
        for seed in 1..200 {
            let objectives = ObjectivePlanner::roll(&rules, &MONSTERS, &map, &mut rng(seed));
            for state in &objectives.0 {
                let tiles: Vec<(i32, i32)> = match state.objective {
                    Objective::Relic { at }
                    | Objective::Shrine { at, .. }
                    | Objective::Cull { at, .. }
                    | Objective::Captive { at, .. }
                    | Objective::Cache { at, .. }
                    | Objective::Sprint { at, .. } => vec![at],
                    Objective::Shards { at, count } => at[..count as usize].to_vec(),
                    Objective::Wisp { at, count } => at[..count as usize].to_vec(),
                    Objective::Homecoming { ember, .. } => vec![ember],
                    Objective::Beacons { at, count } => at[..count as usize].to_vec(),
                    _ => continue,
                };
                placed += 1;
                for at in tiles {
                    assert!(map.tile(at.0, at.1).is_walkable(), "seed {seed}: {at:?} in {state:?}");
                }
            }
        }
        assert!(placed > 50, "{placed}");
        // All water: nothing placed is drawn, and the draw fills up with
        // other kinds.
        let lake = WorldMap::from_tiles(size, size, vec![Tile::Water; (size * size) as usize]);
        for seed in 1..50 {
            let objectives = ObjectivePlanner::roll(&rules, &MONSTERS, &lake, &mut rng(seed));
            assert_eq!(objectives.0.len(), 3, "seed {seed}");
            assert!(objectives.places().is_empty(), "seed {seed}: {objectives:?}");
        }
    }

    #[test]
    fn roll_kinds_draws_exactly_the_kinds_asked_for_in_order() {
        let rules = ObjectiveRules::shipped();
        let asked = [ObjectiveKind::Keen, ObjectiveKind::Relic, ObjectiveKind::Hunter, ObjectiveKind::Ascent];
        for seed in 1..60 {
            let draw = ObjectivePlanner::roll_kinds(&rules, &MONSTERS, &meadow(200), &mut rng(seed), &asked);
            assert_eq!(kinds(&draw), asked, "seed {seed}");
            assert!(draw.0.iter().all(|state| state.title < state.objective.kind().titles()));
            let again = ObjectivePlanner::roll_kinds(&rules, &MONSTERS, &meadow(200), &mut rng(seed), &asked);
            assert_eq!(draw, again, "the same seed draws the same");
        }
        // One the run can't have is left out, and the rest still come.
        let draw = ObjectivePlanner::roll_kinds(&rules, &[], &meadow(200), &mut rng(3), &asked);
        assert_eq!(kinds(&draw), [ObjectiveKind::Keen, ObjectiveKind::Relic, ObjectiveKind::Ascent]);
        assert!(ObjectivePlanner::roll_kinds(&rules, &MONSTERS, &meadow(200), &mut rng(3), &[]).0.is_empty());
    }

    #[test]
    fn without_a_roster_no_elite_hunt_or_purge_is_drawn() {
        for seed in 1..100 {
            let objectives =
                ObjectivePlanner::roll(&ObjectiveRules::shipped(), &[], &meadow(200), &mut rng(seed));
            assert_eq!(objectives.0.len(), 3);
            assert!(
                kinds(&objectives).iter().all(|kind| {
                    !matches!(
                        kind,
                        ObjectiveKind::Elite
                            | ObjectiveKind::Hunter
                            | ObjectiveKind::Purge
                            | ObjectiveKind::Cache
                    )
                }),
                "seed {seed}"
            );
        }
    }
}
