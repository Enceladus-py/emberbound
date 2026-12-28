//! Things every creature of the horde does regardless of its brain.

use bevy::prelude::*;
use emberbound_core::{
    Dragon, Facing, Heading, Monster, Shielded, SpriteAnim, SpriteId, SpriteLibrary, Velocity, ViewAngle,
};

use crate::AiStep;
use crate::hero::{HeroPos, hero_alive};

/// Horizontal dead zone so sprites do not flicker when right above/below.
const FLIP_DEAD_ZONE: f32 = 1.0;

type Horde = Or<(With<Monster>, With<Dragon>)>;

/// A creature drawn from every side: it turns, where the others flip.
#[derive(Component, Debug, Clone)]
pub(crate) struct Turns {
    id: SpriteId,
    heading: Heading,
    /// Where it looks on the ground, if not at the hero.
    pub looks: Option<Vec2>,
    /// The frame of its facing it holds for what it does, past those of its
    /// moving ([`SpriteLibrary::cycle`]).
    pub deed: Option<usize>,
}

impl Turns {
    /// For a creature showing `id`; `None` if that is drawn from one side only.
    pub fn of(id: SpriteId, sprites: &SpriteLibrary) -> Option<Self> {
        (sprites.facings(id) > 1).then(|| Self { id, heading: Heading::default(), looks: None, deed: None })
    }
}

/// Looks at the hero. A creature drawn from every side ([`Turns`]) turns
/// there; the others are drawn facing right, and flip. A shield bearer is
/// drawn facing where its shield does, which turns to the hero slowly.
pub(crate) fn face_hero(
    time: Res<Time>,
    hero: HeroPos,
    sprites: Res<SpriteLibrary>,
    mut horde: Query<
        (&Transform, &mut Facing, &mut Sprite, Option<&Shielded>, Option<(&mut Turns, &mut SpriteAnim)>),
        Horde,
    >,
) {
    let hero_pos = hero.translation.truncate();
    for (transform, mut facing, mut sprite, shield, turns) in &mut horde {
        let to_hero = hero_pos - transform.translation.truncate();
        if let Some(direction) = to_hero.try_normalize() {
            facing.0 = direction;
        }
        let looks = shield.map(|shield| shield.facing).filter(|facing| *facing != Vec2::ZERO);
        if let Some((mut turns, mut anim)) = turns {
            let toward = ViewAngle::get().to_screen(turns.looks.or(looks).unwrap_or(to_hero));
            let side = turns.heading.turn(toward, time.delta_secs());
            sprites.face(&mut sprite, &mut anim, turns.id, side, turns.deed);
            continue;
        }
        let toward = looks.map_or(to_hero, |facing| facing * FLIP_DEAD_ZONE * 2.0);
        // Drawn facing the hero's side of the screen, however the world is
        // turned (#339).
        let across = ViewAngle::get().to_screen(toward).x;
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
