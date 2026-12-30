//! How hard a hero and their dragon friend strike together, as one number:
//! the damage they would deal a second to a foe that stands still. The
//! encounter director weighs it against what a run usually has by then, so
//! foes keep up with a hero who has grown far beyond it
//! ([`crate::encounter::Rivals`]).

use crate::companion::{Growth, GrowthStage};
use crate::hunt::Power;
use crate::profile::HeroId;
use crate::progression::HeroStats;
use crate::roster::WeaponId;
use crate::tuning::Tables;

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

/// What `weapon` brings `hero` at the start of a run, a second, against one
/// foe that all of it strikes: every shot of a fan, a glaive on both its ways
/// and, for a weapon that only hastens the dragon, the breath it adds. The
/// hero card's Attack bar.
pub fn of_weapon(tables: &Tables, hero: HeroId, weapon: WeaponId) -> f32 {
    let stats = tables.hero_stats(hero, weapon);
    let (_, spec) = tables.roster.specs(hero, weapon);
    if spec.dragon_haste > 0.0 {
        let growth = &tables.companions.growth;
        let more = spec.dragon_haste_factor() - 1.0;
        return of_dragon(&stats, growth, growth.stage_for(hero, 1), &Power::default(), more);
    }
    let ways = if weapon.returns() { 2.0 } else { 1.0 };
    of_hero(&stats) * spec.shots.max(1) as f32 * ways
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_weapon_is_weighed_by_all_it_strikes() {
        let tables = Tables::shipped();
        let of = |weapon: WeaponId| of_weapon(&tables, weapon.hero(), weapon);
        assert!(of(WeaponId::FlameTome) > of(WeaponId::MeteorRod), "small blows, but many");
        assert!(of(WeaponId::Glaive) > of(WeaponId::Longbow), "out and back");
        assert!(of(WeaponId::ThrowingKnives) > of(WeaponId::Longbow), "three knives");
        assert!(of(WeaponId::DragonWhistle) > 5.0, "her dragon's: {}", of(WeaponId::DragonWhistle));
        for hero in HeroId::ALL {
            for weapon in hero.armory() {
                // A full bar on the hero card is 60 (`ui::heroes`).
                assert!((5.0..=60.0).contains(&of(weapon)), "{weapon:?}: {}", of(weapon));
            }
        }
    }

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
