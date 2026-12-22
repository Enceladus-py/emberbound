//! Reading what the player did from what changed: the purchases between two
//! looks at the profile ([`Holdings`]), and the likely cause of a fall
//! ([`likely_cause`]). Both only read, so analytics can follow the game
//! from the outside without the shops or the gameplay step reporting to it.

use std::collections::BTreeSet;

use super::{DeathCause, Purchase};
use crate::bestiary::{BossKind, MonsterKind};
use crate::forge::ForgeBuild;
use crate::profile::{DragonId, HeroId, Profile};
use crate::roster::WeaponId;

/// What the wallet holds and what it has bought, at one moment.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Holdings {
    pub gold: u64,
    pub heroes: BTreeSet<HeroId>,
    pub weapons: BTreeSet<WeaponId>,
    pub dragons: BTreeSet<DragonId>,
    /// Every Forge build (#423).
    pub forge: Vec<ForgeBuild>,
}

/// The purchases between two looks, and gold that left the wallet for
/// nothing that was bought (in a run, the revive).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Spending {
    pub purchases: Vec<Purchase>,
    pub unexplained: u64,
}

impl Holdings {
    pub fn of(profile: &Profile) -> Holdings {
        Holdings {
            gold: profile.gold,
            heroes: profile.unlocked_heroes.clone(),
            weapons: profile.unlocked_weapons.clone(),
            dragons: profile.unlocked_dragons.clone(),
            forge: profile.forge.builds.to_vec(),
        }
    }

    /// What was bought between `self` and `now`. Only what the wallet paid
    /// for counts: a new hero or rank that came free (a reward, a debug
    /// grant) is not a purchase, and a reset that empties everything buys
    /// nothing.
    pub fn spending(&self, now: &Holdings) -> Spending {
        let mut spent = self.gold.saturating_sub(now.gold);
        let mut bought = Vec::new();
        bought.extend(now.heroes.difference(&self.heroes).map(|&hero| Purchase::Hero(hero)));
        bought.extend(now.weapons.difference(&self.weapons).map(|&weapon| Purchase::Weapon(weapon)));
        bought.extend(now.dragons.difference(&self.dragons).map(|&dragon| Purchase::Dragon(dragon)));
        // A build's new nodes share what it spent since (each node's own
        // price when one was bought, which is the usual case).
        for (before, after) in self.forge.iter().zip(&now.forge) {
            let new: Vec<_> = after.nodes.difference(&before.nodes).copied().collect();
            let paid = after.spent.saturating_sub(before.spent);
            let Some(each) = paid.checked_div(new.len() as u64) else { continue };
            let last = paid - each * (new.len() as u64 - 1);
            for (index, &node) in new.iter().enumerate() {
                let price = if index + 1 == new.len() { last } else { each };
                bought.push(Purchase::Forge { node, price });
            }
        }
        let mut purchases = Vec::new();
        for item in bought {
            if item.price() > 0 && item.price() <= spent {
                spent -= item.price();
                purchases.push(item);
            }
        }
        Spending { purchases, unexplained: spent }
    }
}

/// A boss this close to the fallen hero is taken for the cause (bosses
/// strike from afar), in world units (16 a tile).
pub const CAUSE_BOSS_REACH: f32 = 160.0;
/// A monster this close is, when no boss is.
pub const CAUSE_MONSTER_REACH: f32 = 96.0;

/// A foe near the hero, for [`likely_cause`].
#[derive(Debug, Clone, Copy)]
pub enum Foe {
    Monster(MonsterKind),
    Boss(BossKind),
}

/// What most likely felled a hero, from the foes around at the fatal blow
/// (each with its distance) and whether the hero was poisoned: the nearest
/// boss in [`CAUSE_BOSS_REACH`], else the nearest monster in
/// [`CAUSE_MONSTER_REACH`], else the poison, else unknown.
pub fn likely_cause(foes: impl IntoIterator<Item = (Foe, f32)>, poisoned: bool) -> DeathCause {
    let mut boss: Option<(BossKind, f32)> = None;
    let mut monster: Option<(MonsterKind, f32)> = None;
    for (foe, distance) in foes {
        match foe {
            Foe::Boss(kind) if distance <= CAUSE_BOSS_REACH && boss.is_none_or(|(_, d)| distance < d) => {
                boss = Some((kind, distance))
            }
            Foe::Monster(kind)
                if distance <= CAUSE_MONSTER_REACH && monster.is_none_or(|(_, d)| distance < d) =>
            {
                monster = Some((kind, distance))
            }
            _ => {}
        }
    }
    match (boss, monster) {
        (Some((kind, _)), _) => DeathCause::Boss(kind),
        (None, Some((kind, _))) => DeathCause::Monster(kind),
        (None, None) if poisoned => DeathCause::Poison,
        (None, None) => DeathCause::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forge::ForgeNode;

    #[test]
    fn what_the_wallet_paid_for_is_a_purchase() {
        let mut profile = Profile { gold: 10_000, ..Profile::default() };
        let before = Holdings::of(&profile);
        assert!(profile.unlock_hero(HeroId::Duelist));
        let table = crate::forge::ForgeTable::shipped();
        let edge = profile.buy_forge_node(ForgeNode::BladeEdge, &table).unwrap();
        profile.forge.select(1);
        let spark = profile.buy_forge_node(ForgeNode::EmberSpark, &table).unwrap();
        let spending = before.spending(&Holdings::of(&profile));
        assert_eq!(
            spending.purchases,
            [
                Purchase::Hero(HeroId::Duelist),
                Purchase::Forge { node: ForgeNode::BladeEdge, price: edge },
                Purchase::Forge { node: ForgeNode::EmberSpark, price: spark },
            ]
        );
        assert_eq!(spending.unexplained, 0);
    }

    #[test]
    fn what_came_free_is_not_a_purchase_and_lost_gold_is_unexplained() {
        let mut profile = Profile { gold: 500, ..Profile::default() };
        let before = Holdings::of(&profile);
        profile.unlocked_heroes.insert(HeroId::Duelist);
        assert!(profile.spend(100));
        let spending = before.spending(&Holdings::of(&profile));
        assert!(spending.purchases.is_empty(), "{spending:?}");
        assert_eq!(spending.unexplained, 100, "a revive, say");
        assert_eq!(
            Holdings::of(&profile).spending(&Holdings::of(&Profile::default())),
            Spending { purchases: Vec::new(), unexplained: 400 }
        );
    }

    #[test]
    fn the_nearest_boss_then_monster_then_poison_is_the_cause() {
        let wolf = (Foe::Monster(MonsterKind::SnowWolf), 20.0);
        let slime = (Foe::Monster(MonsterKind::Slime), 10.0);
        let far_slime = (Foe::Monster(MonsterKind::Slime), CAUSE_MONSTER_REACH + 1.0);
        let boss = (Foe::Boss(BossKind::ALL[0]), 120.0);
        assert_eq!(likely_cause([wolf, slime], true), DeathCause::Monster(MonsterKind::Slime));
        assert_eq!(likely_cause([wolf, boss], false), DeathCause::Boss(BossKind::ALL[0]));
        assert_eq!(likely_cause([far_slime], true), DeathCause::Poison);
        assert_eq!(likely_cause([far_slime], false), DeathCause::Unknown);
        assert_eq!(likely_cause([], false), DeathCause::Unknown);
    }
}
