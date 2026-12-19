//! A dragon's blizzard: the last phase of Buzhan's true form (#192).
//!
//! A dragon whose pattern has a [`Blizzard`] is given a [`BlizzardBrain`]
//! at spawn. Once its health falls below the blizzard's threshold, a
//! blizzard closes in for the rest of the fight: the dragon gets a [`Fog`]
//! (`ui` narrows the view round the hero; gameplay never reads it), the
//! fight is announced anew, and every so often it sweeps its frost breath
//! across the snow: a stream of shots, one after another, whose aim turns
//! from one side of the hero to the other, each sweep the other way round.
//! It draws nothing from `GameRng`.

use bevy::prelude::*;
use emberbound_core::{
    Announce, Dragon, Fog, GameCue, Health, Language, ScreenShake, SpawnProjectile, Tuning,
};
use emberbound_domain::bestiary::{Blizzard, BossSpec, DragonPattern};
use emberbound_domain::lexicon::{Key, fill, text};

use super::attacks::volley;
use crate::hero::HeroPos;

const BLIZZARD_SHAKE: f32 = 0.6;

/// A sweep of frost breath under way.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sweep {
    /// Aim of the first shot, and how far each shot turns from the last
    /// (radians).
    first: f32,
    step: f32,
    fired: u32,
    /// Seconds until the next shot.
    next_in: f32,
}

/// A dragon's blizzard: whether it has begun, and its sweeps.
#[derive(Component, Debug, Clone)]
pub(crate) struct BlizzardBrain {
    spec: BossSpec,
    pattern: DragonPattern,
    blizzard: Blizzard,
    raging: bool,
    sweep_in: f32,
    sweep: Option<Sweep>,
    /// `1.0` sweeps counter-clockwise, `-1.0` clockwise; flips every sweep.
    side: f32,
}

impl BlizzardBrain {
    /// The blizzard of a dragon whose pattern has one.
    pub(crate) fn of(spec: BossSpec, pattern: DragonPattern) -> Option<Self> {
        let blizzard = pattern.blizzard?;
        Some(Self {
            spec,
            pattern,
            blizzard,
            raging: false,
            // The first sweep comes soon after the blizzard closes in.
            sweep_in: blizzard.sweep_every * 0.5,
            sweep: None,
            side: 1.0,
        })
    }

    /// Seconds between two shots of a sweep.
    fn shot_every(&self) -> f32 {
        self.blizzard.sweep_seconds / self.blizzard.sweep_shots as f32
    }
}

/// Brings the blizzard in when the dragon is wounded enough, then sweeps
/// frost breath across the hero's side of the valley.
#[allow(clippy::too_many_arguments)]
pub(super) fn rage(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: HeroPos,
    language: Res<Language>,
    mut dragons: Query<(Entity, &Transform, &Health, &mut BlizzardBrain), With<Dragon>>,
    mut projectiles: MessageWriter<SpawnProjectile>,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
    mut shake: ResMut<ScreenShake>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let hero_pos = hero.translation.truncate();
    let lang = language.0;
    for (dragon, transform, health, mut brain) in &mut dragons {
        if !brain.raging {
            if health.fraction() >= brain.blizzard.below || health.is_dead() {
                continue;
            }
            brain.raging = true;
            commands.entity(dragon).insert(Fog { view: brain.blizzard.view });
            announce.write(Announce {
                title: text(lang, Key::BlizzardCloses).into(),
                subtitle: fill(lang, Key::BlizzardSweeps, &[&text(lang, Key::DragonName(brain.spec.kind))]),
            });
            shake.add(BLIZZARD_SHAKE);
            cues.write(GameCue::DragonRoar);
        }
        let position = transform.translation.truncate();
        let Some(mut sweep) = brain.sweep else {
            brain.sweep_in -= dt;
            let to_hero = hero_pos - position;
            if brain.sweep_in <= 0.0 && to_hero != Vec2::ZERO {
                let shots = brain.blizzard.sweep_shots;
                let arc = brain.blizzard.sweep_degrees.to_radians() * brain.side;
                let step = if shots > 1 { arc / (shots - 1) as f32 } else { 0.0 };
                brain.sweep =
                    Some(Sweep { first: to_hero.to_angle() - arc * 0.5, step, fired: 0, next_in: 0.0 });
                brain.side = -brain.side;
            }
            continue;
        };
        sweep.next_in -= dt;
        let mut angles = Vec::new();
        while sweep.next_in <= 0.0 && sweep.fired < brain.blizzard.sweep_shots {
            angles.push(sweep.first + sweep.step * sweep.fired as f32);
            sweep.fired += 1;
            sweep.next_in += brain.shot_every();
        }
        let speed = brain.pattern.projectile_speed;
        let rules = &tuning.bestiary.boss_rules.dragon;
        volley(&brain.spec, &brain.pattern, rules, position, speed, angles.into_iter(), &mut projectiles);
        if sweep.fired >= brain.blizzard.sweep_shots {
            brain.sweep = None;
            brain.sweep_in = brain.blizzard.sweep_every;
        } else {
            brain.sweep = Some(sweep);
        }
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::bestiary::{Bestiary, BossKind, BossPattern};

    use super::super::test_support::{DT, app, shots};
    use super::*;

    fn buzhan() -> (BossSpec, DragonPattern) {
        let spec = Bestiary::shipped().dragon(BossKind::FrostDrakeTrue);
        let BossPattern::Dragon(pattern) = spec.pattern else { panic!("Buzhan is a dragon") };
        (spec, pattern)
    }

    fn spawn(app: &mut App, position: Vec2) -> Entity {
        let (spec, pattern) = buzhan();
        app.world_mut()
            .spawn((
                Dragon { kind: spec.kind, xp_reward: spec.xp_reward },
                Transform::from_translation(position.extend(0.0)),
                Health::full(spec.max_health),
                BlizzardBrain::of(spec, pattern).expect("Buzhan's true form has a blizzard"),
            ))
            .id()
    }

    fn wound_to(app: &mut App, dragon: Entity, fraction: f32) {
        let mut health = app.world_mut().get_mut::<Health>(dragon).unwrap();
        let wound = health.current() - health.max() * fraction;
        health.damage(wound);
    }

    #[test]
    fn the_blizzard_closes_in_once_the_dragon_is_wounded_enough() {
        let mut app = app(rage);
        let (_, pattern) = buzhan();
        let blizzard = pattern.blizzard.unwrap();
        let dragon = spawn(&mut app, Vec2::new(pattern.orbit_distance, 0.0));
        wound_to(&mut app, dragon, blizzard.below + 0.05);
        for _ in 0..40 {
            app.update();
        }
        assert!(app.world().get::<Fog>(dragon).is_none(), "no blizzard yet");
        assert!(shots(&mut app).is_empty());
        wound_to(&mut app, dragon, blizzard.below - 0.05);
        app.update();
        app.update();
        assert_eq!(app.world().get::<Fog>(dragon), Some(&Fog { view: blizzard.view }));
        assert_eq!(app.world_mut().resource_mut::<Messages<Announce>>().drain().count(), 1);
        for _ in 0..200 {
            app.update();
        }
        assert_eq!(app.world_mut().resource_mut::<Messages<Announce>>().drain().count(), 0, "said once");
    }

    #[test]
    fn a_sweep_turns_its_breath_across_the_hero_one_shot_after_another() {
        let mut app = app(rage);
        let (_, pattern) = buzhan();
        let blizzard = pattern.blizzard.unwrap();
        let dragon = spawn(&mut app, Vec2::new(0.0, pattern.orbit_distance));
        wound_to(&mut app, dragon, blizzard.below - 0.05);
        // Every shot of the first two sweeps, with the frame it flew on.
        let mut fired: Vec<(usize, f32)> = Vec::new();
        let total = ((blizzard.sweep_every * 1.5 + blizzard.sweep_seconds * 2.0) / DT).ceil() as usize + 4;
        for frame in 0..total {
            app.update();
            fired.extend(shots(&mut app).iter().map(|shot| (frame, shot.velocity.to_angle())));
        }
        // A sweep ends where the shots stop for a while.
        let mut sweeps: Vec<Vec<f32>> = Vec::new();
        let mut spans: Vec<(usize, usize)> = Vec::new();
        for (frame, angle) in fired {
            match spans.last_mut() {
                Some((_, last)) if frame <= *last + 10 => *last = frame,
                _ => {
                    spans.push((frame, frame));
                    sweeps.push(Vec::new());
                }
            }
            sweeps.last_mut().unwrap().push(angle);
        }
        assert_eq!(sweeps.len(), 2, "two sweeps: {sweeps:?}");
        for sweep in &sweeps {
            assert_eq!(sweep.len(), blizzard.sweep_shots as usize);
            let spread = (sweep[sweep.len() - 1] - sweep[0]).abs();
            assert!((spread - blizzard.sweep_degrees.to_radians()).abs() < 1e-3, "spread {spread}");
            let middle = (sweep[0] + sweep[sweep.len() - 1]) * 0.5;
            let aim = -std::f32::consts::FRAC_PI_2;
            assert!((middle - aim).abs() < 1e-3, "centred on the hero below: {middle}");
        }
        assert!((sweeps[0][0] - sweeps[1][0]).abs() > 1.0, "the second sweep goes the other way");
        let (start, end) = spans[0];
        let lasted = (end - start) as f32 * DT;
        assert!((lasted - blizzard.sweep_seconds).abs() < 0.2, "one shot after another: {lasted} s");
    }
}
