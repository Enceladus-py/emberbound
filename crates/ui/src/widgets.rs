//! Small reusable UI building blocks: labels, panels, bars and a few
//! generic animations (smooth bars, pulsing text, animated sprite images).

use bevy::prelude::*;
use bevy::ui::UiSystems;
use emberbound_core::{InputMode, Language, PlayerProfile, SpriteId, SpriteLibrary, ViewAngle};
use emberbound_domain::lexicon::{Key, Lang, fill, text, upper};
use emberbound_domain::profile::TextSize;
use emberbound_pixelart::{COIN, EM_PIXELS, UiIcon};

use crate::theme;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Update, (animate_bars, pulse_text, animate_sprite_images, speak_to_device))
        // After every screen has written its lines for the frame, before
        // they are measured and laid out.
        .add_systems(
            PostUpdate,
            (paint_coins, colour_coins, size_small_text).chain().before(UiSystems::Prepare),
        )
        .add_systems(PostUpdate, crate::carousel::tighten_cards.before(UiSystems::Prepare))
        // Once the frame's layout is known: the shrink shows from the next.
        .add_systems(PostUpdate, fit_to_screen.after(UiSystems::Layout));
}

/// The lexicon's text for `key`, in capitals as the pixel font draws it.
pub fn say(lang: Lang, key: Key) -> String {
    upper(lang, text(lang, key))
}

/// [`say`] with the line's placeholders filled by `args`.
pub fn say_with(lang: Lang, key: Key, args: &[&dyn std::fmt::Display]) -> String {
    upper(lang, &fill(lang, key, args))
}

/// The highest a word on the field stands over the hero, in units up the
/// screen: under the boss bar and the clock (#632).
const HIGHEST: f32 = 58.0;
/// The farthest its middle stands to their side: clear of the screen's edges
/// and the objectives.
const ASIDE: f32 = 42.0;

/// Where words about `at` hang, `above` it up the screen, as seen by a hero at
/// `hero`: at `at`, or as near to it as keeps them in sight.
pub(crate) fn in_sight(view: ViewAngle, hero: Vec2, at: Vec2, above: f32) -> Vec2 {
    let away = view.to_screen(at - hero);
    hero + view.to_ground(Vec2::new(away.x.clamp(-ASIDE, ASIDE), away.y.min(HIGHEST - above)))
}

#[cfg(test)]
mod lexicon_tests {
    use emberbound_domain::lexicon::{Key, Lang};
    use emberbound_pixelart::draws;

    use super::say_with;

    #[test]
    fn the_pixel_font_draws_every_line_in_every_language() {
        for lang in Lang::ALL {
            for key in Key::all() {
                // Fill any blanks, as the game always does.
                let line = say_with(lang, key, &[&0, &0, &0, &0, &0]);
                let missing: String = line.chars().filter(|&c| !draws(c)).collect();
                assert!(missing.is_empty(), "{lang:?} {key:?}: no glyph for {missing:?} in {line:?}");
            }
        }
    }
}

/// A line of text in the pixel font.
pub fn label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(text), theme::text_font(size), TextColor(color), Pickable::IGNORE)
}

/// Where a screen's title sits: in the top left corner beside the screen's
/// [`crate::menu::back_button`], out of the flow of the screen's cards and
/// lists, so a phone held sideways has the whole height for them (#340,
/// #403). Every menu screen keeps Back there.
pub fn title_beside_back() -> impl Bundle {
    let left = 20.0 + crate::menu::BACK_CHIP_WIDTH + 16.0;
    (
        crate::notch::Edge::Left(left),
        Node { position_type: PositionType::Absolute, top: px(18), left: px(left), ..default() },
    )
}

/// The room a screen that fills its height leaves at its top for the
/// [`title_beside_back`] and its Back.
pub const TITLE_ROOM: f32 = 52.0;

/// A [`label`] with a hard drop shadow, for text drawn over the world.
pub fn shadowed_label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (label(text, size, color), text_shadow(size))
}

/// The dark patch behind a line of help that lies over the world: its
/// letters must read on snow (#527) and over the camp's stalls (#540).
pub(crate) fn hint_backing() -> impl Bundle {
    (
        Node { padding: UiRect::axes(px(10), px(4)), border_radius: BorderRadius::all(px(6)), ..default() },
        BackgroundColor(theme::NIGHT.with_alpha(theme::HINT_BACKING)),
    )
}

/// A chunky drop shadow one font pixel down and right.
pub fn text_shadow(size: f32) -> TextShadow {
    TextShadow { offset: Vec2::splat(size / EM_PIXELS as f32), color: Color::BLACK.with_alpha(0.8) }
}

/// A [`label`] whose lines are centred and may wrap.
pub fn centered_label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (label(text, size, color), TextLayout::justify(Justify::Center))
}

/// Opaque full-screen column that centres its children: the base of the
/// title and end screens. Its one child should be a [`fit_content`]
/// column, which shrinks as a whole when it would run past the window.
pub fn screen_root() -> impl Bundle {
    (
        FitScreen,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::axes(px(16), px(12)),
            ..default()
        },
        BackgroundColor(theme::NIGHT),
    )
}

/// A screen (or overlay) whose [`FitContent`] child shrinks to fit inside
/// it, padding aside, when it would run past it: a phone held sideways is
/// short, and a long run's summary or a big font must never cut off the
/// title or the buttons (#375).
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct FitScreen;

/// The content of a [`FitScreen`], shrunk as a whole about its centre.
#[derive(Component, Debug, Clone, Copy, Default)]
#[require(UiTransform)]
pub struct FitContent;

/// A centred column of `row_gap` that keeps its natural size, so a
/// [`FitScreen`] around it can see how much room it would need.
pub fn fit_content(row_gap: f32) -> impl Bundle {
    (
        FitContent,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(row_gap),
            flex_shrink: 0.0,
            max_width: percent(100),
            ..default()
        },
    )
}

/// The least a screen is shrunk: below this its text is too small to read,
/// and running past the edge is the lesser harm.
const FIT_SMALLEST: f32 = 0.5;

/// The room content laid out at `size` takes, `overflow` being the extent
/// of what it holds (its [`ComputedNode::content_size`]): a centred child
/// wider than it runs past both sides, but the extent counts one.
pub fn needed_room(size: Vec2, overflow: Vec2) -> Vec2 {
    Vec2::new(size.x.max(2.0 * overflow.x - size.x), size.y.max(overflow.y))
}

/// How much content of `content` size is shrunk to fit in `room`: not at
/// all when it fits.
pub fn fit_scale(room: Vec2, content: Vec2) -> f32 {
    if content.x <= 0.0 || content.y <= 0.0 || room.x <= 0.0 || room.y <= 0.0 {
        return 1.0;
    }
    (room.x / content.x).min(room.y / content.y).clamp(FIT_SMALLEST, 1.0)
}

fn fit_to_screen(
    screens: Query<(&ComputedNode, &Children), With<FitScreen>>,
    mut contents: Query<(&ComputedNode, &mut UiTransform), With<FitContent>>,
) {
    for (screen, children) in &screens {
        let padding = screen.padding.min_inset + screen.padding.max_inset;
        let room = screen.size() - padding;
        for &child in children {
            let Ok((content, mut transform)) = contents.get_mut(child) else { continue };
            // Quantised, so a sub-pixel wobble in the layout never re-renders.
            let needed = needed_room(content.size(), content.content_size());
            let scale = (fit_scale(room, needed) * 200.0).floor() / 200.0;
            if (transform.scale.x - scale).abs() > f32::EPSILON
                || (transform.scale.y - scale).abs() > f32::EPSILON
            {
                transform.scale = Vec2::splat(scale);
            }
        }
    }
}

#[cfg(test)]
mod fit_tests {
    use super::*;

    #[test]
    fn content_that_fits_keeps_its_size() {
        assert_eq!(fit_scale(Vec2::new(1280.0, 720.0), Vec2::new(900.0, 700.0)), 1.0);
    }

    #[test]
    fn content_too_tall_or_wide_shrinks_by_the_tighter_side() {
        let scale = fit_scale(Vec2::new(1000.0, 600.0), Vec2::new(800.0, 800.0));
        assert!((scale - 0.75).abs() < 1e-6);
        let scale = fit_scale(Vec2::new(500.0, 600.0), Vec2::new(800.0, 300.0));
        assert!((scale - 0.625).abs() < 1e-6);
    }

    #[test]
    fn overflow_past_the_content_counts() {
        let size = Vec2::new(800.0, 600.0);
        assert_eq!(needed_room(size, Vec2::new(700.0, 500.0)), size);
        assert_eq!(needed_room(size, Vec2::new(900.0, 700.0)), Vec2::new(1000.0, 700.0));
    }

    #[test]
    fn content_never_shrinks_past_readable() {
        assert_eq!(fit_scale(Vec2::new(100.0, 100.0), Vec2::new(1000.0, 1000.0)), FIT_SMALLEST);
        assert_eq!(fit_scale(Vec2::ZERO, Vec2::new(10.0, 10.0)), 1.0);
    }
}

/// Chunky bordered box. `node` supplies the layout; border width and
/// colours come from the theme.
pub fn panel(node: Node) -> impl Bundle {
    (
        Node { border: px(2).all(), border_radius: BorderRadius::all(px(8)), ..node },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
    )
}

/// A soft, borderless backing for in-run HUD text: dark enough to read
/// over any ground, faint enough to let the world through, and rounded so
/// it sits quietly at the screen's edge instead of framing it.
pub fn scrim(node: Node) -> impl Bundle {
    (
        Node { border_radius: BorderRadius::all(px(10)), ..node },
        // Dark enough to read on over lava and snow.
        BackgroundColor(theme::NIGHT.with_alpha(0.75)),
    )
}

/// A text that reads differently for keyboard and touch players, e.g.
/// "PRESS ENTER" versus "TAP TO START". Spawn it with a [`Text`]; the
/// wording follows [`InputMode`], the [`Language`] and, for lines that name a
/// thumb or a side, left-handed controls ([`Key::for_hand`]).
#[derive(Component, Debug, Clone, Copy)]
pub struct DeviceText {
    pub keyboard: Key,
    /// `None` leaves the text blank for touch players.
    pub touch: Option<Key>,
}

/// A [`label`] whose wording follows the player's device.
pub fn device_label(keyboard: Key, touch: Key, size: f32, color: Color) -> impl Bundle {
    (label("", size, color), DeviceText { keyboard, touch: Some(touch) })
}

fn speak_to_device(
    mode: Res<InputMode>,
    language: Res<Language>,
    profile: Res<PlayerProfile>,
    mut texts: Query<(Ref<DeviceText>, &mut Text)>,
) {
    let changed = mode.is_changed() || language.is_changed() || profile.is_changed();
    for (words, mut text) in &mut texts {
        if changed || words.is_added() {
            let key = match *mode {
                InputMode::Keyboard => Some(words.keyboard),
                InputMode::Touch => words.touch.map(|key| key.for_hand(profile.settings.left_handed)),
            };
            set_text(&mut text, key.map(|key| say(language.0, key)).unwrap_or_default());
        }
    }
}

#[cfg(test)]
mod device_tests {
    use super::*;

    /// The controls' lines name the player's own thumbs, and follow the
    /// left-handed setting as it is switched.
    #[test]
    fn the_controls_hint_follows_the_left_handed_setting() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(InputMode::Touch)
            .insert_resource(Language(Lang::En))
            .init_resource::<PlayerProfile>()
            .add_systems(Update, speak_to_device);
        let hint = app
            .world_mut()
            .spawn(device_label(Key::KeysMove, Key::TouchMove, theme::font::SMALL, theme::PARCHMENT))
            .id();
        let shown = |app: &mut App| {
            app.update();
            app.world().get::<Text>(hint).unwrap().0.clone()
        };
        assert_eq!(shown(&mut app), "LEFT THUMB");
        app.world_mut().resource_mut::<PlayerProfile>().settings.left_handed = true;
        assert_eq!(shown(&mut app), "RIGHT THUMB");
        app.world_mut().resource_mut::<PlayerProfile>().settings.left_handed = false;
        assert_eq!(shown(&mut app), "LEFT THUMB");
    }
}

/// Changes a text only when it differs, sparing the text pipeline a
/// re-layout on every frame.
pub fn set_text(text: &mut Mut<Text>, value: String) {
    if text.0 != value {
        text.0 = value;
    }
}

/// On a label whose line holds the gold [`COIN`]: the line is drawn by
/// [`CoinRun`] spans under it, so the coin can be gold whatever colour the
/// line is. The label's own [`Text`] keeps the whole line, so [`set_text`],
/// and anything else that reads or writes it, works as for any label; it
/// is only set to font size 0, which Bevy leaves out of the layout (and
/// warns about once). Its [`TextColor`] stays the line's colour, which the
/// runs follow. Any label gets this on its own, when its line has a coin.
#[derive(Component, Debug)]
pub struct CoinLine {
    /// The line the runs show.
    shown: String,
    /// The label's real font, which the runs are drawn in.
    font: TextFont,
}

/// One span of a [`CoinLine`]: a run of its text, or its coins.
#[derive(Component, Debug)]
struct CoinRun {
    coin: bool,
}

/// Small text that keeps its size whatever the settings say: a page laid out
/// for it to the letter.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct FixedSize;

/// Draws the smallest text of the screens at the size picked in the settings
/// (#713), a line's spans (its coins among them) included. Whoever writes a label goes on asking for
/// [`font::SMALL`](theme::font::SMALL).
fn size_small_text(
    profile: Option<Res<PlayerProfile>>,
    mut texts: Query<&mut TextFont, (Or<(With<Text>, With<TextSpan>)>, Without<FixedSize>)>,
) {
    let size = profile.map_or(TextSize::Normal, |profile| profile.settings.text_size);
    let (from, to) = match size {
        TextSize::Normal => (theme::font::SMALL_GROWN, theme::font::SMALL),
        TextSize::Large => (theme::font::SMALL, theme::font::SMALL_GROWN),
    };
    for mut font in &mut texts {
        // Looked at without marking it changed, or every line would be laid
        // out anew each frame.
        if matches!(font.font_size, FontSize::Px(size) if size == from) {
            font.font_size = FontSize::Px(to);
        }
    }
}

/// The colour a coin is drawn in on a line of `line`'s colour: always
/// gold, but as see-through as the line, so it fades in and out with it.
pub fn coin_color(line: Color) -> Color {
    theme::XP.with_alpha(line.alpha())
}

/// `line` cut into runs of text and runs of coins, in order, each with
/// whether it is coins.
pub(crate) fn coin_runs(line: &str) -> Vec<(&str, bool)> {
    let mut runs = Vec::new();
    let mut start = 0;
    let mut chars = line.char_indices().peekable();
    while let Some((_, c)) = chars.next() {
        let coin = c == COIN;
        let next = chars.peek().copied();
        if next.is_none_or(|(_, next)| (next == COIN) != coin) {
            let end = next.map_or(line.len(), |(at, _)| at);
            runs.push((&line[start..end], coin));
            start = end;
        }
    }
    runs
}

/// Whether a font is the hidden size a [`CoinLine`]'s label is set to.
fn hidden(font: &TextFont) -> bool {
    matches!(font.font_size, FontSize::Px(size) if size == 0.0)
}

/// Splits each label whose line has come to hold a coin into [`CoinRun`]s,
/// keeps the runs in step when the line or its font changes, and puts a
/// label back as it was when its line no longer holds a coin. Runs are
/// rewritten in place while the line keeps its shape (a count ticking up),
/// and only respawned when it changes.
#[allow(clippy::type_complexity)]
fn paint_coins(
    mut commands: Commands,
    mut labels: Query<
        (Entity, &Text, &mut TextFont, &TextColor, Option<&mut CoinLine>, Option<&Children>),
        (Or<(Changed<Text>, Changed<TextFont>)>, Without<CoinRun>),
    >,
    mut runs: Query<(&mut TextSpan, &mut TextFont, &mut CoinRun), Without<CoinLine>>,
) {
    for (label, text, mut font, color, line, children) in &mut labels {
        let old: Vec<Entity> =
            children.into_iter().flatten().copied().filter(|&child| runs.contains(child)).collect();
        if !text.0.contains(COIN) {
            if let Some(line) = line {
                *font = line.font.clone();
                commands.entity(label).remove::<CoinLine>();
                old.into_iter().for_each(|run| commands.entity(run).despawn());
            }
            continue;
        }
        // A real size written over the hidden one (a new label, or a
        // screen resizing its text) becomes the runs' font.
        let real = (!hidden(&font)).then(|| font.clone());
        if real.is_some() {
            font.font_size = FontSize::Px(0.0);
        }
        let real = match (real, &line) {
            (Some(real), _) => real,
            (None, Some(line)) if line.shown == text.0 => continue,
            (None, Some(line)) => line.font.clone(),
            // Hidden without a line: nothing to draw it in.
            (None, None) => continue,
        };
        let pieces = coin_runs(&text.0);
        if pieces.len() == old.len() {
            for (&run, &(piece, coin)) in old.iter().zip(&pieces) {
                let Ok((mut span, mut span_font, mut kind)) = runs.get_mut(run) else { continue };
                if span.0 != piece {
                    span.0 = piece.to_owned();
                }
                if *span_font != real {
                    *span_font = real.clone();
                }
                if kind.coin != coin {
                    kind.coin = coin;
                }
            }
        } else {
            old.into_iter().for_each(|run| commands.entity(run).despawn());
            for &(piece, coin) in &pieces {
                let tint = if coin { coin_color(color.0) } else { color.0 };
                commands.spawn((
                    TextSpan::new(piece),
                    real.clone(),
                    TextColor(tint),
                    CoinRun { coin },
                    ChildOf(label),
                ));
            }
        }
        match line {
            Some(mut line) => {
                line.shown = text.0.clone();
                line.font = real;
            }
            None => {
                commands.entity(label).insert(CoinLine { shown: text.0.clone(), font: real });
            }
        }
    }
}

/// Colours each [`CoinLine`]'s runs from its label's colour: the text runs
/// in it, the coins in gold at its alpha.
#[allow(clippy::type_complexity)]
fn colour_coins(
    labels: Query<
        (&TextColor, &Children),
        (With<CoinLine>, Or<(Changed<TextColor>, Changed<CoinLine>, Changed<Children>)>),
    >,
    mut runs: Query<(&CoinRun, &mut TextColor), Without<CoinLine>>,
) {
    for (color, children) in &labels {
        for &child in children {
            if let Ok((run, mut tint)) = runs.get_mut(child) {
                let wanted = if run.coin { coin_color(color.0) } else { color.0 };
                if tint.0 != wanted {
                    tint.0 = wanted;
                }
            }
        }
    }
}

/// The filled part of a [`bar`]. Set `target`; the shown width eases to it.
#[derive(Component, Debug, Default)]
pub struct Bar {
    /// Fill to show, `0..=1`.
    pub target: f32,
    shown: f32,
}

/// How quickly bars catch up with their target (higher = snappier).
pub(crate) const BAR_EASE_RATE: f32 = 10.0;

/// A slim rounded trough whose fill is found through `marker` (query
/// `(&mut Bar, &mut BackgroundColor)` with it).
pub fn bar(marker: impl Component, width: Val, height: Val, color: Color) -> impl Bundle {
    (
        Pickable::IGNORE,
        Node { width, height, border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() },
        BackgroundColor(theme::NIGHT.with_alpha(0.85)),
        children![(
            marker,
            Bar::default(),
            Pickable::IGNORE,
            Node { width: percent(0), height: percent(100), ..default() },
            BackgroundColor(color),
        )],
    )
}

fn animate_bars(time: Res<Time>, mut bars: Query<(&mut Bar, &mut Node)>) {
    let ease = 1.0 - (-BAR_EASE_RATE * time.delta_secs()).exp();
    for (mut bar, mut node) in &mut bars {
        let target = bar.target.clamp(0.0, 1.0);
        if (bar.shown - target).abs() < 0.0005 {
            continue;
        }
        bar.shown += (target - bar.shown) * ease;
        if (bar.shown - target).abs() < 0.002 {
            bar.shown = target;
        }
        node.width = percent(bar.shown * 100.0);
    }
}

/// Makes a text breathe between dim and full brightness.
#[derive(Component, Debug)]
pub struct Pulse;

fn pulse_text(time: Res<Time>, mut texts: Query<&mut TextColor, With<Pulse>>) {
    let alpha = 0.35 + 0.65 * (0.5 + 0.5 * (time.elapsed_secs() * 3.2).sin());
    for mut color in &mut texts {
        color.0.set_alpha(alpha);
    }
}

/// Loops the frames of a [`sprite_image`].
#[derive(Component, Debug)]
pub struct SpriteImageAnim {
    frames: usize,
    timer: Timer,
}

/// A game sprite as a UI image, magnified `scale` times and animated at
/// `fps` (the app's nearest-neighbour sampling keeps the pixels crisp).
pub fn sprite_image(library: &SpriteLibrary, id: SpriteId, scale: f32, fps: f32) -> impl Bundle + use<> {
    tinted_sprite_image(library, id, scale, fps, Color::WHITE)
}

/// A [`sprite_image`] with its colours multiplied by `tint` (black makes a
/// silhouette).
pub fn tinted_sprite_image(
    library: &SpriteLibrary,
    id: SpriteId,
    scale: f32,
    fps: f32,
    tint: Color,
) -> impl Bundle + use<> {
    let size = library.size(id) * scale;
    let fps = library.fps(id).unwrap_or(fps);
    (
        ImageNode::from_atlas_image(library.image(id), TextureAtlas { layout: library.layout(id), index: 0 })
            .with_color(tint),
        // Wings reach out over what stands beside it.
        Node {
            width: px(size.x),
            height: px(size.y),
            margin: UiRect::all(px(-library.margin(id) * scale)),
            flex_shrink: 0.0,
            ..default()
        },
        // A figure drawn from every side faces the camera: the frames of
        // its first facing.
        SpriteImageAnim {
            frames: library.cycle(id),
            timer: Timer::from_seconds(1.0 / fps, TimerMode::Repeating),
        },
    )
}

fn animate_sprite_images(time: Res<Time>, mut images: Query<(&mut ImageNode, &mut SpriteImageAnim)>) {
    for (mut image, mut anim) in &mut images {
        if anim.timer.tick(time.delta()).just_finished()
            && let Some(atlas) = image.texture_atlas.as_mut()
        {
            atlas.index = (atlas.index + 1) % anim.frames;
        }
    }
}

/// One of the [`UiIcon`]s, magnified `scale` times and tinted `tint` (they
/// are drawn in white and greys, so the tint is their colour).
pub fn ui_icon(library: &SpriteLibrary, icon: UiIcon, scale: f32, tint: Color) -> impl Bundle + use<> {
    let size = library.size(SpriteId::UiIcons) * scale;
    (
        ImageNode::from_atlas_image(
            library.image(SpriteId::UiIcons),
            TextureAtlas { layout: library.layout(SpriteId::UiIcons), index: icon as usize },
        )
        .with_color(tint),
        Node { width: px(size.x), height: px(size.y), flex_shrink: 0.0, ..default() },
        Pickable::IGNORE,
    )
}

/// `mm:ss` for a duration in seconds.
pub fn clock(seconds: f32) -> String {
    let total = seconds.max(0.0) as u32;
    format!("{:02}:{:02}", total / 60, total % 60)
}

#[cfg(test)]
mod coin_tests {
    use bevy::prelude::*;
    use emberbound_pixelart::COIN;

    use super::{
        CoinLine, CoinRun, coin_color, coin_runs, colour_coins, hidden, label, paint_coins, set_text,
    };
    use crate::theme;

    #[test]
    fn a_line_is_cut_at_its_coins() {
        assert_eq!(coin_runs("UNLOCK ¤2500"), [("UNLOCK ", false), ("¤", true), ("2500", false)]);
        assert_eq!(coin_runs("¤250"), [("¤", true), ("250", false)]);
        assert_eq!(coin_runs("+¤20 AND ¤¤"), [("+", false), ("¤", true), ("20 AND ", false), ("¤¤", true)]);
        assert_eq!(coin_runs("NO COIN"), [("NO COIN", false)]);
        assert!(coin_runs("").is_empty());
        assert_eq!(COIN, emberbound_domain::lexicon::COIN, "the lexicon writes the coin the font draws");
    }

    #[test]
    fn the_coin_is_gold_and_fades_with_its_line() {
        assert_eq!(coin_color(theme::MUTED), theme::XP);
        assert_eq!(coin_color(theme::PARCHMENT.with_alpha(0.25)), theme::XP.with_alpha(0.25));
    }

    /// The line to show, written with `set_text` every frame as screens do.
    #[derive(Resource)]
    struct Line(String);

    #[derive(Component)]
    struct Shown;

    fn write_line(line: Res<Line>, mut texts: Query<&mut Text, With<Shown>>) {
        for mut text in &mut texts {
            set_text(&mut text, line.0.clone());
        }
    }

    fn app(line: &str, color: Color) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Line(line.to_owned()))
            .add_systems(Update, (write_line, (paint_coins, colour_coins).chain()).chain());
        let label = app.world_mut().spawn((label(line, 16.0, color), Shown)).id();
        app.update();
        (app, label)
    }

    /// The label's runs: their text, colour and entity.
    fn runs(app: &mut App, label: Entity) -> Vec<(String, Color, Entity)> {
        let children: Vec<Entity> =
            app.world().get::<Children>(label).map(|c| c.iter().collect()).unwrap_or_default();
        children
            .into_iter()
            .filter_map(|run| {
                let span = app.world().get::<TextSpan>(run)?;
                Some((span.0.clone(), app.world().get::<TextColor>(run)?.0, run))
            })
            .collect()
    }

    fn shown(runs: &[(String, Color, Entity)]) -> Vec<(&str, Color)> {
        runs.iter().map(|(text, color, _)| (text.as_str(), *color)).collect()
    }

    #[test]
    fn a_line_with_a_coin_draws_the_coin_gold_and_keeps_its_text_whole() {
        let (mut app, label) = app("UNLOCK ¤2500", theme::MUTED);
        let painted = runs(&mut app, label);
        assert_eq!(
            shown(&painted),
            [("UNLOCK ", theme::MUTED), ("¤", theme::XP), ("2500", theme::MUTED)],
            "the coin gold, the rest in the line's colour"
        );
        assert_eq!(app.world().get::<Text>(label).unwrap().0, "UNLOCK ¤2500", "the label keeps its line");
        assert!(hidden(app.world().get::<TextFont>(label).unwrap()), "drawn by the runs alone");
        let font = app.world().get::<TextFont>(painted[0].2).unwrap();
        assert_eq!(font, &theme::text_font(16.0), "the runs in the label's own font");

        // The same line written again every frame: nothing is touched.
        app.update();
        app.update();
        let mut changed = app.world_mut().query_filtered::<(), Or<(Changed<TextSpan>, Changed<TextFont>)>>();
        assert_eq!(changed.iter(app.world()).count(), 0, "no re-layout while the line holds");
        assert_eq!(runs(&mut app, label), painted, "nor respawned");
    }

    #[test]
    fn a_changing_count_rewrites_the_runs_in_place() {
        let (mut app, label) = app("YOU HAVE ¤340", theme::XP);
        let before: Vec<Entity> = runs(&mut app, label).into_iter().map(|run| run.2).collect();
        app.world_mut().resource_mut::<Line>().0 = "YOU HAVE ¤140".to_owned();
        app.update();
        let after = runs(&mut app, label);
        assert_eq!(after.iter().map(|run| run.0.as_str()).collect::<Vec<_>>(), ["YOU HAVE ", "¤", "140"]);
        assert_eq!(after.iter().map(|run| run.2).collect::<Vec<_>>(), before, "the same spans");

        app.world_mut().resource_mut::<Line>().0 = "+¤5 AND +¤6".to_owned();
        app.update();
        let reshaped: Vec<String> = runs(&mut app, label).into_iter().map(|run| run.0).collect();
        assert_eq!(reshaped, ["+", "¤", "5 AND +", "¤", "6"]);
    }

    #[test]
    fn the_runs_follow_the_line_colour_and_its_fade() {
        let (mut app, label) = app("REVIVE ¤200", theme::PARCHMENT);
        app.world_mut().get_mut::<TextColor>(label).unwrap().0 = theme::MOSS.with_alpha(0.4);
        app.update();
        assert_eq!(
            shown(&runs(&mut app, label)),
            [
                ("REVIVE ", theme::MOSS.with_alpha(0.4)),
                ("¤", theme::XP.with_alpha(0.4)),
                ("200", theme::MOSS.with_alpha(0.4))
            ]
        );
    }

    #[test]
    fn a_line_that_loses_its_coin_is_a_plain_label_again() {
        let (mut app, label) = app("¤250", theme::XP);
        app.world_mut().resource_mut::<Line>().0 = "MAXED".to_owned();
        app.update();
        assert!(runs(&mut app, label).is_empty());
        assert!(app.world().get::<CoinLine>(label).is_none());
        assert_eq!(app.world().get::<TextFont>(label).unwrap(), &theme::text_font(16.0));
        let mut runs = app.world_mut().query::<&CoinRun>();
        assert_eq!(runs.iter(app.world()).count(), 0, "its runs are gone");
    }

    #[test]
    fn a_new_size_for_the_label_is_taken_by_its_runs() {
        let (mut app, label) = app("¤250", theme::XP);
        *app.world_mut().get_mut::<TextFont>(label).unwrap() = theme::text_font(32.0);
        app.update();
        let painted = runs(&mut app, label);
        assert_eq!(app.world().get::<TextFont>(painted[1].2).unwrap(), &theme::text_font(32.0));
        assert!(hidden(app.world().get::<TextFont>(label).unwrap()));
    }
}

#[cfg(test)]
mod sight_tests {
    use super::*;

    #[test]
    fn words_on_the_field_stay_in_sight() {
        let (view, hero) = (ViewAngle::ISOMETRIC, Vec2::new(300.0, -40.0));
        let seen = |x: f32, y: f32| {
            let at = hero + view.to_ground(Vec2::new(x, y));
            view.to_screen(in_sight(view, hero, at, 30.0) - hero)
        };
        for ((x, y), kept) in [
            ((10.0, 20.0), Vec2::new(10.0, 20.0)),
            ((30.0, 90.0), Vec2::new(30.0, HIGHEST - 30.0)),
            ((-400.0, -90.0), Vec2::new(-ASIDE, -90.0)),
        ] {
            assert!((seen(x, y) - kept).length() < 0.01, "{x} {y}");
        }
    }
}

#[cfg(test)]
mod text_size_tests {
    use super::*;
    use crate::theme::font;

    /// Larger small text (#713) grows the small lines, those with coins too,
    /// leaves the others, and goes back.
    #[test]
    fn only_the_small_text_grows_and_it_goes_back() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<PlayerProfile>()
            .add_systems(Update, (paint_coins, colour_coins, size_small_text).chain());
        let [small, body] = [font::SMALL, font::BODY]
            .map(|size| app.world_mut().spawn(label("A line", size, theme::MUTED)).id());
        app.world_mut().spawn(label("+5 \u{a4}", font::SMALL, theme::MUTED));
        for (picked, wanted) in [(TextSize::Large, font::SMALL_GROWN), (TextSize::Normal, font::SMALL)] {
            app.world_mut().resource_mut::<PlayerProfile>().settings.text_size = picked;
            app.update();
            app.update();
            let size = |at: Entity| app.world().get::<TextFont>(at).unwrap().font_size;
            assert_eq!((size(small), size(body)), (FontSize::Px(wanted), FontSize::Px(font::BODY)));
            let mut runs = app.world_mut().query_filtered::<&TextFont, With<CoinRun>>();
            assert!(runs.iter(app.world()).count() > 0, "the coin line is cut in runs");
            assert!(runs.iter(app.world()).all(|run| run.font_size == FontSize::Px(wanted)));
        }
    }
}
