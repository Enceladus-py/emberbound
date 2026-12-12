//! Run variety: Stormcall. A critical hit of the hero's own leaps on as
//! lightning to the nearest other monster, for a share of its damage. The
//! leap is owed (see [`crate::blows::FollowUps`]) and lands next step; it
//! is no blow of the hero's own, so it never leaps again.

use bevy::prelude::*;
use emberbound_core::{Body, FxKind, FxRequest, Health, HeroState, Team};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::powers;

use crate::blows::{BlowLanded, FollowUps};

const ARC_KNOCKBACK: f32 = 40.0;

pub fn arc(
    mut landed: MessageReader<BlowLanded>,
    hero_state: Res<HeroState>,
    horde: Query<(Entity, &Transform, &Team, &Health, &Body)>,
    mut follow_ups: ResMut<FollowUps>,
    mut fx: MessageWriter<FxRequest>,
) {
    let stats = &hero_state.stats;
    for blow in landed.read() {
        if !blow.critical {
            continue;
        }
        let Some(leap) = powers::arc(stats, blow.amount) else { continue };
        let nearest = horde
            .iter()
            .filter(|(target, _, team, health, _)| {
                *target != blow.target && **team == Team::Horde && !health.is_dead()
            })
            .map(|(target, transform, _, _, body)| {
                let at = transform.translation.truncate();
                (target, at, at.distance(blow.position) - body.radius)
            })
            .filter(|(.., gap)| *gap <= powers::ARC_RANGE)
            // Ties go to the lower entity, so the leap never depends on
            // the order the query walks in.
            .min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)));
        if let Some((target, at, _)) = nearest {
            follow_ups.owe(target, AttackProfile::flat(leap, ARC_KNOCKBACK), blow.position);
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
            .add_message::<FxRequest>()
            .add_message::<DamageRequest>()
            .init_resource::<HeroState>()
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
