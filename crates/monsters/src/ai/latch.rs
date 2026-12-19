//! A leech `latches`: once it touches the hero it clings to them, its bite
//! put away, and drains them by its venom ([`Poisoned`]: `combat` drains
//! the health, never below 1, and lets it wear off) for as long as it
//! holds on. A dash (or a roll, or a step through the shadows) or any blow
//! that lands on it shakes it off; it then lets go for a moment before it
//! can latch again. Every leech lets go of a hero who falls, and none
//! latches on again before a paid revive's cover is over, so the revive
//! starts clean.

use bevy::prelude::*;
use emberbound_core::{
    Body, ContactDamage, DamageApplied, GameCue, Monster, Player, Poisoned, Tuning, Velocity, Venomous,
};
use emberbound_domain::economy::REVIVE_COVER_SECONDS;

// How close to touching the hero a leech latches on (`reach`), how far
// inside the hero's body it clings, on the side it came from (`cling`, a
// share of their radius), and how long one that was shaken off waits before
// it can latch again (`shaken`) are data: `ai.latch` in
// `assets/data/bestiary.ron`.

/// A leech that latches on, whether it holds on, and its bite while it
/// does.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Latcher {
    hold: Hold,
    /// Its touch, put away while it clings.
    bite: Option<ContactDamage>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Hold {
    /// Free, and hunting as its behaviour says.
    Free,
    /// Clinging to the hero, `offset` from their feet.
    Latched { offset: Vec2 },
    /// Shaken off: it can latch again in `left` seconds.
    Shaken { left: f32 },
}

impl Latcher {
    pub fn new() -> Self {
        Self { hold: Hold::Free, bite: None }
    }

    /// One already clinging to the hero, for tests elsewhere in the crate.
    #[cfg(test)]
    pub(crate) fn clinging() -> Self {
        Self { hold: Hold::Latched { offset: Vec2::ZERO }, bite: None }
    }

    /// Whether it clings to the hero.
    pub fn latched(&self) -> bool {
        matches!(self.hold, Hold::Latched { .. })
    }

    /// Shakes it off the hero: its bite back on `entity`, and `shaken`
    /// seconds before it can latch again.
    fn shake_off(&mut self, entity: Entity, shaken: f32, commands: &mut Commands) {
        let bite = self.bite.take().unwrap_or(ContactDamage::new(0.0));
        commands.entity(entity).insert(bite);
        self.hold = Hold::Shaken { left: shaken };
    }
}

type Hero<'w, 's> = Single<
    'w,
    's,
    (Entity, &'static Transform, &'static Body, Option<&'static mut Poisoned>),
    (With<Player>, Without<Monster>),
>;

type Leech<'a> = (
    Entity,
    &'a mut Transform,
    &'a Body,
    &'a Venomous,
    &'a mut Latcher,
    &'a mut Velocity,
    Option<&'a ContactDamage>,
);

/// Runs after the leeches' own behaviour, so a clinging leech's step is
/// this one's.
pub(super) fn latch(
    time: Res<Time>,
    mut hero: Hero,
    mut cues: MessageReader<GameCue>,
    mut hits: MessageReader<DamageApplied>,
    tuning: Res<Tuning>,
    mut leeches: Query<Leech, (With<Monster>, Without<Player>)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let ai = &tuning.bestiary.ai.latch;
    // Read every cue, so none is left over for the next step.
    let dashed = cues.read().filter(|cue| **cue == GameCue::Dash).count() > 0;
    let struck: Vec<Entity> = hits.read().map(|hit| hit.target).collect();
    let (hero_entity, hero_at, hero_body, poisoned) = &mut *hero;
    let feet = hero_at.translation.truncate();
    // The strongest drain of the leeches clinging on, if any.
    let mut drain: Option<(f32, f32)> = None;
    for (entity, mut transform, body, venomous, mut latcher, mut velocity, contact) in &mut leeches {
        let position = transform.translation.truncate();
        latcher.hold = match latcher.hold {
            Hold::Latched { .. } if dashed || struck.contains(&entity) => {
                latcher.shake_off(entity, ai.shaken, &mut commands);
                latcher.hold
            }
            Hold::Latched { offset } => {
                let at = feet + offset;
                transform.translation.x = at.x;
                transform.translation.y = at.y;
                velocity.0 = Vec2::ZERO;
                let venom = venomous.0;
                drain = Some(drain.map_or((venom.per_second, venom.seconds), |(per_second, seconds)| {
                    (per_second.max(venom.per_second), seconds.max(venom.seconds))
                }));
                Hold::Latched { offset }
            }
            Hold::Free if position.distance(feet) <= body.radius + hero_body.radius + ai.reach => {
                latcher.bite = contact.copied();
                commands.entity(entity).remove::<ContactDamage>();
                let side = (position - feet).try_normalize().unwrap_or(Vec2::X);
                velocity.0 = Vec2::ZERO;
                Hold::Latched { offset: side * hero_body.radius * ai.cling }
            }
            Hold::Free => Hold::Free,
            Hold::Shaken { left } if left <= dt => Hold::Free,
            Hold::Shaken { left } => Hold::Shaken { left: left - dt },
        };
    }
    // Clinging leeches keep the hero poisoned; once the last lets go the
    // poison wears off on its own.
    let Some((per_second, seconds)) = drain else { return };
    let fresh = Poisoned { per_second, remaining: seconds };
    super::poison_hero(&mut commands, *hero_entity, poisoned.as_mut(), fresh);
}

/// Runs instead of [`latch`] while the hero is down: every leech that
/// clings to them lets go, and every leech waits out a paid revive's cover
/// (and a moment more, as any shaken leech does) before it can latch on,
/// so none drains the hero through it. As none holds on after a revive,
/// the dashes and blows that `latch` reads late, in its first step after
/// it, shake nothing off and meet no fresh hold.
pub(super) fn let_go(
    tuning: Res<Tuning>,
    mut leeches: Query<(Entity, &mut Latcher)>,
    mut commands: Commands,
) {
    let shaken = tuning.bestiary.ai.latch.shaken;
    for (entity, mut latcher) in &mut leeches {
        if latcher.latched() {
            latcher.shake_off(entity, shaken, &mut commands);
        }
        latcher.hold = Hold::Shaken { left: REVIVE_COVER_SECONDS + shaken };
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::{ActorKind, Health};
    use emberbound_domain::bestiary::{Bestiary, MonsterKind};

    use super::*;

    const DT: f32 = 0.05;
    /// The shipped clinging and wait.
    const CLING: f32 = 0.7;
    const SHAKEN: f32 = 1.2;

    #[test]
    fn the_tests_play_the_shipped_latch_numbers() {
        let latch = Bestiary::shipped().ai.latch;
        assert_eq!((latch.cling, latch.shaken), (CLING, SHAKEN));
    }

    fn venom() -> emberbound_domain::bestiary::Venom {
        Bestiary::shipped().monster(MonsterKind::Leech, 1.0).venom.expect("leeches drain by venom")
    }

    fn app(leech_at: Vec2) -> (App, Entity, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<GameCue>()
            .add_message::<DamageApplied>()
            .init_resource::<Tuning>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(DT)))
            // As in the game: they let go while the hero is down.
            .add_systems(
                Update,
                (let_go.run_if(not(crate::hero::hero_alive)), latch.run_if(crate::hero::hero_alive)).chain(),
            );
        let hero = app
            .world_mut()
            .spawn((Player, Health::full(10.0), Body { radius: 5.0, walks: true }, Transform::default()))
            .id();
        let leech = app
            .world_mut()
            .spawn((
                Monster { kind: MonsterKind::Leech, xp_reward: 1 },
                Body { radius: 4.0, walks: true },
                Venomous(venom()),
                Latcher::new(),
                Velocity(Vec2::new(-50.0, 0.0)),
                ContactDamage::new(3.0),
                Transform::from_translation(leech_at.extend(0.0)),
            ))
            .id();
        // The first update only starts the clock.
        app.update();
        (app, hero, leech)
    }

    fn latched(app: &App, leech: Entity) -> bool {
        app.world().get::<Latcher>(leech).unwrap().latched()
    }

    fn move_hero(app: &mut App, hero: Entity, to: Vec2) {
        app.world_mut().get_mut::<Transform>(hero).unwrap().translation = to.extend(0.0);
    }

    #[test]
    fn a_leech_latches_on_rides_along_and_drains() {
        let (mut app, hero, leech) = app(Vec2::new(30.0, 0.0));
        app.update();
        assert!(!latched(&app, leech), "too far to latch");
        assert_eq!(app.world().get::<Poisoned>(hero), None);

        app.world_mut().get_mut::<Transform>(leech).unwrap().translation = Vec3::new(9.5, 0.0, 0.0);
        app.update();
        assert!(latched(&app, leech), "a touch latches it on");
        assert!(app.world().get::<ContactDamage>(leech).is_none(), "its bite put away");
        app.update();
        let venom = venom();
        assert_eq!(
            app.world().get::<Poisoned>(hero),
            Some(&Poisoned { per_second: venom.per_second, remaining: venom.seconds }),
            "it drains while it clings"
        );

        // It rides along with the hero, on the side it came from.
        move_hero(&mut app, hero, Vec2::new(-40.0, 20.0));
        app.update();
        let at = app.world().get::<Transform>(leech).unwrap().translation.truncate();
        assert!(at.distance(Vec2::new(-40.0, 20.0) + Vec2::X * 5.0 * CLING) < 0.01, "clinging at {at}");
    }

    #[test]
    fn a_dash_or_a_blow_shakes_it_off_for_a_moment() {
        for shake in ["dash", "blow"] {
            let (mut app, _, leech) = app(Vec2::new(9.0, 0.0));
            app.update();
            assert!(latched(&app, leech));
            match shake {
                "dash" => {
                    app.world_mut().write_message(GameCue::Dash);
                }
                _ => {
                    app.world_mut().write_message(DamageApplied {
                        target: leech,
                        victim: ActorKind::Monster(MonsterKind::Leech),
                        amount: 2.0,
                        critical: false,
                        position: Vec2::ZERO,
                        fatal: false,
                    });
                }
            }
            app.update();
            assert!(!latched(&app, leech), "a {shake} shakes it off");
            assert_eq!(
                app.world().get::<ContactDamage>(leech),
                Some(&ContactDamage::new(3.0)),
                "it bites again"
            );
            // Still touching, it waits a moment before it latches again.
            let again = (1..100).find(|_| {
                app.update();
                latched(&app, leech)
            });
            let waited = again.expect("it latches again") as f32 * DT;
            assert!((waited - SHAKEN).abs() <= 2.5 * DT, "after {waited} s ({shake})");
        }
    }

    #[test]
    fn a_revived_hero_is_not_poisoned_again_by_a_leech_that_held_on_when_they_fell() {
        let (mut app, hero, leech) = app(Vec2::new(9.0, 0.0));
        app.update();
        app.update();
        assert!(latched(&app, leech));
        assert!(app.world().get::<Poisoned>(hero).is_some());

        // The hero falls, a dash and a blow on the leech still unread.
        app.world_mut().get_mut::<Health>(hero).unwrap().damage(100.0);
        assert!(app.world().get::<Health>(hero).unwrap().is_dead());
        app.world_mut().write_message(GameCue::Dash);
        app.update();
        assert!(!latched(&app, leech), "it lets go of the fallen hero");
        assert_eq!(app.world().get::<ContactDamage>(leech), Some(&ContactDamage::new(3.0)), "it bites again");

        // A paid revive, as `DeathScreen::revive` does it: back on their feet
        // and clean of poison, the leech still at their side.
        app.world_mut().get_mut::<Health>(hero).unwrap().revive(0.5);
        app.world_mut().entity_mut(hero).remove::<Poisoned>();
        app.world_mut().write_message(DamageApplied {
            target: leech,
            victim: ActorKind::Monster(MonsterKind::Leech),
            amount: 2.0,
            critical: false,
            position: Vec2::ZERO,
            fatal: false,
        });
        for _ in 0..(REVIVE_COVER_SECONDS / DT) as usize {
            app.update();
            assert!(!latched(&app, leech), "no latching on through the revive's cover");
            assert_eq!(app.world().get::<Poisoned>(hero), None, "the revived hero stays clean");
        }

        // Once the cover is over, and a moment more, it latches on again.
        let again = (1..100).find(|_| {
            app.update();
            latched(&app, leech)
        });
        let waited = again.expect("it latches again") as f32 * DT;
        assert!((waited - SHAKEN).abs() <= 2.5 * DT, "after {waited} s more");
    }

    #[test]
    fn a_leech_and_a_puddle_poisoning_together_leave_the_worse_poison() {
        let mut app = App::new();
        let hero = app.world_mut().spawn_empty().id();
        let (weak, strong) =
            (Poisoned { per_second: 1.0, remaining: 6.0 }, Poisoned { per_second: 4.0, remaining: 2.0 });
        for (first, second) in [(weak, strong), (strong, weak)] {
            app.world_mut().entity_mut(hero).remove::<Poisoned>();
            // Both see an unpoisoned hero, as two systems of one step do.
            let mut commands = app.world_mut().commands();
            super::super::poison_hero(&mut commands, hero, None, first);
            super::super::poison_hero(&mut commands, hero, None, second);
            app.world_mut().flush();
            assert_eq!(
                app.world().get::<Poisoned>(hero),
                Some(&Poisoned { per_second: 4.0, remaining: 6.0 }),
                "the stronger drain for the longer time, whichever came first"
            );
        }
    }
}
