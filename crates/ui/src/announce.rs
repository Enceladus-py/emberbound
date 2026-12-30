//! Announcement banners: centred titles for dragon arrivals and the like,
//! on a compact rounded panel a third of the way down the screen, well
//! under the boss bar (#405). Simultaneous announcements queue up and play
//! one after another, each making way sooner for the next.

use std::collections::VecDeque;

use bevy::prelude::*;
use emberbound_core::{Announce, GameState, Language, RunPhase};
use emberbound_domain::lexicon::upper;

use crate::theme::{self, font};
use crate::widgets::{centered_label, text_shadow};

const FADE_IN: f32 = 0.35;
const HOLD: f32 = 2.2;
/// How long it holds when another waits (#631): long enough to read, and the
/// next doesn't speak of what is long over.
const BRISK_HOLD: f32 = 1.2;
const FADE_OUT: f32 = 0.5;
/// Design pixels the banner rises while fading in: from below, so it never
/// passes over the boss bar.
const SLIDE: f32 = 14.0;
/// How far down the screen the banner's top sits: under the boss bar, its
/// name and its phase marks, and above the hero in the middle.
pub(crate) const TOP: f32 = 26.0;
/// How round the panel's corners are.
const RADIUS: f32 = 12.0;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Pending>()
        .add_systems(OnExit(GameState::InRun), clear_pending)
        .add_systems(
            Update,
            (
                collect.run_if(in_state(GameState::InRun)).run_if(not(emberbound_core::catching_up)),
                // Banners wait while a boon is chosen or the run is paused, so
                // they never cover the cards or the pause screen.
                (show_next, animate).run_if(in_state(RunPhase::Fighting)),
            )
                .chain(),
        )
        .add_systems(OnEnter(RunPhase::ChoosingBoon), hide_banners)
        .add_systems(OnExit(RunPhase::ChoosingBoon), show_banners)
        .add_systems(OnEnter(RunPhase::Paused), hide_banners)
        .add_systems(OnExit(RunPhase::Paused), show_banners)
        .add_systems(OnEnter(RunPhase::Fallen), hide_banners)
        .add_systems(OnExit(RunPhase::Fallen), show_banners);
}

/// Announcements waiting for the current banner to finish.
#[derive(Resource, Default)]
struct Pending(VecDeque<Announce>);

/// The banner on screen and how long it has been there.
#[derive(Component)]
pub(crate) struct Banner {
    age: f32,
}

/// The banner's panel, which fades in and out with its text.
#[derive(Component)]
struct BannerPanel;

/// A text of the banner and its colour at full opacity.
#[derive(Component)]
struct BannerText(Color);

fn clear_pending(mut pending: ResMut<Pending>, mut announcements: MessageReader<Announce>) {
    pending.0.clear();
    announcements.clear();
}

fn collect(mut announcements: MessageReader<Announce>, mut pending: ResMut<Pending>) {
    pending.0.extend(announcements.read().cloned());
}

fn show_next(
    mut commands: Commands,
    mut pending: ResMut<Pending>,
    language: Res<Language>,
    banners: Query<(), With<Banner>>,
) {
    if !banners.is_empty() {
        return;
    }
    let Some(announce) = pending.0.pop_front() else { return };
    let subtitle = upper(language.0, &announce.subtitle);
    commands.spawn((
        DespawnOnExit(GameState::InRun),
        Banner { age: 0.0 },
        GlobalZIndex(theme::z::BANNER),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            top: percent(TOP),
            left: px(0),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        UiTransform::IDENTITY,
        children![(
            BannerPanel,
            crate::hud::pointers::KeepClear,
            Pickable::IGNORE,
            Node {
                max_width: percent(54),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4),
                padding: UiRect::axes(px(22), px(8)),
                border: px(2).all(),
                border_radius: BorderRadius::all(px(RADIUS)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
            Children::spawn((
                Spawn(banner_text(upper(language.0, &announce.title), font::TITLE, theme::EMBER)),
                // A banner with nothing more to say keeps to its title.
                SpawnIter(
                    (!subtitle.is_empty())
                        .then(|| banner_text(subtitle, font::SMALL, theme::PARCHMENT))
                        .into_iter()
                ),
            )),
        )],
    ));
}

fn banner_text(text: String, size: f32, color: Color) -> impl Bundle {
    (centered_label(text, size, color.with_alpha(0.0)), text_shadow(size), BannerText(color))
}

fn animate(
    time: Res<Time>,
    pending: Res<Pending>,
    mut commands: Commands,
    mut banners: Query<(Entity, &mut Banner, &mut UiTransform)>,
    mut panels: Query<(&mut BackgroundColor, &mut BorderColor), With<BannerPanel>>,
    mut texts: Query<(&BannerText, &mut TextColor, &mut TextShadow)>,
) {
    let Ok((entity, mut banner, mut transform)) = banners.single_mut() else {
        return;
    };
    banner.age = grown(banner.age, time.delta_secs(), !pending.0.is_empty());
    if banner.age >= FADE_IN + HOLD + FADE_OUT {
        commands.entity(entity).despawn();
        return;
    }

    let fade_in = (banner.age / FADE_IN).clamp(0.0, 1.0);
    let fade_out = ((FADE_IN + HOLD + FADE_OUT - banner.age) / FADE_OUT).clamp(0.0, 1.0);
    let alpha = fade_in.min(fade_out);
    // Ease out: fast at first, settling into place.
    let settle = 1.0 - (1.0 - fade_in).powi(3);
    transform.translation.y = px(SLIDE * (1.0 - settle));
    for (mut background, mut border) in &mut panels {
        background.0 = theme::NIGHT.with_alpha(0.7 * alpha);
        border.set_all(theme::EMBER.with_alpha(0.6 * alpha));
    }
    for (base, mut color, mut shadow) in &mut texts {
        color.0 = base.0.with_alpha(alpha);
        shadow.color.set_alpha(0.8 * alpha);
    }
}

/// The banner's age `dt` later: with another `waiting`, one that has been read
/// goes straight on to fading out.
fn grown(age: f32, dt: f32, waiting: bool) -> f32 {
    let read = (FADE_IN + BRISK_HOLD..FADE_IN + HOLD).contains(&age);
    if waiting && read { FADE_IN + HOLD } else { age + dt }
}

fn hide_banners(mut banners: Query<&mut Visibility, With<Banner>>) {
    for mut visibility in &mut banners {
        *visibility = Visibility::Hidden;
    }
}

fn show_banners(mut banners: Query<&mut Visibility, With<Banner>>) {
    for mut visibility in &mut banners {
        *visibility = Visibility::Inherited;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seconds a banner stays up.
    fn stays(waiting: bool) -> f32 {
        let (mut age, mut ticks) = (0.0, 0);
        while age < FADE_IN + HOLD + FADE_OUT {
            age = grown(age, 0.01, waiting);
            ticks += 1;
        }
        ticks as f32 * 0.01
    }

    #[test]
    fn a_banner_makes_way_sooner_when_another_waits() {
        assert!((stays(false) - (FADE_IN + HOLD + FADE_OUT)).abs() < 0.05);
        assert!((stays(true) - (FADE_IN + BRISK_HOLD + FADE_OUT)).abs() < 0.05);
    }
}
