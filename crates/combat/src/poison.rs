//! A dune scorpion's sting poisons the hero, and the poison wears them
//! down and then off.
//!
//! [`sting`]: when the hero is hurt (a hit landed) while a [`Venomous`]
//! monster touches them, its touch stung, and the hero is [`Poisoned`] (by
//! the strongest venom touching them; a fresh sting starts the time over,
//! stings do not add up). [`wear`]: the poison drains health on the run's
//! clock, never below 1 (the drain gives no mercy window, so it must not
//! be what kills), counts down and is removed once it runs out.

use bevy::prelude::*;
use emberbound_core::{Body, ContactDamage, DamageApplied, Health, Player, Poisoned, Venomous};
use emberbound_domain::bestiary::Venom;

/// The poison never takes the last of the health.
const FLOOR: f32 = 1.0;

type Hero<'w, 's> =
    Single<'w, 's, (Entity, &'static Transform, &'static Body, Option<&'static mut Poisoned>), With<Player>>;

/// Runs right after the damage is settled, with the bodies where the
/// touches were checked (`contact::touch`): nothing moves in between.
pub fn sting(
    mut hits: MessageReader<DamageApplied>,
    mut hero: Hero,
    stingers: Query<(&Transform, &Body, &Venomous, &Health), (With<ContactDamage>, Without<Player>)>,
    mut commands: Commands,
) {
    let (hero_entity, hero_at, hero_body, poisoned) = &mut *hero;
    let hurt = hits.read().any(|hit| hit.target == *hero_entity && !hit.fatal);
    if !hurt {
        return;
    }
    let feet = hero_at.translation.truncate();
    let venom = stingers
        .iter()
        .filter(|(at, body, _, health)| {
            !health.is_dead() && at.translation.truncate().distance(feet) < body.radius + hero_body.radius
        })
        .map(|(_, _, venomous, _)| venomous.0)
        .reduce(|a, b| Venom {
            per_second: a.per_second.max(b.per_second),
            seconds: a.seconds.max(b.seconds),
        });
    let Some(Venom { per_second, seconds }) = venom else { return };
    let fresh = Poisoned { per_second, remaining: seconds };
    match poisoned {
        Some(poison) => {
            let worse = poison.worst(fresh);
            if **poison != worse {
                **poison = worse;
            }
        }
        // A leech or a puddle may have poisoned the hero earlier this same
        // step, through commands not yet applied: keep the worse of the two
        // rather than overwrite it.
        None => {
            commands
                .entity(*hero_entity)
                .entry::<Poisoned>()
                .and_modify(move |mut poison| {
                    let worse = poison.worst(fresh);
                    if *poison != worse {
                        *poison = worse;
                    }
                })
                .or_insert(fresh);
        }
    }
}

pub fn wear(
    time: Res<Time>,
    mut poisoned: Query<(Entity, &mut Poisoned, &mut Health)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (entity, mut poison, mut health) in &mut poisoned {
        let drain = (poison.per_second * dt).min(health.current() - FLOOR);
        if drain > 0.0 && !health.is_dead() {
            health.damage(drain);
        }
        poison.remaining -= dt;
        if poison.remaining <= 0.0 {
            commands.entity(entity).try_remove::<Poisoned>();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    fn app(health: f32) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .add_systems(Update, wear);
        let mut full = Health::full(100.0);
        full.set_current(health);
        let hero = app.world_mut().spawn((full, Poisoned { per_second: 3.0, remaining: 1.0 })).id();
        // The first update only starts the clock.
        app.update();
        (app, hero)
    }

    fn health(app: &App, hero: Entity) -> f32 {
        app.world().get::<Health>(hero).unwrap().current()
    }

    #[test]
    fn poison_drains_health_for_its_seconds_then_wears_off() {
        let (mut app, hero) = app(50.0);
        for _ in 0..9 {
            app.update();
            assert!(app.world().get::<Poisoned>(hero).is_some(), "still poisoned");
        }
        for _ in 0..2 {
            app.update();
        }
        assert!(app.world().get::<Poisoned>(hero).is_none(), "worn off");
        let lost = 50.0 - health(&app, hero);
        assert!((lost - 3.0).abs() < 0.31, "about 3 a second for a second, lost {lost}");
        app.update();
        assert_eq!(50.0 - health(&app, hero), lost, "no more once it wore off");
    }

    fn venom() -> Venom {
        emberbound_domain::bestiary::Bestiary::shipped()
            .monster(emberbound_domain::bestiary::MonsterKind::DuneScorpion, 1.0)
            .venom
            .expect("dune scorpions are venomous")
    }

    /// The hero, a scorpion `at` from them, and whether the hero was hurt
    /// this step; the hero's poison after it.
    fn stung(at: Vec2, hurt: bool, poisoned: Option<Poisoned>) -> Option<Poisoned> {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_message::<DamageApplied>().add_systems(Update, sting);
        let hero =
            app.world_mut().spawn((Player, Body { radius: 5.0, walks: true }, Transform::default())).id();
        if let Some(poison) = poisoned {
            app.world_mut().entity_mut(hero).insert(poison);
        }
        app.world_mut().spawn((
            Venomous(venom()),
            ContactDamage::new(8.0),
            Body { radius: 6.0, walks: true },
            Health::full(30.0),
            Transform::from_translation(at.extend(0.0)),
        ));
        if hurt {
            app.world_mut().write_message(DamageApplied {
                target: hero,
                victim: emberbound_core::ActorKind::Hero,
                amount: 8.0,
                critical: false,
                position: Vec2::ZERO,
                fatal: false,
            });
        }
        app.update();
        app.world().get::<Poisoned>(hero).copied()
    }

    #[test]
    fn a_sting_that_lands_poisons_the_hero() {
        let venom = venom();
        let fresh = Poisoned { per_second: venom.per_second, remaining: venom.seconds };
        assert_eq!(stung(Vec2::new(8.0, 0.0), true, None), Some(fresh));
        assert_eq!(stung(Vec2::new(8.0, 0.0), false, None), None, "a touch that did not hurt");
        assert_eq!(stung(Vec2::new(30.0, 0.0), true, None), None, "hurt by something else");
        // A fresh sting starts the poison over.
        let fading = Poisoned { remaining: 0.5, ..fresh };
        assert_eq!(stung(Vec2::new(8.0, 0.0), true, Some(fading)), Some(fresh));
    }

    /// A sting landing in the step a stronger poison (a leech's or a
    /// puddle's, laid through commands) was laid keeps the stronger one.
    #[test]
    fn a_sting_keeps_a_stronger_poison_laid_the_same_step() {
        let venom = venom();
        let strong = Poisoned { per_second: venom.per_second * 3.0, remaining: venom.seconds * 0.5 };
        let mut app = App::new();
        let lay = move |hero: Single<Entity, With<Player>>, mut commands: Commands| {
            commands.entity(*hero).insert(strong);
        };
        app.add_plugins(MinimalPlugins)
            .add_message::<DamageApplied>()
            .add_systems(Update, (lay, sting).chain_ignore_deferred());
        let hero =
            app.world_mut().spawn((Player, Body { radius: 5.0, walks: true }, Transform::default())).id();
        app.world_mut().spawn((
            Venomous(venom),
            ContactDamage::new(8.0),
            Body { radius: 6.0, walks: true },
            Health::full(30.0),
            Transform::from_xyz(8.0, 0.0, 0.0),
        ));
        app.world_mut().write_message(DamageApplied {
            target: hero,
            victim: emberbound_core::ActorKind::Hero,
            amount: 8.0,
            critical: false,
            position: Vec2::ZERO,
            fatal: false,
        });
        app.update();
        let expected = strong.worst(Poisoned { per_second: venom.per_second, remaining: venom.seconds });
        assert_eq!(app.world().get::<Poisoned>(hero).copied(), Some(expected));
    }

    #[test]
    fn poison_never_kills() {
        let (mut app, hero) = app(1.2);
        for _ in 0..12 {
            app.update();
        }
        assert_eq!(health(&app, hero), 1.0);
    }
}
