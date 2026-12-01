//! Encounter context: the director that paces a run.
//!
//! The director decides *what* should enter the valley and *when*. Where a
//! monster appears on screen is a presentation concern left to the adapter.

use crate::bestiary::{DragonKind, MonsterKind};
use crate::ports::RandomSource;

/// Something the director wants spawned.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpawnOrder {
    Monster { kind: MonsterKind, difficulty: f32 },
    Dragon(DragonKind),
}

/// Kills needed (since the previous dragon fell) to lure out each dragon.
const KILLS_TO_LURE: [u32; 3] = [18, 30, 42];

/// Most spawn waves a single tick may fire. A long frame hitch or a resume
/// after a pause fires the waves that were due, up to this many; any backlog
/// beyond it is dropped so the valley isn't flooded all at once.
const MAX_WAVES_PER_TICK: u32 = 3;

#[derive(Debug, Clone, PartialEq)]
pub struct Director {
    elapsed: f32,
    spawn_timer: f32,
    kills_since_dragon: u32,
    next_dragon: Option<DragonKind>,
    dragon_active: bool,
    dragons_slain: u32,
}

impl Default for Director {
    fn default() -> Self {
        Self {
            elapsed: 0.0,
            spawn_timer: 0.5,
            kills_since_dragon: 0,
            next_dragon: Some(DragonKind::MossWyrm),
            dragon_active: false,
            dragons_slain: 0,
        }
    }
}

impl Director {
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

    /// Overall difficulty scalar fed into [`MonsterKind::spec`].
    pub fn difficulty(&self) -> f32 {
        1.0 + self.dragons_slain as f32 * 0.45 + self.elapsed / 300.0
    }

    /// Most lesser monsters allowed alive at once.
    pub fn monster_cap(&self) -> usize {
        if self.dragon_active {
            return 6 + self.dragons_slain as usize * 2;
        }
        (12.0 + self.dragons_slain as f32 * 8.0 + self.elapsed / 15.0).min(48.0) as usize
    }

    fn kills_needed(&self) -> u32 {
        KILLS_TO_LURE[(self.dragons_slain as usize).min(KILLS_TO_LURE.len() - 1)]
    }

    fn spawn_interval(&self) -> f32 {
        let base = (1.1 - self.dragons_slain as f32 * 0.2 - self.elapsed / 400.0).max(0.4);
        if self.dragon_active { base * 2.5 } else { base }
    }

    fn pick_monster(&self, rng: &mut dyn RandomSource) -> MonsterKind {
        // (kind, weight) tables grow nastier with every dragon slain.
        let table: &[(MonsterKind, f32)] = match self.dragons_slain {
            0 if self.elapsed < 25.0 => &[(MonsterKind::Slime, 1.0)],
            0 => &[(MonsterKind::Slime, 6.0), (MonsterKind::Bat, 3.0), (MonsterKind::Goblin, 1.0)],
            1 => &[
                (MonsterKind::Slime, 3.0),
                (MonsterKind::Bat, 3.0),
                (MonsterKind::Goblin, 3.0),
                (MonsterKind::Wyrmling, 1.0),
            ],
            _ => &[
                (MonsterKind::Slime, 1.0),
                (MonsterKind::Bat, 3.0),
                (MonsterKind::Goblin, 3.0),
                (MonsterKind::Wyrmling, 3.0),
            ],
        };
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
            if waves == MAX_WAVES_PER_TICK {
                self.spawn_timer = self.spawn_interval();
                break;
            }
            waves += 1;
            self.spawn_timer += self.spawn_interval();
            let room = self.monster_cap().saturating_sub(alive_monsters + spawned);
            // Occasionally a small pack arrives together.
            let pack = if rng.chance(0.3) { 3 } else { 1 };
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
        assert!(spawned <= MAX_WAVES_PER_TICK as usize * 3);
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
}
