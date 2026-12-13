//! The Forge: small, capped upgrades bought with gold between runs (#64),
//! kept in the profile ([`crate::profile::Profile::forge`]).
//!
//! Each upgrade has ranks 0 to [`MAX_RANK`]; each rank costs more than the
//! one before ([`ForgeUpgrade::cost`]). A run starts with the ranks bought
//! so far ([`ForgeRanks::strengthen`]); Greed adds to the run's gold instead
//! ([`crate::economy::payout`]).

use serde::{Deserialize, Serialize};

use crate::progression::HeroStats;

/// The highest rank of every upgrade.
pub const MAX_RANK: u8 = 5;
/// Extra maximum health per Vitality rank.
pub const VITALITY_HEALTH: f32 = 5.0;
/// Extra sword damage per Might rank, in percent.
pub const MIGHT_PERCENT: f32 = 3.0;
/// Extra run gold per Greed rank, in percent.
pub const GREED_PERCENT: u64 = 5;

/// One upgrade the Forge sells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ForgeUpgrade {
    /// More maximum health.
    Vitality,
    /// More sword damage.
    Might,
    /// More gold from every run.
    Greed,
}

impl ForgeUpgrade {
    pub const ALL: [ForgeUpgrade; 3] = [ForgeUpgrade::Vitality, ForgeUpgrade::Might, ForgeUpgrade::Greed];

    /// The name the save file uses.
    pub fn slug(self) -> &'static str {
        match self {
            ForgeUpgrade::Vitality => "vitality",
            ForgeUpgrade::Might => "might",
            ForgeUpgrade::Greed => "greed",
        }
    }

    pub fn from_slug(slug: &str) -> Option<ForgeUpgrade> {
        ForgeUpgrade::ALL.into_iter().find(|upgrade| upgrade.slug() == slug)
    }

    /// The gold rank 1 costs; rank `r` costs this × 1 + 2 + … + r.
    fn base_cost(self) -> u64 {
        match self {
            ForgeUpgrade::Vitality => 100,
            ForgeUpgrade::Might => 150,
            ForgeUpgrade::Greed => 120,
        }
    }

    /// The gold that buys `rank` (1 to [`MAX_RANK`]); `None` past the cap.
    pub fn cost(self, rank: u8) -> Option<u64> {
        (1..=MAX_RANK).contains(&rank).then(|| self.base_cost() * u64::from(rank) * u64::from(rank + 1) / 2)
    }
}

/// The ranks bought of each upgrade, each 0 to [`MAX_RANK`]. A higher rank
/// from a newer build's save (one with a higher cap) is kept as read, so it
/// is saved back unchanged, but counts as [`MAX_RANK`] here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ForgeRanks {
    vitality: u8,
    might: u8,
    greed: u8,
}

impl ForgeRanks {
    pub fn rank(&self, upgrade: ForgeUpgrade) -> u8 {
        self.saved_rank(upgrade).min(MAX_RANK)
    }

    /// The rank as saved, which a newer build may have put past the cap.
    pub fn saved_rank(&self, upgrade: ForgeUpgrade) -> u8 {
        match upgrade {
            ForgeUpgrade::Vitality => self.vitality,
            ForgeUpgrade::Might => self.might,
            ForgeUpgrade::Greed => self.greed,
        }
    }

    /// Sets `upgrade` to `rank`; past the cap it counts as the cap.
    pub fn set(&mut self, upgrade: ForgeUpgrade, rank: u8) {
        match upgrade {
            ForgeUpgrade::Vitality => self.vitality = rank,
            ForgeUpgrade::Might => self.might = rank,
            ForgeUpgrade::Greed => self.greed = rank,
        }
    }

    /// Every upgrade bought, with its rank as saved, in [`ForgeUpgrade::ALL`]
    /// order (what a replay records; see [`ForgeRanks::from_bought`]).
    pub fn bought(&self) -> Vec<(ForgeUpgrade, u8)> {
        ForgeUpgrade::ALL
            .into_iter()
            .map(|upgrade| (upgrade, self.saved_rank(upgrade)))
            .filter(|&(_, rank)| rank > 0)
            .collect()
    }

    /// The ranks [`ForgeRanks::bought`] lists; an upgrade listed twice
    /// keeps its last rank.
    pub fn from_bought(bought: &[(ForgeUpgrade, u8)]) -> ForgeRanks {
        let mut ranks = ForgeRanks::default();
        for &(upgrade, rank) in bought {
            ranks.set(upgrade, rank);
        }
        ranks
    }

    /// The gold the next rank of `upgrade` costs; `None` once it is maxed.
    pub fn next_cost(&self, upgrade: ForgeUpgrade) -> Option<u64> {
        upgrade.cost(self.rank(upgrade) + 1)
    }

    /// A run's starting stats with these ranks: Vitality adds maximum
    /// health, Might sword damage.
    pub fn strengthen(&self, stats: &mut HeroStats) {
        stats.max_health += VITALITY_HEALTH * f32::from(self.rank(ForgeUpgrade::Vitality));
        stats.attack.damage *= 1.0 + MIGHT_PERCENT / 100.0 * f32::from(self.rank(ForgeUpgrade::Might));
    }

    /// Greed's share of a run's gold on top, in percent.
    pub fn greed_percent(&self) -> u64 {
        GREED_PERCENT * u64::from(self.rank(ForgeUpgrade::Greed))
    }
}

/// Why the Forge would not sell a rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForgeError {
    /// Every rank is already bought.
    Maxed,
    /// The wallet holds less than the rank costs.
    Short { cost: u64 },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ranks_bought_list_and_rebuild_the_ranks() {
        assert!(ForgeRanks::default().bought().is_empty());
        let mut ranks = ForgeRanks::default();
        ranks.set(ForgeUpgrade::Greed, 2);
        ranks.set(ForgeUpgrade::Vitality, MAX_RANK + 1);
        let bought = ranks.bought();
        assert_eq!(bought, [(ForgeUpgrade::Vitality, MAX_RANK + 1), (ForgeUpgrade::Greed, 2)]);
        assert_eq!(ForgeRanks::from_bought(&bought), ranks);
    }

    #[test]
    fn each_rank_costs_more_and_the_cap_holds() {
        let costs: Vec<_> = (1..=MAX_RANK).map(|rank| ForgeUpgrade::Vitality.cost(rank).unwrap()).collect();
        assert_eq!(costs, [100, 300, 600, 1_000, 1_500]);
        for upgrade in ForgeUpgrade::ALL {
            assert_eq!(upgrade.cost(0), None);
            assert_eq!(upgrade.cost(MAX_RANK + 1), None);
            assert!((1..MAX_RANK).all(|rank| upgrade.cost(rank) < upgrade.cost(rank + 1)));
            assert_eq!(ForgeUpgrade::from_slug(upgrade.slug()), Some(upgrade));
        }
        let mut ranks = ForgeRanks::default();
        ranks.set(ForgeUpgrade::Might, 9);
        assert_eq!(ranks.rank(ForgeUpgrade::Might), MAX_RANK);
        assert_eq!(ranks.saved_rank(ForgeUpgrade::Might), 9, "a newer build's rank is kept");
        assert_eq!(ranks.next_cost(ForgeUpgrade::Might), None);
        assert_eq!(ranks.next_cost(ForgeUpgrade::Greed), Some(120));
    }

    #[test]
    fn ranks_strengthen_the_run() {
        let start = HeroStats::default();
        let mut stats = start;
        ForgeRanks::default().strengthen(&mut stats);
        assert_eq!(stats, start, "no ranks change nothing");

        let mut ranks = ForgeRanks::default();
        ranks.set(ForgeUpgrade::Vitality, 2);
        ranks.set(ForgeUpgrade::Might, 5);
        ranks.set(ForgeUpgrade::Greed, 3);
        ranks.strengthen(&mut stats);
        assert_eq!(stats.max_health, start.max_health + 10.0);
        assert!((stats.attack.damage - start.attack.damage * 1.15).abs() < 1e-4);
        assert_eq!(ranks.greed_percent(), 15);
    }
}
