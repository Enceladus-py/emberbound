//! The bond with each dragon friend (#650). The most points of one flight over
//! the ember vale ([`crate::flight`]) and the runs played side by side earn that
//! dragon hearts ([`BondRules::hearts`]), each once and for good, and each heart
//! makes its breath a little stronger. No heart is bought and none is lost by
//! staying away.
//!
//! The numbers are data: `assets/data/bond.ron`.

use serde::{Deserialize, Serialize};

use crate::flight::FlightRules;
use crate::progression::HeroStats;
use crate::tuning::{TuningError, check_numbers};

/// The bond with one dragon, saved as `bond.<dragon>=<best>:<runs>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Bond {
    /// The most points in one flight.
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

/// What a flight was worth.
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
    /// Points in one flight for a bronze, a silver and a gold medal: a heart
    /// each.
    pub medals: [u32; 3],
    /// Runs together for a heart each, and how long one must last to count.
    pub runs: [u32; 2],
    pub run_seconds: f32,
    /// The share each heart adds to what the dragon's breath does.
    pub breath: f32,
    pub flight: FlightRules,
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
        check_numbers("bond", &[("run_seconds", rules.run_seconds, false), ("breath", rules.breath, false)])?;
        rules.flight.validate()?;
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn bad_rules_are_refused() {
        let text = SHIPPED_BOND.replacen("(15, 30, 50)", "(40, 30, 50)", 1);
        assert!(BondRules::from_ron(&text).is_err());
        assert!(BondRules::from_ron(&SHIPPED_BOND.replacen("trails: ", "trails: 0, //", 1)).is_err());
    }
}
