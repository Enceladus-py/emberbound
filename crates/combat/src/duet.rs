//! The dragon duet (#557): the dragon friend's breath marks a foe, one at a
//! time, and the hero's own blow on it sets off a burst that hurts and throws
//! back everything around. The numbers are the progression's `duet`.

use bevy::prelude::*;
use emberbound_core::{DuetMark, DuetStruck, Health, HeroState, Invulnerable, Team, Tuning};
use emberbound_domain::combat::AttackProfile;

use crate::blows::{BlowLanded, FollowUps};

/// Written by `damage::resolve` when the dragon's breath hurt a foe that
/// still stands.
#[derive(Message, Debug, Clone, Copy)]
pub struct BreathLanded {
    pub target: Entity,
}

/// Seconds until the breath marks again.
#[derive(Resource, Debug, Default)]
pub struct Rest(f32);

pub fn reset(mut rest: ResMut<Rest>) {
    *rest = Rest::default();
}

/// Sets off the burst if the hero struck the marked foe in this step, then
/// lets the breath that landed in it mark the next.
pub fn play(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: Res<HeroState>,
    mut rest: ResMut<Rest>,
    mut blows: MessageReader<BlowLanded>,
    mut breaths: MessageReader<BreathLanded>,
    mut marked: Query<(Entity, &mut DuetMark)>,
    foes: Query<(Entity, &Transform, &Team, &Health), Without<Invulnerable>>,
    mut owed: ResMut<FollowUps>,
    mut struck: MessageWriter<DuetStruck>,
    mut commands: Commands,
) {
    let rules = &tuning.progression.duet;
    rest.0 -= time.delta_secs();
    let blows: Vec<BlowLanded> = blows.read().copied().collect();
    let breath = breaths.read().last().copied();
    let mut waiting = false;
    for (entity, mut mark) in &mut marked {
        mark.remaining -= time.delta_secs();
        let blow = blows.iter().find(|blow| blow.target == entity);
        if let Some(blow) = blow {
            rest.0 = rules.rest;
            let harm = (hero.stats.attack.damage + hero.stats.companion_damage) * rules.damage;
            let attack = AttackProfile::flat(harm, rules.knockback);
            for (foe, at, team, health) in &foes {
                let near = at.translation.truncate().distance(blow.position) <= rules.radius;
                if near && *team == Team::Horde && !health.is_dead() {
                    owed.owe(foe, attack, blow.position);
                }
            }
            struck.write(DuetStruck { position: blow.position });
        }
        if blow.is_some() || mark.remaining <= 0.0 {
            commands.entity(entity).try_remove::<DuetMark>();
        } else {
            waiting = true;
        }
    }
    if let Some(breath) = breath.filter(|_| !waiting && rest.0 <= 0.0) {
        commands.entity(breath.target).try_insert(DuetMark { remaining: rules.seconds });
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::{ActorKind, CorePlugin, DamageRequest};
    use emberbound_domain::bestiary::MonsterKind;

    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .init_resource::<Rest>()
            .init_resource::<FollowUps>()
            .add_message::<BlowLanded>()
            .add_message::<BreathLanded>()
            .add_systems(Update, (play, crate::blows::release).chain());
        app.update();
        app
    }

    fn foe(app: &mut App, x: f32) -> Entity {
        app.world_mut().spawn((Transform::from_xyz(x, 0.0, 0.0), Team::Horde, Health::full(50.0))).id()
    }

    fn breathe(app: &mut App, target: Entity) {
        app.world_mut().write_message(BreathLanded { target });
        app.update();
    }

    fn strike(app: &mut App, target: Entity) -> Vec<Entity> {
        app.world_mut().write_message(BlowLanded {
            target,
            victim: ActorKind::Monster(MonsterKind::Slime),
            amount: 5.0,
            critical: false,
            position: Vec2::ZERO,
            fatal: false,
        });
        app.update();
        app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().map(|r| r.target).collect()
    }

    fn marks(app: &mut App) -> Vec<Entity> {
        app.world_mut().query_filtered::<Entity, With<DuetMark>>().iter(app.world()).collect()
    }

    #[test]
    fn the_heros_blow_on_the_marked_foe_bursts_over_those_around_then_rests() {
        let mut app = app();
        let (near, far) = (foe(&mut app, 10.0), foe(&mut app, 200.0));
        let target = foe(&mut app, 0.0);
        assert!(strike(&mut app, target).is_empty(), "no mark, no burst");
        breathe(&mut app, target);
        assert_eq!(marks(&mut app), [target]);
        breathe(&mut app, near);
        assert_eq!(marks(&mut app), [target], "one at a time");
        assert!(strike(&mut app, far).is_empty(), "another foe");

        let mut hurt = strike(&mut app, target);
        hurt.sort();
        let mut around = vec![near, target];
        around.sort();
        assert_eq!(hurt, around);
        assert!(marks(&mut app).is_empty());
        breathe(&mut app, target);
        assert!(marks(&mut app).is_empty(), "it rests");
        for _ in 0..60 {
            app.update();
        }
        breathe(&mut app, target);
        assert_eq!(marks(&mut app), [target]);
    }

    #[test]
    fn a_mark_the_hero_leaves_alone_fades() {
        let mut app = app();
        let target = foe(&mut app, 0.0);
        breathe(&mut app, target);
        for _ in 0..25 {
            app.update();
        }
        assert!(marks(&mut app).is_empty());
        assert!(strike(&mut app, target).is_empty());
    }
}
