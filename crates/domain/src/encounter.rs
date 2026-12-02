//! Encounter context: the director that paces a run.
//!
//! The director decides *what* should enter the valley and *when*. Where a
//! monster appears on screen is a presentation concern left to the adapter.

use serde::{Deserialize, Serialize};

use crate::bestiary::{DragonKind, MonsterKind};
use crate::ports::RandomSource;
use crate::tuning::{TuningError, check_numbers};

/// Something the director wants spawned.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpawnOrder {
    Monster { kind: MonsterKind, difficulty: f32 },
    Dragon(DragonKind),
}

/// How the director paces a run, as read from `assets/data/director.ron`.
/// "Seconds" are seconds of the run; `per_dragon` is per dragon slain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pacing {
    /// Seconds before the first wave.
    pub first_wave_after: f32,
    /// Kills needed (since the previous dragon fell) to lure out each
    /// dragon, one entry per dragon in the order they are fought.
    pub kills_to_lure: Vec<u32>,
    /// Most spawn waves a single tick may fire. A long frame hitch or a
    /// resume after a pause fires the waves that were due, up to this many;
    /// any backlog beyond it is dropped so the valley isn't flooded.
    pub max_waves_per_tick: u32,
    pub difficulty: DifficultyCurve,
    pub monster_cap: MonsterCap,
    pub spawn_interval: SpawnInterval,
    pub packs: Packs,
    /// Which monsters a wave may bring, and how often, as the run goes on.
    /// The last stage reached (by dragons slain, then by seconds) applies.
    pub stages: Vec<Stage>,
}

/// The difficulty fed into the bestiary: `1.0 + per_dragon * slain +
/// seconds / plus_one_every`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyCurve {
    pub per_dragon: f32,
    /// Seconds for difficulty to grow by 1.0.
    pub plus_one_every: f32,
}

/// Most lesser monsters alive at once.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonsterCap {
    pub base: f32,
    pub per_dragon: f32,
    /// Seconds for the cap to grow by one.
    pub plus_one_every: f32,
    pub max: u32,
    /// The cap while a dragon is out: `base + per_dragon * slain`.
    pub during_dragon: DragonCap,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DragonCap {
    pub base: u32,
    pub per_dragon: u32,
}

/// Seconds between waves: `base - per_dragon * slain - seconds /
/// minus_one_every`, at least `min`, times `during_dragon` while a dragon
/// is out.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpawnInterval {
    pub base: f32,
    pub per_dragon: f32,
    /// Seconds for the interval to shrink by one second.
    pub minus_one_every: f32,
    pub min: f32,
    pub during_dragon: f32,
}

/// Occasionally a small pack arrives together instead of one monster.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Packs {
    pub chance: f32,
    pub size: u32,
}

/// The monster mix from `dragons_slain` dragons and `after_seconds` on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub dragons_slain: u32,
    pub after_seconds: f32,
    /// (kind, relative weight) pairs.
    pub monsters: Vec<(MonsterKind, f32)>,
}

/// The shipped director file, embedded in every build.
pub const SHIPPED_PACING: &str = include_str!("../../../assets/data/director.ron");

impl Default for Pacing {
    fn default() -> Self {
        Self::shipped()
    }
}

impl Pacing {
    /// The pacing every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_PACING).unwrap_or_else(|error| panic!("assets/data/director.ron: {error}"))
    }

    /// Reads and validates a director file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let pacing: Pacing = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        pacing.validate()?;
        Ok(pacing)
    }

    /// Checks no number is out of range and the stages cover the whole run.
    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        check_numbers("director", &[("first_wave_after", self.first_wave_after, false)])?;
        if self.kills_to_lure.len() != DragonKind::ALL.len() {
            return fail(format!(
                "kills_to_lure: needs one entry per dragon ({}), found {}",
                DragonKind::ALL.len(),
                self.kills_to_lure.len()
            ));
        }
        if self.kills_to_lure.contains(&0) {
            return fail("kills_to_lure: every entry must be at least 1".into());
        }
        if self.max_waves_per_tick == 0 {
            return fail("max_waves_per_tick must be at least 1".into());
        }
        let DifficultyCurve { per_dragon, plus_one_every } = self.difficulty;
        check_numbers(
            "difficulty",
            &[("per_dragon", per_dragon, false), ("plus_one_every", plus_one_every, true)],
        )?;
        let MonsterCap { base, per_dragon, plus_one_every, max, during_dragon } = self.monster_cap;
        check_numbers(
            "monster_cap",
            &[
                ("base", base, true),
                ("per_dragon", per_dragon, false),
                ("plus_one_every", plus_one_every, true),
            ],
        )?;
        if max == 0 || during_dragon.base == 0 {
            return fail("monster_cap: max and during_dragon.base must be at least 1".into());
        }
        let SpawnInterval { base, per_dragon, minus_one_every, min, during_dragon } = self.spawn_interval;
        check_numbers(
            "spawn_interval",
            &[
                ("base", base, true),
                ("per_dragon", per_dragon, false),
                ("minus_one_every", minus_one_every, true),
                ("min", min, true),
                ("during_dragon", during_dragon, true),
            ],
        )?;
        if !(0.0..=1.0).contains(&self.packs.chance) || self.packs.size == 0 {
            return fail("packs: chance must be between 0.0 and 1.0 and size at least 1".into());
        }
        match self.stages.first() {
            Some(first) if first.dragons_slain == 0 && first.after_seconds == 0.0 => {}
            _ => {
                return fail(
                    "stages: the first stage must start at dragons_slain: 0, after_seconds: 0.0".into(),
                );
            }
        }
        for (index, stage) in self.stages.iter().enumerate() {
            let name = format!("stages[{index}]");
            check_numbers(&name, &[("after_seconds", stage.after_seconds, false)])?;
            if let Some(previous) = index.checked_sub(1).map(|i| &self.stages[i])
                && (stage.dragons_slain, stage.after_seconds)
                    <= (previous.dragons_slain, previous.after_seconds)
            {
                return fail(format!("{name}: stages must be in order of dragons_slain, then after_seconds"));
            }
            if stage.monsters.is_empty() {
                return fail(format!("{name}: needs at least one monster"));
            }
            for (position, (kind, _)) in stage.monsters.iter().enumerate() {
                if stage.monsters[..position].iter().any(|(earlier, _)| earlier == kind) {
                    return fail(format!("{name}: {kind:?} is listed twice"));
                }
            }
            for (kind, weight) in &stage.monsters {
                check_numbers(&name, &[(&format!("{kind:?} weight"), *weight, true)])?;
            }
        }
        Ok(())
    }

    /// The monster mix after `dragons_slain` dragons and `seconds` of the run.
    fn stage(&self, dragons_slain: u32, seconds: f32) -> &Stage {
        self.stages
            .iter()
            .rfind(|stage| stage.dragons_slain <= dragons_slain && stage.after_seconds <= seconds)
            .expect("validated: the first stage starts at 0")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Director {
    pacing: Pacing,
    elapsed: f32,
    spawn_timer: f32,
    kills_since_dragon: u32,
    next_dragon: Option<DragonKind>,
    dragon_active: bool,
    dragons_slain: u32,
}

impl Default for Director {
    fn default() -> Self {
        Self::new(Pacing::shipped())
    }
}

impl Director {
    /// A director at the start of a run, paced by `pacing`.
    pub fn new(pacing: Pacing) -> Self {
        Self {
            elapsed: 0.0,
            spawn_timer: pacing.first_wave_after,
            kills_since_dragon: 0,
            next_dragon: Some(DragonKind::MossWyrm),
            dragon_active: false,
            dragons_slain: 0,
            pacing,
        }
    }

    /// Swaps in other pacing (reloaded tuning data) mid-run. The run's
    /// clock, kills and dragons stay; the next wave keeps its timer.
    pub fn set_pacing(&mut self, pacing: Pacing) {
        self.pacing = pacing;
    }

    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    pub fn dragons_slain(&self) -> u32 {
        self.dragons_slain
    }

    pub fn dragon_active(&self) -> bool {
        self.dragon_active
    }

    /// The dragon that will appear next (or is being fought right now).
    pub fn next_dragon(&self) -> Option<DragonKind> {
        self.next_dragon
    }

    /// All three dragons are dead: the run is won.
    pub fn is_complete(&self) -> bool {
        self.next_dragon.is_none()
    }

    /// How close the hero is to luring out the next dragon, `0.0..=1.0`.
    pub fn lure_progress(&self) -> f32 {
        if self.dragon_active || self.is_complete() {
            return 1.0;
        }
        (self.kills_since_dragon as f32 / self.kills_needed() as f32).min(1.0)
    }

    /// Overall difficulty scalar fed into the bestiary.
    pub fn difficulty(&self) -> f32 {
        let curve = &self.pacing.difficulty;
        1.0 + self.dragons_slain as f32 * curve.per_dragon + self.elapsed / curve.plus_one_every
    }

    /// Most lesser monsters allowed alive at once.
    pub fn monster_cap(&self) -> usize {
        let cap = &self.pacing.monster_cap;
        if self.dragon_active {
            let extra = self.dragons_slain.saturating_mul(cap.during_dragon.per_dragon);
            return cap.during_dragon.base.saturating_add(extra) as usize;
        }
        (cap.base + self.dragons_slain as f32 * cap.per_dragon + self.elapsed / cap.plus_one_every)
            .min(cap.max as f32) as usize
    }

    fn kills_needed(&self) -> u32 {
        let kills = &self.pacing.kills_to_lure;
        kills[(self.dragons_slain as usize).min(kills.len() - 1)]
    }

    fn spawn_interval(&self) -> f32 {
        let interval = &self.pacing.spawn_interval;
        let base = (interval.base
            - self.dragons_slain as f32 * interval.per_dragon
            - self.elapsed / interval.minus_one_every)
            .max(interval.min);
        if self.dragon_active { base * interval.during_dragon } else { base }
    }

    fn pick_monster(&self, rng: &mut dyn RandomSource) -> MonsterKind {
        let table = &self.pacing.stage(self.dragons_slain, self.elapsed).monsters;
        let total: f32 = table.iter().map(|(_, w)| w).sum();
        let mut roll = rng.range(0.0, total);
        for (kind, weight) in table {
            if roll < *weight {
                return *kind;
            }
            roll -= weight;
        }
        table[table.len() - 1].0
    }

    /// Advances the run by `dt` seconds and returns what should spawn now.
    /// `alive_monsters` is the number of lesser monsters currently alive.
    pub fn tick(&mut self, dt: f32, alive_monsters: usize, rng: &mut dyn RandomSource) -> Vec<SpawnOrder> {
        let mut orders = Vec::new();
        if self.is_complete() {
            return orders;
        }
        self.elapsed += dt;

        if !self.dragon_active
            && self.kills_since_dragon >= self.kills_needed()
            && let Some(dragon) = self.next_dragon
        {
            self.dragon_active = true;
            orders.push(SpawnOrder::Dragon(dragon));
        }

        // The timer carries its overshoot into the next interval, so the
        // spawn rate doesn't depend on the frame rate.
        self.spawn_timer -= dt;
        let mut spawned = 0;
        let mut waves = 0;
        while self.spawn_timer <= 0.0 {
            if waves == self.pacing.max_waves_per_tick {
                self.spawn_timer = self.spawn_interval();
                break;
            }
            waves += 1;
            self.spawn_timer += self.spawn_interval();
            let room = self.monster_cap().saturating_sub(alive_monsters + spawned);
            // Occasionally a small pack arrives together.
            let packs = self.pacing.packs;
            let pack = if rng.chance(packs.chance) { packs.size as usize } else { 1 };
            let kind = self.pick_monster(rng);
            for _ in 0..pack.min(room) {
                orders.push(SpawnOrder::Monster { kind, difficulty: self.difficulty() });
                spawned += 1;
            }
        }
        orders
    }

    /// Call when a lesser monster dies.
    pub fn monster_killed(&mut self) {
        if !self.dragon_active {
            self.kills_since_dragon += 1;
        }
    }

    /// Call when the active dragon dies. Returns `true` if it was the last
    /// one, i.e. the run is won.
    pub fn dragon_slain(&mut self) -> bool {
        if !self.dragon_active {
            return self.is_complete();
        }
        self.dragon_active = false;
        self.dragons_slain += 1;
        self.kills_since_dragon = 0;
        self.next_dragon = self.next_dragon.and_then(DragonKind::next);
        self.is_complete()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::TestRng;

    fn lure(director: &mut Director, rng: &mut TestRng) -> DragonKind {
        for _ in 0..200 {
            director.monster_killed();
        }
        director
            .tick(0.1, 0, rng)
            .into_iter()
            .find_map(|o| if let SpawnOrder::Dragon(d) = o { Some(d) } else { None })
            .expect("dragon should be lured")
    }

    #[test]
    fn opens_with_slimes_only() {
        let (mut director, mut rng) = (Director::default(), TestRng(7));
        let mut seen = 0;
        for _ in 0..200 {
            for order in director.tick(0.1, 0, &mut rng) {
                assert!(matches!(order, SpawnOrder::Monster { kind: MonsterKind::Slime, .. }));
                seen += 1;
            }
        }
        assert!(seen > 5);
    }

    #[test]
    fn respects_the_monster_cap() {
        let (mut director, mut rng) = (Director::default(), TestRng(3));
        for _ in 0..100 {
            // The cap grows over time, so a full valley is checked against
            // the cap the director will use for this very tick.
            let cap = director.monster_cap() + 1;
            assert!(director.tick(0.5, cap, &mut rng).is_empty());
        }
    }

    #[test]
    fn three_dragons_in_order_then_victory() {
        let (mut director, mut rng) = (Director::default(), TestRng(11));
        assert_eq!(lure(&mut director, &mut rng), DragonKind::MossWyrm);
        assert!(director.dragon_active());
        // No second dragon while one is active, however many kills.
        for _ in 0..100 {
            director.monster_killed();
            assert!(!director.tick(0.1, 0, &mut rng).iter().any(|o| matches!(o, SpawnOrder::Dragon(_))));
        }
        assert!(!director.dragon_slain());
        assert_eq!(director.lure_progress(), 0.0);
        assert_eq!(lure(&mut director, &mut rng), DragonKind::FrostDrake);
        assert!(!director.dragon_slain());
        assert_eq!(lure(&mut director, &mut rng), DragonKind::AshenTyrant);
        assert!(director.dragon_slain());
        assert!(director.is_complete());
        assert!(director.tick(1.0, 0, &mut rng).is_empty());
    }

    /// Ticks a fresh director for `seconds` at a fixed `dt` with an empty
    /// valley and returns how many ticks fired a wave (one wave per tick at
    /// most, as long as `dt` is shorter than the spawn interval).
    fn waves_over(seconds: f32, dt: f32) -> usize {
        let (mut director, mut rng) = (Director::default(), TestRng(9));
        let ticks = (seconds / dt).round() as usize;
        (0..ticks).filter(|_| !director.tick(dt, 0, &mut rng).is_empty()).count()
    }

    #[test]
    fn spawn_rate_does_not_depend_on_frame_rate() {
        let slow = waves_over(60.0, 1.0 / 30.0);
        let fast = waves_over(60.0, 1.0 / 144.0);
        assert!(slow > 40, "expected a steady stream of waves, got {slow}");
        assert!(slow.abs_diff(fast) <= 1, "30 fps: {slow} waves, 144 fps: {fast} waves");
        // A choppy 4 fps tick drops up to a quarter second per wave unless
        // the overshoot is carried, which makes the difference obvious.
        let choppy = waves_over(60.0, 0.25);
        assert!(choppy.abs_diff(fast) <= 1, "4 fps: {choppy} waves, 144 fps: {fast} waves");
    }

    #[test]
    fn a_long_hitch_fires_the_due_waves_up_to_a_cap() {
        let (mut director, mut rng) = (Director::default(), TestRng(4));
        // One wave is due at 0.5 s, then one every ~1.1 s: a 3 s hitch owes
        // three waves.
        // The same RNG draws happen per wave, so one 3 s tick must spawn
        // exactly what 3 s of small ticks spawn.
        let spawned = director.tick(3.0, 0, &mut rng).len();
        let (mut smooth, mut rng) = (Director::default(), TestRng(4));
        let expected: usize = (0..432).map(|_| smooth.tick(1.0 / 144.0, 0, &mut rng).len()).sum();
        assert_eq!(spawned, expected);
        // A huge hitch is capped and doesn't leave a backlog behind it.
        let (mut director, mut rng) = (Director::default(), TestRng(4));
        let spawned = director.tick(60.0, 0, &mut rng).len();
        let pacing = Pacing::shipped();
        assert!(spawned <= (pacing.max_waves_per_tick * pacing.packs.size) as usize);
        assert!(director.tick(0.01, 0, &mut rng).is_empty());
    }

    #[test]
    fn hitch_waves_share_the_monster_cap() {
        let (mut director, mut rng) = (Director::default(), TestRng(4));
        let cap = director.monster_cap();
        // Three waves are due; the cap barely moves over 3 s.
        let spawned = director.tick(3.0, cap - 2, &mut rng).len();
        assert!(spawned <= 2, "only two free slots, got {spawned}");
    }

    #[test]
    fn difficulty_rises_with_dragons_slain() {
        let (mut director, mut rng) = (Director::default(), TestRng(5));
        let before = director.difficulty();
        lure(&mut director, &mut rng);
        director.dragon_slain();
        assert!(director.difficulty() > before);
    }

    #[test]
    fn the_shipped_pacing_loads_and_reads_back() {
        let pacing = Pacing::shipped();
        assert_eq!(pacing.kills_to_lure, [18, 30, 42]);
        let text = ron::ser::to_string_pretty(&pacing, Default::default()).unwrap();
        assert_eq!(Pacing::from_ron(&text), Ok(pacing));
    }

    #[test]
    fn the_last_stage_reached_sets_the_mix() {
        let pacing = Pacing::shipped();
        let kinds = |slain, seconds| -> Vec<MonsterKind> {
            pacing.stage(slain, seconds).monsters.iter().map(|(kind, _)| *kind).collect()
        };
        assert_eq!(kinds(0, 24.9), [MonsterKind::Slime]);
        assert_eq!(kinds(0, 25.0).len(), 3);
        assert!(kinds(1, 0.0).contains(&MonsterKind::Wyrmling));
        assert_eq!(pacing.stage(5, 999.0), pacing.stages.last().unwrap());
    }

    #[test]
    fn edited_pacing_changes_the_run() {
        let mut pacing = Pacing::shipped();
        pacing.kills_to_lure[0] = 2;
        pacing.stages[0].monsters = vec![(MonsterKind::Bat, 1.0)];
        let (mut director, mut rng) = (Director::new(pacing), TestRng(7));
        let orders = director.tick(1.0, 0, &mut rng);
        assert!(orders.iter().all(|o| matches!(o, SpawnOrder::Monster { kind: MonsterKind::Bat, .. })));
        director.monster_killed();
        director.monster_killed();
        assert_eq!(director.lure_progress(), 1.0);
        assert!(director.tick(0.01, 0, &mut rng).contains(&SpawnOrder::Dragon(DragonKind::MossWyrm)));
    }

    fn refused(edit: impl FnOnce(&mut Pacing)) -> String {
        let mut pacing = Pacing::shipped();
        edit(&mut pacing);
        let text = ron::ser::to_string(&pacing).unwrap();
        Pacing::from_ron(&text).expect_err("should be refused").0
    }

    #[test]
    fn malformed_files_are_refused_with_a_clear_error() {
        assert!(Pacing::from_ron("not ron at all").is_err());
        let typo = SHIPPED_PACING.replacen("first_wave_after", "first_wave", 1);
        assert!(Pacing::from_ron(&typo).unwrap_err().0.contains("first_wave"));

        assert_eq!(
            refused(|p| {
                p.kills_to_lure.pop();
            }),
            "kills_to_lure: needs one entry per dragon (3), found 2"
        );
        assert!(refused(|p| p.kills_to_lure[1] = 0).starts_with("kills_to_lure"));
        assert!(refused(|p| p.max_waves_per_tick = 0).starts_with("max_waves_per_tick"));
        assert_eq!(refused(|p| p.spawn_interval.min = 0.0), "spawn_interval: min must be above 0, got 0");
        assert!(
            refused(|p| p.difficulty.plus_one_every = f32::NAN).starts_with("difficulty: plus_one_every")
        );
        assert!(refused(|p| p.monster_cap.max = 0).starts_with("monster_cap"));
        assert!(refused(|p| p.packs.chance = 1.5).starts_with("packs"));
        assert!(
            refused(|p| {
                p.stages.remove(0);
            })
            .starts_with("stages: the first stage")
        );
        assert!(refused(|p| p.stages.swap(2, 3)).starts_with("stages[3]: stages must be in order"));
        assert!(refused(|p| p.stages[1].monsters.clear()).starts_with("stages[1]: needs at least one"));
        assert_eq!(
            refused(|p| p.stages[1].monsters.push((MonsterKind::Bat, 1.0))),
            "stages[1]: Bat is listed twice"
        );
        assert_eq!(
            refused(|p| p.stages[2].monsters[0].1 = -1.0),
            "stages[2]: Slime weight must be above 0, got -1"
        );
    }

    #[test]
    fn new_pacing_applies_mid_run() {
        let (mut director, mut rng) = (Director::default(), TestRng(2));
        director.tick(30.0, 0, &mut rng);
        let before = director.monster_cap();
        let mut pacing = Pacing::shipped();
        pacing.monster_cap.base += 10.0;
        director.set_pacing(pacing);
        assert_eq!(director.elapsed(), 30.0);
        assert_eq!(director.monster_cap(), before + 10);
    }
}
