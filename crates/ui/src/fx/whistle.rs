//! The Dragon Whistle's cue: the whistle strikes nothing itself, it spurs
//! the dragon on (see `emberbound_combat::companion`). So while it is held,
//! the dragon glows, and an attack plays music notes that rise from the
//! hero. Purely cosmetic: it reads gameplay, never changes it, and draws
//! from the effects' own rng.

use std::f32::consts::TAU;

use bevy::prelude::*;
use emberbound_core::{
    Companion, FxRng, GameState, HeroState, Player, PlayerIntent, RunPhase, SpriteId, SpriteLibrary, Tuning,
    layer,
};
use emberbound_domain::ports::RandomSource;
use emberbound_domain::roster::WeaponPattern;

use crate::theme;

/// Seconds between notes while the attack is held.
const NOTE_INTERVAL: f32 = 0.28;
const NOTE_LIFETIME: f32 = 0.9;
/// World units a note rises over its life, and how far it sways.
const NOTE_RISE: f32 = 18.0;
const NOTE_SWAY: f32 = 2.5;
/// Where above the hero's feet a note starts.
const NOTE_HEIGHT: f32 = 12.0;
/// How large the glow is: its 16-pixel disc round a 12 to 20 pixel dragon.
const GLOW_SCALE: f32 = 1.7;
/// Glow pulses per second, and its brightest and faintest.
const GLOW_PULSE: f32 = 1.6;
const GLOW_ALPHA: (f32, f32) = (0.6, 1.0);

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (play_notes.run_if(in_state(RunPhase::Fighting)), float_notes, glow_dragon)
            .run_if(in_state(GameState::InRun)),
    );
}

/// The hero holds a companion weapon (the Dragon Whistle).
fn whistling(hero: &HeroState, tuning: &Tuning) -> bool {
    let (_, weapon) = tuning.roster.resolve(hero.hero, hero.weapon);
    weapon.pattern() == WeaponPattern::Companion
}

/// A rising note. Moves itself, like the embers, so it keeps drifting while
/// gameplay is frozen.
#[derive(Component)]
struct Note {
    origin: Vec2,
    age: f32,
    phase: f32,
    tint: Color,
}

/// The glow drawn behind the dragon while the whistle is held.
#[derive(Component)]
struct WhistleGlow;

/// While the whistle is held and the attack is too, a note rises from the
/// hero every [`NOTE_INTERVAL`] seconds.
fn play_notes(
    time: Res<Time>,
    intent: Res<PlayerIntent>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    hero: Single<&Transform, With<Player>>,
    library: Res<SpriteLibrary>,
    mut rng: ResMut<FxRng>,
    mut until_next: Local<f32>,
    mut commands: Commands,
) {
    if !intent.attack || !whistling(&hero_state, &tuning) {
        *until_next = 0.0;
        return;
    }
    *until_next -= time.delta_secs();
    if *until_next > 0.0 {
        return;
    }
    *until_next = NOTE_INTERVAL;
    let origin = hero.translation.truncate() + Vec2::new(rng.range(-6.0, 6.0), NOTE_HEIGHT);
    let frame = usize::from(rng.next_f32() < 0.35);
    let tint = if rng.next_f32() < 0.5 { theme::XP } else { theme::PARCHMENT };
    commands.spawn((
        DespawnOnExit(GameState::InRun),
        Note { origin, age: 0.0, phase: rng.range(0.0, TAU), tint },
        Sprite { color: tint, ..library.sprite_frame(SpriteId::WhistleNote, frame) },
        Transform::from_translation(origin.extend(layer::FX)),
    ));
}

fn float_notes(
    time: Res<Time<Real>>,
    mut commands: Commands,
    mut notes: Query<(Entity, &mut Note, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (entity, mut note, mut transform, mut sprite) in &mut notes {
        note.age += dt;
        let t = note.age / NOTE_LIFETIME;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let rise = NOTE_RISE * (1.0 - (1.0 - t).powi(2));
        let sway = NOTE_SWAY * (note.phase + t * TAU).sin();
        transform.translation = (note.origin + Vec2::new(sway, rise)).extend(transform.translation.z);
        sprite.color = note.tint.with_alpha((1.0 - (t - 0.6).max(0.0) / 0.4).clamp(0.0, 1.0));
    }
}

/// Puts a pulsing glow behind the dragon while the whistle is held, and
/// takes it away when it is not.
fn glow_dragon(
    time: Res<Time<Real>>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    dragons: Query<Entity, (With<Companion>, Without<WhistleGlow>)>,
    mut glows: Query<(Entity, &ChildOf, &mut Sprite, &mut Transform), With<WhistleGlow>>,
    mut commands: Commands,
) {
    let held = whistling(&hero_state, &tuning);
    let pulse = 0.5 + 0.5 * (time.elapsed_secs() * GLOW_PULSE * TAU).sin();
    let alpha = GLOW_ALPHA.0 + (GLOW_ALPHA.1 - GLOW_ALPHA.0) * pulse;
    let mut glowing = Vec::new();
    for (glow, parent, mut sprite, mut transform) in &mut glows {
        if !held || dragons.get(parent.parent()).is_err() {
            commands.entity(glow).despawn();
            continue;
        }
        glowing.push(parent.parent());
        sprite.color = theme::XP.with_alpha(alpha);
        transform.scale = Vec3::splat(GLOW_SCALE * (0.95 + 0.1 * pulse));
    }
    if !held {
        return;
    }
    for dragon in &dragons {
        if glowing.contains(&dragon) {
            continue;
        }
        // Behind the dragon, in its own space, so it follows it.
        commands.entity(dragon).with_child((
            WhistleGlow,
            Sprite { color: theme::XP.with_alpha(alpha), ..library.sprite(SpriteId::Glow) },
            Transform::from_xyz(0.0, 0.0, -0.5).with_scale(Vec3::splat(GLOW_SCALE)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::roster::WeaponId;

    use super::*;

    fn app(weapon: WeaponId) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, plugin));
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        let mut hero = app.world_mut().resource_mut::<HeroState>();
        hero.hero = emberbound_domain::profile::HeroId::Wyrmcaller;
        hero.weapon = weapon;
        app.world_mut().spawn((Player, Transform::default()));
        app.world_mut().spawn((Companion, Sprite::default(), Transform::default()));
        app
    }

    fn count<C: Component>(app: &mut App) -> usize {
        app.world_mut().query_filtered::<(), With<C>>().iter(app.world()).count()
    }

    fn attack(app: &mut App, held: bool) {
        app.world_mut().resource_mut::<PlayerIntent>().attack = held;
        app.update();
    }

    #[test]
    fn the_whistle_plays_notes_and_lights_the_dragon() {
        let mut app = app(WeaponId::DragonWhistle);
        attack(&mut app, false);
        assert_eq!(count::<Note>(&mut app), 0, "no notes without an attack");
        assert_eq!(count::<WhistleGlow>(&mut app), 1, "the dragon glows while the whistle is held");
        attack(&mut app, true);
        assert_eq!(count::<Note>(&mut app), 1, "an attack plays a note at once");
        attack(&mut app, true);
        assert_eq!(count::<WhistleGlow>(&mut app), 1, "one glow, not one per frame");
    }

    #[test]
    fn another_weapon_plays_nothing() {
        let mut app = app(WeaponId::Longsword);
        attack(&mut app, true);
        attack(&mut app, true);
        assert_eq!((count::<Note>(&mut app), count::<WhistleGlow>(&mut app)), (0, 0));
    }

    #[test]
    fn the_glow_goes_when_the_whistle_does() {
        let mut app = app(WeaponId::DragonWhistle);
        attack(&mut app, false);
        app.world_mut().resource_mut::<HeroState>().weapon = WeaponId::Longsword;
        app.update();
        assert_eq!(count::<WhistleGlow>(&mut app), 0);
    }
}
