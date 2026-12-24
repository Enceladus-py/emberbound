//! The Wyrmcaller's Chain Flail: while she swings it, a spiked ball circles
//! her at the weapon's reach and strikes every enemy of the horde it meets,
//! each at most once per attack cooldown. The chain strikes too, so what
//! clings to her inside the ball's circle (a leech) is struck. Its blows are
//! counted by
//! [`crate::sword`] (the swing cue, the strike pose, a Crescent Wave every
//! few blows, the combo); this module flies the ball and lands its hits.

use bevy::prelude::*;
use emberbound_core::{
    Body, DamageRequest, GameState, Health, HeroState, Interpolated, Player, PlayerIntent, SpriteId,
    SpriteLibrary, Team, Tuning, layer,
};
use emberbound_domain::roster::WeaponPattern;

const BALL_FPS: f32 = 12.0;

/// The ball on its chain, and who it struck lately.
#[derive(Component, Default)]
pub struct Flail {
    /// Where the ball stands on its circle, in radians from the hero's right.
    angle: f32,
    /// Each enemy struck lately, with the seconds until it can be struck again.
    struck: Vec<(Entity, f32)>,
}

/// Whether the run's weapon circles the hero (the Chain Flail).
fn orbits(hero_state: &HeroState, tuning: &Tuning) -> bool {
    let (_, weapon) = tuning.roster.resolve(hero_state.hero, hero_state.weapon);
    weapon.pattern() == WeaponPattern::Orbit
}

/// Hangs the ball on the hero's chain when the run's weapon is a flail. It
/// stays hidden until she swings.
pub fn spawn(
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    mut commands: Commands,
) {
    if !orbits(&hero_state, &tuning) {
        return;
    }
    commands.spawn((
        Flail::default(),
        library.animated(SpriteId::FlailBall, BALL_FPS),
        Transform::from_translation(Vec3::Z * layer::PROJECTILE),
        Visibility::Hidden,
        Interpolated::default(),
        DespawnOnExit(GameState::InRun),
    ));
}

/// How far `point` is from the chain between the hero at `origin` and the
/// `ball`.
fn from_chain(point: Vec2, origin: Vec2, ball: Vec2) -> f32 {
    let chain = ball - origin;
    let along = ((point - origin).dot(chain) / chain.length_squared().max(f32::EPSILON)).clamp(0.0, 1.0);
    point.distance(origin + chain * along)
}

/// Where the ball stands, `reach` from `origin` at `angle`.
fn ball_at(origin: Vec2, angle: f32, reach: f32) -> Vec2 {
    origin + Vec2::from_angle(angle) * reach
}

/// While the hero swings, flies the ball round her (`speed` world units a
/// second along its circle, so a longer reach turns more slowly, and faster
/// as cooldown boons and Asena's Fury shorten her attack cooldown) and strikes
/// every enemy it or its chain touches that it has not struck within the attack
/// cooldown, throwing it away from her. While a combo finisher is the blow
/// under way (#507), the ball flies further out and strikes harder. Let go, the ball hangs still and
/// hidden and strikes nothing.
#[allow(clippy::type_complexity)]
pub fn whirl(
    time: Res<Time>,
    intent: Res<PlayerIntent>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    fury: Res<crate::rush::Fury>,
    swing: Res<crate::sword::SwingCooldown>,
    hero: Single<(&Transform, &Health), (With<Player>, Without<Flail>)>,
    mut flails: Query<(&mut Flail, &mut Transform, &mut Visibility, &mut Interpolated)>,
    targets: Query<(Entity, &Transform, &Team, &Health, &Body), (Without<Flail>, Without<Player>)>,
    mut damage: MessageWriter<DamageRequest>,
) {
    let dt = time.delta_secs();
    let (hero_transform, health) = *hero;
    let swinging = intent.attack && !health.is_dead() && orbits(&hero_state, &tuning);
    let stats = &hero_state.stats;
    let (_, weapon) = tuning.roster.specs(hero_state.hero, hero_state.weapon);
    let origin = hero_transform.translation.truncate();
    let combo = &tuning.roster.patterns.combo;
    let finisher = swing.finishing();
    let reach = stats.attack_reach * if finisher { combo.reach } else { 1.0 };
    // Asena's Fury and Last Light shorten the cooldown as they do a swing's
    // (see `crate::sword::swing`): the quicker one wins.
    let cooldown =
        fury.cooldown(stats, &tuning.boons.limits).min(stats.attack_cooldown_at(health.fraction()));
    for (mut flail, mut transform, mut visibility, mut interpolated) in &mut flails {
        flail.struck.retain_mut(|(_, wait)| {
            *wait -= dt;
            *wait > 0.0
        });
        if !swinging {
            *visibility = Visibility::Hidden;
            continue;
        }
        // Cooldown boons speed the ball up as much as they shorten the
        // cooldown, so it meets each enemy that much more often.
        let speed = weapon.orbit_speed(cooldown);
        flail.angle = (flail.angle + speed / reach * dt).rem_euclid(std::f32::consts::TAU);
        let ball = ball_at(origin, flail.angle, reach);
        transform.translation = ball.extend(transform.translation.z);
        if *visibility == Visibility::Hidden {
            // Out it swings, straight where it belongs.
            interpolated.teleport(ball);
            *visibility = Visibility::Inherited;
        }
        let attack = stats.sword_attack(health.fraction());
        let attack = if finisher { combo.finish(attack) } else { attack };
        for (target, at, team, target_health, body) in &targets {
            if *team != Team::Horde || target_health.is_dead() {
                continue;
            }
            let at = at.translation.truncate();
            if at.distance(ball) > weapon.spread + body.radius && from_chain(at, origin, ball) > body.radius {
                continue;
            }
            if flail.struck.iter().any(|(struck, _)| *struck == target) {
                continue;
            }
            damage.write(DamageRequest { target, attack, origin });
            flail.struck.push((target, cooldown));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::ecs::system::RunSystemOnce;
    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;
    use emberbound_domain::profile::HeroId;
    use emberbound_domain::roster::{Roster, WeaponId};

    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn app(weapon: WeaponId) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(DT)))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<crate::rush::Fury>()
            .init_resource::<crate::sword::SwingCooldown>()
            .add_systems(Update, whirl);
        let tuning = app.world().resource::<Tuning>().clone();
        *app.world_mut().resource_mut::<HeroState>() = HeroState::new(&tuning, HeroId::Wyrmcaller, weapon);
        app.world_mut().resource_mut::<PlayerIntent>().attack = true;
        app.world_mut().spawn((Player, Transform::default(), Health::full(100.0)));
        app.world_mut().run_system_once(spawn).unwrap();
        // The first update only starts the clock.
        app.update();
        app
    }

    fn spawn_target(app: &mut App, team: Team, at: Vec2) -> Entity {
        let body = Body { radius: 5.0, walks: true };
        app.world_mut()
            .spawn((team, body, Transform::from_translation(at.extend(0.0)), Health::full(50.0)))
            .id()
    }

    fn struck(app: &mut App) -> Vec<Entity> {
        let requests = app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect::<Vec<_>>();
        requests.into_iter().map(|request| request.target).collect()
    }

    fn flails(app: &mut App) -> usize {
        app.world_mut().query::<&Flail>().iter(app.world()).count()
    }

    #[test]
    fn only_a_flail_hangs_a_ball() {
        assert_eq!(flails(&mut app(WeaponId::ChainFlail)), 1);
        assert_eq!(flails(&mut app(WeaponId::BoneStaff)), 0);
    }

    #[test]
    fn the_ball_circles_her_at_the_reach_and_strikes_all_around_once_per_cooldown() {
        let mut app = app(WeaponId::ChainFlail);
        let stats = app.world().resource::<HeroState>().stats;
        let reach = stats.attack_reach;
        let around: Vec<Entity> = [45.0f32, 135.0, 225.0, 315.0]
            .iter()
            .map(|degrees| {
                spawn_target(&mut app, Team::Horde, Vec2::from_angle(degrees.to_radians()) * reach)
            })
            .collect();
        let friend = spawn_target(&mut app, Team::Hero, Vec2::new(0.0, -reach));
        // Clinging to her, inside the circle, the chain strikes it; well
        // outside it, nothing does.
        let inside = spawn_target(&mut app, Team::Horde, Vec2::ZERO);
        let outside = spawn_target(&mut app, Team::Horde, Vec2::new(reach * 3.0, 0.0));

        let weapon = Roster::shipped().weapons[&WeaponId::ChainFlail];
        let turn = std::f32::consts::TAU * reach / weapon.speed;
        let mut hits: Vec<Entity> = Vec::new();
        for _ in 0..(turn / DT).floor() as usize {
            app.update();
            let mut world = app.world_mut().query::<(&Flail, &Transform)>();
            let (_, ball) = world.single(app.world()).unwrap();
            assert!((ball.translation.truncate().length() - reach).abs() < 0.01, "on its circle");
            hits.extend(struck(&mut app));
        }
        for target in &around {
            assert!(hits.contains(target), "struck all around");
        }
        assert!(!hits.contains(&friend) && hits.contains(&inside) && !hits.contains(&outside));
        // In one turn the ball met each of them once.
        for target in &around {
            assert_eq!(hits.iter().filter(|hit| *hit == target).count(), 1, "{turn} s a turn");
        }
    }

    /// #507: during a combo's third blow the ball flies further out, hits
    /// harder and throws further, as every other weapon's finisher does.
    #[test]
    fn a_finisher_swings_the_ball_harder_and_wider() {
        let blow = |finisher: bool| {
            let mut app = app(WeaponId::ChainFlail);
            app.insert_resource(crate::sword::SwingCooldown::struck(finisher));
            // A dragon the ball never misses.
            let body = Body { radius: 60.0, walks: false };
            app.world_mut().spawn((Team::Horde, body, Transform::default(), Health::full(500.0)));
            app.update();
            let mut balls = app.world_mut().query_filtered::<&Transform, With<Flail>>();
            let ball = balls.single(app.world()).unwrap();
            let out = ball.translation.truncate().length();
            let hits = app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect::<Vec<_>>();
            assert_eq!(hits.len(), 1);
            (hits[0].attack, out)
        };
        let combo = Roster::shipped().patterns.combo;
        let ((plain, near), (finisher, far)) = (blow(false), blow(true));
        assert_eq!(finisher.damage, plain.damage * combo.damage);
        assert_eq!(finisher.knockback, plain.knockback * combo.knockback);
        assert!((far - near * combo.reach).abs() < 0.01, "{far} beside {near}");
    }

    #[test]
    fn a_target_the_ball_rests_on_is_struck_again_once_the_cooldown_runs_out() {
        let mut app = app(WeaponId::ChainFlail);
        let stats = app.world().resource::<HeroState>().stats;
        // A dragon so big the ball never leaves it.
        let body = Body { radius: stats.attack_reach * 3.0, walks: false };
        let dragon =
            app.world_mut().spawn((Team::Horde, body, Transform::default(), Health::full(500.0))).id();
        let mut hits = 0;
        let steps = (stats.attack_cooldown * 3.0 / DT).round() as usize;
        for _ in 0..steps {
            app.update();
            hits += struck(&mut app).iter().filter(|hit| **hit == dragon).count();
        }
        assert!((3..=4).contains(&hits), "{hits} hits in three cooldowns");
    }

    /// Cooldown boons (Fervor) speed the ball up: with the attack cooldown
    /// halved it turns twice as fast and meets each enemy twice as often.
    #[test]
    fn a_shorter_cooldown_whirls_the_ball_faster_and_strikes_more_often() {
        let hits_over = |share: f32| {
            let mut app = app(WeaponId::ChainFlail);
            let reach = {
                let mut hero = app.world_mut().resource_mut::<HeroState>();
                hero.stats.attack_cooldown *= share;
                hero.stats.attack_reach
            };
            let target = spawn_target(&mut app, Team::Horde, Vec2::new(0.0, -reach));
            let mut hits = 0;
            for _ in 0..(4.0 / DT).round() as usize {
                app.update();
                hits += struck(&mut app).iter().filter(|hit| **hit == target).count();
            }
            hits
        };
        let (plain, hasted) = (hits_over(1.0), hits_over(0.5));
        assert!(plain >= 6, "{plain}");
        assert!(hasted.abs_diff(2 * plain) <= 1, "{hasted} hasted, {plain} without");
    }

    /// Last Light (run variety): in Last Stand the shorter cooldown whirls
    /// the ball faster too; above it, nothing changes.
    #[test]
    fn last_light_whirls_the_ball_faster_in_last_stand() {
        let hits_over = |health: f32, last_light: f32| {
            let mut app = app(WeaponId::ChainFlail);
            let reach = {
                let mut hero = app.world_mut().resource_mut::<HeroState>();
                hero.stats.last_stand = true;
                hero.stats.last_light = last_light;
                hero.stats.attack_reach
            };
            let mut query = app.world_mut().query_filtered::<&mut Health, With<Player>>();
            query.single_mut(app.world_mut()).unwrap().set_current(health);
            let target = spawn_target(&mut app, Team::Horde, Vec2::new(0.0, -reach));
            let mut hits = 0;
            for _ in 0..(4.0 / DT).round() as usize {
                app.update();
                hits += struck(&mut app).iter().filter(|hit| **hit == target).count();
            }
            hits
        };
        let plain = hits_over(10.0, 0.0);
        assert!(plain >= 6, "{plain}");
        assert!(hits_over(10.0, 0.5).abs_diff(2 * plain) <= 1, "half the cooldown, twice the hits");
        assert_eq!(hits_over(100.0, 0.5), hits_over(100.0, 0.0), "only in Last Stand");
    }

    /// Asena's Fury: a rush of kills whirls the ball faster, and it strikes
    /// the same foe more often.
    #[test]
    fn a_rush_of_kills_whirls_the_ball_faster() {
        let hits_over = |kills: u32| {
            let mut app = app(WeaponId::ChainFlail);
            let powers = app.world().resource::<Tuning>().boons.powers;
            let (rush, reach) = {
                let mut hero = app.world_mut().resource_mut::<HeroState>();
                hero.stats.rush_haste = 0.24;
                let mut rush = emberbound_domain::powers::Rush::default();
                rush.rouse(&hero.stats, kills, &powers);
                (rush, hero.stats.attack_reach)
            };
            // Nothing wears the rush here, so it lasts the whole test.
            app.insert_resource(crate::rush::Fury::of(rush));
            let target = spawn_target(&mut app, Team::Horde, Vec2::new(0.0, -reach));
            let mut hits = 0;
            for _ in 0..(6.0 / DT).round() as usize {
                app.update();
                hits += struck(&mut app).iter().filter(|hit| **hit == target).count();
            }
            hits as f32
        };
        let (calm, rushed) = (hits_over(0), hits_over(5));
        let haste = Tuning::default().boons.limits.rush_haste.min(5.0 * 0.24);
        assert!(calm >= 9.0, "{calm}");
        assert!((rushed - calm * (1.0 + haste)).abs() <= 1.5, "{rushed} in a rush, {calm} without");
    }

    #[test]
    fn let_go_the_ball_hides_and_strikes_nothing() {
        let mut app = app(WeaponId::ChainFlail);
        app.world_mut().resource_mut::<PlayerIntent>().attack = false;
        let reach = app.world().resource::<HeroState>().stats.attack_reach;
        for degrees in (0..360).step_by(30) {
            spawn_target(&mut app, Team::Horde, Vec2::from_angle((degrees as f32).to_radians()) * reach);
        }
        for _ in 0..60 {
            app.update();
        }
        assert!(struck(&mut app).is_empty());
        let mut query = app.world_mut().query::<(&Flail, &Visibility)>();
        let (_, visibility) = query.single(app.world()).unwrap();
        assert_eq!(*visibility, Visibility::Hidden);

        app.world_mut().resource_mut::<PlayerIntent>().attack = true;
        app.update();
        assert!(!struck(&mut app).is_empty());
        let mut query = app.world_mut().query::<(&Flail, &Visibility)>();
        let (_, visibility) = query.single(app.world()).unwrap();
        assert_eq!(*visibility, Visibility::Inherited);
    }
}
