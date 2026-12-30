//! Pause overlay: shown while [`RunPhase::Paused`]. A small card with the
//! word "Paused", a Resume button, a button to trade an open objective for
//! another where a boss's fall has left a swap ([`PauseScreen::Swap`] asks
//! which; the pick sends [`Command::SwapObjective`] and resumes, #708), a
//! Settings button (the settings open over
//! the frozen run, [`PauseScreen::Settings`], and lead back here) and a
//! Leave run button. Esc resumes, and
//! a tap off the card too, which is the app's job; Enter and a tap on the
//! card press its buttons, so the app is told where the card is
//! ([`PauseCard`]). Resume sends [`Command::Resume`]. Leave run asks once
//! more ("Press again to leave") and on a second press within a few
//! seconds sends [`Command::LeaveRun`]: the run ends as a fall (or a win, once
//! the realm is cleared), on its end screen, so a stray tap never loses it.

use bevy::ecs::schedule::SystemCondition;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{
    CommandQueue, GameState, HeroState, Language, MenuInput, PauseCard, PauseScreen, RunPhase, RunStats,
    SpriteLibrary,
};
use emberbound_domain::command::Command;
use emberbound_domain::lexicon::Key;
use emberbound_domain::objective::{self, ObjectiveState};
use emberbound_pixelart::UiIcon;

use crate::menu::{BUTTON_RADIUS, MenuItem, MenuPressed};
use crate::theme::{self, font};
use crate::tutorial::IntroCard;
use crate::widgets::{DeviceText, label, say, say_with, set_text, text_shadow, ui_icon};

/// How long Leave run waits for its second press, in seconds.
const CONFIRM_SECONDS: f32 = 3.0;
/// How wide the cards' buttons are, and one with an objective on it.
const BUTTON_WIDTH: f32 = 340.0;
const SWAP_WIDTH: f32 = 560.0;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnExit(RunPhase::Paused), |mut card: ResMut<PauseCard>| card.0 = None)
        .add_systems(OnEnter(RunPhase::Paused), spawn_overlay)
        .add_systems(OnExit(GameState::InRun), |mut card: ResMut<PauseCard>| card.0 = None)
        .add_systems(OnExit(RunPhase::Paused), back_to_card)
        .add_systems(OnExit(GameState::InRun), back_to_card)
        .add_systems(
            Update,
            (
                (despawn_card, spawn_overlay, spawn_swaps).chain().run_if(
                    resource_exists_and_changed::<PauseScreen>
                        .or_eager(resource_exists_and_changed::<Language>),
                ),
                resume,
                open_settings,
                open_swaps,
                pick_swap,
                close_swaps,
                leave,
                disarm,
                place_card,
            )
                .chain()
                .run_if(in_state(RunPhase::Paused)),
        );
}

/// The next pause opens on the card.
fn back_to_card(mut screen: ResMut<PauseScreen>) {
    screen.set_if_neq(PauseScreen::Card);
}

/// The pause overlay: a veil with the card on it.
#[derive(Component)]
struct Overlay;

/// The button to the settings.
#[derive(Component)]
struct SettingsButton;

/// The button to the objectives that can be traded.
#[derive(Component)]
struct SwapButton;

/// One of them: its place in the run's list.
#[derive(Component)]
struct SwapPick(usize);

/// The button from them back to the card.
#[derive(Component)]
struct SwapBack;

/// The button back into the fight.
#[derive(Component)]
struct ResumeButton;

/// The button out of the run, and the time left for its second press while
/// it waits for one.
#[derive(Component, Default)]
struct LeaveButton {
    armed: Option<Timer>,
}

/// The Leave run button's caption.
#[derive(Component)]
struct LeaveCaption;

/// The card holding the buttons.
#[derive(Component)]
struct Card;

/// Clears the card away for another screen, or for a fresh one in the
/// language just picked there.
fn despawn_card(mut commands: Commands, overlays: Query<Entity, With<Overlay>>) {
    for overlay in &overlays {
        commands.entity(overlay).despawn();
    }
}

/// Whether some objective may be traded for another now.
fn can_swap(stats: &RunStats) -> bool {
    stats.objective_swaps > 0 && stats.objectives.0.iter().any(ObjectiveState::is_open)
}

/// The veil the pause's cards lie on.
fn veil() -> impl Bundle {
    (
        Overlay,
        // The phase exit removes it; the run-scoped tag is a safety net.
        DespawnOnExit(RunPhase::Paused),
        DespawnOnExit(GameState::InRun),
        GlobalZIndex(theme::z::BOONS),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::NIGHT.with_alpha(0.72)),
    )
}

/// A card on the veil, a column of what it holds.
fn card() -> impl Bundle {
    (
        Card,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(16),
            padding: UiRect::axes(px(40), px(28)),
            border: px(2).all(),
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
        BackgroundColor(theme::PANEL.with_alpha(0.94)),
        BorderColor::all(theme::PANEL_BORDER),
    )
}

/// A button of the cards, `width` wide.
fn button(order: u32, width: f32) -> impl Bundle {
    (
        MenuItem { order, adjustable: false },
        Node {
            width: px(width),
            padding: UiRect::axes(px(20), px(12)),
            border: px(3).all(),
            border_radius: BorderRadius::all(px(BUTTON_RADIUS)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(12),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
    )
}

/// The open objectives, to pick the one that goes.
fn spawn_swaps(
    mut commands: Commands,
    language: Res<Language>,
    library: Res<SpriteLibrary>,
    screen: Res<PauseScreen>,
    stats: Res<RunStats>,
) {
    if *screen != PauseScreen::Swap {
        return;
    }
    let lang = language.0;
    commands.spawn(veil()).with_children(|veil| {
        veil.spawn(card()).with_children(|card| {
            card.spawn(label(say(lang, Key::SwapPick), font::TITLE, theme::EMBER));
            for (index, state) in stats.objectives.0.iter().enumerate().filter(|(_, state)| state.is_open()) {
                card.spawn((SwapPick(index), button(index as u32, SWAP_WIDTH))).with_child(label(
                    objective::line(lang, state),
                    font::BODY,
                    theme::PARCHMENT,
                ));
            }
            card.spawn((SwapBack, button(stats.objectives.0.len() as u32, BUTTON_WIDTH))).with_children(
                |button| {
                    button.spawn(ui_icon(&library, UiIcon::Back, 2.0, theme::MUTED));
                    button.spawn(label(say(lang, Key::Back), font::BODY, theme::PARCHMENT));
                },
            );
        });
    });
}

fn spawn_overlay(
    mut commands: Commands,
    language: Res<Language>,
    library: Res<SpriteLibrary>,
    intro: Query<(), With<IntroCard>>,
    screen: Res<PauseScreen>,
    stats: Res<RunStats>,
    hero: Res<HeroState>,
) {
    if *screen != PauseScreen::Card {
        return;
    }
    // The tutorial's opening card freezes the fight and speaks for itself.
    if !intro.is_empty() {
        return;
    }
    let lang = language.0;
    commands.spawn(veil()).with_children(|veil| {
        veil.spawn(card()).with_children(|card| {
            card.spawn((
                label(say(lang, Key::Paused), font::HEADLINE, theme::EMBER),
                TextShadow { color: theme::FLAME.with_alpha(0.7), ..text_shadow(font::HEADLINE) },
            ));
            if hero.trial > 0 {
                let trial = say_with(lang, Key::TrialLevel, &[&hero.trial]);
                card.spawn(label(trial, font::BODY, theme::EMBER));
            }
            card.spawn((ResumeButton, button(0, BUTTON_WIDTH))).with_children(|button| {
                button.spawn(ui_icon(&library, UiIcon::Play, 2.0, theme::EMBER));
                button.spawn(label(say(lang, Key::Resume), font::TITLE, theme::EMBER));
            });
            if can_swap(&stats) {
                card.spawn((SwapButton, button(1, BUTTON_WIDTH))).with_children(|button| {
                    button.spawn(ui_icon(&library, UiIcon::Reroll, 2.0, theme::PARCHMENT));
                    button.spawn(label(say(lang, Key::SwapObjective), font::BODY, theme::PARCHMENT));
                });
            }
            card.spawn((SettingsButton, button(2, BUTTON_WIDTH))).with_children(|button| {
                button.spawn(ui_icon(&library, UiIcon::Settings, 2.0, theme::PARCHMENT));
                button.spawn(label(say(lang, Key::SettingsTitle), font::BODY, theme::PARCHMENT));
            });
            card.spawn((LeaveButton::default(), button(3, BUTTON_WIDTH))).with_children(|button| {
                button.spawn(ui_icon(&library, UiIcon::Back, 2.0, theme::MUTED));
                button.spawn((LeaveCaption, label(say(lang, Key::LeaveRun), font::BODY, theme::PARCHMENT)));
            });
            card.spawn((
                label("", font::SMALL, theme::MUTED),
                DeviceText { keyboard: Key::ResumeKeys, touch: None },
            ));
        });
    });
}

/// A press of Resume resumes, unless a resume already waits.
fn resume(
    mut pressed: MessageReader<MenuPressed>,
    buttons: Query<(), With<ResumeButton>>,
    mut queue: ResMut<CommandQueue>,
) {
    if pressed.read().any(|press| buttons.contains(press.item)) && !queue.has_waiting(&Command::Resume) {
        queue.push_back(Command::Resume);
    }
}

/// A press of Settings shows them over the frozen run.
fn open_settings(
    mut pressed: MessageReader<MenuPressed>,
    buttons: Query<(), With<SettingsButton>>,
    mut screen: ResMut<PauseScreen>,
) {
    if pressed.read().any(|press| buttons.contains(press.item)) {
        *screen = PauseScreen::Settings;
    }
}

/// A press of Swap an objective asks which.
fn open_swaps(
    mut pressed: MessageReader<MenuPressed>,
    buttons: Query<(), With<SwapButton>>,
    mut screen: ResMut<PauseScreen>,
) {
    if pressed.read().any(|press| buttons.contains(press.item)) {
        *screen = PauseScreen::Swap;
    }
}

/// The one picked goes, and the fight goes on.
fn pick_swap(
    mut pressed: MessageReader<MenuPressed>,
    picks: Query<&SwapPick>,
    mut queue: ResMut<CommandQueue>,
) {
    let Some(&SwapPick(index)) = pressed.read().find_map(|press| picks.get(press.item).ok()) else { return };
    if !queue.has_waiting(&Command::Resume) {
        queue.push_back(Command::SwapObjective { index });
        queue.push_back(Command::Resume);
    }
}

/// Back, by its button or a key, leads to the card again.
fn close_swaps(
    mut pressed: MessageReader<MenuPressed>,
    input: Res<MenuInput>,
    buttons: Query<(), With<SwapBack>>,
    mut screen: ResMut<PauseScreen>,
) {
    let asked = pressed.read().any(|press| buttons.contains(press.item)) || input.back || input.pause;
    if *screen == PauseScreen::Swap && asked {
        *screen = PauseScreen::Card;
    }
}

/// The first press of Leave run asks again; a second while it asks leaves.
fn leave(
    mut pressed: MessageReader<MenuPressed>,
    mut buttons: Query<(Entity, &mut LeaveButton)>,
    mut captions: Query<(&mut Text, &mut TextColor), With<LeaveCaption>>,
    language: Res<Language>,
    mut queue: ResMut<CommandQueue>,
) {
    let Ok((entity, mut button)) = buttons.single_mut() else { return };
    if !pressed.read().any(|press| press.item == entity) {
        return;
    }
    if button.armed.is_some() {
        if !queue.has_waiting(&Command::LeaveRun) {
            queue.push_back(Command::LeaveRun);
        }
        return;
    }
    button.armed = Some(Timer::from_seconds(CONFIRM_SECONDS, TimerMode::Once));
    for (mut text, mut color) in &mut captions {
        set_text(&mut text, say(language.0, Key::LeaveConfirm));
        color.0 = theme::HEALTH;
    }
}

/// Leave run stops asking after a few seconds without a second press.
fn disarm(
    time: Res<Time>,
    mut buttons: Query<&mut LeaveButton>,
    mut captions: Query<(&mut Text, &mut TextColor), With<LeaveCaption>>,
    language: Res<Language>,
) {
    for mut button in &mut buttons {
        let Some(timer) = button.armed.as_mut() else { continue };
        if timer.tick(time.delta()).is_finished() {
            button.armed = None;
            for (mut text, mut color) in &mut captions {
                set_text(&mut text, say(language.0, Key::LeaveRun));
                color.0 = theme::PARCHMENT;
            }
        }
    }
}

/// Tells the app where the card is, in logical pixels, so a tap on it is
/// left to its buttons.
fn place_card(
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    cards: Query<(&ComputedNode, &UiGlobalTransform), With<Card>>,
    mut shown: ResMut<PauseCard>,
) {
    let scale = window.map_or(1.0, |window| window.scale_factor());
    let rect = cards
        .iter()
        .find(|(node, _)| node.size() != Vec2::ZERO)
        .map(|(node, transform)| Rect::from_center_size(transform.translation / scale, node.size() / scale));
    if shown.0 != rect {
        shown.0 = rect;
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, CorePlugin))
            .add_message::<MenuPressed>()
            .add_plugins(plugin);
        app.insert_state(GameState::InRun);
        app.update();
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(RunPhase::Paused);
        app.update();
        app
    }

    fn press_leave(app: &mut App) {
        let mut buttons = app.world_mut().query_filtered::<Entity, With<LeaveButton>>();
        let item = buttons.single(app.world()).expect("the pause card has Leave run");
        app.world_mut().write_message(MenuPressed { item, step: 1 });
        app.update();
    }

    fn leaving(app: &App) -> bool {
        app.world().resource::<CommandQueue>().has_waiting(&Command::LeaveRun)
    }

    fn count<C: Component>(app: &mut App) -> usize {
        app.world_mut().query_filtered::<(), With<C>>().iter(app.world()).count()
    }

    #[test]
    fn settings_take_the_cards_place_and_give_it_back_over_the_same_run() {
        let mut app = app();
        let witness = app.world_mut().spawn(DespawnOnExit(GameState::InRun)).id();
        let mut buttons = app.world_mut().query_filtered::<Entity, With<SettingsButton>>();
        let item = buttons.single(app.world()).expect("the pause card has Settings");
        app.world_mut().write_message(MenuPressed { item, step: 1 });
        app.update();
        app.update();
        assert_eq!(*app.world().resource::<PauseScreen>(), PauseScreen::Settings);
        assert_eq!(count::<Overlay>(&mut app), 0, "the card's buttons are out of the way");
        assert_eq!(app.world().resource::<PauseCard>().0, None);

        *app.world_mut().resource_mut::<PauseScreen>() = PauseScreen::Card;
        app.update();
        assert_eq!(count::<Overlay>(&mut app), 1, "one card again");
        assert!(app.world().get_entity(witness).is_ok(), "the run never ended");
        assert_eq!(*app.world().resource::<State<RunPhase>>().get(), RunPhase::Paused);
    }

    fn press<C: Component>(app: &mut App) {
        let mut buttons = app.world_mut().query_filtered::<Entity, With<C>>();
        let item = buttons.iter(app.world()).next().expect("the button is there");
        app.world_mut().write_message(MenuPressed { item, step: 1 });
        app.update();
        app.update();
    }

    #[test]
    fn an_open_objective_can_be_traded_once_a_boss_left_a_swap() {
        use emberbound_domain::objective::{Objective, RunObjectives};
        let mut app = app();
        assert_eq!(count::<SwapButton>(&mut app), 0, "nothing to trade");
        let open = ObjectiveState::new(Objective::Keen { count: 5 });
        let mut stats = app.world_mut().resource_mut::<RunStats>();
        (stats.objectives, stats.objective_swaps) = (RunObjectives(vec![open, open]), 1);
        app.world_mut().resource_mut::<PauseScreen>().set_changed();
        app.update();

        press::<SwapButton>(&mut app);
        assert_eq!(*app.world().resource::<PauseScreen>(), PauseScreen::Swap);
        assert_eq!((count::<Overlay>(&mut app), count::<SwapPick>(&mut app)), (1, 2));
        press::<SwapBack>(&mut app);
        assert_eq!((count::<SwapButton>(&mut app), count::<SwapPick>(&mut app)), (1, 0));

        press::<SwapButton>(&mut app);
        press::<SwapPick>(&mut app);
        let queue = app.world().resource::<CommandQueue>();
        assert!(
            queue.has_waiting(&Command::SwapObjective { index: 0 }) && queue.has_waiting(&Command::Resume)
        );
    }

    #[test]
    fn the_next_pause_opens_on_the_card() {
        let mut app = app();
        *app.world_mut().resource_mut::<PauseScreen>() = PauseScreen::Settings;
        app.update();
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(RunPhase::Fighting);
        app.update();
        assert_eq!(*app.world().resource::<PauseScreen>(), PauseScreen::Card);
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(RunPhase::Paused);
        app.update();
        assert_eq!(count::<Overlay>(&mut app), 1);
    }

    #[test]
    fn leave_run_asks_again_before_it_leaves() {
        let mut app = app();
        press_leave(&mut app);
        assert!(!leaving(&app), "one press only asks");
        press_leave(&mut app);
        assert!(leaving(&app), "the second press leaves");
    }
}
