//! Wildfire: slain monsters may burst into a ring of fire bolts. How many
//! and how they fly is the progression's `wildfire`.

use bevy::prelude::*;
use emberbound_core::{
    ActorDied, ActorKind, GameRng, HeroState, ShotFlight, SpawnProjectile, SpriteId, Team, Tuning,
};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::ports::RandomSource;

pub fn burst_corpses(
    mut deaths: MessageReader<ActorDied>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    mut rng: ResMut<GameRng>,
    mut shots: MessageWriter<SpawnProjectile>,
) {
    let stats = &hero_state.stats;
    let wildfire = &tuning.progression.wildfire;
    for death in deaths.read() {
        // A monster a summoner raised gives nothing, a burst included, and
        // makes no draw.
        if !matches!(death.kind, ActorKind::Monster(_))
            || death.raised
            || !rng.chance(stats.corpse_burst_chance)
        {
            continue;
        }
        // A random twist so bursts do not all fire along the same lines.
        let twist = rng.range(0.0, std::f32::consts::TAU);
        let attack = AttackProfile::flat(stats.companion_damage, wildfire.knockback);
        for bolt in 0..wildfire.bolts {
            let direction =
                Vec2::from_angle(twist + bolt as f32 * std::f32::consts::TAU / wildfire.bolts as f32);
            shots.write(SpawnProjectile {
                team: Team::Hero,
                sprite: SpriteId::Firebolt,
                position: death.position,
                velocity: direction * wildfire.speed,
                attack,
                radius: wildfire.radius,
                lifetime: wildfire.lifetime,
                pierce: 0,
                flight: ShotFlight::Straight,
                chill: None,
                curse: None,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::bestiary::{BossKind, MonsterKind};

    use super::*;

    const AT: Vec2 = Vec2::new(120.0, -40.0);

    fn app(chance: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<ActorDied>()
            .add_message::<SpawnProjectile>()
            .init_resource::<HeroState>()
            .init_resource::<Tuning>()
            .insert_resource(GameRng::new(11))
            .add_systems(Update, burst_corpses);
        app.world_mut().resource_mut::<HeroState>().stats.corpse_burst_chance = chance;
        app
    }

    fn die(app: &mut App, kind: ActorKind) -> Vec<SpawnProjectile> {
        let entity = app.world_mut().spawn_empty().id();
        app.world_mut().write_message(ActorDied { entity, kind, position: AT, raised: false });
        app.update();
        app.world_mut().resource_mut::<Messages<SpawnProjectile>>().drain().collect()
    }

    #[test]
    fn a_slain_monster_bursts_into_an_even_ring_of_hero_bolts() {
        let mut app = app(1.0);
        let bolts = die(&mut app, ActorKind::Monster(MonsterKind::Goblin));
        let wildfire = app.world().resource::<Tuning>().progression.wildfire;
        assert_eq!(bolts.len(), wildfire.bolts as usize);
        for bolt in &bolts {
            assert_eq!(bolt.team, Team::Hero);
            assert_eq!(bolt.position, AT);
            assert!((bolt.velocity.length() - wildfire.speed).abs() < 1e-3);
        }
        let mut angles: Vec<f32> = bolts.iter().map(|bolt| bolt.velocity.to_angle()).collect();
        angles.sort_by(f32::total_cmp);
        let gap = std::f32::consts::TAU / wildfire.bolts as f32;
        for pair in angles.windows(2) {
            assert!((pair[1] - pair[0] - gap).abs() < 1e-3, "uneven gap in {angles:?}");
        }
    }

    #[test]
    fn the_burst_follows_the_tuning() {
        let mut app = app(1.0);
        app.world_mut().resource_mut::<Tuning>().progression.wildfire.bolts = 3;
        app.world_mut().resource_mut::<Tuning>().progression.wildfire.lifetime = 1.5;
        let bolts = die(&mut app, ActorKind::Monster(MonsterKind::Goblin));
        assert_eq!(bolts.len(), 3);
        assert!(bolts.iter().all(|bolt| bolt.lifetime == 1.5));
    }

    #[test]
    fn heroes_and_dragons_never_burst() {
        let mut app = app(1.0);
        assert!(die(&mut app, ActorKind::Hero).is_empty());
        assert!(die(&mut app, ActorKind::Dragon(BossKind::AshenTyrant)).is_empty());
    }

    #[test]
    fn no_burst_without_the_boon() {
        let mut app = app(0.0);
        for _ in 0..20 {
            assert!(die(&mut app, ActorKind::Monster(MonsterKind::Slime)).is_empty());
        }
    }
}
