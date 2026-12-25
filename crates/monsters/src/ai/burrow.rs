//! `Behavior::Burrow`: the Gomul Wurm dives under the sand and comes after
//! the hero as a moving mound, stops beneath them and trembles for a
//! moment, then bursts up and fights above ground before it dives again.
//!
//! Under the sand it cannot be hurt ([`Invulnerable`]: shots pass over it)
//! and does not bite (no [`ContactDamage`]): the mound is a warning, the
//! burst is the blow. A hero who keeps moving through the tremble is gone
//! when it comes up. The mound goes straight for the hero, under cacti,
//! rocks and water alike (its [`Body`] does not walk); come up in one, it
//! walks out (`world` lets a walker out of what it overlaps).

use bevy::prelude::*;
use emberbound_core::{
    Body, ContactDamage, Elite, Invulnerable, LairGuard, Monster, SpriteAnim, SpriteId, SpriteLibrary,
    Tuning, Velocity,
};
use emberbound_domain::bestiary::Behavior;
use emberbound_domain::math;

use super::Brain;
use super::steering::Detour;
use crate::hero::HeroPos;
use crate::route::Trail;

// How close under the hero the mound stops and trembles
// (`strike_distance`) and the longest it stays under (`max_under`: a hero
// it cannot catch sees it come up wherever it is then, after the usual
// tremble, so it can always be fought) are data: `ai.burrow` in
// `assets/data/bestiary.ron`. Within `ai.steering.arrive_distance` the
// surfaced wurm stops pushing, like a chaser.

/// Its shield under the sand outlasts any dive by this many seconds; it is
/// taken off on the burst.
const UNDER_SHIELD_SLACK: f32 = 30.0;
/// Tremble of the mound before the burst.
const TREMBLE: f32 = 0.12;
const TREMBLE_RATE: f32 = 50.0;

/// Where a wurm is in its cycle, and its bite while it is under.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(super) struct Burrowing {
    phase: Phase,
    /// Its touch, put away while it is under the sand.
    bite: Option<ContactDamage>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    /// Above ground and fighting for `left` more seconds.
    Surfaced { left: f32 },
    /// A mound under the sand, closing in; it comes up anyway after `left`.
    Under { left: f32 },
    /// Still under, trembling: bursts up in `left` seconds.
    Windup { left: f32 },
}

impl Burrowing {
    /// A wurm dives on its first step: it arrives as a mound.
    pub fn new() -> Self {
        Self { phase: Phase::Surfaced { left: 0.0 }, bite: None }
    }

    /// Whether it is under the sand.
    #[cfg(test)]
    pub fn under(&self) -> bool {
        !matches!(self.phase, Phase::Surfaced { .. })
    }
}

type Wurm<'a> = (
    Entity,
    &'a mut Transform,
    &'a Brain,
    &'a mut Body,
    &'a mut Detour,
    &'a mut Burrowing,
    &'a mut Velocity,
    Option<&'a ContactDamage>,
    Option<&'a mut Sprite>,
    Option<&'a mut SpriteAnim>,
    Option<&'a Elite>,
    Option<&'a LairGuard>,
);

pub(super) fn burrow(
    time: Res<Time>,
    hero: HeroPos,
    trail: Res<Trail>,
    sprites: Res<SpriteLibrary>,
    tuning: Res<Tuning>,
    mut wurms: Query<Wurm, With<Monster>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let hero_pos = hero.translation.truncate();
    let (ai, steering) = (&tuning.bestiary.ai.burrow, &tuning.bestiary.ai.steering);
    for (
        entity,
        mut transform,
        brain,
        mut body,
        mut detour,
        mut burrowing,
        mut velocity,
        contact,
        sprite,
        anim,
        elite,
        guard,
    ) in &mut wurms
    {
        let Behavior::Burrow { burrow_speed, windup, surface_time } = brain.behavior else { continue };
        let position = transform.translation.truncate();
        let distance = position.distance(hero_pos);
        let mut tremble = 0.0;
        // The sheet to show, when it changes.
        let mut show = None;

        burrowing.phase = match burrowing.phase {
            Phase::Surfaced { left } if left <= 0.0 => {
                // Dive: shielded, harmless, a mound.
                burrowing.bite = contact.copied();
                commands
                    .entity(entity)
                    .remove::<ContactDamage>()
                    .insert(Invulnerable::seconds(ai.max_under + UNDER_SHIELD_SLACK));
                show = Some(SpriteId::SandMound);
                body.walks = false;
                detour.rest();
                velocity.0 = Vec2::ZERO;
                Phase::Under { left: ai.max_under }
            }
            Phase::Surfaced { left } => {
                let desired = if distance > steering.arrive_distance {
                    trail.heading(position, hero_pos)
                } else {
                    Vec2::ZERO
                };
                velocity.0 = detour.steer(position, desired, brain.speed * dt, dt, steering) * brain.speed;
                Phase::Surfaced { left: left - dt }
            }
            Phase::Under { left } if distance <= ai.strike_distance || left <= 0.0 => {
                velocity.0 = Vec2::ZERO;
                Phase::Windup { left: windup }
            }
            Phase::Under { left } => {
                velocity.0 = (hero_pos - position).normalize_or_zero() * burrow_speed;
                Phase::Under { left: left - dt }
            }
            Phase::Windup { left } if left <= dt => {
                // Burst: whatever stands on the mound is bitten.
                let bite = burrowing.bite.take().unwrap_or(ContactDamage::new(0.0));
                commands.entity(entity).remove::<Invulnerable>().insert(bite);
                show = Some(SpriteId::SandWurm);
                body.walks = true;
                velocity.0 = Vec2::ZERO;
                Phase::Surfaced { left: surface_time }
            }
            Phase::Windup { left } => {
                tremble = math::sin(left * TREMBLE_RATE) * TREMBLE;
                velocity.0 = Vec2::ZERO;
                Phase::Windup { left: left - dt }
            }
        };

        if let (Some(id), Some(mut sprite), Some(mut anim)) = (show, sprite, anim) {
            sprites.switch(&mut sprite, &mut anim, id);
        }
        // An elite or a giant keeps its size through the tremble.
        let size = super::drawn_size(elite, guard);
        let scale = Vec3::new(size * (1.0 + tremble), size * (1.0 - tremble * 0.5), 1.0);
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::{CorePlugin, GameRng, Player};
    use emberbound_domain::bestiary::{Bestiary, MonsterKind};

    use super::*;

    const DT: f32 = 0.05;

    fn behavior() -> Behavior {
        Bestiary::shipped().monster(MonsterKind::SandWurm, 1.0).behavior
    }

    fn app(hero_at: Vec2) -> (App, Entity, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<Trail>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(DT)))
            .add_systems(Update, burrow);
        let hero = app.world_mut().spawn((Player, Transform::from_translation(hero_at.extend(0.0)))).id();
        let mut rng = GameRng::new(7);
        let look = app.world().resource::<SpriteLibrary>().animated(SpriteId::SandWurm, 4.0);
        let wurm = app
            .world_mut()
            .spawn((
                Monster { kind: MonsterKind::SandWurm, xp_reward: 1 },
                Brain::new(behavior(), 28.0),
                Body { radius: 8.0, walks: true },
                Detour::new(&mut rng),
                Burrowing::new(),
                Velocity::default(),
                ContactDamage::new(14.0),
                look,
                Transform::default(),
            ))
            .id();
        // The first update only starts the clock.
        app.update();
        (app, hero, wurm)
    }

    fn state(app: &App, wurm: Entity) -> (bool, bool, bool, Vec2) {
        let world = app.world();
        let under = world.get::<Burrowing>(wurm).unwrap().under();
        assert_eq!(world.get::<Body>(wurm).unwrap().walks, !under, "it walks only above ground");
        (
            under,
            world.get::<Invulnerable>(wurm).is_some(),
            world.get::<ContactDamage>(wurm).is_some(),
            world.get::<Velocity>(wurm).unwrap().0,
        )
    }

    #[test]
    fn a_wurm_dives_tracks_the_hero_and_bursts_up_beneath_them() {
        let Behavior::Burrow { burrow_speed, windup, surface_time } = behavior() else {
            panic!("the wurm burrows")
        };
        let (mut app, hero, wurm) = app(Vec2::new(100.0, 0.0));
        app.update();
        let (under, shielded, bites, _) = state(&app, wurm);
        assert!(under && shielded && !bites, "it arrives as a mound that cannot be hurt and does not bite");
        app.update();
        let velocity = state(&app, wurm).3;
        assert_eq!(velocity, Vec2::new(burrow_speed, 0.0), "the mound comes straight on");

        // Right under the hero: it stops and trembles, still under.
        app.world_mut().get_mut::<Transform>(hero).unwrap().translation = Vec3::ZERO;
        app.update();
        let (under, shielded, bites, velocity) = state(&app, wurm);
        assert!(under && shielded && !bites && velocity == Vec2::ZERO, "the tremble before the burst");
        let up_after = steps_until(&mut app, wurm, false);
        assert!(up_after.abs_diff((windup / DT).round() as usize) <= 1, "bursts after its tremble");
        let (_, shielded, bites, _) = state(&app, wurm);
        assert!(!shielded && bites, "up, it can be hurt and bites");
        assert_eq!(app.world().get::<ContactDamage>(wurm), Some(&ContactDamage::new(14.0)), "its own bite");

        // It fights above ground, then dives again.
        let down_after = steps_until(&mut app, wurm, true);
        assert!(down_after.abs_diff((surface_time / DT).round() as usize) <= 2, "dives after its time up");
        let (_, shielded, bites, _) = state(&app, wurm);
        assert!(shielded && !bites, "under again");
    }

    /// Steps until the wurm is (`under`) or is not under the sand; how many.
    fn steps_until(app: &mut App, wurm: Entity, under: bool) -> usize {
        (1..=1000)
            .find(|_| {
                app.update();
                state(app, wurm).0 == under
            })
            .expect("it changes in time")
    }

    #[test]
    fn a_wurm_that_cannot_catch_the_hero_comes_up_anyway() {
        let Behavior::Burrow { windup, .. } = behavior() else { panic!("the wurm burrows") };
        let max_under = Bestiary::shipped().ai.burrow.max_under;
        let (mut app, _, wurm) = app(Vec2::new(10_000.0, 0.0));
        let up_after = steps_until(&mut app, wurm, false);
        assert!(
            up_after.abs_diff(((max_under + windup) / DT).round() as usize) <= 2,
            "up after its longest dive"
        );
    }
}
