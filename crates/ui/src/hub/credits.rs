//! The credits in the sky (#447): when the hero stands on the cliff at the end
//! of the camp's path, who made the game is written among the stars, its
//! pixels lighting up one by one as stars come out, and goes dark again as
//! they walk back. The camp's buttons and its wallet stand aside meanwhile.
//!
//! The words are drawn with the pixel font into a small picture, shown whole
//! screen pixels to a font pixel, and only redrawn while they change.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use emberbound_core::{GameState, Language, PlayerProfile, RunSetup, Tuning};
use emberbound_domain::lexicon::{Key, Lang, upper};
use emberbound_pixelart::{Canvas, draw_text, thanks_name};

use super::CampHero;
use crate::widgets::say;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Hearth), write.in_set(RunSetup::Spawn)).add_systems(
        Update,
        (come_out, fit, stand_aside).chain().after(super::show_bubble).run_if(in_state(GameState::Hearth)),
    );
}

/// Seconds the words take to come out, and to go again.
const COME_OUT: f32 = 2.4;
const GO: f32 = 0.7;
/// How often a second their pixels twinkle, and one in how many does.
const TWINKLE_HZ: f32 = 5.0;
const TWINKLES: u32 = 26;
/// How much of the screen's width the large line takes at most, and how much
/// of its height each of its rows of pixels.
const WIDE: f32 = 0.76;
const TALL: f32 = 0.0145;
/// How large the small line is to the large one, and how far down the screen
/// the two begin.
const SMALLER: f32 = 0.55;
const DOWN: f32 = 0.09;

const GOLD: [u8; 4] = [255, 236, 178, 255];
const PALE: [u8; 4] = [190, 214, 255, 255];
/// Between the thanks and the name they go to, and how far down that name's
/// line the words begin, so that both stand on the same row.
const APART: i32 = 7;
const LOWER: i32 = 7;
const FLARE: [u8; 4] = [255; 4];
/// The night drawn round each letter, so no star runs into it.
const NIGHT: [u8; 4] = [14, 17, 42, 190];

/// One line of the credits.
#[derive(Component, Debug)]
struct Line {
    /// Its words in their colours, a pixel of the canvas for each of the font.
    words: Canvas,
    scale: f32,
    image: Handle<Image>,
    /// What it shows now: how far it has come out, and the twinkle's step.
    drawn: (f32, u32),
}

/// How far the credits have come out: 0 hidden, 1 in full.
#[derive(Component, Debug, Default)]
struct Sky(f32);

/// Part of the camp's screen that stands aside for the sky.
#[derive(Component, Debug)]
pub(super) struct Chrome;

/// Each line, large then small: who made the game, then the thanks with the
/// name they go to in its own lettering.
fn lines(lang: Lang) -> [Canvas; 2] {
    let words = |key, color| draw_text(&upper(lang, &say(lang, key)), color);
    let (thanks, name) = (words(Key::CreditsThanks, PALE), thanks_name());
    let left = thanks.width() as i32 + APART;
    let mut line = Canvas::new(left as u32 + name.width(), name.height());
    line.blit(&thanks, 0, LOWER);
    line.blit(&name, left, 0);
    [words(Key::CreditsAuthor, GOLD), line]
}

/// Readies the credits, unseen.
fn write(mut commands: Commands, language: Res<Language>, mut images: ResMut<Assets<Image>>) {
    commands
        .spawn((
            Sky::default(),
            DespawnOnExit(GameState::Hearth),
            Visibility::Hidden,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                top: percent(DOWN * 100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|sky| {
            for (words, scale) in lines(language.0).into_iter().zip([1.0, SMALLER]) {
                // A pixel to spare all round, for the night about it.
                let size =
                    Extent3d { width: words.width() + 2, height: words.height() + 2, ..Default::default() };
                let mut image = Image::new_fill(
                    size,
                    TextureDimension::D2,
                    &[0; 4],
                    TextureFormat::Rgba8UnormSrgb,
                    RenderAssetUsages::default(),
                );
                image.sampler = ImageSampler::nearest();
                let image = images.add(image);
                sky.spawn((
                    Line { words, scale, image: image.clone(), drawn: (0.0, 0) },
                    ImageNode::new(image),
                    Node::default(),
                    Pickable::IGNORE,
                ));
            }
        });
}

/// A steady number for a pixel.
fn roll(x: i32, y: i32, salt: u32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77) ^ salt;
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n ^ (n >> 13)
}

/// Draws `words` into `data`, `out` of the way out (0 to 1): each pixel comes
/// at its own time, flaring white, then settles to its colour.
fn draw(words: &Canvas, out: f32, twinkle: u32, data: &mut [u8]) {
    let (w, h) = (words.width() as i32 + 2, words.height() as i32 + 2);
    // How long ago a pixel of the letters came out; below zero, not yet.
    let age = |x: i32, y: i32| {
        (words.get(x - 1, y - 1)[3] > 0)
            .then(|| out * (1.0 + FLARES) - (roll(x, y, 1) % 1000) as f32 / 1000.0)
            .filter(|&age| age > 0.0)
    };
    for (index, pixel) in data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (index as i32 % w, index as i32 / w);
        debug_assert!(y < h);
        *pixel = match age(x, y) {
            Some(age) => {
                let flare = age < FLARES || (twinkle > 0 && roll(x, y, twinkle).is_multiple_of(TWINKLES));
                if flare { FLARE } else { words.get(x - 1, y - 1) }
            }
            None if (-1..=1).any(|dx| (-1..=1).any(|dy| age(x + dx, y + dy).is_some())) => NIGHT,
            None => [0; 4],
        };
    }
}

/// How long a pixel flares as it comes out, as a share of the whole.
const FLARES: f32 = 0.14;

/// The words come out while the hero is on the cliff, and go as they leave.
fn come_out(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: Res<CampHero>,
    profile: Res<PlayerProfile>,
    mut images: ResMut<Assets<Image>>,
    sky: Single<(&mut Sky, &mut Visibility)>,
    mut lines: Query<&mut Line>,
) {
    let (mut sky, mut visibility) = sky.into_inner();
    let there = hero.at.is_some_and(|at| tuning.hub.trail.on_ledge(at));
    let step = time.delta_secs().min(0.1);
    let out = (sky.0 + if there { step / COME_OUT } else { -step / GO }).clamp(0.0, 1.0);
    if sky.0 != out {
        sky.0 = out;
    }
    visibility.set_if_neq(if out > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
    if out == 0.0 {
        return;
    }
    // On Low graphics quality they shine steadily.
    let low = profile.settings.graphics.is_low();
    let twinkle = if low { 0 } else { 1 + (time.elapsed_secs() * TWINKLE_HZ) as u32 };
    for mut line in &mut lines {
        if line.drawn == (out, twinkle) {
            continue;
        }
        line.drawn = (out, twinkle);
        if let Some(mut image) = images.get_mut(&line.image)
            && let Some(data) = image.data.as_mut()
        {
            draw(&line.words, out, twinkle, data);
        }
    }
}

/// How many of the screen's own pixels a font pixel of the large line and of
/// the small one take, for lines `wide` font pixels long on a screen of `size`.
fn cells(size: Vec2, wide: [f32; 2]) -> [f32; 2] {
    let fits = |wide: f32| (size.x * WIDE / wide.max(1.0)).floor();
    let large = fits(wide[0]).min((size.y * TALL).round()).max(1.0);
    [large, (large * SMALLER).round().min(fits(wide[1])).max(1.0)]
}

/// Sizes the lines to the screen, in whole pixels of it.
fn fit(
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui_scale: Option<Res<UiScale>>,
    mut lines: Query<(&Line, &mut Node)>,
) {
    let Ok(window) = window.single() else { return };
    let mut wide = [0.0; 2];
    for (line, _) in &lines {
        wide[usize::from(line.scale < 1.0)] = line.words.width() as f32 + 2.0;
    }
    let cells = cells(window.physical_size().as_vec2(), wide);
    let to_ui = 1.0 / (window.scale_factor() * ui_scale.map_or(1.0, |scale| scale.0)).max(0.01);
    for (line, mut node) in &mut lines {
        let cell = cells[usize::from(line.scale < 1.0)] * to_ui;
        let size = Vec2::new(line.words.width() as f32 + 2.0, line.words.height() as f32 + 2.0) * cell;
        if (node.width, node.height) != (px(size.x), px(size.y)) {
            (node.width, node.height) = (px(size.x), px(size.y));
        }
    }
}

/// The camp's buttons, wallet and hint stand aside while the sky speaks.
/// Taken out of the layout rather than hidden: a hidden button still takes a
/// tap on the empty sky where it was.
fn stand_aside(sky: Single<&Sky>, mut chrome: Query<&mut Node, With<Chrome>>) {
    let display = if sky.0 > 0.0 { Display::None } else { Display::Flex };
    for mut node in &mut chrome {
        if node.display != display {
            node.display = display;
        }
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::hub::HubTable;

    use super::*;

    /// Both lines fit beside each other's margins, on the smallest phone and
    /// on a large screen, in both languages, and stay above the hero.
    #[test]
    fn the_credits_fit_every_screen_above_the_hero() {
        for lang in Lang::ALL {
            let lines = lines(lang);
            let wide = lines.each_ref().map(|line| line.width() as f32 + 2.0);
            let tall = lines.each_ref().map(|line| line.height() as f32 + 2.0);
            for size in [(568, 320), (640, 360), (844, 390), (1280, 720), (2532, 1170), (3440, 1440)] {
                let size = Vec2::new(size.0 as f32, size.1 as f32);
                let [large, small] = cells(size, wide);
                assert!(
                    large * wide[0] <= size.x * 0.8 && small * wide[1] <= size.x * 0.8,
                    "{lang:?} {size}"
                );
                assert!(large > small && small >= 1.0, "{lang:?} {size}: {large}, {small}");
                let bottom = size.y * DOWN + large * tall[0] + small * tall[1];
                assert!(bottom < size.y * 0.42, "{lang:?} {size}: down to {bottom}");
            }
        }
    }

    #[test]
    fn the_names_are_the_same_in_both_languages() {
        let name = thanks_name();
        for lang in Lang::ALL {
            assert!(say(lang, Key::CreditsAuthor).ends_with("BERAT DALSUNA"), "{lang:?}");
            let [_, thanks] = lines(lang);
            let left = (thanks.width() - name.width()) as i32;
            let drawn = |x: i32, y: i32| thanks.get(left + x, y) == name.get(x, y);
            let whole = (0..name.height() as i32).all(|y| (0..name.width() as i32).all(|x| drawn(x, y)));
            assert!(whole, "{lang:?}");
        }
    }

    #[test]
    fn letters_light_up_pixel_by_pixel() {
        let words = draw_text("Ala", GOLD);
        let ink = (0..10).flat_map(|y| (0..40).map(move |x| (x, y))).filter(|&(x, y)| words.get(x, y)[3] > 0);
        let ink = ink.count();
        let lit = |out: f32| {
            let mut data = vec![0; ((words.width() + 2) * (words.height() + 2) * 4) as usize];
            draw(&words, out, 0, &mut data);
            data.as_chunks::<4>().0.iter().filter(|pixel| pixel[3] == 255).count()
        };
        assert_eq!((lit(0.0), lit(1.0)), (0, ink));
        assert!((1..ink).contains(&lit(0.4)) && lit(0.4) < lit(0.7));
    }

    /// Out on the cliff the words come out and the buttons stand aside; back
    /// on the path it is the camp again.
    #[test]
    fn the_credits_show_on_the_cliff_alone() {
        let mut app = super::super::tests::app();
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(50),
        ));
        let shown = |app: &mut App| {
            (0..80).for_each(|_| app.update());
            let mut chrome = app.world_mut().query_filtered::<&Node, With<Chrome>>();
            let aside = chrome.iter(app.world()).all(|node| node.display == Display::None);
            let any = chrome.iter(app.world()).any(|node| node.display == Display::None);
            assert_eq!(aside, any, "all or none");
            (app.world_mut().query::<&Sky>().single(app.world()).unwrap().0, aside)
        };
        assert_eq!(shown(&mut app), (0.0, false));
        let trail = HubTable::shipped().trail;
        app.world_mut().resource_mut::<CampHero>().at = Some(trail.ledge);
        assert_eq!(shown(&mut app), (1.0, true));
        app.world_mut().resource_mut::<CampHero>().at = Some(trail.path[2]);
        assert_eq!(shown(&mut app), (0.0, false));
    }
}
