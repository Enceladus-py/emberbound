//! The main menu, over the Hearth: the logotype, Tamrin silhouetted against
//! the fire with Kivo asleep beside it, the wallet, and Play / Heroes /
//! Settings.
//! Tapping or clicking the fire puffs sparks; Play throws fuel on it and Kivo
//! wakes before the run begins.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{ChangeScreen, GameState, Language, MenuInput, PlayerProfile, SpriteId, SpriteLibrary};
use emberbound_domain::lexicon::{Key, text};

use crate::hearth::{HearthBackdrop, HearthFire, backdrop};
use crate::menu::{MenuItem, MenuPressed, button, primary_button, tap_hits_item};
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, centered_label, label, say, say_with, sprite_image, text_shadow, tinted_sprite_image,
};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::MainMenu), spawn_menu)
        .add_systems(Update, (choose, puff_sparks, breathe, depart).run_if(in_state(GameState::MainMenu)))
        .add_observer(puff_sparks_on_click);
}

/// Seconds between pressing Play and the run starting: the fire flares and
/// Kivo wakes.
const DEPARTURE_SECONDS: f32 = 0.45;
/// Sparks puffed by a tap on the fire, and by Play.
const TAP_SPARKS: usize = 10;
const PLAY_SPARKS: usize = 30;

/// What a main-menu button does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    Play,
    Heroes,
    Settings,
}

/// Kivo, asleep by the fire until the player sets off.
#[derive(Component)]
struct Kivo;

/// Set once Play is pressed; the run starts when it runs out.
#[derive(Component)]
struct Departure(Timer);

fn spawn_menu(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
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
            campfire_cast(&library),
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
                    top: percent(40),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(16),
                    ..default()
                },
                children![
                    (Choice::Play, primary_button(0, say(lang, Key::MenuPlay), 300.0)),
                    (Choice::Heroes, button(1, say(lang, Key::MenuHeroes), font::TITLE, 300.0)),
                    (Choice::Settings, button(2, say(lang, Key::MenuSettings), font::TITLE, 300.0)),
                ],
            ),
            (
                Node { position_type: PositionType::Absolute, top: px(20), right: px(24), ..default() },
                children![(
                    label(say_with(lang, Key::GoldAmount, &[&profile.gold]), font::TITLE, theme::XP),
                    text_shadow(font::TITLE),
                )],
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

/// Tamrin's silhouette on one side of the fire and Kivo curled up on the
/// other.
fn campfire_cast(library: &SpriteLibrary) -> impl Bundle {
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
            tinted_sprite_image(library, SpriteId::HeroIdle, 9.0, 4.0, theme::NIGHT),
            (Node { width: percent(16), ..default() },),
            (Kivo, sprite_image(library, SpriteId::CompanionHatchling, 6.0, 0.5)),
        ],
    )
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    choices: Query<&Choice>,
    departing: Query<(), With<Departure>>,
    mut commands: Commands,
    mut fire: ResMut<HearthFire>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    for press in pressed.read() {
        if !departing.is_empty() {
            return;
        }
        match choices.get(press.item) {
            Ok(Choice::Play) => {
                fire.flare();
                fire.burst(PLAY_SPARKS);
                commands.spawn((
                    DespawnOnExit(GameState::MainMenu),
                    Departure(Timer::from_seconds(DEPARTURE_SECONDS, TimerMode::Once)),
                ));
            }
            Ok(Choice::Heroes) => {
                screens.write(ChangeScreen(GameState::Heroes));
            }
            Ok(Choice::Settings) => {
                screens.write(ChangeScreen(GameState::Settings));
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

/// Kivo breathes slowly in its sleep, and hops up when the player sets off.
fn breathe(time: Res<Time>, departing: Query<&Departure>, mut kivo: Query<&mut UiTransform, With<Kivo>>) {
    let t = time.elapsed_secs();
    let (scale, lift) = match departing.single() {
        Ok(departure) => {
            let awake = departure.0.fraction();
            (Vec2::splat(1.0 + 0.2 * awake), -24.0 * (awake * std::f32::consts::PI).sin())
        }
        Err(_) => (Vec2::new(1.0, 1.0 + 0.04 * (t * 1.6).sin()), 0.0),
    };
    for mut transform in &mut kivo {
        transform.scale = scale;
        transform.translation = Val2::px(0.0, lift);
    }
}

fn depart(time: Res<Time>, mut departing: Query<&mut Departure>, mut screens: MessageWriter<ChangeScreen>) {
    if let Ok(mut departure) = departing.single_mut()
        && departure.0.tick(time.delta()).just_finished()
    {
        screens.write(ChangeScreen(GameState::InRun));
    }
}
