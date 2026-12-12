//! Run variety: Smoulder. The hero's own blows set the monsters they do not
//! slay smouldering; the burn bites on the run's clock until it is out. A
//! new blow lights it afresh, so burns never add up.

use bevy::prelude::*;
use emberbound_core::{ActorKind, DamageRequest, HeroState};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::powers::Burn;

use crate::blows::BlowLanded;

/// A monster burning from the hero's blows.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Smouldering(Burn);

/// Lights (or lights afresh) the burn of every monster the hero's blows
/// struck and left standing.
pub fn kindle(mut landed: MessageReader<BlowLanded>, hero_state: Res<HeroState>, mut commands: Commands) {
    let Some(burn) = Burn::lit(&hero_state.stats) else {
        landed.clear();
        return;
    };
    for blow in landed.read() {
        if !blow.fatal && matches!(blow.victim, ActorKind::Monster(_)) {
            commands.entity(blow.target).try_insert(Smouldering(burn));
        }
    }
}

/// Lets every burn bite as its time comes, and puts out the spent ones.
pub fn burn(
    time: Res<Time>,
    mut burning: Query<(Entity, &Transform, &mut Smouldering)>,
    mut commands: Commands,
    mut damage: MessageWriter<DamageRequest>,
) {
    let dt = time.delta_secs();
    for (target, transform, mut smouldering) in &mut burning {
        let bites = smouldering.0.tick(dt);
        // Bitten from where it stands: nothing is thrown, no shield turns it.
        let origin = transform.translation.truncate();
        for _ in 0..bites {
            let attack = AttackProfile::flat(smouldering.0.per_tick, 0.0);
            damage.write(DamageRequest { target, attack, origin });
        }
        if smouldering.0.is_out() {
            commands.entity(target).try_remove::<Smouldering>();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use emberbound_domain::bestiary::MonsterKind;
    use emberbound_domain::powers::{SMOULDER_SECONDS, SMOULDER_TICK};

    use super::*;

    fn app(per_second: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .add_message::<BlowLanded>()
            .add_message::<DamageRequest>()
            .init_resource::<HeroState>()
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
        assert_eq!(struck.len(), (SMOULDER_SECONDS / SMOULDER_TICK).round() as usize);
        for bite in &struck {
            assert_eq!((bite.target, bite.attack.damage), (monster, 4.0 * SMOULDER_TICK));
            assert_eq!(bite.origin, Vec2::new(3.0, 4.0));
            assert!(!bite.attack.hero_blow, "a burn's bite lights nothing");
        }
        assert!(app.world().get::<Smouldering>(monster).is_none(), "out");
    }

    #[test]
    fn the_slain_and_the_kutless_do_not_burn() {
        let mut app = app(4.0);
        let slain = app.world_mut().spawn(Transform::default()).id();
        land(&mut app, slain, true);
        app.update();
        assert!(app.world().get::<Smouldering>(slain).is_none());

        let mut app = self::app(0.0);
        let monster = app.world_mut().spawn(Transform::default()).id();
        land(&mut app, monster, false);
        app.update();
        assert!(app.world().get::<Smouldering>(monster).is_none());
    }
}
