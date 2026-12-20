//! The main menu, over the Hearth: the logotype, Tamrin silhouetted against
//! the fire with Kivo asleep beside it, the wallet, and Play / Forge /
//! Equipment / Records / Settings. Tapping or clicking the fire puffs
//! sparks. Play opens the hero screen, where the run's loadout is picked and
//! the run begins; Forge opens the Forge (`crate::forge`), Equipment the gear
//! worn into every run (`crate::equipment`), Records the lifetime totals
//! (`crate::records`).

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{
    ChangeScreen, DailyRun, GameState, Language, MenuInput, PlayerProfile, SpriteId, SpriteLibrary,
    StartDaily, hero_cycle,
};
use emberbound_domain::lexicon::{Key, text};
use emberbound_domain::roster::WeaponId;

use crate::hearth::{HearthBackdrop, HearthFire, backdrop};
use crate::menu::{MenuItem, MenuPressed, primary_button, tap_hits_item};
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, centered_label, label, say, say_with, sprite_image, text_shadow, tinted_sprite_image,
};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::MainMenu), spawn_menu)
        .add_systems(Update, (choose, puff_sparks, breathe).run_if(in_state(GameState::MainMenu)))
        .add_observer(puff_sparks_on_click);
}

/// Sparks puffed by a tap on the fire.
const TAP_SPARKS: usize = 10;

/// What a main-menu button does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    Play,
    Forge,
    Equipment,
    Records,
    Settings,
    Daily,
    Shop,
}

/// Kivo, asleep by the fire.
#[derive(Component)]
struct Kivo;

fn spawn_menu(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    daily: Res<DailyRun>,
    language: Res<Language>,
) {
    let lang = language.0;
    commands.spawn((
        DespawnOnExit(GameState::MainMenu),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(theme::NIGHT),
        children![
            backdrop(&fire, 0.0),
            campfire_cast(&library, profile.selected.weapon),
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: px(36),
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(10),
                    ..default()
                },
                Pickable::IGNORE,
                children![
                    (
                        label(say(lang, Key::GameName), font::LOGO, theme::EMBER),
                        TextShadow { color: theme::FLAME, ..text_shadow(font::LOGO) }
                    ),
                    centered_label(
                        say_with(
                            lang,
                            Key::Tagline,
                            &[
                                &text(lang, Key::HeroName),
                                &text(lang, Key::HeroOrder),
                                &text(lang, Key::CompanionName)
                            ],
                        ),
                        font::SMALL,
                        theme::MUTED,
                    ),
                ],
            ),
            (
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(6),
                    // The five buttons (about 113 + 4 x 47 design pixels,
                    // with four 10 pixel gaps) end above Tamrin's
                    // silhouette, which rises about 160 of the 720 from the
                    // bottom, and start below the title.
                    top: percent(29),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    ..default()
                },
                children![
                    (Choice::Play, primary_button(0, say(lang, Key::MenuPlay), 300.0)),
                    (Choice::Forge, secondary_button(1, say(lang, Key::MenuForge))),
                    (Choice::Equipment, secondary_button(2, say(lang, Key::MenuEquipment))),
                    (Choice::Records, secondary_button(3, say(lang, Key::MenuRecords))),
                    (Choice::Settings, secondary_button(4, say(lang, Key::MenuSettings))),
                ],
            ),
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: px(20),
                    right: px(24),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    row_gap: px(10),
                    ..default()
                },
                children![
                    (
                        label(say_with(lang, Key::GoldAmount, &[&profile.gold]), font::TITLE, theme::XP),
                        text_shadow(font::TITLE),
                    ),
                    // Today's daily challenge, and the days in a row played.
                    (
                        Choice::Daily,
                        daily_button(5, say(lang, Key::MenuDaily), streak_line(&profile, daily.today, lang))
                    ),
                    // Looks for Scales, and how many are held.
                    (
                        Choice::Shop,
                        daily_button(
                            6,
                            say(lang, Key::MenuShop),
                            say_with(lang, Key::ScalesAmount, &[&profile.scales])
                        )
                    ),
                ],
            ),
            (
                Node { position_type: PositionType::Absolute, bottom: px(14), left: px(20), ..default() },
                children![(
                    label("", font::SMALL, theme::MUTED),
                    DeviceText { keyboard: Key::MenuKeys, touch: None },
                )],
            ),
        ],
    ));
}

/// A button under Play: a slimmer [`crate::menu::button`], so five fit
/// above Tamrin.
fn secondary_button(order: u32, caption: String) -> impl Bundle {
    (
        MenuItem { order, adjustable: false },
        Node {
            width: px(300),
            padding: UiRect::axes(px(16), px(6)),
            border: px(3).all(),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![label(caption, font::BODY, theme::PARCHMENT)],
    )
}

/// The days in a row a daily was played, as of today, or nothing before
/// the first.
fn streak_line(profile: &PlayerProfile, today: u32, lang: emberbound_domain::lexicon::Lang) -> String {
    match profile.daily.streak_on(today) {
        0 => String::new(),
        streak => say_with(lang, Key::DailyStreak, &[&streak]),
    }
}

/// The Daily challenge button: a slimmer button with the streak under it.
fn daily_button(order: u32, caption: String, streak: String) -> impl Bundle {
    (
        MenuItem { order, adjustable: false },
        Node {
            width: px(220),
            padding: UiRect::axes(px(14), px(6)),
            border: px(3).all(),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::EMBER),
        children![label(caption, font::BODY, theme::EMBER), label(streak, font::SMALL, theme::MUTED)],
    )
}

/// Tamrin's silhouette on one side of the fire and Kivo curled up on the
/// other.
fn campfire_cast(library: &SpriteLibrary, weapon: WeaponId) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            bottom: percent(1),
            width: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::FlexEnd,
            ..default()
        },
        Pickable::IGNORE,
        children![
            // Backlit by the fire: only her outline shows.
            tinted_sprite_image(library, hero_cycle(weapon, false), 9.0, 4.0, theme::NIGHT),
            (Node { width: percent(16), ..default() },),
            (Kivo, sprite_image(library, SpriteId::CompanionHatchling, 6.0, 0.5)),
        ],
    )
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    choices: Query<&Choice>,
    mut screens: MessageWriter<ChangeScreen>,
    mut daily: MessageWriter<StartDaily>,
) {
    for press in pressed.read() {
        match choices.get(press.item) {
            Ok(Choice::Play) => {
                screens.write(ChangeScreen(GameState::Heroes));
            }
            Ok(Choice::Forge) => {
                screens.write(ChangeScreen(GameState::Forge));
            }
            Ok(Choice::Equipment) => {
                screens.write(ChangeScreen(GameState::Equipment));
            }
            Ok(Choice::Records) => {
                screens.write(ChangeScreen(GameState::Records));
            }
            Ok(Choice::Settings) => {
                screens.write(ChangeScreen(GameState::Settings));
            }
            Ok(Choice::Daily) => {
                daily.write(StartDaily);
            }
            Ok(Choice::Shop) => {
                screens.write(ChangeScreen(GameState::Shop));
            }
            Err(_) => {}
        }
    }
}

/// A tap that misses the buttons pokes the fire.
fn puff_sparks(
    intent: Res<MenuInput>,
    window: Single<&Window, With<PrimaryWindow>>,
    items: Query<(Entity, &ComputedNode, &UiGlobalTransform), With<MenuItem>>,
    mut fire: ResMut<HearthFire>,
) {
    if let Some(tap) = intent.tap
        && !tap_hits_item(tap, &window, &items)
    {
        fire.burst(TAP_SPARKS);
    }
}

/// So does a click on the fire.
fn puff_sparks_on_click(
    click: On<PointerClick>,
    backdrops: Query<(), With<HearthBackdrop>>,
    fire: Option<ResMut<HearthFire>>,
) {
    if !click.pointer.id.is_touch()
        && backdrops.contains(click.event_target())
        && let Some(mut fire) = fire
    {
        fire.burst(TAP_SPARKS);
    }
}

/// Kivo breathes slowly in its sleep.
fn breathe(time: Res<Time>, mut kivo: Query<&mut UiTransform, With<Kivo>>) {
    let t = time.elapsed_secs();
    for mut transform in &mut kivo {
        transform.scale = Vec2::new(1.0, 1.0 + 0.04 * (t * 1.6).sin());
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    /// The main menu with its menu controls, on a window.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_plugins((crate::menu::plugin, crate::hearth::plugin, plugin));
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        app.update();
        app
    }

    /// One frame of `edit`ed input, then a quiet one, and the screens asked for.
    fn input(app: &mut App, edit: impl FnOnce(&mut MenuInput)) -> Vec<ChangeScreen> {
        edit(&mut app.world_mut().resource_mut::<MenuInput>());
        app.update();
        *app.world_mut().resource_mut::<MenuInput>() = MenuInput::default();
        app.update();
        app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
    }

    #[test]
    fn the_menu_reads_play_forge_equipment_records_settings_and_opens_with_enter() {
        let mut app = app();
        let mut choices = app.world_mut().query::<(&Choice, &MenuItem)>();
        let mut order: Vec<_> =
            choices.iter(app.world()).map(|(choice, item)| (item.order, *choice)).collect();
        order.sort_by_key(|(order, _)| *order);
        assert_eq!(
            order.into_iter().map(|(_, choice)| choice).collect::<Vec<_>>(),
            [
                Choice::Play,
                Choice::Forge,
                Choice::Equipment,
                Choice::Records,
                Choice::Settings,
                Choice::Daily,
                Choice::Shop,
            ]
        );

        assert!(input(&mut app, |intent| intent.navigate.y = -1).is_empty(), "down moves the focus");
        assert_eq!(input(&mut app, |intent| intent.confirm = true), [ChangeScreen(GameState::Forge)]);
        assert!(input(&mut app, |intent| intent.navigate.y = -1).is_empty());
        assert_eq!(input(&mut app, |intent| intent.confirm = true), [ChangeScreen(GameState::Equipment)]);
        assert!(input(&mut app, |intent| intent.navigate.y = -1).is_empty());
        assert_eq!(input(&mut app, |intent| intent.confirm = true), [ChangeScreen(GameState::Records)]);
    }
}
