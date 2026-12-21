//! The experience bar as an ember trail: a gold fill with a sheen along its
//! top, embers drifting through the part that is filled, and a bright flash
//! over the whole bar on each level-up.
//!
//! Presentation only: it reads [`HeroState`] and the [`LeveledUp`]
//! message and changes nothing in the run. The embers' drift is a pure
//! function of the clock, so nothing is drawn from a random source. On Low
//! graphics quality (#70) the embers are hidden and left in place: moving a
//! UI node lays the HUD out again, every frame.

use bevy::prelude::*;
use emberbound_core::{GameState, HeroState, LeveledUp, PlayerProfile};

use crate::theme;
use crate::widgets::Bar;

/// The embers drifting through the fill.
const EMBERS: usize = 7;
/// Seconds the flash of a level-up lasts.
const LEVEL_FLASH_SECONDS: f32 = 0.5;
/// The fill's gold, the ember's glow and the sheen.
const GOLD: Color = theme::XP;
const EMBER_GLOW: Color = Color::srgb_u8(0xff, 0xf2, 0xb8);
const EMBER_HOT: Color = Color::srgb_u8(0xff, 0x9a, 0x3c);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (fill_trail, drift_embers).chain().run_if(in_state(GameState::InRun)));
}

/// The trail's filled part, eased to the hero's progress by the shared
/// [`Bar`] animation.
#[derive(Component)]
pub(crate) struct XpTrail {
    flash: f32,
}

/// One drifting ember, the `index`th of [`EMBERS`].
#[derive(Component)]
struct Ember {
    index: usize,
}

/// Where ember `index` is, `seconds` into the run: how far along the fill
/// (`0..1`), how high (`0..1`, from the top) and how bright (`0..=1`). Each
/// drifts right at its own pace, bobbing, and fades in and out at the ends
/// so none pops into view.
pub(crate) fn ember_at(index: usize, seconds: f32) -> (f32, f32, f32) {
    let i = index as f32;
    let pace = 0.18 + 0.05 * ((i * 1.7) % 3.0);
    let along = (seconds * pace + i * 0.381_966).fract();
    let bob = 0.5 + 0.32 * (seconds * (2.0 + 0.4 * i) + i * 2.3).sin();
    let fade = (along * std::f32::consts::PI).sin();
    (along, bob.clamp(0.0, 1.0), fade)
}

/// The bar: a dark trough, the gold fill with its sheen, and the embers
/// riding inside the fill (clipped to it).
pub(super) fn xp_trail(width: Val, height: Val) -> impl Bundle {
    (
        Pickable::IGNORE,
        Node {
            width,
            height,
            border_radius: BorderRadius::MAX,
            overflow: Overflow::clip(),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(theme::NIGHT.with_alpha(0.85)),
        children![(
            XpTrail { flash: 0.0 },
            Bar::default(),
            Pickable::IGNORE,
            Node { width: percent(0), height: percent(100), overflow: Overflow::clip(), ..default() },
            BackgroundColor(GOLD),
            Children::spawn((
                Spawn((
                    Pickable::IGNORE,
                    Node { width: percent(100), height: percent(34), ..default() },
                    BackgroundColor(EMBER_GLOW.with_alpha(0.35)),
                )),
                SpawnIter((0..EMBERS).map(|index| {
                    (
                        Ember { index },
                        Pickable::IGNORE,
                        Node {
                            position_type: PositionType::Absolute,
                            width: px(2),
                            height: px(2),
                            ..default()
                        },
                        BackgroundColor(EMBER_HOT.with_alpha(0.0)),
                    )
                })),
            )),
        )],
    )
}

/// Sets the fill's target and flashes it on a level-up.
fn fill_trail(
    time: Res<Time>,
    hero: Res<HeroState>,
    mut level_ups: MessageReader<LeveledUp>,
    mut trail: Single<(&mut XpTrail, &mut Bar, &mut BackgroundColor)>,
) {
    let (memo, bar, color) = &mut *trail;
    bar.target = hero.progress.fraction();
    memo.flash = (memo.flash - time.delta_secs()).max(0.0);
    if level_ups.read().count() > 0 {
        memo.flash = LEVEL_FLASH_SECONDS;
    }
    let flash = (memo.flash / LEVEL_FLASH_SECONDS).clamp(0.0, 1.0);
    let wanted = GOLD.mix(&theme::PARCHMENT, flash);
    if color.0 != wanted {
        color.0 = wanted;
    }
}

fn drift_embers(
    time: Res<Time>,
    profile: Res<PlayerProfile>,
    mut embers: Query<(&Ember, &mut Node, &mut BackgroundColor)>,
) {
    let seconds = time.elapsed_secs();
    let low = profile.settings.graphics.is_low();
    for (ember, mut node, mut color) in &mut embers {
        if low {
            if color.0 != Color::NONE {
                color.0 = Color::NONE;
            }
            continue;
        }
        let (along, high, bright) = ember_at(ember.index, seconds);
        let (left, top) = (percent(along * 100.0), percent(high * 70.0));
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
        let wanted = EMBER_HOT.mix(&EMBER_GLOW, bright).with_alpha(0.9 * bright);
        if color.0 != wanted {
            color.0 = wanted;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;
    use emberbound_domain::profile::GraphicsQuality;

    use super::*;

    #[test]
    fn embers_drift_along_the_fill_and_fade_at_its_ends() {
        for index in 0..EMBERS {
            let mut last = ember_at(index, 0.0).0;
            let mut wrapped = false;
            for step in 1..400 {
                let (along, high, bright) = ember_at(index, step as f32 * 0.05);
                assert!((0.0..1.0).contains(&along) && (0.0..=1.0).contains(&high));
                assert!((0.0..=1.0).contains(&bright));
                if along < last {
                    wrapped = true;
                    assert!(along < 0.1, "an ember starts over at the left");
                }
                last = along;
            }
            assert!(wrapped, "ember {index} crosses the fill in under 20 s");
        }
        let starts: Vec<f32> = (0..EMBERS).map(|index| ember_at(index, 0.0).0).collect();
        for (i, a) in starts.iter().enumerate() {
            assert!(starts[i + 1..].iter().all(|b| (a - b).abs() > 0.02), "the embers start apart");
        }
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.05)))
            .add_plugins((CorePlugin, plugin));
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.world_mut().spawn(xp_trail(px(100), px(10)));
        app.update();
        app
    }

    fn fill(app: &mut App) -> (f32, Color) {
        let world = app.world_mut();
        let (bar, color) = world.query::<(&Bar, &BackgroundColor)>().single(world).unwrap();
        (bar.target, color.0)
    }

    #[test]
    fn the_trail_follows_the_heros_progress_and_flashes_on_a_level_up() {
        let mut app = app();
        let (target, color) = fill(&mut app);
        assert_eq!(target, app.world().resource::<HeroState>().progress.fraction());
        assert_eq!(color, GOLD);
        app.world_mut().write_message(LeveledUp { level: 2 });
        app.update();
        let (_, flashed) = fill(&mut app);
        assert_ne!(flashed, GOLD, "a level-up flashes the bar");
        for _ in 0..12 {
            app.update();
        }
        assert_eq!(fill(&mut app).1, GOLD, "and the flash fades");
        let world = app.world_mut();
        assert_eq!(world.query::<&Ember>().iter(world).count(), EMBERS);
    }

    #[test]
    fn low_graphics_quality_hides_the_embers_and_leaves_them_in_place() {
        let mut app = app();
        app.world_mut().resource_mut::<PlayerProfile>().settings.graphics = GraphicsQuality::Low;
        let spots = |app: &mut App| {
            let world = app.world_mut();
            world
                .query::<(&Ember, &Node, &BackgroundColor)>()
                .iter(world)
                .map(|(_, n, c)| (n.left, c.0))
                .collect::<Vec<_>>()
        };
        app.update();
        let before = spots(&mut app);
        for _ in 0..10 {
            app.update();
        }
        assert_eq!(spots(&mut app), before, "nothing moves");
        assert!(before.iter().all(|&(_, color)| color == Color::NONE), "and nothing shows");
    }
}
