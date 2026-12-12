//! A frost breath's chill wears off: [`Chilled`] counts down on the run's
//! clock and is removed once it runs out. Shots lay it on (see
//! `projectile::strike`); `world` slows the chilled walk.

use bevy::prelude::*;
use emberbound_core::Chilled;

use crate::rimebite::{Frost, merged};

pub fn thaw(
    time: Res<Time>,
    mut chilled: Query<(Entity, &mut Chilled)>,
    mut commands: Commands,
    // Run variety: the chills Rimebite owes, laid on after the thaw.
    mut frost: ResMut<Frost>,
) {
    let dt = time.delta_secs();
    for (entity, mut chill) in &mut chilled {
        chill.remaining -= dt;
        if chill.remaining <= 0.0 {
            commands.entity(entity).try_remove::<Chilled>();
        }
    }
    for (entity, fresh) in frost.take() {
        match chilled.get_mut(entity) {
            // Still chilled: the deeper slow and the longer time win.
            Ok((_, mut chill)) if chill.remaining > 0.0 => *chill = merged(*chill, fresh),
            // Bare, or thawing this very step (its removal goes first).
            _ => {
                commands.entity(entity).try_insert(fresh);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    #[test]
    fn a_chill_wears_off_after_its_seconds() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .init_resource::<Frost>()
            .add_systems(Update, thaw);
        let monster = app.world_mut().spawn(Chilled { slow: 0.3, remaining: 1.0 }).id();
        // The first update only starts the clock.
        app.update();
        for _ in 0..9 {
            app.update();
            assert!(app.world().get::<Chilled>(monster).is_some(), "still chilled");
        }
        for _ in 0..2 {
            app.update();
        }
        assert!(app.world().get::<Chilled>(monster).is_none(), "thawed");
    }
}

#[cfg(test)]
mod frost_tests {
    use super::*;

    #[test]
    fn owed_chills_are_laid_on_and_merged() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<Frost>().add_systems(Update, thaw);
        let bare = app.world_mut().spawn_empty().id();
        let chilled = app.world_mut().spawn(Chilled { slow: 0.5, remaining: 0.2 }).id();
        app.update();
        let fresh = Chilled { slow: 0.2, remaining: 1.5 };
        app.world_mut().insert_resource(Frost::owing(&[(bare, fresh), (chilled, fresh)]));
        app.update();
        assert_eq!(app.world().get::<Chilled>(bare), Some(&fresh));
        assert_eq!(app.world().get::<Chilled>(chilled), Some(&Chilled { slow: 0.5, remaining: 1.5 }));
    }
}
