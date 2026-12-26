//! The bond with each dragon friend (#650). In the camp's meadow the dragon
//! chases sparks behind the hero ([`Chase`]): it flies where they ran, so the
//! hero steers it by their own way. The most caught in one game and the runs
//! played side by side earn that dragon hearts ([`BondRules::hearts`]), each
//! once and for good, and each heart makes its breath a little stronger.
//! Nothing is bought, nothing runs out and nothing is lost by staying away.
//!
//! The numbers are data: `assets/data/bond.ron`.

use serde::{Deserialize, Serialize};

use crate::progression::HeroStats;
use crate::tuning::{TuningError, check_numbers};

/// The bond with one dragon, saved as `bond.<dragon>=<best>:<runs>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Bond {
    /// The most points in one game of the meadow.
    pub best: u32,
    /// Runs played with it at the hero's side.
    pub runs: u32,
}

impl Bond {
    pub fn to_text(self) -> String {
        format!("{}:{}", self.best, self.runs)
    }

    pub fn from_text(text: &str) -> Option<Self> {
        let (best, runs) = text.split_once(':')?;
        Some(Self { best: best.parse().ok()?, runs: runs.parse().ok()? })
    }
}

/// What a game was worth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Medal {
    Bronze,
    Silver,
    Gold,
}

impl Medal {
    pub const ALL: [Medal; 3] = [Medal::Bronze, Medal::Silver, Medal::Gold];
}

/// How the bond grows and what it gives, as read from `assets/data/bond.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BondRules {
    /// Points in one game for a bronze, a silver and a gold medal: a heart
    /// each.
    pub medals: [u32; 3],
    /// Runs together for a heart each, and how long one must last to count.
    pub runs: [u32; 2],
    pub run_seconds: f32,
    /// The share each heart adds to what the dragon's breath does.
    pub breath: f32,
    pub chase: ChaseRules,
}

/// The game in the meadow. Distances are camp units across the screen.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChaseRules {
    /// How long a game lasts.
    pub seconds: f32,
    /// How near a spark the dragon must fly to catch it, steps up the screen
    /// counted double.
    pub reach: f32,
    /// How many sparks there are at once, how soon another follows one that is
    /// gone, and how long one burns.
    pub at_once: usize,
    pub every: f32,
    pub burns: f32,
    /// Every which spark is golden, what it is worth, and how it circles: how
    /// wide and how many radians a second.
    pub golden_every: u32,
    pub golden_worth: u32,
    pub golden_circle: f32,
    pub golden_turn: f32,
}

/// The shipped rules, embedded in every build.
pub const SHIPPED_BOND: &str = include_str!("../../../assets/data/bond.ron");

impl Default for BondRules {
    fn default() -> Self {
        Self::shipped()
    }
}

impl BondRules {
    /// The rules every build ships with. Its tests make sure they load.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_BOND).unwrap_or_else(|error| panic!("assets/data/bond.ron: {error}"))
    }

    /// Reads and validates a bond file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let rules: BondRules = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        let chase = &rules.chase;
        check_numbers(
            "bond",
            &[
                ("run_seconds", rules.run_seconds, false),
                ("breath", rules.breath, false),
                ("chase.seconds", chase.seconds, true),
                ("chase.reach", chase.reach, true),
                ("chase.every", chase.every, true),
                ("chase.burns", chase.burns, true),
                ("chase.golden_circle", chase.golden_circle, false),
                ("chase.golden_turn", chase.golden_turn, false),
            ],
        )?;
        if chase.at_once == 0 || chase.golden_every == 0 {
            return Err(TuningError("bond: chase: at_once and golden_every must be at least 1".into()));
        }
        let climbs = |steps: &[u32]| steps[0] > 0 && steps.windows(2).all(|pair| pair[0] < pair[1]);
        if !climbs(&rules.medals) || !climbs(&rules.runs) {
            return Err(TuningError("bond: medals and runs must each climb from above 0".into()));
        }
        Ok(rules)
    }

    /// The most hearts a dragon can have.
    pub fn most_hearts(&self) -> u32 {
        (self.medals.len() + self.runs.len()) as u32
    }

    /// The hearts `bond` has earned: one for each medal and each count of runs.
    pub fn hearts(&self, bond: Bond) -> u32 {
        let reached = |steps: &[u32], count: u32| steps.iter().filter(|&&step| count >= step).count();
        (reached(&self.medals, bond.best) + reached(&self.runs, bond.runs)) as u32
    }

    /// A bond with `hearts` hearts, the medals first: for scenarios and replays.
    pub fn with_hearts(&self, hearts: u32) -> Bond {
        let step =
            |steps: &[u32], count: usize| if count == 0 { 0 } else { steps[count.min(steps.len()) - 1] };
        let hearts = hearts as usize;
        Bond {
            best: step(&self.medals, hearts),
            runs: step(&self.runs, hearts.saturating_sub(self.medals.len())),
        }
    }

    /// The medal `points` earn.
    pub fn medal(&self, points: u32) -> Option<Medal> {
        Medal::ALL
            .into_iter()
            .zip(self.medals)
            .rev()
            .find(|(_, needs)| points >= *needs)
            .map(|(medal, _)| medal)
    }

    /// The points the next medal after `points` needs; `None` past gold.
    pub fn next_medal(&self, points: u32) -> Option<u32> {
        self.medals.into_iter().find(|needs| points < *needs)
    }

    /// The runs together the next heart needs after `runs`; `None` past the
    /// last.
    pub fn next_runs(&self, runs: u32) -> Option<u32> {
        self.runs.into_iter().find(|needs| runs < *needs)
    }

    /// How much stronger `hearts` make the breath: 1 is as it was.
    pub fn breath_times(&self, hearts: u32) -> f32 {
        1.0 + self.breath * hearts.min(self.most_hearts()) as f32
    }

    /// Strengthens a run's starting stats by a dragon's `hearts`.
    pub fn strengthen(&self, hearts: u32, stats: &mut HeroStats) {
        stats.companion_damage *= self.breath_times(hearts);
    }
}

/// A spark over the meadow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spark {
    /// Which it is, counted from the game's first.
    pub id: u32,
    home: (f32, f32),
    pub age: f32,
    pub golden: bool,
}

impl Spark {
    /// Where it is: a golden one circles its place.
    pub fn at(&self, rules: &ChaseRules) -> (f32, f32) {
        if !self.golden {
            return self.home;
        }
        let turn = self.age * rules.golden_turn;
        let (x, y) = (crate::math::cos(turn), crate::math::sin(turn));
        (self.home.0 + x * rules.golden_circle, self.home.1 + y * rules.golden_circle * 0.5)
    }

    /// How much of its burning is left, 1 to 0.
    pub fn left(&self, rules: &ChaseRules) -> f32 {
        (1.0 - self.age / rules.burns).clamp(0.0, 1.0)
    }
}

/// A game in the meadow. Menus only: it is played in the camp, never in a run.
#[derive(Debug, Clone, PartialEq)]
pub struct Chase {
    /// Seconds left.
    pub left: f32,
    pub points: u32,
    pub sparks: Vec<Spark>,
    /// Seconds to the next spark, and how many there were.
    due: f32,
    born: u32,
}

impl Chase {
    pub fn new(rules: &ChaseRules) -> Self {
        Self { left: rules.seconds, points: 0, sparks: Vec::new(), due: 0.0, born: 0 }
    }

    pub fn over(&self) -> bool {
        self.left <= 0.0
    }

    /// Plays `seconds` on, the dragon at `dragon` and a new spark wherever
    /// `spot` says. Returns the sparks it caught.
    pub fn step(
        &mut self,
        seconds: f32,
        dragon: (f32, f32),
        rules: &ChaseRules,
        mut spot: impl FnMut() -> (f32, f32),
    ) -> Vec<Spark> {
        self.left = (self.left - seconds).max(0.0);
        for spark in &mut self.sparks {
            spark.age += seconds;
        }
        let near = |spark: &Spark| {
            let at = spark.at(rules);
            let (dx, dy) = (at.0 - dragon.0, (at.1 - dragon.1) * 2.0);
            dx * dx + dy * dy <= rules.reach * rules.reach
        };
        let (caught, still): (Vec<Spark>, Vec<Spark>) = self.sparks.iter().partition(|spark| near(spark));
        self.sparks = still;
        self.sparks.retain(|spark| spark.age < rules.burns);
        self.points +=
            caught.iter().map(|spark| if spark.golden { rules.golden_worth } else { 1 }).sum::<u32>();
        self.due -= seconds;
        if self.due <= 0.0 && self.sparks.len() < rules.at_once && !self.over() {
            self.born += 1;
            let golden = self.born.is_multiple_of(rules.golden_every);
            self.sparks.push(Spark { id: self.born, home: spot(), age: 0.0, golden });
            self.due = rules.every;
        }
        caught
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::{HubTable, PlaceId};
    use crate::ports::RandomSource;
    use crate::ports::testing::TestRng;

    /// Plays a game as someone who runs at the nearest spark, `slack` seconds
    /// late to change their mind, the dragon trotting behind as the camp's does.
    fn play(seed: u64, slack: f32) -> u32 {
        let (rules, hub) = (BondRules::shipped().chase, HubTable::shipped());
        let meadow = hub.place(PlaceId::Meadow).unwrap().clone();
        let mut rng = TestRng(seed);
        let mut game = Chase::new(&rules);
        let (mut hero, mut dragon, mut aim, mut wait) = (meadow.at, meadow.at, None, 0.0);
        let dt = 1.0 / 60.0;
        while !game.over() {
            game.step(dt, dragon, &rules, || {
                hub.spot_in(PlaceId::Meadow, || rng.range(-1.0, 1.0)).expect("open ground")
            });
            wait -= dt;
            if wait <= 0.0 {
                wait = slack;
                let far = |spark: &Spark| {
                    let at = spark.at(&rules);
                    crate::math::hypot(at.0 - dragon.0, at.1 - dragon.1)
                };
                let near = game.sparks.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
                aim = near.map(|spark| spark.at(&rules));
            }
            if let Some(to) = aim {
                // Run a little past it, so the dragon behind goes through.
                let (dx, dy) = (to.0 - dragon.0, to.1 - dragon.1);
                let length = crate::math::hypot(dx, dy).max(0.01);
                let to = (to.0 + dx / length * 30.0, to.1 + dy / length * 30.0);
                let (dx, dy) = (to.0 - hero.0, to.1 - hero.1);
                let length = crate::math::hypot(dx, dy).max(0.01);
                let stride = (hub.speed * dt).min(length);
                hero = hub.walk(hero, (dx / length * stride, dy / length * stride));
            }
            let ease = 1.0 - crate::math::exp(-4.0 * dt);
            dragon = (dragon.0 + (hero.0 - dragon.0) * ease, dragon.1 + (hero.1 - dragon.1) * ease);
        }
        game.points
    }

    /// A slow player has the bronze, a quick one the gold, and nobody gets
    /// either by standing still.
    #[test]
    fn the_medals_ask_for_what_players_can_do() {
        let rules = BondRules::shipped();
        let mean = |slack: f32| (1..=20).map(|seed| play(seed * 7919, slack)).sum::<u32>() as f32 / 20.0;
        let (quick, slow) = (mean(0.05), mean(1.2));
        let [bronze, silver, gold] = rules.medals.map(|points| points as f32);
        assert!(slow >= bronze, "slow {slow}, quick {quick}");
        assert!(slow < gold && quick >= gold, "slow {slow}, quick {quick}, silver {silver}");
        let mut idle = Chase::new(&rules.chase);
        while !idle.over() {
            idle.step(0.1, (0.0, 0.0), &rules.chase, || (100.0, 0.0));
        }
        assert_eq!(idle.points, 0);
    }

    #[test]
    fn hearts_come_from_medals_and_runs_and_strengthen_the_breath() {
        let rules = BondRules::shipped();
        assert_eq!(rules.hearts(Bond::default()), 0);
        let medals = Bond { best: rules.medals[1], runs: 0 };
        assert_eq!((rules.hearts(medals), rules.medal(medals.best)), (2, Some(Medal::Silver)));
        let all = Bond { best: rules.medals[2], runs: rules.runs[1] };
        assert_eq!(rules.hearts(all), rules.most_hearts());
        assert!((0..=rules.most_hearts()).all(|hearts| rules.hearts(rules.with_hearts(hearts)) == hearts));
        assert_eq!((rules.next_medal(all.best), rules.next_runs(all.runs)), (None, None));
        let (mut plain, mut bonded) = (HeroStats::default(), HeroStats::default());
        rules.strengthen(0, &mut plain);
        assert_eq!(plain, HeroStats::default());
        rules.strengthen(5, &mut bonded);
        let times = bonded.companion_damage / plain.companion_damage;
        assert!(times > 1.05 && times <= 1.25, "a help, no need: {times}");
        assert_eq!(Bond::from_text(&all.to_text()), Some(all));
        assert_eq!(Bond::from_text("7"), None);
    }

    #[test]
    fn a_golden_spark_circles_and_counts_more_and_all_burn_out() {
        let rules = BondRules::shipped().chase;
        let far = (9_999.0, 0.0);
        let mut game = Chase::new(&rules);
        while game.born < rules.golden_every {
            game.step(rules.burns, far, &rules, || (0.0, 0.0));
        }
        let spark = *game.sparks.last().unwrap();
        assert!(spark.golden);
        let before = spark.at(&rules);
        game.step(0.2, far, &rules, || far);
        let golden = *game.sparks.iter().find(|other| other.id == spark.id).unwrap();
        assert_ne!(golden.at(&rules), before);
        let caught = game.step(0.0, golden.at(&rules), &rules, || far);
        assert!(caught.contains(&golden) && game.points == rules.golden_worth, "{game:?}");
    }

    #[test]
    fn bad_rules_are_refused() {
        let text = SHIPPED_BOND.replacen("(15, 30, 50)", "(40, 30, 50)", 1);
        assert!(BondRules::from_ron(&text).is_err());
        assert!(BondRules::from_ron(&SHIPPED_BOND.replacen("at_once: ", "at_once: 0, //", 1)).is_err());
    }
}
