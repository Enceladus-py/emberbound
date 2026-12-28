//! The undercity as it is drawn: walls, gates, plinths and statues are
//! ordinary world sprites on flagstones, as the camp's things are
//! (`crate::hub::stage`), so the 3D view gives each its voxel twin and lights
//! them by the torches at the gates, which burn in their realm's colour. A
//! statue is the foe's own sprite, carved ([`Stone`]).

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::{
    Facing, GameState, Halls, Heading, HeroState, MainCamera, Player, PlayerProfile, RunSetup, SpriteAnim,
    SpriteId, SpriteLibrary, Stone, Terrain, TorchLight, TorchTint, Tuning, Velocity, ViewAngle, YSort,
    animate_sprites, foe_sprite, hero_cycle, layer,
};
use emberbound_domain::bestiary::Foe;
use emberbound_domain::profile::RealmId;
use emberbound_domain::route::Floor;
use emberbound_domain::undercity::{PIECE, STAIRS, Statue, Undercity, WALL};
use emberbound_domain::world::{Tile, WorldMap};

use super::Visitor;
use crate::hub::stage::{
    DRAGON_FPS, Dragon, Flown, HERO_FPS, HERO_MIDDLE, HOVER, TORCH_FPS, beside_hero, camp_hero, dragon_of,
    flutter, realm_light, stride,
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Undercity), lay_ground.in_set(RunSetup::Reset))
        .add_systems(OnEnter(GameState::Undercity), raise.in_set(RunSetup::Spawn))
        .add_systems(
            Update,
            (move_hero, fly_dragon, clear_walls, follow)
                .chain()
                .after(super::walk)
                .before(super::place)
                .before(animate_sprites)
                .run_if(in_state(GameState::Undercity)),
        );
}

/// How much larger than life statues are carved: the lesser foes and the
/// bosses, the greatest of which are large as they are; and their plinths and
/// cloths.
const LESSER: f32 = 2.0;
const BOSS: f32 = 1.5;
const BOSS_FITS: f32 = 50.0;
/// How far either side of a gate its torches stand, and how far before the wall.
const TORCH: Vec2 = Vec2::new(33.0, -3.0);
/// How far a torch's light takes on the realm's colour.
const TINT: f32 = 0.25;
/// How brightly they burn, a camp's torch being 1.
const TORCH_LIGHT: f32 = 2.5;
/// How much of the hero's way from the middle of a hall the camera follows
/// across, and how far up the screen from them it looks.
const LEASH: f32 = 0.7;
const LOOK_UP: f32 = 16.0;
const FOLLOW_RATE: f32 = 5.0;
/// How faint a wall the hero is behind gets, how near it, and how quickly.
const FAINT: f32 = 0.3;
const BEHIND: Vec2 = Vec2::new(46.0, 58.0);
const FADE_RATE: f32 = 9.0;

/// A piece of a hall's back wall, by its middle.
#[derive(Component, Debug)]
struct Wall(Vec2);

/// Lays the floor and dresses the hero, as the camp's setup does.
pub(super) fn lay_ground(
    mut commands: Commands,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    mut terrain: ResMut<Terrain>,
    mut hero: ResMut<HeroState>,
) {
    let side = Undercity::MAP_TILES;
    // Flagstones all over: the view cuts away what is not floor.
    *terrain = Terrain::Valley(WorldMap::from_tiles(side, side, vec![Tile::Dirt; (side * side) as usize]));
    *hero = camp_hero(&profile, &tuning);
    commands.insert_resource(Halls(Undercity::of(&tuning.realms, &profile)));
}

/// `id` standing with its foot on `at`, `scale` times its art's size and
/// `raised` above the floor.
fn stand(
    commands: &mut Commands,
    library: &SpriteLibrary,
    id: SpriteId,
    at: Vec2,
    scale: f32,
    raised: f32,
) -> Entity {
    let tall = library.size(id).y * scale;
    // The 3D view stands what is anchored this way on the ground under its
    // middle, lifted by as much as its anchor is low.
    let (anchor, up) = if raised != 0.0 {
        (Anchor(Vec2::new(0.0, -raised / tall)), tall * 0.5)
    } else {
        (Anchor::BOTTOM_CENTER, 0.0)
    };
    commands
        .spawn((
            library.sprite(id),
            anchor,
            Transform::from_translation(Halls::to_world(at + Vec2::Y * up).extend(layer::ACTORS))
                .with_scale(Vec3::new(scale, scale, 1.0)),
            YSort,
            DespawnOnExit(GameState::Undercity),
        ))
        .id()
}

/// How many times their art's size `statue` and its plinth are, `size` being
/// its art's.
fn carved_at(statue: &Statue, size: Vec2) -> (f32, f32) {
    match statue.foe {
        Foe::Monster(_) => (LESSER, 1.0),
        Foe::Boss(_) if size.x * BOSS > BOSS_FITS => (1.0, BOSS),
        Foe::Boss(_) => (BOSS, BOSS),
    }
}

/// How many rows of `id`'s first frame are empty under its figure.
fn clear_below(library: &SpriteLibrary, id: SpriteId) -> f32 {
    let wide = library.size(id).x as usize * 4;
    let rows = library.pixels(id, 0).chunks(wide).rev();
    // As much as the carving leaves out.
    rows.take_while(|row| row.iter().skip(3).step_by(4).all(|&alpha| alpha < 48)).count() as f32
}

fn raise_statue(commands: &mut Commands, library: &SpriteLibrary, statue: &Statue, beaten: bool) {
    let id = foe_sprite(statue.foe);
    let (scale, plinth) = carved_at(statue, library.size(id));
    let at = Vec2::from(statue.at);
    stand(commands, library, SpriteId::StatuePlinth, at, plinth, 0.0);
    // On the plinth, a step in from its front.
    let (at, height) = (at + Vec2::Y, library.size(SpriteId::StatuePlinth).y * plinth - 2.0);
    if beaten {
        // What flies in life sits on its plinth in stone.
        let height = height - clear_below(library, id) * scale;
        let figure = stand(commands, library, id, at, scale, height);
        commands.entity(figure).insert(Stone);
    } else {
        stand(commands, library, SpriteId::StatueCloth, at, plinth, height);
    }
}

/// Raises the open halls, the hero and their dragon.
fn raise(
    mut commands: Commands,
    library: Res<SpriteLibrary>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    hero: Res<HeroState>,
    halls: Res<Halls>,
    visitor: Res<Visitor>,
    mut camera: Query<&mut Transform, With<MainCamera>>,
) {
    let undercity = &halls.0;
    for (index, hall) in undercity.halls.iter().enumerate() {
        let wall = hall.up + WALL;
        let pieces = hall.pieces as i32;
        for piece in -pieces..=pieces {
            let at = Vec2::new(piece as f32 * PIECE, wall);
            // The last realm's hall has nothing behind it.
            let gate = piece == 0 && index + 1 < RealmId::ALL.len();
            let id = if gate { SpriteId::HallGate } else { SpriteId::HallWall };
            let stone = stand(&mut commands, &library, id, at, 1.0, 0.0);
            let mut stone = commands.entity(stone);
            stone.insert(Wall(at));
            if gate && index + 1 < undercity.halls.len() {
                stone.insert(library.sprite_frame(id, 1));
            }
        }
        for side in [-1.0, 1.0] {
            let at = Vec2::new(side * TORCH.x, wall + TORCH.y);
            let torch = stand(&mut commands, &library, SpriteId::CampTorchLit, at, 1.0, 0.0);
            let glow = Color::srgb(1.0, 0.62, 0.3).mix(&realm_light(hall.realm), TINT);
            commands.entity(torch).insert((
                SpriteAnim::looping(library.frames(SpriteId::CampTorchLit), TORCH_FPS),
                TorchLight(TORCH_LIGHT),
                TorchTint(glow),
            ));
        }
        for statue in &hall.statues {
            raise_statue(&mut commands, &library, statue, profile.slain.count(statue.foe) > 0);
        }
    }
    let stairs = stand(&mut commands, &library, SpriteId::CampStairs, STAIRS.into(), 1.0, 0.0);
    commands.entity(stairs).insert(SpriteAnim::looping(library.frames(SpriteId::CampStairs), TORCH_FPS));

    let at = Vec2::from(visitor.at);
    // Down the stairs, they look into the hall.
    let look = Vec2::new(1.0, -0.6);
    commands.spawn((
        Player,
        library.animated(hero_cycle(hero.weapon, false), HERO_FPS),
        Transform::from_translation(Halls::to_world(at + Vec2::Y * HERO_MIDDLE).extend(layer::ACTORS)),
        Velocity::default(),
        Facing(ViewAngle::get().to_ground(look).normalize_or(Vec2::X)),
        YSort,
        DespawnOnExit(GameState::Undercity),
    ));
    let shown = dragon_of(&hero, &tuning);
    let beside = beside_hero(|spot| undercity.roomy(spot, 0.0), at, look);
    commands.spawn((
        Dragon { shown, at: beside },
        library.animated(shown, DRAGON_FPS),
        Heading::default(),
        Anchor(Vec2::new(0.0, -HOVER)),
        Transform::from_translation(Halls::to_world(beside).extend(layer::ACTORS)),
        YSort,
        DespawnOnExit(GameState::Undercity),
    ));
    if let Ok(mut camera) = camera.single_mut() {
        camera.translation = Halls::to_world(aim(at)).extend(camera.translation.z);
    }
}

fn move_hero(
    time: Res<Time>,
    library: Res<SpriteLibrary>,
    hero: Res<HeroState>,
    visitor: Res<Visitor>,
    halls: Res<Halls>,
    player: Single<
        (&mut Transform, &mut Velocity, &mut Facing, &mut Sprite, &mut SpriteAnim),
        (With<Player>, Without<Dragon>),
    >,
) {
    let at = Vec2::from(visitor.at);
    // Standing before a statue or a gate, they look up at it.
    let look = halls.0.near(visitor.at).filter(|_| visitor.arrived()).map(|_| Vec2::Y);
    let to = Halls::to_world(at + Vec2::Y * HERO_MIDDLE);
    stride(&library, &hero, to, look, time.delta_secs(), player.into_inner());
}

fn fly_dragon(
    time: Res<Time>,
    halls: Res<Halls>,
    visitor: Res<Visitor>,
    hero: Single<&Facing, With<Player>>,
    library: Res<SpriteLibrary>,
    dragon: Single<Flown>,
) {
    let at = Vec2::from(visitor.at);
    let ahead = ViewAngle::get().to_screen(hero.0).normalize_or(Vec2::X);
    let goal = beside_hero(|spot| halls.0.roomy(spot, 0.0), at, ahead);
    flutter(&time, &library, (at, goal), Halls::to_world, dragon.into_inner());
}

/// Whether the hero at `at` is behind the piece of wall at `wall`.
fn behind(at: Vec2, wall: Vec2) -> bool {
    (at.x - wall.x).abs() < BEHIND.x && (0.0..BEHIND.y).contains(&(at.y - wall.y))
}

/// Lets the hero be seen through the wall they are behind.
fn clear_walls(time: Res<Time>, visitor: Res<Visitor>, mut walls: Query<(&Wall, &mut Sprite)>) {
    let ease = 1.0 - (-FADE_RATE * time.delta_secs()).exp();
    for (wall, mut sprite) in &mut walls {
        let goal = if behind(visitor.at.into(), wall.0) { FAINT } else { 1.0 };
        let alpha = sprite.color.alpha();
        if alpha != goal {
            let next = alpha + (goal - alpha) * ease;
            sprite.color.set_alpha(if (next - goal).abs() < 0.02 { goal } else { next });
        }
    }
}

/// The point the camera looks at with the hero at `at`.
fn aim(at: Vec2) -> Vec2 {
    Vec2::new(at.x * LEASH, at.y + LOOK_UP)
}

fn follow(time: Res<Time>, visitor: Res<Visitor>, mut camera: Query<&mut Transform, With<MainCamera>>) {
    let Ok(mut camera) = camera.single_mut() else { return };
    let ease = 1.0 - (-FOLLOW_RATE * time.delta_secs()).exp();
    let to = camera.translation.truncate().lerp(Halls::to_world(aim(visitor.at.into())), ease);
    camera.translation = to.extend(camera.translation.z);
}

#[cfg(test)]
mod tests {
    use emberbound_domain::undercity::{APART, FRONT};

    use super::*;

    #[test]
    fn its_points_and_the_world_agree() {
        for at in [Vec2::ZERO, Vec2::from(STAIRS), Vec2::new(120.0, APART * 4.0)] {
            assert!((Halls::from_world(Halls::to_world(at)) - at).length() < 1e-2);
        }
    }

    /// The hero is seen all the way through a passage, and in the hall beyond
    /// it no wall fades.
    #[test]
    fn walls_fade_only_for_who_is_behind_them() {
        let gate = Vec2::new(0.0, WALL);
        assert!(!behind(Vec2::new(0.0, WALL - 9.0), gate), "before the gate");
        assert!(behind(Vec2::new(0.0, WALL + 30.0), gate));
        assert!(!behind(Vec2::new(0.0, APART), gate), "in the next hall");
        // The wall is no higher than the passage is long.
        const { assert!(APART + FRONT >= WALL + PIECE) };
    }
}
