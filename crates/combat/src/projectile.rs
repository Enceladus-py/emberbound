//! Projectiles of both sides: launched on request, flown by `world`'s
//! movement system, and tested here against the opposing team. A bursting
//! shot also hits what stands around its impact; a returning one turns back
//! halfway through its flight; a homing one steers toward the nearest
//! target (see [`ShotFlight`]). A chilling or cursing shot lays its chill
//! or curse on what it hits; a blooming one leaves healing moss where it
//! lands (see [`crate::bloom`]). While the Bastion's Bulwark holds, the
//! horde's shots that reach the hero are turned back on the horde.

use bevy::prelude::*;
use emberbound_core::{
    Body, Chilled, DamageRequest, FxKind, FxRequest, GameState, Guarding, Health, Invulnerable, Player,
    Shielded, ShotFlight, ShotSide, SpawnProjectile, SpriteLibrary, Team, Tuning, Velocity, layer,
};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::companion::{Chill, Curse};

const PROJECTILE_FPS: f32 = 10.0;
/// Knockback originates this far behind the projectile, so victims are pushed
/// along its flight path rather than away from an arbitrary overlap point.
const IMPACT_SETBACK: f32 = 6.0;

/// A shot in flight.
#[derive(Component)]
pub struct Projectile {
    team: Team,
    attack: AttackProfile,
    radius: f32,
    lifetime: Timer,
    /// Extra targets it may still pass through.
    pierce: u32,
    /// Targets it already hurt; a piercing shot hits each only once.
    already_hit: Vec<Entity>,
    /// It hit its last target and waits for clean-up.
    spent: bool,
    flight: ShotFlight,
    /// A returning shot is on its way back.
    turned: bool,
    /// What it hits is chilled (a frost breath's shards).
    chill: Option<Chill>,
    /// What it hits is cursed a stack more (a shadow breath's bolts).
    curse: Option<Curse>,
}

impl Projectile {
    /// Whether this shot, at `position`, meets one of `team` at `at`, `radius` wide.
    pub(crate) fn meets(&self, team: Team, position: Vec2, at: Vec2, radius: f32) -> bool {
        self.team != team
            && !self.spent
            && !self.lifetime.is_finished()
            && position.distance(at) < self.radius + radius
    }
}

pub fn launch(
    mut requests: MessageReader<SpawnProjectile>,
    library: Res<SpriteLibrary>,
    mut commands: Commands,
) {
    for request in requests.read() {
        let heading = request.velocity.normalize_or(Vec2::X);
        commands.spawn((
            library.animated(request.sprite, PROJECTILE_FPS),
            Transform::from_translation(request.position.extend(layer::PROJECTILE))
                .with_rotation(Quat::from_rotation_z(heading.to_angle())),
            Velocity(request.velocity),
            ShotSide(request.team),
            Projectile {
                team: request.team,
                attack: request.attack,
                radius: request.radius,
                lifetime: Timer::from_seconds(request.lifetime, TimerMode::Once),
                pierce: request.pierce,
                already_hit: Vec::new(),
                spent: false,
                flight: request.flight,
                turned: false,
                chill: request.chill,
                curse: request.curse,
            },
            DespawnOnExit(GameState::InRun),
        ));
    }
}

/// Steers each homing shot toward the nearest living target of the other
/// side within its seek range, turning by at most its turn rate. The shot
/// keeps its speed; with nothing in range it flies straight on.
pub fn home(
    time: Res<Time>,
    mut projectiles: Query<(&mut Transform, &mut Velocity, &Projectile)>,
    targets: Query<(&Transform, &Team, &Health, Has<Invulnerable>), Without<Projectile>>,
) {
    for (mut transform, mut velocity, projectile) in &mut projectiles {
        let ShotFlight::Homing { seek, turn } = projectile.flight else { continue };
        if projectile.spent {
            continue;
        }
        let position = transform.translation.truncate();
        let nearest = targets
            .iter()
            // Homing shots pass over a burrowed sand wurm, which can't be hurt;
            // a hero's mercy frames don't shake off the horde's homing shots.
            .filter(|(_, team, health, shielded)| {
                **team != projectile.team && !health.is_dead() && !(*shielded && **team == Team::Horde)
            })
            .map(|(target, ..)| target.translation.truncate() - position)
            .filter(|offset| offset.length() <= seek)
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
        let Some(offset) = nearest else { continue };
        let heading = velocity.0.normalize_or(Vec2::X);
        let Some(wanted) = offset.try_normalize() else { continue };
        let max_turn = turn * time.delta_secs();
        let angle = heading.angle_to(wanted).clamp(-max_turn, max_turn);
        velocity.0 = Vec2::from_angle(angle).rotate(velocity.0);
        transform.rotation = Quat::from_rotation_z(velocity.0.to_angle());
    }
}

/// While the Bastion's Bulwark holds ([`Guarding`]), every horde shot that
/// comes within reach of the hero flies straight back the way it came, as
/// the hero's own, with the same blow: it can hit every monster again (one
/// it had already passed through included), never the hero. An elder
/// dragon's breath comes back at it too: the Bastion's retaliation. A shot
/// is turned back the Bulwark's `ward_margin` beyond where it would strike
/// the hero, so it never reaches them first.
pub fn reflect(
    tuning: Res<Tuning>,
    hero: Query<(&Transform, &Body), (With<Player>, With<Guarding>)>,
    mut projectiles: Query<(&mut Transform, &mut Velocity, &mut Projectile, &mut ShotSide), Without<Player>>,
    mut fx: MessageWriter<FxRequest>,
) {
    let Ok((hero, body)) = hero.single() else { return };
    let hero = hero.translation.truncate();
    let ward_margin = tuning.roster.bulwark().ward_margin;
    for (mut transform, mut velocity, mut projectile, mut side) in &mut projectiles {
        let position = transform.translation.truncate();
        let reach = projectile.radius + body.radius + ward_margin;
        if projectile.team != Team::Horde || projectile.spent || position.distance(hero) > reach {
            continue;
        }
        projectile.team = Team::Hero;
        // Its glow turns the hero's colour with it.
        side.0 = Team::Hero;
        projectile.already_hit.clear();
        // A homing shot keeps seeking, now the horde.
        velocity.0 = -velocity.0;
        transform.rotate_z(std::f32::consts::PI);
        fx.write(FxRequest::at(FxKind::HitSpark, position));
    }
}

/// Shields that may turn a shot aside, and where their bearers stand.
type Shields<'w, 's> = Query<'w, 's, (&'static Transform, &'static Shielded)>;

/// Lays what `projectile` carries on `target`, struck from `origin`:
/// chills it with its chill, if any, afresh, and curses it one stack more
/// with its curse, if any (see [`curse`]). A shield that turns the blow
/// aside whole (as `damage` judges it, from the same origin) turns aside
/// what it carries too; a blow only blunted still lands, and so does what
/// it carries.
fn afflict(
    commands: &mut Commands,
    shields: &Shields,
    target: Entity,
    origin: Vec2,
    projectile: &Projectile,
) {
    let stopped =
        |(at, shield): (&Transform, &Shielded)| shield.lets_through(at.translation.truncate(), origin) <= 0.0;
    if shields.get(target).is_ok_and(stopped) {
        return;
    }
    if let Some(chill) = projectile.chill {
        // The target may be slain and despawned before the commands apply.
        commands.entity(target).try_insert(Chilled { slow: chill.slow, remaining: chill.seconds });
    }
    if let Some(curse) = projectile.curse {
        commands.queue(move |world: &mut World| crate::curse::lay(world, target, curse));
    }
}

/// Ages every projectile and lets it hit at most one new target per frame.
/// A chilling shot chills what it hurts.
pub fn strike(
    time: Res<Time>,
    mut projectiles: Query<(&Transform, &Velocity, &mut Projectile)>,
    targets: Query<(Entity, &Transform, &Team, &Health, &Body, Has<Invulnerable>)>,
    shields: Shields,
    mut damage: MessageWriter<DamageRequest>,
    mut fx: MessageWriter<FxRequest>,
    mut commands: Commands,
) {
    for (transform, velocity, mut projectile) in &mut projectiles {
        projectile.lifetime.tick(time.delta());
        if projectile.spent || projectile.lifetime.is_finished() {
            continue;
        }
        let position = transform.translation.truncate();
        // The nearest it touches (ties by entity), so the hit never depends
        // on the order the query visits targets in.
        let victim = targets
            .iter()
            .filter(|(entity, _, team, health, _, invulnerable)| {
                **team != projectile.team
                    && !health.is_dead()
                    && !invulnerable
                    && !projectile.already_hit.contains(entity)
            })
            .map(|(entity, target, _, _, body, _)| {
                (entity, target.translation.truncate().distance(position), body.radius)
            })
            .filter(|&(_, distance, radius)| distance < projectile.radius + radius)
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        let Some((target, ..)) = victim else { continue };

        let origin = position - velocity.normalize_or_zero() * IMPACT_SETBACK;
        damage.write(DamageRequest { target, attack: projectile.attack, origin });
        afflict(&mut commands, &shields, target, origin, &projectile);
        fx.write(FxRequest::at(FxKind::HitSpark, position));
        if let ShotFlight::Burst { radius } = projectile.flight {
            // Everything else close to the impact is hit too, pushed away from it.
            for (other, at, team, health, body, invulnerable) in &targets {
                if other != target
                    && *team != projectile.team
                    && !health.is_dead()
                    && !invulnerable
                    && at.translation.truncate().distance(position) <= radius + body.radius
                {
                    damage.write(DamageRequest {
                        target: other,
                        attack: projectile.attack,
                        origin: position,
                    });
                    afflict(&mut commands, &shields, other, position, &projectile);
                }
            }
            fx.write(FxRequest::at(FxKind::EmberBurst, position));
        }
        if let ShotFlight::Chain { leaps, range } = projectile.flight {
            // It leaps from foe to foe, each time to the nearest not yet
            // struck, pushing each away from the one before.
            let mut struck = vec![target];
            let mut from = targets.get(target).map_or(position, |(_, at, ..)| at.translation.truncate());
            for _ in 0..leaps {
                let next = targets
                    .iter()
                    .filter(|(other, _, team, health, _, invulnerable)| {
                        **team != projectile.team
                            && !health.is_dead()
                            && !invulnerable
                            && !struck.contains(other)
                            && !projectile.already_hit.contains(other)
                    })
                    .map(|(other, at, _, _, body, _)| (other, at.translation.truncate(), body.radius))
                    .filter(|(_, at, radius)| at.distance(from) <= range + radius)
                    .min_by(|a, b| a.1.distance_squared(from).total_cmp(&b.1.distance_squared(from)));
                let Some((other, at, _)) = next else { break };
                damage.write(DamageRequest { target: other, attack: projectile.attack, origin: from });
                afflict(&mut commands, &shields, other, from, &projectile);
                // A spark on the way and one where it lands draw the leap.
                fx.write(FxRequest::at(FxKind::HitSpark, from.lerp(at, 0.5)));
                fx.write(FxRequest::at(FxKind::HitSpark, at));
                struck.push(other);
                from = at;
            }
        }
        if projectile.pierce > 0 {
            projectile.pierce -= 1;
            projectile.already_hit.push(target);
        } else {
            projectile.spent = true;
        }
    }
}

/// Turns a returning shot around once half its lifetime is gone. On the way
/// back it may hit each target again.
pub fn turn_back(mut projectiles: Query<(&mut Transform, &mut Velocity, &mut Projectile)>) {
    for (mut transform, mut velocity, mut projectile) in &mut projectiles {
        let halfway =
            projectile.lifetime.elapsed_secs() >= projectile.lifetime.duration().as_secs_f32() / 2.0;
        if projectile.flight != ShotFlight::Return || projectile.turned || !halfway {
            continue;
        }
        projectile.turned = true;
        projectile.already_hit.clear();
        velocity.0 = -velocity.0;
        transform.rotate_z(std::f32::consts::PI);
    }
}

/// Removes projectiles that hit their last target or ran out of time. A
/// blooming shot grows its moss where it ends, either way.
pub fn fizzle(
    projectiles: Query<(Entity, &Transform, &Projectile)>,
    library: Res<SpriteLibrary>,
    mut commands: Commands,
) {
    for (entity, transform, projectile) in &projectiles {
        if projectile.spent || projectile.lifetime.is_finished() {
            if let ShotFlight::Bloom(bloom) = projectile.flight {
                crate::bloom::sprout(&mut commands, &library, transform.translation.truncate(), bloom);
            }
            commands.entity(entity).try_despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::{CorePlugin, Cursed, Monster, Player, SpriteId};
    use emberbound_domain::bestiary::MonsterKind;
    use emberbound_domain::companion::Bloom;

    use super::*;

    const FRAME: Duration = Duration::from_millis(50);
    const SHOT: AttackProfile = AttackProfile::flat(5.0, 0.0);
    const BODY: Body = Body { radius: 6.0, walks: true };

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
            .add_systems(Update, (launch, home, reflect, strike, turn_back, fizzle).chain());
        app
    }

    fn fire(app: &mut App, team: Team, position: Vec2, pierce: u32, lifetime: f32) {
        fire_flying(app, team, position, pierce, lifetime, ShotFlight::Straight);
    }

    fn fire_flying(
        app: &mut App,
        team: Team,
        position: Vec2,
        pierce: u32,
        lifetime: f32,
        flight: ShotFlight,
    ) {
        app.world_mut().write_message(SpawnProjectile {
            team,
            sprite: SpriteId::Firebolt,
            position,
            // Nothing moves projectiles in these tests; the heading only sets knockback.
            velocity: Vec2::X * 100.0,
            attack: SHOT,
            radius: 4.0,
            lifetime,
            pierce,
            flight,
            chill: None,
            curse: None,
        });
    }

    fn spawn_monster(app: &mut App, position: Vec2) -> Entity {
        let monster = Monster { kind: MonsterKind::Slime, xp_reward: 1 };
        let transform = Transform::from_translation(position.extend(0.0));
        app.world_mut().spawn((monster, transform, Team::Horde, Health::full(20.0), BODY)).id()
    }

    fn spawn_hero(app: &mut App, position: Vec2) -> Entity {
        let transform = Transform::from_translation(position.extend(0.0));
        app.world_mut().spawn((Player, transform, Team::Hero, Health::full(100.0), BODY)).id()
    }

    fn hits(app: &mut App) -> Vec<Entity> {
        let mut messages = app.world_mut().resource_mut::<Messages<DamageRequest>>();
        messages.drain().map(|request| request.target).collect()
    }

    fn projectiles(app: &mut App) -> usize {
        let world = app.world_mut();
        world.query::<&Projectile>().iter(world).count()
    }

    #[test]
    fn a_shot_hurts_only_the_opposing_team() {
        let mut app = app();
        let hero = spawn_hero(&mut app, Vec2::ZERO);
        let monster = spawn_monster(&mut app, Vec2::new(100.0, 0.0));

        fire(&mut app, Team::Hero, Vec2::ZERO, 0, 1.0);
        app.update();
        assert!(hits(&mut app).is_empty(), "a hero shot never targets the hero");
        assert_eq!(projectiles(&mut app), 1, "it keeps flying");

        fire(&mut app, Team::Horde, Vec2::new(100.0, 0.0), 0, 1.0);
        app.update();
        assert!(hits(&mut app).is_empty(), "a horde shot never targets a monster");

        fire(&mut app, Team::Horde, Vec2::ZERO, 0, 1.0);
        fire(&mut app, Team::Hero, Vec2::new(100.0, 0.0), 0, 1.0);
        app.update();
        let mut landed = hits(&mut app);
        landed.sort();
        let mut expected = vec![hero, monster];
        expected.sort();
        assert_eq!(landed, expected);
    }

    #[test]
    fn a_chilling_shot_chills_what_it_hits_and_nothing_else() {
        let mut app = app();
        let struck = spawn_monster(&mut app, Vec2::ZERO);
        let near = spawn_monster(&mut app, Vec2::new(10.0, 0.0));
        let plain = spawn_monster(&mut app, Vec2::new(200.0, 0.0));
        let chill = Chill { slow: 0.3, seconds: 2.0 };
        app.world_mut().write_message(SpawnProjectile {
            team: Team::Hero,
            sprite: SpriteId::IceShard,
            position: Vec2::new(-2.0, 0.0),
            velocity: Vec2::X * 100.0,
            attack: SHOT,
            radius: 4.0,
            lifetime: 1.0,
            pierce: 0,
            flight: ShotFlight::Straight,
            chill: Some(chill),
            curse: None,
        });
        fire(&mut app, Team::Hero, Vec2::new(200.0, 0.0), 0, 1.0);
        app.update();
        assert_eq!(hits(&mut app).len(), 2, "each shot hit its monster");
        assert_eq!(
            app.world().get::<Chilled>(struck),
            Some(&Chilled { slow: chill.slow, remaining: chill.seconds })
        );
        assert!(app.world().get::<Chilled>(near).is_none(), "not hit, not chilled");
        assert!(app.world().get::<Chilled>(plain).is_none(), "a plain shot does not chill");
    }

    #[test]
    fn a_bulwark_turns_the_hordes_shots_back_on_the_horde() {
        let mut app = app();
        let hero = spawn_hero(&mut app, Vec2::ZERO);
        // A slinger's stone about to reach the hero, flying left to right
        // (see `fire_flying`); one far off; and the hero's own arrow.
        fire(&mut app, Team::Horde, Vec2::new(-8.0, 0.0), 0, 1.0);
        fire(&mut app, Team::Horde, Vec2::new(-60.0, 0.0), 0, 1.0);
        fire(&mut app, Team::Hero, Vec2::new(4.0, 0.0), 0, 1.0);
        app.world_mut().entity_mut(hero).insert((Guarding { remaining: 1.0 }, Invulnerable::seconds(1.0)));
        app.update();
        assert!(hits(&mut app).is_empty());

        let shots = |app: &mut App| {
            let world = app.world_mut();
            let mut shots: Vec<(f32, Team, Vec2)> = world
                .query::<(&Transform, &Projectile, &Velocity)>()
                .iter(world)
                .map(|(transform, shot, velocity)| (transform.translation.x, shot.team, velocity.0))
                .collect();
            shots.sort_by(|a, b| a.0.total_cmp(&b.0));
            shots
        };
        let flying = shots(&mut app);
        assert_eq!((flying[0].1, flying[0].2), (Team::Horde, Vec2::X * 100.0), "out of reach, flies on");
        assert_eq!((flying[1].1, flying[1].2), (Team::Hero, Vec2::NEG_X * 100.0), "turned back");
        assert_eq!((flying[2].1, flying[2].2), (Team::Hero, Vec2::X * 100.0), "the hero's own, untouched");

        // The stone now strikes the horde (it would have struck the hero).
        let monster = spawn_monster(&mut app, Vec2::new(-12.0, 0.0));
        app.update();
        assert_eq!(hits(&mut app), vec![monster]);
    }

    #[test]
    fn without_a_bulwark_the_hordes_shots_strike_the_hero() {
        let mut app = app();
        let hero = spawn_hero(&mut app, Vec2::ZERO);
        fire(&mut app, Team::Horde, Vec2::new(-8.0, 0.0), 0, 1.0);
        app.update();
        assert_eq!(hits(&mut app), vec![hero]);
    }

    #[test]
    fn dead_and_invulnerable_targets_are_skipped() {
        let mut app = app();
        let dead = spawn_monster(&mut app, Vec2::ZERO);
        app.world_mut().get_mut::<Health>(dead).unwrap().damage(1_000.0);
        let shielded = spawn_monster(&mut app, Vec2::ZERO);
        app.world_mut().entity_mut(shielded).insert(Invulnerable::seconds(10.0));

        fire(&mut app, Team::Hero, Vec2::ZERO, 0, 1.0);
        app.update();
        assert!(hits(&mut app).is_empty());
        assert_eq!(projectiles(&mut app), 1, "a shot that hit nothing flies on");
    }

    #[test]
    fn a_shot_misses_targets_out_of_reach() {
        let mut app = app();
        // Just beyond projectile radius + body radius.
        spawn_monster(&mut app, Vec2::new(4.0 + BODY.radius + 0.5, 0.0));
        fire(&mut app, Team::Hero, Vec2::ZERO, 0, 1.0);
        app.update();
        assert!(hits(&mut app).is_empty());
    }

    #[test]
    fn a_plain_shot_overlapping_two_monsters_hits_one_and_is_spent() {
        let mut app = app();
        spawn_monster(&mut app, Vec2::ZERO);
        spawn_monster(&mut app, Vec2::new(1.0, 0.0));

        fire(&mut app, Team::Hero, Vec2::ZERO, 0, 1.0);
        app.update();
        assert_eq!(hits(&mut app).len(), 1);
        assert_eq!(projectiles(&mut app), 0, "a spent shot is cleaned up");

        app.update();
        assert!(hits(&mut app).is_empty());
    }

    #[test]
    fn a_piercing_shot_hits_one_new_target_per_frame_never_twice() {
        let mut app = app();
        let first = spawn_monster(&mut app, Vec2::ZERO);
        let second = spawn_monster(&mut app, Vec2::new(1.0, 0.0));
        let third = spawn_monster(&mut app, Vec2::new(-1.0, 0.0));

        fire(&mut app, Team::Hero, Vec2::ZERO, 1, 1.0);
        app.update();
        let frame_one = hits(&mut app);
        assert_eq!(frame_one.len(), 1, "at most one new target per frame");
        assert_eq!(projectiles(&mut app), 1, "it still has a target to pass through");

        app.update();
        let frame_two = hits(&mut app);
        assert_eq!(frame_two.len(), 1);
        assert_ne!(frame_one[0], frame_two[0], "never the same target twice");
        assert!([first, second, third].contains(&frame_two[0]));
        assert_eq!(projectiles(&mut app), 0, "pierce 1 means two targets, then it is gone");

        app.update();
        assert!(hits(&mut app).is_empty());
    }

    #[test]
    fn a_piercing_shot_does_not_hit_its_lone_target_again() {
        let mut app = app();
        spawn_monster(&mut app, Vec2::ZERO);
        fire(&mut app, Team::Hero, Vec2::ZERO, 2, 1.0);
        let mut landed = 0;
        for _ in 0..4 {
            app.update();
            landed += hits(&mut app).len();
        }
        assert_eq!(landed, 1);
        assert_eq!(projectiles(&mut app), 1, "it still flies with pierce to spare");
    }

    #[test]
    fn an_expired_shot_hits_nothing_and_fizzles() {
        let mut app = app();
        fire(&mut app, Team::Hero, Vec2::ZERO, 0, 0.12);
        // Age it past its lifetime while nothing is in reach.
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(projectiles(&mut app), 0, "an expired shot is cleaned up");

        // A shot that runs out on the frame a target comes into reach hits nothing.
        fire(&mut app, Team::Hero, Vec2::ZERO, 0, 0.12);
        app.update();
        app.update();
        assert_eq!(projectiles(&mut app), 1, "still in flight before its lifetime is up");
        spawn_monster(&mut app, Vec2::ZERO);
        app.update();
        assert!(hits(&mut app).is_empty());
        assert_eq!(projectiles(&mut app), 0);
    }

    #[test]
    fn knockback_originates_behind_the_shot() {
        let mut app = app();
        spawn_monster(&mut app, Vec2::new(2.0, 0.0));
        fire(&mut app, Team::Hero, Vec2::ZERO, 0, 1.0);
        app.update();
        let requests: Vec<DamageRequest> =
            app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].origin, Vec2::new(-IMPACT_SETBACK, 0.0));
        assert_eq!(requests[0].attack.damage, SHOT.damage);
    }

    #[test]
    fn a_bursting_shot_also_hits_what_stands_around_its_impact() {
        let mut app = app();
        let struck = spawn_monster(&mut app, Vec2::ZERO);
        let near = spawn_monster(&mut app, Vec2::new(0.0, 20.0));
        // Beyond the burst radius plus its body.
        spawn_monster(&mut app, Vec2::new(0.0, 20.0 + BODY.radius + 1.0 + 1.0));
        let hero = spawn_hero(&mut app, Vec2::new(5.0, 5.0));

        fire_flying(&mut app, Team::Hero, Vec2::ZERO, 0, 1.0, ShotFlight::Burst { radius: 21.0 });
        app.update();
        let requests: Vec<DamageRequest> =
            app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect();
        let targets: Vec<Entity> = requests.iter().map(|request| request.target).collect();
        assert_eq!(targets, vec![struck, near], "never the shooter's side or what is too far");
        assert_eq!(requests[1].origin, Vec2::ZERO, "the burst pushes away from the impact");
        assert!(!targets.contains(&hero));
        assert_eq!(projectiles(&mut app), 0);
    }

    fn velocity_of_the_shot(app: &mut App) -> Vec2 {
        let world = app.world_mut();
        world.query_filtered::<&Velocity, With<Projectile>>().single(world).unwrap().0
    }

    #[test]
    fn a_chaining_shot_leaps_to_the_nearest_foes_in_range_one_after_another() {
        let mut app = app();
        let struck = spawn_monster(&mut app, Vec2::ZERO);
        // A line of foes 30 apart: it leaps to the first, then the second.
        let first = spawn_monster(&mut app, Vec2::new(0.0, 30.0));
        let second = spawn_monster(&mut app, Vec2::new(0.0, 60.0));
        let third = spawn_monster(&mut app, Vec2::new(0.0, 90.0));
        // Too far from anything struck.
        let far = spawn_monster(&mut app, Vec2::new(80.0, -40.0));
        // Never its own side.
        let hero = spawn_hero(&mut app, Vec2::new(0.0, -20.0));

        fire_flying(&mut app, Team::Hero, Vec2::ZERO, 0, 1.0, ShotFlight::Chain { leaps: 2, range: 25.0 });
        app.update();
        let requests: Vec<DamageRequest> =
            app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect();
        let targets: Vec<Entity> = requests.iter().map(|request| request.target).collect();
        assert_eq!(targets, vec![struck, first, second], "two leaps, nearest first");
        assert!(!targets.contains(&third) && !targets.contains(&far) && !targets.contains(&hero));
        assert_eq!(requests[2].origin, Vec2::new(0.0, 30.0), "pushed away from the foe before");
        assert!(requests.iter().all(|request| request.attack.damage == SHOT.damage));
        assert_eq!(projectiles(&mut app), 0);
    }

    #[test]
    fn a_cursing_shot_stacks_its_curse_on_every_foe_it_hits() {
        let mut app = app();
        let first = spawn_monster(&mut app, Vec2::ZERO);
        let second = spawn_monster(&mut app, Vec2::new(0.0, 30.0));
        let curse = Curse { per_stack: 0.1, stacks: 3, seconds: 2.0 };
        // Two cursing bolts in one step, one leaping on to the second foe.
        for _ in 0..2 {
            app.world_mut().write_message(SpawnProjectile {
                team: Team::Hero,
                sprite: SpriteId::Firebolt,
                position: Vec2::ZERO,
                velocity: Vec2::X * 100.0,
                attack: SHOT,
                radius: 4.0,
                lifetime: 1.0,
                pierce: 0,
                flight: ShotFlight::Chain { leaps: 1, range: 40.0 },
                chill: None,
                curse: Some(curse),
            });
        }
        app.update();
        let stacks = |app: &App, foe| app.world().get::<Cursed>(foe).map(|cursed| cursed.stacks);
        assert_eq!(stacks(&app, first), Some(2), "both bolts' stacks count");
        assert_eq!(stacks(&app, second), Some(2), "and the leaps' too");
        assert_eq!(app.world().get::<Cursed>(first).unwrap().remaining, 2.0);
    }

    #[test]
    fn a_shot_a_shield_turns_aside_neither_chills_nor_curses_its_bearer() {
        let chill = Chill { slow: 0.3, seconds: 2.0 };
        let curse = Curse { per_stack: 0.1, stacks: 3, seconds: 2.0 };
        // A bearer facing the shot, one whose shield only blunts it, then
        // one with its back to it.
        for (facing, through, blocked) in
            [(-Vec2::X, 0.0, true), (-Vec2::X, 0.5, false), (Vec2::X, 0.0, false)]
        {
            let mut app = app();
            let knight = spawn_monster(&mut app, Vec2::ZERO);
            let shield = Shielded { facing, arc: 60f32.to_radians(), turn: 0.0, through };
            app.world_mut().entity_mut(knight).insert(shield);
            app.world_mut().write_message(SpawnProjectile {
                team: Team::Hero,
                sprite: SpriteId::IceShard,
                position: Vec2::new(-2.0, 0.0),
                velocity: Vec2::X * 100.0,
                attack: SHOT,
                radius: 4.0,
                lifetime: 1.0,
                pierce: 0,
                flight: ShotFlight::Straight,
                chill: Some(chill),
                curse: Some(curse),
            });
            app.update();
            let requests: Vec<DamageRequest> =
                app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect();
            assert_eq!(requests.len(), 1, "the shot strikes either way");
            let shield_turns_it = shield.lets_through(Vec2::ZERO, requests[0].origin) <= 0.0;
            assert_eq!(shield_turns_it, blocked, "as `damage` judges it");
            let chilled = app.world().get::<Chilled>(knight).is_some();
            let cursed = app.world().get::<Cursed>(knight).is_some();
            assert_eq!((chilled, cursed), (!blocked, !blocked), "facing {facing}");
        }
    }

    fn moss(app: &mut App) -> Vec<Vec2> {
        let world = app.world_mut();
        world
            .query_filtered::<&Transform, With<crate::bloom::MossPatch>>()
            .iter(world)
            .map(|at| at.translation.truncate())
            .collect()
    }

    #[test]
    fn a_blooming_shot_grows_moss_where_it_hits_or_where_its_flight_ends() {
        let bloom = ShotFlight::Bloom(Bloom { radius: 18.0, seconds: 4.0, heal: 3.0 });
        let mut app = app();
        let struck = spawn_monster(&mut app, Vec2::new(40.0, 0.0));
        fire_flying(&mut app, Team::Hero, Vec2::new(40.0, 0.0), 0, 1.0, bloom);
        app.update();
        assert_eq!(hits(&mut app), vec![struck]);
        app.update();
        assert_eq!(moss(&mut app), vec![Vec2::new(40.0, 0.0)], "on the foe it hit");
        app.world_mut().despawn(struck);

        // One that meets nothing grows its moss where it falls.
        fire_flying(&mut app, Team::Hero, Vec2::new(-30.0, 10.0), 0, 0.1, bloom);
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(projectiles(&mut app), 0);
        assert_eq!(moss(&mut app).len(), 2);
        assert!(moss(&mut app).contains(&Vec2::new(-30.0, 10.0)));

        // A plain shot leaves nothing.
        fire(&mut app, Team::Hero, Vec2::ZERO, 0, 0.1);
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(moss(&mut app).len(), 2);
    }

    #[test]
    fn a_returning_shot_turns_back_halfway_and_may_hit_again() {
        let mut app = app();
        // A lifetime of 8 frames: it turns once 4 frames' time has passed.
        fire_flying(&mut app, Team::Hero, Vec2::ZERO, 10, 0.4, ShotFlight::Return);
        let monster = spawn_monster(&mut app, Vec2::ZERO);
        let mut landed = Vec::new();
        let mut headings = Vec::new();
        for _ in 0..7 {
            app.update();
            landed.extend(hits(&mut app));
            headings.push(velocity_of_the_shot(&mut app).x.signum());
        }
        let out = headings.iter().take_while(|heading| **heading > 0.0).count();
        assert!((4..=5).contains(&out), "turns halfway: {headings:?}");
        assert!(headings[out..].iter().all(|heading| *heading < 0.0), "and only once: {headings:?}");
        assert_eq!(landed, vec![monster, monster], "once out, once back");
    }

    #[test]
    fn a_homing_shot_turns_toward_the_nearest_enemy_a_little_at_a_time() {
        let mut app = app();
        // Ahead and to the left, in range; a farther one to the right; the
        // hero (the shot's own side) closest of all.
        spawn_monster(&mut app, Vec2::new(30.0, 30.0));
        spawn_monster(&mut app, Vec2::new(60.0, -60.0));
        spawn_hero(&mut app, Vec2::new(5.0, -5.0));
        let homing = ShotFlight::Homing { seek: 60.0, turn: 2.0 };
        fire_flying(&mut app, Team::Hero, Vec2::ZERO, 0, 2.0, homing);
        app.update();
        let before = velocity_of_the_shot(&mut app).to_angle();
        app.update();
        let first = velocity_of_the_shot(&mut app);
        // One 50 ms frame at 2 rad/s: a tenth of a radian toward the monster.
        assert!((first.to_angle() - before - 0.1).abs() < 1e-4, "{before} -> {first}");
        assert!((first.length() - 100.0).abs() < 1e-3, "it keeps its speed");
        for _ in 0..20 {
            app.update();
        }
        let settled = velocity_of_the_shot(&mut app).to_angle();
        assert!((settled - std::f32::consts::FRAC_PI_4).abs() < 0.1, "it closes on the target: {settled}");
    }

    #[test]
    fn a_homing_shot_with_nothing_in_range_flies_straight() {
        let mut app = app();
        spawn_monster(&mut app, Vec2::new(0.0, 80.0));
        fire_flying(&mut app, Team::Hero, Vec2::ZERO, 0, 2.0, ShotFlight::Homing { seek: 60.0, turn: 2.0 });
        for _ in 0..3 {
            app.update();
            assert_eq!(velocity_of_the_shot(&mut app), Vec2::X * 100.0);
        }
    }

    #[test]
    fn a_homing_shot_passes_over_a_monster_that_cant_be_hurt() {
        let mut app = app();
        // A burrowed sand wurm's mound, in range and ahead to the left.
        let mound = spawn_monster(&mut app, Vec2::new(30.0, 30.0));
        app.world_mut().entity_mut(mound).insert(Invulnerable::seconds(10.0));
        fire_flying(&mut app, Team::Hero, Vec2::ZERO, 0, 2.0, ShotFlight::Homing { seek: 60.0, turn: 2.0 });
        for _ in 0..3 {
            app.update();
            assert_eq!(velocity_of_the_shot(&mut app), Vec2::X * 100.0);
        }
    }

    #[test]
    fn the_hordes_homing_shot_still_follows_a_hero_in_mercy_frames() {
        let mut app = app();
        let hero = spawn_hero(&mut app, Vec2::new(30.0, 30.0));
        app.world_mut().entity_mut(hero).insert(Invulnerable::seconds(10.0));
        fire_flying(&mut app, Team::Horde, Vec2::ZERO, 0, 2.0, ShotFlight::Homing { seek: 60.0, turn: 2.0 });
        for _ in 0..3 {
            app.update();
        }
        assert!(velocity_of_the_shot(&mut app).y > 0.0, "it turns toward the hero");
    }

    #[test]
    fn a_straight_shot_never_turns() {
        let mut app = app();
        fire(&mut app, Team::Hero, Vec2::ZERO, 0, 0.4);
        for _ in 0..6 {
            app.update();
            assert!(velocity_of_the_shot(&mut app).x > 0.0);
        }
    }
}
