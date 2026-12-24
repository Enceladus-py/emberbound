//! The living half of the vitals panel: the hero's portrait, whose face
//! follows their health, flinches at each blow, blinks and glints gold on a
//! level-up, and the ember health bar it sits beside, which leaves the part
//! a blow took in white for a moment before draining it away and shimmers
//! green-gold while it heals.
//!
//! Presentation only: these systems run in `Update` and read the hero's
//! [`Health`] and the [`DamageApplied`] and [`LeveledUp`] messages; they
//! change nothing in the run.

use bevy::prelude::*;
use emberbound_core::{
    ActorKind, DamageApplied, GameState, Health, Language, LeveledUp, Player, PlayerProfile, SpriteId,
    SpriteLibrary,
};
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::profile::HeroId;
use emberbound_pixelart::{PortraitBust, PortraitFace, portrait_frame};

use crate::theme::{self, font};
use crate::widgets::{BAR_EASE_RATE, label, say_with, set_text, text_shadow};

/// How the portrait is magnified from its 32x32 pixels.
const PORTRAIT_SCALE: f32 = 2.0;
/// Seconds the wide-eyed flinch shows after a blow.
const OUCH_SECONDS: f32 = 0.25;
/// How far, in screen pixels, the portrait shakes in a flinch.
const OUCH_SHAKE: f32 = 3.0;
/// Seconds the gold glint of a level-up lasts.
const GLINT_SECONDS: f32 = 0.9;
/// Seconds between blinks, in turn, so the blinking never falls into a beat.
const BLINK_GAPS: [f32; 4] = [3.2, 4.4, 2.6, 3.8];
const BLINK_SECONDS: f32 = 0.14;

/// Health fractions where the face changes: above the first it is
/// confident, then focused, then gritting, and below the last bloodied.
const CONFIDENT_ABOVE: f32 = 0.8;
const FOCUSED_FROM: f32 = 0.5;
const GRITTING_FROM: f32 = 0.25;

/// The ember bar's size, border included.
pub(super) const EMBER_BAR_WIDTH: f32 = 196.0;
const EMBER_BAR_HEIGHT: f32 = 24.0;
/// Seconds the part a blow took stays white before it drains.
const CHUNK_HOLD_SECONDS: f32 = 0.4;
/// How much of the bar the white part drains per second.
const CHUNK_DRAIN_PER_SECOND: f32 = 0.7;
/// Seconds the green-gold shimmer of a heal lasts.
const SHIMMER_SECONDS: f32 = 0.6;
/// Below this fraction the molten metal seethes.
const SEETHING_BELOW: f32 = GRITTING_FROM;

const MOLTEN: Color = Color::srgb_u8(0xe8, 0x62, 0x2c);
const SEETHE: Color = Color::srgb_u8(0xff, 0xb0, 0x3c);
const HEAL_GLOW: Color = Color::srgb_u8(0xb4, 0xd8, 0x5c);
const CHUNK: Color = theme::PARCHMENT;
const BRASS: Color = Color::srgb_u8(0xbc, 0x8c, 0x58);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (react_to_the_run, show_portrait, show_ember_bar).chain().run_if(in_state(GameState::InRun)),
    );
}

/// The face for a hero at `fraction` of their health.
pub(crate) fn expression(fraction: f32) -> PortraitFace {
    if fraction > CONFIDENT_ABOVE {
        PortraitFace::Confident
    } else if fraction >= FOCUSED_FROM {
        PortraitFace::Focused
    } else if fraction >= GRITTING_FROM {
        PortraitFace::Gritting
    } else {
        PortraitFace::Bloodied
    }
}

/// Whose bust the portrait shows.
pub(crate) fn bust(hero: HeroId) -> PortraitBust {
    match hero {
        HeroId::Warrior => PortraitBust::Warrior,
        HeroId::Ranger => PortraitBust::Ranger,
        HeroId::Emberseer => PortraitBust::Emberseer,
        HeroId::Duelist => PortraitBust::Duelist,
        HeroId::Bastion => PortraitBust::Bastion,
        HeroId::Wyrmcaller => PortraitBust::Wyrmcaller,
    }
}

/// The portrait's moods: the flinch, the blinking and the glint left to show.
#[derive(Component, Debug, Clone, PartialEq)]
pub(crate) struct Portrait {
    bust: PortraitBust,
    ouch: f32,
    glint: f32,
    blink_clock: f32,
    blinks: usize,
}

impl Portrait {
    fn new(bust: PortraitBust) -> Self {
        Self { bust, ouch: 0.0, glint: 0.0, blink_clock: 0.0, blinks: 0 }
    }

    /// Moves the moods on by `dt` seconds.
    fn tick(&mut self, dt: f32) {
        self.ouch = (self.ouch - dt).max(0.0);
        self.glint = (self.glint - dt).max(0.0);
        self.blink_clock += dt;
        let gap = BLINK_GAPS[self.blinks % BLINK_GAPS.len()];
        if self.blink_clock >= gap + BLINK_SECONDS {
            self.blink_clock -= gap + BLINK_SECONDS;
            self.blinks += 1;
        }
    }

    fn blinking(&self) -> bool {
        self.blink_clock >= BLINK_GAPS[self.blinks % BLINK_GAPS.len()]
    }

    /// The frame to show for a hero at `fraction` of their health. The
    /// fallen keep their eyes shut.
    fn frame(&self, fraction: f32, dead: bool) -> usize {
        let face = if self.ouch > 0.0 && !dead { PortraitFace::Ouch } else { expression(fraction) };
        portrait_frame(self.bust, face, dead || self.blinking())
    }

    /// The flinch's sideways shake, in screen pixels.
    fn shake(&self) -> f32 {
        if self.ouch <= 0.0 {
            return 0.0;
        }
        let left = self.ouch / OUCH_SECONDS;
        OUCH_SHAKE * left * (self.ouch * 90.0).sin().signum()
    }
}

/// The gold glint over the portrait's corner.
#[derive(Component)]
struct Glint;

/// The ember bar's memory of recent blows and heals.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct EmberBar {
    /// Whether the bar has seen the hero's health yet. Until it has, the
    /// first look sets the fill straight to it, so a run never opens with
    /// the fill easing up from empty past a white chunk.
    started: bool,
    /// The fraction of health seen last frame.
    last: f32,
    /// The fill shown, easing toward `last`.
    shown: f32,
    /// How far the white part a blow took reaches; never below `shown`, so
    /// only what sticks out past the fill shows white.
    chunk: f32,
    /// Seconds before the white part starts to drain.
    hold: f32,
    /// Seconds of heal shimmer left.
    shimmer: f32,
}

impl EmberBar {
    /// A bar that has not seen the hero's health yet.
    fn unseen() -> Self {
        Self { started: false, last: 1.0, shown: 1.0, chunk: 1.0, hold: 0.0, shimmer: 0.0 }
    }

    #[cfg(test)]
    fn full() -> Self {
        Self { started: true, ..Self::unseen() }
    }

    /// Follows the hero's health, now `fraction`, over `dt` seconds.
    fn step(&mut self, fraction: f32, dt: f32) {
        const NOTICE: f32 = 0.0005;
        if !self.started {
            *self = Self { started: true, last: fraction, shown: fraction, chunk: fraction, ..*self };
        }
        if fraction < self.last - NOTICE {
            // A blow: the fill it took stays white, and each new one holds it longer.
            self.chunk = self.chunk.max(self.shown);
            self.hold = CHUNK_HOLD_SECONDS;
        } else if fraction > self.last + NOTICE {
            // A heal: the white of earlier blows goes, so none shows as the fill rises.
            self.shimmer = SHIMMER_SECONDS;
            self.chunk = self.shown;
            self.hold = 0.0;
        }
        self.last = fraction;
        // The fill eases toward the health, as the other bars do.
        let ease = 1.0 - (-BAR_EASE_RATE * dt).exp();
        self.shown += (fraction - self.shown) * ease;
        if (self.shown - fraction).abs() < 0.002 {
            self.shown = fraction;
        }
        if self.hold > 0.0 {
            self.hold = (self.hold - dt).max(0.0);
        } else {
            self.chunk -= CHUNK_DRAIN_PER_SECOND * dt;
        }
        self.chunk = self.chunk.max(self.shown);
        self.shimmer = (self.shimmer - dt).max(0.0);
    }

    /// The molten colour, `seconds` into the run: green-gold while healing,
    /// seething when low.
    fn color(&self, seconds: f32) -> Color {
        let mut color = MOLTEN;
        if self.last < SEETHING_BELOW && self.last > 0.0 {
            let boil = 0.5 + 0.5 * (seconds * 7.0).sin() * (seconds * 2.3).cos();
            color = color.mix(&SEETHE, 0.6 * boil);
        }
        if self.shimmer > 0.0 {
            let shine = 0.55 + 0.45 * (seconds * 24.0).sin();
            color = color.mix(&HEAL_GLOW, shine * (self.shimmer / SHIMMER_SECONDS).min(1.0));
        }
        color
    }
}

/// The white part of the ember bar.
#[derive(Component)]
struct EmberChunk;
/// The molten fill of the ember bar.
#[derive(Component)]
struct EmberFill;
/// "HP 72/100" inside the bar, and the numbers and language it shows.
#[derive(Component, Default)]
struct EmberText {
    shown: Option<(u32, u32, Lang)>,
}

/// The hero's portrait in its frame, with the glint over its corner.
pub(super) fn portrait(library: &SpriteLibrary, hero: HeroId) -> impl Bundle + use<> {
    let bust = bust(hero);
    let size = library.size(SpriteId::HeroPortraits) * PORTRAIT_SCALE;
    let spark = library.size(SpriteId::Spark) * PORTRAIT_SCALE;
    (
        Node { width: px(size.x), height: px(size.y), flex_shrink: 0.0, ..default() },
        Pickable::IGNORE,
        children![(
            Portrait::new(bust),
            Pickable::IGNORE,
            ImageNode::from_atlas_image(
                library.image(SpriteId::HeroPortraits),
                TextureAtlas {
                    layout: library.layout(SpriteId::HeroPortraits),
                    index: portrait_frame(bust, PortraitFace::Confident, false),
                },
            ),
            Node { width: px(size.x), height: px(size.y), ..default() },
            children![(
                Glint,
                Pickable::IGNORE,
                ImageNode::from_atlas_image(
                    library.image(SpriteId::Spark),
                    TextureAtlas { layout: library.layout(SpriteId::Spark), index: 0 },
                )
                .with_color(theme::XP.with_alpha(0.0)),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(-spark.x / 4.0),
                    top: px(-spark.y / 4.0),
                    width: px(spark.x),
                    height: px(spark.y),
                    ..default()
                },
            )],
        )],
    )
}

/// The ember health bar: a brass-rimmed trough of molten metal, the white
/// part of the latest blows behind it, and the numbers on top.
pub(super) fn ember_bar() -> impl Bundle {
    let fill = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        ..default()
    };
    (
        EmberBar::unseen(),
        Pickable::IGNORE,
        Node {
            width: px(EMBER_BAR_WIDTH),
            height: px(EMBER_BAR_HEIGHT),
            border: px(2).all(),
            border_radius: BorderRadius::all(px(6)),
            overflow: Overflow::clip(),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(theme::NIGHT.with_alpha(0.85)),
        BorderColor {
            top: BRASS.lighter(0.12),
            left: BRASS.lighter(0.12),
            ..BorderColor::all(BRASS.darker(0.12))
        },
        children![
            (EmberChunk, Pickable::IGNORE, fill.clone(), BackgroundColor(CHUNK)),
            (
                EmberFill,
                Pickable::IGNORE,
                fill.clone(),
                BackgroundColor(MOLTEN),
                // The sheen along the top of the molten metal.
                children![(
                    Pickable::IGNORE,
                    Node { width: percent(100), height: percent(30), ..default() },
                    BackgroundColor(SEETHE.with_alpha(0.45)),
                )],
            ),
            (
                Pickable::IGNORE,
                Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..fill },
                children![(
                    label("", font::SMALL, theme::PARCHMENT),
                    text_shadow(font::SMALL),
                    EmberText::default()
                )],
            ),
        ],
    )
}

/// Starts the flinch on each blow the hero takes and the glint on each level-up.
fn react_to_the_run(
    mut hits: MessageReader<DamageApplied>,
    mut level_ups: MessageReader<LeveledUp>,
    mut portrait: Single<&mut Portrait>,
) {
    // Every message is read, so a burst of blows in one frame starts one
    // flinch and leaves none behind to restart it a frame later.
    if hits.read().filter(|hit| hit.victim == ActorKind::Hero && hit.amount > 0.0).count() > 0 {
        portrait.ouch = OUCH_SECONDS;
    }
    if level_ups.read().count() > 0 {
        portrait.glint = GLINT_SECONDS;
    }
}

fn show_portrait(
    time: Res<Time>,
    profile: Res<PlayerProfile>,
    health: Single<&Health, With<Player>>,
    mut portrait: Single<(&mut Portrait, &mut ImageNode, &mut Node), Without<Glint>>,
    mut glint: Single<&mut ImageNode, (With<Glint>, Without<Portrait>)>,
) {
    let (mood, image, node) = &mut *portrait;
    mood.tick(time.delta_secs());
    let frame = mood.frame(health.fraction(), health.is_dead());
    if let Some(atlas) = image.texture_atlas.as_mut()
        && atlas.index != frame
    {
        atlas.index = frame;
    }
    // A flinch shakes the portrait, unless the player turned shaking off or
    // Low graphics quality keeps the HUD still.
    let still = !profile.settings.screen_shake || profile.settings.graphics.is_low();
    let shake = if still { 0.0 } else { mood.shake() };
    if node.left != px(shake) {
        node.left = px(shake);
    }
    let alpha = (mood.glint / GLINT_SECONDS).min(1.0);
    let glow = theme::XP.with_alpha(alpha);
    if glint.color != glow {
        glint.color = glow;
    }
}

fn show_ember_bar(
    time: Res<Time>,
    language: Res<Language>,
    health: Single<&Health, With<Player>>,
    mut bar: Single<&mut EmberBar>,
    mut fill: Single<(&mut Node, &mut BackgroundColor), (With<EmberFill>, Without<EmberChunk>)>,
    mut chunk: Single<&mut Node, (With<EmberChunk>, Without<EmberFill>)>,
    mut text: Single<(&mut Text, &mut EmberText)>,
) {
    // A hero with no maximum health has no fraction to show; keep the last.
    let fraction = health.fraction();
    if fraction.is_finite() {
        bar.step(fraction, time.delta_secs());
    }
    let filled = percent(bar.shown.clamp(0.0, 1.0) * 100.0);
    if fill.0.width != filled {
        fill.0.width = filled;
    }
    let color = bar.color(time.elapsed_secs());
    if fill.1.0 != color {
        fill.1.0 = color;
    }
    let width = percent(bar.chunk.clamp(0.0, 1.0) * 100.0);
    if chunk.width != width {
        chunk.width = width;
    }

    // The words change only when the numbers or the language do.
    let lang = language.0;
    let shown = (health.current().ceil().max(0.0) as u32, health.max().round() as u32, lang);
    let (text, memo) = &mut *text;
    if memo.shown != Some(shown) {
        memo.shown = Some(shown);
        set_text(text, say_with(lang, Key::HudHealth, &[&shown.0, &shown.1]));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;

    use super::*;

    #[test]
    fn the_face_follows_the_health_thresholds() {
        use PortraitFace::*;
        let cases = [
            (1.0, Confident),
            (0.81, Confident),
            (0.8, Focused),
            (0.5, Focused),
            (0.49, Gritting),
            (0.25, Gritting),
            (0.24, Bloodied),
            (0.0, Bloodied),
        ];
        for (fraction, face) in cases {
            assert_eq!(expression(fraction), face, "at {fraction}");
        }
    }

    #[test]
    fn every_hero_has_a_bust_of_their_own() {
        let busts: Vec<_> = HeroId::ALL.iter().map(|hero| bust(*hero)).collect();
        for (i, a) in busts.iter().enumerate() {
            assert!(!busts[i + 1..].contains(a), "{a:?} twice");
        }
    }

    #[test]
    fn a_blow_leaves_a_white_chunk_that_holds_then_drains() {
        let mut bar = EmberBar::full();
        bar.step(0.6, 0.1);
        assert_eq!(bar.chunk, 1.0, "what the blow took shows white");
        for _ in 0..3 {
            bar.step(0.6, 0.1);
        }
        assert_eq!(bar.chunk, 1.0, "and holds for {CHUNK_HOLD_SECONDS} s");
        bar.step(0.6, 0.1);
        bar.step(0.6, 0.1);
        assert!(bar.chunk < 1.0 && bar.chunk > 0.6, "then drains: {}", bar.chunk);
        for _ in 0..20 {
            bar.step(0.6, 0.1);
        }
        assert_eq!(bar.chunk, 0.6, "down to the health left");
    }

    #[test]
    fn blows_in_a_row_add_up_in_one_chunk() {
        let mut bar = EmberBar::full();
        bar.step(0.8, 0.1);
        bar.step(0.8, 0.1);
        bar.step(0.5, 0.1);
        assert_eq!(bar.chunk, 1.0, "the second blow keeps the first one's white");
        assert_eq!(bar.hold, CHUNK_HOLD_SECONDS - 0.1);
    }

    #[test]
    fn healing_shimmers_green_gold_and_hides_no_chunk() {
        let mut bar = EmberBar::full();
        bar.step(0.4, 1.0);
        for _ in 0..30 {
            bar.step(0.4, 0.1);
        }
        let plain = bar.color(0.0);
        bar.step(0.7, 0.05);
        assert_eq!(bar.chunk, bar.shown, "no white behind a heal");
        assert!(bar.shown < 0.7, "while the fill eases up");
        assert!(bar.shimmer > 0.0);
        let healing = bar.color(0.0);
        assert_ne!(plain, healing);
        let glow = |color: Color| color.to_srgba().green;
        assert!(glow(healing) > glow(plain), "greener while healing");
        for _ in 0..10 {
            bar.step(0.7, 0.1);
        }
        assert_eq!(bar.color(0.0), MOLTEN, "and back to molten");
    }

    #[test]
    fn the_portrait_blinks_now_and_then() {
        let mut portrait = Portrait::new(PortraitBust::Warrior);
        let mut blinks = 0;
        let mut was = false;
        for _ in 0..(15.0 / 0.02) as usize {
            portrait.tick(0.02);
            let now = portrait.blinking();
            blinks += usize::from(now && !was);
            was = now;
        }
        assert_eq!(blinks, 4, "four blinks in fifteen seconds");
    }

    struct Run {
        app: App,
        hero: Entity,
    }

    impl Run {
        fn new() -> Self {
            Self::at(100.0)
        }

        /// A run whose hero starts on `health` of 100.
        fn at(health: f32) -> Self {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, StatesPlugin))
                .init_resource::<Assets<Image>>()
                .init_resource::<Assets<TextureAtlasLayout>>()
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.05)))
                .add_plugins((CorePlugin, plugin));
            app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
            let mut life = emberbound_domain::combat::Health::full(100.0);
            life.damage(100.0 - health);
            let hero = app.world_mut().spawn((Player, Health(life))).id();
            let bust = portrait(app.world().resource::<SpriteLibrary>(), HeroId::Bastion);
            app.world_mut().spawn(bust);
            app.world_mut().spawn(ember_bar());
            app.update();
            Run { app, hero }
        }

        fn hurt(&mut self, amount: f32) {
            let world = self.app.world_mut();
            world.get_mut::<Health>(self.hero).unwrap().0.damage(amount);
            world.write_message(DamageApplied {
                target: self.hero,
                victim: ActorKind::Hero,
                amount,
                critical: false,
                position: Vec2::ZERO,
                fatal: false,
            });
        }

        fn frame(&mut self) -> usize {
            let world = self.app.world_mut();
            let mut images = world.query_filtered::<&ImageNode, With<Portrait>>();
            images.single(world).unwrap().texture_atlas.as_ref().unwrap().index
        }

        fn shows(&mut self, face: PortraitFace) -> bool {
            let frame = self.frame();
            [false, true].iter().any(|blink| frame == portrait_frame(PortraitBust::Bastion, face, *blink))
        }

        fn hit(&self) -> DamageApplied {
            DamageApplied {
                target: self.hero,
                victim: ActorKind::Hero,
                amount: 5.0,
                critical: false,
                position: Vec2::ZERO,
                fatal: false,
            }
        }

        fn ouch(&mut self) -> f32 {
            let world = self.app.world_mut();
            world.query::<&Portrait>().single(world).unwrap().ouch
        }

        /// The widths of the fill and of the white chunk, in percent.
        fn widths(&mut self) -> (f32, f32) {
            let world = self.app.world_mut();
            let width = |node: &Node| match node.width {
                Val::Percent(width) => width,
                other => panic!("not a share of the bar: {other:?}"),
            };
            let fill = width(world.query_filtered::<&Node, With<EmberFill>>().single(world).unwrap());
            let chunk = width(world.query_filtered::<&Node, With<EmberChunk>>().single(world).unwrap());
            (fill, chunk)
        }

        /// Whether any white shows past the fill.
        fn white(&mut self) -> bool {
            let (fill, chunk) = self.widths();
            chunk > fill + 0.01
        }

        fn text(&mut self) -> String {
            let world = self.app.world_mut();
            world.query_filtered::<&Text, With<EmberText>>().single(world).unwrap().0.clone()
        }
    }

    #[test]
    fn the_portrait_flinches_at_a_blow_then_shows_how_the_fight_goes() {
        let mut run = Run::new();
        assert!(run.shows(PortraitFace::Confident));
        run.hurt(40.0);
        run.app.update();
        assert!(run.shows(PortraitFace::Ouch), "a wide-eyed flinch");
        for _ in 0..6 {
            run.app.update();
        }
        assert!(run.shows(PortraitFace::Focused), "then a focused face at 60%");
        run.hurt(45.0);
        for _ in 0..8 {
            run.app.update();
        }
        assert!(run.shows(PortraitFace::Bloodied), "bloodied at 15%");
    }

    #[test]
    fn the_flinch_shakes_only_when_the_player_allows_shaking() {
        let shaken = |shake: bool| {
            let mut run = Run::new();
            run.app.world_mut().resource_mut::<PlayerProfile>().settings.screen_shake = shake;
            run.hurt(5.0);
            run.app.update();
            let world = run.app.world_mut();
            let left = world.query_filtered::<&Node, With<Portrait>>().single(world).unwrap().left;
            left != px(0.0)
        };
        assert!(shaken(true));
        assert!(!shaken(false));
    }

    #[test]
    fn a_level_up_glints_gold() {
        let mut run = Run::new();
        let glint = |run: &mut Run| {
            let world = run.app.world_mut();
            world.query_filtered::<&ImageNode, With<Glint>>().single(world).unwrap().color.alpha()
        };
        assert_eq!(glint(&mut run), 0.0);
        run.app.world_mut().write_message(LeveledUp { level: 2 });
        run.app.update();
        assert!(glint(&mut run) > 0.5);
        for _ in 0..20 {
            run.app.update();
        }
        assert_eq!(glint(&mut run), 0.0, "and fades");
    }

    #[test]
    fn the_numbers_sit_inside_the_bar_in_the_players_language() {
        let mut run = Run::new();
        run.hurt(27.5);
        run.app.update();
        assert_eq!(run.text(), "HP 73/100");
        run.app.world_mut().resource_mut::<Language>().0 = Lang::Tr;
        run.app.update();
        assert_eq!(run.text(), "CAN 73/100");
    }

    #[test]
    fn the_white_chunk_shows_what_a_blow_took() {
        let mut run = Run::new();
        run.hurt(50.0);
        run.app.update();
        let world = run.app.world_mut();
        let chunk = world.query_filtered::<&Node, With<EmberChunk>>().single(world).unwrap().width;
        assert_eq!(chunk, percent(100.0));
        for _ in 0..40 {
            run.app.update();
        }
        let world = run.app.world_mut();
        let chunk = world.query_filtered::<&Node, With<EmberChunk>>().single(world).unwrap().width;
        assert_eq!(chunk, percent(50.0), "drained down to the health left");
    }

    #[test]
    fn a_burst_of_blows_starts_one_flinch_and_leaves_none_unread() {
        let mut run = Run::new();
        let hit = run.hit();
        // Written inside the frame, as the gameplay step writes them, so they
        // would still be there to read in the next frame's `Update`.
        run.app.add_systems(
            PreUpdate,
            move |mut blows: MessageWriter<DamageApplied>, mut done: Local<bool>| {
                if !*done {
                    *done = true;
                    blows.write_batch([hit; 4]);
                }
            },
        );
        run.app.update();
        let mut ouch = run.ouch();
        assert!(ouch > 0.0, "the burst starts a flinch");
        let mut flinches = 1;
        for _ in 0..8 {
            run.app.update();
            let now = run.ouch();
            // The flinch only runs down, unless something starts it again.
            flinches += usize::from(now > 0.0 && now >= ouch);
            ouch = now;
        }
        // A blow left unread would be read a frame later and start it again.
        assert_eq!(flinches, 1, "one flinch for the whole burst, none left unread");
        assert_eq!(ouch, 0.0, "and it runs out");
    }

    #[test]
    fn no_white_shows_at_run_start_or_behind_a_heal() {
        for health in [100.0, 60.0, 20.0] {
            let mut run = Run::at(health);
            for _ in 0..10 {
                let (fill, chunk) = run.widths();
                assert!((fill - health).abs() < 0.01, "the fill starts on the hero's {health}%: {fill}");
                assert!(chunk <= fill + 0.01, "and no white shows past it: {chunk}");
                run.app.update();
            }
        }
        let mut run = Run::new();
        run.hurt(60.0);
        for _ in 0..40 {
            run.app.update();
        }
        assert!(!run.white(), "the blow's white has drained");
        run.app.world_mut().get_mut::<Health>(run.hero).unwrap().0.heal(50.0);
        for _ in 0..20 {
            run.app.update();
            assert!(!run.white(), "no white while the fill rises: {:?}", run.widths());
        }
        let (fill, _) = run.widths();
        assert!((fill - 90.0).abs() < 0.01, "the fill reaches the healed health: {fill}");
    }

    #[test]
    fn the_whole_hud_spawns_with_the_portrait_ember_bar_trail_and_dial() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .init_resource::<UiScale>()
            .add_plugins((CorePlugin, crate::widgets::plugin, crate::hud::plugin));
        app.world_mut().spawn((
            Player,
            Health(emberbound_domain::combat::Health::full(100.0)),
            emberbound_core::DashCooldown::default(),
        ));
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        for _ in 0..3 {
            app.update();
        }
        let world = app.world_mut();
        assert_eq!(world.query::<&Portrait>().iter(world).count(), 1);
        assert_eq!(world.query::<&super::super::cooldown::SignatureDial>().iter(world).count(), 1);
        assert_eq!(world.query::<&super::super::xp::XpTrail>().iter(world).count(), 1);
        let text = world.query_filtered::<&Text, With<EmberText>>().single(world).unwrap().0.clone();
        assert_eq!(text, "HP 100/100");
    }
}
