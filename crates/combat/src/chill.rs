//! A frost breath's chill wears off: [`Chilled`] counts down on the run's
//! clock and is removed once it runs out. Shots lay it on (see
//! `projectile::strike`); `world` slows the chilled walk.

use bevy::prelude::*;
use emberbound_core::Chilled;

pub fn thaw(time: Res<Time>, mut chilled: Query<(Entity, &mut Chilled)>, mut commands: Commands) {
    let dt = time.delta_secs();
    for (entity, mut chill) in &mut chilled {
        chill.remaining -= dt;
        if chill.remaining <= 0.0 {
            commands.entity(entity).try_remove::<Chilled>();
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
