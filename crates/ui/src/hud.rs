//! In-run HUD, on soft rounded scrims instead of framed panels, kept clear
//! of a phone's corners and notch: hero vitals (the portrait and ember
//! health bar of [`vitals`] with the dragon companion's [`badge`] under the
//! portrait, the ember trail of experience of [`xp`] and the signature
//! move's round cooldown icon of [`cooldown`]) with the boons taken beneath
//! them (top-left), run facts with the objectives and the minimap under
//! them (top-right), the dragon lure / boss bar of [`boss`] (top-centre)
//! with the kill [`combo`] under it, [`pointers`] at the screen's edge
//! towards bosses and the objectives' places out of sight, a fading controls hint
//! (bottom-centre; hidden while the first-run tutorial teaches the
//! controls) and the low-health vignette.
//!
//! Settings' HUD size (#66) scales the two side columns from their corners
//! ([`size`]).
//!
//! On Low graphics quality (#70) the HUD keeps still: the vignette is one
//! steady ring, the signature dial neither pops nor glows, the portrait does
//! not flinch sideways, no embers drift along the experience trail and the
//! edge pointers and the dragon badge's rim do not pulse, nor does its
//! charge ring flash as the dragon breathes.

mod badge;
mod belt;
mod boss;
mod combo;
mod cooldown;
pub(crate) mod pointers;
mod size;
mod vitals;
mod xp;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{
    CommandQueue, GameState, Health, HeroState, Language, PauseButton, Player, PlayerProfile, RunPhase,
    RunSetup, RunStats, Tuning,
};
use emberbound_domain::command::Command;
use emberbound_domain::lexicon::Key;
use emberbound_pixelart::UiIcon;

use crate::boon_strip::BoonStrip;
use crate::map::minimap::MinimapSlot;
use crate::objectives::ObjectivesSlot;
use crate::theme::{self, font};
use crate::tutorial::TutorialRun;
use crate::widgets::{
    clock, device_label, hint_backing, label, say_with, scrim, set_text, text_shadow, ui_icon,
};

/// Seconds of run time after which the controls hint starts to fade.
const HINT_VISIBLE_SECONDS: f32 = 12.0;
const HINT_FADE_SECONDS: f32 = 1.5;
/// Health fraction below which the screen edge pulses red.
const LOW_HEALTH: f32 = 0.3;
/// Width of the right-hand column: the run facts panel and the objectives
/// under it, whose lines wrap to fit.
pub(crate) const HUD_PANEL_WIDTH: f32 = 280.0;
/// Width of the vitals panel and the boons beneath it: room for the
/// portrait beside the ember bar.
const VITALS_WIDTH: f32 = 320.0;

pub(crate) fn plugin(app: &mut App) {
    app.add_plugins((
        vitals::plugin,
        xp::plugin,
        cooldown::plugin,
        boss::plugin,
        belt::plugin,
        badge::plugin,
        combo::plugin,
        pointers::plugin,
        size::plugin,
    ))
    .add_systems(OnEnter(GameState::InRun), spawn_hud.in_set(RunSetup::Spawn))
    .add_systems(
        Update,
        (update_vitals, update_run_facts, name_trial, fade_hint, pulse_vignette)
            .run_if(in_state(GameState::InRun)),
    )
    .add_systems(Update, place_pause_button)
    .add_observer(pause_by_click);
}

#[derive(Component)]
struct LevelText;
#[derive(Component)]
struct TimeText;
#[derive(Component)]
struct KillsText;
#[derive(Component)]
struct DragonsText;
#[derive(Component)]
struct TrialText;
#[derive(Component)]
struct HintText;
/// Border ring of the low-health vignette; `strength` scales its opacity.
/// The `soft` outer ring is left out on Low graphics quality.
#[derive(Component)]
struct Vignette {
    strength: f32,
    soft: bool,
}

fn spawn_hud(
    mut commands: Commands,
    hero: Res<HeroState>,
    tuning: Res<emberbound_core::Tuning>,
    library: Res<emberbound_core::SpriteLibrary>,
) {
    let growth = &tuning.companions.growth;
    commands.spawn((
        DespawnOnExit(GameState::InRun),
        GlobalZIndex(theme::z::HUD),
        Pickable::IGNORE,
        size::HudRoot,
        crate::notch::Edge::Both(32.0),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            // Clear of a phone's rounded corners and its notch or camera
            // cut-out, whichever side it is held.
            padding: UiRect::axes(px(32), px(16)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::FlexStart,
            column_gap: px(12),
            ..default()
        },
        children![
            // The two side columns keep their width and the boss bars
            // between them give way, so on a narrow screen nothing is
            // pushed past its edges.
            (
                pointers::KeepClear,
                Node { flex_shrink: 0.0, ..column(8.0) },
                children![vitals(&hero, growth, &library), (BoonStrip, boon_strip_node(VITALS_WIDTH))]
            ),
            (pointers::KeepClear, boss::dragon_bars(&library)),
            (
                pointers::KeepClear,
                Node {
                    width: px(HUD_PANEL_WIDTH),
                    flex_shrink: 0.0,
                    align_items: AlignItems::FlexEnd,
                    ..column(8.0)
                },
                children![
                    // The pause button in the top-right corner, the clock
                    // beside it.
                    (
                        Node { align_items: AlignItems::FlexStart, ..row(8.0) },
                        children![run_facts(&library), pause_button(&library)],
                    ),
                    (ObjectivesSlot, Node::default()),
                    (MinimapSlot, Node::default())
                ]
            ),
            combo::combo(),
            pointers::pointers(),
            hint(),
            vignette(18.0, 0.5, false),
            vignette(42.0, 0.22, true)
        ],
    ));
}

fn row(gap: f32) -> Node {
    Node { align_items: AlignItems::Center, column_gap: px(gap), ..default() }
}

fn column(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(gap), ..default() }
}

/// The row the [`BoonStrip`] fills, wrapping under the vitals panel.
fn boon_strip_node(width: f32) -> Node {
    Node { width: px(width), flex_wrap: FlexWrap::Wrap, column_gap: px(4), row_gap: px(4), ..default() }
}

/// The portrait beside the ember bar and the signature move's round
/// cooldown icon, with the ember trail of experience and the level under
/// the bar.
fn vitals(
    hero: &HeroState,
    growth: &emberbound_domain::companion::Growth,
    library: &emberbound_core::SpriteLibrary,
) -> impl Bundle + use<> {
    (
        scrim(Node { padding: px(8).all(), align_items: AlignItems::FlexStart, ..row(10.0) }),
        children![
            (
                Node { align_items: AlignItems::Center, ..column(6.0) },
                children![vitals::portrait(library, hero.hero), badge::badge(library, hero, growth)],
            ),
            (
                column(8.0),
                children![
                    (row(8.0), children![vitals::ember_bar(), cooldown::dial(library)]),
                    (
                        row(8.0),
                        children![
                            xp::xp_trail(px(vitals::EMBER_BAR_WIDTH - 40.0), px(8)),
                            (label("", font::SMALL, theme::XP), LevelText),
                        ],
                    ),
                    (belt::BeltRow, row(6.0), Pickable::IGNORE),
                ],
            ),
        ],
    )
}

/// The HUD's pause button, in the screen's top-right corner where a thumb
/// finds it: a phone has no Esc key. Fingers on it are
/// taken by the input adapter through [`PauseButton`], which
/// [`place_pause_button`] keeps where it is drawn; a mouse click pauses
/// through [`pause_by_click`].
#[derive(Component)]
struct PauseHudButton;

/// The pause button's side, in design pixels.
const PAUSE_BUTTON: f32 = 52.0;

fn pause_button(library: &emberbound_core::SpriteLibrary) -> impl Bundle + use<> {
    (
        PauseHudButton,
        Pickable::default(),
        scrim(Node {
            width: px(PAUSE_BUTTON),
            height: px(PAUSE_BUTTON),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        }),
        children![ui_icon(library, UiIcon::Pause, 2.0, theme::PARCHMENT)],
    )
}

/// Tells the input adapter where the pause button is, in logical pixels.
fn place_pause_button(
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    buttons: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<PauseHudButton>>,
    mut shown: ResMut<PauseButton>,
) {
    let scale = window.map_or(1.0, |window| window.scale_factor());
    let rect = buttons.iter().find(|(.., visible)| visible.get()).map(|(node, transform, _)| {
        Rect::from_center_size(transform.translation / scale, node.size() / scale)
    });
    if shown.0 != rect {
        shown.0 = rect;
    }
}

/// A mouse click on the pause button pauses the fight; fingers go through
/// the input adapter.
fn pause_by_click(
    click: On<PointerClick>,
    buttons: Query<(), With<PauseHudButton>>,
    phase: Option<Res<State<RunPhase>>>,
    mut queue: ResMut<CommandQueue>,
) {
    let fighting = phase.is_some_and(|phase| *phase.get() == RunPhase::Fighting);
    if !click.pointer.id.is_touch()
        && buttons.contains(click.event_target())
        && fighting
        && !queue.has_waiting(&Command::Pause)
    {
        queue.push_back(Command::Pause);
    }
}

/// The run's clock, and under it its kills and dragons slain, each by its
/// icon, and the Ember Trial it is played at, if any (#712).
fn run_facts(library: &emberbound_core::SpriteLibrary) -> impl Bundle + use<> {
    (
        scrim(Node { padding: UiRect::axes(px(12), px(8)), align_items: AlignItems::FlexEnd, ..column(4.0) }),
        children![
            (label("00:00", font::TITLE, theme::PARCHMENT), TimeText),
            (
                row(6.0),
                children![
                    ui_icon(library, UiIcon::Kills, 1.0, theme::MUTED),
                    (label("", font::SMALL, theme::PARCHMENT), KillsText),
                    Node { width: px(8), ..default() },
                    ui_icon(library, UiIcon::Dragon, 1.0, theme::EMBER),
                    (label("", font::SMALL, theme::EMBER), DragonsText),
                ],
            ),
            (label("", font::SMALL, theme::EMBER), TrialText, Node { display: Display::None, ..default() }),
        ],
    )
}

fn hint() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            bottom: px(14),
            left: px(0),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            device_label(Key::HintKeyboard, Key::HintTouch, font::SMALL, theme::PARCHMENT),
            text_shadow(font::SMALL),
            // At some sizes its measure rounds short and the last word fell off.
            TextLayout::no_wrap(),
            HintText,
            pointers::KeepClear,
            hint_backing(),
        )],
    )
}

/// One ring of the vignette: a transparent full-screen node with a thick
/// border. Two rings of different width fake a soft falloff.
fn vignette(width: f32, strength: f32, soft: bool) -> impl Bundle {
    (
        Vignette { strength, soft },
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            border: px(width).all(),
            ..default()
        },
        BorderColor::all(Color::NONE),
    )
}

fn update_vitals(
    hero: Res<HeroState>,
    language: Res<Language>,
    mut level_text: Single<&mut Text, With<LevelText>>,
) {
    set_text(&mut level_text, say_with(language.0, Key::HudLevel, &[&hero.progress.level()]));
}

fn update_run_facts(
    stats: Res<RunStats>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    mut time: Single<&mut Text, (With<TimeText>, Without<KillsText>, Without<DragonsText>)>,
    mut kills: Single<&mut Text, (With<KillsText>, Without<TimeText>, Without<DragonsText>)>,
    mut dragons: Single<&mut Text, (With<DragonsText>, Without<TimeText>, Without<KillsText>)>,
) {
    set_text(&mut time, clock(stats.elapsed));
    set_text(&mut kills, stats.kills.to_string());
    // Counted against the run's realm's own chain (Sazkara's is four long).
    let chain = tuning.realms.spec(hero.realm).chain_length();
    let line = if stats.cleared {
        // The fight goes on past the chain (#358, #553).
        stats.dragons_slain.to_string()
    } else {
        format!("{}/{}", stats.dragons_slain, chain)
    };
    set_text(&mut dragons, line);
}

/// Shown only in a run played at one; a resumed run learns its own late.
fn name_trial(
    hero: Res<HeroState>,
    language: Res<Language>,
    mut texts: Query<(&mut Text, &mut Node), With<TrialText>>,
) {
    let display = if hero.trial > 0 { Display::Flex } else { Display::None };
    for (mut text, mut node) in &mut texts {
        if node.display != display {
            node.display = display;
        }
        set_text(&mut text, say_with(language.0, Key::HudTrial, &[&hero.trial]));
    }
}

/// The hint stays away while the first-run tutorial teaches the same.
fn fade_hint(
    stats: Res<RunStats>,
    tutorial: Option<Res<TutorialRun>>,
    mut hint: Single<(&mut TextColor, &mut TextShadow, &mut Node, &mut BackgroundColor), With<HintText>>,
) {
    let alpha = if tutorial.is_some() {
        0.0
    } else {
        (1.0 - (stats.elapsed - HINT_VISIBLE_SECONDS) / HINT_FADE_SECONDS).clamp(0.0, 1.0)
    };
    if hint.0.0.alpha() != alpha {
        hint.0.0.set_alpha(alpha);
        hint.1.color.set_alpha(alpha * 0.8);
        hint.3.0.set_alpha(alpha * theme::HINT_BACKING);
    }
    // Once gone it takes no room, so the pointers have the edge back.
    let display = if alpha > 0.0 { Display::Flex } else { Display::None };
    if hint.2.display != display {
        hint.2.display = display;
    }
}

fn pulse_vignette(
    time: Res<Time>,
    profile: Res<PlayerProfile>,
    player: Single<&Health, With<Player>>,
    mut rings: Query<(&Vignette, &mut BorderColor)>,
) {
    let low = profile.settings.graphics.is_low();
    let fraction = player.fraction();
    let danger = if fraction < LOW_HEALTH && !player.is_dead() {
        // Grows more insistent the closer the hero is to death; on Low it
        // holds steady at the pulse's middle.
        let urgency = 1.0 - fraction / LOW_HEALTH;
        let pulse = if low { 0.55 } else { 0.55 + 0.45 * (time.elapsed_secs() * 5.0).sin() };
        (0.45 + 0.55 * urgency) * pulse
    } else {
        0.0
    };
    for (ring, mut border) in &mut rings {
        let shown = if low && ring.soft { 0.0 } else { danger * ring.strength };
        let color = theme::HEALTH.with_alpha(shown);
        if border.top != color {
            border.set_all(color);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    /// The pointers keep clear of the hint while it can be read, and of
    /// nothing once it has faded.
    #[test]
    fn the_hint_keeps_its_room_only_until_it_has_faded() {
        let mut world = World::new();
        world.init_resource::<RunStats>();
        world.spawn(hint());
        let mut display = |elapsed: f32| {
            world.resource_mut::<RunStats>().elapsed = elapsed;
            world.run_system_once(fade_hint).unwrap();
            let mut kept = world.query_filtered::<&Node, (With<HintText>, With<pointers::KeepClear>)>();
            kept.single(&world).unwrap().display
        };
        assert_eq!(display(0.0), Display::Flex);
        assert_eq!(display(HINT_VISIBLE_SECONDS + HINT_FADE_SECONDS * 0.5), Display::Flex, "fading");
        assert_eq!(display(HINT_VISIBLE_SECONDS + HINT_FADE_SECONDS + 0.1), Display::None);
        assert_eq!(display(0.0), Display::Flex, "the next run");
    }
}
