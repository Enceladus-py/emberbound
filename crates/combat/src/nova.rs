//! The Emberseer's Flame Nova: where the hero stands (`world` keeps them in
//! place instead of dashing), a ring of fire bursts out and throws back
//! everything close, burning it for part of a blow of the hero's weapon.

use bevy::prelude::*;
use emberbound_core::{
    Body, DamageRequest, GameState, Health, HeroState, Player, SignatureUsed, SpriteId, SpriteLibrary, Team,
    Tuning, layer,
};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::roster::Signature;

/// Frames per second of the ring's burst.
const RING_FPS: f32 = 16.0;

pub fn blast(
    mut used: MessageReader<SignatureUsed>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    hero: Single<&Health, With<Player>>,
    targets: Query<(Entity, &Transform, &Team, &Health, &Body)>,
    mut commands: Commands,
    mut damage: MessageWriter<DamageRequest>,
) {
    for used in used.read() {
        if used.signature != Signature::FlameNova || hero.is_dead() {
            continue;
        }
        // How far the ring reaches, the share of a blow's damage it deals and
        // how hard it throws back.
        let nova = tuning.roster.flame_nova();
        let blow = hero_state.stats.sword_attack(hero.fraction());
        let attack = AttackProfile { damage: blow.damage * nova.damage, knockback: nova.knockback, ..blow };
        let origin = used.origin;
        let scale = 2.0 * nova.radius / library.size(SpriteId::FlameNova).x;
        commands.spawn((
            library.one_shot(SpriteId::FlameNova, RING_FPS),
            Transform::from_translation(origin.extend(layer::FX)).with_scale(Vec3::new(scale, scale, 1.0)),
            DespawnOnExit(GameState::InRun),
        ));
        for (target, transform, team, health, body) in &targets {
            let close = transform.translation.truncate().distance(origin) <= nova.radius + body.radius;
            if *team == Team::Horde && !health.is_dead() && close {
                damage.write(DamageRequest { target, attack, origin });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::{CorePlugin, Tuning};
    use emberbound_domain::profile::HeroId;
    use emberbound_domain::roster::{Roster, WeaponId};

    use super::*;

    const BODY: Body = Body { radius: 5.0, walks: true };

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_systems(Update, blast);
        let tuning = app.world().resource::<Tuning>().clone();
        *app.world_mut().resource_mut::<HeroState>() =
            HeroState::new(&tuning, HeroId::Emberseer, WeaponId::EmberStaff);
        app.world_mut().spawn((Player, Team::Hero, Health::full(70.0), BODY, Transform::default()));
        app
    }

    fn spawn(app: &mut App, team: Team, at: Vec2) -> Entity {
        let transform = Transform::from_translation(at.extend(0.0));
        app.world_mut().spawn((team, Health::full(50.0), BODY, transform)).id()
    }

    fn cast(app: &mut App, signature: Signature) -> Vec<DamageRequest> {
        let origin = Vec2::ZERO;
        app.world_mut().write_message(SignatureUsed { signature, origin, aim: Vec2::X });
        app.update();
        app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect()
    }

    #[test]
    fn a_flame_nova_throws_back_every_enemy_close_by() {
        let mut app = app();
        let ahead = spawn(&mut app, Team::Horde, Vec2::new(20.0, 0.0));
        let behind = spawn(&mut app, Team::Horde, Vec2::new(-30.0, 20.0));
        let nova = Roster::shipped().flame_nova();
        // Its body just overlaps the ring's edge.
        let edge = spawn(&mut app, Team::Horde, Vec2::new(0.0, nova.radius + 4.0));
        spawn(&mut app, Team::Horde, Vec2::new(0.0, nova.radius + 6.0));
        let dead = spawn(&mut app, Team::Horde, Vec2::new(5.0, 5.0));
        app.world_mut().get_mut::<Health>(dead).unwrap().damage(1_000.0);

        let blows = cast(&mut app, Signature::FlameNova);
        let targets: Vec<Entity> = blows.iter().map(|blow| blow.target).collect();
        assert_eq!(targets, vec![ahead, behind, edge], "all around, never the hero, the far or the dead");
        let staff = Roster::shipped().weapons[&WeaponId::EmberStaff];
        for blow in &blows {
            assert_eq!(blow.origin, Vec2::ZERO, "pushed away from the hero");
            assert!((blow.attack.damage - staff.attack.damage * nova.damage).abs() < 1e-4);
            assert!(blow.attack.knockback > 3.0 * staff.attack.knockback, "a hard shove");
        }
    }

    #[test]
    fn other_signatures_burn_nothing() {
        let mut app = app();
        spawn(&mut app, Team::Horde, Vec2::new(10.0, 0.0));
        assert!(cast(&mut app, Signature::Dash).is_empty());
        assert!(cast(&mut app, Signature::VolleyRoll).is_empty());
    }
}
