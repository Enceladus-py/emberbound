//! Menus that work the same with keys, mouse and fingers: up/down moves the
//! focus between [`MenuItem`]s, Enter or a click or a tap presses one, and
//! left/right steps an adjustable one (a setting). A click or tap on an
//! adjustable item's [`StepBack`] (its "<", where it draws one) steps it
//! back, anywhere else forward; a part marked [`StepBy`] steps it by its own
//! amount (a weapon tile, a carousel's side card). Screens only build their
//! items and answer [`MenuPressed`].

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{GameCue, MenuInput};

use emberbound_core::SpriteLibrary;
use emberbound_pixelart::UiIcon;

use crate::theme::{self, font};
use crate::widgets::{label, ui_icon};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<MenuFocus>()
        .add_message::<MenuPressed>()
        .add_systems(
            Update,
            (keep_focus, navigate, press_by_tap, show_focus, click_on_press)
                .chain()
                .run_if(any_with_component::<MenuItem>),
        )
        .add_observer(press_by_click)
        .add_observer(focus_by_hover);
}

/// Something in a menu that can be focused and pressed. Items are visited in
/// `order`.
#[derive(Component, Debug, Clone, Copy)]
pub struct MenuItem {
    pub order: u32,
    /// Left/right step it (a setting with values) rather than move on.
    pub adjustable: bool,
}

/// An item was pressed: `step` is +1 for Enter (0 on an [`EnterGoesOn`]), a click, a tap or right,
/// and -1 for left or a click or tap on an adjustable item's [`StepBack`].
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuPressed {
    pub item: Entity,
    pub step: i32,
}

/// Marks the "<" inside an adjustable item: a click or tap on it steps the
/// item back.
#[derive(Component, Debug, Clone, Copy)]
pub struct StepBack;

/// Marks a part of an adjustable item that a click or tap steps the item by
/// this much (0: leaves it be). Hidden parts are never hit.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepBy(pub i32);

/// Items side by side: left/right moves along them, and up/down treats
/// them as one stop. Items of one row share the number.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuRow(pub u32);

/// The item of a [`MenuRow`] that up/down enters the row at (its first
/// without one). Of several, the first in order.
#[derive(Component, Debug, Clone, Copy)]
pub struct RowEntry;

/// An adjustable item whose choice is made by showing it (a carousel): Enter
/// keeps it and goes on to the screen's [`RowEntry`], or the next item
/// without one, rather than step past it.
#[derive(Component, Debug, Clone, Copy)]
pub struct EnterGoesOn;

/// An item whose focus shows on another entity's border (a frame drawn over
/// it) instead of its own border and fill, which are left alone.
#[derive(Component, Debug, Clone, Copy)]
pub struct FocusRing(pub Entity);

/// The "<"s and [`StepBy`] parts, with where they are, to hit-test presses
/// against.
type StepBacks<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ComputedNode,
        &'static UiGlobalTransform,
        Option<&'static StepBy>,
        Option<&'static InheritedVisibility>,
    ),
    Or<(With<StepBack>, With<StepBy>)>,
>;

/// The focused item; the first one when a menu appears.
#[derive(Resource, Debug, Default)]
pub struct MenuFocus(pub Option<Entity>);

fn keep_focus(items: Query<(Entity, &MenuItem)>, mut focus: ResMut<MenuFocus>) {
    if focus.0.is_none_or(|entity| !items.contains(entity)) {
        focus.0 = items.iter().min_by_key(|(_, item)| item.order).map(|(entity, _)| entity);
    }
}

fn navigate(
    intent: Res<MenuInput>,
    items: Query<(Entity, &MenuItem, Option<&MenuRow>, Has<RowEntry>)>,
    goes_on: Query<(), With<EnterGoesOn>>,
    mut focus: ResMut<MenuFocus>,
    mut pressed: MessageWriter<MenuPressed>,
    mut cues: MessageWriter<GameCue>,
) {
    let Some((current, item, row, _)) = focus.0.and_then(|entity| items.get(entity).ok()) else { return };
    let row = row.copied();
    let mut order: Vec<_> =
        items.iter().map(|(entity, item, row, _)| (entity, item.order, row.copied())).collect();
    order.sort_by_key(|(_, order, _)| *order);
    let at = order.iter().position(|(entity, ..)| *entity == current).unwrap_or(0) as i32;
    let len = order.len() as i32;
    if intent.navigate.y != 0 {
        // Up is +1 on the stick but earlier in the list. Items side by side
        // in a row are one stop, entered at its [`RowEntry`] (or its first).
        let mut next = at;
        for _ in 0..len {
            next = (next - intent.navigate.y).rem_euclid(len);
            if row.is_none() || order[next as usize].2 != row {
                break;
            }
        }
        let (landed, row) = (order[next as usize].0, order[next as usize].2);
        let mates = || order.iter().filter(move |(.., each)| row.is_some() && *each == row);
        let entry = mates()
            .find(|(entity, ..)| items.get(*entity).is_ok_and(|(.., entry)| entry))
            .or_else(|| mates().next());
        focus.0 = Some(entry.map_or(landed, |(entity, ..)| *entity));
    } else if intent.navigate.x != 0 && item.adjustable {
        pressed.write(MenuPressed { item: current, step: intent.navigate.x.signum() });
    } else if intent.navigate.x != 0 && row.is_some() {
        // Along a row of buttons, without leaving it.
        let mates: Vec<_> =
            order.iter().filter(|(.., each)| *each == row).map(|(entity, ..)| *entity).collect();
        let here = mates.iter().position(|entity| *entity == current).unwrap_or(0) as i32;
        let next = (here + intent.navigate.x.signum()).clamp(0, mates.len() as i32 - 1);
        focus.0 = Some(mates[next as usize]);
    } else if intent.confirm && goes_on.contains(current) {
        pressed.write(MenuPressed { item: current, step: 0 });
        // A press all the same, though it steps nothing.
        cues.write(GameCue::UiTap);
        let entry = order.iter().find(|(entity, ..)| items.get(*entity).is_ok_and(|(.., entry)| entry));
        focus.0 = Some(entry.unwrap_or(&order[((at + 1) % len) as usize]).0);
    } else if intent.confirm {
        pressed.write(MenuPressed { item: current, step: 1 });
    }
}

type TapTargets<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static MenuItem,
        Option<&'static bevy::ui::CalculatedClip>,
        Option<&'static bevy::ui::ComputedStackIndex>,
    ),
>;

/// Fingers press through [`MenuInput::tap`], hit-testing the items
/// directly, as picking can miss a quick tap from a new touch pointer.
fn press_by_tap(
    intent: Res<MenuInput>,
    window: Single<&Window, With<PrimaryWindow>>,
    items: TapTargets,
    backs: StepBacks,
    parents: Query<&ChildOf>,
    mut focus: ResMut<MenuFocus>,
    mut pressed: MessageWriter<MenuPressed>,
) {
    let Some(tap) = intent.tap else { return };
    // Layout is in physical pixels; taps are logical.
    let point = tap * window.scale_factor();
    // The item drawn on top, among those the tap is on and no clipping
    // parent hides there (an item panned out of a scrolled or clipped view
    // must not take a tap meant for a button drawn over it).
    let hit = items
        .iter()
        .filter(|(_, node, transform, _, clip, _)| {
            node.contains_point(**transform, point) && clip.is_none_or(|clip| clip.contains_point(point))
        })
        .max_by_key(|(.., stack)| stack.map_or(0, |stack| stack.0));
    if let Some((item, _, _, menu_item, _, _)) = hit {
        focus.0 = Some(item);
        pressed.write(MenuPressed { item, step: step_at(item, menu_item, point, &backs, &parents) });
    }
}

/// Which way a press at `point` (physical pixels) on `item` steps it: by a
/// [`StepBy`] part's amount, back on an adjustable item's own "<", else
/// forward.
fn step_at(
    item: Entity,
    menu_item: &MenuItem,
    point: Vec2,
    backs: &StepBacks,
    parents: &Query<&ChildOf>,
) -> i32 {
    let hit = backs.iter().find(|(back, node, transform, _, visible)| {
        visible.is_none_or(|visible| visible.get())
            && node.contains_point(**transform, point)
            && parents.iter_ancestors(*back).any(|parent| parent == item)
    });
    // Parts that step by their own amount make the rest of the item blank:
    // a press between them steps nowhere.
    let has_parts = || {
        backs.iter().any(|(part, _, _, step, _)| {
            step.is_some() && parents.iter_ancestors(part).any(|parent| parent == item)
        })
    };
    match hit {
        Some((.., step, _)) if menu_item.adjustable => step.map_or(-1, |step| step.0),
        None if menu_item.adjustable && has_parts() => 0,
        _ => 1,
    }
}

/// Whether a tap at `tap` (logical pixels) landed on any menu item.
pub fn tap_hits_item(
    tap: Vec2,
    window: &Window,
    items: &Query<(Entity, &ComputedNode, &UiGlobalTransform), With<MenuItem>>,
) -> bool {
    let point = tap * window.scale_factor();
    items.iter().any(|(_, node, transform)| node.contains_point(*transform, point))
}

/// Mouse clicks; touches are handled by [`press_by_tap`].
fn press_by_click(
    click: On<PointerClick>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    items: Query<&MenuItem>,
    backs: StepBacks,
    parents: Query<&ChildOf>,
    mut focus: ResMut<MenuFocus>,
    mut pressed: MessageWriter<MenuPressed>,
) {
    let item = click.event_target();
    let Ok(menu_item) = items.get(item) else { return };
    if click.pointer.id.is_touch() {
        return;
    }
    focus.0 = Some(item);
    // Layout is in physical pixels; the pointer is logical.
    let scale = window.map_or(1.0, |window| window.scale_factor());
    let point = click.pointer.position * scale;
    pressed.write(MenuPressed { item, step: step_at(item, menu_item, point, &backs, &parents) });
}

fn focus_by_hover(over: On<PointerOver>, items: Query<(), With<MenuItem>>, mut focus: ResMut<MenuFocus>) {
    let item = over.event_target();
    if !over.pointer.id.is_touch() && items.contains(item) {
        focus.0 = Some(item);
    }
}

/// Every press clicks.
fn click_on_press(mut pressed: MessageReader<MenuPressed>, mut cues: MessageWriter<GameCue>) {
    // A press that steps nowhere (between an item's parts) stays quiet.
    if pressed.read().filter(|press| press.step != 0).count() > 0 {
        cues.write(GameCue::UiTap);
    }
}

/// The focused item glows ember; the rest sit quietly.
fn show_focus(
    focus: Res<MenuFocus>,
    mut items: Query<(Entity, Ref<MenuItem>, &mut BorderColor, &mut BackgroundColor), Without<FocusRing>>,
    ringed: Query<(Entity, Ref<MenuItem>, &FocusRing)>,
    mut rings: Query<&mut BorderColor, Without<MenuItem>>,
) {
    let color = |entity| if focus.0 == Some(entity) { theme::EMBER } else { theme::PANEL_BORDER };
    for (entity, item, mut border, mut fill) in &mut items {
        if !focus.is_changed() && !item.is_added() {
            continue;
        }
        let focused = focus.0 == Some(entity);
        border.set_if_neq(BorderColor::all(color(entity)));
        fill.set_if_neq(BackgroundColor(if focused { theme::PANEL_FOCUS } else { theme::PANEL }));
    }
    for (entity, item, ring) in &ringed {
        if (focus.is_changed() || item.is_added())
            && let Ok(mut border) = rings.get_mut(ring.0)
        {
            border.set_if_neq(BorderColor::all(color(entity)));
        }
    }
}

/// How round every menu button's corners are, in design pixels.
pub const BUTTON_RADIUS: f32 = 8.0;

/// The width of a screen's [`back_button`], so the title can stand beside it.
pub const BACK_CHIP_WIDTH: f32 = 150.0;

/// A screen's way back, as a pill in its top-left corner: a phone's thumb
/// finds it where every app keeps it, and the screen's own content has the
/// rest of the room.
pub fn back_button(order: u32, caption: String, library: &SpriteLibrary) -> impl Bundle + use<> {
    (
        MenuItem { order, adjustable: false },
        crate::notch::Edge::Left(20.0),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(20),
            width: px(BACK_CHIP_WIDTH),
            padding: UiRect::axes(px(12), px(8)),
            border: px(2).all(),
            border_radius: BorderRadius::MAX,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(8),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![
            ui_icon(library, UiIcon::Back, 2.0, theme::PARCHMENT),
            label(caption, font::BODY, theme::PARCHMENT)
        ],
    )
}

/// A chunky button with a centred caption.
pub fn button(order: u32, caption: String, size: f32, width: f32) -> impl Bundle {
    (
        MenuItem { order, adjustable: false },
        Node {
            width: px(width),
            padding: UiRect::axes(px(16), px(10)),
            border: px(2).all(),
            border_radius: BorderRadius::all(px(BUTTON_RADIUS)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![label(caption, size, theme::PARCHMENT)],
    )
}

/// The primary button: an ember caption of `size`, a thicker frame.
pub fn primary_button_sized(order: u32, caption: String, size: f32, width: f32) -> impl Bundle {
    (
        MenuItem { order, adjustable: false },
        Node {
            width: px(width),
            padding: UiRect::axes(px(16), px(14)),
            border: px(3).all(),
            border_radius: BorderRadius::all(px(BUTTON_RADIUS)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![label(caption, size, theme::EMBER)],
    )
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    fn app() -> (App, [Entity; 3]) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<MenuFocus>()
            .add_message::<MenuPressed>()
            .add_systems(Update, (keep_focus, navigate).chain());
        let mut spawn = |order, adjustable| app.world_mut().spawn(MenuItem { order, adjustable }).id();
        // Spawned out of order: focus follows `order`, not spawn order.
        let (b, a, c) = (spawn(1, true), spawn(0, false), spawn(2, false));
        app.update();
        (app, [a, b, c])
    }

    fn press(app: &mut App, edit: impl FnOnce(&mut MenuInput)) -> Vec<MenuPressed> {
        edit(&mut app.world_mut().resource_mut::<MenuInput>());
        app.update();
        *app.world_mut().resource_mut::<MenuInput>() = MenuInput::default();
        app.world_mut().resource_mut::<Messages<MenuPressed>>().drain().collect()
    }

    fn focused(app: &App) -> Option<Entity> {
        app.world().resource::<MenuFocus>().0
    }

    #[test]
    fn focus_starts_on_the_first_item_and_wraps() {
        let (mut app, [a, b, c]) = app();
        assert_eq!(focused(&app), Some(a));
        press(&mut app, |intent| intent.navigate.y = -1);
        assert_eq!(focused(&app), Some(b));
        press(&mut app, |intent| intent.navigate.y = -1);
        press(&mut app, |intent| intent.navigate.y = -1);
        assert_eq!(focused(&app), Some(a), "down from the last wraps to the first");
        press(&mut app, |intent| intent.navigate.y = 1);
        assert_eq!(focused(&app), Some(c), "up from the first wraps to the last");
    }

    #[test]
    fn enter_presses_and_sideways_only_steps_adjustable_items() {
        let (mut app, [a, b, _]) = app();
        assert_eq!(press(&mut app, |intent| intent.confirm = true), vec![MenuPressed { item: a, step: 1 }]);
        assert!(press(&mut app, |intent| intent.navigate.x = 1).is_empty(), "a button has no values");
        press(&mut app, |intent| intent.navigate.y = -1);
        assert_eq!(press(&mut app, |intent| intent.navigate.x = -1), vec![MenuPressed { item: b, step: -1 }]);
    }

    /// A 420 x 40 item centred at (500, 100), with a 36 x 30 "<" centred
    /// at `back` when it has one, and a tap at `tap`.
    fn tap(adjustable: bool, back: Option<Vec2>, tap: Vec2) -> Vec<MenuPressed> {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<MenuInput>()
            .init_resource::<MenuFocus>()
            .add_message::<MenuPressed>()
            .add_systems(Update, press_by_tap);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let node = |size: Vec2, at: Vec2| {
            (ComputedNode { size, ..default() }, UiGlobalTransform::from_translation(at))
        };
        let item = app
            .world_mut()
            .spawn((MenuItem { order: 0, adjustable }, node(Vec2::new(420.0, 40.0), Vec2::new(500.0, 100.0))))
            .id();
        if let Some(back) = back {
            // Nested like the hero rows: item > value > "<".
            let value = app.world_mut().spawn((Node::default(), ChildOf(item))).id();
            app.world_mut().spawn((StepBack, node(Vec2::new(36.0, 30.0), back), ChildOf(value)));
        }
        app.world_mut().resource_mut::<MenuInput>().tap = Some(tap);
        app.update();
        app.world_mut().resource_mut::<Messages<MenuPressed>>().drain().collect()
    }

    #[test]
    fn a_tap_on_an_adjustable_items_back_arrow_steps_it_back() {
        let back = Some(Vec2::new(520.0, 100.0));
        let steps = |pressed: Vec<MenuPressed>| pressed.iter().map(|press| press.step).collect::<Vec<_>>();
        assert_eq!(steps(tap(true, back, Vec2::new(525.0, 105.0))), vec![-1], "on the \"<\"");
        assert_eq!(steps(tap(true, back, Vec2::new(320.0, 100.0))), vec![1], "on the caption");
        assert_eq!(steps(tap(true, back, Vec2::new(690.0, 100.0))), vec![1], "on the \">\"");
        // A setting row draws no "<": every tap steps it on, as before.
        assert_eq!(steps(tap(true, None, Vec2::new(320.0, 100.0))), vec![1]);
        assert_eq!(steps(tap(false, back, Vec2::new(525.0, 105.0))), vec![1], "a button only presses");
        assert!(tap(true, back, Vec2::new(100.0, 100.0)).is_empty(), "off the item");
    }

    #[test]
    fn a_tap_on_a_step_by_part_steps_the_item_by_its_amount() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<MenuInput>()
            .init_resource::<MenuFocus>()
            .add_message::<MenuPressed>()
            .add_systems(Update, press_by_tap);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let node = |size: Vec2, at: Vec2| {
            (ComputedNode { size, ..default() }, UiGlobalTransform::from_translation(at))
        };
        let item = app
            .world_mut()
            .spawn((
                MenuItem { order: 0, adjustable: true },
                node(Vec2::new(600.0, 100.0), Vec2::new(500.0, 100.0)),
            ))
            .id();
        let tile = |step| (StepBy(step), ChildOf(item));
        app.world_mut().spawn((tile(2), node(Vec2::new(100.0, 80.0), Vec2::new(700.0, 100.0))));
        app.world_mut().spawn((tile(0), node(Vec2::new(100.0, 80.0), Vec2::new(500.0, 100.0))));
        app.world_mut().spawn((
            tile(-2),
            node(Vec2::new(100.0, 80.0), Vec2::new(300.0, 100.0)),
            InheritedVisibility::HIDDEN,
        ));
        let mut steps = |at: Vec2| {
            app.world_mut().resource_mut::<MenuInput>().tap = Some(at);
            app.update();
            app.world_mut()
                .resource_mut::<Messages<MenuPressed>>()
                .drain()
                .map(|press| press.step)
                .collect::<Vec<_>>()
        };
        assert_eq!(steps(Vec2::new(710.0, 100.0)), vec![2]);
        assert_eq!(steps(Vec2::new(500.0, 90.0)), vec![0], "the part on show stays");
        assert_eq!(steps(Vec2::new(300.0, 100.0)), vec![0], "a hidden part is not hit: blank");
        assert_eq!(steps(Vec2::new(610.0, 100.0)), vec![0], "between parts steps nowhere");
    }

    #[test]
    fn a_row_of_buttons_is_one_stop_up_and_down_and_walked_left_and_right() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<MenuFocus>()
            .add_message::<MenuPressed>()
            .add_systems(Update, (keep_focus, navigate).chain());
        let mut spawn = |order, row: Option<u32>| {
            let item = app.world_mut().spawn(MenuItem { order, adjustable: false }).id();
            if let Some(row) = row {
                app.world_mut().entity_mut(item).insert(MenuRow(row));
            }
            item
        };
        let (top, back, begin) = (spawn(0, None), spawn(1, Some(7)), spawn(2, Some(7)));
        let other = spawn(3, Some(8));
        app.world_mut().entity_mut(begin).insert(RowEntry);
        app.update();
        let go = |app: &mut App, edit: fn(&mut MenuInput)| {
            press(app, edit);
            focused(app)
        };
        assert_eq!(go(&mut app, |intent| intent.navigate.y = -1), Some(begin), "down enters at the entry");
        assert_eq!(go(&mut app, |intent| intent.navigate.x = -1), Some(back));
        assert_eq!(go(&mut app, |intent| intent.navigate.x = -1), Some(back), "the row's end stays");
        assert_eq!(go(&mut app, |intent| intent.navigate.y = -1), Some(other), "down leaves the row");
        assert_eq!(
            go(&mut app, |intent| intent.navigate.y = -1),
            Some(top),
            "a row with no entry is one stop"
        );
        assert_eq!(go(&mut app, |intent| intent.navigate.y = 1), Some(other), "entered at its first");
        assert_eq!(go(&mut app, |intent| intent.navigate.y = 1), Some(begin), "up enters at the entry too");
    }

    /// Enter on a hero's card picks that hero; it used to step to the next.
    #[test]
    fn enter_on_a_carousel_keeps_the_card_and_goes_on() {
        let (mut app, [a, b, c]) = app();
        app.world_mut().entity_mut(a).insert(EnterGoesOn);
        app.world_mut().resource_mut::<MenuFocus>().0 = Some(a);
        assert_eq!(press(&mut app, |intent| intent.confirm = true), vec![MenuPressed { item: a, step: 0 }]);
        assert_eq!(focused(&app), Some(b), "on to the next item");
        for (entry, why) in [(c, "to the button the screen leads to"), (b, "the first of two: Unlock")] {
            app.world_mut().entity_mut(entry).insert(RowEntry);
            app.world_mut().resource_mut::<MenuFocus>().0 = Some(a);
            press(&mut app, |intent| intent.confirm = true);
            assert_eq!(focused(&app), Some(entry), "{why}");
        }
    }

    #[test]
    fn a_ringed_item_shows_its_focus_on_the_ring_and_leaves_its_own_colours() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<MenuFocus>().add_systems(Update, show_focus);
        let ring = app.world_mut().spawn(BorderColor::all(theme::PANEL_BORDER)).id();
        let clear = (BorderColor::all(Color::NONE), BackgroundColor(Color::NONE));
        let item =
            app.world_mut().spawn((MenuItem { order: 0, adjustable: true }, FocusRing(ring), clear)).id();
        let other = app.world_mut().spawn((MenuItem { order: 1, adjustable: false }, clear)).id();
        let border = |app: &App, entity| app.world().get::<BorderColor>(entity).unwrap().top;
        app.world_mut().resource_mut::<MenuFocus>().0 = Some(item);
        app.update();
        assert_eq!(border(&app, ring), theme::EMBER);
        assert_eq!(border(&app, item), Color::NONE, "its own border is left alone");
        assert_eq!(app.world().get::<BackgroundColor>(item).unwrap().0, Color::NONE);
        app.world_mut().resource_mut::<MenuFocus>().0 = Some(other);
        app.update();
        assert_eq!(border(&app, ring), theme::PANEL_BORDER);
        assert_eq!(border(&app, other), theme::EMBER);
    }

    #[test]
    fn a_vanished_focus_moves_to_the_first_item() {
        let (mut app, [a, b, _]) = app();
        press(&mut app, |intent| intent.navigate.y = -1);
        assert_eq!(focused(&app), Some(b));
        app.world_mut().despawn(b);
        app.update();
        assert_eq!(focused(&app), Some(a));
    }
}
