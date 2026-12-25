//! Run variety: Rimebite. The hero's own blows chill the monsters they do
//! not slay. The chills wait in [`Frost`] and [`crate::chill::thaw`] lays
//! them on at the start of the next step's resolution (a fresh chill never
//! weakens one already laid), so this system needs no `Commands`.

use bevy::prelude::*;
use emberbound_core::{ActorKind, Chilled, HeroState, Tuning};
use emberbound_domain::powers;

use crate::blows::BlowLanded;

/// Chills owed to monsters, in the order the blows landed.
#[derive(Resource, Default, Debug)]
pub struct Frost(Vec<(Entity, Chilled)>);

impl Frost {
    /// Owes `target` a chill, laid on at the start of the next resolution.
    pub(crate) fn owe(&mut self, target: Entity, chill: Chilled) {
        self.0.push((target, chill));
    }

    /// Takes every owed chill, oldest first.
    pub(crate) fn take(&mut self) -> Vec<(Entity, Chilled)> {
        std::mem::take(&mut self.0)
    }

    #[cfg(test)]
    pub(crate) fn owing(chills: &[(Entity, Chilled)]) -> Self {
        Self(chills.to_vec())
    }
}

pub fn reset(mut frost: ResMut<Frost>) {
    *frost = Frost::default();
}

pub fn chill(
    mut landed: MessageReader<BlowLanded>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    mut frost: ResMut<Frost>,
) {
    let Some((slow, remaining)) = powers::chill(&hero_state.stats, &tuning.boons.powers) else {
        landed.clear();
        return;
    };
    for blow in landed.read() {
        if !blow.fatal && matches!(blow.victim, ActorKind::Monster(_)) {
            frost.0.push((blow.target, Chilled { slow, remaining }));
        }
    }
}

/// Lays `fresh` on `current`: the deeper slow and the longer time win.
pub(crate) fn merged(current: Chilled, fresh: Chilled) -> Chilled {
    Chilled { slow: current.slow.max(fresh.slow), remaining: current.remaining.max(fresh.remaining) }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::bestiary::{BossKind, MonsterKind};

    use super::*;

    fn app(slow: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<BlowLanded>()
            .add_message::<crate::duet::BreathLanded>()
            .init_resource::<HeroState>()
            .init_resource::<Tuning>()
            .init_resource::<Frost>()
            .add_systems(Update, chill);
        app.world_mut().resource_mut::<HeroState>().stats.chill_on_hit = slow;
        app
    }

    fn land(app: &mut App, victim: ActorKind, fatal: bool) -> Vec<(Entity, Chilled)> {
        let target = app.world_mut().spawn_empty().id();
        let blow = BlowLanded { target, victim, amount: 5.0, critical: false, position: Vec2::ZERO, fatal };
        app.world_mut().write_message(blow);
        app.update();
        app.world_mut().resource_mut::<Frost>().take()
    }

    #[test]
    fn a_blow_owes_a_chill() {
        let mut app = app(0.2);
        let owed = land(&mut app, ActorKind::Monster(MonsterKind::Slime), false);
        assert_eq!(owed.len(), 1);
        let remaining = app.world().resource::<Tuning>().boons.powers.chill_seconds;
        assert_eq!(owed[0].1, Chilled { slow: 0.2, remaining });
    }

    #[test]
    fn a_fresh_chill_never_weakens_a_deeper_one() {
        let deep = Chilled { slow: 0.5, remaining: 0.2 };
        let fresh = Chilled { slow: 0.2, remaining: 1.5 };
        assert_eq!(merged(deep, fresh), Chilled { slow: 0.5, remaining: 1.5 });
    }

    #[test]
    fn the_slain_dragons_and_kutless_are_not_chilled() {
        let mut app = app(0.2);
        assert!(land(&mut app, ActorKind::Monster(MonsterKind::Slime), true).is_empty());
        assert!(land(&mut app, ActorKind::Dragon(BossKind::AshenTyrant), false).is_empty());
        let mut app = self::app(0.0);
        assert!(land(&mut app, ActorKind::Monster(MonsterKind::Slime), false).is_empty());
    }
}
