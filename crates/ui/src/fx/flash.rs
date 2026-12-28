//! Hit flash, the frost tint of the chilled, the shadow tint of the cursed,
//! the venom tint of the poisoned hero and the invulnerability blink.
//! This module is the only writer of actors' `Sprite.color`.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use emberbound_core::{
    ActorKind, Chilled, Cursed, DamageApplied, Dazed, GameState, Guarding, Health, Invulnerable, Lunging,
    Player, Poisoned, ShadeFoe,
};

const FLASH_SECONDS: f32 = 0.09;
const MONSTER_TINT: Color = Color::srgb(1.0, 0.42, 0.22);
/// The hero's own shade (#627) is a shadow of them.
const SHADE_TINT: Color = Color::srgb(0.6, 0.66, 1.0);
const HERO_TINT: Color = Color::srgb(1.0, 0.2, 0.22);
/// An actor chilled by a frost breath, between hit flashes.
const CHILL_TINT: Color = Color::srgb(0.55, 0.85, 1.0);
/// An actor cursed by a shadow breath, between hit flashes (a chill shows
/// over it).
const CURSE_TINT: Color = Color::srgb(0.72, 0.5, 0.85);
/// A monster dazed by a crash, between hit flashes, over any other tint.
const DAZE_TINT: Color = Color::srgb(0.62, 0.62, 0.68);
/// The hero poisoned by a dune scorpion, between hit flashes.
const POISON_TINT: Color = Color::srgb(0.62, 1.0, 0.5);
/// Blinks per second while the hero is invulnerable.
const BLINK_RATE: f32 = 12.0;
const BLINK_ALPHA: f32 = 0.6;
/// Seconds of cover before the blink starts: the flinch from the blow is
/// seen first.
const BLINK_AFTER: f32 = 0.2;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Flashes>().add_systems(OnExit(GameState::InRun), forget_flashes).add_systems(
        Update,
        (
            start_flashes.run_if(not(emberbound_core::catching_up)),
            end_flashes,
            show_chill,
            show_poison,
            blink_hero,
        )
            .chain()
            .run_if(in_state(GameState::InRun)),
    );
}

/// Seconds of tint left per flashing actor. Kept here rather than as a
/// component so nothing is ever inserted on an entity that may be gone.
#[derive(Resource, Default)]
struct Flashes(HashMap<Entity, f32>);

fn forget_flashes(mut flashes: ResMut<Flashes>) {
    flashes.0.clear();
}

fn start_flashes(
    mut hits: MessageReader<DamageApplied>,
    mut flashes: ResMut<Flashes>,
    mut sprites: Query<&mut Sprite>,
) {
    for hit in hits.read() {
        // Slain monsters are already despawned: nothing to flash.
        let Ok(mut sprite) = sprites.get_mut(hit.target) else { continue };
        sprite.color = if hit.victim == ActorKind::Hero { HERO_TINT } else { MONSTER_TINT };
        flashes.0.insert(hit.target, FLASH_SECONDS);
    }
}

fn end_flashes(time: Res<Time>, mut flashes: ResMut<Flashes>, mut sprites: Query<&mut Sprite>) {
    if flashes.0.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    flashes.0.retain(|&entity, left| {
        *left -= dt;
        if *left > 0.0 {
            return sprites.contains(entity);
        }
        if let Ok(mut sprite) = sprites.get_mut(entity) {
            sprite.color = Color::WHITE;
        }
        false
    });
}

/// Tints the dazed grey, the chilled in frost and the cursed in shadow, and gives the
/// thawed and the lifted their own colours back, except while a hit flash
/// shows.
fn show_chill(
    flashes: Res<Flashes>,
    mut actors: Query<
        (Entity, &mut Sprite, Has<Chilled>, Has<Cursed>, Has<Dazed>, Has<ShadeFoe>),
        (With<Health>, Without<Player>),
    >,
) {
    for (entity, mut sprite, chilled, cursed, dazed, shade) in &mut actors {
        if flashes.0.contains_key(&entity) {
            continue;
        }
        let tint = match (dazed, chilled, cursed) {
            (true, ..) => DAZE_TINT,
            (_, true, _) => CHILL_TINT,
            (_, _, true) => CURSE_TINT,
            _ if shade => SHADE_TINT,
            _ => Color::WHITE,
        };
        if sprite.color != tint {
            sprite.color = tint;
        }
    }
}

/// Tints the poisoned hero in venom green and gives them their colour back
/// once it wears off, except while a hit flash shows. Keeps the blink's
/// alpha, which `blink_hero` sets.
fn show_poison(flashes: Res<Flashes>, mut hero: Single<(Entity, &mut Sprite, Has<Poisoned>), With<Player>>) {
    let (entity, sprite, poisoned) = &mut *hero;
    if flashes.0.contains_key(entity) {
        return;
    }
    let tint = if *poisoned { POISON_TINT } else { Color::WHITE }.with_alpha(sprite.color.alpha());
    if sprite.color != tint {
        sprite.color = tint;
    }
}

/// Runs after the flash systems so the blink keeps whatever tint is active.
/// A lunge's cover (the Katana's cut, [`Lunging`]) is a move made, not a hit
/// taken: no blink for it, nor for the Bastion's Bulwark ([`Guarding`]), a
/// block shown by its own ward. The fallen lie still.
fn blink_hero(
    time: Res<Time>,
    mut hero: Single<
        (&mut Sprite, Option<&Invulnerable>, Has<Lunging>, Has<Guarding>, Option<&Health>),
        With<Player>,
    >,
) {
    let fallen = hero.4.is_some_and(|health| health.is_dead());
    // By the cover's own clock: one may follow another without a gap.
    let covered = hero.1.is_some_and(|cover| cover.0.elapsed_secs() > BLINK_AFTER);
    let blinks = covered && !hero.2 && !hero.3 && !fallen;
    let blink_off = blinks && (time.elapsed_secs() * BLINK_RATE).fract() < 0.5;
    let alpha = if blink_off { BLINK_ALPHA } else { 1.0 };
    if hero.0.color.alpha() != alpha {
        hero.0.color.set_alpha(alpha);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    /// Runs the cover's clock, as `combat` does in the game.
    fn run_out(time: Res<Time>, mut covers: Query<&mut Invulnerable>) {
        for mut cover in &mut covers {
            cover.0.tick(time.delta());
        }
    }

    /// Alpha of the hero over a second of frames, with `bundle` on them.
    fn alphas(bundle: impl Bundle) -> Vec<f32> {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.01)))
            .add_systems(Update, (run_out, blink_hero).chain());
        let hero = app.world_mut().spawn((Player, Sprite::default(), bundle)).id();
        (0..100)
            .map(|_| {
                app.update();
                app.world().get::<Sprite>(hero).unwrap().color.alpha()
            })
            .collect()
    }

    #[test]
    fn the_blink_waits_for_the_flinch() {
        let alphas = alphas(Invulnerable::seconds(10.0));
        // 0.01 s a frame.
        assert!(alphas[..20].iter().all(|a| *a == 1.0), "{alphas:?}");
        assert!(alphas[20..40].contains(&BLINK_ALPHA), "{alphas:?}");
    }

    #[test]
    fn a_fallen_hero_does_not_blink() {
        let mercy = || Invulnerable::seconds(10.0);
        let mut dead = Health::full(10.0);
        dead.damage(10.0);
        assert!(alphas((mercy(), Health::full(10.0))).contains(&BLINK_ALPHA), "the hurt blink");
        assert!(!alphas((mercy(), dead)).contains(&BLINK_ALPHA), "the fallen lie still");
    }

    #[test]
    fn the_poisoned_hero_shows_venom_and_keeps_the_blink() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<Flashes>().add_systems(Update, show_poison);
        let mut faded = Sprite::default();
        faded.color.set_alpha(BLINK_ALPHA);
        let hero = app.world_mut().spawn((Player, faded, Poisoned { per_second: 3.0, remaining: 1.0 })).id();
        app.update();
        let color = |app: &App| app.world().get::<Sprite>(hero).unwrap().color;
        assert_eq!(color(&app), POISON_TINT.with_alpha(BLINK_ALPHA));
        app.world_mut().entity_mut(hero).remove::<Poisoned>();
        app.update();
        assert_eq!(color(&app), Color::WHITE.with_alpha(BLINK_ALPHA), "worn off");
    }

    #[test]
    fn the_chilled_show_frost_between_hit_flashes_and_thaw_back() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<DamageApplied>()
            .init_resource::<Flashes>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.05)))
            .add_systems(Update, (start_flashes, end_flashes, show_chill).chain());
        let health = Health(emberbound_domain::combat::Health::full(10.0));
        let monster =
            app.world_mut().spawn((Sprite::default(), health, Chilled { slow: 0.3, remaining: 1.0 })).id();
        let color = |app: &App| app.world().get::<Sprite>(monster).unwrap().color;
        app.update();
        assert_eq!(color(&app), CHILL_TINT);

        app.world_mut().write_message(DamageApplied {
            target: monster,
            victim: ActorKind::Monster(emberbound_domain::bestiary::MonsterKind::Slime),
            amount: 1.0,
            critical: false,
            position: Vec2::ZERO,
            fatal: false,
        });
        app.update();
        assert_eq!(color(&app), MONSTER_TINT, "a hit flashes over the frost");
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(color(&app), CHILL_TINT, "the frost shows again after the flash");

        app.world_mut().entity_mut(monster).remove::<Chilled>();
        app.update();
        assert_eq!(color(&app), Color::WHITE, "thawed");
    }

    #[test]
    fn the_cursed_show_shadow_until_the_curse_lifts() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<Flashes>().add_systems(Update, show_chill);
        let health = Health(emberbound_domain::combat::Health::full(10.0));
        let curse = Cursed { stacks: 1, max_stacks: 5, per_stack: 0.1, remaining: 1.0 };
        let monster = app.world_mut().spawn((Sprite::default(), health, curse)).id();
        let color = |app: &App| app.world().get::<Sprite>(monster).unwrap().color;
        app.update();
        assert_eq!(color(&app), CURSE_TINT);
        app.world_mut().entity_mut(monster).insert(Chilled { slow: 0.3, remaining: 1.0 });
        app.update();
        assert_eq!(color(&app), CHILL_TINT, "a chill shows over the curse");
        app.world_mut().entity_mut(monster).remove::<(Chilled, Cursed)>();
        app.update();
        assert_eq!(color(&app), Color::WHITE, "lifted");
    }

    #[test]
    fn mercy_frames_blink_but_a_lunges_cover_does_not() {
        assert!(alphas(Invulnerable::seconds(10.0)).contains(&BLINK_ALPHA), "mercy frames blink");
        assert!(alphas((Invulnerable::seconds(10.0), Lunging)).iter().all(|a| *a == 1.0), "a cut does not");
        let block = (Invulnerable::seconds(10.0), Guarding { remaining: 10.0 });
        assert!(alphas(block).iter().all(|a| *a == 1.0), "nor a Bulwark");
    }
}
