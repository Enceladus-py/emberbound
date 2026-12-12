//! Run variety: Rimebite. The hero's own blows chill the monsters they do
//! not slay; a fresh chill never weakens one already laid (see
//! [`crate::chill`], which thaws it).

use bevy::prelude::*;
use emberbound_core::{ActorKind, Chilled, HeroState};
use emberbound_domain::powers;

use crate::blows::BlowLanded;

pub fn chill(
    mut landed: MessageReader<BlowLanded>,
    hero_state: Res<HeroState>,
    mut chilled: Query<&mut Chilled>,
    mut commands: Commands,
) {
    let Some((slow, seconds)) = powers::chill(&hero_state.stats) else {
        landed.clear();
        return;
    };
    for blow in landed.read() {
        if blow.fatal || !matches!(blow.victim, ActorKind::Monster(_)) {
            continue;
        }
        if let Ok(mut chill) = chilled.get_mut(blow.target) {
            chill.slow = chill.slow.max(slow);
            chill.remaining = chill.remaining.max(seconds);
        } else {
            commands.entity(blow.target).try_insert(Chilled { slow, remaining: seconds });
        }
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::bestiary::{BossKind, MonsterKind};

    use super::*;

    fn app(slow: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<BlowLanded>()
            .init_resource::<HeroState>()
            .add_systems(Update, chill);
        app.world_mut().resource_mut::<HeroState>().stats.chill_on_hit = slow;
        app
    }

    fn land(app: &mut App, target: Entity, victim: ActorKind, fatal: bool) -> Option<Chilled> {
        let blow = BlowLanded { target, victim, amount: 5.0, critical: false, position: Vec2::ZERO, fatal };
        app.world_mut().write_message(blow);
        app.update();
        app.world().get::<Chilled>(target).copied()
    }

    #[test]
    fn a_blow_chills_and_never_weakens_a_deeper_chill() {
        let mut app = app(0.2);
        let slime = ActorKind::Monster(MonsterKind::Slime);
        let monster = app.world_mut().spawn_empty().id();
        let laid = land(&mut app, monster, slime, false).unwrap();
        assert_eq!((laid.slow, laid.remaining), (0.2, powers::CHILL_SECONDS));
        app.world_mut().entity_mut(monster).insert(Chilled { slow: 0.5, remaining: 0.2 });
        let merged = land(&mut app, monster, slime, false).unwrap();
        assert_eq!((merged.slow, merged.remaining), (0.5, powers::CHILL_SECONDS));
    }

    #[test]
    fn the_slain_dragons_and_kutless_are_not_chilled() {
        let mut app = app(0.2);
        let slain = app.world_mut().spawn_empty().id();
        assert!(land(&mut app, slain, ActorKind::Monster(MonsterKind::Slime), true).is_none());
        let dragon = app.world_mut().spawn_empty().id();
        assert!(land(&mut app, dragon, ActorKind::Dragon(BossKind::AshenTyrant), false).is_none());
        let mut app = self::app(0.0);
        let monster = app.world_mut().spawn_empty().id();
        assert!(land(&mut app, monster, ActorKind::Monster(MonsterKind::Slime), false).is_none());
    }
}
