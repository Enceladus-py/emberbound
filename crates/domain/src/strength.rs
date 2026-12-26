//! How hard a hero and their dragon friend strike together, as one number:
//! the damage they would deal a second to a foe that stands still. The
//! encounter director weighs it against what a run usually has by then, so
//! foes keep up with a hero who has grown far beyond it
//! ([`crate::encounter::Rivals`]).

use crate::companion::{Growth, GrowthStage};
use crate::hunt::Power;
use crate::progression::HeroStats;

/// The hero's own blows, a second.
pub fn of_hero(stats: &HeroStats) -> f32 {
    let attack = &stats.attack;
    let crits = 1.0 + attack.crit_chance.clamp(0.0, 1.0) * (attack.crit_multiplier - 1.0).max(0.0);
    attack.damage * crits / stats.attack_cooldown.max(f32::EPSILON)
}

/// The dragon's breath, a second, at `stage`, with the `power` of what it ate
/// and attacking `haste` times as often (the weapon's; meals add their own).
pub fn of_dragon(stats: &HeroStats, growth: &Growth, stage: GrowthStage, power: &Power, haste: f32) -> f32 {
    let bolts = (growth.bolts(stage) + power.bolts) as f32;
    stats.companion_damage * growth.damage(stage) * power.damage * bolts * power.haste * haste
        / stats.companion_cooldown.max(f32::EPSILON)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::HeroId;
    use crate::roster::WeaponId;
    use crate::tuning::Tables;

    #[test]
    fn a_dragon_grown_and_fed_strikes_many_times_harder() {
        let tables = Tables::shipped();
        let growth = &tables.companions.growth;
        let mut stats = tables.hero_stats(HeroId::Warrior, WeaponId::Longsword);
        let hatchling = of_dragon(&stats, growth, GrowthStage::Hatchling, &Power::default(), 1.0);
        assert!((hatchling - 4.0).abs() < 1e-3, "6 damage every 1.5 s, got {hatchling}");
        let fed = Power { bolts: 3, damage: 1.9, ..Power::default() };
        let drake = of_dragon(&stats, growth, GrowthStage::Drake, &fed, 1.0);
        assert!(drake > 15.0 * hatchling, "{drake}");
        let own = of_hero(&stats);
        stats.attack.damage *= 1.2;
        assert!(of_hero(&stats) > own);
    }
}
