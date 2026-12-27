//! `Behavior::Blink`: the Sonyan Wisp drifts at the hero for a while, then
//! fades out, reappears close beside them, fades back in and darts at
//! them. And a monster that `evades` (Kulzar's Odcin imp) blinks the same
//! way when a blow lands on it, but away: it fades out where it was
//! struck, reappears further from the hero and fades back in ([`evade`]).
//!
//! While it fades (out, then in) it cannot be hurt ([`Invulnerable`]: the
//! sword does not turn to it, shots pass through) and does not burn (no
//! [`ContactDamage`]): the faint flame is the warning, the dart is the
//! blow. Where it reappears is drawn from [`GameRng`], so only a realm
//! with wisps spends draws on it.

use bevy::prelude::*;
use emberbound_core::{
    ContactDamage, DamageApplied, GameRng, Health, Interpolated, Invulnerable, Monster, SpriteAnim, SpriteId,
    SpriteLibrary, Tuning, Velocity,
};
use emberbound_domain::bestiary::{Behavior, Evade};
use emberbound_domain::ports::RandomSource;

use super::Brain;
use crate::hero::HeroPos;

// Within `ai.steering.arrive_distance` (`assets/data/bestiary.ron`) the
// drifting wisp stops pushing, like a chaser.

/// Its shield while it fades outlasts the fade; it is taken off at the
/// dart.
const FADE_SHIELD: f32 = 30.0;

/// Where a wisp is in its cycle, and its burn while it fades.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(super) struct Blinking {
    phase: Phase,
    /// Its touch, put away while it fades.
    burn: Option<ContactDamage>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    /// Drifting at the hero; it fades out after `left` more seconds.
    Drift { left: f32 },
    /// Fading out where it is; it is gone in `left` seconds.
    FadeOut { left: f32 },
    /// Reappeared beside the hero, fading in; it darts in `left` seconds.
    FadeIn { left: f32 },
    /// Darting along `heading` for `left` more seconds.
    Dart { left: f32, heading: Vec2 },
}

impl Blinking {
    /// A wisp arrives drifting, `rest` seconds before its first blink.
    pub fn new(rest: f32) -> Self {
        Self { phase: Phase::Drift { left: rest }, burn: None }
    }

    /// Whether it is fading (out or in): out of reach and harmless.
    #[cfg(test)]
    pub fn fading(&self) -> bool {
        matches!(self.phase, Phase::FadeOut { .. } | Phase::FadeIn { .. })
    }
}

type Wisp<'a> = (
    Entity,
    &'a mut Transform,
    &'a Brain,
    &'a mut Blinking,
    &'a mut Velocity,
    Option<&'a ContactDamage>,
    Option<&'a mut Interpolated>,
    Option<&'a mut Sprite>,
    Option<&'a mut SpriteAnim>,
);

pub(super) fn blink(
    time: Res<Time>,
    hero: HeroPos,
    sprites: Res<SpriteLibrary>,
    mut rng: ResMut<GameRng>,
    tuning: Res<Tuning>,
    mut wisps: Query<Wisp, With<Monster>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let hero_pos = hero.translation.truncate();
    let arrive_distance = tuning.bestiary.ai.steering.arrive_distance;
    let order = super::by_place(wisps.iter().map(|(entity, at, ..)| (entity, at.translation.truncate())));
    for entity in order {
        let Ok((_, mut transform, brain, mut blinking, mut velocity, contact, interpolated, sprite, anim)) =
            wisps.get_mut(entity)
        else {
            continue;
        };
        let Behavior::Blink { rest, fade, distance, strike_speed, strike_time } = brain.behavior else {
            continue;
        };
        let position = transform.translation.truncate();
        // The sheet to show, when it changes.
        let mut show = None;

        blinking.phase = match blinking.phase {
            Phase::Drift { left } if left <= 0.0 => {
                // Fade out: shielded, harmless, faint.
                blinking.burn = contact.copied();
                commands.entity(entity).remove::<ContactDamage>().insert(Invulnerable::seconds(FADE_SHIELD));
                show = Some(SpriteId::WispFaded);
                velocity.0 = Vec2::ZERO;
                Phase::FadeOut { left: fade }
            }
            Phase::Drift { left } => {
                let offset = hero_pos - position;
                velocity.0 = if offset.length() > arrive_distance {
                    offset.normalize_or_zero() * brain.speed
                } else {
                    Vec2::ZERO
                };
                Phase::Drift { left: left - dt }
            }
            Phase::FadeOut { left } if left <= dt => {
                // Gone, and back beside the hero, on a side of its own.
                let spot = hero_pos + rng.direction() * distance;
                transform.translation.x = spot.x;
                transform.translation.y = spot.y;
                if let Some(mut interpolated) = interpolated {
                    interpolated.teleport(spot);
                }
                velocity.0 = Vec2::ZERO;
                Phase::FadeIn { left: fade }
            }
            Phase::FadeOut { left } => {
                velocity.0 = Vec2::ZERO;
                Phase::FadeOut { left: left - dt }
            }
            Phase::FadeIn { left } if left <= dt => {
                // Dart at where the hero is now, burning again.
                let burn = blinking.burn.take().unwrap_or(ContactDamage::new(0.0));
                commands.entity(entity).remove::<Invulnerable>().insert(burn);
                show = Some(SpriteId::Wisp);
                let heading = (hero_pos - position).normalize_or_zero();
                velocity.0 = heading * strike_speed;
                Phase::Dart { left: strike_time, heading }
            }
            Phase::FadeIn { left } => {
                velocity.0 = Vec2::ZERO;
                Phase::FadeIn { left: left - dt }
            }
            Phase::Dart { left, .. } if left <= dt => {
                velocity.0 = Vec2::ZERO;
                Phase::Drift { left: rest }
            }
            Phase::Dart { left, heading } => {
                velocity.0 = heading * strike_speed;
                Phase::Dart { left: left - dt, heading }
            }
        };

        if let (Some(id), Some(mut sprite), Some(mut anim)) = (show, sprite, anim) {
            sprites.switch(&mut sprite, &mut anim, id);
        }
    }
}

// The largest turn (radians, either way) from straight away from the hero
// that an evading monster's blink may take is data: `ai.evade.swerve` in
// `assets/data/bestiary.ron`.

/// A monster that blinks away when struck, where it is in its blink, and
/// its touch while it fades.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Evading {
    evade: Evade,
    /// Its look, and its look while it fades.
    looks: (SpriteId, SpriteId),
    step: Evasion,
    burn: Option<ContactDamage>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Evasion {
    /// Fighting as its behaviour says; the next blow that lands sets it
    /// blinking.
    Ready,
    /// Fading out where it was struck; gone in `left` seconds.
    FadeOut { left: f32 },
    /// Reappeared further off, fading in; solid in `left` seconds.
    FadeIn { left: f32 },
    /// Solid again; it can blink again in `left` seconds.
    Rest { left: f32 },
}

impl Evading {
    pub fn new(evade: Evade, looks: (SpriteId, SpriteId)) -> Self {
        Self { evade, looks, step: Evasion::Ready, burn: None }
    }

    /// Whether it is fading (out or in): out of reach and harmless, and
    /// neither moving nor shooting.
    pub fn fading(&self) -> bool {
        matches!(self.step, Evasion::FadeOut { .. } | Evasion::FadeIn { .. })
    }
}

type Evader<'a> = (
    Entity,
    &'a mut Transform,
    &'a mut Evading,
    &'a mut Velocity,
    &'a Health,
    Option<&'a ContactDamage>,
    Option<&'a mut Interpolated>,
    Option<&'a mut Sprite>,
    Option<&'a mut SpriteAnim>,
);

/// Runs after every behaviour has set its velocity: an evader struck by a
/// blow that landed (in the last step) and did not kill fades out, still,
/// shielded and harmless; it reappears `distance` further from the hero
/// (straight away from them, swerving a little), fades in, and is solid
/// again. Only a realm with evaders spends draws of [`GameRng`] on it.
pub(super) fn evade(
    time: Res<Time>,
    hero: HeroPos,
    sprites: Res<SpriteLibrary>,
    mut rng: ResMut<GameRng>,
    mut hits: MessageReader<DamageApplied>,
    tuning: Res<Tuning>,
    mut evaders: Query<Evader, With<Monster>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let swerve_most = tuning.bestiary.ai.evade.swerve;
    // Read every hit, so none is left over for the next step.
    let struck: Vec<Entity> = hits.read().filter(|hit| !hit.fatal).map(|hit| hit.target).collect();
    let hero_pos = hero.translation.truncate();
    let order = super::by_place(evaders.iter().map(|(entity, at, ..)| (entity, at.translation.truncate())));
    for entity in order {
        let Ok((_, mut transform, mut evading, mut velocity, health, contact, interpolated, sprite, anim)) =
            evaders.get_mut(entity)
        else {
            continue;
        };
        if health.is_dead() {
            continue;
        }
        let Evade { distance, fade, rest } = evading.evade;
        let (look, faded) = evading.looks;
        let mut show = None;
        evading.step = match evading.step {
            Evasion::Ready if struck.contains(&entity) => {
                evading.burn = contact.copied();
                commands.entity(entity).remove::<ContactDamage>().insert(Invulnerable::seconds(FADE_SHIELD));
                show = Some(faded);
                Evasion::FadeOut { left: fade }
            }
            Evasion::Ready => Evasion::Ready,
            Evasion::FadeOut { left } if left <= dt => {
                let position = transform.translation.truncate();
                let away = (position - hero_pos).try_normalize().unwrap_or(Vec2::X);
                let swerve = rng.range(-swerve_most, swerve_most);
                let spot = position + Vec2::from_angle(swerve).rotate(away) * distance;
                transform.translation.x = spot.x;
                transform.translation.y = spot.y;
                if let Some(mut interpolated) = interpolated {
                    interpolated.teleport(spot);
                }
                Evasion::FadeIn { left: fade }
            }
            Evasion::FadeOut { left } => Evasion::FadeOut { left: left - dt },
            Evasion::FadeIn { left } if left <= dt => {
                let burn = evading.burn.take().unwrap_or(ContactDamage::new(0.0));
                commands.entity(entity).remove::<Invulnerable>().insert(burn);
                show = Some(look);
                Evasion::Rest { left: rest }
            }
            Evasion::FadeIn { left } => Evasion::FadeIn { left: left - dt },
            Evasion::Rest { left } if left <= dt => Evasion::Ready,
            Evasion::Rest { left } => Evasion::Rest { left: left - dt },
        };
        if evading.fading() {
            velocity.0 = Vec2::ZERO;
        }
        if let (Some(id), Some(mut sprite), Some(mut anim)) = (show, sprite, anim) {
            sprites.switch(&mut sprite, &mut anim, id);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::{CorePlugin, Player};
    use emberbound_domain::bestiary::{Bestiary, MonsterKind};

    use super::*;

    const DT: f32 = 0.05;

    fn behavior() -> Behavior {
        Bestiary::shipped().monster(MonsterKind::Wisp, 1.0).behavior
    }

    fn app(hero_at: Vec2) -> (App, Entity, Entity) {
        let Behavior::Blink { rest, .. } = behavior() else { panic!("the wisp blinks") };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(GameRng::new(7))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(DT)))
            .add_systems(Update, blink);
        let hero = app.world_mut().spawn((Player, Transform::from_translation(hero_at.extend(0.0)))).id();
        let look = app.world().resource::<SpriteLibrary>().animated(SpriteId::Wisp, 4.0);
        let wisp = app
            .world_mut()
            .spawn((
                Monster { kind: MonsterKind::Wisp, xp_reward: 1 },
                Brain::new(behavior(), 30.0),
                Blinking::new(rest),
                Velocity::default(),
                ContactDamage::new(9.0),
                look,
                Transform::default(),
            ))
            .id();
        // The first update only starts the clock.
        app.update();
        (app, hero, wisp)
    }

    /// Whether the wisp is fading, shielded and burning, and where it is.
    fn state(app: &App, wisp: Entity) -> (bool, bool, bool, Vec2) {
        let world = app.world();
        (
            world.get::<Blinking>(wisp).unwrap().fading(),
            world.get::<Invulnerable>(wisp).is_some(),
            world.get::<ContactDamage>(wisp).is_some(),
            world.get::<Transform>(wisp).unwrap().translation.truncate(),
        )
    }

    /// Steps until the wisp is (`fading`) or is not fading; how many.
    fn steps_until(app: &mut App, wisp: Entity, fading: bool) -> usize {
        (1..=1000)
            .find(|_| {
                app.update();
                state(app, wisp).0 == fading
            })
            .expect("it changes in time")
    }

    #[test]
    fn a_wisp_fades_out_reappears_beside_the_hero_and_darts_at_them() {
        let Behavior::Blink { rest, fade, distance, strike_speed, .. } = behavior() else {
            panic!("the wisp blinks")
        };
        let hero_at = Vec2::new(300.0, 0.0);
        let (mut app, _, wisp) = app(hero_at);
        app.update();
        let velocity = app.world().get::<Velocity>(wisp).unwrap().0;
        assert_eq!(velocity, Vec2::new(30.0, 0.0), "it drifts straight at the hero");

        let out_after = steps_until(&mut app, wisp, true);
        assert!(out_after.abs_diff((rest / DT).round() as usize) <= 2, "fades after its rest");
        let (_, shielded, burns, at) = state(&app, wisp);
        assert!(shielded && !burns, "fading, it cannot be hurt and does not burn");
        assert!(at.distance(hero_at) > 200.0, "still far off");

        // It reappears beside the hero, still fading in.
        for _ in 0..(fade / DT).round() as usize + 1 {
            app.update();
        }
        let (fading, shielded, burns, at) = state(&app, wisp);
        assert!(fading && shielded && !burns, "fading in");
        assert!((at.distance(hero_at) - distance).abs() < 0.5, "{distance} from the hero, at {at}");

        // Then it darts at them, burning, and can be hurt.
        let darts_after = steps_until(&mut app, wisp, false);
        assert!(darts_after.abs_diff((fade / DT).round() as usize) <= 2, "darts after fading in");
        let (_, shielded, burns, at) = state(&app, wisp);
        assert!(!shielded && burns, "solid again");
        assert_eq!(app.world().get::<ContactDamage>(wisp), Some(&ContactDamage::new(9.0)), "its own burn");
        let velocity = app.world().get::<Velocity>(wisp).unwrap().0;
        assert!((velocity.length() - strike_speed).abs() < 0.01);
        assert!(velocity.normalize().dot((hero_at - at).normalize()) > 0.99, "straight at the hero");
    }

    /// An imp at the origin, struck or not, with the hero `hero_at`.
    fn imp_app(hero_at: Vec2) -> (App, Entity, Evade) {
        let spec = Bestiary::shipped().monster(MonsterKind::Imp, 1.0);
        let evade = spec.evades.expect("the imp evades");
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(GameRng::new(7))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(DT)))
            .add_systems(Update, super::evade);
        app.world_mut().spawn((Player, Transform::from_translation(hero_at.extend(0.0))));
        let look = app.world().resource::<SpriteLibrary>().animated(SpriteId::Imp, 4.0);
        let imp = app
            .world_mut()
            .spawn((
                Monster { kind: MonsterKind::Imp, xp_reward: 1 },
                Evading::new(evade, (SpriteId::Imp, SpriteId::ImpFaded)),
                Velocity(Vec2::new(5.0, 0.0)),
                Health::full(spec.max_health),
                ContactDamage::new(6.0),
                look,
                Transform::default(),
            ))
            .id();
        app.update();
        (app, imp, evade)
    }

    fn strike(app: &mut App, imp: Entity, fatal: bool) {
        app.world_mut().write_message(DamageApplied {
            target: imp,
            victim: emberbound_core::ActorKind::Monster(MonsterKind::Imp),
            amount: 5.0,
            critical: false,
            position: Vec2::ZERO,
            fatal,
        });
    }

    /// Whether the imp is fading, shielded and burning, and where it is.
    fn imp_state(app: &App, imp: Entity) -> (bool, bool, bool, Vec2) {
        let world = app.world();
        (
            world.get::<Evading>(imp).unwrap().fading(),
            world.get::<Invulnerable>(imp).is_some(),
            world.get::<ContactDamage>(imp).is_some(),
            world.get::<Transform>(imp).unwrap().translation.truncate(),
        )
    }

    #[test]
    fn a_struck_imp_blinks_away_from_the_hero_and_back_in() {
        let hero_at = Vec2::new(40.0, 0.0);
        let (mut app, imp, Evade { distance, fade, rest }) = imp_app(hero_at);
        app.update();
        assert_eq!(imp_state(&app, imp), (false, false, true, Vec2::ZERO), "unstruck, it stays put");

        strike(&mut app, imp, false);
        app.update();
        let (fading, shielded, burns, at) = imp_state(&app, imp);
        assert!(fading && shielded && !burns && at == Vec2::ZERO, "struck, it fades out where it stood");
        assert_eq!(app.world().get::<Velocity>(imp).unwrap().0, Vec2::ZERO, "and holds still");

        for _ in 0..(fade / DT).round() as usize + 1 {
            app.update();
        }
        let (fading, shielded, _, at) = imp_state(&app, imp);
        assert!(fading && shielded, "fading back in");
        assert!((at.length() - distance).abs() < 0.5, "{distance} from where it stood, at {at}");
        assert!(at.distance(hero_at) > hero_at.length() + distance * 0.5, "away from the hero: {at}");

        for _ in 0..(fade / DT).round() as usize + 1 {
            app.update();
        }
        let (fading, shielded, burns, _) = imp_state(&app, imp);
        assert!(!fading && !shielded && burns, "solid and burning again");
        assert_eq!(app.world().get::<ContactDamage>(imp), Some(&ContactDamage::new(6.0)));

        // While it rests, a blow does not send it off again.
        strike(&mut app, imp, false);
        app.update();
        assert!(!imp_state(&app, imp).0, "it rests for {rest}s before it can blink again");
    }

    #[test]
    fn a_killing_blow_is_no_reason_to_blink() {
        let (mut app, imp, _) = imp_app(Vec2::new(40.0, 0.0));
        strike(&mut app, imp, true);
        app.update();
        assert!(!imp_state(&app, imp).0);
    }
}
