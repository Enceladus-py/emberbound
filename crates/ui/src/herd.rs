//! The wild herd (#633) on the field: hoofprints along its track before it
//! comes, then the horses. Presentation only: it is `RunStats::herd`'s.

use bevy::prelude::*;
use emberbound_core::{
    FxKind, FxRequest, GameState, HeroState, RunStats, ScreenShake, SpriteId, SpriteLibrary, Tuning,
    ViewAngle, YSort, layer,
};
use emberbound_domain::herd::{Herd, HerdRules};
use emberbound_domain::profile::RealmId;

const GALLOP_FPS: f32 = 12.0;
/// Units between two prints along the track.
const STRIDE: f32 = 22.0;
/// Prints lie on the ground, under everything.
const PRINT_Z: f32 = layer::SHADOW + 0.4;
/// Seconds between two puffs of dust, and how hard the ground shakes at each.
const DUST_EVERY: f32 = 0.09;
const TREMBLE: f32 = 0.035;
/// Their feet are this far below a horse's middle.
const FEET: f32 = 7.0;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Update, (show_prints, show_horses, raise_dust).run_if(in_state(GameState::InRun)));
}

/// A hoofprint, and how far along the track it lies.
#[derive(Component)]
struct Print(f32);

/// The horse at an index.
#[derive(Component)]
struct Horse(usize);

/// The coat of the horse at `index` in `realm`: dark as coal in Kulzar, pale
/// as a ghost in the marsh, else bays, greys and duns.
fn coat(realm: RealmId, index: usize) -> Color {
    let (r, g, b) = match (realm, index % 4) {
        (RealmId::Caldera, _) => (0.45, 0.36, 0.42),
        (RealmId::Marsh, _) => (0.75, 1.1, 1.15),
        (_, 0) => (1.0, 1.0, 1.0),
        (_, 1) => (0.68, 0.62, 0.62),
        (_, 2) => (1.45, 1.35, 1.2),
        _ => (1.2, 0.95, 0.75),
    };
    Color::srgb(r, g, b)
}

fn show_prints(
    mut commands: Commands,
    stats: Res<RunStats>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    mut prints: Query<(Entity, &Print, &mut Sprite)>,
) {
    let rules = &tuning.director.herd;
    let Some(herd) = stats.herd.now.filter(|herd| herd.warns(rules)) else {
        for (entity, ..) in &prints {
            commands.entity(entity).despawn();
        }
        return;
    };
    if prints.is_empty() {
        let turn = Quat::from_rotation_z(herd.way.1.atan2(herd.way.0));
        for index in 0..prints_along(rules) {
            let along = index as f32 * STRIDE - rules.reach;
            for side in [-0.8, 0.0, 0.8] {
                // The middle ones half a stride on.
                let along = if side == 0.0 { along + STRIDE / 2.0 } else { along };
                let at = Vec2::from(herd.on_track(along, side * rules.width));
                let mut sprite = library.sprite(SpriteId::Hoofprint);
                sprite.color.set_alpha(0.0);
                let place = Transform::from_translation(at.extend(PRINT_Z)).with_rotation(turn);
                commands.spawn((Print(along), sprite, place, DespawnOnExit(GameState::InRun)));
            }
        }
    }
    for (_, print, mut sprite) in &mut prints {
        sprite.color.set_alpha(print_alpha(&herd, print.0, rules));
    }
}

fn prints_along(rules: &HerdRules) -> usize {
    (2.0 * rules.reach / STRIDE) as usize + 1
}

/// The prints show one after another the way the herd will run, and then
/// throb.
fn print_alpha(herd: &Herd, along: f32, rules: &HerdRules) -> f32 {
    let told = herd.age / rules.warning;
    let place = 0.5 * (along / rules.reach + 1.0);
    let shown = ((told * 3.0 - place) * 6.0).clamp(0.0, 1.0);
    shown * (0.75 + 0.25 * (herd.age * 9.0 - place * 9.0).sin())
}

fn show_horses(
    mut commands: Commands,
    stats: Res<RunStats>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    mut horses: Query<(Entity, &Horse, &mut Transform)>,
) {
    let rules = &tuning.director.herd;
    let view = ViewAngle::get();
    let up = view.to_ground(Vec2::Y * FEET);
    let place = |index: usize| {
        let at = stats.herd.now?.horse(index, rules)?;
        Some(Vec2::from(at) + up)
    };
    let mut out = vec![false; rules.horses];
    for (entity, horse, mut transform) in &mut horses {
        match place(horse.0) {
            Some(at) => {
                (transform.translation.x, transform.translation.y) = (at.x, at.y);
                out[horse.0] = true;
            }
            None => commands.entity(entity).despawn(),
        }
    }
    let Some(herd) = stats.herd.now else { return };
    for index in (0..rules.horses).filter(|&index| !out[index]) {
        let Some(at) = place(index) else { continue };
        let (mut sprite, animation) = library.animated(SpriteId::Horse, GALLOP_FPS);
        sprite.flip_x = view.to_screen(herd.way.into()).x < 0.0;
        sprite.color = coat(hero.realm, index);
        let place = Transform::from_translation(at.extend(layer::PICKUP));
        commands.spawn((Horse(index), sprite, animation, YSort, place, DespawnOnExit(GameState::InRun)));
    }
}

/// Dust flies up behind the horses, and the ground trembles.
fn raise_dust(
    time: Res<Time>,
    stats: Res<RunStats>,
    tuning: Res<Tuning>,
    mut wait: Local<f32>,
    mut turn: Local<usize>,
    mut fx: MessageWriter<FxRequest>,
    mut shake: ResMut<ScreenShake>,
) {
    *wait -= time.delta_secs();
    let rules = &tuning.director.herd;
    let Some(herd) = stats.herd.now.filter(|_| *wait <= 0.0 && rules.horses > 0) else { return };
    *wait = DUST_EVERY;
    *turn = (*turn + 4) % rules.horses;
    if let Some(at) = herd.horse(*turn, rules) {
        fx.write(FxRequest::at(FxKind::DeathPuff, at.into()));
        shake.add(TREMBLE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prints_run_ahead_of_the_herd() {
        let rules = HerdRules::default();
        let alpha = |age: f32, along: f32| {
            print_alpha(&Herd { middle: (0.0, 0.0), way: (1.0, 0.0), age }, along, &rules)
        };
        assert_eq!(alpha(0.0, rules.reach), 0.0);
        assert!(alpha(0.3, -rules.reach) > 0.3 && alpha(0.3, rules.reach) == 0.0);
        assert!(alpha(rules.warning * 0.9, rules.reach) > 0.4);
        assert!(prints_along(&rules) < 40);
    }

    #[test]
    fn prints_show_first_and_then_every_horse() {
        use bevy::state::app::StatesPlugin;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((emberbound_core::CorePlugin, plugin));
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        let rules = app.world().resource::<Tuning>().director.herd;
        let seen = |app: &mut App, age: f32| {
            let herd = Herd { middle: (0.0, 0.0), way: (1.0, 0.0), age };
            app.world_mut().resource_mut::<RunStats>().herd.now = Some(herd);
            app.update();
            app.update();
            let world = app.world_mut();
            let prints = world.query::<&Print>().iter(world).count();
            (prints, world.query::<&Horse>().iter(world).count())
        };
        assert_eq!(seen(&mut app, 1.0), (3 * prints_along(&rules), 0));
        assert_eq!(seen(&mut app, rules.warning + 1.3), (0, rules.horses));
        app.world_mut().resource_mut::<RunStats>().herd.now = None;
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query::<&Horse>().iter(world).count(), 0);
    }
}
