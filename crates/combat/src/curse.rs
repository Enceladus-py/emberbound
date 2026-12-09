//! A shadow breath's curse (Umbra's bolts): each hit lays one more stack of
//! [`Cursed`] on what it hits (see `projectile::strike`), every stack makes
//! it take more damage (`damage::resolve`), and the curse lifts a while
//! after the last hit.

use bevy::prelude::*;
use emberbound_core::Cursed;
use emberbound_domain::companion::Curse;

/// Curses `target` one stack more with `curse`, up to its cap, starting its
/// time afresh. Run as a command, so hits of one step stack one after
/// another; a target slain and despawned before then is skipped.
pub(crate) fn lay(world: &mut World, target: Entity, curse: Curse) {
    let Ok(mut entity) = world.get_entity_mut(target) else { return };
    let stacks = entity.get::<Cursed>().map_or(0, |cursed| cursed.stacks);
    entity.insert(Cursed {
        stacks: (stacks + 1).min(curse.stacks),
        max_stacks: curse.stacks,
        per_stack: curse.per_stack,
        remaining: curse.seconds,
    });
}

/// Counts every curse down on the run's clock and lifts it once it runs out.
pub fn lift(time: Res<Time>, mut cursed: Query<(Entity, &mut Cursed)>, mut commands: Commands) {
    let dt = time.delta_secs();
    for (entity, mut curse) in &mut cursed {
        curse.remaining -= dt;
        if curse.remaining <= 0.0 {
            commands.entity(entity).try_remove::<Cursed>();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    const CURSE: Curse = Curse { per_stack: 0.1, stacks: 3, seconds: 1.0 };

    #[test]
    fn each_hit_stacks_up_to_the_cap_and_starts_the_time_afresh() {
        let mut world = World::new();
        let monster = world.spawn_empty().id();
        lay(&mut world, monster, CURSE);
        assert_eq!(world.get::<Cursed>(monster).unwrap().stacks, 1);
        world.get_mut::<Cursed>(monster).unwrap().remaining = 0.2;
        lay(&mut world, monster, CURSE);
        let cursed = *world.get::<Cursed>(monster).unwrap();
        assert_eq!((cursed.stacks, cursed.remaining), (2, 1.0));
        assert!((cursed.factor() - 1.2).abs() < 1e-6);
        lay(&mut world, monster, CURSE);
        lay(&mut world, monster, CURSE);
        assert_eq!(world.get::<Cursed>(monster).unwrap().stacks, 3, "capped");

        // A target already gone is left alone.
        world.despawn(monster);
        lay(&mut world, monster, CURSE);
    }

    #[test]
    fn a_curse_lifts_after_its_seconds() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .add_systems(Update, lift);
        let monster = app.world_mut().spawn_empty().id();
        lay(app.world_mut(), monster, CURSE);
        // The first update only starts the clock.
        app.update();
        for _ in 0..9 {
            app.update();
            assert!(app.world().get::<Cursed>(monster).is_some(), "still cursed");
        }
        for _ in 0..2 {
            app.update();
        }
        assert!(app.world().get::<Cursed>(monster).is_none(), "lifted");
    }
}
