//! The economy: gold earned by playing, kept between runs in the profile's
//! wallet ([`crate::profile::Profile::gold`]) and spent on heroes, weapons
//! and dragons (and later the Forge and revives, #64).
//!
//! A run pays out at its end: [`payout`] gives the gold for each part of the
//! run, so the end screens can show the breakdown.

/// Gold for each lesser monster slain.
pub const GOLD_PER_KILL: u64 = 1;
/// Gold for each full minute survived.
pub const GOLD_PER_MINUTE: u64 = 10;
/// Gold for each elder dragon slain.
pub const GOLD_PER_DRAGON: u64 = 150;
/// Gold for each side objective finished.
pub const GOLD_PER_OBJECTIVE: u64 = 75;
/// A cleared realm pays this share of the rest on top, in percent (so the
/// whole run pays 1.5×).
pub const CLEAR_BONUS_PERCENT: u64 = 50;

/// What a finished run did, as far as gold goes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RunTally {
    pub kills: u32,
    /// Seconds of the run.
    pub seconds: f32,
    pub dragons_slain: u32,
    pub objectives_done: u32,
    /// The realm's last boss fell.
    pub cleared: bool,
}

/// The gold a run earned, part by part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Payout {
    pub kills: u64,
    pub minutes: u64,
    pub dragons: u64,
    pub objectives: u64,
    /// The bonus for clearing the realm; zero on a fall.
    pub clear_bonus: u64,
}

impl Payout {
    /// All the gold the run earned.
    pub fn total(&self) -> u64 {
        self.kills
            .saturating_add(self.minutes)
            .saturating_add(self.dragons)
            .saturating_add(self.objectives)
            .saturating_add(self.clear_bonus)
    }
}

/// The gold `run` earned: kills × 1, full minutes × 10, elder dragons × 150
/// and objectives × 75, and half as much again for a cleared realm.
pub fn payout(run: &RunTally) -> Payout {
    let minutes = if run.seconds.is_finite() { (run.seconds.max(0.0) / 60.0) as u64 } else { 0 };
    let mut payout = Payout {
        kills: u64::from(run.kills).saturating_mul(GOLD_PER_KILL),
        minutes: minutes.saturating_mul(GOLD_PER_MINUTE),
        dragons: u64::from(run.dragons_slain).saturating_mul(GOLD_PER_DRAGON),
        objectives: u64::from(run.objectives_done).saturating_mul(GOLD_PER_OBJECTIVE),
        clear_bonus: 0,
    };
    if run.cleared {
        payout.clear_bonus = payout.total().saturating_mul(CLEAR_BONUS_PERCENT) / 100;
    }
    payout
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fall_pays_for_what_the_run_did() {
        let run =
            RunTally { kills: 240, seconds: 359.9, dragons_slain: 1, objectives_done: 2, cleared: false };
        let paid = payout(&run);
        assert_eq!(paid, Payout { kills: 240, minutes: 50, dragons: 150, objectives: 150, clear_bonus: 0 });
        assert_eq!(paid.total(), 590);
    }

    #[test]
    fn a_clear_pays_half_as_much_again() {
        let run =
            RunTally { kills: 501, seconds: 1200.0, dragons_slain: 3, objectives_done: 3, cleared: true };
        let paid = payout(&run);
        // 501 + 200 + 450 + 225 = 1376, and half of it rounded down.
        assert_eq!(paid.clear_bonus, 688);
        assert_eq!(paid.total(), 2064);
    }

    #[test]
    fn nothing_done_pays_nothing_and_odd_times_are_safe() {
        assert_eq!(payout(&RunTally::default()).total(), 0);
        assert_eq!(payout(&RunTally { cleared: true, ..RunTally::default() }).total(), 0);
        for seconds in [-5.0, f32::NAN, f32::INFINITY, 59.99] {
            assert_eq!(payout(&RunTally { seconds, ..RunTally::default() }).minutes, 0, "{seconds}");
        }
        let huge = RunTally {
            kills: u32::MAX,
            dragons_slain: u32::MAX,
            objectives_done: u32::MAX,
            ..RunTally::default()
        };
        assert!(payout(&huge).total() > 0);
    }
}
