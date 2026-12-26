//! The economy: gold earned by playing, kept between runs in the profile's
//! wallet ([`crate::profile::Profile::gold`]) and spent on heroes, weapons
//! and dragons, and on the Forge ([`crate::forge`]) (revives later, #64).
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
/// Gold on top for each one past the run's first full list, which gave an item
/// and a kut (#609).
pub const GOLD_PER_LATE_OBJECTIVE: u64 = 50;
/// A cleared realm pays this share of the rest on top, in percent (so the
/// whole run pays 1.75×).
pub const CLEAR_BONUS_PERCENT: u64 = 75;

/// What a finished run did, as far as gold goes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RunTally {
    pub kills: u32,
    /// Seconds of the run.
    pub seconds: f32,
    pub dragons_slain: u32,
    pub objectives_done: u32,
    /// How many of them were done past the first full list.
    pub objectives_late: u32,
    /// The realm's last boss fell.
    pub cleared: bool,
    /// The Forge's Greed share on top of everything else, in percent.
    pub greed_percent: u64,
    /// What a grudge settled pays (#559); 0 for none.
    pub grudge: u64,
    /// Gold spent in the run itself, at the goblin merchant (#558).
    pub spent: u64,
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
    /// The Forge's Greed bonus, on all of the above.
    pub greed: u64,
    /// For the grudge settled, as it is: no bonus counts on it.
    pub grudge: u64,
    /// What the run spent of it before it ended (#558).
    pub spent: u64,
}

impl Payout {
    /// The gold the run pays: all it earned but what it spent.
    pub fn total(&self) -> u64 {
        self.earned().saturating_sub(self.spent)
    }

    /// All the gold the run earned.
    fn earned(&self) -> u64 {
        self.kills
            .saturating_add(self.minutes)
            .saturating_add(self.dragons)
            .saturating_add(self.objectives)
            .saturating_add(self.clear_bonus)
            .saturating_add(self.greed)
            .saturating_add(self.grudge)
    }
}

/// The gold `run` earned: kills × 1, full minutes × 10, elder dragons × 150
/// and objectives × 75 (those past the first full list × 125), three quarters as much again for a cleared realm, and Greed's
/// share of all that on top. A settled grudge pays its own gold beside it, and
/// what the run spent is taken off (no share counts either).
pub fn payout(run: &RunTally) -> Payout {
    let minutes = if run.seconds.is_finite() { (run.seconds.max(0.0) / 60.0) as u64 } else { 0 };
    let mut payout = Payout {
        kills: u64::from(run.kills).saturating_mul(GOLD_PER_KILL),
        minutes: minutes.saturating_mul(GOLD_PER_MINUTE),
        dragons: u64::from(run.dragons_slain).saturating_mul(GOLD_PER_DRAGON),
        objectives: u64::from(run.objectives_done)
            .saturating_mul(GOLD_PER_OBJECTIVE)
            .saturating_add(u64::from(run.objectives_late).saturating_mul(GOLD_PER_LATE_OBJECTIVE)),
        clear_bonus: 0,
        greed: 0,
        grudge: 0,
        spent: run.spent,
    };
    if run.cleared {
        payout.clear_bonus = payout.earned().saturating_mul(CLEAR_BONUS_PERCENT) / 100;
    }
    payout.greed = payout.earned().saturating_mul(run.greed_percent) / 100;
    payout.grudge = run.grudge;
    payout
}

/// What the death-screen revive costs before any elder dragon has fallen
/// (#64): once a run, the fallen hero can pay gold to get back up.
pub const REVIVE_BASE_PRICE: u64 = 100;
/// How much dearer the revive gets for each elder dragon slain this run,
/// since each one starts a further stretch of the run.
pub const REVIVE_PRICE_PER_DRAGON: u64 = 100;
/// The share of their health a revived hero gets back.
pub const REVIVE_HEALTH: f32 = 0.5;
/// Seconds a revived hero can't be hurt, to get clear of the monsters that
/// brought them down (no leech latches on meanwhile either).
pub const REVIVE_COVER_SECONDS: f32 = 2.0;

/// The death-screen revive's price, `dragons_slain` elder dragons into a run.
pub fn revive_price(dragons_slain: u32) -> u64 {
    REVIVE_BASE_PRICE.saturating_add(REVIVE_PRICE_PER_DRAGON.saturating_mul(u64::from(dragons_slain)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_revive_gets_dearer_with_each_dragon_slain() {
        assert_eq!(revive_price(0), 100);
        assert_eq!(revive_price(1), 200);
        assert_eq!(revive_price(3), 400);
        assert_eq!(revive_price(u32::MAX), 100 + 100 * u64::from(u32::MAX), "no overflow");
    }

    #[test]
    fn a_fall_pays_for_what_the_run_did() {
        let run = RunTally {
            kills: 240,
            seconds: 359.9,
            dragons_slain: 1,
            objectives_done: 2,
            ..RunTally::default()
        };
        let paid = payout(&run);
        assert_eq!(
            paid,
            Payout { kills: 240, minutes: 50, dragons: 150, objectives: 150, ..Payout::default() }
        );
        assert_eq!(paid.total(), 590);
    }

    #[test]
    fn objectives_past_the_first_list_pay_more() {
        let run = RunTally { objectives_done: 5, objectives_late: 2, ..RunTally::default() };
        assert_eq!(payout(&run).objectives, 5 * 75 + 2 * 50);
    }

    #[test]
    fn a_settled_grudge_pays_its_own_gold_with_no_bonus_on_it() {
        let run = RunTally { kills: 100, cleared: true, greed_percent: 10, ..RunTally::default() };
        let settled = payout(&RunTally { grudge: 150, ..run });
        assert_eq!(settled, Payout { grudge: 150, ..payout(&run) });
        assert_eq!(settled.total(), payout(&run).total() + 150);
    }

    #[test]
    fn a_clear_pays_three_quarters_as_much_again() {
        let run = RunTally {
            kills: 501,
            seconds: 1200.0,
            dragons_slain: 3,
            objectives_done: 3,
            cleared: true,
            ..RunTally::default()
        };
        let paid = payout(&run);
        // 501 + 200 + 450 + 225 = 1376, and three quarters of it.
        assert_eq!(paid.clear_bonus, 1032);
        assert_eq!(paid.total(), 2408);
    }

    #[test]
    fn greed_adds_its_share_of_everything_else() {
        let run = RunTally {
            kills: 501,
            seconds: 1200.0,
            dragons_slain: 3,
            objectives_done: 3,
            cleared: true,
            greed_percent: 15,
            ..RunTally::default()
        };
        let paid = payout(&run);
        // 15% of the 2408 a plain clear pays, rounded down.
        assert_eq!(paid.greed, 361);
        assert_eq!(paid.total(), 2769);
        assert_eq!(payout(&RunTally { greed_percent: 25, ..RunTally::default() }).total(), 0);
    }

    #[test]
    fn gold_spent_in_the_run_is_taken_off_once_and_never_below_zero() {
        let run = RunTally { kills: 200, cleared: true, greed_percent: 10, spent: 60, ..RunTally::default() };
        let (plain, paid) = (payout(&RunTally { spent: 0, ..run }), payout(&run));
        assert_eq!((paid.clear_bonus, paid.greed), (plain.clear_bonus, plain.greed), "the shares stay whole");
        assert_eq!(paid.total(), plain.total() - 60);
        assert_eq!(payout(&RunTally { spent: 1_000, ..run }).total(), 0);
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
