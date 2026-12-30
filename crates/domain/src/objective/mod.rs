//! Run objectives: three short side goals drawn at random when a run
//! starts, from twenty kinds (recover a relic, slay an elite, hunt a kind
//! of monster, kindle a shrine, light beacons, carry an ember home, stay
//! unhurt, keep a killing frenzy going, land critical hits, slay an elder
//! dragon in time, gather embers, rise in level in time, slay monsters in a
//! marked ring, reach a far stone in time, purge a kind of monster in time,
//! cover ground on foot, gather scattered shards, free a caged eagle, break
//! open a guarded hoard, follow a marsh light), each with numbers of its
//! own and one of a few
//! titles, and how a run's events move them on.
//!
//! The numbers are data: [`ObjectiveRules`] is read from
//! `assets/data/objectives.ron`, which every build embeds. The draw is pure
//! ([`ObjectivePlanner::roll`]): the same rules, roster, ground and random
//! source always give the same objectives. So is the tracking
//! ([`RunObjectives::record`]): the app turns each gameplay step into
//! [`ObjectiveEvent`]s.

mod line;
mod planner;
mod rules;

pub use line::{elite_name, line};
pub use planner::ObjectivePlanner;
pub(crate) use planner::clear_of;
pub use rules::{
    AscentRules, BeaconRules, CacheRules, CaptiveRules, CullRules, EliteRules, FrenzyRules, HomecomingRules,
    KindWeight, MAX_SPLITS, ObjectiveRules, PLANNING_CHUNKS, PLANNING_REACH, PurgeRules, SHIPPED_OBJECTIVES,
    ShardRules, ShrineRules, SprintRules, WanderRules, WispRules,
};

use serde::{Deserialize, Serialize};

use crate::bestiary::MonsterKind;
use crate::world::{TILE_SIZE, WorldMap};

/// The kinds of objective a run can draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ObjectiveKind {
    /// Walk over a relic placed some way from the start.
    Relic,
    /// Slay one named, larger monster.
    Elite,
    /// Kill a number of one kind of monster.
    Hunter,
    /// Stand inside an ember shrine's ring for some seconds in all.
    Shrine,
    /// Walk over each of a few beacons scattered around the start.
    Beacons,
    /// Pick up an ember far away and bring it back to the start.
    Homecoming,
    /// Go some seconds in a row without taking a hit.
    Untouched,
    /// Slay a number of monsters in a chain, each soon after the last.
    Frenzy,
    /// Land a number of critical hits.
    Keen,
    /// Slay an elder dragon before some minutes of the run are up.
    Reckoning,
    /// Gather a number of embers.
    Embers,
    /// Reach a level before some minutes of the run are up.
    Ascent,
    /// Slay a number of monsters while standing inside a marked ring some
    /// way from the start.
    Cull,
    /// Reach a far stone before some minutes of the run are up.
    Sprint,
    /// Slay a number of one kind of monster before some minutes of the run
    /// are up.
    Purge,
    /// Cover some distance on foot, in all.
    Wander,
    /// Find the pieces of a broken mirror, scattered round one far spot.
    Shards,
    /// Stand by a caged eagle, unhurt, until its lock gives way.
    Captive,
    /// Rouse the guards of a sealed hoard and slay them beside it.
    Cache,
    /// Follow a marsh light that flits on each time the hero comes near.
    Wisp,
}

impl ObjectiveKind {
    pub const ALL: [ObjectiveKind; 20] = [
        ObjectiveKind::Relic,
        ObjectiveKind::Elite,
        ObjectiveKind::Hunter,
        ObjectiveKind::Shrine,
        ObjectiveKind::Beacons,
        ObjectiveKind::Homecoming,
        ObjectiveKind::Untouched,
        ObjectiveKind::Frenzy,
        ObjectiveKind::Keen,
        ObjectiveKind::Reckoning,
        ObjectiveKind::Embers,
        ObjectiveKind::Ascent,
        ObjectiveKind::Cull,
        ObjectiveKind::Sprint,
        ObjectiveKind::Purge,
        ObjectiveKind::Wander,
        ObjectiveKind::Shards,
        ObjectiveKind::Captive,
        ObjectiveKind::Cache,
        ObjectiveKind::Wisp,
    ];

    /// How many titles the lexicon has for this kind (`Key::ObjectiveTitle`);
    /// a run draws one of them.
    pub fn titles(self) -> u8 {
        match self {
            ObjectiveKind::Relic => 4,
            _ => 3,
        }
    }

    /// Whether an objective of this kind can be missed for good (its time
    /// runs out), not only left unfinished.
    pub fn can_fail(self) -> bool {
        matches!(
            self,
            ObjectiveKind::Reckoning | ObjectiveKind::Ascent | ObjectiveKind::Sprint | ObjectiveKind::Purge
        )
    }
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

/// The most beacons a Beacons objective lights.
pub const MAX_BEACONS: usize = 4;

/// The most pieces a Shards objective scatters.
pub const MAX_SHARDS: usize = 6;

/// The most places a Wisp's light leads through.
pub const MAX_HOPS: usize = 5;

/// How close (in world units) the hero must come to a tile's centre to take
/// what lies there (a relic, a beacon, the ember, the far stone, a shard)
/// or to catch up with the marsh light.
pub const REACH: f32 = 12.0;

/// Faster than any hero goes, dashing and hastened (world units a second):
/// a step that moves the hero farther than this is a teleport, and a
/// Wander counts none of it. A fixed rule, not a tuning number.
pub const MAX_PACE: f32 = 1200.0;

/// One objective, as drawn for a run. Places are tiles (grid coordinates).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Objective {
    /// A relic lies on the tile `at`.
    Relic { at: (i32, i32) },
    /// An elite of `kind`, with `quirk`, must be slain.
    Elite { kind: MonsterKind, quirk: EliteTrait },
    /// `count` monsters of `kind` must be slain.
    Hunter { kind: MonsterKind, count: u32 },
    /// The hero must stand within `radius` world units of the shrine on
    /// `at` for `seconds` in all (not in a row).
    Shrine { at: (i32, i32), seconds: u32, radius: f32 },
    /// The first `count` tiles of `at` hold a beacon each, lit by walking
    /// over it.
    Beacons { at: [(i32, i32); MAX_BEACONS], count: u32 },
    /// An ember lies on `ember`; the hero must bring it within `radius`
    /// world units of `home` (where the run started).
    Homecoming { ember: (i32, i32), home: (i32, i32), radius: f32 },
    /// `seconds` in a row without a hit.
    Untouched { seconds: u32 },
    /// `count` monsters slain in a chain, each within `gap` seconds of the
    /// last.
    Frenzy { count: u32, gap: u32 },
    /// `count` critical hits landed.
    Keen { count: u32 },
    /// An elder dragon slain before `minutes` of the run are up.
    Reckoning { minutes: u32 },
    /// `amount` embers gathered.
    Embers { amount: u32 },
    /// Level `level` reached before `minutes` of the run are up.
    Ascent { level: u32, minutes: u32 },
    /// `count` monsters slain while the hero stands within `radius` world
    /// units of the ring's centre on `at`.
    Cull { at: (i32, i32), radius: f32, count: u32 },
    /// The far stone on `at` reached before `minutes` of the run are up.
    Sprint { at: (i32, i32), minutes: u32 },
    /// `count` monsters of `kind` slain before `minutes` of the run are up.
    Purge { kind: MonsterKind, count: u32, minutes: u32 },
    /// `tiles` tiles of ground covered on foot, in all (teleports aside).
    Wander { tiles: u32 },
    /// The first `count` tiles of `at` hold a piece each, taken by walking
    /// over it.
    Shards { at: [(i32, i32); MAX_SHARDS], count: u32 },
    /// The cage on `at` opens once the hero has stood within `radius` world
    /// units of it for `seconds`; a blow taken there sets the lock back.
    Captive { at: (i32, i32), radius: f32, seconds: u32 },
    /// The hoard on `at` opens once `count` monsters fell while the hero
    /// stood within `radius` world units of it. Coming that near the first
    /// time rouses its guards, `count` monsters of `kind`.
    Cache { at: (i32, i32), radius: f32, kind: MonsterKind, count: u32 },
    /// The marsh light waits on the first `count` tiles of `at` in turn,
    /// and flits on to the next as the hero reaches it.
    Wisp { at: [(i32, i32); MAX_HOPS], count: u32 },
}

impl Objective {
    pub fn kind(&self) -> ObjectiveKind {
        match self {
            Objective::Relic { .. } => ObjectiveKind::Relic,
            Objective::Elite { .. } => ObjectiveKind::Elite,
            Objective::Hunter { .. } => ObjectiveKind::Hunter,
            Objective::Shrine { .. } => ObjectiveKind::Shrine,
            Objective::Beacons { .. } => ObjectiveKind::Beacons,
            Objective::Homecoming { .. } => ObjectiveKind::Homecoming,
            Objective::Untouched { .. } => ObjectiveKind::Untouched,
            Objective::Frenzy { .. } => ObjectiveKind::Frenzy,
            Objective::Keen { .. } => ObjectiveKind::Keen,
            Objective::Reckoning { .. } => ObjectiveKind::Reckoning,
            Objective::Embers { .. } => ObjectiveKind::Embers,
            Objective::Ascent { .. } => ObjectiveKind::Ascent,
            Objective::Cull { .. } => ObjectiveKind::Cull,
            Objective::Sprint { .. } => ObjectiveKind::Sprint,
            Objective::Purge { .. } => ObjectiveKind::Purge,
            Objective::Wander { .. } => ObjectiveKind::Wander,
            Objective::Shards { .. } => ObjectiveKind::Shards,
            Objective::Captive { .. } => ObjectiveKind::Captive,
            Objective::Cache { .. } => ObjectiveKind::Cache,
            Objective::Wisp { .. } => ObjectiveKind::Wisp,
        }
    }

    /// How much progress completes it.
    pub fn goal(&self) -> u32 {
        match *self {
            Objective::Hunter { count, .. }
            | Objective::Beacons { count, .. }
            | Objective::Frenzy { count, .. }
            | Objective::Keen { count }
            | Objective::Cull { count, .. }
            | Objective::Purge { count, .. }
            | Objective::Shards { count, .. }
            | Objective::Cache { count, .. }
            | Objective::Wisp { count, .. } => count,
            Objective::Wander { tiles } => tiles,
            Objective::Shrine { seconds, .. }
            | Objective::Untouched { seconds }
            | Objective::Captive { seconds, .. } => seconds,
            Objective::Embers { amount } => amount,
            // Picked up, then home.
            Objective::Homecoming { .. } => 2,
            Objective::Relic { .. }
            | Objective::Elite { .. }
            | Objective::Reckoning { .. }
            | Objective::Ascent { .. }
            | Objective::Sprint { .. } => 1,
        }
    }

    /// Checks an objective set by hand (a scenario's) can be played: a
    /// goal above 0, at most [`MAX_BEACONS`] beacons, [`MAX_SHARDS`] shards
    /// and [`MAX_HOPS`] places for a light, a time limit and a frenzy's gap
    /// above 0, a level above 1, and rings of some size. Drawn
    /// objectives pass, as their rules are checked on load.
    pub fn check(&self) -> Result<(), String> {
        let refuse = |what: &str| Err(format!("{self:?}: {what}"));
        if self.goal() == 0 {
            return refuse("its goal is 0, so it would be done before the run starts");
        }
        match *self {
            Objective::Beacons { count, .. } if count as usize > MAX_BEACONS => {
                refuse(&format!("at most {MAX_BEACONS} beacons"))
            }
            Objective::Shards { count, .. } if count as usize > MAX_SHARDS => {
                refuse(&format!("at most {MAX_SHARDS} shards"))
            }
            Objective::Wisp { count, .. } if count as usize > MAX_HOPS => {
                refuse(&format!("at most {MAX_HOPS} places for the light"))
            }
            Objective::Frenzy { gap: 0, .. } => refuse("the gap must be above 0 seconds"),
            Objective::Reckoning { minutes: 0 }
            | Objective::Ascent { minutes: 0, .. }
            | Objective::Sprint { minutes: 0, .. }
            | Objective::Purge { minutes: 0, .. } => refuse("the minutes must be above 0"),
            Objective::Ascent { level: 0 | 1, .. } => refuse("the level must be above 1"),
            Objective::Shrine { radius, .. }
            | Objective::Homecoming { radius, .. }
            | Objective::Cull { radius, .. }
            | Objective::Captive { radius, .. }
            | Objective::Cache { radius, .. }
                if !(radius.is_finite() && radius > 0.0) =>
            {
                refuse("the radius must be above 0")
            }
            _ => Ok(()),
        }
    }
}

/// Something that happened in a run that can move an objective on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ObjectiveEvent {
    /// A monster of `kind` died; `elite` when it was the run's elite.
    Slain { kind: MonsterKind, elite: bool },
    /// An elder dragon (any boss) died.
    DragonSlain,
    /// A blow landed on the hero.
    Hurt,
    /// One of the hero's side landed a critical hit.
    Crit,
    /// The hero gathered this many embers.
    Embers(u32),
    /// A gameplay step went by: `seconds` long, with the hero at `hero`
    /// (world units; `None` when there is no hero), `elapsed` seconds into
    /// the run, at `level`. Comes after the step's other events.
    Step { seconds: f32, hero: Option<(f32, f32)>, elapsed: f32, level: u32 },
}

/// Whether `hero` stands within `reach` world units of the centre of `tile`.
fn near(hero: Option<(f32, f32)>, tile: (i32, i32), reach: f32) -> bool {
    let Some((hx, hy)) = hero else { return false };
    let (cx, cy) = WorldMap::tile_center(tile.0, tile.1);
    (hx - cx).powi(2) + (hy - cy).powi(2) <= reach * reach
}

/// An objective and how far the run has got with it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ObjectiveState {
    pub objective: Objective,
    pub progress: u32,
    /// Which of its kind's titles it is shown under (see
    /// [`ObjectiveKind::titles`]).
    #[serde(default)]
    pub title: u8,
    /// Seconds counted towards it: time in a shrine's ring, the unhurt
    /// streak, the time since a frenzy's last kill; for a Wander, the world
    /// units covered.
    #[serde(default)]
    pub clock: f32,
    /// The beacons lit or the shards found, one bit each; for a Cache, 1
    /// once its guards are roused.
    #[serde(default)]
    pub lit: u8,
    /// Its time ran out before it was done: it is missed for good.
    #[serde(default)]
    pub failed: bool,
    /// Where the hero stood at the last step (world units), for the kinds
    /// that need it: a Cull or a Cache counts a kill (and a Captive a blow)
    /// when the hero stood in its ring,
    /// a Wander the ground covered since. `None` before the first step and
    /// while there is no hero.
    #[serde(default)]
    pub last: Option<(f32, f32)>,
}

impl ObjectiveState {
    pub fn new(objective: Objective) -> Self {
        Self { objective, progress: 0, title: 0, clock: 0.0, lit: 0, failed: false, last: None }
    }

    pub fn is_done(&self) -> bool {
        !self.failed && self.progress >= self.objective.goal()
    }

    /// Whether its time ran out (see [`ObjectiveKind::can_fail`]).
    pub fn is_failed(&self) -> bool {
        self.failed
    }

    /// Neither done nor missed.
    pub fn is_open(&self) -> bool {
        !self.is_done() && !self.failed
    }

    /// What it has lying in the world while it is open (a shrine's ring,
    /// every beacon, lit or not, the ember or, once it is carried, its home,
    /// a Cull's ring, a Sprint's stone); nothing once it is done or missed.
    pub fn places(&self) -> Vec<Place> {
        if self.is_done() || self.failed {
            return Vec::new();
        }
        match self.objective {
            Objective::Relic { at } => vec![Place::Relic { at }],
            Objective::Shrine { at, radius, seconds } => vec![Place::Shrine {
                at,
                radius,
                kindled: (self.clock / seconds.max(1) as f32).clamp(0.0, 1.0),
            }],
            Objective::Beacons { at, count } => at
                .iter()
                .take((count as usize).min(MAX_BEACONS))
                .enumerate()
                .map(|(index, &at)| Place::Beacon { at, lit: self.lit & (1 << index) != 0 })
                .collect(),
            Objective::Homecoming { ember, home, radius } => vec![if self.progress == 0 {
                Place::Ember { at: ember }
            } else {
                Place::Home { at: home, radius }
            }],
            Objective::Cull { at, radius, count } => vec![Place::Cull {
                at,
                radius,
                slain: (self.progress as f32 / count.max(1) as f32).clamp(0.0, 1.0),
            }],
            Objective::Sprint { at, .. } => vec![Place::Stone { at }],
            Objective::Shards { at, count } => at
                .iter()
                .take((count as usize).min(MAX_SHARDS))
                .enumerate()
                .filter(|(index, _)| self.lit & (1 << index) == 0)
                .map(|(_, &at)| Place::Shard { at })
                .collect(),
            Objective::Captive { at, radius, seconds } => {
                vec![Place::Cage { at, radius, opened: (self.clock / seconds.max(1) as f32).clamp(0.0, 1.0) }]
            }
            Objective::Cache { at, radius, count, .. } => vec![Place::Hoard {
                at,
                radius,
                slain: (self.progress as f32 / count.max(1) as f32).clamp(0.0, 1.0),
            }],
            Objective::Wisp { at, .. } => {
                at.get(self.progress as usize).map(|&at| Place::Wisp { at }).into_iter().collect()
            }
            _ => Vec::new(),
        }
    }

    /// Whether the guards of a Cache's hoard have been roused.
    pub fn is_roused(&self) -> bool {
        matches!(self.objective, Objective::Cache { .. }) && self.lit != 0
    }

    /// Marks each of the first `count` tiles of `at` (at most 8) the hero
    /// has come to, once each.
    fn reach(&mut self, at: &[(i32, i32)], count: u32, hero: Option<(f32, f32)>) {
        for (index, &tile) in at.iter().enumerate().take(count as usize) {
            let bit = 1 << index;
            if self.lit & bit == 0 && near(hero, tile, REACH) {
                self.lit |= bit;
                self.progress += 1;
            }
        }
    }

    /// Moves the objective on by `event`. Returns `true` when this event
    /// completed it; a completed or failed objective takes no more progress.
    pub fn record(&mut self, event: ObjectiveEvent) -> bool {
        if self.is_done() || self.failed {
            return false;
        }
        let goal = self.objective.goal();
        let whole = |seconds: f32| (seconds.max(0.0).floor() as u32).min(goal);
        match (self.objective, event) {
            (Objective::Relic { at }, ObjectiveEvent::Step { hero, .. }) => {
                if near(hero, at, REACH) {
                    self.progress = 1;
                }
            }
            (Objective::Elite { kind, .. }, ObjectiveEvent::Slain { kind: slain, elite: true })
            | (Objective::Hunter { kind, .. }, ObjectiveEvent::Slain { kind: slain, .. }) => {
                if kind == slain {
                    self.progress += 1;
                }
            }
            (Objective::Shrine { at, radius, .. }, ObjectiveEvent::Step { seconds, hero, .. }) => {
                if near(hero, at, radius) {
                    self.clock += seconds;
                    self.progress = whole(self.clock);
                }
            }
            (Objective::Beacons { at, count }, ObjectiveEvent::Step { hero, .. }) => {
                self.reach(&at, count, hero);
            }
            (Objective::Shards { at, count }, ObjectiveEvent::Step { hero, .. }) => {
                self.reach(&at, count, hero);
            }
            (Objective::Captive { at, radius, .. }, ObjectiveEvent::Hurt) => {
                // Where the hero stood at the last step: this step's comes
                // after its blows.
                if near(self.last, at, radius) {
                    self.clock = 0.0;
                    self.progress = 0;
                }
            }
            (Objective::Captive { at, radius, .. }, ObjectiveEvent::Step { seconds, hero, .. }) => {
                self.last = hero;
                if near(hero, at, radius) {
                    self.clock += seconds;
                    self.progress = whole(self.clock);
                }
            }
            (Objective::Cache { at, radius, .. }, ObjectiveEvent::Slain { .. }) => {
                if self.is_roused() && near(self.last, at, radius) {
                    self.progress += 1;
                }
            }
            (Objective::Cache { at, radius, .. }, ObjectiveEvent::Step { hero, .. }) => {
                self.last = hero;
                if near(hero, at, radius) {
                    self.lit = 1;
                }
            }
            (Objective::Wisp { at, .. }, ObjectiveEvent::Step { hero, .. }) => {
                if at.get(self.progress as usize).is_some_and(|&tile| near(hero, tile, REACH)) {
                    self.progress += 1;
                }
            }
            (Objective::Homecoming { ember, home, radius }, ObjectiveEvent::Step { hero, .. }) => {
                if self.progress == 0 && near(hero, ember, REACH) {
                    self.progress = 1;
                } else if self.progress == 1 && near(hero, home, radius) {
                    self.progress = 2;
                }
            }
            (Objective::Untouched { .. }, ObjectiveEvent::Hurt) => {
                self.clock = 0.0;
                self.progress = 0;
            }
            (Objective::Untouched { .. }, ObjectiveEvent::Step { seconds, .. }) => {
                self.clock += seconds;
                self.progress = whole(self.clock);
            }
            (Objective::Frenzy { .. }, ObjectiveEvent::Slain { .. }) => {
                self.progress += 1;
                self.clock = 0.0;
            }
            (Objective::Frenzy { gap, .. }, ObjectiveEvent::Step { seconds, .. }) => {
                self.clock += seconds;
                if self.clock > gap as f32 {
                    // The chain broke: it starts again from the next kill.
                    self.progress = 0;
                }
            }
            (Objective::Keen { .. }, ObjectiveEvent::Crit) => self.progress += 1,
            (Objective::Reckoning { .. }, ObjectiveEvent::DragonSlain) => self.progress = 1,
            (Objective::Reckoning { minutes }, ObjectiveEvent::Step { elapsed, .. }) => {
                self.failed = elapsed >= minutes as f32 * 60.0;
            }
            (Objective::Embers { .. }, ObjectiveEvent::Embers(amount)) => {
                self.progress = self.progress.saturating_add(amount).min(goal);
            }
            (Objective::Ascent { level, minutes }, ObjectiveEvent::Step { elapsed, level: now, .. }) => {
                if elapsed >= minutes as f32 * 60.0 {
                    self.failed = true;
                } else if now >= level {
                    self.progress = 1;
                }
            }
            (Objective::Cull { at, radius, .. }, ObjectiveEvent::Slain { .. }) => {
                // Where the hero stood at the last step: this step's comes
                // after its kills.
                if near(self.last, at, radius) {
                    self.progress += 1;
                }
            }
            (Objective::Cull { .. }, ObjectiveEvent::Step { hero, .. }) => self.last = hero,
            (Objective::Sprint { at, minutes }, ObjectiveEvent::Step { hero, elapsed, .. }) => {
                if elapsed >= minutes as f32 * 60.0 {
                    self.failed = true;
                } else if near(hero, at, REACH) {
                    self.progress = 1;
                }
            }
            (Objective::Purge { kind, .. }, ObjectiveEvent::Slain { kind: slain, .. }) => {
                if kind == slain {
                    self.progress += 1;
                }
            }
            (Objective::Purge { minutes, .. }, ObjectiveEvent::Step { elapsed, .. }) => {
                self.failed = elapsed >= minutes as f32 * 60.0;
            }
            (Objective::Wander { .. }, ObjectiveEvent::Step { seconds, hero, .. }) => {
                if let (Some((fx, fy)), Some((tx, ty))) = (self.last, hero) {
                    let stride = ((tx - fx).powi(2) + (ty - fy).powi(2)).sqrt();
                    if stride.is_finite() && stride <= MAX_PACE * seconds.max(0.0) {
                        self.clock += stride;
                        self.progress = ((self.clock / TILE_SIZE).floor() as u32).min(goal);
                    }
                }
                self.last = hero;
            }
            _ => {}
        }
        self.is_done()
    }
}

/// Something an open objective has lying in the world, to be drawn there
/// and pointed at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// The relic still to be found.
    Relic { at: (i32, i32) },
    /// An ember shrine and its ring (`radius` world units); `kindled` is
    /// how far along it is, `0.0..=1.0`.
    Shrine { at: (i32, i32), radius: f32, kindled: f32 },
    /// A beacon, lit or still dark.
    Beacon { at: (i32, i32), lit: bool },
    /// The ember to bring home, still lying where it was placed.
    Ember { at: (i32, i32) },
    /// Where the ember goes (once it is carried), and how near counts.
    Home { at: (i32, i32), radius: f32 },
    /// A Cull's marked ring (`radius` world units) round its banner;
    /// `slain` is how far along it is, `0.0..=1.0`.
    Cull { at: (i32, i32), radius: f32, slain: f32 },
    /// The far stone a Sprint races to.
    Stone { at: (i32, i32) },
    /// A piece of the mirror still to be found.
    Shard { at: (i32, i32) },
    /// The caged eagle and the ring to stand in (`radius` world units);
    /// `opened` is how far the lock has given way, `0.0..=1.0`.
    Cage { at: (i32, i32), radius: f32, opened: f32 },
    /// The sealed hoard and the ring to fight its guards in (`radius` world
    /// units); `slain` is how far along that is, `0.0..=1.0`.
    Hoard { at: (i32, i32), radius: f32, slain: f32 },
    /// Where the marsh light waits now.
    Wisp { at: (i32, i32) },
}

impl Place {
    /// The tile it lies on.
    pub fn tile(&self) -> (i32, i32) {
        match *self {
            Place::Relic { at }
            | Place::Shrine { at, .. }
            | Place::Beacon { at, .. }
            | Place::Ember { at }
            | Place::Home { at, .. }
            | Place::Cull { at, .. }
            | Place::Stone { at }
            | Place::Shard { at }
            | Place::Cage { at, .. }
            | Place::Hoard { at, .. }
            | Place::Wisp { at } => at,
        }
    }

    /// Whether the hero still has to go there.
    pub fn is_open(&self) -> bool {
        !matches!(self, Place::Beacon { lit: true, .. })
    }
}

/// A run's objectives, in the order they were drawn.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RunObjectives(pub Vec<ObjectiveState>);

impl RunObjectives {
    /// The elite still to be slain, if there is one.
    pub fn elite_wanted(&self) -> Option<(MonsterKind, EliteTrait)> {
        self.0.iter().find_map(|state| match state.objective {
            Objective::Elite { kind, quirk } if !state.is_done() => Some((kind, quirk)),
            _ => None,
        })
    }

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

    /// What the open objectives have lying in the world, in the order they
    /// were drawn (see [`ObjectiveState::places`]).
    pub fn places(&self) -> Vec<Place> {
        self.0.iter().flat_map(ObjectiveState::places).collect()
    }

    /// The centre (world units) of the nearest place the hero still has to
    /// go to, from `from`.
    pub fn nearest_place(&self, from: (f32, f32)) -> Option<(f32, f32)> {
        let distance = |p: &(f32, f32)| (p.0 - from.0).powi(2) + (p.1 - from.1).powi(2);
        self.places()
            .into_iter()
            .filter(Place::is_open)
            .map(|place| WorldMap::tile_center(place.tile().0, place.tile().1))
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }

    /// Whether the list holds any and every one is done.
    pub fn all_done(&self) -> bool {
        !self.0.is_empty() && self.0.iter().all(ObjectiveState::is_done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(hero: Option<(f32, f32)>) -> ObjectiveEvent {
        ObjectiveEvent::Step { seconds: 1.0 / 60.0, hero, elapsed: 10.0, level: 1 }
    }

    fn on(tile: (i32, i32)) -> Option<(f32, f32)> {
        Some(WorldMap::tile_center(tile.0, tile.1))
    }

    #[test]
    fn objectives_set_by_hand_are_checked() {
        let fine = [
            Objective::Relic { at: (3, 4) },
            Objective::Beacons { at: [(0, 0); MAX_BEACONS], count: MAX_BEACONS as u32 },
            Objective::Shrine { at: (3, 4), seconds: 1, radius: 40.0 },
            Objective::Ascent { level: 2, minutes: 1 },
            Objective::Frenzy { count: 2, gap: 1 },
            Objective::Cull { at: (3, 4), radius: 64.0, count: 1 },
            Objective::Sprint { at: (30, 0), minutes: 1 },
            Objective::Purge { kind: MonsterKind::Bat, count: 1, minutes: 1 },
            Objective::Wander { tiles: 1 },
            Objective::Shards { at: [(0, 0); MAX_SHARDS], count: MAX_SHARDS as u32 },
            Objective::Captive { at: (3, 4), radius: 36.0, seconds: 1 },
            Objective::Cache { at: (3, 4), radius: 72.0, kind: MonsterKind::Bat, count: 1 },
            Objective::Wisp { at: [(0, 0); MAX_HOPS], count: MAX_HOPS as u32 },
        ];
        for objective in fine {
            assert_eq!(objective.check(), Ok(()), "{objective:?}");
        }
        let refused = |objective: Objective| objective.check().unwrap_err();
        assert!(refused(Objective::Keen { count: 0 }).contains("goal is 0"));
        assert!(refused(Objective::Hunter { kind: MonsterKind::Slime, count: 0 }).contains("goal is 0"));
        assert!(refused(Objective::Shrine { at: (3, 4), seconds: 0, radius: 40.0 }).contains("goal is 0"));
        assert!(refused(Objective::Embers { amount: 0 }).starts_with("Embers { amount: 0 }"));
        assert!(refused(Objective::Beacons { at: [(0, 0); MAX_BEACONS], count: 0 }).contains("goal is 0"));
        assert!(
            refused(Objective::Beacons { at: [(0, 0); MAX_BEACONS], count: MAX_BEACONS as u32 + 1 })
                .contains("at most 4 beacons")
        );
        assert!(refused(Objective::Frenzy { count: 5, gap: 0 }).contains("gap"));
        assert!(refused(Objective::Reckoning { minutes: 0 }).contains("minutes"));
        assert!(refused(Objective::Ascent { level: 1, minutes: 3 }).contains("level"));
        assert!(
            refused(Objective::Homecoming { ember: (1, 1), home: (0, 0), radius: 0.0 }).contains("radius")
        );
        assert!(refused(Objective::Cull { at: (1, 1), radius: 64.0, count: 0 }).contains("goal is 0"));
        assert!(refused(Objective::Cull { at: (1, 1), radius: f32::NAN, count: 5 }).contains("radius"));
        assert!(refused(Objective::Sprint { at: (1, 1), minutes: 0 }).contains("minutes"));
        assert!(
            refused(Objective::Purge { kind: MonsterKind::Bat, count: 5, minutes: 0 }).contains("minutes")
        );
        assert!(refused(Objective::Wander { tiles: 0 }).contains("goal is 0"));
        assert!(refused(Objective::Shards { at: [(0, 0); MAX_SHARDS], count: 7 }).contains("at most 6"));
        assert!(refused(Objective::Wisp { at: [(0, 0); MAX_HOPS], count: 6 }).contains("at most 5"));
        assert!(refused(Objective::Captive { at: (1, 1), radius: 0.0, seconds: 5 }).contains("radius"));
        let cache = Objective::Cache { at: (1, 1), radius: -1.0, kind: MonsterKind::Bat, count: 5 };
        assert!(refused(cache).contains("radius"));
    }

    #[test]
    fn each_shard_is_found_once_and_leaves_the_ground() {
        let at = [(5, 0), (-5, 0), (0, 5), (0, -5), (9, 9), (0, 0)];
        let mut shards = RunObjectives(vec![ObjectiveState::new(Objective::Shards { at, count: 3 })]);
        assert_eq!(shards.places().len(), 3, "only the first three tiles hold one");
        assert!(shards.record(step(on((-5, 0)))).is_empty());
        assert!(shards.record(step(on((-5, 0)))).is_empty(), "taken once");
        assert_eq!(shards.places(), [Place::Shard { at: (5, 0) }, Place::Shard { at: (0, 5) }]);
        shards.record(step(on((5, 0))));
        assert_eq!(shards.record(step(on((0, 5)))), [0]);
        assert!(shards.places().is_empty());
    }

    #[test]
    fn a_blow_beside_the_cage_sets_its_lock_back_and_one_elsewhere_does_not() {
        let captive = Objective::Captive { at: (10, 10), radius: 36.0, seconds: 2 };
        let mut captive = ObjectiveState::new(captive);
        let stand = |state: &mut ObjectiveState, tile, steps: u32| {
            (0..steps).filter(|_| state.record(step(on(tile)))).count()
        };
        assert_eq!(stand(&mut captive, (10, 10), 90), 0);
        assert_eq!(captive.progress, 1);
        stand(&mut captive, (30, 10), 90);
        captive.record(ObjectiveEvent::Hurt);
        assert_eq!(captive.progress, 1, "away from the cage nothing is lost, nor won");
        stand(&mut captive, (10, 10), 1);
        captive.record(ObjectiveEvent::Hurt);
        assert_eq!((captive.progress, captive.clock), (0, 0.0), "the lock springs back");
        assert_eq!(stand(&mut captive, (11, 10), 121), 1, "two seconds unhurt free it");
        assert!(captive.is_done() && captive.places().is_empty());
    }

    #[test]
    fn a_hoards_guards_are_roused_by_coming_near_and_count_only_there() {
        let cache = Objective::Cache { at: (10, 10), radius: 72.0, kind: MonsterKind::Goblin, count: 2 };
        let mut cache = ObjectiveState::new(cache);
        let slain = ObjectiveEvent::Slain { kind: MonsterKind::Bat, elite: false };
        cache.record(step(on((30, 10))));
        cache.record(slain);
        assert!(!cache.is_roused() && cache.progress == 0);
        cache.record(step(on((12, 10))));
        assert!(cache.is_roused(), "now they come");
        assert!(!cache.record(slain));
        assert_eq!(cache.places(), [Place::Hoard { at: (10, 10), radius: 72.0, slain: 0.5 }]);
        cache.record(step(on((30, 10))));
        cache.record(slain);
        assert_eq!(cache.progress, 1, "a kill far from the hoard opens nothing");
        cache.record(step(on((10, 12))));
        assert!(cache.record(slain));
    }

    #[test]
    fn the_marsh_light_leads_from_place_to_place() {
        let at = [(10, 0), (18, 4), (26, 0), (0, 0), (0, 0)];
        let mut wisp = RunObjectives(vec![ObjectiveState::new(Objective::Wisp { at, count: 3 })]);
        assert_eq!(wisp.places(), [Place::Wisp { at: (10, 0) }]);
        assert!(wisp.record(step(on((18, 4)))).is_empty(), "it is not there yet");
        assert_eq!(wisp.0[0].progress, 0);
        wisp.record(step(on((10, 0))));
        assert_eq!(wisp.places(), [Place::Wisp { at: (18, 4) }], "it flits on");
        wisp.record(step(on((18, 4))));
        assert_eq!(wisp.record(step(on((26, 0)))), [0]);
        assert!(wisp.places().is_empty());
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
        assert_eq!(objectives.places(), [Place::Relic { at: (40, 0) }]);
        assert!(objectives.record(step(on((38, 0)))).is_empty(), "two tiles off is not there");
        assert_eq!(objectives.record(step(on((40, 0)))), [0]);
        assert_eq!(objectives.places(), [], "a found relic is gone");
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
    fn a_shrine_counts_the_seconds_spent_in_its_ring_not_in_a_row() {
        let mut shrine = ObjectiveState::new(Objective::Shrine { at: (10, 10), seconds: 2, radius: 40.0 });
        let (cx, cy) = WorldMap::tile_center(10, 10);
        let (inside, outside) = (Some((cx + 39.0, cy)), Some((cx + 41.0, cy)));
        for _ in 0..90 {
            assert!(!shrine.record(step(inside)));
        }
        assert_eq!(shrine.progress, 1, "a second and a half inside");
        for _ in 0..600 {
            shrine.record(step(outside));
        }
        assert_eq!(shrine.progress, 1, "time outside the ring is not counted, nor lost");
        let done = (0..31).filter(|_| shrine.record(step(inside))).count();
        assert_eq!(done, 1);
        assert!(shrine.is_done());
        assert!(RunObjectives(vec![shrine]).places().is_empty(), "a kindled shrine leaves the world");
    }

    #[test]
    fn beacons_are_lit_one_by_one_and_each_once() {
        let at = [(5, 0), (-5, 0), (0, 5), (0, -5)];
        let mut beacons = RunObjectives(vec![ObjectiveState::new(Objective::Beacons { at, count: 3 })]);
        assert_eq!(beacons.places().len(), 3, "the fourth tile holds no beacon");
        assert!(beacons.record(step(on((0, -5)))).is_empty(), "no beacon past the count");
        assert!(beacons.record(step(on((-5, 0)))).is_empty());
        assert!(beacons.record(step(on((-5, 0)))).is_empty());
        assert_eq!(beacons.0[0].progress, 1, "lit once");
        assert_eq!(
            beacons.places(),
            [
                Place::Beacon { at: (5, 0), lit: false },
                Place::Beacon { at: (-5, 0), lit: true },
                Place::Beacon { at: (0, 5), lit: false },
            ]
        );
        let from = WorldMap::tile_center(-5, 0);
        assert_eq!(beacons.nearest_place((from.0, from.1 + 60.0)), Some(WorldMap::tile_center(0, 5)));
        beacons.record(step(on((5, 0))));
        assert_eq!(beacons.record(step(on((0, 5)))), [0]);
        assert!(beacons.places().is_empty());
    }

    #[test]
    fn the_ember_must_be_picked_up_then_carried_home() {
        let mut home = RunObjectives(vec![ObjectiveState::new(Objective::Homecoming {
            ember: (30, 0),
            home: (0, 0),
            radius: 32.0,
        })]);
        assert_eq!(home.places(), [Place::Ember { at: (30, 0) }]);
        assert!(home.record(step(on((0, 0)))).is_empty(), "home without the ember counts for nothing");
        assert!(home.record(step(on((30, 0)))).is_empty());
        assert_eq!(home.0[0].progress, 1, "picked up");
        assert_eq!(home.places(), [Place::Home { at: (0, 0), radius: 32.0 }]);
        assert!(home.record(step(on((10, 0)))).is_empty());
        assert_eq!(home.record(step(on((2, 0)))), [0], "two tiles from home is home");
        assert!(home.all_done());
    }

    #[test]
    fn a_hit_breaks_the_unhurt_streak() {
        let mut untouched = ObjectiveState::new(Objective::Untouched { seconds: 3 });
        for _ in 0..150 {
            untouched.record(step(None));
        }
        assert_eq!(untouched.progress, 2);
        untouched.record(ObjectiveEvent::Hurt);
        assert_eq!((untouched.progress, untouched.clock), (0, 0.0), "back to nothing");
        let done = (0..181).filter(|_| untouched.record(step(None))).count();
        assert_eq!(done, 1);
        untouched.record(ObjectiveEvent::Hurt);
        assert!(untouched.is_done(), "a finished streak stays finished");
    }

    #[test]
    fn a_frenzy_needs_each_kill_soon_after_the_last() {
        let mut frenzy = ObjectiveState::new(Objective::Frenzy { count: 3, gap: 2 });
        let kill = ObjectiveEvent::Slain { kind: MonsterKind::Slime, elite: false };
        frenzy.record(kill);
        frenzy.record(kill);
        for _ in 0..121 {
            frenzy.record(step(None));
        }
        assert_eq!(frenzy.progress, 0, "over two seconds without a kill breaks the chain");
        frenzy.record(kill);
        for _ in 0..119 {
            frenzy.record(step(None));
        }
        frenzy.record(kill);
        assert!(frenzy.record(kill), "three in a chain");
    }

    #[test]
    fn crits_and_embers_add_up() {
        let mut objectives = RunObjectives(vec![
            ObjectiveState::new(Objective::Keen { count: 2 }),
            ObjectiveState::new(Objective::Embers { amount: 10 }),
        ]);
        objectives.record(ObjectiveEvent::Crit);
        assert!(objectives.record(ObjectiveEvent::Embers(7)).is_empty());
        assert_eq!(objectives.record(ObjectiveEvent::Embers(7)), [1]);
        assert_eq!(objectives.0[1].progress, 10, "capped at the goal");
        assert_eq!(objectives.record(ObjectiveEvent::Crit), [0]);
    }

    #[test]
    fn a_race_against_the_clock_is_won_in_time_or_missed_for_good() {
        let at = |elapsed: f32, level: u32| ObjectiveEvent::Step {
            seconds: 1.0 / 60.0,
            hero: None,
            elapsed,
            level,
        };
        let mut dragon = ObjectiveState::new(Objective::Reckoning { minutes: 5 });
        dragon.record(at(299.0, 1));
        assert!(dragon.record(ObjectiveEvent::DragonSlain));
        let mut late = ObjectiveState::new(Objective::Reckoning { minutes: 5 });
        late.record(at(300.0, 1));
        assert!(late.is_failed());
        assert!(!late.record(ObjectiveEvent::DragonSlain), "too late");
        assert!(!late.is_done());

        let mut rise = ObjectiveState::new(Objective::Ascent { level: 8, minutes: 4 });
        assert!(!rise.record(at(100.0, 7)));
        assert!(rise.record(at(101.0, 8)));
        let mut slow = ObjectiveState::new(Objective::Ascent { level: 8, minutes: 4 });
        assert!(!slow.record(at(240.0, 8)), "reached as the time ran out");
        assert!(slow.is_failed());
        let run = RunObjectives(vec![slow]);
        assert_eq!(run.completed(), 0);
        assert!(!run.all_done());
    }

    #[test]
    fn a_cull_counts_only_the_kills_made_while_standing_in_its_ring() {
        let mut cull =
            RunObjectives(vec![ObjectiveState::new(Objective::Cull { at: (20, 0), radius: 64.0, count: 3 })]);
        let kill = ObjectiveEvent::Slain { kind: MonsterKind::Slime, elite: false };
        let (cx, cy) = WorldMap::tile_center(20, 0);
        let (inside, outside) = (Some((cx, cy + 63.0)), Some((cx + 65.0, cy)));
        assert!(cull.record(kill).is_empty(), "before any step the hero stood nowhere");
        assert_eq!(cull.0[0].progress, 0);
        cull.record(step(outside));
        cull.record(kill);
        assert_eq!(cull.0[0].progress, 0, "a kill made outside the ring counts for nothing");
        assert_eq!(cull.places(), [Place::Cull { at: (20, 0), radius: 64.0, slain: 0.0 }]);
        cull.record(step(inside));
        cull.record(kill);
        cull.record(ObjectiveEvent::Slain { kind: MonsterKind::Bat, elite: true });
        assert_eq!(cull.0[0].progress, 2, "any kind counts, an elite too");
        let Place::Cull { slain, .. } = cull.places()[0] else { panic!() };
        assert!((slain - 2.0 / 3.0).abs() < 1e-6);
        cull.record(step(None));
        cull.record(kill);
        assert_eq!(cull.0[0].progress, 2, "no hero, no kill of theirs in the ring");
        cull.record(step(inside));
        assert_eq!(cull.record(kill), [0]);
        assert!(cull.places().is_empty(), "a finished ring leaves the world");
        assert_eq!(cull.nearest_place((0.0, 0.0)), None);
    }

    #[test]
    fn a_sprint_is_won_at_the_stone_in_time_or_missed_for_good() {
        let at = |hero: Option<(f32, f32)>, elapsed: f32| ObjectiveEvent::Step {
            seconds: 1.0 / 60.0,
            hero,
            elapsed,
            level: 1,
        };
        let sprint = Objective::Sprint { at: (40, 0), minutes: 2 };
        let mut fast = RunObjectives(vec![ObjectiveState::new(sprint)]);
        assert_eq!(fast.places(), [Place::Stone { at: (40, 0) }]);
        assert_eq!(fast.nearest_place((0.0, 0.0)), Some(WorldMap::tile_center(40, 0)));
        assert!(fast.record(at(on((38, 0)), 60.0)).is_empty(), "two tiles short");
        assert_eq!(fast.record(at(on((40, 0)), 119.0)), [0]);
        assert!(fast.places().is_empty());
        let mut slow = ObjectiveState::new(sprint);
        slow.record(at(on((10, 0)), 100.0));
        assert!(!slow.record(at(on((40, 0)), 120.0)), "the time ran out as the hero got there");
        assert!(slow.is_failed());
        assert!(!slow.record(at(on((40, 0)), 121.0)));
        assert!(RunObjectives(vec![slow]).places().is_empty(), "a missed race leaves no stone");
    }

    #[test]
    fn a_purge_counts_its_kind_in_time_or_is_missed_for_good() {
        let bat = ObjectiveEvent::Slain { kind: MonsterKind::Bat, elite: false };
        let slime = ObjectiveEvent::Slain { kind: MonsterKind::Slime, elite: false };
        let at = |elapsed: f32| ObjectiveEvent::Step { seconds: 1.0 / 60.0, hero: None, elapsed, level: 1 };
        let purge = Objective::Purge { kind: MonsterKind::Bat, count: 2, minutes: 3 };
        let mut quick = ObjectiveState::new(purge);
        quick.record(slime);
        quick.record(bat);
        quick.record(at(100.0));
        assert_eq!(quick.progress, 1, "only its kind counts");
        quick.record(ObjectiveEvent::Slain { kind: MonsterKind::Bat, elite: true });
        assert!(quick.is_done(), "its elite counts too");
        let mut late = ObjectiveState::new(purge);
        late.record(bat);
        late.record(at(180.0));
        assert!(late.is_failed());
        assert!(!late.record(bat), "too late");
        assert!(!late.is_done());
    }

    #[test]
    fn a_wander_counts_the_ground_covered_on_foot_but_not_teleports() {
        let mut wander = ObjectiveState::new(Objective::Wander { tiles: 10 });
        let walk = |x: f32| step(Some((x, 0.0)));
        wander.record(walk(0.0));
        assert_eq!(wander.progress, 0, "the first step only marks where the hero stands");
        // 80 world units a second, a tile every 0.2 s.
        for frame in 1..=60 {
            wander.record(walk(frame as f32 * 80.0 / 60.0));
        }
        assert_eq!(wander.progress, 5, "80 world units are five tiles");
        // Walking back counts as much as walking on.
        for frame in (10..60).rev() {
            wander.record(walk(frame as f32 * 80.0 / 60.0));
        }
        assert_eq!(wander.progress, 9, "most of the way back, over nine tiles: {}", wander.clock);
        wander.record(walk(5_000.0));
        assert_eq!(wander.progress, 9, "a teleport covers no ground");
        wander.record(step(None));
        wander.record(walk(0.0));
        assert_eq!(wander.progress, 9, "nor does coming back after there was no hero");
        let done = (1..=30).filter(|&frame| wander.record(walk(frame as f32 * 2.0))).count();
        assert_eq!(done, 1);
        assert_eq!(wander.progress, 10, "capped at the goal");
    }

    #[test]
    fn only_the_open_places_are_pointed_at_and_the_nearest_first() {
        let objectives = RunObjectives(vec![
            ObjectiveState::new(Objective::Relic { at: (30, 0) }),
            ObjectiveState::new(Objective::Shrine { at: (-10, 0), seconds: 10, radius: 40.0 }),
            ObjectiveState { progress: 1, ..ObjectiveState::new(Objective::Relic { at: (1, 0) }) },
        ]);
        assert_eq!(objectives.nearest_place((0.0, 0.0)), Some(WorldMap::tile_center(-10, 0)));
        assert_eq!(objectives.nearest_place((400.0, 0.0)), Some(WorldMap::tile_center(30, 0)));
        assert_eq!(RunObjectives::default().nearest_place((0.0, 0.0)), None);
    }
}
