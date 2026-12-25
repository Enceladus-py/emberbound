//! Foes knocked into things (#556): a monster still flying from a blow that
//! meets a tree, a rock, a ruin, water or another foe is hurt and dazed, and
//! so is the foe it meets. The numbers are the progression's `crash`.

use bevy::prelude::*;
use emberbound_core::{
    Body, Crashed, DamageRequest, Dazed, Health, HeroState, Invulnerable, Knockback, Monster, Team, Terrain,
    Tuning,
};
use emberbound_domain::combat::AttackProfile;

type Foe = (
    Entity,
    &'static Transform,
    &'static Body,
    &'static Team,
    &'static Health,
    Option<&'static Knockback>,
    Has<Monster>,
);

/// Sees which monsters crashed as they moved in this step, just before the
/// step's blows are resolved.
pub fn collide(
    terrain: Res<Terrain>,
    tuning: Res<Tuning>,
    hero: Res<HeroState>,
    // One that is dazed already is let be, and so is one that can't be hurt.
    foes: Query<Foe, (Without<Dazed>, Without<Invulnerable>)>,
    mut commands: Commands,
    mut damage: MessageWriter<DamageRequest>,
    mut crashed: MessageWriter<Crashed>,
) {
    let rules = &tuning.progression.crash;
    let thrown = |knockback: Option<&Knockback>| knockback.is_some_and(|k| k.0.length() >= rules.speed);
    if !foes.iter().any(|(.., knockback, monster)| monster && thrown(knockback)) {
        return;
    }
    // In order of place, not of the query, which presentation can change (#396).
    let mut standing: Vec<_> = foes
        .iter()
        .filter(|(_, _, _, team, health, ..)| **team == Team::Horde && !health.is_dead())
        .map(|(entity, at, body, _, _, knockback, monster)| {
            (entity, at.translation.truncate(), body, knockback, monster)
        })
        .collect();
    standing.sort_by(|(_, a, ..), (_, b, ..)| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));

    let attack = AttackProfile::flat(hero.stats.attack.damage * rules.damage, 0.0);
    let mut hurt: Vec<Entity> = Vec::new();
    for &(entity, at, body, knockback, monster) in &standing {
        let Some(heading) = knockback.filter(|_| monster && thrown(knockback)).map(|k| k.0.normalize())
        else {
            continue;
        };
        if hurt.contains(&entity) {
            continue;
        }
        let ahead = at + heading * rules.reach;
        let met = standing
            .iter()
            .filter(|(other, place, wide, ..)| {
                *other != entity
                    && !hurt.contains(other)
                    && (*place - at).dot(heading) > 0.0
                    && place.distance(at) < wide.radius + body.radius + rules.reach
            })
            .min_by(|a, b| a.1.distance_squared(at).total_cmp(&b.1.distance_squared(at)));
        let blocked = body.walks && !terrain.tiles().is_walkable_at(ahead.x, ahead.y, body.radius);
        if met.is_none() && !blocked {
            continue;
        }
        let struck =
            [Some((entity, at, true)), met.map(|&(other, place, _, _, dazes)| (other, place, dazes))];
        for (target, origin, dazes) in struck.into_iter().flatten() {
            hurt.push(target);
            // From where it stands: no shield turns it, and it is thrown no further.
            damage.write(DamageRequest { target, attack, origin });
            // A boss shrugs it off.
            if dazes {
                commands.entity(target).try_insert(Dazed { remaining: rules.daze });
            }
        }
        crashed.write(Crashed { position: at + heading * body.radius });
    }
}

/// Counts the daze down.
pub fn come_round(time: Res<Time>, mut dazed: Query<(Entity, &mut Dazed)>, mut commands: Commands) {
    for (entity, mut daze) in &mut dazed {
        daze.remaining -= time.delta_secs();
        if daze.remaining <= 0.0 {
            commands.entity(entity).try_remove::<Dazed>();
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::state::app::StatesPlugin;
    use emberbound_core::{Armor, CorePlugin};
    use emberbound_domain::bestiary::MonsterKind;
    use emberbound_domain::world::WorldMap;

    use super::*;

    const RADIUS: f32 = 5.0;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin);
        app
    }

    fn foe(app: &mut App, at: Vec2, thrown: Vec2) -> Entity {
        let body = Body { radius: RADIUS, walks: true };
        let monster = Monster { kind: MonsterKind::Slime, xp_reward: 1 };
        let place = Transform::from_translation(at.extend(0.0));
        let parts = (monster, place, body, Team::Horde, Health::full(100.0), Armor(0.0), Knockback(thrown));
        app.world_mut().spawn(parts).id()
    }

    /// Who is hurt in a step, and how many crashes are told of.
    fn step(app: &mut App) -> (Vec<Entity>, usize) {
        app.world_mut().run_system_once(collide).unwrap();
        let hurt =
            app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().map(|r| r.target).collect();
        (hurt, app.world_mut().resource_mut::<Messages<Crashed>>().drain().count())
    }

    fn start(app: &App) -> Vec2 {
        app.world().resource::<Terrain>().tiles().spawn_point().into()
    }

    #[test]
    fn a_thrown_foe_hurts_and_dazes_itself_and_the_one_it_meets_once() {
        let mut app = app();
        let at = start(&app);
        let thrown = foe(&mut app, at, Vec2::X * 150.0);
        let met = foe(&mut app, at + Vec2::X * 11.0, Vec2::ZERO);
        let behind = foe(&mut app, at - Vec2::X * 8.0, Vec2::ZERO);
        assert_eq!(step(&mut app), (vec![thrown, met], 1));
        assert!(app.world().get::<Dazed>(met).is_some() && app.world().get::<Dazed>(behind).is_none());
        assert_eq!(step(&mut app), (vec![], 0), "dazed: not again");
    }

    #[test]
    fn a_soft_shove_or_open_ground_hurts_nobody() {
        let mut app = app();
        let at = start(&app);
        let speed = app.world().resource::<Tuning>().progression.crash.speed;
        foe(&mut app, at, Vec2::X * (speed - 1.0));
        foe(&mut app, at + Vec2::X * 9.0, Vec2::ZERO);
        foe(&mut app, at + Vec2::Y * 40.0, Vec2::Y * speed * 2.0);
        assert_eq!(step(&mut app), (vec![], 0));
    }

    #[test]
    fn what_stands_in_the_way_of_a_thrown_foe_hurts_it() {
        let mut app = app();
        let (from, heading) = {
            let tiles = app.world().resource::<Terrain>().tiles();
            let open = |at: Vec2| tiles.is_walkable_at(at.x, at.y, RADIUS);
            let (sx, sy) = WorldMap::tile_coords(start(&app).x, start(&app).y);
            (-14..14)
                .flat_map(|x| (-14..14).map(move |y| Vec2::from(WorldMap::tile_center(sx + x, sy + y))))
                .find_map(|at| {
                    let edge = (0..16).map(|step| at + Vec2::X * step as f32).find(|&next| !open(next))?;
                    open(at).then_some((edge - Vec2::X, Vec2::X))
                })
                .expect("something stands near the start")
        };
        let thrown = foe(&mut app, from, heading * 150.0);
        assert_eq!(step(&mut app), (vec![thrown], 1));
        app.world_mut().entity_mut(thrown).remove::<Dazed>().insert(Knockback(-heading * 150.0));
        assert_eq!(step(&mut app).1, 0, "thrown away from it");
    }
}
