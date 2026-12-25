//! Run variety: Stormcall. A critical hit of the hero's own leaps on as
//! lightning to the nearest other monster that can be hurt, for a share of
//! its damage. The
//! leap is owed (see [`crate::blows::FollowUps`]) and lands next step; it
//! is no blow of the hero's own, so it never leaps again.

use bevy::prelude::*;
use emberbound_core::{Body, FxKind, FxRequest, Health, HeroState, Invulnerable, Team, Tuning};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::powers;

use crate::blows::{BlowLanded, FollowUps};

pub fn arc(
    mut landed: MessageReader<BlowLanded>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    // The body of a hydra its heads guard soaks up no lightning.
    horde: Query<(Entity, &Transform, &Team, &Health, &Body), Without<Invulnerable>>,
    mut follow_ups: ResMut<FollowUps>,
    mut fx: MessageWriter<FxRequest>,
) {
    let stats = &hero_state.stats;
    let shape = &tuning.boons.powers;
    // At most a few arcs a step: a sweep of critical hits through a crowd
    // would otherwise search the whole horde once a hit.
    // (Every blow is read, so none is left over for the next step.)
    let mut leaps: Vec<(Entity, Vec2, f32)> = landed
        .read()
        .filter(|blow| blow.critical)
        .filter_map(|blow| powers::arc(stats, blow.amount).map(|leap| (blow.target, blow.position, leap)))
        .collect();
    leaps.truncate(shape.arc_leaps_per_step);
    if leaps.is_empty() {
        return;
    }
    // Who could be struck, gathered once for the step.
    let standing: Vec<(Entity, Vec2, f32)> = horde
        .iter()
        .filter(|(_, _, team, health, _)| **team == Team::Horde && !health.is_dead())
        .map(|(target, transform, _, _, body)| (target, transform.translation.truncate(), body.radius))
        .collect();
    for (struck, from, leap) in leaps {
        let nearest = standing
            .iter()
            .filter(|(target, ..)| *target != struck)
            .map(|&(target, at, radius)| (target, at, at.distance(from) - radius))
            .filter(|(.., gap)| *gap <= shape.arc_range)
            // Ties go to the lower entity, so the leap never depends on
            // the order the query walks in.
            .min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)));
        if let Some((target, at, _)) = nearest {
            follow_ups.owe(target, AttackProfile::flat(leap, shape.arc_knockback), from);
            fx.write(FxRequest::between(FxKind::ChainArc, from, at));
            fx.write(FxRequest::at(FxKind::HitSpark, at));
        }
    }
}

#[cfg(test)]
mod tests {
    use emberbound_core::{ActorKind, DamageRequest};
    use emberbound_domain::bestiary::MonsterKind;

    use super::*;
    use crate::blows::release;

    const BODY: Body = Body { radius: 5.0, walks: true };

    fn app(share: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<BlowLanded>()
            .add_message::<crate::duet::BreathLanded>()
            .add_message::<FxRequest>()
            .add_message::<DamageRequest>()
            .init_resource::<HeroState>()
            .init_resource::<Tuning>()
            .init_resource::<FollowUps>()
            .add_systems(Update, (release, arc).chain());
        app.world_mut().resource_mut::<HeroState>().stats.arc_share = share;
        app
    }

    fn spawn(app: &mut App, team: Team, x: f32) -> Entity {
        let at = Transform::from_xyz(x, 0.0, 0.0);
        app.world_mut().spawn((team, BODY, at, Health::full(50.0))).id()
    }

    /// A blow lands on `target`; returns the leaps struck a step later.
    fn crit(app: &mut App, target: Entity, critical: bool) -> Vec<DamageRequest> {
        let victim = ActorKind::Monster(MonsterKind::Slime);
        let blow = BlowLanded { target, victim, amount: 20.0, critical, position: Vec2::ZERO, fatal: false };
        app.world_mut().write_message(blow);
        app.update();
        app.update();
        app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect()
    }

    #[test]
    fn a_critical_hit_leaps_to_the_nearest_other_monster() {
        let mut app = app(0.6);
        let struck = spawn(&mut app, Team::Horde, 0.0);
        let _far = spawn(&mut app, Team::Horde, 60.0);
        let near = spawn(&mut app, Team::Horde, -30.0);
        let _hero_side = spawn(&mut app, Team::Hero, 10.0);
        let _beyond = spawn(&mut app, Team::Horde, 200.0);
        let leaps = crit(&mut app, struck, true);
        assert_eq!(leaps.len(), 1);
        assert_eq!((leaps[0].target, leaps[0].attack.damage), (near, 12.0));
        assert!(!leaps[0].attack.hero_blow, "a leap never leaps again");
        assert!(crit(&mut app, struck, false).is_empty(), "only critical hits leap");
    }

    #[test]
    fn a_leap_passes_over_what_cannot_be_hurt() {
        let mut app = app(0.6);
        let struck = spawn(&mut app, Team::Horde, 0.0);
        let guarded = spawn(&mut app, Team::Horde, 15.0);
        app.world_mut().entity_mut(guarded).insert(Invulnerable::seconds(100.0));
        let open = spawn(&mut app, Team::Horde, -30.0);
        let leaps = crit(&mut app, struck, true);
        assert_eq!(leaps.iter().map(|leap| leap.target).collect::<Vec<_>>(), vec![open]);
    }

    /// A sweep of critical hits through a crowd sends a few arcs a step,
    /// no more.
    #[test]
    fn only_a_few_arcs_leap_in_one_step() {
        let mut app = app(0.6);
        let crowd: Vec<Entity> = (0..20).map(|i| spawn(&mut app, Team::Horde, i as f32 * 100.0)).collect();
        // Each struck monster has a neighbour 20 away, its own.
        for &target in &crowd {
            let x = app.world().get::<Transform>(target).unwrap().translation.x;
            spawn(&mut app, Team::Horde, x + 20.0);
            let victim = ActorKind::Monster(MonsterKind::Slime);
            let position = Vec2::new(x, 0.0);
            let blow = BlowLanded { target, victim, amount: 20.0, critical: true, position, fatal: false };
            app.world_mut().write_message(blow);
        }
        app.update();
        app.update();
        let leaps = app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().count();
        assert_eq!(leaps, app.world().resource::<Tuning>().boons.powers.arc_leaps_per_step);
    }

    #[test]
    fn no_lightning_without_the_kut_or_anyone_near() {
        let mut app = app(0.0);
        let struck = spawn(&mut app, Team::Horde, 0.0);
        spawn(&mut app, Team::Horde, 20.0);
        assert!(crit(&mut app, struck, true).is_empty());

        let mut app = self::app(0.6);
        let alone = spawn(&mut app, Team::Horde, 0.0);
        spawn(&mut app, Team::Horde, 300.0);
        assert!(crit(&mut app, alone, true).is_empty());
    }
}
