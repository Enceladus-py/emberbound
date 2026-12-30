//! Weather (#608): between bosses something rolls in over the realm for a
//! while and changes the fight, for the hero and the foes alike: a wind that
//! pushes, a cold that slows away from a fire, a mist that hides, things that
//! come down from the sky.
//!
//! [`Weather::step`] says what comes of a gameplay step; [`Weather::pace`] and
//! [`Weather::push`] what it does to a walker. The numbers are data:
//! `assets/data/weather.ron`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::math;
use crate::ports::RandomSource;
use crate::profile::RealmId;
use crate::tuning::{TuningError, check_numbers};

/// Mixed into the run's seed for the weather's own dice, so they never shift
/// the run's.
pub const WEATHER_SALT: u64 = 0x3EA7_4E80_51C4_0608;

/// What rolls in: its name, look and sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeatherKind {
    /// Yarpak: bolts of lightning.
    Thunderstorm,
    /// Buzkar: a cold that slows, but not by the fire.
    Blizzard,
    /// Kumsar: a wind that pushes.
    Sandstorm,
    /// Sazkara: a mist that hides hero and foe from each other.
    Mist,
    /// Kulzar: embers raining down.
    EmberRain,
}

impl WeatherKind {
    pub const ALL: [WeatherKind; 5] = [
        WeatherKind::Thunderstorm,
        WeatherKind::Blizzard,
        WeatherKind::Sandstorm,
        WeatherKind::Mist,
        WeatherKind::EmberRain,
    ];
}

/// The share of their speed it takes.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slows {
    pub hero: f32,
    pub foes: f32,
}

/// The fire that keeps the cold off.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fire {
    pub away: f32,
    pub warmth: f32,
}

/// What comes down from the sky.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strikes {
    pub every: f32,
    pub around: f32,
    pub warning: f32,
    pub radius: f32,
    pub damage: f32,
    pub foes: f32,
    pub knockback: f32,
}

/// One realm's weather, as `assets/data/weather.ron` explains it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeatherSpec {
    pub kind: WeatherKind,
    #[serde(default)]
    pub wind: f32,
    #[serde(default)]
    pub slows: Slows,
    #[serde(default)]
    pub fire: Option<Fire>,
    #[serde(default)]
    pub sight: Option<f32>,
    #[serde(default)]
    pub strikes: Option<Strikes>,
}

/// The weather a boss calls down once it is hurt (#617).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fury {
    /// The share of its health it calls it at, or below.
    pub below: f32,
    pub lasts: f32,
    /// The share of its most health a strike takes from a boss.
    pub hurts: f32,
}

/// The weather's numbers, as read from `assets/data/weather.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeatherRules {
    pub after: (f32, f32),
    pub every: (f32, f32),
    pub lasts: f32,
    pub gathers: f32,
    pub fury: Fury,
    pub realms: BTreeMap<RealmId, WeatherSpec>,
}

/// The shipped weather file, embedded in every build.
pub const SHIPPED_WEATHER: &str = include_str!("../../../assets/data/weather.ron");

impl Default for WeatherRules {
    fn default() -> Self {
        Self::shipped()
    }
}

impl WeatherRules {
    /// The rules every build ships with. Its tests make sure they load.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_WEATHER).unwrap_or_else(|error| panic!("assets/data/weather.ron: {error}"))
    }

    /// Reads and validates a weather file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let rules: WeatherRules = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        rules.validate()?;
        Ok(rules)
    }

    fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        check_numbers(
            "weather",
            &[
                ("after", self.after.0, false),
                ("after", self.after.1, false),
                ("every", self.every.0, true),
                ("every", self.every.1, true),
                ("lasts", self.lasts, true),
                ("gathers", self.gathers, true),
                ("fury.lasts", self.fury.lasts, true),
                ("fury.hurts", self.fury.hurts, false),
            ],
        )?;
        if !(0.0..1.0).contains(&self.fury.below) {
            return fail(format!("weather: fury.below must be in 0.0..1.0, got {}", self.fury.below));
        }
        if self.after.0 > self.after.1 || self.every.0 > self.every.1 {
            return fail("weather: after and every must be (least, most)".into());
        }
        if self.gathers * 2.0 > self.lasts.min(self.fury.lasts) {
            return fail("weather: gathers must be at most half of lasts".into());
        }
        for (realm, spec) in &self.realms {
            let name = format!("realms.{realm:?}");
            check_numbers(&name, &[("wind", spec.wind, false)])?;
            for slow in [spec.slows.hero, spec.slows.foes] {
                if !(0.0..1.0).contains(&slow) {
                    return fail(format!("{name}: slows must be at least 0.0 and below 1.0, got {slow}"));
                }
            }
            if let Some(fire) = spec.fire {
                check_numbers(&name, &[("away", fire.away, true), ("warmth", fire.warmth, true)])?;
            }
            if let Some(sight) = spec.sight {
                check_numbers(&name, &[("sight", sight, true)])?;
            }
            if let Some(strikes) = spec.strikes {
                check_numbers(
                    &name,
                    &[
                        ("every", strikes.every, true),
                        ("around", strikes.around, true),
                        ("warning", strikes.warning, true),
                        ("radius", strikes.radius, true),
                        ("damage", strikes.damage, false),
                        ("foes", strikes.foes, false),
                        ("knockback", strikes.knockback, false),
                    ],
                )?;
            }
        }
        Ok(())
    }
}

/// The weather over the hero now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Now {
    pub spec: WeatherSpec,
    /// A boss called it down (#617): it lasts until that falls, at most.
    pub fury: bool,
    /// Seconds since it rolled in, and until it is over.
    pub age: f32,
    pub left: f32,
    /// The way the wind blows, as a unit vector.
    pub heading: (f32, f32),
    /// Where its fire burns, once one is lit.
    pub fire: Option<(f32, f32)>,
    /// Seconds to the next strike.
    next_strike: f32,
    gathers: f32,
}

impl Now {
    /// From 0 as it rolls in to 1 at its full strength and back.
    pub fn strength(&self) -> f32 {
        (self.age.min(self.left) / self.gathers).clamp(0.0, 1.0)
    }
}

/// What a step of the weather brought.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WeatherEvent {
    /// It rolls in. The caller lights its fire ([`Now::fire`]), if it has one.
    Rises(WeatherKind),
    /// Something will come down here, a point off from the hero.
    Strike((f32, f32)),
    /// It is over.
    Clears,
}

/// A run's weather.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Weather {
    pub now: Option<Now>,
    /// How often it rolled in this run.
    pub risen: u32,
    /// Seconds without a boss or weather since the last was over, and how many
    /// bring the next.
    calm: f32,
    wait: Option<f32>,
    /// Whether the boss out now has called its weather.
    called: bool,
}

impl Weather {
    /// Brings the next as soon as nothing holds it back (a debug command).
    pub fn hasten(&mut self) {
        self.wait = Some(0.0);
    }

    /// Moves the weather on by `dt` seconds. `boss` is the
    /// share of its health a boss that is out has left (the least, of several):
    /// its coming ends the weather, and once hurt enough it calls its own
    /// down, once a fight. `held` keeps the next from rising (a tide runs, the
    /// hero is badly hurt).
    pub fn step(
        &mut self,
        dt: f32,
        rules: &WeatherRules,
        realm: RealmId,
        boss: Option<f32>,
        held: bool,
        rng: &mut dyn RandomSource,
    ) -> Vec<WeatherEvent> {
        let mut events = Vec::new();
        self.called &= boss.is_some();
        let Some(now) = &mut self.now else {
            let Some(&spec) = rules.realms.get(&realm) else { return events };
            let fury = boss.is_some();
            let due = if let Some(share) = boss {
                !self.called && share > 0.0 && share <= rules.fury.below
            } else {
                self.calm += dt;
                let wait = *self.wait.get_or_insert_with(|| rng.range(rules.after.0, rules.after.1));
                self.calm >= wait
            };
            if held || !due {
                return events;
            }
            self.called = fury;
            let way = rng.range(0.0, std::f32::consts::TAU);
            self.now = Some(Now {
                spec,
                fury,
                age: 0.0,
                left: if fury { rules.fury.lasts } else { rules.lasts },
                heading: (math::cos(way), math::sin(way)),
                fire: None,
                next_strike: rules.gathers,
                gathers: rules.gathers,
            });
            self.risen += 1;
            return vec![WeatherEvent::Rises(spec.kind)];
        };
        now.age += dt;
        now.left -= dt;
        // One a boss's coming ends, the other its fall.
        let over = boss.is_some() != now.fury;
        if over {
            now.left = now.left.min(now.gathers);
        }
        if let Some(strikes) = now.spec.strikes.filter(|_| !over && now.left > now.gathers) {
            now.next_strike -= dt;
            if now.next_strike <= 0.0 {
                now.next_strike += strikes.every;
                let way = rng.range(0.0, std::f32::consts::TAU);
                // The farther of two throws: that spreads them evenly over
                // the ground.
                let far = strikes.around * rng.range(0.0, 1.0).max(rng.range(0.0, 1.0));
                events.push(WeatherEvent::Strike((math::cos(way) * far, math::sin(way) * far)));
            }
        }
        if now.left <= 0.0 {
            self.now = None;
            self.calm = 0.0;
            self.wait = Some(rng.range(rules.every.0, rules.every.1));
            events.push(WeatherEvent::Clears);
        }
        events
    }

    /// The share of their speed a walker at `at` keeps, `hero` being where
    /// the hero stands; `is_hero` for the hero.
    pub fn pace(&self, at: (f32, f32), hero: (f32, f32), is_hero: bool) -> f32 {
        let Some(now) = &self.now else { return 1.0 };
        let slow = if is_hero { now.spec.slows.hero } else { now.spec.slows.foes };
        let off = |from: (f32, f32)| math::hypot(at.0 - from.0, at.1 - from.1);
        let warm = now.spec.fire.zip(now.fire).is_some_and(|(fire, lit)| off(lit) <= fire.warmth);
        let seen = now.spec.sight.is_some_and(|sight| off(hero) <= sight);
        if warm || seen { 1.0 } else { 1.0 - slow * now.strength() }
    }

    /// How fast the wind pushes, in units a second.
    pub fn push(&self) -> (f32, f32) {
        self.now.map_or((0.0, 0.0), |now| {
            let speed = now.spec.wind * now.strength();
            (now.heading.0 * speed, now.heading.1 * speed)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::TestRng;

    const DT: f32 = 0.1;
    /// Seconds before the first weather of [`fresh`].
    const AFTER: f32 = 115.0;

    /// A run's weather, its first due after [`AFTER`] seconds.
    fn fresh() -> Weather {
        Weather { wait: Some(AFTER), ..Weather::default() }
    }

    fn dice() -> TestRng {
        TestRng(0x9E37_79B9_7F4A_7C15)
    }

    /// Runs `weather` on for `seconds` in `realm` and tells what came.
    fn run(weather: &mut Weather, realm: RealmId, seconds: f32, boss: bool, held: bool) -> Vec<WeatherEvent> {
        let (rules, mut rng) = (WeatherRules::shipped(), dice());
        (0..(seconds / DT) as u32)
            .flat_map(|_| weather.step(DT, &rules, realm, boss.then_some(1.0), held, &mut rng))
            .collect()
    }

    #[test]
    fn every_realm_has_weather_of_its_own() {
        let rules = WeatherRules::shipped();
        let mut kinds: Vec<_> = RealmId::ALL.iter().map(|realm| rules.realms[realm].kind).collect();
        kinds.dedup();
        assert_eq!(kinds, WeatherKind::ALL);
    }

    #[test]
    fn the_first_comes_at_another_time_in_another_run() {
        let (rules, mut rng) = (WeatherRules::shipped(), dice());
        let mut firsts: Vec<u32> = (0..20)
            .map(|_| {
                let mut weather = Weather::default();
                weather.step(DT, &rules, RealmId::Emberwood, None, false, &mut rng);
                let first = weather.wait.expect("timed at the first step");
                assert!((rules.after.0..=rules.after.1).contains(&first), "{first}");
                first as u32
            })
            .collect();
        firsts.sort_unstable();
        firsts.dedup();
        assert!(firsts.len() > 5, "{firsts:?}");
    }

    #[test]
    fn it_rolls_in_gathers_and_is_over() {
        let rules = WeatherRules::shipped();
        let mut weather = fresh();
        assert!(run(&mut weather, RealmId::Sunscar, AFTER - 1.0, false, false).is_empty());
        assert_eq!(weather.push(), (0.0, 0.0));
        let events = run(&mut weather, RealmId::Sunscar, 2.0, false, false);
        assert_eq!(events, [WeatherEvent::Rises(WeatherKind::Sandstorm)]);
        assert!(weather.now.unwrap().strength() < 0.6, "it gathers");
        run(&mut weather, RealmId::Sunscar, rules.lasts / 2.0, false, false);
        let push = weather.push();
        assert!((math::hypot(push.0, push.1) - rules.realms[&RealmId::Sunscar].wind).abs() < 0.01);
        let events = run(&mut weather, RealmId::Sunscar, rules.lasts, false, false);
        assert_eq!(events, [WeatherEvent::Clears]);
        // The next is a while off, but comes.
        assert!(run(&mut weather, RealmId::Sunscar, rules.every.0 - rules.lasts, false, false).is_empty());
        run(&mut weather, RealmId::Sunscar, rules.every.1, false, false);
        assert_eq!(weather.risen, 2);
    }

    #[test]
    fn a_boss_ends_it_and_a_tide_or_a_hurt_hero_holds_it_back() {
        let rules = WeatherRules::shipped();
        let mut weather = fresh();
        assert!(run(&mut weather, RealmId::Caldera, 500.0, true, false).is_empty(), "a boss is out");
        assert!(run(&mut weather, RealmId::Caldera, 500.0, false, true).is_empty(), "held back");
        run(&mut weather, RealmId::Caldera, rules.gathers * 2.0, false, false);
        assert!(weather.now.is_some());
        let events = run(&mut weather, RealmId::Caldera, rules.gathers + 0.5, true, false);
        assert_eq!(events, [WeatherEvent::Clears], "nothing more comes down");
    }

    #[test]
    fn a_hurt_boss_calls_its_weather_once_and_its_fall_ends_it() {
        let (rules, mut rng, mut weather) = (WeatherRules::shipped(), dice(), Weather::default());
        let mut go = |weather: &mut Weather, seconds: f32, boss: Option<f32>, held: bool| -> Vec<_> {
            (0..(seconds / DT) as u32)
                .flat_map(|_| weather.step(DT, &rules, RealmId::Emberwood, boss, held, &mut rng))
                .filter(|event| !matches!(event, WeatherEvent::Strike(_)))
                .collect()
        };
        let hurt = Some(rules.fury.below);
        assert!(go(&mut weather, 60.0, Some(rules.fury.below + 0.05), false).is_empty(), "not hurt enough");
        assert!(go(&mut weather, 5.0, hurt, true).is_empty(), "the hero is badly hurt");
        let rises = WeatherEvent::Rises(WeatherKind::Thunderstorm);
        assert_eq!(go(&mut weather, 1.0, hurt, false), [rises]);
        assert!(weather.now.unwrap().fury);
        assert_eq!(go(&mut weather, 200.0, Some(0.1), false), [WeatherEvent::Clears], "once a fight");
        go(&mut weather, 1.0, None, false);
        assert_eq!(go(&mut weather, rules.gathers, hurt, false), [rises], "the next boss calls it anew");
        let ends = go(&mut weather, rules.gathers + 0.5, None, false);
        assert_eq!(ends, [WeatherEvent::Clears], "and its fall ends it");
    }

    #[test]
    fn strikes_come_down_round_the_hero() {
        let rules = WeatherRules::shipped();
        let strikes = rules.realms[&RealmId::Emberwood].strikes.unwrap();
        let mut weather = fresh();
        let events = run(&mut weather, RealmId::Emberwood, AFTER + rules.lasts, false, false);
        let spots: Vec<_> = events
            .iter()
            .filter_map(|event| if let WeatherEvent::Strike(at) = event { Some(*at) } else { None })
            .collect();
        assert!(spots.len() >= 15, "{}", spots.len());
        assert!(spots.iter().all(|at| math::hypot(at.0, at.1) <= strikes.around));
    }

    #[test]
    fn the_cold_slows_but_not_by_the_fire_and_the_mist_only_the_far() {
        let rules = WeatherRules::shipped();
        let hero = (0.0, 0.0);
        let mut cold = fresh();
        run(&mut cold, RealmId::Frostfang, AFTER + rules.lasts / 2.0, false, false);
        let slows = rules.realms[&RealmId::Frostfang].slows;
        assert_eq!(cold.pace(hero, hero, true), 1.0 - slows.hero);
        assert_eq!(cold.pace((10.0, 0.0), hero, false), 1.0 - slows.foes);
        cold.now.as_mut().unwrap().fire = Some((10.0, 0.0));
        assert_eq!(
            (cold.pace(hero, hero, true), cold.pace((300.0, 0.0), hero, false)),
            (1.0, 1.0 - slows.foes)
        );

        let mut mist = fresh();
        run(&mut mist, RealmId::Marsh, AFTER + rules.lasts / 2.0, false, false);
        assert_eq!(mist.pace((30.0, 0.0), hero, false), 1.0, "in sight");
        assert!(mist.pace((200.0, 0.0), hero, false) < 0.6, "lost in it");
        assert_eq!(mist.pace(hero, hero, true), 1.0);
    }

    #[test]
    fn a_file_with_a_mistake_says_what() {
        let refused = |from: &str, to: &str| {
            WeatherRules::from_ron(&SHIPPED_WEATHER.replacen(from, to, 1)).unwrap_err().to_string()
        };
        assert!(refused("every: (110.0, 170.0)", "every: (180.0, 170.0)").contains("least, most"));
        assert!(refused("hero: 0.25", "hero: 1.0").contains("slows"));
        assert!(refused("gathers: 2.5", "gathers: 20.0").contains("half of lasts"));
    }
}
