//! The ice a frost slime leaves behind (its `ice_trail`): every so often a
//! patch freezes where it stands, and the hero who walks onto a patch is
//! chilled ([`Chilled`]: `world` slows their walk, `combat` thaws it) for
//! as long as they stay on it, and a moment after.

use bevy::prelude::*;
use emberbound_core::{Body, Chilled, GameState, Monster, Player, SpriteId, SpriteLibrary, Tuning, layer};
use emberbound_domain::bestiary::IceTrail;

const PATCH_FPS: f32 = 2.0;
/// Ice lies on the ground, under everything standing on it.
const PATCH_Z: f32 = layer::SHADOW + 0.3;
// The seconds the chill lingers once the hero steps off the ice are data:
// `ai.ground.ice_linger` in `assets/data/bestiary.ron`.
/// Alpha steps of the fade-out over the last third of a patch's life (few
/// steps keep the `Sprite` unchanged on most frames).
const FADE_STEPS: f32 = 6.0;

/// A monster that leaves ice behind, and when it next does.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Frosty {
    trail: IceTrail,
    next_in: f32,
}

impl Frosty {
    /// The first patch comes one interval after the monster arrives.
    pub fn new(trail: IceTrail) -> Self {
        Self { trail, next_in: trail.every }
    }
}

/// One patch of ice on the ground.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct IcePatch {
    radius: f32,
    slow: f32,
    /// Seconds the patch lasts, and how many are left.
    seconds: f32,
    left: f32,
}

type Hero<'w, 's> =
    Single<'w, 's, (Entity, &'static Transform, &'static Body, Option<&'static mut Chilled>), With<Player>>;

/// Freezes new patches under frost slimes, chills the hero standing on any
/// patch (by the strongest one; patches that overlap don't add up), and
/// ages the patches, fading each over its last third and removing it once
/// it has melted.
pub(super) fn freeze(
    time: Res<Time>,
    sprites: Res<SpriteLibrary>,
    tuning: Res<Tuning>,
    mut hero: Hero,
    mut slimes: Query<(&Transform, &mut Frosty), (With<Monster>, Without<Player>)>,
    mut patches: Query<
        (Entity, &Transform, &mut IcePatch, Option<&mut Sprite>),
        (Without<Monster>, Without<Player>),
    >,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (transform, mut frosty) in &mut slimes {
        frosty.next_in -= dt;
        if frosty.next_in > 0.0 {
            continue;
        }
        frosty.next_in += frosty.trail.every;
        let at = transform.translation.truncate();
        let IceTrail { radius, seconds, slow, .. } = frosty.trail;
        let scale = 2.0 * radius / sprites.size(SpriteId::IcePatch).x;
        commands.spawn((
            sprites.animated(SpriteId::IcePatch, PATCH_FPS),
            Transform::from_translation(at.extend(PATCH_Z)).with_scale(Vec3::new(scale, scale, 1.0)),
            IcePatch { radius, slow, seconds, left: seconds },
            DespawnOnExit(GameState::InRun),
        ));
    }

    let linger = tuning.bestiary.ai.ground.ice_linger;
    let (hero_entity, hero_at, body, chilled) = &mut *hero;
    let feet = hero_at.translation.truncate();
    let slow = patches
        .iter()
        .filter(|(_, at, patch, _)| at.translation.truncate().distance(feet) <= patch.radius + body.radius)
        .map(|(_, _, patch, _)| patch.slow)
        .fold(0.0_f32, f32::max);
    if slow > 0.0 {
        match chilled {
            // A stronger or longer chill (a frost breath's) is kept.
            Some(chill) => {
                let (slow, remaining) = (chill.slow.max(slow), chill.remaining.max(linger));
                if (chill.slow, chill.remaining) != (slow, remaining) {
                    **chill = Chilled { slow, remaining };
                }
            }
            None => {
                commands.entity(*hero_entity).insert(Chilled { slow, remaining: linger });
            }
        }
    }

    for (entity, _, mut patch, sprite) in &mut patches {
        patch.left -= dt;
        if patch.left <= 0.0 {
            commands.entity(entity).try_despawn();
            continue;
        }
        let share = patch.left / patch.seconds;
        let alpha = ((share * 3.0).min(1.0) * FADE_STEPS).ceil() / FADE_STEPS;
        if let Some(mut sprite) = sprite
            && sprite.color.alpha() != alpha
        {
            sprite.color.set_alpha(alpha);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;
    use emberbound_domain::bestiary::{Bestiary, MonsterKind};

    use super::*;

    const DT: f32 = 0.1;
    /// The shipped linger.
    const LINGER: f32 = 0.25;

    #[test]
    fn the_tests_play_the_shipped_linger() {
        assert_eq!(Bestiary::shipped().ai.ground.ice_linger, LINGER);
    }

    fn trail() -> IceTrail {
        Bestiary::shipped().monster(MonsterKind::FrostSlime, 1.0).ice_trail.expect("frost slimes leave ice")
    }

    fn app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(DT)))
            .add_systems(Update, freeze);
        let hero = app
            .world_mut()
            .spawn((Player, Body { radius: 5.0, walks: true }, Transform::from_xyz(500.0, 0.0, 0.0)))
            .id();
        // The first update only starts the clock.
        app.update();
        (app, hero)
    }

    fn slime(app: &mut App, at: Vec2) -> Entity {
        app.world_mut()
            .spawn((
                Monster { kind: MonsterKind::FrostSlime, xp_reward: 1 },
                Frosty::new(trail()),
                Transform::from_translation(at.extend(0.0)),
            ))
            .id()
    }

    fn patches(app: &mut App) -> Vec<Vec2> {
        let world = app.world_mut();
        world.query::<(&IcePatch, &Transform)>().iter(world).map(|(_, t)| t.translation.truncate()).collect()
    }

    fn chill(app: &App, hero: Entity) -> Option<Chilled> {
        app.world().get::<Chilled>(hero).copied()
    }

    fn put_hero(app: &mut App, hero: Entity, at: Vec2) {
        app.world_mut().get_mut::<Transform>(hero).unwrap().translation = at.extend(0.0);
    }

    #[test]
    fn a_frost_slime_leaves_a_patch_every_so_often_that_melts() {
        let (mut app, _) = app();
        let trail = trail();
        let slime = slime(&mut app, Vec2::ZERO);
        let steps_per_patch = (trail.every / DT).round() as usize;
        for _ in 0..steps_per_patch - 1 {
            app.update();
        }
        assert!(patches(&mut app).is_empty(), "none before its first interval");
        app.update();
        assert_eq!(patches(&mut app), [Vec2::ZERO]);
        // It moves on; the next patch freezes where it is then.
        app.world_mut().get_mut::<Transform>(slime).unwrap().translation = Vec3::new(30.0, 0.0, 0.0);
        for _ in 0..steps_per_patch {
            app.update();
        }
        assert_eq!(patches(&mut app).len(), 2);
        app.world_mut().despawn(slime);
        for _ in 0..(trail.seconds / DT).round() as usize + 1 {
            app.update();
        }
        assert!(patches(&mut app).is_empty(), "the ice melts after its seconds");
    }

    #[test]
    fn the_hero_on_the_ice_is_chilled_only_while_there() {
        let (mut app, hero) = app();
        let trail = trail();
        app.world_mut().spawn((
            Transform::default(),
            IcePatch { radius: trail.radius, slow: trail.slow, seconds: 10.0, left: 10.0 },
        ));
        app.update();
        assert_eq!(chill(&app, hero), None, "far from the ice");
        put_hero(&mut app, hero, Vec2::new(trail.radius + 4.0, 0.0));
        app.update();
        assert_eq!(chill(&app, hero), Some(Chilled { slow: trail.slow, remaining: LINGER }));
        // A stronger chill (a frost breath's) is not weakened by the ice.
        app.world_mut().get_mut::<Chilled>(hero).unwrap().slow = 0.9;
        app.update();
        assert_eq!(chill(&app, hero).unwrap().slow, 0.9);
        // Off the ice nothing refreshes it: `combat` lets it thaw.
        app.world_mut().get_mut::<Chilled>(hero).unwrap().remaining = 0.1;
        put_hero(&mut app, hero, Vec2::new(trail.radius + 20.0, 0.0));
        app.update();
        assert_eq!(chill(&app, hero).unwrap().remaining, 0.1);
    }
}
