//! More animated kut (#373, #374): powers that go off by themselves every
//! few seconds while their kut is held. Thunderhead strikes the nearest
//! monster with a bolt from the sky; the Frost Nova bursts a ring of frost
//! out from the hero that hurts and chills what it reaches. Their chills
//! wait in [`Frost`] like Rimebite's, so this module needs no `Commands`;
//! their looks are [`FxRequest`]s.
//!
//! Each power keeps its clock in its own system's [`Local`], not in a new
//! resource: a new resource shifts the order entities are spawned in, and
//! with it every run that came before. A clock starts over when the run's
//! clock does (a new run), and whenever the kut is not held.

use bevy::prelude::*;
use emberbound_core::{
    Body, Chilled, DamageRequest, FxKind, FxRequest, Health, HeroState, Invulnerable, Player, RunStats, Team,
    Tuning,
};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::powers::Pulse;

use crate::rimebite::Frost;

/// One power's clock, and the run's time it last saw.
#[derive(Default, Debug)]
pub struct Clock {
    pulse: Pulse,
    seen: f32,
}

impl Clock {
    /// Lets `dt` pass at the run's time `elapsed`; whether the power goes off.
    fn beat(&mut self, elapsed: f32, held: bool, dt: f32, every: f32) -> bool {
        if elapsed < self.seen {
            // A new run.
            self.pulse = Pulse::default();
        }
        self.seen = elapsed;
        self.pulse.beat(held, dt, every)
    }
}

/// Those a power may strike: not the hero, nor what cannot be hurt now (a
/// burrowed sand wurm, a hydra's body its heads guard).
type Targets<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static Transform, &'static Team, &'static Health, &'static Body),
    (Without<Player>, Without<Invulnerable>),
>;

/// Who a power may reach: every standing monster of the horde that can be
/// hurt, with where it stands and how wide it is.
fn horde(targets: &Targets) -> Vec<(Entity, Vec2, f32)> {
    targets
        .iter()
        .filter(|(_, _, team, health, _)| **team == Team::Horde && !health.is_dead())
        .map(|(target, transform, _, _, body)| (target, transform.translation.truncate(), body.radius))
        .collect()
}

/// Thunderhead: every few seconds a bolt strikes the monster nearest the
/// hero within reach. With none in reach it strikes nothing that beat.
pub fn thunder(
    time: Res<Time>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    stats: Res<RunStats>,
    mut clock: Local<Clock>,
    hero: Single<(&Transform, &Health), With<Player>>,
    targets: Targets,
    mut damage: MessageWriter<DamageRequest>,
    mut fx: MessageWriter<FxRequest>,
) {
    let shape = &tuning.boons.powers;
    let strength = hero_state.stats.thunder_damage;
    let (hero_transform, health) = *hero;
    let held = strength > 0.0 && !health.is_dead();
    if !clock.beat(stats.elapsed, held, time.delta_secs(), shape.thunder_every) {
        return;
    }
    let origin = hero_transform.translation.truncate();
    let nearest = horde(&targets)
        .into_iter()
        .map(|(target, at, radius)| (target, at, at.distance(origin) - radius))
        .filter(|(.., gap)| *gap <= shape.thunder_range)
        // Ties go to the lower entity, so the strike never depends on the
        // order the query walks in.
        .min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)));
    if let Some((target, at, _)) = nearest {
        let attack = AttackProfile::flat(strength, shape.thunder_knockback);
        // Thrown away from the hero.
        damage.write(DamageRequest { target, attack, origin });
        fx.write(FxRequest::at(FxKind::SkyBolt, at));
    }
}

/// Frost Nova: every few seconds a ring of frost bursts out from the hero,
/// hurting, throwing back and chilling every monster it reaches.
#[allow(clippy::too_many_arguments)]
pub fn frost_nova(
    time: Res<Time>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    stats: Res<RunStats>,
    mut clock: Local<Clock>,
    hero: Single<(&Transform, &Health), With<Player>>,
    targets: Targets,
    mut frost: ResMut<Frost>,
    mut damage: MessageWriter<DamageRequest>,
    mut fx: MessageWriter<FxRequest>,
) {
    let shape = &tuning.boons.powers;
    let strength = hero_state.stats.frost_nova_damage;
    let (hero_transform, health) = *hero;
    let held = strength > 0.0 && !health.is_dead();
    if !clock.beat(stats.elapsed, held, time.delta_secs(), shape.frost_every) {
        return;
    }
    let origin = hero_transform.translation.truncate();
    let attack = AttackProfile::flat(strength, shape.frost_knockback);
    let chill = Chilled { slow: shape.frost_slow, remaining: shape.frost_chill_seconds };
    for (target, at, radius) in horde(&targets) {
        if at.distance(origin) - radius > shape.frost_radius {
            continue;
        }
        damage.write(DamageRequest { target, attack, origin });
        if chill.slow > 0.0 && chill.remaining > 0.0 {
            frost.owe(target, chill);
        }
    }
    fx.write(FxRequest::between(FxKind::FrostRing, origin, origin + Vec2::X * shape.frost_radius));
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    const BODY: Body = Body { radius: 5.0, walks: true };
    const FRAME: Duration = Duration::from_millis(100);

    fn app(bolt: f32, ring: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<DamageRequest>()
            .add_message::<FxRequest>()
            .init_resource::<Tuning>()
            .init_resource::<HeroState>()
            .init_resource::<RunStats>()
            .init_resource::<Frost>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
            .add_systems(Update, (thunder, frost_nova).chain());
        let mut hero_state = app.world_mut().resource_mut::<HeroState>();
        hero_state.stats.thunder_damage = bolt;
        hero_state.stats.frost_nova_damage = ring;
        app.world_mut().spawn((Player, Transform::default(), Health::full(100.0)));
        app.update();
        app
    }

    fn spawn(app: &mut App, team: Team, x: f32) -> Entity {
        let at = Transform::from_xyz(x, 0.0, 0.0);
        app.world_mut().spawn((team, BODY, at, Health::full(50.0))).id()
    }

    /// Plays `seconds`; the damage requests and effects written.
    fn play(app: &mut App, seconds: f32) -> (Vec<DamageRequest>, Vec<FxRequest>) {
        let frames = (seconds / FRAME.as_secs_f32()).round() as usize;
        let (mut blows, mut looks) = (Vec::new(), Vec::new());
        for _ in 0..frames {
            app.update();
            blows.extend(app.world_mut().resource_mut::<Messages<DamageRequest>>().drain());
            looks.extend(app.world_mut().resource_mut::<Messages<FxRequest>>().drain());
        }
        (blows, looks)
    }

    #[test]
    fn thunder_strikes_the_nearest_monster_in_reach_once_a_wait() {
        let mut app = app(16.0, 0.0);
        let every = app.world().resource::<Tuning>().boons.powers.thunder_every;
        let near = spawn(&mut app, Team::Horde, 40.0);
        let _far = spawn(&mut app, Team::Horde, 90.0);
        let _ally = spawn(&mut app, Team::Hero, 10.0);
        let _beyond = spawn(&mut app, Team::Horde, -400.0);
        let (blows, looks) = play(&mut app, every * 2.0 + 0.05);
        assert_eq!(blows.len(), 2, "one bolt a wait");
        assert!(blows.iter().all(|blow| blow.target == near && blow.attack.damage == 16.0));
        assert!(looks.iter().all(|look| look.kind == FxKind::SkyBolt && look.position.x == 40.0));
        assert_eq!(looks.len(), 2);
    }

    /// A burrowed sand wurm under the hero's feet draws no bolt away from the
    /// monster next to it.
    #[test]
    fn thunder_passes_over_what_cannot_be_hurt() {
        let mut app = app(16.0, 0.0);
        let every = app.world().resource::<Tuning>().boons.powers.thunder_every;
        let burrowed = spawn(&mut app, Team::Horde, 5.0);
        app.world_mut().entity_mut(burrowed).insert(Invulnerable::seconds(100.0));
        let open = spawn(&mut app, Team::Horde, 40.0);
        let (blows, _) = play(&mut app, every + 0.05);
        assert_eq!(blows.iter().map(|blow| blow.target).collect::<Vec<_>>(), vec![open]);
    }

    #[test]
    fn frost_nova_hurts_and_chills_everything_in_its_ring() {
        let mut app = app(0.0, 10.0);
        let shape = app.world().resource::<Tuning>().boons.powers;
        let inside = spawn(&mut app, Team::Horde, shape.frost_radius - 10.0);
        let edge = spawn(&mut app, Team::Horde, -(shape.frost_radius + 4.0));
        let _outside = spawn(&mut app, Team::Horde, shape.frost_radius + 40.0);
        let (blows, looks) = play(&mut app, shape.frost_every + 0.05);
        let mut struck: Vec<Entity> = blows.iter().map(|blow| blow.target).collect();
        struck.sort();
        let mut expected = vec![inside, edge];
        expected.sort();
        assert_eq!(struck, expected);
        let owed = app.world_mut().resource_mut::<Frost>().take();
        assert_eq!(owed.len(), 2);
        assert!(owed.iter().all(|(_, chill)| chill.slow == shape.frost_slow));
        assert_eq!(looks.len(), 1);
        assert_eq!(looks[0].kind, FxKind::FrostRing);
        assert_eq!(looks[0].to, Some(Vec2::X * shape.frost_radius));
    }

    #[test]
    fn nothing_goes_off_without_the_kut() {
        let mut app = app(0.0, 0.0);
        spawn(&mut app, Team::Horde, 20.0);
        let (blows, looks) = play(&mut app, 12.0);
        assert!(blows.is_empty() && looks.is_empty());
    }

    /// A clock starts over with a new run, so a run that begins with the
    /// kut (a daily's) never inherits the last run's wait.
    #[test]
    fn a_clock_starts_over_with_a_new_run() {
        let mut clock = Clock::default();
        assert!(!clock.beat(10.0, true, 2.0, 2.5));
        assert!(!clock.beat(0.1, true, 2.0, 2.5), "a new run waits a full beat");
        assert!(clock.beat(2.1, true, 0.5, 2.5));
    }
}
