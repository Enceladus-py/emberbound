//! The perfect dodge (#555): a special move started just before a blow
//! would have landed, whose untouchable time then turns that blow aside. It
//! slows time for a moment (looks only) and makes the hero's next strike
//! stronger. What counts, when, and what it pays; `combat` watches the blows.

use serde::{Deserialize, Serialize};

use crate::tuning::{TuningError, check_numbers};

/// The perfect dodge's numbers, `perfect_dodge` in
/// `assets/data/progression.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PerfectDodge {
    /// Seconds from the move's start within which a turned blow counts.
    pub window: f32,
    /// How fast time runs while slowed (1 = not slowed), and for how many
    /// seconds of the player's clock. Only how the game is shown: a run
    /// takes the same steps.
    pub slow_factor: f32,
    pub slow_seconds: f32,
    /// How much harder the next strike lands (0.5: half as hard again), and
    /// the seconds of fighting that bonus waits for it.
    pub bonus: f32,
    pub bonus_seconds: f32,
}

impl Default for PerfectDodge {
    fn default() -> Self {
        Self { window: 0.2, slow_factor: 0.35, slow_seconds: 0.35, bonus: 0.5, bonus_seconds: 2.0 }
    }
}

impl PerfectDodge {
    pub(crate) fn validate(&self) -> Result<(), TuningError> {
        check_numbers(
            "perfect_dodge",
            &[
                ("window", self.window, false),
                ("slow_factor", self.slow_factor, true),
                ("slow_seconds", self.slow_seconds, false),
                ("bonus", self.bonus, false),
                ("bonus_seconds", self.bonus_seconds, false),
            ],
        )?;
        if self.slow_factor > 1.0 {
            return Err(TuningError(format!(
                "perfect_dodge: slow_factor must be 1 or less, got {}",
                self.slow_factor
            )));
        }
        Ok(())
    }
}

/// The special move under way, as a perfect dodge sees it, and the bonus
/// waiting for the next strike.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Dodge {
    /// Seconds since the move began; `None` with no move that can still
    /// earn one.
    since: Option<f32>,
    /// Seconds into the move that an older mercy would have covered anyway.
    covered: f32,
    /// Seconds the bonus still waits.
    waiting: f32,
}

impl Dodge {
    /// A special move that makes the hero untouchable begins; `covered` is
    /// how much longer they were untouchable already.
    pub fn begin(&mut self, covered: f32) {
        self.since = Some(0.0);
        self.covered = covered.max(0.0);
    }

    /// Whether a blow turned aside now would be a perfect dodge: early in
    /// the move, not paid for yet, and one the move itself turned.
    pub fn open(&self, rules: &PerfectDodge) -> bool {
        self.since.is_some_and(|since| since <= rules.window && since >= self.covered)
    }

    /// The move turned a blow aside. True if that was a perfect dodge (at
    /// most once a move): the bonus now waits for the next strike.
    pub fn turned(&mut self, rules: &PerfectDodge) -> bool {
        if !self.open(rules) {
            return false;
        }
        self.since = None;
        self.waiting = rules.bonus_seconds;
        true
    }

    /// What the hero's strike is multiplied by now (1 with no bonus waiting).
    pub fn strike_factor(&self, rules: &PerfectDodge) -> f32 {
        if self.waiting > 0.0 { 1.0 + rules.bonus } else { 1.0 }
    }

    /// The strike the bonus waited for has fallen.
    pub fn spend(&mut self) {
        self.waiting = 0.0;
    }

    pub fn tick(&mut self, seconds: f32) {
        self.since = self.since.map(|since| since + seconds);
        self.waiting = (self.waiting - seconds).max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: PerfectDodge =
        PerfectDodge { window: 0.2, slow_factor: 0.5, slow_seconds: 0.3, bonus: 0.5, bonus_seconds: 2.0 };

    #[test]
    fn only_a_blow_early_in_the_move_counts_and_only_one() {
        let mut dodge = Dodge::default();
        assert!(!dodge.turned(&RULES), "no move, no dodge");
        dodge.begin(0.0);
        dodge.tick(0.1);
        assert!(dodge.turned(&RULES));
        assert!(!dodge.turned(&RULES), "once a move");
        dodge.begin(0.0);
        dodge.tick(0.25);
        assert!(!dodge.turned(&RULES), "too long before the blow");
    }

    #[test]
    fn a_blow_an_older_mercy_turned_is_no_dodge() {
        let mut dodge = Dodge::default();
        dodge.begin(0.1);
        assert!(!dodge.turned(&RULES));
        dodge.tick(0.15);
        assert!(dodge.turned(&RULES), "that mercy would be over by now");
    }

    #[test]
    fn the_bonus_waits_a_while_for_one_strike() {
        let mut dodge = Dodge::default();
        assert_eq!(dodge.strike_factor(&RULES), 1.0);
        dodge.begin(0.0);
        dodge.turned(&RULES);
        dodge.tick(1.9);
        assert_eq!(dodge.strike_factor(&RULES), 1.5);
        dodge.spend();
        assert_eq!(dodge.strike_factor(&RULES), 1.0);
        dodge.begin(0.0);
        dodge.turned(&RULES);
        dodge.tick(2.1);
        assert_eq!(dodge.strike_factor(&RULES), 1.0, "waited too long");
    }

    #[test]
    fn its_numbers_are_checked() {
        let refused = |change: fn(&mut PerfectDodge)| {
            let mut rules = RULES;
            change(&mut rules);
            rules.validate().expect_err("out of range").0
        };
        assert_eq!(RULES.validate(), Ok(()));
        assert!(refused(|r| r.window = -0.1).starts_with("perfect_dodge: window"));
        assert!(refused(|r| r.slow_factor = 0.0).starts_with("perfect_dodge: slow_factor"));
        assert!(refused(|r| r.slow_factor = 1.5).starts_with("perfect_dodge: slow_factor"));
        assert!(refused(|r| r.slow_seconds = f32::NAN).starts_with("perfect_dodge: slow_seconds"));
        assert!(refused(|r| r.bonus = -1.0).starts_with("perfect_dodge: bonus"));
        assert!(refused(|r| r.bonus_seconds = -1.0).starts_with("perfect_dodge: bonus_seconds"));
    }

    #[test]
    fn the_shipped_file_and_the_defaults_agree() {
        assert!(crate::progression::SHIPPED_PROGRESSION.contains("perfect_dodge:"));
        assert_eq!(crate::progression::Progression::shipped().perfect_dodge, PerfectDodge::default());
    }
}
