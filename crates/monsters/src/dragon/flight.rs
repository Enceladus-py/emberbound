//! Dragon movement and the breath / charge state machine.

use emberbound_domain::math;
use std::f32::consts::PI;

use bevy::prelude::*;
use emberbound_core::{Dragon, GameRng, SpawnProjectile, Tuning, Velocity};
use emberbound_domain::bestiary::DragonRules;
use emberbound_domain::ports::RandomSource;

use super::attacks::breathe;
use super::{Action, DragonBrain};
use crate::ai::by_place;
use crate::hero::HeroPos;
use crate::posture::Turns;

// How fast and how often an enraged dragon flies and breathes, how it
// keeps to its orbit and catches up, its telegraphs' seconds and its
// charges are data: `boss_rules.dragon` in `assets/data/bestiary.ron`
// (`emberbound_domain::bestiary::DragonRules`). What is left here only
// changes how the telegraphs look.

/// Telegraph looks: swell before breathing, coil and tremble before charging.
const BREATH_SWELL: f32 = 0.16;
const CHARGE_COIL: f32 = 0.14;
const CHARGE_TREMBLE: f32 = 0.04;
const CHARGE_TREMBLE_RATE: f32 = 45.0;
const CHARGE_STRETCH: Vec3 = Vec3::new(1.12, 0.92, 1.0);
/// How long (seconds) its jaws stay open after a breath or a nova.
const ROARS: f32 = 0.35;
/// Its frames past those of its flight: reared back, and striking.
const REARING_FRAME: usize = 6;
const STRIKING_FRAME: usize = 7;

/// Velocity that brings the dragon to its orbit distance and circles there.
fn orbit_velocity(brain: &DragonBrain, rules: &DragonRules, to_hero: Vec2, distance: f32) -> Vec2 {
    let error = distance - brain.pattern.orbit_distance;
    let radial = (error / rules.orbit_slack).clamp(-1.0, 1.0);
    let tangential = 1.0 - radial.abs() * 0.6;
    let heading = to_hero * radial + to_hero.perp() * brain.orbit_side * tangential;
    let mut speed = brain.spec.speed;
    if brain.enraged {
        speed *= rules.enraged_speed;
    }
    if error > rules.catch_up_beyond {
        speed *= rules.catch_up_speed;
    }
    heading.clamp_length_max(1.0) * speed
}

/// Stalk, breathe and charge. Sets velocity only; `world` moves the dragon.
pub(super) fn fly(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: HeroPos,
    mut rng: ResMut<GameRng>,
    mut dragons: Query<(Entity, &Transform, &mut DragonBrain, &mut Velocity), With<Dragon>>,
    mut projectiles: MessageWriter<SpawnProjectile>,
) {
    let dt = time.delta_secs();
    let rules = &tuning.bestiary.boss_rules.dragon;
    let hero_pos = hero.translation.truncate();
    let order = by_place(dragons.iter().map(|(dragon, at, ..)| (dragon, at.translation.truncate())));
    for dragon in order {
        let Ok((_, transform, mut brain, mut velocity)) = dragons.get_mut(dragon) else { continue };
        let position = transform.translation.truncate();
        let offset = hero_pos - position;
        let distance = offset.length();
        let to_hero = offset.normalize_or_zero();

        brain.action = match brain.action {
            Action::Orbit => {
                brain.breath_in -= dt;
                brain.charge_in -= dt;
                brain.reverse_in -= dt;
                if brain.reverse_in <= 0.0 {
                    brain.orbit_side = -brain.orbit_side;
                    brain.reverse_in = rng.range(rules.reverse_every.0, rules.reverse_every.1);
                }
                velocity.0 = orbit_velocity(&brain, rules, to_hero, distance);
                let in_range = distance <= brain.pattern.orbit_distance * rules.attack_range_factor;
                if in_range && brain.charge_in <= 0.0 {
                    Action::ChargeWindup { left: rules.charge_telegraph }
                } else if in_range && brain.breath_in <= 0.0 {
                    Action::BreathWindup { left: rules.breath_telegraph }
                } else {
                    Action::Orbit
                }
            }
            Action::BreathWindup { left } if left <= dt => {
                breathe(&brain.spec, &brain.pattern, rules, position, to_hero, &mut projectiles);
                brain.since_breath = 0.0;
                let rate = if brain.enraged { rules.enraged_breath_rate } else { 1.0 };
                brain.breath_in = brain.pattern.breath_cooldown / rate;
                Action::Orbit
            }
            Action::BreathWindup { left } => {
                velocity.0 = Vec2::ZERO;
                Action::BreathWindup { left: left - dt }
            }
            Action::ChargeWindup { left } if left <= dt => {
                // Aimed at where the hero stands now: moving aside dodges it.
                // Paced to the view: up or down the screen it crosses more ground a second.
                let speed =
                    rules.charge_speed(brain.spec.speed) * emberbound_core::ViewAngle::get().stretch(to_hero);
                let seconds = ((distance + rules.charge_overshoot) / speed).min(rules.charge_max_seconds);
                Action::Charge { left: seconds, direction: to_hero }
            }
            Action::ChargeWindup { left } => {
                velocity.0 = Vec2::ZERO;
                Action::ChargeWindup { left: left - dt }
            }
            Action::Charge { left, .. } if left <= 0.0 => {
                brain.charge_in = rng.range(rules.charge_every.0, rules.charge_every.1);
                brain.breath_in = brain.breath_in.max(rules.breath_after_charge);
                Action::Orbit
            }
            Action::Charge { left, direction } => {
                velocity.0 = direction * rules.charge_speed(brain.spec.speed);
                Action::Charge { left: left - dt, direction }
            }
        };
    }
}

/// Shows what is coming through the body's scale (never through tint,
/// which belongs to the hit flash).
pub(super) fn telegraph(
    tuning: Res<Tuning>,
    mut dragons: Query<(&DragonBrain, &mut Transform), With<Dragon>>,
) {
    let rules = &tuning.bestiary.boss_rules.dragon;
    for (brain, mut transform) in &mut dragons {
        let scale = match brain.action {
            Action::Orbit => Vec3::ONE,
            Action::BreathWindup { left } => {
                let progress = 1.0 - left / rules.breath_telegraph;
                Vec2::splat(1.0 + BREATH_SWELL * math::sin(progress * PI)).extend(1.0)
            }
            Action::ChargeWindup { left } => {
                let progress = 1.0 - left / rules.charge_telegraph;
                let tremble = math::sin(left * CHARGE_TREMBLE_RATE) * CHARGE_TREMBLE;
                Vec3::new(1.0 - CHARGE_COIL * progress + tremble, 1.0 + CHARGE_COIL * progress * 0.7, 1.0)
            }
            Action::Charge { .. } => CHARGE_STRETCH,
        };
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

/// Rears back before a breath or a charge, and strikes with its jaws open as
/// it breathes, bursts or charges, looking where it charges.
pub(super) fn pose(time: Res<Time>, mut dragons: Query<(&mut DragonBrain, &mut Turns), With<Dragon>>) {
    for (mut brain, mut turns) in &mut dragons {
        let roars = brain.since_breath < ROARS;
        brain.since_breath += time.delta_secs();
        (turns.deed, turns.looks) = match brain.action {
            Action::BreathWindup { .. } | Action::ChargeWindup { .. } => (Some(REARING_FRAME), None),
            Action::Charge { direction, .. } => (Some(STRIKING_FRAME), Some(direction)),
            Action::Orbit => (roars.then_some(STRIKING_FRAME), None),
        };
    }
}

#[cfg(test)]
mod tests {
    use emberbound_core::Player;

    use super::super::test_support::*;
    use super::*;

    fn rules() -> DragonRules {
        DragonRules::default()
    }

    /// A dragon `distance` units to the right of the hero.
    fn dragon_at(app: &mut App, distance: f32, setup: impl FnOnce(&mut DragonBrain)) -> Entity {
        spawn_dragon(app, Vec2::new(distance, 0.0), setup)
    }

    #[test]
    fn a_dragon_in_range_winds_up_then_breathes_a_fan_at_the_hero() {
        let mut app = app(fly);
        let distance = moss_wyrm_pattern().orbit_distance;
        let dragon = dragon_at(&mut app, distance, |brain| brain.breath_in = 0.0);
        app.update();
        assert!(matches!(brain(&app, dragon).action, Action::BreathWindup { .. }));
        assert!(shots(&mut app).is_empty(), "no breath before the telegraph ends");

        let mut fired = Vec::new();
        for _ in 0..100 {
            app.update();
            fired.extend(shots(&mut app));
            if brain(&app, dragon).action == Action::Orbit {
                break;
            }
            assert_eq!(velocity(&app, dragon), Vec2::ZERO, "a dragon stands still while winding up");
        }
        let brain = brain(&app, dragon);
        assert_eq!(brain.action, Action::Orbit);
        assert!(brain.breath_in > 0.0, "the breath cooldown restarts");
        assert_eq!(fired.len(), brain.pattern.breath_projectiles as usize);

        // The hero is straight to the left; every bolt is angled relative to that.
        let to_hero = Vec2::NEG_X;
        let angles: Vec<f32> = fired.iter().map(|shot| to_hero.angle_to(shot.velocity)).collect();
        let (min, max) = angles.iter().fold((f32::MAX, f32::MIN), |(lo, hi), &a| (lo.min(a), hi.max(a)));
        let half = brain.pattern.breath_spread_degrees.to_radians() * 0.5;
        assert!((min + half).abs() < 1e-3 && (max - half).abs() < 1e-3, "fan spans {min}..{max}");
        let mean = angles.iter().sum::<f32>() / angles.len() as f32;
        assert!(mean.abs() < 1e-3, "fan is centred on the hero, off by {mean}");
    }

    #[test]
    fn a_dragon_out_of_range_neither_breathes_nor_charges() {
        let mut app = app(fly);
        let distance = moss_wyrm_pattern().orbit_distance * rules().attack_range_factor + 10.0;
        let dragon = dragon_at(&mut app, distance, |brain| {
            brain.breath_in = 0.0;
            brain.charge_in = 0.0;
        });
        for _ in 0..40 {
            app.update();
            assert_eq!(brain(&app, dragon).action, Action::Orbit);
            assert!(shots(&mut app).is_empty());
        }
        assert!(velocity(&app, dragon).length() > 0.0, "it keeps closing in");
    }

    #[test]
    fn a_charge_locks_its_aim_is_bounded_and_rests_before_breathing() {
        let mut app = app(fly);
        let distance = moss_wyrm_pattern().orbit_distance * 1.5;
        let dragon = dragon_at(&mut app, distance, |brain| {
            brain.breath_in = 0.0;
            brain.charge_in = 0.0;
        });
        app.update();
        assert!(
            matches!(brain(&app, dragon).action, Action::ChargeWindup { .. }),
            "a due charge goes before a due breath"
        );

        for _ in 0..100 {
            app.update();
            if matches!(brain(&app, dragon).action, Action::Charge { .. }) {
                break;
            }
            assert_eq!(velocity(&app, dragon), Vec2::ZERO, "a dragon stands still while coiling");
        }
        let Action::Charge { direction, .. } = brain(&app, dragon).action else {
            panic!("the windup should end in a charge")
        };
        assert!(direction.distance(Vec2::NEG_X) < 1e-5, "aimed at the hero, got {direction}");

        // Dodging afterwards does not steer the charge.
        let mut hero = app.world_mut().query_filtered::<&mut Transform, With<Player>>();
        hero.single_mut(app.world_mut()).unwrap().translation = Vec3::new(0.0, 200.0, 0.0);
        let speed = rules().charge_speed(brain(&app, dragon).spec.speed);
        let mut charging = 0;
        while matches!(brain(&app, dragon).action, Action::Charge { .. }) {
            app.update();
            assert!(shots(&mut app).is_empty(), "charging dragons do not breathe");
            if let Action::Charge { direction: now, .. } = brain(&app, dragon).action {
                assert_eq!(now, direction);
                assert!((velocity(&app, dragon) - direction * speed).length() < 1e-3);
            }
            charging += 1;
            assert!(charging < 200, "the charge never ends");
        }
        // One frame of `Charge { left <= 0 }` hands back to orbiting.
        let rules = rules();
        assert!((charging - 1) as f32 * DT <= rules.charge_max_seconds + DT, "charged for {charging} frames");
        let brain = brain(&app, dragon);
        assert_eq!(brain.action, Action::Orbit);
        assert!(brain.breath_in >= rules.breath_after_charge, "breath_in is {}", brain.breath_in);
        assert!(brain.charge_in >= rules.charge_every.0);
    }

    #[test]
    fn a_long_charge_is_cut_short() {
        let mut app = app(fly);
        let distance = moss_wyrm_pattern().orbit_distance;
        let dragon = dragon_at(&mut app, distance, |brain| brain.charge_in = 0.0);
        app.update();
        assert!(matches!(brain(&app, dragon).action, Action::ChargeWindup { .. }));
        // The hero backs far away while the dragon coils: the charge would
        // take ~3.7 s at full length, so the cap has to cut it.
        let mut hero = app.world_mut().query_filtered::<&mut Transform, With<Player>>();
        hero.single_mut(app.world_mut()).unwrap().translation = Vec3::new(-400.0, 0.0, 0.0);
        let rules = rules();
        let speed = rules.charge_speed(brain(&app, dragon).spec.speed);
        assert!((distance + 400.0 + rules.charge_overshoot) / speed > rules.charge_max_seconds * 2.0);
        for _ in 0..100 {
            app.update();
            if let Action::Charge { left, .. } = brain(&app, dragon).action {
                assert_eq!(left, rules.charge_max_seconds);
                let mut frames = 0;
                while matches!(brain(&app, dragon).action, Action::Charge { .. }) {
                    app.update();
                    frames += 1;
                    assert!(frames < 200, "the charge never ends");
                }
                let expected = (rules.charge_max_seconds / DT).round() as i32 + 1;
                assert!((frames - expected).abs() <= 1, "charged for {frames} frames, expected ~{expected}");
                return;
            }
        }
        panic!("no charge started");
    }

    /// Dragons out together draw the run's dice by place, not in the order
    /// they came into the world in, which another app need not share.
    #[test]
    fn dragons_together_draw_the_same_whichever_came_first() {
        let sides = |places: [f32; 2]| {
            let mut app = app(fly);
            let mut two = places
                .map(|x| (x, spawn_dragon(&mut app, Vec2::new(x, 0.0), |brain| brain.reverse_in = 0.0)));
            app.update();
            two.sort_by(|a, b| a.0.total_cmp(&b.0));
            two.map(|(_, dragon)| brain(&app, dragon).reverse_in)
        };
        let drawn = sides([80.0, 140.0]);
        assert_ne!(drawn[0], drawn[1]);
        assert_eq!(sides([140.0, 80.0]), drawn);
    }

    /// It turns to the hero, never flips, rears back before a breath and
    /// opens its jaws as it breathes, and looks where it charges even when
    /// the hero has stepped aside.
    #[test]
    fn it_turns_rears_back_and_strikes() {
        use crate::posture::{Turns, face_hero};
        use emberbound_core::{Facing, SpriteAnim, SpriteId, SpriteLibrary, facing_toward};

        let mut app = app((fly, pose, face_hero).chain());
        let dragon = spawn_dragon(&mut app, Vec2::new(60.0, 0.0), |_| ());
        let library = app.world().resource::<SpriteLibrary>();
        let per = library.frames(SpriteId::DragonMoss) / library.facings(SpriteId::DragonMoss);
        assert_eq!((REARING_FRAME, STRIKING_FRAME, per), (library.cycle(SpriteId::DragonMoss), per - 1, per));
        let look = library.animated(SpriteId::DragonMoss, 7.0);
        let turns = Turns::of(SpriteId::DragonMoss, library).expect("drawn from every side");
        app.world_mut().entity_mut(dragon).insert((look, turns, Facing::default()));
        let shown = |app: &App| {
            let sprite = app.world().get::<Sprite>(dragon).unwrap();
            assert!(!sprite.flip_x);
            let index = sprite.texture_atlas.as_ref().unwrap().index;
            (index / per, index % per)
        };
        let facing = |ground: Vec2| facing_toward(emberbound_core::ViewAngle::get().to_screen(ground));

        app.update();
        let (side, frame) = shown(&app);
        assert!(side == facing(Vec2::NEG_X) && frame < REARING_FRAME, "it flies, looking at the hero");
        brain_mut(&mut app, dragon).action = Action::BreathWindup { left: DT * 2.5 };
        app.update();
        assert_eq!(shown(&app).1, REARING_FRAME);
        assert!(app.world().get::<SpriteAnim>(dragon).unwrap().held);
        for _ in 0..2 {
            app.update();
        }
        assert_eq!(shown(&app).1, STRIKING_FRAME, "its jaws open as it breathes");
        for _ in 0..(ROARS / DT) as usize + 2 {
            app.update();
        }
        assert!(shown(&app).1 < REARING_FRAME, "and it flies on");
        brain_mut(&mut app, dragon).action = Action::Charge { left: 5.0, direction: Vec2::Y };
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(shown(&app), (facing(Vec2::Y), STRIKING_FRAME));
    }
}
