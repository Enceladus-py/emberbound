//! Run variety: the Ember Halo. Embers circle the hero and burn every
//! monster of the horde they touch, each at most once in a while. Where the
//! embers stand is reckoned from the halo's angle in the gameplay step
//! ([`whirl`]); their sprites only show it, hung and moved outside the step
//! ([`show`]), so the step spawns nothing for them.

use bevy::prelude::*;
use emberbound_core::{
    Body, DamageRequest, GameState, Health, HeroState, Player, SpriteId, SpriteLibrary, Team, Tuning, layer,
};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::powers::KutPowers;

const EMBER_FPS: f32 = 10.0;

/// The halo's turn, and who its embers burned lately.
#[derive(Resource, Default, Debug)]
pub struct Halo {
    /// Where the first ember stands, in radians from the hero's right.
    angle: f32,
    /// Each enemy burned lately, with the seconds until it can be again.
    struck: Vec<(Entity, f32)>,
}

pub fn reset(mut halo: ResMut<Halo>) {
    *halo = Halo::default();
}

/// The sprite of one ember of the halo, by its place in the ring.
#[derive(Component, Debug)]
pub struct HaloEmber(u32);

/// Where the `index`-th of `count` embers stands on a circle of `radius`
/// round `origin`.
fn ember_at(origin: Vec2, radius: f32, angle: f32, index: u32, count: u32) -> Vec2 {
    let spacing = std::f32::consts::TAU / count.max(1) as f32;
    origin + Vec2::from_angle(angle + index as f32 * spacing) * radius
}

/// Turns the halo and burns what its embers touch.
pub fn whirl(
    time: Res<Time>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    mut halo: ResMut<Halo>,
    hero: Single<(&Transform, &Health), With<Player>>,
    targets: Query<(Entity, &Transform, &Team, &Health, &Body), Without<Player>>,
    mut damage: MessageWriter<DamageRequest>,
) {
    let dt = time.delta_secs();
    let stats = &hero_state.stats;
    let shape = &tuning.boons.powers;
    let count = stats.halo_embers;
    let (hero_transform, health) = *hero;
    let origin = hero_transform.translation.truncate();
    halo.angle = (halo.angle + shape.halo_turn * dt).rem_euclid(std::f32::consts::TAU);
    halo.struck.retain_mut(|(_, wait)| {
        *wait -= dt;
        *wait > 0.0
    });
    if count == 0 || stats.halo_damage <= 0.0 || health.is_dead() {
        return;
    }
    let attack = AttackProfile::flat(stats.halo_damage, shape.halo_knockback);
    for index in 0..count {
        let ember = ember_at(origin, shape.halo_radius, halo.angle, index, count);
        for (target, at, team, target_health, body) in &targets {
            if *team != Team::Horde || target_health.is_dead() {
                continue;
            }
            if at.translation.truncate().distance(ember) > shape.halo_touch + body.radius {
                continue;
            }
            if halo.struck.iter().any(|(struck, _)| *struck == target) {
                continue;
            }
            // Thrown outward, away from the hero.
            damage.write(DamageRequest { target, attack, origin });
            halo.struck.push((target, shape.halo_rehit));
        }
    }
}

/// Hangs as many ember sprites as the kut asks for round the hero as drawn,
/// takes down any beyond, and turns them on part of the way into the
/// latest step, so they circle smoothly.
pub fn show(
    fixed: Res<Time<Fixed>>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    halo: Res<Halo>,
    library: Res<SpriteLibrary>,
    hero: Single<&Transform, (With<Player>, Without<HaloEmber>)>,
    mut embers: Query<(Entity, &HaloEmber, &mut Transform), Without<Player>>,
    mut commands: Commands,
) {
    let count = hero_state.stats.halo_embers;
    let origin = hero.translation.truncate();
    let KutPowers { halo_radius, halo_turn, .. } = tuning.boons.powers;
    let angle = halo.angle + halo_turn * fixed.overstep().as_secs_f32();
    let mut hung = vec![false; count as usize];
    for (entity, ember, mut transform) in &mut embers {
        let Some(slot) = hung.get_mut(ember.0 as usize).filter(|slot| !**slot) else {
            commands.entity(entity).try_despawn();
            continue;
        };
        *slot = true;
        let at = ember_at(origin, halo_radius, angle, ember.0, count);
        transform.translation = at.extend(transform.translation.z);
    }
    for index in (0..count).filter(|index| !hung[*index as usize]) {
        let at = ember_at(origin, halo_radius, angle, index, count);
        commands.spawn((
            HaloEmber(index),
            library.animated(SpriteId::FireOrb, EMBER_FPS),
            Transform::from_translation(at.extend(layer::PROJECTILE)),
            DespawnOnExit(GameState::InRun),
        ));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;

    use super::*;

    const BODY: Body = Body { radius: 5.0, walks: true };

    fn app(embers: u32, damage: f32) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<Halo>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(20)))
            .add_systems(Update, (whirl, show).chain());
        let mut hero_state = app.world_mut().resource_mut::<HeroState>();
        hero_state.stats.halo_embers = embers;
        hero_state.stats.halo_damage = damage;
        app.world_mut().spawn((Player, Transform::default(), Health::full(100.0)));
        app.update();
        app
    }

    fn shape() -> KutPowers {
        Tuning::default().boons.powers
    }

    fn embers(app: &mut App) -> usize {
        let world = app.world_mut();
        world.query::<&HaloEmber>().iter(world).count()
    }

    fn burned(app: &mut App) -> Vec<Entity> {
        let mut burned = app.world_mut().resource_mut::<Messages<DamageRequest>>();
        burned.drain().map(|request| request.target).collect()
    }

    #[test]
    fn the_embers_hang_as_the_kut_asks() {
        let mut app = app(2, 5.0);
        app.update();
        assert_eq!(embers(&mut app), 2);
        app.world_mut().resource_mut::<HeroState>().stats.halo_embers = 4;
        app.update();
        assert_eq!(embers(&mut app), 4);
        app.world_mut().resource_mut::<HeroState>().stats.halo_embers = 0;
        app.update();
        assert_eq!(embers(&mut app), 0);
    }

    #[test]
    fn the_embers_burn_the_horde_round_the_hero_once_in_a_while() {
        let mut app = app(2, 5.0);
        let ring = |angle: f32| Vec2::from_angle(angle) * shape().halo_radius;
        let mut spawn = |team: Team, at: Vec2| {
            let transform = Transform::from_translation(at.extend(0.0));
            app.world_mut().spawn((team, BODY, transform, Health::full(50.0))).id()
        };
        let near = spawn(Team::Horde, ring(1.0));
        let friend = spawn(Team::Hero, ring(2.0));
        let far = spawn(Team::Horde, Vec2::X * 200.0);
        let mut hits = Vec::new();
        // About two turns of the halo.
        for _ in 0..200 {
            app.update();
            hits.extend(burned(&mut app));
        }
        assert!(hits.iter().all(|hit| *hit == near), "only the horde within reach: {hits:?}");
        assert!(!hits.contains(&friend) && !hits.contains(&far));
        // Two embers pass it about four times in two turns, but never more
        // often than it can be burned again.
        let most = (200.0 * 0.02 / shape().halo_rehit).ceil() as usize;
        assert!((2..=most).contains(&hits.len()), "{} hits", hits.len());
    }

    #[test]
    fn no_burn_without_the_kut() {
        let mut app = app(0, 0.0);
        let at = Transform::from_translation((Vec2::X * shape().halo_radius).extend(0.0));
        app.world_mut().spawn((Team::Horde, BODY, at, Health::full(50.0)));
        for _ in 0..100 {
            app.update();
        }
        assert!(burned(&mut app).is_empty());
        assert_eq!(embers(&mut app), 0);
    }
}
