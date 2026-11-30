//! Menus that work the same with keys, mouse and fingers: up/down moves the
//! focus between [`MenuItem`]s, Enter or a click or a tap presses one, and
//! left/right steps an adjustable one (a setting). Screens only build their
//! items and answer [`MenuPressed`].

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{GameCue, PlayerIntent};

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
/// and -1 for left.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuPressed {
    pub item: Entity,
    pub step: i32,
}

/// The focused item; the first one when a menu appears.
#[derive(Resource, Debug, Default)]
pub struct MenuFocus(pub Option<Entity>);

fn keep_focus(items: Query<(Entity, &MenuItem)>, mut focus: ResMut<MenuFocus>) {
    if focus.0.is_none_or(|entity| !items.contains(entity)) {
        focus.0 = items.iter().min_by_key(|(_, item)| item.order).map(|(entity, _)| entity);
    }
}

fn navigate(
    intent: Res<PlayerIntent>,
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

/// Fingers press through [`PlayerIntent::tap`], hit-testing the items
/// directly, as picking can miss a quick tap from a new touch pointer.
fn press_by_tap(
    intent: Res<PlayerIntent>,
    window: Single<&Window, With<PrimaryWindow>>,
    items: Query<(Entity, &ComputedNode, &UiGlobalTransform), With<MenuItem>>,
    mut focus: ResMut<MenuFocus>,
    mut pressed: MessageWriter<MenuPressed>,
) {
    let Some(tap) = intent.tap else { return };
    // Layout is in physical pixels; taps are logical.
    let point = tap * window.scale_factor();
    if let Some((item, ..)) =
        items.iter().find(|(_, node, transform)| node.contains_point(**transform, point))
    {
        focus.0 = Some(item);
        pressed.write(MenuPressed { item, step: 1 });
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
    items: Query<(), With<MenuItem>>,
    mut focus: ResMut<MenuFocus>,
    mut pressed: MessageWriter<MenuPressed>,
) {
    let item = click.event_target();
    if click.pointer.id.is_touch() || !items.contains(item) {
        return;
    }
    focus.0 = Some(item);
    pressed.write(MenuPressed { item, step: 1 });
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

    fn press(app: &mut App, edit: impl FnOnce(&mut PlayerIntent)) -> Vec<MenuPressed> {
        edit(&mut app.world_mut().resource_mut::<PlayerIntent>());
        app.update();
        *app.world_mut().resource_mut::<PlayerIntent>() = PlayerIntent::default();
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
