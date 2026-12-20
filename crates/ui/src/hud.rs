//! In-run HUD, on soft rounded scrims instead of framed panels, kept clear
//! of a phone's corners and notch: hero vitals (the portrait and ember
//! health bar of [`vitals`] with the dragon companion's [`badge`] under the
//! portrait, the ember trail of experience of [`xp`] and the signature
//! move's round cooldown icon of [`cooldown`]) with the boons taken beneath
//! them (top-left), run facts with the objectives and the minimap under
//! them (top-right), the dragon lure / boss bar of [`boss`] (top-centre)
//! with the kill [`combo`] under it, [`pointers`] at the screen's edge
//! towards the elder dragon and an open relic, a fading controls hint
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
mod boss;
mod combo;
mod cooldown;
mod pointers;
mod size;
mod vitals;
mod xp;

use bevy::prelude::*;
use emberbound_core::{
    GameState, Health, HeroState, Language, Player, PlayerProfile, RunSetup, RunStats, Tuning,
};
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::roster::Signature;

use crate::boon_strip::BoonStrip;
use crate::minimap::MinimapSlot;
use crate::objectives::ObjectivesSlot;
use crate::theme::{self, font};
use crate::tutorial::TutorialRun;
use crate::widgets::{clock, device_label, label, say, say_with, scrim, set_text, text_shadow};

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
        badge::plugin,
        combo::plugin,
        pointers::plugin,
        size::plugin,
    ))
    .add_systems(OnEnter(GameState::InRun), spawn_hud.in_set(RunSetup::Spawn))
    .add_systems(
        Update,
        (update_vitals, update_run_facts, fade_hint, pulse_vignette).run_if(in_state(GameState::InRun)),
    );
}

#[derive(Component)]
struct LevelText;
/// The name of the hero's signature move, beside its recharge bar.
#[derive(Component)]
struct SignatureName;
#[derive(Component)]
struct TimeText;
#[derive(Component)]
struct KillsText;
#[derive(Component)]
struct DragonsText;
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
    language: Res<Language>,
    hero: Res<HeroState>,
    tuning: Res<emberbound_core::Tuning>,
    library: Res<emberbound_core::SpriteLibrary>,
) {
    let lang = language.0;
    let growth = &tuning.companions.growth;
    commands.spawn((
        DespawnOnExit(GameState::InRun),
        GlobalZIndex(theme::z::HUD),
        Pickable::IGNORE,
        size::HudRoot,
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
                Node { flex_shrink: 0.0, ..column(8.0) },
                children![vitals(lang, &hero, growth, &library), (BoonStrip, boon_strip_node(VITALS_WIDTH))]
            ),
            boss::dragon_bars(),
            (
                Node {
                    width: px(HUD_PANEL_WIDTH),
                    flex_shrink: 0.0,
                    align_items: AlignItems::FlexEnd,
                    ..column(8.0)
                },
                children![run_facts(), (ObjectivesSlot, Node::default()), (MinimapSlot, Node::default())]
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

/// The portrait beside the ember bar, with the ember trail of experience
/// and the signature move's round cooldown icon under the bar.
fn vitals(
    lang: Lang,
    hero: &HeroState,
    growth: &emberbound_domain::companion::Growth,
    library: &emberbound_core::SpriteLibrary,
) -> impl Bundle + use<> {
    let signature: Signature = hero.hero.signature();
    (
        scrim(Node {
            padding: px(10).all(),
            width: px(VITALS_WIDTH),
            align_items: AlignItems::FlexStart,
            ..row(10.0)
        }),
        children![
            (
                Node { align_items: AlignItems::Center, ..column(6.0) },
                children![vitals::portrait(library, hero.hero), badge::badge(library, hero, growth)],
            ),
            (
                column(7.0),
                children![
                    vitals::ember_bar(),
                    (
                        row(8.0),
                        children![
                            xp::xp_trail(px(vitals::EMBER_BAR_WIDTH - 72.0), px(10)),
                            (label("", font::SMALL, theme::XP), LevelText),
                        ],
                    ),
                    (
                        row(8.0),
                        children![
                            cooldown::dial(library),
                            (
                                SignatureName,
                                label(say(lang, Key::Signature(signature)), font::SMALL, theme::MUTED)
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )
}

fn run_facts() -> impl Bundle {
    (
        scrim(Node {
            padding: px(10).all(),
            width: px(HUD_PANEL_WIDTH),
            align_items: AlignItems::FlexEnd,
            ..column(4.0)
        }),
        children![
            (label("00:00", font::TITLE, theme::PARCHMENT), TimeText),
            (label("", font::SMALL, theme::MUTED), KillsText),
            (label("", font::SMALL, theme::EMBER), DragonsText),
        ],
    )
}

fn hint() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            bottom: px(18),
            left: px(0),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            device_label(Key::HintKeyboard, Key::HintTouch, font::SMALL, theme::PARCHMENT),
            text_shadow(font::SMALL),
            HintText,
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
    mut level_text: Single<&mut Text, (With<LevelText>, Without<SignatureName>)>,
    mut signature_text: Single<&mut Text, (With<SignatureName>, Without<LevelText>)>,
) {
    let lang = language.0;
    set_text(&mut level_text, say_with(lang, Key::HudLevel, &[&hero.progress.level()]));
    set_text(&mut signature_text, say(lang, Key::Signature(hero.hero.signature())));
}

fn update_run_facts(
    stats: Res<RunStats>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    mut time: Single<&mut Text, (With<TimeText>, Without<KillsText>, Without<DragonsText>)>,
    mut kills: Single<&mut Text, (With<KillsText>, Without<TimeText>, Without<DragonsText>)>,
    mut dragons: Single<&mut Text, (With<DragonsText>, Without<TimeText>, Without<KillsText>)>,
) {
    set_text(&mut time, clock(stats.elapsed));
    let lang = language.0;
    set_text(&mut kills, say_with(lang, Key::HudKills, &[&stats.kills]));
    // Counted against the run's realm's own chain (Sazkara's is four long).
    let chain = tuning.realms.spec(hero.realm).chain_length();
    let line = if stats.cleared {
        // The encore goes on past the chain (#358).
        say_with(lang, Key::HudDragonsCleared, &[&stats.dragons_slain])
    } else {
        say_with(lang, Key::HudDragons, &[&stats.dragons_slain, &chain])
    };
    set_text(&mut dragons, line);
}

/// The hint stays away while the first-run tutorial teaches the same.
fn fade_hint(
    stats: Res<RunStats>,
    tutorial: Option<Res<TutorialRun>>,
    mut hint: Single<(&mut TextColor, &mut TextShadow), With<HintText>>,
) {
    let alpha = if tutorial.is_some() {
        0.0
    } else {
        (1.0 - (stats.elapsed - HINT_VISIBLE_SECONDS) / HINT_FADE_SECONDS).clamp(0.0, 1.0)
    };
    if hint.0.0.alpha() != alpha {
        hint.0.0.set_alpha(alpha);
        hint.1.color.set_alpha(alpha * 0.8);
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
