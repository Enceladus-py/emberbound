//! The minimap in the HUD's top-right corner: the ground round the hero,
//! who stays in its middle, with icons for the monsters about, the elite,
//! the bosses and the places the open objectives have in the world, and a
//! thin frame round what the camera shows. A goal beyond the edge waits on
//! the edge, pointing the way.
//!
//! The ground glides: its picture reaches [`MARGIN`] tiles past the map on
//! every side and is only moved under the hero, by whole screen pixels; a
//! new one is baked, off to the side, before the margin runs out.
//!
//! A tap or click on it opens the large map; `L` hides it.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{GameState, HeroState, MainCamera, MapButton, MenuInput, OpenMap, SpriteLibrary};
use emberbound_domain::profile::RealmId;
use emberbound_domain::world::{TILE_SIZE, Tile};

use super::ground::{Area, MapGround, is_pale, plane, tile_color};
use super::marks::{Mark, MarkParts, View, drawn, move_to, show, spawn_marks};
use super::sights::Sights;
use super::{crisp, snapped};
use crate::theme;

/// The HUD node the minimap is drawn into, under the run facts.
#[derive(Component)]
pub(crate) struct MinimapSlot;

/// Side of the map, in design pixels.
const MAP_SIDE: f32 = 148.0;
/// About how wide a tile is drawn, in design pixels.
const TILE: f32 = 2.5;
/// About how wide a pixel of the ground's picture is drawn, in design
/// pixels: hard pixels, like the game's.
const PIXEL: f32 = 1.25;
/// Tiles of ground baked past the map's edge on every side.
const MARGIN: f32 = 16.0;
/// Tiles the hero walks from a picture's middle before the next is made
/// ready.
const NEXT_AFTER: f32 = 7.0;
/// Most monsters shown at once, the nearest of them.
const MONSTERS: usize = 32;
/// Room in the pool of icons for everything else.
const OTHERS: usize = 16;
/// About how wide each pixel of an icon is drawn, in design pixels.
const ICON: f32 = 1.7;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<MinimapShown>()
        .add_systems(
            Update,
            (spawn_minimap, toggle, follow_hero, place_marks, place_button)
                .chain()
                .run_if(in_state(GameState::InRun)),
        )
        .add_systems(OnExit(GameState::InRun), |mut button: ResMut<MapButton>| button.0 = None)
        .add_observer(open_by_click);
}

/// Whether the player wants the minimap; kept across runs.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
struct MinimapShown(bool);

impl Default for MinimapShown {
    fn default() -> Self {
        Self(true)
    }
}

/// The framed map: a tap or click on it opens the large one.
#[derive(Component)]
struct MinimapRoot;

/// The window the ground glides under.
#[derive(Component)]
struct Canvas;

/// The ground's picture and what it shows.
#[derive(Component)]
struct Ground {
    image: Handle<Image>,
    area: Area,
}

/// The frame round what the camera shows.
#[derive(Component)]
struct Seen;

/// The colour of the frame round what's on screen: pale over dark ground,
/// dark over pale ground (Buzkar's snow), so it reads on either.
fn frame_color(realm: RealmId) -> Color {
    if is_pale(tile_color(realm, Tile::Grass)) {
        theme::NIGHT.with_alpha(0.5)
    } else {
        theme::PARCHMENT.with_alpha(0.4)
    }
}

/// Draws the map into the HUD's slot, once per run (the HUD, and so the
/// slot, is spawned anew for every run). Its ground follows.
fn spawn_minimap(
    mut commands: Commands,
    shown: Res<MinimapShown>,
    run: Res<HeroState>,
    library: Res<SpriteLibrary>,
    mut images: ResMut<Assets<Image>>,
    slot: Query<Entity, Added<MinimapSlot>>,
) {
    let Ok(slot) = slot.single() else { return };
    let image = images.add(MapGround::None.bake(run.realm, Area::default()));
    commands
        .spawn((
            MinimapRoot,
            Pickable::default(),
            visibility(shown.0),
            Node { border: px(3).all(), ..default() },
            BorderColor::all(theme::PANEL_BORDER),
            BackgroundColor(theme::NIGHT),
            ChildOf(slot),
        ))
        .with_children(|root| {
            root.spawn((
                Canvas,
                Pickable::IGNORE,
                Node { width: px(MAP_SIDE), height: px(MAP_SIDE), overflow: Overflow::clip(), ..default() },
            ))
            .with_children(|canvas| {
                let corner =
                    || Node { position_type: PositionType::Absolute, left: px(0), top: px(0), ..default() };
                canvas.spawn((
                    ImageNode::new(image.clone()),
                    Ground { image, area: Area::default() },
                    corner(),
                    Pickable::IGNORE,
                ));
                canvas.spawn((
                    Seen,
                    Node { border: px(1).all(), ..corner() },
                    BorderColor::all(frame_color(run.realm)),
                    Pickable::IGNORE,
                ));
                spawn_marks(canvas, &library, MONSTERS + OTHERS, ICON);
            });
        });
}

fn visibility(shown: bool) -> Visibility {
    if shown { Visibility::Inherited } else { Visibility::Hidden }
}

fn toggle(
    intent: Res<MenuInput>,
    mut shown: ResMut<MinimapShown>,
    mut root: Query<&mut Visibility, With<MinimapRoot>>,
) {
    if intent.minimap {
        shown.0 = !shown.0;
    }
    for mut root in &mut root {
        root.set_if_neq(visibility(shown.0));
    }
}

/// How the map is laid out with the hero at `hero`, on a canvas as drawn:
/// the HUD's size setting may stretch its column.
fn view(hero: Vec2, canvas: &ComputedNode, transform: &UiGlobalTransform) -> View {
    let stretch = transform.to_scale_angle_translation().0.x.abs();
    let density = stretch / canvas.inverse_scale_factor().max(f32::EPSILON);
    let density = if density > 0.0 { density } else { 1.0 };
    View { centre: hero, size: Vec2::splat(MAP_SIDE), tile: crisp(TILE, density), density }
}

/// The ground to bake round `hero` for a map laid out as `view`.
fn baked_area(view: &View) -> Area {
    let pixel = crisp(PIXEL, view.density);
    let across = MAP_SIDE + 2.0 * MARGIN * view.tile;
    Area::around(view.centre, Vec2::splat(across / pixel), view.tile / pixel)
}

/// What to do about the ground's picture when the hero has walked `drift`
/// tiles from its middle: how many chunks of the next one to work out this
/// frame, or `None` while there is no need of a next one yet.
fn chunks_ahead(drift: f32) -> Option<usize> {
    if drift < NEXT_AFTER {
        None
    } else if drift < MARGIN - 1.0 {
        // There is still margin past the map's edge: a chunk a frame.
        Some(1)
    } else {
        // Now or never (a teleport, or the first picture).
        Some(usize::MAX)
    }
}

/// Glides the ground's picture under the hero, baking the next one before
/// this one's margin runs out.
fn follow_hero(
    shown: Res<MinimapShown>,
    run: Res<HeroState>,
    sights: Sights,
    mut world: ResMut<MapGround>,
    canvas: Query<(&ComputedNode, &UiGlobalTransform), With<Canvas>>,
    mut ground: Query<(&mut Ground, &mut Node, &mut UiTransform)>,
    mut images: ResMut<Assets<Image>>,
) {
    let (Some(hero), Ok((canvas, placed)), Ok((mut ground, mut node, mut transform))) =
        (sights.hero(), canvas.single(), ground.single_mut())
    else {
        return;
    };
    if !shown.0 {
        return;
    }
    let view = view(hero, canvas, placed);
    let next = baked_area(&view);
    let drift = if next.size == ground.area.size {
        (plane(hero) - ground.area.centre()).abs().max_element()
    } else {
        f32::INFINITY
    };
    if let Some(budget) = chunks_ahead(drift)
        && world.load(next, budget).1
    {
        if let Some(mut image) = images.get_mut(&ground.image) {
            *image = world.bake(run.realm, next);
        }
        ground.area = next;
    }
    let (corner, size) = view.picture(ground.area);
    if node.width != px(size.x) {
        (node.width, node.height) = (px(size.x), px(size.y));
    }
    move_to(&mut transform, corner);
}

fn place_marks(
    shown: Res<MinimapShown>,
    sights: Sights,
    canvas: Query<(&ComputedNode, &UiGlobalTransform, &Children), With<Canvas>>,
    camera: Query<(&Transform, &Projection), With<MainCamera>>,
    mut marks: Query<MarkParts, Without<Seen>>,
    mut seen: Query<(&mut Node, &mut UiTransform), (With<Seen>, Without<Mark>)>,
) {
    let (Some(hero), Ok((canvas, placed, children))) = (sights.hero(), canvas.single()) else { return };
    if !shown.0 {
        return;
    }
    let view = view(hero, canvas, placed);
    let drawn = drawn(&view, &sights, MONSTERS, ICON);
    show(&mut marks, children, &drawn, &view, ICON);

    // What the camera shows, framed: the map is turned as the screen is, so
    // that is a box on it too.
    if let (Ok((camera, Projection::Orthographic(lens))), Ok((mut node, mut transform))) =
        (camera.single(), seen.single_mut())
    {
        let size = snapped(lens.area.size() / TILE_SIZE * view.tile, view.density);
        let middle = view.spot(camera.translation.truncate());
        if node.width != px(size.x) || node.height != px(size.y) {
            (node.width, node.height) = (px(size.x), px(size.y));
        }
        move_to(&mut transform, snapped(middle - size / 2.0, view.density));
    }
}

/// Tells the input adapter where the map is, in logical pixels, so a finger
/// on it opens the large one rather than swinging the sword.
fn place_button(
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    maps: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<MinimapRoot>>,
    mut button: ResMut<MapButton>,
) {
    let scale = window.map_or(1.0, |window| window.scale_factor());
    let rect = maps.iter().find(|(.., visible)| visible.get()).map(|(node, transform, _)| {
        let stretch = transform.to_scale_angle_translation().0.abs();
        Rect::from_center_size(transform.translation / scale, node.size() * stretch / scale)
    });
    if button.0 != rect {
        button.0 = rect;
    }
}

/// A mouse click on the map opens the large one; fingers go through the
/// input adapter.
fn open_by_click(
    click: On<PointerClick>,
    maps: Query<(), With<MinimapRoot>>,
    mut open: MessageWriter<OpenMap>,
) {
    if !click.pointer.id.is_touch() && maps.contains(click.event_target()) {
        open.write(OpenMap);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn laid_out(density: f32) -> View {
        let centre = Vec2::new(-4_800.0, 1_232.0);
        View { centre, size: Vec2::splat(MAP_SIDE), tile: crisp(TILE, density), density }
    }

    #[test]
    fn the_picture_reaches_past_the_map_until_the_next_is_due() {
        for density in [0.6, 1.0, 1.5, 2.0, 3.0] {
            let view = laid_out(density);
            let picture = baked_area(&view);
            let shown = Vec2::splat(MAP_SIDE / view.tile);
            // The farthest the hero can be from its middle before a new one
            // is baked, whatever it costs.
            let spare = (picture.tiles() - shown) / 2.0;
            assert!(spare.min_element() >= MARGIN - 1.0, "{density}: no edge ever shows");
        }
    }

    #[test]
    fn the_next_picture_is_made_ready_before_it_is_needed() {
        assert_eq!(chunks_ahead(0.0), None);
        assert_eq!(chunks_ahead(NEXT_AFTER), Some(1));
        assert_eq!(chunks_ahead(MARGIN), Some(usize::MAX));
        assert_eq!(chunks_ahead(f32::INFINITY), Some(usize::MAX), "the first one, at once");
    }

    #[test]
    fn the_frame_reads_on_snow_and_on_grass() {
        assert_eq!(frame_color(RealmId::Frostfang), theme::NIGHT.with_alpha(0.5));
        assert_eq!(frame_color(RealmId::Emberwood), theme::PARCHMENT.with_alpha(0.4));
    }
}
