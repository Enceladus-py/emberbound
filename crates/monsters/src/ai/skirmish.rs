//! `Behavior::Skirmish`: keep a distance, strafe and sling stones (a
//! Kefnok archer looses arrows instead, a Batbak toad spits venom that
//! splashes into a puddle where it lands (see `bog`), and an Odcin imp
//! slings fireballs). An imp blinking away (see `blink`) neither moves
//! nor shoots while it fades. Each stands and stretches before it throws,
//! and they take turns (#626).

use bevy::prelude::*;
use emberbound_core::{
    Body, Elite, GameRng, LairGuard, Monster, ShotFlight, SpawnProjectile, SpriteId, Team, Tuning, Velocity,
};
use emberbound_domain::bestiary::Behavior;
use emberbound_domain::bestiary::ai::SkirmishAi;
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::ports::RandomSource;

use super::Brain;
use super::blink::Evading;
use super::bog::Spitter;
use super::steering::Detour;
use crate::hero::HeroPos;
use crate::route::Trail;

// When a skirmisher backs off and closes in (shares of its preferred
// distance), how far it shoots, how it strafes, when its first shot comes
// how long it stretches, how they take turns and what its shot is like are
// data: `ai.skirmish` in
// `assets/data/bestiary.ron`.

/// A skirmisher's shot timer and strafing state.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Sling {
    /// What it shoots: a stone, or an archer's arrow.
    shot: SpriteId,
    /// Seconds until the next shot is ready.
    cooldown: f32,
    strafe_side: f32,
    strafe_switch_in: f32,
    /// Seconds left of the stretch before a throw, while it stretches.
    raising: Option<f32>,
    /// Seconds since it last began one.
    since: f32,
}

/// How much taller and slimmer a thrower draws itself up before it throws.
const STRETCH: Vec2 = Vec2::new(-0.16, 0.3);

impl Sling {
    /// The first shot is randomised so packs do not fire in volleys.
    pub fn new(shot_cooldown: f32, shot: SpriteId, ai: &SkirmishAi, rng: &mut GameRng) -> Self {
        Self {
            shot,
            cooldown: shot_cooldown * rng.range(ai.first_shot.0, ai.first_shot.1),
            strafe_side: if rng.chance(0.5) { 1.0 } else { -1.0 },
            strafe_switch_in: rng.range(ai.strafe_switch.0, ai.strafe_switch.1),
            raising: None,
            since: f32::INFINITY,
        }
    }
}

pub(super) fn skirmish(
    time: Res<Time>,
    hero: HeroPos,
    trail: Res<Trail>,
    mut rng: ResMut<GameRng>,
    tuning: Res<Tuning>,
    mut skirmishers: Query<
        (
            Entity,
            &mut Transform,
            &Body,
            &Brain,
            &mut Detour,
            &mut Sling,
            &mut Velocity,
            Option<&mut Spitter>,
            Option<&Evading>,
            Option<&Elite>,
            Option<&LairGuard>,
        ),
        With<Monster>,
    >,
    mut projectiles: MessageWriter<SpawnProjectile>,
) {
    let dt = time.delta_secs();
    let hero_pos = hero.translation.truncate();
    let (ai, steering) = (&tuning.bestiary.ai.skirmish, &tuning.bestiary.ai.steering);
    // Since any of them last drew itself up to throw.
    let mut since =
        skirmishers.iter().map(|(_, _, _, _, _, sling, ..)| sling.since).fold(f32::INFINITY, f32::min) + dt;
    // The turn goes to the one that has been ready longest, so the stones come
    // from all sides; of two as long, by place.
    let mut order =
        super::by_place(skirmishers.iter().map(|(entity, at, ..)| (entity, at.translation.truncate())));
    let wait =
        |entity| skirmishers.get(entity).map_or(f32::INFINITY, |(_, _, _, _, _, sling, ..)| sling.cooldown);
    order.sort_by(|&a, &b| wait(a).total_cmp(&wait(b)));
    for entity in order {
        let Ok((
            _,
            mut transform,
            body,
            brain,
            mut detour,
            mut sling,
            mut velocity,
            spitter,
            evading,
            elite,
            guard,
        )) = skirmishers.get_mut(entity)
        else {
            continue;
        };
        let Behavior::Skirmish { preferred_distance, shot_cooldown, shot_damage, shot_speed } =
            brain.behavior
        else {
            continue;
        };
        sling.since += dt;
        let fading = evading.is_some_and(Evading::fading);
        if fading {
            // It blinked away from its throw, which waits.
            sling.raising = None;
        }
        let along =
            sling.raising.map_or(0.0, |left| 1.0 - (left / ai.raise.max(f32::EPSILON)).clamp(0.0, 1.0));
        let scale = ((Vec2::ONE + STRETCH * along) * super::drawn_size(elite, guard)).extend(1.0);
        if transform.scale != scale {
            transform.scale = scale;
        }
        if fading {
            velocity.0 = Vec2::ZERO;
            continue;
        }
        let position = transform.translation.truncate();
        let offset = hero_pos - position;
        let distance = offset.length();
        let to_hero = offset.normalize_or_zero();

        sling.cooldown -= dt;
        if let Some(left) = sling.raising {
            velocity.0 = Vec2::ZERO;
            sling.raising = Some(left - dt).filter(|left| *left > 0.0);
            if sling.raising.is_some() {
                continue;
            }
            // Thrown at where the hero stands now: a step aside dodges it.
            if let Some(mut spitter) = spitter {
                // The shot is paced to the view, so its flight is too.
                let stretch = emberbound_core::ViewAngle::get().stretch(to_hero);
                spitter.spat(hero_pos, distance / (shot_speed * stretch));
            }
            projectiles.write(SpawnProjectile {
                team: Team::Horde,
                sprite: sling.shot,
                position: position + to_hero * body.radius,
                velocity: to_hero * shot_speed,
                attack: AttackProfile::flat(shot_damage, ai.shot_knockback),
                radius: ai.shot_radius,
                lifetime: ai.shot_lifetime,
                pierce: 0,
                flight: ShotFlight::Straight,
                chill: None,
                curse: None,
            });
            continue;
        }

        sling.strafe_switch_in -= dt;
        if sling.strafe_switch_in <= 0.0 {
            sling.strafe_side = -sling.strafe_side;
            sling.strafe_switch_in = rng.range(ai.strafe_switch.0, ai.strafe_switch.1);
        }
        let radial = if distance > preferred_distance * ai.approach_fraction {
            trail.heading(position, hero_pos)
        } else if distance < preferred_distance * ai.retreat_fraction {
            -to_hero
        } else {
            Vec2::ZERO
        };
        let desired = (radial + to_hero.perp() * sling.strafe_side * ai.strafe_weight).normalize_or_zero();
        velocity.0 = detour.steer(position, desired, brain.speed * dt, dt, steering) * brain.speed;

        if sling.cooldown <= 0.0 && distance <= preferred_distance * ai.shot_range && since >= ai.turns {
            sling.cooldown = shot_cooldown;
            sling.raising = Some(ai.raise);
            sling.since = 0.0;
            since = 0.0;
            detour.rest();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::Player;
    use emberbound_domain::bestiary::MonsterKind;

    use super::*;

    const STEP: f32 = 0.05;

    /// `count` goblins about the hero, each ready to throw.
    fn setup(count: usize) -> (App, Vec<Entity>) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(emberbound_core::CorePlugin)
            .init_resource::<Trail>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(STEP)))
            .add_systems(Update, skirmish);
        app.world_mut().spawn((Player, Transform::default(), Body { radius: 5.0, walks: true }));
        let ai = Tuning::default().bestiary.ai.skirmish;
        let behavior = Behavior::Skirmish {
            preferred_distance: 70.0,
            shot_cooldown: 2.0,
            shot_damage: 7.0,
            shot_speed: 95.0,
        };
        let mut rng = GameRng::new(1);
        let goblins = (0..count)
            .map(|at| {
                let mut sling = Sling::new(2.0, SpriteId::SlingStone, &ai, &mut rng);
                sling.cooldown = 0.0;
                app.world_mut()
                    .spawn((
                        Monster { kind: MonsterKind::Goblin, xp_reward: 1 },
                        Transform::from_xyz(70.0, at as f32 * 4.0, 0.0),
                        Body { radius: 5.0, walks: true },
                        Brain::new(behavior, 30.0),
                        Detour::new(&mut rng),
                        sling,
                        Velocity::default(),
                    ))
                    .id()
            })
            .collect();
        app.update();
        (app, goblins)
    }

    /// The steps at which something was thrown.
    fn throws(app: &mut App, steps: usize) -> Vec<usize> {
        let mut at = Vec::new();
        for step in 0..steps {
            app.update();
            let mut shots = app.world_mut().resource_mut::<Messages<SpawnProjectile>>();
            at.extend(shots.drain().map(|_| step));
        }
        at
    }

    #[test]
    fn it_stands_and_stretches_before_it_throws() {
        let (mut app, goblins) = setup(1);
        app.update();
        app.update();
        let look = |app: &App| app.world().get::<Transform>(goblins[0]).unwrap().scale;
        assert!(look(&app).y > 1.0 && look(&app).x < 1.0, "{:?}", look(&app));
        assert_eq!(app.world().get::<Velocity>(goblins[0]).unwrap().0, Vec2::ZERO);
        assert_eq!(throws(&mut app, 10).len(), 1);
        assert_eq!(look(&app), Vec3::ONE);
    }

    #[test]
    fn a_crowd_throws_one_by_one() {
        let turns = Tuning::default().bestiary.ai.skirmish.turns;
        let (mut app, _) = setup(6);
        let at = throws(&mut app, 60);
        assert!(at.len() >= 5, "{at:?}");
        assert!(at.windows(2).all(|two| (two[1] - two[0]) as f32 * STEP >= turns - STEP), "{at:?}");
    }
}
