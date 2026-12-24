//! A drowned knight's shield turns to the hero, but slowly: at most its
//! `turn` a second, so a hero quick on their feet gets round it and
//! strikes where the shield is not ([`Shielded`]: `combat` blunts the
//! blows from in front of it). A shield not yet raised snaps to the hero
//! on its bearer's first step.

use bevy::prelude::*;
use emberbound_core::{Monster, Shielded};

use crate::hero::HeroPos;

pub(super) fn turn_shields(
    time: Res<Time>,
    hero: HeroPos,
    mut bearers: Query<(&Transform, &mut Shielded), With<Monster>>,
) {
    let dt = time.delta_secs();
    let hero_pos = hero.translation.truncate();
    for (transform, mut shield) in &mut bearers {
        let Some(to_hero) = (hero_pos - transform.translation.truncate()).try_normalize() else { continue };
        let facing = if shield.facing == Vec2::ZERO {
            to_hero
        } else {
            let angle = shield.facing.angle_to(to_hero);
            let step = angle.clamp(-shield.turn * dt, shield.turn * dt);
            Vec2::from_angle(step).rotate(shield.facing).normalize()
        };
        if shield.facing != facing {
            shield.facing = facing;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::Player;
    use emberbound_domain::bestiary::MonsterKind;

    use super::*;

    const DT: f32 = 0.1;

    #[test]
    fn a_shield_turns_to_the_hero_at_its_own_pace() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(DT)))
            .add_systems(Update, turn_shields);
        let hero = app.world_mut().spawn((Player, Transform::from_xyz(100.0, 0.0, 0.0))).id();
        let turn = 1.0;
        let knight = app
            .world_mut()
            .spawn((
                Monster { kind: MonsterKind::DrownedKnight, xp_reward: 1 },
                Shielded { facing: Vec2::ZERO, arc: 1.2, turn, through: 0.5 },
                Transform::default(),
            ))
            .id();
        let facing = |app: &App| app.world().get::<Shielded>(knight).unwrap().facing;
        app.update();
        assert!(facing(&app).distance(Vec2::X) < 1e-5, "raised at the hero at once");
        // The hero steps round behind it: the shield follows a radian a second.
        app.world_mut().get_mut::<Transform>(hero).unwrap().translation = Vec3::new(-100.0, 1.0, 0.0);
        for step in 1..=5 {
            app.update();
            let turned = Vec2::X.angle_to(facing(&app)).abs();
            assert!((turned - turn * DT * step as f32).abs() < 1e-3, "step {step}: turned {turned}");
        }
    }
}
