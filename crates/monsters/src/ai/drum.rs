//! A goblin drummer's drum (its spec's `drums`, #598): the monsters within its
//! reach move faster, and slow down again once out of it or once the drummer
//! has fallen. Drummers do not drive each other, nor two drums one foe twice.

use bevy::prelude::*;
use emberbound_core::{FxKind, FxRequest, Monster};
use emberbound_domain::bestiary::Drum;

use super::Brain;

/// Bears a drum, and when it next beats.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Drummer {
    drum: Drum,
    beat_in: f32,
}

impl Drummer {
    pub fn new(drum: Drum) -> Self {
        Self { drum, beat_in: drum.every }
    }
}

pub(super) fn beat(
    time: Res<Time>,
    mut drummers: Query<(&Transform, &mut Drummer)>,
    mut others: Query<(&Transform, &mut Brain), (With<Monster>, Without<Drummer>)>,
    mut fx: MessageWriter<FxRequest>,
) {
    let mut drums = Vec::new();
    for (transform, mut drummer) in &mut drummers {
        let at = transform.translation.truncate();
        drums.push((at, drummer.drum));
        drummer.beat_in -= time.delta_secs();
        if drummer.beat_in <= 0.0 {
            drummer.beat_in += drummer.drum.every;
            fx.write(FxRequest::between(FxKind::DrumRing, at, at + Vec2::X * drummer.drum.radius));
        }
    }
    for (transform, mut brain) in &mut others {
        let at = transform.translation.truncate();
        let haste = drums
            .iter()
            .filter(|(from, drum)| from.distance_squared(at) <= drum.radius * drum.radius)
            .map(|(_, drum)| drum.haste)
            .fold(1.0, f32::max);
        if brain.haste != haste {
            brain.speed *= haste / brain.haste;
            brain.haste = haste;
        }
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::bestiary::{Behavior, MonsterKind};

    use super::*;

    #[test]
    fn a_drum_drives_those_near_it_on_until_it_falls_silent() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_message::<FxRequest>().add_systems(Update, beat);
        let drum = Drum { radius: 50.0, haste: 1.5, every: 1.0 };
        let drummer = app.world_mut().spawn((Transform::default(), Drummer::new(drum))).id();
        app.world_mut().spawn((Transform::default(), Drummer::new(drum)));
        let mut foe = |x: f32| {
            let monster = Monster { kind: MonsterKind::Slime, xp_reward: 1 };
            app.world_mut()
                .spawn((Transform::from_xyz(x, 0.0, 0.0), monster, Brain::new(Behavior::Chase, 40.0)))
                .id()
        };
        let (near, far) = (foe(40.0), foe(60.0));
        let speed = |app: &App, foe| app.world().get::<Brain>(foe).unwrap().speed;
        for _ in 0..3 {
            app.update();
            assert_eq!((speed(&app, near), speed(&app, far)), (60.0, 40.0), "two drums are no faster");
        }
        app.world_mut().entity_mut(drummer).despawn();
        let world = app.world_mut();
        let left: Vec<Entity> = world.query_filtered::<Entity, With<Drummer>>().iter(world).collect();
        left.into_iter().for_each(|drummer| world.entity_mut(drummer).despawn());
        app.update();
        assert_eq!(speed(&app, near), 40.0);
    }
}
