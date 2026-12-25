//! The grudge elite (#559): the lesser monster that struck the hero down is
//! remembered in the profile and comes back in the next run under a name of
//! its own, bigger and tougher. Beating it settles the grudge and pays.
//! Bosses, lava and venom hold no grudge.

use serde::{Deserialize, Serialize};

use crate::analytics::{DeathCause, snake_slug};
use crate::bestiary::{Behavior, Foe, MonsterKind, MonsterSpec, TuningError};
use crate::ports::RandomSource;
use crate::tuning::check_numbers;

/// Mixed into the run's seed for the grudge's own dice (its name, where it
/// comes in), so they never shift the run's.
pub const GRUDGE_SALT: u64 = 0x6B1D_6E00_0A1A_0559;

/// The names a grudge elite may bear (`docs/naming.md`; the texts are the
/// lexicon's). Saved by slug.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrudgeName {
    Kindar,
    Unutmaz,
    Kankor,
    Izbul,
    Dishan,
    Penkan,
    Hincar,
    Yaralp,
    Dinmez,
    Kovgun,
    Donbek,
    Azgur,
}

impl GrudgeName {
    pub const ALL: [GrudgeName; 12] = [
        GrudgeName::Kindar,
        GrudgeName::Unutmaz,
        GrudgeName::Kankor,
        GrudgeName::Izbul,
        GrudgeName::Dishan,
        GrudgeName::Penkan,
        GrudgeName::Hincar,
        GrudgeName::Yaralp,
        GrudgeName::Dinmez,
        GrudgeName::Kovgun,
        GrudgeName::Donbek,
        GrudgeName::Azgur,
    ];

    fn from_slug(slug: &str) -> Option<GrudgeName> {
        GrudgeName::ALL.into_iter().find(|name| snake_slug(name) == slug)
    }
}

/// A grudge unsettled: who struck the hero down, and the name it took.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grudge {
    pub kind: MonsterKind,
    pub name: GrudgeName,
}

impl Grudge {
    /// The grudge the profile holds after a run: the one it `held`, unless
    /// it was `settled`, passes to the monster that struck the hero down (one
    /// of the same kind is the same foe, name and all). `rng` draws a new
    /// foe's name, never the last one's.
    pub fn after(
        held: Option<Grudge>,
        settled: bool,
        killer: Option<MonsterKind>,
        rng: &mut dyn RandomSource,
    ) -> Option<Grudge> {
        let open = held.filter(|_| !settled);
        let Some(kind) = killer else { return open };
        if open.is_some_and(|grudge| grudge.kind == kind) {
            return open;
        }
        let names: Vec<GrudgeName> =
            GrudgeName::ALL.into_iter().filter(|&name| held.is_none_or(|held| held.name != name)).collect();
        Some(Grudge { kind, name: names[rng.index(names.len())] })
    }

    /// How the save writes it: `<kind>:<name>`.
    pub fn slug(self) -> String {
        format!("{}:{}", Foe::Monster(self.kind).slug(), snake_slug(&self.name))
    }

    /// The grudge saved as `slug`; `None` for one this build doesn't know.
    pub fn from_slug(slug: &str) -> Option<Grudge> {
        let (kind, name) = slug.split_once(':')?;
        match Foe::from_slug(kind)? {
            Foe::Monster(kind) => Some(Grudge { kind, name: GrudgeName::from_slug(name)? }),
            Foe::Boss(_) => None,
        }
    }
}

/// The lesser monster to hold a grudge for a fall, if one caused it.
pub fn killer(cause: DeathCause) -> Option<MonsterKind> {
    match cause {
        DeathCause::Monster(kind) => Some(kind),
        DeathCause::Boss(_) | DeathCause::Poison | DeathCause::Unknown => None,
    }
}

/// The grudge as a run under way plays it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RunGrudge {
    /// The one the run started with, if any.
    pub foe: Option<Grudge>,
    /// It has come (once a run).
    pub arrived: bool,
    /// It was beaten in this run.
    pub settled: bool,
    /// The gold that pays when the run ends.
    pub gold: u64,
    /// The lesser monster that last struck the hero down in this run.
    pub killer: Option<MonsterKind>,
}

/// The numbers of the grudge elite (`grudge` in `assets/data/director.ron`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GrudgeRules {
    /// Seconds of fighting before it comes (later if a boss is out).
    pub arrives_after: f32,
    /// Its health, times its kind's at the difficulty it comes at.
    pub health: f32,
    /// The damage of its touch and its shots, times its kind's.
    pub damage: f32,
    /// Its size (body and sprite), times its kind's.
    pub size: f32,
    /// The experience it gives, times its kind's.
    pub xp: f32,
    /// The gold beating it pays when the run ends.
    pub gold: u64,
}

impl Default for GrudgeRules {
    fn default() -> Self {
        Self { arrives_after: 90.0, health: 8.0, damage: 1.3, size: 1.7, xp: 8.0, gold: 150 }
    }
}

impl GrudgeRules {
    /// The grudge elite's stats, from `base` (its kind's at the run's
    /// difficulty). It never splits: the one that fell is the one.
    pub fn spec(&self, base: &MonsterSpec) -> MonsterSpec {
        let mut spec = *base;
        spec.max_health = (spec.max_health * self.health).round();
        spec.contact_damage = (spec.contact_damage * self.damage).round();
        if let Behavior::Skirmish { shot_damage, .. } = &mut spec.behavior {
            *shot_damage *= self.damage;
        }
        spec.radius *= self.size;
        spec.xp_reward = (spec.xp_reward as f32 * self.xp).round() as u32;
        spec
    }

    pub(crate) fn validate(&self) -> Result<(), TuningError> {
        check_numbers(
            "grudge",
            &[
                ("arrives_after", self.arrives_after, false),
                ("health", self.health, true),
                ("damage", self.damage, true),
                ("size", self.size, true),
                ("xp", self.xp, false),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bestiary::{Bestiary, BossKind};
    use crate::encounter::Pacing;

    /// Always the first of what it picks from.
    struct Low;
    impl RandomSource for Low {
        fn next_f32(&mut self) -> f32 {
            0.0
        }
    }

    const HELD: Grudge = Grudge { kind: MonsterKind::Bat, name: GrudgeName::Kindar };

    #[test]
    fn a_grudge_is_made_kept_passed_on_and_settled() {
        let after = |held, settled, killer| Grudge::after(held, settled, killer, &mut Low);
        assert_eq!(after(None, false, None), None);
        let made = after(None, false, Some(MonsterKind::Bat));
        assert_eq!(made, Some(HELD));
        assert_eq!(after(Some(HELD), false, None), Some(HELD), "a boss's kill or a run left keeps it");
        assert_eq!(after(Some(HELD), false, Some(MonsterKind::Bat)), Some(HELD), "the same foe again");
        let passed = after(Some(HELD), false, Some(MonsterKind::Yeti)).unwrap();
        assert_eq!(passed.kind, MonsterKind::Yeti);
        assert_ne!(passed.name, HELD.name, "another foe, another name");
        assert_eq!(after(Some(HELD), true, None), None, "settled");
        let next = after(Some(HELD), true, Some(MonsterKind::Bat)).unwrap();
        assert_ne!(next.name, HELD.name, "the one beaten doesn't come back");
    }

    #[test]
    fn only_lesser_monsters_hold_a_grudge() {
        assert_eq!(killer(DeathCause::Monster(MonsterKind::Imp)), Some(MonsterKind::Imp));
        for cause in [DeathCause::Boss(BossKind::ALL[0]), DeathCause::Poison, DeathCause::Unknown] {
            assert_eq!(killer(cause), None, "{cause:?}");
        }
    }

    #[test]
    fn every_grudge_has_a_slug_of_its_own() {
        for kind in MonsterKind::ALL {
            for name in GrudgeName::ALL {
                let grudge = Grudge { kind, name };
                assert_eq!(Grudge::from_slug(&grudge.slug()), Some(grudge));
            }
        }
        for unknown in ["", "bat", "bat:nobody", "nobody:kindar", "moss_wyrm:kindar"] {
            assert_eq!(Grudge::from_slug(unknown), None, "{unknown}");
        }
    }

    #[test]
    fn it_is_its_kind_but_bigger_and_tougher() {
        let rules = Pacing::shipped().grudge;
        assert_eq!(rules, GrudgeRules::default(), "left out, the shipped numbers");
        for kind in MonsterKind::ALL {
            let base = Bestiary::shipped().monster(kind, 1.0);
            let spec = rules.spec(&base);
            assert_eq!((spec.kind, spec.speed), (kind, base.speed));
            assert!(spec.max_health > base.max_health && spec.radius > base.radius, "{kind:?}");
            assert!(spec.contact_damage >= base.contact_damage, "{kind:?}");
            if let (Behavior::Skirmish { shot_damage: now, .. }, Behavior::Skirmish { shot_damage, .. }) =
                (spec.behavior, base.behavior)
            {
                assert!(now > shot_damage, "{kind:?}");
            }
        }
    }

    #[test]
    fn bad_numbers_are_refused() {
        let shipped = GrudgeRules::default();
        assert!(shipped.validate().is_ok());
        for bad in [
            GrudgeRules { arrives_after: -1.0, ..shipped },
            GrudgeRules { health: 0.0, ..shipped },
            GrudgeRules { damage: f32::NAN, ..shipped },
            GrudgeRules { size: 0.0, ..shipped },
            GrudgeRules { xp: -1.0, ..shipped },
        ] {
            assert!(bad.validate().is_err(), "{bad:?}");
            assert!(Pacing { grudge: bad, ..Pacing::shipped() }.validate().is_err(), "{bad:?}");
        }
    }
}
