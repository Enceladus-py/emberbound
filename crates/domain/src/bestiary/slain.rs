//! How many of each foe were slain (#549): counted in a run, added up in the
//! profile when the run ends.

use std::collections::BTreeMap;

use super::{BossKind, MonsterKind};
use crate::analytics::DeathCause;

/// A lesser monster or a boss.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Foe {
    Monster(MonsterKind),
    Boss(BossKind),
}

impl Foe {
    /// Every foe: the monsters, then the bosses.
    pub fn all() -> impl Iterator<Item = Foe> {
        MonsterKind::ALL.into_iter().map(Foe::Monster).chain(BossKind::ALL.into_iter().map(Foe::Boss))
    }

    /// The stable name its count is saved under, the one analytics uses.
    pub fn slug(self) -> String {
        match self {
            Foe::Monster(kind) => DeathCause::Monster(kind).by(),
            Foe::Boss(kind) => DeathCause::Boss(kind).by(),
        }
    }

    /// The foe saved as `slug`; `None` for one this build doesn't know.
    pub fn from_slug(slug: &str) -> Option<Foe> {
        Foe::all().find(|foe| foe.slug() == slug)
    }
}

/// How many of each foe were slain; a foe never slain is left out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Slain(BTreeMap<Foe, u64>);

impl Slain {
    pub fn add(&mut self, foe: Foe, count: u64) {
        if count > 0 {
            let total = self.0.entry(foe).or_default();
            *total = total.saturating_add(count);
        }
    }

    /// Sets `foe`'s count, as a save says it.
    pub(crate) fn set(&mut self, foe: Foe, count: u64) {
        self.0.remove(&foe);
        self.add(foe, count);
    }

    pub fn count(&self, foe: Foe) -> u64 {
        self.0.get(&foe).copied().unwrap_or(0)
    }

    pub fn merge(&mut self, other: &Slain) {
        for (foe, count) in other.iter() {
            self.add(foe, count);
        }
    }

    /// Every foe slain and how many, the monsters first.
    pub fn iter(&self) -> impl Iterator<Item = (Foe, u64)> {
        self.0.iter().map(|(&foe, &count)| (foe, count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_foe_has_a_slug_of_its_own() {
        for foe in Foe::all() {
            assert_eq!(Foe::from_slug(&foe.slug()), Some(foe), "{foe:?}");
        }
        assert_eq!(Foe::from_slug("nobody"), None);
    }

    #[test]
    fn counts_add_up() {
        let slime = Foe::Monster(MonsterKind::Slime);
        let mut total = Slain::default();
        total.add(slime, 2);
        total.add(Foe::Boss(BossKind::MossWyrm), 0);
        let mut run = Slain::default();
        run.add(slime, 3);
        total.merge(&run);
        assert_eq!(total.iter().collect::<Vec<_>>(), [(slime, 5)]);
        assert_eq!(total.count(Foe::Boss(BossKind::MossWyrm)), 0);
    }
}
