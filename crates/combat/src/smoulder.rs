//! Run variety: Smoulder. The hero's own blows set the monsters they do not
//! slay smouldering; the burn bites on the run's clock until it is out. A
//! new blow lights it afresh without putting its next bite off, so burns
//! never add up and quick blows never starve them. The burns are kept in
//! a resource, in the order they were lit, so no `Commands` are needed.

use bevy::prelude::*;
use emberbound_core::{ActorKind, DamageRequest, HeroState, Tuning};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::powers::Burn;

use crate::blows::BlowLanded;

/// The monsters burning from the hero's blows.
#[derive(Resource, Default, Debug)]
pub struct Smouldering(Vec<(Entity, Burn)>);

impl Smouldering {
    /// Whether `target` burns now.
    #[cfg(test)]
    fn burns(&self, target: Entity) -> bool {
        self.0.iter().any(|(burning, _)| *burning == target)
    }
}

pub fn reset(mut smouldering: ResMut<Smouldering>) {
    *smouldering = Smouldering::default();
}

/// Lights (or lights afresh) the burn of every monster the hero's blows
/// struck and left standing.
pub fn kindle(
    mut landed: MessageReader<BlowLanded>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    mut smouldering: ResMut<Smouldering>,
) {
    let Some(burn) = Burn::lit(&hero_state.stats, &tuning.boons.powers) else {
        landed.clear();
        return;
    };
    for blow in landed.read() {
        if blow.fatal || !matches!(blow.victim, ActorKind::Monster(_)) {
            continue;
        }
        match smouldering.0.iter_mut().find(|(burning, _)| *burning == blow.target) {
            Some((_, lit)) => lit.relight(burn),
            None => smouldering.0.push((blow.target, burn)),
        }
    }
}

/// Lets every burn bite as its time comes, and puts out the spent ones and
/// those whose monster is gone.
pub fn burn(
    time: Res<Time>,
    mut smouldering: ResMut<Smouldering>,
    standing: Query<&Transform>,
    mut damage: MessageWriter<DamageRequest>,
) {
    let dt = time.delta_secs();
    smouldering.0.retain_mut(|(target, burn)| {
        let Ok(transform) = standing.get(*target) else { return false };
        // Bitten from where it stands: nothing is thrown, no shield turns it.
        let origin = transform.translation.truncate();
        for _ in 0..burn.tick(dt) {
            let attack = AttackProfile::flat(burn.per_tick, 0.0);
            damage.write(DamageRequest { target: *target, attack, origin });
        }
        !burn.is_out()
    });
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use emberbound_domain::bestiary::MonsterKind;
    use emberbound_domain::powers::KutPowers;

    use super::*;

    fn app(per_second: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .add_message::<BlowLanded>()
            .add_message::<crate::duet::BreathLanded>()
            .add_message::<DamageRequest>()
            .init_resource::<HeroState>()
            .init_resource::<Tuning>()
            .init_resource::<Smouldering>()
            .add_systems(Update, (kindle, burn).chain());
        app.world_mut().resource_mut::<HeroState>().stats.smoulder_damage = per_second;
        // The first update only starts the clock.
        app.update();
        app
    }

    fn land(app: &mut App, target: Entity, fatal: bool) {
        let victim = ActorKind::Monster(MonsterKind::Slime);
        let blow = BlowLanded { target, victim, amount: 5.0, critical: false, position: Vec2::ZERO, fatal };
        app.world_mut().write_message(blow);
    }

    fn bites(app: &mut App) -> Vec<DamageRequest> {
        app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect()
    }

    #[test]
    fn a_burn_bites_through_its_seconds_then_goes_out() {
        let mut app = app(4.0);
        let monster = app.world_mut().spawn(Transform::from_xyz(3.0, 4.0, 0.0)).id();
        land(&mut app, monster, false);
        let mut struck = Vec::new();
        for _ in 0..40 {
            app.update();
            struck.extend(bites(&mut app));
        }
        let KutPowers { smoulder_seconds, smoulder_tick, .. } = app.world().resource::<Tuning>().boons.powers;
        assert_eq!(struck.len(), (smoulder_seconds / smoulder_tick).round() as usize);
        for bite in &struck {
            assert_eq!((bite.target, bite.attack.damage), (monster, 4.0 * smoulder_tick));
            assert_eq!(bite.origin, Vec2::new(3.0, 4.0));
            assert!(!bite.attack.hero_blow, "a burn's bite lights nothing");
        }
        assert!(!app.world().resource::<Smouldering>().burns(monster), "out");
    }

    /// The Flame Tome strikes every 0.15 s, quicker than a burn's ticks: the
    /// monster it holds in its fire still burns.
    #[test]
    fn a_monster_struck_without_pause_still_burns() {
        let mut app = app(4.0);
        let monster = app.world_mut().spawn(Transform::default()).id();
        let mut struck = 0;
        for _ in 0..30 {
            land(&mut app, monster, false);
            app.update();
            struck += bites(&mut app).len();
        }
        assert!((5..=6).contains(&struck), "{struck} bites in 3 s of blows");
    }

    #[test]
    fn a_burn_goes_out_with_its_monster() {
        let mut app = app(4.0);
        let monster = app.world_mut().spawn(Transform::default()).id();
        land(&mut app, monster, false);
        app.update();
        assert!(app.world().resource::<Smouldering>().burns(monster));
        app.world_mut().despawn(monster);
        app.update();
        assert!(!app.world().resource::<Smouldering>().burns(monster));
    }

    #[test]
    fn the_slain_and_the_kutless_do_not_burn() {
        let mut app = app(4.0);
        let slain = app.world_mut().spawn(Transform::default()).id();
        land(&mut app, slain, true);
        app.update();
        assert!(!app.world().resource::<Smouldering>().burns(slain));

        let mut app = self::app(0.0);
        let monster = app.world_mut().spawn(Transform::default()).id();
        land(&mut app, monster, false);
        app.update();
        assert!(!app.world().resource::<Smouldering>().burns(monster));
    }
}
