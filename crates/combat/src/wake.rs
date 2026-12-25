//! Ember Wake: the hero's special move sets the ground alight. A move that
//! carries the hero (a dash, a step, a roll) leaves a trail of burning
//! patches behind it; one cast where they stand rings them with fire. How
//! the patches lie and burn is the progression's `ember_wake`.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::SpriteId;
use emberbound_core::{
    Body, DamageRequest, DashCooldown, GameState, Health, HeroState, Player, SpriteLibrary, Team, Tuning,
    layer,
};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::progression::EmberWake;

const PATCH_FPS: f32 = 9.0;
/// Alpha steps of the fade-out. Fading in steps, and touching the sprite
/// only when the step changes, keeps a patch's `Sprite` unchanged on most
/// frames. Bevy picks a new material for a sprite whenever its `Sprite`
/// changes, and on some phones (Galaxy S25, #47) a sprite whose material
/// changes every frame never shows up.
const FADE_STEPS: f32 = 6.0;
/// Burning patches lie on the ground, under everything standing on it.
const PATCH_Z: f32 = layer::SHADOW + 0.5;

/// The trail being laid by the current dash.
#[derive(Resource, Default)]
pub struct Trail {
    /// Seconds of laying left (0 = not dashing).
    remaining: f32,
    last_patch: Option<Vec2>,
    /// Dash cooldown seen last frame; a jump up means a dash started.
    last_cooldown: f32,
}

pub fn reset(mut trail: ResMut<Trail>) {
    *trail = Trail::default();
}

/// One burning patch.
#[derive(Component)]
pub struct FirePatch {
    damage: f32,
    /// Seconds it lasts in all (`life`'s duration), for its fade.
    lifetime: f32,
    life: Timer,
    burn: Timer,
}

/// Starts a trail when the hero dashes and drops patches along it, or,
/// for a hero whose special move keeps them in place, rings them with
/// patches at once.
pub fn lay_trail(
    time: Res<Time>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    hero: Single<(&Transform, &DashCooldown), With<Player>>,
    mut trail: ResMut<Trail>,
    mut commands: Commands,
) {
    let (transform, cooldown) = *hero;
    let dashed = cooldown.remaining > trail.last_cooldown + 0.05;
    trail.last_cooldown = cooldown.remaining;
    let damage = hero_state.stats.dash_trail_damage;
    if damage <= 0.0 {
        return;
    }
    let wake = &tuning.progression.ember_wake;
    // Patches sit at the hero's feet.
    let feet = transform.translation.truncate() - Vec2::Y * 4.0;
    if dashed && !hero_state.hero.signature().carries_the_hero() {
        trail.remaining = 0.0;
        for at in ring(feet, wake.ring_patches, wake.ring_radius) {
            spawn_patch(&mut commands, &library, at, damage, wake);
        }
        return;
    }
    if dashed {
        trail.remaining = wake.trail_seconds;
        trail.last_patch = None;
    }
    if trail.remaining <= 0.0 {
        return;
    }
    trail.remaining -= time.delta_secs();

    if trail.last_patch.is_some_and(|last| last.distance(feet) < wake.patch_spacing) {
        return;
    }
    trail.last_patch = Some(feet);
    spawn_patch(&mut commands, &library, feet, damage, wake);
}

/// Where the patches of a ring around `center` go: the center, then
/// `patches` evenly around it, `radius` away (close enough that the
/// patches' burns overlap into one circle of fire).
fn ring(center: Vec2, patches: u32, radius: f32) -> impl Iterator<Item = Vec2> {
    let around = (0..patches).map(move |i| {
        let angle = i as f32 / patches as f32 * std::f32::consts::TAU;
        center + Vec2::from_angle(angle) * radius
    });
    std::iter::once(center).chain(around)
}

fn spawn_patch(commands: &mut Commands, library: &SpriteLibrary, at: Vec2, damage: f32, wake: &EmberWake) {
    commands.spawn((
        library.animated(SpriteId::FirePatch, PATCH_FPS),
        // The flames rise from where they burn.
        Anchor::BOTTOM_CENTER,
        Transform::from_translation(at.extend(PATCH_Z)),
        FirePatch {
            damage,
            lifetime: wake.patch_seconds,
            life: Timer::from_seconds(wake.patch_seconds, TimerMode::Once),
            burn: Timer::from_seconds(wake.burn_interval, TimerMode::Repeating),
        },
        DespawnOnExit(GameState::InRun),
    ));
}

/// A patch's alpha with `left` of its life to go (1 = fresh, 0 = gone):
/// opaque for the first two thirds, then fading out in [`FADE_STEPS`].
fn fade_alpha(left: f32) -> f32 {
    ((left * 3.0).min(1.0) * FADE_STEPS).ceil() / FADE_STEPS
}

/// Patches burn whatever of the horde stands in them, then gutter out.
pub fn burn(
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut patches: Query<(Entity, &Transform, &mut FirePatch, &mut Sprite)>,
    horde: Query<(Entity, &Transform, &Team, &Body, &Health)>,
    mut commands: Commands,
    mut damage: MessageWriter<DamageRequest>,
) {
    let wake = &tuning.progression.ember_wake;
    for (entity, transform, mut patch, mut sprite) in &mut patches {
        if patch.life.tick(time.delta()).is_finished() {
            commands.entity(entity).try_despawn();
            continue;
        }
        // Fade over the last third of its life.
        let left = patch.life.remaining_secs() / patch.lifetime;
        let alpha = fade_alpha(left);
        if sprite.color.alpha() != alpha {
            sprite.color.set_alpha(alpha);
        }
        if !patch.burn.tick(time.delta()).just_finished() {
            continue;
        }
        let origin = transform.translation.truncate();
        for (target, victim, team, body, health) in &horde {
            if *team == Team::Horde
                && !health.is_dead()
                && victim.translation.truncate().distance(origin) <= wake.burn_radius + body.radius
            {
                damage.write(DamageRequest {
                    target,
                    attack: AttackProfile::flat(patch.damage, wake.burn_knockback),
                    origin,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::{CorePlugin, Monster};
    use emberbound_domain::bestiary::MonsterKind;

    use super::*;

    const FRAME: Duration = Duration::from_millis(20);
    const BODY: Body = Body { radius: 6.0, walks: true };

    /// The shipped Ember Wake, as the test app's tuning has it.
    fn wake() -> EmberWake {
        Tuning::default().progression.ember_wake
    }

    fn app(trail_damage: f32) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<Trail>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
            .add_systems(Update, (lay_trail, burn).chain());
        app.world_mut().resource_mut::<HeroState>().stats.dash_trail_damage = trail_damage;
        app
    }

    fn spawn_hero(app: &mut App) -> Entity {
        let cooldown = DashCooldown { remaining: 0.0, total: 1.0, hold: 0.0 };
        let hero = app.world_mut().spawn((Player, Transform::default(), cooldown, Team::Hero, BODY)).id();
        // The first update only starts the clock.
        app.update();
        hero
    }

    /// Moves the hero by `step` and lets the dash cooldown tick, for `frames` updates.
    fn run(app: &mut App, hero: Entity, step: Vec2, frames: usize) {
        for _ in 0..frames {
            let mut entity = app.world_mut().entity_mut(hero);
            entity.get_mut::<Transform>().unwrap().translation += step.extend(0.0);
            let mut cooldown = entity.get_mut::<DashCooldown>().unwrap();
            cooldown.remaining = (cooldown.remaining - FRAME.as_secs_f32()).max(0.0);
            app.update();
        }
    }

    fn dash(app: &mut App, hero: Entity) {
        app.world_mut().get_mut::<DashCooldown>(hero).unwrap().remaining = 1.0;
    }

    fn patches(app: &mut App) -> Vec<Vec2> {
        let world = app.world_mut();
        world
            .query_filtered::<&Transform, With<FirePatch>>()
            .iter(world)
            .map(|t| t.translation.truncate())
            .collect()
    }

    #[test]
    fn a_patch_fades_in_a_few_steps_over_the_last_third_of_its_life() {
        assert_eq!(fade_alpha(1.0), 1.0);
        assert_eq!(fade_alpha(0.34), 1.0);
        assert_eq!(fade_alpha(0.0), 0.0);
        let mut steps: Vec<f32> = (0..=1000).map(|i| fade_alpha(i as f32 / 1000.0)).collect();
        steps.dedup();
        assert_eq!(steps.len(), FADE_STEPS as usize + 1);
        assert!(steps.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn no_trail_without_the_boon() {
        let mut app = app(0.0);
        let hero = spawn_hero(&mut app);
        dash(&mut app, hero);
        run(&mut app, hero, Vec2::X * 5.0, 20);
        assert!(patches(&mut app).is_empty());
    }

    #[test]
    fn a_dash_lays_spaced_patches_for_a_short_while() {
        let wake = wake();
        let mut app = app(4.0);
        let hero = spawn_hero(&mut app);
        dash(&mut app, hero);
        // 4 units a frame for the whole trail, and well beyond it.
        let frames = (wake.trail_seconds / FRAME.as_secs_f32()).ceil() as usize + 1;
        run(&mut app, hero, Vec2::X * 4.0, frames);
        let mut laid = patches(&mut app);
        assert!(laid.len() >= 3, "{} patches", laid.len());
        laid.sort_by(|a, b| a.x.total_cmp(&b.x));
        for pair in laid.windows(2) {
            assert!(pair[0].distance(pair[1]) >= wake.patch_spacing, "{} and {} too close", pair[0], pair[1]);
        }
        let reach = frames as f32 * 4.0;
        assert!(laid.iter().all(|patch| patch.x <= reach), "patches only along the dash");

        let count = laid.len();
        run(&mut app, hero, Vec2::X * 4.0, 30);
        assert_eq!(patches(&mut app).len(), count, "the trail ends after {}s", wake.trail_seconds);
    }

    #[test]
    fn the_dash_the_step_and_the_roll_carry_the_hero() {
        use emberbound_domain::profile::HeroId;
        let moving: Vec<HeroId> =
            HeroId::ALL.iter().copied().filter(|hero| hero.signature().carries_the_hero()).collect();
        assert_eq!(moving, [HeroId::Warrior, HeroId::Duelist, HeroId::Ranger]);
        // The same moves share the dash's sound.
        for hero in HeroId::ALL {
            let signature = hero.signature();
            let whoosh = emberbound_core::GameCue::of(signature) == emberbound_core::GameCue::Dash;
            assert_eq!(whoosh, signature.carries_the_hero(), "{signature:?}");
        }
    }

    #[test]
    fn a_move_cast_in_place_rings_the_hero_with_fire_once() {
        use emberbound_domain::profile::HeroId;
        let ring = wake().ring_patches as usize;
        for hero_id in [HeroId::Emberseer, HeroId::Bastion, HeroId::Wyrmcaller] {
            let mut app = app(4.0);
            app.world_mut().resource_mut::<HeroState>().hero = hero_id;
            let hero = spawn_hero(&mut app);
            app.world_mut().get_mut::<Transform>(hero).unwrap().translation = Vec3::new(50.0, 20.0, 0.0);
            dash(&mut app, hero);
            run(&mut app, hero, Vec2::ZERO, 1);
            let laid = patches(&mut app);
            assert_eq!(laid.len(), ring + 1, "{hero_id:?}: {laid:?}");
            let feet = Vec2::new(50.0, 16.0);
            assert_eq!(
                laid.iter().filter(|at| at.distance(feet) < 0.01).count(),
                1,
                "{hero_id:?}: one in the middle"
            );
            let around =
                laid.iter().filter(|at| (at.distance(feet) - wake().ring_radius).abs() < 0.01).count();
            assert_eq!(around, ring, "{hero_id:?}: the rest in a circle");

            // Walking on after it lays nothing more: the ring is not a trail.
            run(&mut app, hero, Vec2::X * 5.0, 20);
            assert_eq!(patches(&mut app).len(), ring + 1, "{hero_id:?}");
        }
    }

    #[test]
    fn the_ring_follows_the_tuning() {
        use emberbound_domain::profile::HeroId;
        let mut app = app(4.0);
        {
            let mut tuning = app.world_mut().resource_mut::<Tuning>();
            tuning.progression.ember_wake.ring_patches = 3;
            tuning.progression.ember_wake.ring_radius = 30.0;
        }
        app.world_mut().resource_mut::<HeroState>().hero = HeroId::Bastion;
        let hero = spawn_hero(&mut app);
        dash(&mut app, hero);
        run(&mut app, hero, Vec2::ZERO, 1);
        let laid = patches(&mut app);
        assert_eq!(laid.len(), 4, "{laid:?}");
        let feet = Vec2::new(0.0, -4.0);
        assert_eq!(laid.iter().filter(|at| (at.distance(feet) - 30.0).abs() < 0.01).count(), 3);
    }

    #[test]
    fn a_ticking_cooldown_is_not_a_dash() {
        let mut app = app(4.0);
        let hero = spawn_hero(&mut app);
        // Mid-cooldown, as last seen: the value only goes down from here.
        app.world_mut().get_mut::<DashCooldown>(hero).unwrap().remaining = 0.8;
        app.world_mut().resource_mut::<Trail>().last_cooldown = 0.8;
        run(&mut app, hero, Vec2::X * 5.0, 30);
        assert!(patches(&mut app).is_empty());

        // The next dash does start one.
        dash(&mut app, hero);
        run(&mut app, hero, Vec2::X * 5.0, 2);
        assert!(!patches(&mut app).is_empty());
    }

    fn spawn_patch(app: &mut App, at: Vec2) -> Entity {
        let wake = wake();
        let patch = FirePatch {
            damage: 3.0,
            lifetime: wake.patch_seconds,
            life: Timer::from_seconds(wake.patch_seconds, TimerMode::Once),
            burn: Timer::from_seconds(wake.burn_interval, TimerMode::Repeating),
        };
        app.world_mut()
            .spawn((patch, Sprite::default(), Transform::from_translation(at.extend(PATCH_Z))))
            .id()
    }

    fn spawn_actor(app: &mut App, team: Team, at: Vec2) -> Entity {
        let transform = Transform::from_translation(at.extend(0.0));
        let monster = Monster { kind: MonsterKind::Slime, xp_reward: 1 };
        app.world_mut().spawn((monster, transform, team, BODY, Health::full(20.0))).id()
    }

    fn burned(app: &mut App) -> Vec<Entity> {
        let mut messages = app.world_mut().resource_mut::<Messages<DamageRequest>>();
        messages.drain().map(|request| request.target).collect()
    }

    #[test]
    fn patches_burn_the_living_horde_in_reach_on_each_interval_then_gutter_out() {
        let wake = wake();
        let mut app = app(0.0);
        spawn_hero(&mut app);
        let patch = spawn_patch(&mut app, Vec2::new(100.0, 0.0));
        let reach = 100.0 + wake.burn_radius + BODY.radius;
        let victim = spawn_actor(&mut app, Team::Horde, Vec2::new(reach - 0.5, 0.0));
        spawn_actor(&mut app, Team::Horde, Vec2::new(reach + 0.5, 0.0));
        spawn_actor(&mut app, Team::Hero, Vec2::new(100.0, 0.0));
        let corpse = spawn_actor(&mut app, Team::Horde, Vec2::new(100.0, 1.0));
        app.world_mut().get_mut::<Health>(corpse).unwrap().damage(1_000.0);

        let per_burn = (wake.burn_interval / FRAME.as_secs_f32()).round() as usize;
        let mut burns = Vec::new();
        // One spare frame: the clock may need a frame to get going.
        let frames = per_burn * 2 + 1;
        for frame in 1..=frames {
            app.update();
            let hit = burned(&mut app);
            if !hit.is_empty() {
                assert_eq!(hit, vec![victim], "only the living horde in reach burns");
                burns.push(frame);
            }
        }
        assert_eq!(burns.len(), 2, "burns on frames {burns:?}");
        assert!(burns[0] >= per_burn, "burned before {}s: {burns:?}", wake.burn_interval);
        assert_eq!(burns[1] - burns[0], per_burn, "burns every {}s", wake.burn_interval);

        let lifetime = (wake.patch_seconds / FRAME.as_secs_f32()).round() as usize;
        for _ in frames..lifetime - 1 {
            app.update();
        }
        assert!(app.world().get_entity(patch).is_ok(), "still burning just before its end");
        for _ in 0..3 {
            app.update();
        }
        assert!(app.world().get_entity(patch).is_err(), "gone after {}s", wake.patch_seconds);
    }
}
