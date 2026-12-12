//! The signature move's round cooldown icon: the touch pad's special
//! button in small (its ring and the move's icon, so the HUD and the
//! controls match), with a shade that sweeps away clockwise as the move
//! recharges. It flashes, and pops if the player allows motion, the moment
//! the move is ready again, and glows gold while a held move (the Bastion's
//! Bulwark, the Wyrmcaller's Rally) is up and its recharge waits.
//!
//! Presentation only: it reads the hero's [`DashCooldown`] and changes
//! nothing in the run.

use bevy::prelude::*;
use emberbound_core::{
    DashCooldown, GameState, Guarding, HeroState, Player, PlayerProfile, SpriteId, SpriteLibrary, Tuning,
};
use emberbound_pixelart::{COOLDOWN_SWEEP_FRAMES, cooldown_sweep_frame};

use crate::pad::signature_glyph;
use crate::theme;

/// The icon's size, in design pixels: the ring's own 32 pixels.
pub(super) const DIAL_SIZE: f32 = 32.0;
/// Share of the dial the move's icon covers.
const ICON_SHARE: f32 = 58.0;
/// Seconds the flash of a move coming ready lasts.
const READY_FLASH_SECONDS: f32 = 0.35;
/// How much bigger the dial pops as the move comes ready.
const READY_POP: f32 = 0.2;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, show_dial.run_if(in_state(GameState::InRun)));
}

/// Where the signature move stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum DialState {
    Ready,
    /// A held move is up; its recharge starts once it is over.
    Held,
    /// Recharging, with `left` (`0..=1`) of the cooldown still to run.
    Recharging {
        left: f32,
    },
}

/// How the dial reads a hero's cooldown, `guarding` or not.
pub(crate) fn dial_state(cooldown: &DashCooldown, guarding: bool) -> DialState {
    if cooldown.hold > 0.0 || guarding {
        DialState::Held
    } else if cooldown.remaining <= 0.0 || cooldown.total <= 0.0 {
        DialState::Ready
    } else {
        DialState::Recharging { left: (cooldown.remaining / cooldown.total).clamp(0.0, 1.0) }
    }
}

/// The dial's memory: whether the move was ready, and the flash left.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct SignatureDial {
    ready: bool,
    flash: f32,
}

impl SignatureDial {
    /// A run opens with the move ready, and no flash for it.
    fn new() -> Self {
        Self { ready: true, flash: 0.0 }
    }

    /// Follows the move, now in `state`, over `dt` seconds.
    fn step(&mut self, state: DialState, dt: f32) {
        self.flash = (self.flash - dt).max(0.0);
        let ready = state == DialState::Ready;
        if ready && !self.ready {
            self.flash = READY_FLASH_SECONDS;
        }
        self.ready = ready;
    }

    /// How much of the ready flash is left, `0..=1`.
    fn flash(&self) -> f32 {
        (self.flash / READY_FLASH_SECONDS).clamp(0.0, 1.0)
    }
}

/// The move's icon in the middle of the dial.
#[derive(Component)]
struct DialIcon;
/// The shade over what is left to recharge.
#[derive(Component)]
struct DialSweep;

/// The round cooldown icon, its shade hidden while the move is ready.
pub(super) fn dial(library: &SpriteLibrary) -> impl Bundle + use<> {
    let layer = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        ..default()
    };
    (
        SignatureDial::new(),
        Pickable::IGNORE,
        UiTransform::IDENTITY,
        ImageNode::new(library.image(SpriteId::PadRing)).with_color(theme::FROST),
        Node {
            width: px(DIAL_SIZE),
            height: px(DIAL_SIZE),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            (
                DialIcon,
                Pickable::IGNORE,
                ImageNode::from_atlas_image(
                    library.image(SpriteId::PadGlyphs),
                    TextureAtlas { layout: library.layout(SpriteId::PadGlyphs), index: 0 },
                ),
                Node { width: percent(ICON_SHARE), height: percent(ICON_SHARE), ..default() },
            ),
            (
                DialSweep,
                Pickable::IGNORE,
                ImageNode::from_atlas_image(
                    library.image(SpriteId::CooldownSweep),
                    TextureAtlas {
                        layout: library.layout(SpriteId::CooldownSweep),
                        index: COOLDOWN_SWEEP_FRAMES - 1,
                    },
                ),
                layer,
                Visibility::Hidden,
            ),
        ],
    )
}

type DialParts<'w> = (&'w mut SignatureDial, &'w mut ImageNode, &'w mut UiTransform);

#[allow(clippy::too_many_arguments)]
fn show_dial(
    time: Res<Time>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    player: Single<(&DashCooldown, Option<&Guarding>), With<Player>>,
    mut dial: Single<DialParts, (Without<DialIcon>, Without<DialSweep>)>,
    mut icon: Single<&mut ImageNode, (With<DialIcon>, Without<SignatureDial>, Without<DialSweep>)>,
    mut sweep: Single<
        (&mut ImageNode, &mut Visibility),
        (With<DialSweep>, Without<SignatureDial>, Without<DialIcon>),
    >,
) {
    let (cooldown, guarding) = *player;
    let state = dial_state(cooldown, guarding.is_some_and(|guarding| guarding.remaining > 0.0));
    let (memo, ring, transform) = &mut *dial;
    memo.step(state, time.delta_secs());
    let flash = memo.flash();

    let base = match state {
        DialState::Ready => theme::FROST,
        // The glow is a steady gold on Low graphics quality.
        DialState::Held if profile.settings.graphics.is_low() => theme::XP.lighter(0.04),
        DialState::Held => {
            let glow = 0.5 + 0.5 * (time.elapsed_secs() * 6.0).sin();
            theme::XP.lighter(0.08 * glow)
        }
        DialState::Recharging { .. } => theme::MUTED.with_alpha(0.75),
    };
    let tint = base.mix(&theme::PARCHMENT, flash);
    if ring.color != tint {
        ring.color = tint;
    }
    // The pop is motion, so it waits on the player's leave to shake, and
    // Low graphics quality keeps the HUD still.
    let still = !profile.settings.screen_shake || profile.settings.graphics.is_low();
    let pop = if still { 1.0 } else { 1.0 + READY_POP * flash };
    if transform.scale != Vec2::splat(pop) {
        transform.scale = Vec2::splat(pop);
    }

    // The hero actually played: one the data does not list plays the Warrior.
    let signature = tuning.roster.resolve(hero.hero, hero.weapon).0.signature();
    let glyph = signature_glyph(signature) as usize;
    if let Some(atlas) = icon.texture_atlas.as_mut()
        && atlas.index != glyph
    {
        atlas.index = glyph;
    }
    let shine =
        Color::WHITE.with_alpha(if matches!(state, DialState::Recharging { .. }) { 0.45 } else { 1.0 });
    if icon.color != shine {
        icon.color = shine;
    }

    let (shade, visibility) = &mut *sweep;
    let frame = match state {
        DialState::Recharging { left } => cooldown_sweep_frame(left),
        _ => None,
    };
    visibility.set_if_neq(if frame.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    if let Some(frame) = frame
        && let Some(atlas) = shade.texture_atlas.as_mut()
        && atlas.index != frame
    {
        atlas.index = frame;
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

    fn cooldown(remaining: f32, hold: f32) -> DashCooldown {
        DashCooldown { remaining, total: 2.0, hold }
    }

    #[test]
    fn the_dial_reads_ready_held_and_recharging() {
        assert_eq!(dial_state(&cooldown(0.0, 0.0), false), DialState::Ready);
        assert_eq!(dial_state(&cooldown(0.5, 0.0), false), DialState::Recharging { left: 0.25 });
        assert_eq!(dial_state(&cooldown(2.0, 1.0), false), DialState::Held, "a Rally holds");
        assert_eq!(dial_state(&cooldown(2.0, 0.0), true), DialState::Held, "a Bulwark holds");
        let none = DashCooldown { remaining: 1.0, total: 0.0, hold: 0.0 };
        assert_eq!(dial_state(&none, false), DialState::Ready, "no cooldown at all is ready");
    }

    #[test]
    fn the_dial_flashes_once_as_the_move_comes_ready() {
        let mut dial = SignatureDial::new();
        dial.step(DialState::Ready, 0.1);
        assert_eq!(dial.flash(), 0.0, "no flash at the run's start");
        dial.step(DialState::Recharging { left: 0.5 }, 0.1);
        dial.step(DialState::Ready, 0.05);
        assert_eq!(dial.flash(), 1.0, "a flash as it comes ready");
        dial.step(DialState::Ready, 0.1);
        assert!(dial.flash() < 1.0 && dial.flash() > 0.0, "fading");
        for _ in 0..5 {
            dial.step(DialState::Ready, 0.1);
        }
        assert_eq!(dial.flash(), 0.0, "and gone");
        dial.step(DialState::Held, 0.1);
        dial.step(DialState::Ready, 0.1);
        assert_eq!(dial.flash(), 1.0, "after a held move too");
    }

    struct Run {
        app: App,
        hero: Entity,
    }

    impl Run {
        fn new(shake: bool) -> Self {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, StatesPlugin))
                .init_resource::<Assets<Image>>()
                .init_resource::<Assets<TextureAtlasLayout>>()
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.05)))
                .add_plugins((CorePlugin, plugin));
            app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
            app.world_mut().resource_mut::<PlayerProfile>().settings.screen_shake = shake;
            let hero = app.world_mut().spawn((Player, cooldown(0.0, 0.0))).id();
            let dial = dial(app.world().resource::<SpriteLibrary>());
            app.world_mut().spawn(dial);
            app.update();
            Run { app, hero }
        }

        fn set(&mut self, remaining: f32) {
            self.app.world_mut().get_mut::<DashCooldown>(self.hero).unwrap().remaining = remaining;
            self.app.update();
        }

        /// The shade's frame, if it shows.
        fn shade(&mut self) -> Option<usize> {
            let world = self.app.world_mut();
            let (image, visibility) =
                world.query_filtered::<(&ImageNode, &Visibility), With<DialSweep>>().single(world).unwrap();
            (*visibility != Visibility::Hidden).then(|| image.texture_atlas.as_ref().unwrap().index)
        }

        fn scale(&mut self) -> f32 {
            let world = self.app.world_mut();
            world.query_filtered::<&UiTransform, With<SignatureDial>>().single(world).unwrap().scale.x
        }
    }

    #[test]
    fn the_shade_sweeps_away_as_the_move_recharges() {
        let mut run = Run::new(true);
        assert_eq!(run.shade(), None, "no shade while ready");
        run.set(2.0);
        assert_eq!(run.shade(), Some(COOLDOWN_SWEEP_FRAMES - 1), "all shaded just after use");
        run.set(1.0);
        assert_eq!(run.shade(), Some(COOLDOWN_SWEEP_FRAMES / 2 - 1), "half shaded halfway");
        run.set(0.0);
        assert_eq!(run.shade(), None, "and gone once ready");
    }

    #[test]
    fn the_dial_pops_only_when_the_player_allows_motion() {
        let popped = |shake: bool| {
            let mut run = Run::new(shake);
            run.set(1.0);
            run.set(0.0);
            run.scale() > 1.0
        };
        assert!(popped(true));
        assert!(!popped(false));
    }

    #[test]
    fn low_graphics_quality_keeps_the_dial_still() {
        let mut run = Run::new(true);
        run.app.world_mut().resource_mut::<PlayerProfile>().settings.graphics = GraphicsQuality::Low;
        run.set(1.0);
        run.set(0.0);
        assert_eq!(run.scale(), 1.0);
    }

    #[test]
    fn the_icon_is_the_heros_signature_move() {
        let mut run = Run::new(true);
        let world = run.app.world_mut();
        let hero = world.resource::<HeroState>();
        let tuning = world.resource::<Tuning>();
        let expected = signature_glyph(tuning.roster.resolve(hero.hero, hero.weapon).0.signature()) as usize;
        let image = world.query_filtered::<&ImageNode, With<DialIcon>>().single(world).unwrap();
        assert_eq!(image.texture_atlas.as_ref().unwrap().index, expected);
    }
}
