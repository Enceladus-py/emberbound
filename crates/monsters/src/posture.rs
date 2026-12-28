//! Things every creature of the horde does regardless of its brain.

use bevy::prelude::*;
use emberbound_core::{
    Dragon, Facing, Heading, Monster, Shielded, SpriteAnim, SpriteId, SpriteLibrary, Velocity, ViewAngle,
};

use crate::AiStep;
use crate::hero::{HeroPos, hero_alive};

/// Horizontal dead zone so sprites do not flicker when right above/below.
const FLIP_DEAD_ZONE: f32 = 1.0;

/// The frames of a boss drawn from every side past those of its moving:
/// reared up for a blow, and striking it ([`Turns::deed`]).
pub(crate) const REARING_FRAME: usize = 6;
pub(crate) const STRIKING_FRAME: usize = 7;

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
        (sprites.facings(id) > 1).then(|| Self::showing(id))
    }

    /// For a creature showing `id` now, that turns once it shows a sheet
    /// drawn from every side ([`Turns::show`]).
    pub fn showing(id: SpriteId) -> Self {
        Self { id, heading: Heading::default(), looks: None, deed: None }
    }

    /// It shows `id` from now on, still heading the same way.
    pub fn show(&mut self, id: SpriteId) {
        self.id = id;
    }

    /// Turns its sprite where it looks, or along `toward` on the ground.
    pub fn face(
        &mut self,
        sprites: &SpriteLibrary,
        sprite: &mut Sprite,
        anim: &mut SpriteAnim,
        toward: Vec2,
        dt: f32,
    ) {
        let toward = ViewAngle::get().to_screen(self.looks.unwrap_or(toward));
        let side = self.heading.turn(toward, dt);
        sprites.face(sprite, anim, self.id, side, self.deed);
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
            turns.face(&sprites, &mut sprite, &mut anim, looks.unwrap_or(to_hero), time.delta_secs());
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

/// With the hero dead the horde simply stops, and whoever held a deed's
/// frame goes back to moving where it stands.
fn stand_still(
    sprites: Res<SpriteLibrary>,
    mut horde: Query<&mut Velocity, Horde>,
    mut turning: Query<(&mut Turns, &mut Sprite, &mut SpriteAnim)>,
) {
    for mut velocity in &mut horde {
        velocity.0 = Vec2::ZERO;
    }
    for (mut turns, mut sprite, mut anim) in &mut turning {
        if turns.deed.take().is_some() {
            turns.looks = None;
            let side = turns.heading.facing();
            sprites.face(&mut sprite, &mut anim, turns.id, side, None);
        }
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (face_hero.run_if(hero_alive), stand_still.run_if(not(hero_alive))).chain().in_set(AiStep::Settle),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A boss that fells the hero in mid-strike doesn't stay frozen in it: it
    /// stops, and moves on the spot, still looking the same way.
    #[test]
    fn a_strike_is_not_held_over_a_fallen_hero() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(emberbound_core::CorePlugin)
            .add_systems(Update, stand_still);
        app.update();
        let id = SpriteId::DragonAshen;
        let library = app.world().resource::<SpriteLibrary>();
        let (cycle, per) = (library.cycle(id), library.frames(id) / library.facings(id));
        let (mut sprite, mut anim) = library.animated(id, 7.0);
        let mut turns = Turns::of(id, library).expect("drawn from every side");
        let side = turns.heading.turn(Vec2::X, 0.1);
        turns.deed = Some(per - 1);
        library.face(&mut sprite, &mut anim, id, side, turns.deed);
        assert!(anim.held);
        let kind = emberbound_domain::bestiary::BossKind::AshenTyrant;
        let dragon = (Dragon { kind, xp_reward: 0 }, Velocity(Vec2::X), turns, sprite, anim);
        let dragon = app.world_mut().spawn(dragon).id();
        app.update();
        let world = app.world();
        assert_eq!(world.get::<Velocity>(dragon).unwrap().0, Vec2::ZERO);
        assert!(!world.get::<SpriteAnim>(dragon).unwrap().held);
        let index = world.get::<Sprite>(dragon).unwrap().texture_atlas.as_ref().unwrap().index;
        assert!(index / per == side && index % per < cycle, "frame {index}");
    }
}
