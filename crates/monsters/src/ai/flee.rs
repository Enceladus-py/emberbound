//! A lair's meal that runs away (#610): from the hero, in a sprint and then a
//! tired stretch, over and over, and round whatever is in the way. Far from the
//! hero it stands and gets its breath back. How fast and for how long is the
//! domain's (`emberbound_domain::hunt::RunawayRules`).

use bevy::prelude::*;
use emberbound_core::{Monster, Tuning, Velocity};

use super::steering::Detour;
use crate::hero::HeroPos;

/// Marks a monster that only runs, for how many seconds it has.
#[derive(Component, Debug, Clone, Copy, Default)]
pub(crate) struct Runaway {
    ran: f32,
}

pub(super) fn flee(
    time: Res<Time>,
    hero: HeroPos,
    tuning: Res<Tuning>,
    mut runaways: Query<(&Transform, &mut Runaway, &mut Detour, &mut Velocity), With<Monster>>,
) {
    let dt = time.delta_secs();
    let hero_pos = hero.translation.truncate();
    let rules = &tuning.hunt.runaway;
    for (transform, mut runaway, mut detour, mut velocity) in &mut runaways {
        let position = transform.translation.truncate();
        let away = position - hero_pos;
        if away.length() > rules.sees {
            runaway.ran = 0.0;
            detour.rest();
            velocity.0 = Vec2::ZERO;
            continue;
        }
        let speed = rules.speed(runaway.ran);
        runaway.ran += dt;
        let heading = away.try_normalize().unwrap_or(Vec2::X);
        velocity.0 = detour.steer(position, heading, speed * dt, dt, &tuning.bestiary.ai.steering) * speed;
    }
}
