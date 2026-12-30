//! The HUD size setting (#66): Settings' Small / Medium / Large scales the
//! in-run HUD's two side columns (the vitals with the dragon badge and the
//! boons beneath them; the run facts with the objectives and the minimap
//! under them) from the corners they hang in. Menus, the boss bars, the
//! edge pointers and the touch controls keep their size.
//!
//! One scale per column, applied as a [`UiTransform`] on the column, so no
//! widget needs to know about it; a margin on the column's inner side keeps
//! room for what it grew by, so the boss bars between them give way instead
//! of being drawn over. A Large HUD grows only as far as it fits: never
//! past the screen's edges, nor down onto the touch controls, and always
//! leaving the boss bars [`BOSS_MIN`] across. It is never drawn smaller
//! than Medium for that.
//!
//! Presentation only (`Update`).

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{GameState, InputMode, PadLayout, PlayerProfile};

use crate::boon_strip::BoonStrip;
use crate::map::minimap::MinimapSlot;

/// The HUD root's padding and the gap between its columns, as
/// `spawn_hud` lays them out, in design pixels.
const PAD_X: f32 = 32.0;
const PAD_Y: f32 = 16.0;
const COLUMN_GAP: f32 = 12.0;
/// Room kept between a column and the touch controls under it.
const ABOVE_PAD: f32 = 8.0;
/// The least width a Large HUD leaves the boss bars between its columns,
/// in design pixels: room for the longest boss name in the title font
/// (eight glyphs of 24 pixels) on one line, with the bar under it. A
/// Medium HUD on a portrait phone (960 design pixels across) leaves them
/// 272, so this never pushes Large below Medium there.
const BOSS_MIN: f32 = 260.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, fit_hud.run_if(in_state(GameState::InRun)));
}

/// The full-screen node the HUD hangs from.
#[derive(Component, Debug)]
pub(super) struct HudRoot;

/// Which corner a side column hangs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    /// The vitals and the boons, top-left.
    Left,
    /// The run facts, the objectives and the minimap, top-right.
    Right,
}

/// The room the side columns have, in design pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Room {
    /// The screen's width, less what a notch takes of it on both sides.
    pub width: f32,
    /// How far down a column may reach: the screen's bottom edge less the
    /// padding, or the top of the touch controls.
    pub bottom: f32,
}

/// The scale the left and right columns are drawn at for the player's
/// `chosen` one, given their sizes as designed (`left`, `right`) and the
/// `room` they have. Small and Medium are drawn as chosen; Large grows
/// only as far as it fits, leaving the boss bars between the columns at
/// least [`BOSS_MIN`], and never below Medium.
pub(crate) fn fitted_scales(chosen: f32, left: Vec2, right: Vec2, room: Room) -> [f32; 2] {
    if chosen <= 1.0 {
        return [chosen; 2];
    }
    let across = (room.width - 2.0 * PAD_X - 2.0 * COLUMN_GAP - BOSS_MIN) / (left.x + right.x);
    let fit = |size: Vec2| {
        let down = (room.bottom - PAD_Y) / size.y;
        // (`min`/`max` pass over a NaN from an unmeasured column.)
        chosen.min(across.min(down).max(1.0))
    };
    [fit(left), fit(right)]
}

/// How far down the HUD may reach on a screen `design_height` design
/// pixels tall, in design pixels: above the touch controls while they show
/// (`touch`: the UI's scale and where the controls sit, in window pixels).
fn bottom(design_height: f32, touch: Option<(f32, PadLayout)>) -> f32 {
    let screen = design_height - PAD_Y;
    let Some((ui_scale, pad)) = touch else { return screen };
    let tops = [
        pad.stick_home.y - pad.stick_radius,
        pad.attack_center.y - pad.attack_radius,
        pad.dash_center.y - pad.dash_radius,
    ];
    let top = tops.into_iter().fold(f32::INFINITY, f32::min) / ui_scale.max(0.01);
    screen.min(top - ABOVE_PAD)
}

/// Where the column's top corner should sit and how much room it keeps
/// beside it, for `scale` and its designed `size`: it grows from its
/// corner, inwards and down.
fn placement(side: Side, size: Vec2, scale: f32) -> (Vec2, f32) {
    let grow = size * (scale - 1.0);
    let shift = match side {
        Side::Left => Vec2::new(grow.x, grow.y) * 0.5,
        Side::Right => Vec2::new(-grow.x, grow.y) * 0.5,
    };
    (shift, grow.x.max(0.0))
}

type ColumnParts<'w> = (&'w ComputedNode, &'w mut Node, &'w mut UiTransform);

#[allow(clippy::too_many_arguments)]
fn fit_hud(
    profile: Res<PlayerProfile>,
    mode: Res<InputMode>,
    ui_scale: Option<Res<UiScale>>,
    inwards: crate::notch::Inwards,
    window: Query<&Window, With<PrimaryWindow>>,
    root: Single<(&ComputedNode, &Children), With<HudRoot>>,
    children: Query<&Children, Without<HudRoot>>,
    marks: Query<(Has<BoonStrip>, Has<MinimapSlot>)>,
    mut columns: Query<ColumnParts, Without<HudRoot>>,
) {
    let (screen, kids) = *root;
    // Each side column, by what it holds.
    let side_of = |column: Entity| {
        let held: &[Entity] = children.get(column).ok()?;
        held.iter().find_map(|&kid| match marks.get(kid) {
            Ok((true, _)) => Some(Side::Left),
            Ok((_, true)) => Some(Side::Right),
            _ => None,
        })
    };
    let kids: &[Entity] = kids;
    let found: Vec<(Entity, Side)> =
        kids.iter().filter_map(|&column| side_of(column).map(|side| (column, side))).collect();
    let designed = |side: Side| {
        found
            .iter()
            .find(|(_, s)| *s == side)
            .and_then(|(column, _)| columns.get(*column).ok())
            .map_or(Vec2::ZERO, |(node, ..)| node.size() * node.inverse_scale_factor())
    };
    let (left, right) = (designed(Side::Left), designed(Side::Right));

    let design = screen.size() * screen.inverse_scale_factor();
    let touch = match (*mode, window.single(), ui_scale) {
        (InputMode::Touch, Ok(window), Some(ui_scale)) => {
            Some((ui_scale.0, PadLayout::for_window_with(window.size(), &profile.settings)))
        }
        _ => None,
    };
    let room = Room { width: design.x - 2.0 * inwards.get(), bottom: bottom(design.y, touch) };
    let [left_scale, right_scale] = fitted_scales(profile.settings.hud_size.scale(), left, right, room);

    for (column, side) in found {
        let Ok((node_size, mut node, mut transform)) = columns.get_mut(column) else { continue };
        let size = node_size.size() * node_size.inverse_scale_factor();
        let scale = if side == Side::Left { left_scale } else { right_scale };
        let (shift, room_beside) = placement(side, size, scale);
        let wanted =
            UiTransform { translation: Val2::px(shift.x, shift.y), scale: Vec2::splat(scale), ..*transform };
        if *transform != wanted {
            *transform = wanted;
        }
        let margin = match side {
            Side::Left => UiRect { right: px(room_beside), ..default() },
            Side::Right => UiRect { left: px(room_beside), ..default() },
        };
        if node.margin != margin {
            node.margin = margin;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;
    use emberbound_domain::profile::HudSize;

    use super::*;

    /// About the side columns' designed sizes in a run: the vitals with a
    /// row of boons, and the run facts with three objectives and the map.
    const LEFT: Vec2 = Vec2::new(320.0, 220.0);
    const RIGHT: Vec2 = Vec2::new(280.0, 380.0);

    #[test]
    fn small_and_medium_are_drawn_as_chosen() {
        let room = Room { width: 960.0, bottom: 704.0 };
        assert_eq!(fitted_scales(HudSize::Small.scale(), LEFT, RIGHT, room), [0.8; 2]);
        assert_eq!(fitted_scales(HudSize::Medium.scale(), LEFT, RIGHT, room), [1.0; 2]);
    }

    /// The width left between the side columns for the boss bars, drawn at
    /// `scales`, on a screen `width` design pixels across.
    fn boss_room(width: f32, [left, right]: [f32; 2]) -> f32 {
        width - 2.0 * PAD_X - 2.0 * COLUMN_GAP - LEFT.x * left - RIGHT.x * right
    }

    #[test]
    fn a_large_hud_fits_a_phone_held_either_way() {
        let large = HudSize::Large.scale();
        // A portrait phone (390 x 844): the UI is shrunk to 960 design
        // pixels across. The height is there, but the width is not: Large
        // shrinks to keep the boss bars readable, never below Medium.
        let portrait = PadLayout::for_window(Vec2::new(390.0, 844.0));
        let ui_scale = 390.0 / 960.0;
        let room = Room { width: 960.0, bottom: bottom(844.0 / ui_scale, Some((ui_scale, portrait))) };
        let medium = boss_room(960.0, [1.0; 2]);
        assert_eq!(medium, 272.0, "a Medium HUD leaves the boss bars 272");
        let scales = fitted_scales(large, LEFT, RIGHT, room);
        let [left, right] = scales;
        assert!((1.0..large).contains(&left) && left == right, "Large gives way: {scales:?}");
        assert!((boss_room(960.0, scales) - BOSS_MIN).abs() < 1e-3, "{} left", boss_room(960.0, scales));
        assert!(boss_room(960.0, [large; 2]) < BOSS_MIN, "a full Large would crowd them out");

        // A landscape phone (844 x 390): 720 design pixels tall, with the
        // touch buttons under the right column, and the width to spare.
        let landscape = PadLayout::for_window(Vec2::new(844.0, 390.0));
        let ui_scale = 390.0 / 720.0;
        let width = 844.0 / ui_scale;
        let room = Room { width, bottom: bottom(720.0, Some((ui_scale, landscape))) };
        assert!(room.bottom < 704.0, "the buttons are kept clear");
        let scales = fitted_scales(large, LEFT, RIGHT, room);
        let [left, right] = scales;
        assert_eq!(left, large, "the vitals have the room");
        assert!((1.0..large).contains(&right), "the map stays above the buttons: {right}");
        assert!(PAD_Y + RIGHT.y * right <= room.bottom + 1e-3);
        assert!(boss_room(width, scales) > 600.0, "the boss bars keep plenty: {}", boss_room(width, scales));

        // Where even Medium would not fit, Large stays at Medium.
        let cramped = Room { width: 600.0, bottom: 300.0 };
        assert_eq!(fitted_scales(large, LEFT, RIGHT, cramped), [1.0; 2]);
    }

    #[test]
    fn a_column_grows_from_its_corner() {
        let (shift, beside) = placement(Side::Left, Vec2::new(100.0, 40.0), 1.5);
        assert_eq!((shift, beside), (Vec2::new(25.0, 10.0), 50.0), "right and down, room on its right");
        let (shift, beside) = placement(Side::Right, Vec2::new(100.0, 40.0), 1.5);
        assert_eq!((shift, beside), (Vec2::new(-25.0, 10.0), 50.0), "left and down, room on its left");
        let (shift, beside) = placement(Side::Right, Vec2::new(100.0, 40.0), 0.75);
        assert_eq!((shift, beside), (Vec2::new(12.5, -5.0), 0.0), "a small one shrinks into its corner");
    }

    /// The HUD's root with a column at each side, each measured as `size`.
    fn hud(size: HudSize) -> (App, Entity, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.05)))
            .add_plugins((CorePlugin, plugin));
        app.world_mut().resource_mut::<PlayerProfile>().settings.hud_size = size;
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        let measured = |size: Vec2| ComputedNode { size, ..ComputedNode::DEFAULT };
        let world = app.world_mut();
        let left =
            world.spawn((Node::default(), measured(LEFT), children![(BoonStrip, Node::default())])).id();
        let right =
            world.spawn((Node::default(), measured(RIGHT), children![(MinimapSlot, Node::default())])).id();
        world
            .spawn((HudRoot, Node::default(), measured(Vec2::new(1280.0, 720.0))))
            .add_children(&[left, right]);
        app.update();
        app.update();
        (app, left, right)
    }

    fn drawn(app: &App, column: Entity) -> (UiTransform, UiRect) {
        let world = app.world();
        (*world.get::<UiTransform>(column).unwrap(), world.get::<Node>(column).unwrap().margin)
    }

    #[test]
    fn the_setting_scales_the_hud_columns() {
        let (app, left, right) = hud(HudSize::Medium);
        assert_eq!(drawn(&app, left), (UiTransform::IDENTITY, UiRect::default()), "Medium is as designed");
        assert_eq!(drawn(&app, right), (UiTransform::IDENTITY, UiRect::default()));

        let (app, left, right) = hud(HudSize::Large);
        let large = HudSize::Large.scale();
        let (transform, margin) = drawn(&app, left);
        assert_eq!(transform.scale, Vec2::splat(large));
        assert_eq!(margin.right, px(LEFT.x * (large - 1.0)), "the boss bars make room");
        let (transform, margin) = drawn(&app, right);
        assert_eq!(transform.scale, Vec2::splat(large));
        let grow = RIGHT * (large - 1.0) * 0.5;
        assert_eq!(transform.translation, Val2::px(-grow.x, grow.y), "it grows from the top-right corner");
        assert_eq!(margin.left, px(RIGHT.x * (large - 1.0)));

        let (app, left, _) = hud(HudSize::Small);
        assert_eq!(drawn(&app, left).0.scale, Vec2::splat(HudSize::Small.scale()));
    }
}
