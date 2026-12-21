//! `Behavior::Swoop`: fly at the hero while weaving from side to side.

use emberbound_domain::math;
use std::f32::consts::TAU;

use bevy::prelude::*;
use emberbound_core::{GameRng, Monster, Tuning, Velocity};
use emberbound_domain::bestiary::Behavior;
use emberbound_domain::ports::RandomSource;

use super::Brain;
use crate::hero::HeroPos;

// How fast the weave swings (`weave_rate`, radians a second) and how far
// the heading swings away from the hero (`weave_angle`, radians) are data:
// `ai.swoop` in `assets/data/bestiary.ron`.

/// Phase of a swooper's sideways weave.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Weave {
    phase: f32,
}

impl Weave {
    pub fn new(rng: &mut GameRng) -> Self {
        Self { phase: rng.range(0.0, TAU) }
    }
}

pub(super) fn swoop(
    time: Res<Time>,
    hero: HeroPos,
    tuning: Res<Tuning>,
    mut swoopers: Query<(&Transform, &Brain, &mut Weave, &mut Velocity), With<Monster>>,
) {
    let hero_pos = hero.translation.truncate();
    let weave_ai = &tuning.bestiary.ai.swoop;
    for (transform, brain, mut weave, mut velocity) in &mut swoopers {
        let Behavior::Swoop = brain.behavior else { continue };
        weave.phase = (weave.phase + weave_ai.weave_rate * time.delta_secs()) % TAU;
        let to_hero = (hero_pos - transform.translation.truncate()).normalize_or_zero();
        let heading = Vec2::from_angle(math::sin(weave.phase) * weave_ai.weave_angle).rotate(to_hero);
        velocity.0 = heading * brain.speed;
    }
}
