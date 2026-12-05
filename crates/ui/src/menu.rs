//! Menus that work the same with keys, mouse and fingers: up/down moves the
//! focus between [`MenuItem`]s, Enter or a click or a tap presses one, and
//! left/right steps an adjustable one (a setting). A click or tap on an
//! adjustable item's [`StepBack`] (its "<", where it draws one) steps it
//! back, anywhere else forward. Screens only build their items and answer
//! [`MenuPressed`].

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{GameCue, MenuInput};

use crate::theme::{self, font};
use crate::widgets::label;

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

/// An item was pressed: `step` is +1 for Enter, a click, a tap or right,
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

/// The "<"s, with where they are, to hit-test presses against.
type StepBacks<'w, 's> =
    Query<'w, 's, (Entity, &'static ComputedNode, &'static UiGlobalTransform), With<StepBack>>;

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
    items: Query<(Entity, &MenuItem)>,
    mut focus: ResMut<MenuFocus>,
    mut pressed: MessageWriter<MenuPressed>,
) {
    let Some(current) = focus.0.and_then(|entity| items.get(entity).ok()) else { return };
    if intent.navigate.y != 0 {
        let mut order: Vec<_> = items.iter().collect();
        order.sort_by_key(|(_, item)| item.order);
        let at = order.iter().position(|(entity, _)| *entity == current.0).unwrap_or(0) as i32;
        // Up is +1 on the stick but earlier in the list.
        let next = (at - intent.navigate.y).rem_euclid(order.len() as i32);
        focus.0 = Some(order[next as usize].0);
    } else if intent.navigate.x != 0 && current.1.adjustable {
        pressed.write(MenuPressed { item: current.0, step: intent.navigate.x.signum() });
    } else if intent.confirm {
        pressed.write(MenuPressed { item: current.0, step: 1 });
    }
}

/// Fingers press through [`MenuInput::tap`], hit-testing the items
/// directly, as picking can miss a quick tap from a new touch pointer.
fn press_by_tap(
    intent: Res<MenuInput>,
    window: Single<&Window, With<PrimaryWindow>>,
    items: Query<(Entity, &ComputedNode, &UiGlobalTransform, &MenuItem)>,
    backs: StepBacks,
    parents: Query<&ChildOf>,
    mut focus: ResMut<MenuFocus>,
    mut pressed: MessageWriter<MenuPressed>,
) {
    let Some(tap) = intent.tap else { return };
    // Layout is in physical pixels; taps are logical.
    let point = tap * window.scale_factor();
    if let Some((item, _, _, menu_item)) =
        items.iter().find(|(_, node, transform, _)| node.contains_point(**transform, point))
    {
        focus.0 = Some(item);
        pressed.write(MenuPressed { item, step: step_at(item, menu_item, point, &backs, &parents) });
    }
}

/// Which way a press at `point` (physical pixels) on `item` steps it: back
/// on an adjustable item's own "<", else forward.
fn step_at(
    item: Entity,
    menu_item: &MenuItem,
    point: Vec2,
    backs: &StepBacks,
    parents: &Query<&ChildOf>,
) -> i32 {
    let on_back = backs.iter().any(|(back, node, transform)| {
        node.contains_point(*transform, point) && parents.iter_ancestors(back).any(|parent| parent == item)
    });
    if menu_item.adjustable && on_back { -1 } else { 1 }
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
    if pressed.read().count() > 0 {
        cues.write(GameCue::UiTap);
    }
}

/// The focused item glows ember; the rest sit quietly.
fn show_focus(
    focus: Res<MenuFocus>,
    mut items: Query<(Entity, Ref<MenuItem>, &mut BorderColor, &mut BackgroundColor)>,
) {
    for (entity, item, mut border, mut fill) in &mut items {
        if !focus.is_changed() && !item.is_added() {
            continue;
        }
        let focused = focus.0 == Some(entity);
        border.set_if_neq(BorderColor::all(if focused { theme::EMBER } else { theme::PANEL_BORDER }));
        fill.set_if_neq(BackgroundColor(if focused { theme::PANEL_FOCUS } else { theme::PANEL }));
    }
}

/// A chunky button with a centred caption.
pub fn button(order: u32, caption: String, size: f32, width: f32) -> impl Bundle {
    (
        MenuItem { order, adjustable: false },
        Node {
            width: px(width),
            padding: UiRect::axes(px(16), px(10)),
            border: px(3).all(),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![label(caption, size, theme::PARCHMENT)],
    )
}

/// The primary button: bigger, ember caption.
pub fn primary_button(order: u32, caption: String, width: f32) -> impl Bundle {
    (
        MenuItem { order, adjustable: false },
        Node {
            width: px(width),
            padding: UiRect::axes(px(16), px(14)),
            border: px(4).all(),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![label(caption, font::HEADLINE, theme::EMBER)],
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
    fn a_vanished_focus_moves_to_the_first_item() {
        let (mut app, [a, b, _]) = app();
        press(&mut app, |intent| intent.navigate.y = -1);
        assert_eq!(focused(&app), Some(b));
        app.world_mut().despawn(b);
        app.update();
        assert_eq!(focused(&app), Some(a));
    }
}
