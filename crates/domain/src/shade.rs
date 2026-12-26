//! The balbal (#627): the old Turks set a carved stone for the fallen. When
//! the hero falls, one stands somewhere in their next run. Near it the
//! [`Shade`] of that hero rises, with the weapon they bore; beaten, it gives
//! back the kut they leaned on most. It can be passed by, and waits then for
//! the run after. The daily trial has none.

use serde::{Deserialize, Serialize};

use crate::analytics::boon_slug;
use crate::bestiary::{Behavior, MonsterKind, MonsterSpec};
use crate::boons::{Boon, BoonTable, Rarity};
use crate::math;
use crate::progression::HeroStats;
use crate::roster::{WeaponId, WeaponPattern};
use crate::tuning::{TuningError, check_numbers};

/// Mixed into the run's seed for the balbal's own dice.
pub const SHADE_SALT: u64 = 0xBA1B_A100_57A0_0627;

/// Whose stats a shade starts from: a light foe whose own nature it loses.
pub const SHADE_BASE: MonsterKind = MonsterKind::AshWraith;

/// Who fell last: the weapon (and so the hero), and the kut to win back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shade {
    pub weapon: WeaponId,
    pub boon: Boon,
}

impl Shade {
    /// The shade of a hero who fell with `stats`: the kut held most, the rarer
    /// of two alike. No Legendary comes back, nor a weapon's evolution; none
    /// at all is left by a hero without a kut.
    pub fn of(weapon: WeaponId, stats: &HeroStats, boons: &BoonTable) -> Option<Shade> {
        Boon::ALL
            .into_iter()
            .filter(|&boon| stats.stacks(boon) > 0)
            .filter(|&boon| boons.rarity(boon) != Rarity::Legendary && boons.spec(boon).evolves.is_none())
            .max_by_key(|&boon| (stats.stacks(boon), boons.rarity(boon) == Rarity::Rare))
            .map(|boon| Shade { weapon, boon })
    }

    /// How the save writes it: `<weapon>:<kut>`.
    pub fn slug(self) -> String {
        format!("{}:{}", self.weapon.slug(), boon_slug(self.boon))
    }

    /// The shade saved as `slug`; `None` for one this build doesn't know.
    pub fn from_slug(slug: &str) -> Option<Shade> {
        let (weapon, kut) = slug.split_once(':')?;
        let boon = Boon::ALL.into_iter().find(|&boon| boon_slug(boon) == kut)?;
        Some(Shade { weapon: WeaponId::from_slug(weapon)?, boon })
    }
}

/// What came of a hero's steps near the balbal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadeEvent {
    /// They have come within sight of the stone.
    Found,
    /// They stand near it: the shade rises.
    Rises(Shade),
}

/// The balbal as a run under way plays it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RunShade {
    /// Whose stone stands in this run, if anyone's.
    pub held: Option<Shade>,
    /// Where it stands, once it does.
    pub stone: Option<(f32, f32)>,
    pub found: bool,
    pub risen: bool,
    pub beaten: bool,
    /// A place for it was looked for.
    stood: bool,
    hastened: bool,
}

impl RunShade {
    pub fn new(held: Option<Shade>) -> Self {
        Self { held, ..Self::default() }
    }

    /// Whether the stone should be set now, `elapsed` seconds into the run.
    pub fn due(&self, elapsed: f32, rules: &ShadeRules) -> bool {
        self.held.is_some() && !self.stood && (self.hastened || elapsed >= rules.after)
    }

    /// Has it stand at once (a debug command).
    pub fn hasten(&mut self) {
        self.hastened = true;
    }

    /// The stone's place, or none if there was no room for it.
    pub fn stand(&mut self, at: Option<(f32, f32)>) {
        (self.stone, self.stood) = (at, true);
    }

    /// The hero is at `hero`, a `boss` out or not: none rises beside one.
    pub fn step(&mut self, hero: (f32, f32), boss: bool, rules: &ShadeRules) -> Option<ShadeEvent> {
        let (stone, shade) = (self.stone?, self.held?);
        let off = math::hypot(stone.0 - hero.0, stone.1 - hero.1);
        if !self.found && off <= rules.sight {
            self.found = true;
            return Some(ShadeEvent::Found);
        }
        if self.risen || boss || off > rules.wakes {
            return None;
        }
        self.risen = true;
        Some(ShadeEvent::Rises(shade))
    }

    /// The shade the profile holds after the run, in which a hero `fell` who
    /// leaves one, or none did.
    pub fn after(&self, held: Option<Shade>, fell: Option<Shade>) -> Option<Shade> {
        fell.or(held.filter(|_| !self.beaten))
    }
}

/// The balbal's numbers (`shade` in `assets/data/director.ron`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ShadeRules {
    /// Seconds a run lasts before its hero leaves a shade.
    pub least_seconds: f32,
    /// Seconds into the run before the stone stands.
    pub after: f32,
    /// How many tiles from the hero, least and most.
    pub distance: (f32, f32),
    /// How many tiles from the run's other places, where that can be had.
    pub apart: f32,
    /// How near the hero finds it, and how near the shade rises.
    pub sight: f32,
    pub wakes: f32,
    /// Its health, times its base's at the difficulty it rises at.
    pub health: f32,
    pub speed: f32,
    pub radius: f32,
    /// What its touch and its shots do.
    pub damage: f32,
    pub shot_damage: f32,
    /// A shade with a blade winds up, then lunges.
    pub windup: f32,
    pub lunge_speed: f32,
    pub lunge_time: f32,
    /// One that shoots or casts keeps this far off.
    pub keeps_off: f32,
    pub shot_cooldown: f32,
    pub shot_speed: f32,
}

impl Default for ShadeRules {
    fn default() -> Self {
        Self {
            least_seconds: 60.0,
            after: 40.0,
            distance: (22.0, 34.0),
            apart: 12.0,
            sight: 150.0,
            wakes: 30.0,
            health: 9.0,
            speed: 46.0,
            radius: 6.0,
            damage: 12.0,
            shot_damage: 11.0,
            windup: 0.55,
            lunge_speed: 215.0,
            lunge_time: 0.4,
            keeps_off: 54.0,
            shot_cooldown: 1.3,
            shot_speed: 125.0,
        }
    }
}

impl ShadeRules {
    /// The stats of the shade of one who bore `weapon`, from `base`
    /// ([`SHADE_BASE`]'s at the run's difficulty).
    pub fn spec(&self, base: &MonsterSpec, weapon: WeaponId) -> MonsterSpec {
        let near =
            matches!(weapon.pattern(), WeaponPattern::Arc | WeaponPattern::Thrust | WeaponPattern::Cone);
        let behavior = if near {
            Behavior::Lunge {
                windup: self.windup,
                lunge_speed: self.lunge_speed,
                lunge_time: self.lunge_time,
                knockback: None,
            }
        } else {
            Behavior::Skirmish {
                preferred_distance: self.keeps_off,
                shot_cooldown: self.shot_cooldown,
                shot_damage: self.shot_damage,
                shot_speed: self.shot_speed,
            }
        };
        MonsterSpec {
            max_health: (base.max_health * self.health).round(),
            speed: self.speed,
            contact_damage: self.damage,
            radius: self.radius,
            flies: false,
            behavior,
            ..*base
        }
    }

    pub(crate) fn validate(&self) -> Result<(), TuningError> {
        if self.distance.0 > self.distance.1 {
            return Err(TuningError("shade: distance must be (least, most)".into()));
        }
        check_numbers(
            "shade",
            &[
                ("least_seconds", self.least_seconds, false),
                ("after", self.after, false),
                ("distance", self.distance.0, true),
                ("apart", self.apart, false),
                ("sight", self.sight, true),
                ("wakes", self.wakes, true),
                ("health", self.health, true),
                ("speed", self.speed, true),
                ("radius", self.radius, true),
                ("damage", self.damage, true),
                ("shot_damage", self.shot_damage, true),
                ("windup", self.windup, true),
                ("lunge_speed", self.lunge_speed, true),
                ("lunge_time", self.lunge_time, true),
                ("keeps_off", self.keeps_off, true),
                ("shot_cooldown", self.shot_cooldown, true),
                ("shot_speed", self.shot_speed, true),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bestiary::Bestiary;

    const HELD: Shade = Shade { weapon: WeaponId::Longsword, boon: Boon::WhettedEdge };

    fn stats(kuts: &[Boon]) -> HeroStats {
        let (mut stats, boons) = (HeroStats::default(), BoonTable::default());
        for &boon in kuts {
            stats.apply(boon, &boons);
        }
        stats
    }

    #[test]
    fn a_shade_holds_the_kut_leaned_on_most_but_no_legendary() {
        let boons = BoonTable::default();
        let of = |kuts: &[Boon]| Shade::of(WeaponId::Spear, &stats(kuts), &boons).map(|shade| shade.boon);
        assert_eq!(of(&[]), None);
        assert_eq!(of(&[Boon::MoltenHeart, Boon::Dawnblade]), None);
        assert_eq!(of(&[Boon::Fleetfoot, Boon::KeenEye, Boon::KeenEye]), Some(Boon::KeenEye));
        assert_eq!(of(&[Boon::Fleetfoot, Boon::EmberHalo]), Some(Boon::EmberHalo), "the rarer of two");
    }

    #[test]
    fn every_shade_is_saved_and_read_back() {
        for boon in Boon::ALL {
            let shade = Shade { boon, ..HELD };
            assert_eq!(Shade::from_slug(&shade.slug()), Some(shade));
        }
        assert_eq!(Shade::from_slug("lightsaber:whetted_edge"), None);
        assert_eq!(Shade::from_slug("longsword"), None);
    }

    #[test]
    fn it_rises_once_beside_the_stone_and_never_beside_a_boss() {
        let rules = ShadeRules::default();
        assert!(!RunShade::default().due(1000.0, &rules), "nobody fell");
        let mut run = RunShade::new(Some(HELD));
        assert!(!run.due(rules.after - 1.0, &rules) && run.due(rules.after, &rules));
        assert_eq!(run.step((0.0, 0.0), false, &rules), None, "no stone yet");
        run.stand(Some((0.0, 0.0)));
        assert!(!run.due(1000.0, &rules), "one a run");
        assert_eq!(run.step((rules.sight + 1.0, 0.0), false, &rules), None);
        assert_eq!(run.step((rules.sight - 1.0, 0.0), false, &rules), Some(ShadeEvent::Found));
        assert_eq!(run.step((rules.sight - 1.0, 0.0), false, &rules), None);
        assert_eq!(run.step((5.0, 0.0), true, &rules), None);
        assert_eq!(run.step((5.0, 0.0), false, &rules), Some(ShadeEvent::Rises(HELD)));
        assert_eq!(run.step((5.0, 0.0), false, &rules), None);
    }

    #[test]
    fn a_shade_waits_until_it_is_beaten_or_another_hero_falls() {
        let other = Shade { weapon: WeaponId::Longbow, ..HELD };
        let mut run = RunShade::new(Some(HELD));
        assert_eq!(run.after(Some(HELD), None), Some(HELD), "passed by");
        assert_eq!(run.after(Some(HELD), Some(other)), Some(other));
        run.beaten = true;
        assert_eq!(run.after(Some(HELD), None), None);
        assert_eq!(run.after(Some(HELD), Some(other)), Some(other));
    }

    #[test]
    fn a_blade_lunges_and_a_bow_shoots() {
        let (rules, bestiary) = (ShadeRules::default(), Bestiary::default());
        let base = bestiary.monster(SHADE_BASE, 1.0);
        assert!(matches!(rules.spec(&base, WeaponId::Longsword).behavior, Behavior::Lunge { .. }));
        assert!(matches!(rules.spec(&base, WeaponId::Longbow).behavior, Behavior::Skirmish { .. }));
        assert!(rules.spec(&base, WeaponId::Spear).max_health > base.max_health * 5.0);
    }
}
