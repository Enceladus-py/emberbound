//! Arrows at the edges of the screen towards what is out of sight: the
//! nearest boss, the nearest place an objective still sends the hero to,
//! and every other such place (and the elite) once it is near. Each is its
//! map icon with an arrow beside it and how far it is under it.
//!
//! They keep out of each other's way: at most [`MOST`] show, the nearest
//! first, two that would lie over each other show as the nearer one, and
//! none lies over the HUD's columns or under the thumbs.
//!
//! Presentation only: reads where things are and changes nothing in the
//! run.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{GameState, InputMode, Language, MainCamera, PadLayout, PlayerProfile, SpriteLibrary};
use emberbound_domain::lexicon::Key;
use emberbound_domain::world::TILE_SIZE;
use emberbound_pixelart::MapIcon;

use crate::map::icons::{ARROW, lair_icon, map_icon, place_icon, show_icon, turn_icon};
use crate::map::sights::{Sights, paces};
use crate::theme::{self, font};
use crate::widgets::{label, say_with, set_text, text_shadow};

/// How far in from the screen's edges the pointers' middles sit, in design
/// pixels: room for the arrow outside the icon and the distance under it,
/// clear of rounded corners.
const INSET: Vec2 = Vec2::new(66.0, 62.0);
/// Side of a pointer's round backing, in design pixels.
const SIZE: f32 = 48.0;
/// How far from the pointer's middle its arrow sits.
const ARROW_OUT: f32 = 38.0;
/// The height of the line the distance is written on.
const AWAY_LINE: f32 = 20.0;
/// How far under a pointer's middle the distance written there ends.
const AWAY_DOWN: f32 = SIZE / 2.0 + 24.0;
/// Two pointers nearer each other than this would lie over each other.
const APART: f32 = 92.0;
/// The most that show at once.
const MOST: usize = 4;
/// How near (in tiles) everything but the nearest place and the nearest
/// boss must be to be pointed at.
const NEAR: f32 = 32.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (spawn, point).chain().run_if(in_state(GameState::InRun)));
}

/// A part of the HUD no pointer may lie over.
#[derive(Component)]
pub(crate) struct KeepClear;

/// The layer the pointers lie on, over the whole screen.
#[derive(Component)]
pub(crate) struct Layer;

/// One of the pool of pointers.
#[derive(Component, Debug, Clone, Copy)]
struct Pointer(usize);
#[derive(Component)]
struct Icon(usize);
#[derive(Component)]
struct Arrow(usize);
#[derive(Component)]
struct Away(usize);

pub(super) fn pointers() -> impl Bundle {
    (
        Layer,
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
    )
}

fn spawn(mut commands: Commands, library: Res<SpriteLibrary>, layers: Query<Entity, Added<Layer>>) {
    let centred = |side: f32| Node {
        width: px(side),
        height: px(side),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    for layer in &layers {
        for index in 0..MOST {
            commands.spawn((
                Pointer(index),
                Pickable::IGNORE,
                Visibility::Hidden,
                ChildOf(layer),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    border_radius: BorderRadius::MAX,
                    ..centred(SIZE)
                },
                BackgroundColor(theme::NIGHT.with_alpha(0.75)),
                children![
                    (Icon(index), map_icon(&library, MapIcon::Relic, 3.2)),
                    (
                        Arrow(index),
                        Pickable::IGNORE,
                        UiTransform::default(),
                        Node { position_type: PositionType::Absolute, ..centred(SIZE) },
                        children![(Arrow(index), map_icon(&library, MapIcon::ArrowUp, 2.0))],
                    ),
                    (
                        Pickable::IGNORE,
                        Node {
                            position_type: PositionType::Absolute,
                            top: px(SIZE + 3.0),
                            justify_content: JustifyContent::Center,
                            width: px(90),
                            left: px((SIZE - 90.0) / 2.0),
                            ..default()
                        },
                        children![(
                            Away(index),
                            label("", font::SMALL, theme::PARCHMENT),
                            text_shadow(font::SMALL),
                            BackgroundColor(theme::NIGHT.with_alpha(0.65)),
                        )],
                    ),
                ],
            ));
        }
    }
}

/// Where on the screen to point at `target`, from its top left in design
/// pixels, when `view` (the area on screen, y up) does not hold it; `None`
/// while it is in sight. The point lies on the line from the middle of a
/// screen of `size` towards the target, kept `inset` from the edges.
fn edge_point(view: Rect, size: Vec2, target: Vec2, inset: Vec2) -> Option<Vec2> {
    if view.width() <= 0.0 || view.height() <= 0.0 || view.contains(target) {
        return None;
    }
    // The target in the view's own units: -1..1 across it, y up.
    let towards = (target - view.center()) / view.half_size();
    let reach = (Vec2::ONE - inset * 2.0 / size).max(Vec2::ZERO);
    // Shrink the direction until it touches the inset edge.
    let scale = (reach.x / towards.x.abs()).min(reach.y / towards.y.abs());
    let on_edge = towards * scale.min(1.0);
    Some(Vec2::new(0.5 + on_edge.x * 0.5, 0.5 - on_edge.y * 0.5) * size)
}

/// `point`, drawn in towards the middle of a screen of `size` until it lies
/// on none of the `taken` parts.
fn clear_of(taken: &[Rect], point: Vec2, size: Vec2) -> Vec2 {
    let around = SIZE / 2.0 + 14.0;
    let lies_on = |part: &Rect, at: Vec2| {
        let mut part = part.inflate(around);
        // The distance hangs under the pointer.
        part.min.y -= AWAY_DOWN - around;
        part.contains(at)
    };
    (0..=24)
        .map(|step| point.lerp(size / 2.0, step as f32 / 30.0))
        .find(|at| !taken.iter().any(|part| lies_on(part, *at)))
        .unwrap_or(point)
}

/// How far down a pointer that points `way` (y down) its distance is
/// written, from its top: under it, or over it when the arrow is below.
fn away_top(way: Vec2) -> f32 {
    if way.y > 0.45 { -AWAY_LINE - 3.0 } else { SIZE + 3.0 }
}

/// Something out of sight worth pointing at, and where on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Target {
    icon: MapIcon,
    /// How far it is, in tiles.
    away: u32,
    at: Vec2,
}

/// The first [`MOST`] of `targets`, leaving out any that would lie over one
/// already kept.
fn uncluttered(targets: impl IntoIterator<Item = Target>) -> Vec<Target> {
    let mut kept: Vec<Target> = Vec::new();
    for target in targets {
        if kept.len() < MOST && kept.iter().all(|other| other.at.distance(target.at) >= APART) {
            kept.push(target);
        }
    }
    kept
}

/// The goals in the order they are pointed at: the nearest of each kind,
/// the elite, then the rest, so scattered pieces of one goal crowd out no
/// other.
fn ranked(
    goals: impl IntoIterator<Item = (MapIcon, Vec2)>,
    elite: Option<(MapIcon, Vec2)>,
) -> Vec<(MapIcon, Vec2)> {
    let (mut first, mut rest) = (Vec::<(MapIcon, Vec2)>::new(), Vec::new());
    for goal in goals {
        let known = first.iter().any(|(icon, _)| *icon == goal.0);
        if known { rest.push(goal) } else { first.push(goal) }
    }
    first.extend(elite);
    first.extend(rest);
    first
}

/// The touch controls, in design pixels: none of a pointer under a thumb.
fn pad_parts(pad: PadLayout, scale: f32) -> [Rect; 3] {
    [
        (pad.attack_center, pad.attack_radius),
        (pad.dash_center, pad.dash_radius),
        (pad.stick_home, pad.stick_radius),
    ]
    .map(|(centre, radius)| Rect::from_center_half_size(centre / scale, Vec2::splat(radius / scale)))
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn point(
    time: Res<Time>,
    sights: Sights,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    mode: Res<InputMode>,
    ui_scale: Res<UiScale>,
    inwards: crate::notch::Inwards,
    window: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Transform, &Projection), With<MainCamera>>,
    layer: Query<&ComputedNode, With<Layer>>,
    parts: Query<(&ComputedNode, &UiGlobalTransform), With<KeepClear>>,
    mut pointers: Query<(&Pointer, &mut UiTransform, &mut Visibility), Without<Arrow>>,
    mut icons: Query<(&Icon, &mut ImageNode), Without<Arrow>>,
    mut arrows: Query<(&Arrow, &mut UiTransform), (Without<Pointer>, Without<ImageNode>)>,
    mut heads: Query<(&Arrow, &mut ImageNode), Without<Icon>>,
    mut texts: Query<(&Away, &mut Text, &mut Node)>,
) {
    let (Ok((eye, Projection::Orthographic(lens))), Ok(layer)) = (camera.single(), layer.single()) else {
        return;
    };
    let per_design = layer.inverse_scale_factor();
    let size = layer.size() * per_design;
    if size.x <= 0.0 || size.y <= 0.0 {
        return;
    }
    let mut taken: Vec<Rect> = parts
        .iter()
        .filter(|(node, _)| node.size().min_element() > 0.0)
        .map(|(node, transform)| {
            let stretch = transform.to_scale_angle_translation().0.abs();
            Rect::from_center_size(transform.translation * per_design, node.size() * stretch * per_design)
        })
        .collect();
    if let (InputMode::Touch, Ok(window)) = (*mode, window.single()) {
        let pad = PadLayout::for_window_with(window.size(), &profile.settings);
        taken.extend(pad_parts(pad, ui_scale.0.max(0.01)));
    }
    // The way from the world into the camera's own units: it may be turned
    // and squashed (an isometric view, #339).
    let into = eye.to_matrix().inverse();
    let hero = sights.hero().unwrap_or(eye.translation.truncate());
    let inset = INSET + Vec2::X * inwards.get();
    let target = |icon: MapIcon, world: Vec2| {
        let seen = into.transform_point3(world.extend(0.0)).truncate();
        let at = edge_point(lens.area, size, seen, inset)?;
        Some(Target { icon, away: paces(hero, world), at: clear_of(&taken, at, size) })
    };
    let near = |world: Vec2| hero.distance(world) <= NEAR * TILE_SIZE;
    let boss = sights.bosses(hero).first().map(|&(at, _)| (MapIcon::Boss, at));
    let places = sights.places(hero);
    let goals = places
        .iter()
        .enumerate()
        .filter(|&(index, &(at, _))| index == 0 || near(at))
        .map(|(_, (at, place))| (place_icon(place), *at));
    // The hunt (#567) is what there is to choose between fights: both open
    // lairs are always pointed at, but not while a boss is out.
    let lairs = sights.lairs(hero);
    let lairs = lairs.iter().filter(|_| boss.is_none()).map(|(at, lair)| (lair_icon(lair.challenge), *at));
    let elite =
        sights.elite().into_iter().chain(sights.grudge()).find(|&at| near(at)).map(|at| (MapIcon::Elite, at));
    let shown = uncluttered(
        boss.into_iter()
            .chain(lairs)
            .chain(ranked(goals, elite))
            .filter_map(|(icon, world)| target(icon, world)),
    );

    // On Low graphics they hold still.
    let pulse =
        if profile.settings.graphics.is_low() { 0.0 } else { 2.0 + 2.0 * (time.elapsed_secs() * 5.0).sin() };
    let way = |target: &Target| (target.at - size / 2.0).normalize_or(Vec2::X);
    for (&Pointer(index), mut transform, mut visibility) in &mut pointers {
        let Some(target) = shown.get(index) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let corner = (target.at - SIZE / 2.0).round();
        let translation = Val2::px(corner.x, corner.y);
        if transform.translation != translation {
            transform.translation = translation;
        }
    }
    for (&Icon(index), mut image) in &mut icons {
        if let Some(target) = shown.get(index) {
            show_icon(&mut image, target.icon);
        }
    }
    for (&Arrow(index), mut transform) in &mut arrows {
        if let Some(target) = shown.get(index) {
            let out = (way(target) * (ARROW_OUT + pulse)).round();
            transform.translation = Val2::px(out.x, out.y);
        }
    }
    for (&Arrow(index), mut image) in &mut heads {
        if let Some(target) = shown.get(index) {
            turn_icon(&mut image, ARROW, way(target));
        }
    }
    for (&Away(index), mut text, mut node) in &mut texts {
        if let Some(target) = shown.get(index) {
            set_text(&mut text, say_with(language.0, Key::Paces, &[&target.away]));
            // Moved from its place under the pointer.
            let top = px(away_top(way(target)) - away_top(Vec2::ZERO));
            if node.top != top {
                node.top = top;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Vec2 = Vec2::new(1000.0, 500.0);

    fn view() -> Rect {
        Rect::from_center_half_size(Vec2::ZERO, Vec2::new(200.0, 100.0))
    }

    #[test]
    fn scattered_pieces_crowd_out_neither_the_elite_nor_another_goal() {
        let at = |x: f32| Vec2::new(x, 0.0);
        let goals = [(MapIcon::Shard, at(1.0)), (MapIcon::Shard, at(2.0)), (MapIcon::Cage, at(3.0))];
        let ranked = ranked(goals, Some((MapIcon::Elite, at(4.0))));
        let order: Vec<f32> = ranked.iter().map(|(_, at)| at.x).collect();
        assert_eq!(order, [1.0, 3.0, 4.0, 2.0]);
    }

    #[test]
    fn nothing_in_sight_is_pointed_at() {
        assert_eq!(edge_point(view(), SCREEN, Vec2::new(150.0, -80.0), INSET), None);
    }

    #[test]
    fn pointers_sit_on_the_edge_towards_the_target() {
        let edge = |target, inset| edge_point(view(), SCREEN, target, inset).expect("out of sight");
        assert!((edge(Vec2::new(900.0, 0.0), Vec2::ZERO) - Vec2::new(1000.0, 250.0)).length() < 1e-2);
        assert!((edge(Vec2::new(0.0, 500.0), Vec2::ZERO) - Vec2::new(500.0, 0.0)).length() < 1e-2);
        let corner = edge(Vec2::new(-400.0, -200.0), INSET);
        assert!(corner.x < 500.0 && corner.y > 250.0, "down and to the left");
        let room = Rect::from_corners(INSET - 0.1, SCREEN - INSET + 0.1);
        assert!(room.contains(corner), "{corner}");
    }

    /// Whichever way it points, and at the far end of its pulse (#534).
    #[test]
    fn an_arrow_never_lies_over_the_distance() {
        for degrees in 0..360 {
            let way = Vec2::from_angle((degrees as f32).to_radians());
            let top = away_top(way) - SIZE / 2.0;
            // "128 M", the widest there is.
            let distance = Rect::new(-24.0, top, 24.0, top + AWAY_LINE);
            for out in [ARROW_OUT, ARROW_OUT + 4.0] {
                let arrow = Rect::from_center_half_size(way * out, Vec2::splat(8.0));
                assert!(arrow.intersect(distance).is_empty(), "{degrees} degrees");
            }
        }
    }

    #[test]
    fn a_pointer_steps_off_the_hud_towards_the_middle() {
        let column = Rect::new(700.0, 0.0, 1000.0, 300.0);
        let at = clear_of(&[column], Vec2::new(944.0, 120.0), SCREEN);
        assert!(!column.inflate(SIZE / 2.0).contains(at), "{at}");
        assert!(at.y > 120.0 && at.y < 250.0 && at.x < 944.0, "still that way: {at}");
        let free = Vec2::new(944.0, 400.0);
        assert_eq!(clear_of(&[column], free, SCREEN), free);
        // Over a line of text along the bottom, its distance clears it too.
        let hint = Rect::new(280.0, 620.0, 1000.0, 640.0);
        let at = clear_of(&[hint], Vec2::new(480.0, 610.0), Vec2::new(1280.0, 720.0));
        assert!(at.y + AWAY_DOWN <= hint.min.y, "{at}");
    }

    #[test]
    fn two_that_would_overlap_show_as_the_first_and_few_show_at_all() {
        let target = |x: f32| Target { icon: MapIcon::Relic, away: x as u32, at: Vec2::new(x, 52.0) };
        let kept = uncluttered([target(100.0), target(130.0), target(300.0)]);
        assert_eq!(kept, [target(100.0), target(300.0)]);
        assert_eq!(uncluttered((0..9).map(|i| target(i as f32 * 100.0))).len(), MOST);
    }
}
