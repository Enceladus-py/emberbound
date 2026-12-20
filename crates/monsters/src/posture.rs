//! Things every creature of the horde does regardless of its brain.

use bevy::prelude::*;
use emberbound_core::{Dragon, Facing, Monster, Shielded, Velocity};

use crate::AiStep;
use crate::hero::{HeroPos, hero_alive};

/// Horizontal dead zone so sprites do not flicker when right above/below.
const FLIP_DEAD_ZONE: f32 = 1.0;

type Horde = Or<(With<Monster>, With<Dragon>)>;

/// Looks at the hero. Sprites are drawn facing right. A shield bearer is
/// drawn facing where its shield does, which turns to the hero slowly.
pub(crate) fn face_hero(
    hero: HeroPos,
    mut horde: Query<(&Transform, &mut Facing, &mut Sprite, Option<&Shielded>), Horde>,
) {
    let hero_pos = hero.translation.truncate();
    for (transform, mut facing, mut sprite, shield) in &mut horde {
        let to_hero = hero_pos - transform.translation.truncate();
        if let Some(direction) = to_hero.try_normalize() {
            facing.0 = direction;
        }
        let looks = shield.map(|shield| shield.facing).filter(|facing| *facing != Vec2::ZERO);
        let toward = looks.map_or(to_hero, |facing| facing * FLIP_DEAD_ZONE * 2.0);
        // Drawn facing the hero's side of the screen, however the world is
        // turned (#339).
        let across = emberbound_core::ViewAngle::get().to_screen(toward).x;
        let flip = across < 0.0;
        if across.abs() > FLIP_DEAD_ZONE && sprite.flip_x != flip {
            sprite.flip_x = flip;
        }
    }
}

/// With the hero dead the horde simply stops.
fn stand_still(mut horde: Query<&mut Velocity, Horde>) {
    for mut velocity in &mut horde {
        velocity.0 = Vec2::ZERO;
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (face_hero.run_if(hero_alive), stand_still.run_if(not(hero_alive))).chain().in_set(AiStep::Settle),
    );
}
