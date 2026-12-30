//! A carousel of cards, shared by the loadout screens (heroes, dragons):
//! the card on show big in the middle under a frame that glows while the
//! carousel has focus, its neighbours either side, a little smaller and
//! softly dimmed, showing just who or what they are in the middle of the
//! card so they read and take a thumb easily, and the rest hidden. The cards slide, wrapping round, when the
//! screen puts another one on show ([`Carousel::on_show`]).
//!
//! The carousel is one adjustable [`MenuItem`]: left/right steps it, and a
//! click or tap on a card steps it by that card's distance from the middle
//! ([`StepBy`]). Its screen fills each card's [`CardBody`] and adds
//! [`slide_cards`] to its own systems, after the ones that step it.

use bevy::prelude::*;
use emberbound_core::PlayerProfile;
use emberbound_domain::profile::TextSize;

use crate::menu::{FocusRing, MenuItem, StepBy};
use crate::theme;

/// The card on show; the side cards are the same, scaled down.
pub const CARD_WIDTH: f32 = 340.0;
pub const CARD_HEIGHT: f32 = 404.0;
/// How far apart the cards' centres sit, in design pixels: the side cards
/// clear the one on show with a gap and peek in from the 960 pixel minimum
/// width's edges; a phone held sideways, wider than that, shows them whole.
const CARD_SPACING: f32 = 362.0;
/// How small and how dim a card one step from the middle is: nearly full
/// size and lightly shaded, so it is a big, readable target (#404).
pub const SIDE_SCALE: f32 = 0.92;
const SIDE_SHADE: f32 = 0.35;
/// Cards further than this many steps from the middle are hidden.
const SHOWN_STEPS: f32 = 1.7;
/// How quickly the carousel catches up with the card on show (higher is
/// snappier).
const SLIDE_RATE: f32 = 12.0;

/// The carousel on screen: how many cards it has, which is on show, and
/// where it is (between two while it slides).
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Carousel {
    len: usize,
    pub on_show: usize,
    position: f32,
}

impl Carousel {
    /// A carousel of `len` cards at rest on `on_show`.
    pub fn new(len: usize, on_show: usize) -> Self {
        Carousel { len, on_show, position: on_show as f32 }
    }

    /// How many steps card `index` is from the middle, either way round.
    fn distance(&self, index: usize) -> f32 {
        wrapped(index as f32 - self.position, self.len as f32)
    }
}

/// A card in the carousel, by its index.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CarouselCard(pub usize);
/// A part of a card shown only while the card is on show (its stats and
/// lines of detail): the cards at the sides leave it out of their layout,
/// so who or what they are sits in the middle of the card, clean and
/// readable on a small screen. A screen's card lays its parts out centred
/// top to bottom for this.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CardDetail;

/// Whether a card `away` steps from the middle shows its details.
fn shows_details(away: f32) -> bool {
    away.abs() < 0.5
}

/// What a card shows, which its screen fills in.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardBody(pub usize);
/// The veil that dims a card away from the middle.
#[derive(Component)]
pub struct CardShade(usize);

/// `x` wrapped into `-n/2..n/2`: the shortest way round a ring of `n`.
fn wrapped(x: f32, n: f32) -> f32 {
    (x + n / 2.0).rem_euclid(n) - n / 2.0
}

/// Spawns a carousel of `carousel`'s cards as the menu item `order`, with
/// `marker` on it and `body` on every [`CardBody`], and puts `carousel` in
/// place. Returns the item, for the screen to place.
pub fn spawn(
    commands: &mut Commands,
    carousel: Carousel,
    order: u32,
    marker: impl Bundle,
    body: impl Bundle + Clone,
) -> Entity {
    commands.insert_resource(carousel);
    // Centred in the carousel, as every card is before it slides.
    let centred = || Node {
        position_type: PositionType::Absolute,
        left: percent(50),
        margin: UiRect::left(px(-CARD_WIDTH / 2.0)),
        width: px(CARD_WIDTH),
        height: px(CARD_HEIGHT),
        border: px(3).all(),
        ..default()
    };
    let spotlight = commands
        .spawn((centred(), BorderColor::all(theme::PANEL_BORDER), ZIndex(100), Pickable::IGNORE))
        .id();
    let cards: Vec<Entity> = (0..carousel.len)
        .map(|index| {
            commands
                .spawn((
                    CarouselCard(index),
                    StepBy(0),
                    centred(),
                    BackgroundColor(theme::PANEL),
                    BorderColor::all(theme::PANEL_BORDER),
                    UiTransform::IDENTITY,
                    ZIndex(0),
                    Visibility::Hidden,
                    children![
                        (
                            CardBody(index),
                            body.clone(),
                            Node { width: percent(100), height: percent(100), ..default() }
                        ),
                        (
                            CardShade(index),
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(0),
                                top: px(0),
                                width: percent(100),
                                height: percent(100),
                                ..default()
                            },
                            BackgroundColor(theme::NIGHT.with_alpha(0.0)),
                            Pickable::IGNORE,
                        ),
                    ],
                ))
                .id()
        })
        .collect();
    commands
        .spawn((
            marker,
            MenuItem { order, adjustable: true },
            crate::menu::EnterGoesOn,
            FocusRing(spotlight),
            Node { width: percent(100), height: px(CARD_HEIGHT), flex_shrink: 0.0, ..default() },
        ))
        .add_children(&cards)
        .add_child(spotlight)
        .id()
}

/// Between a card's lines, in design pixels: closer with the larger small text
/// (#713), so the taller lines still fit the card.
const LINE_GAP: f32 = 6.0;
const TIGHT_GAP: f32 = 2.0;

/// A blurb on a card: room for two lines of small text is kept for it, so cards
/// never change height ([`tighten_cards`]).
#[derive(Component)]
pub struct CardBlurb;

/// Room for a [`CardBlurb`]'s two lines, at Bevy's default line height.
fn blurb_height(large: bool) -> Val {
    px(2.0 * 1.2 * if large { theme::font::SMALL_GROWN } else { theme::font::SMALL })
}

/// Keeps the lines of every card [`LINE_GAP`] or [`TIGHT_GAP`] apart, and as
/// much room for its blurbs as their text needs.
pub(crate) fn tighten_cards(
    profile: Option<Res<PlayerProfile>>,
    bodies: Query<&Children, With<CardBody>>,
    blurbs: Query<Entity, With<CardBlurb>>,
    mut nodes: Query<&mut Node>,
) {
    let large = profile.is_some_and(|profile| profile.settings.text_size == TextSize::Large);
    let gap = px(if large { TIGHT_GAP } else { LINE_GAP });
    for &card in bodies.iter().flatten() {
        if let Ok(mut node) = nodes.get_mut(card)
            && node.row_gap != gap
        {
            node.row_gap = gap;
        }
    }
    let room = blurb_height(large);
    for blurb in &blurbs {
        if let Ok(mut node) = nodes.get_mut(blurb)
            && node.min_height != room
        {
            node.min_height = room;
        }
    }
}

/// Turns the carousel towards the card on show and places every card by
/// how far it is from the middle: the one there full size and lit, its
/// neighbours smaller and dimmed beside it, the rest hidden. A click or tap
/// on a card steps by its distance from the middle.
pub fn slide_cards(
    time: Res<Time>,
    carousel: Option<ResMut<Carousel>>,
    mut cards: Query<(&CarouselCard, &mut StepBy, &mut UiTransform, &mut Visibility, &mut ZIndex)>,
    mut shades: Query<(&CardShade, &mut BackgroundColor)>,
    mut details: Query<(Entity, &mut Node), (With<CardDetail>, Without<CarouselCard>)>,
    parents: Query<&ChildOf>,
    indices: Query<&CarouselCard>,
) {
    let Some(mut carousel) = carousel else { return };
    let ring = carousel.len as f32;
    let gap = carousel.distance(carousel.on_show);
    if gap.abs() < 0.002 {
        // Settle exactly once close, so the cards come to rest.
        if carousel.position != carousel.on_show as f32 {
            carousel.position = carousel.on_show as f32;
        }
    } else {
        let ease = 1.0 - (-SLIDE_RATE * time.delta_secs()).exp();
        carousel.position = (carousel.position + gap * ease).rem_euclid(ring);
    }
    for (card, mut step, mut transform, mut visibility, mut z) in &mut cards {
        let away = carousel.distance(card.0);
        let scale = 1.0 - (1.0 - SIDE_SCALE) * away.abs().min(1.0);
        transform.set_if_neq(UiTransform {
            translation: Val2::px(away * CARD_SPACING, 0.0),
            scale: Vec2::splat(scale),
            ..UiTransform::IDENTITY
        });
        visibility.set_if_neq(if away.abs() < SHOWN_STEPS {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        // The nearer the middle, the more on top.
        z.set_if_neq(ZIndex(10 - (away.abs() * 4.0) as i32));
        step.set_if_neq(StepBy(away.round() as i32));
    }
    for (shade, mut fill) in &mut shades {
        let dim = SIDE_SHADE * carousel.distance(shade.0).abs().min(1.0);
        fill.set_if_neq(BackgroundColor(theme::NIGHT.with_alpha(dim)));
    }
    for (detail, mut node) in &mut details {
        // The card it is in: the nearest card up its ancestors.
        let Some(card) = parents.iter_ancestors(detail).find_map(|up| indices.get(up).ok()) else { continue };
        let display = if shows_details(carousel.distance(card.0)) { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_card_on_show_shows_its_details() {
        assert!(shows_details(0.0) && shows_details(-0.3));
        assert!(!shows_details(1.0) && !shows_details(-0.8));
    }

    #[test]
    fn a_blurb_keeps_room_for_two_lines_at_either_text_size() {
        let mut app = App::new();
        app.init_resource::<PlayerProfile>().add_systems(Update, tighten_cards);
        let blurb = app.world_mut().spawn((CardBlurb, Node::default())).id();
        for (picked, size) in
            [(TextSize::Large, theme::font::SMALL_GROWN), (TextSize::Normal, theme::font::SMALL)]
        {
            app.world_mut().resource_mut::<PlayerProfile>().settings.text_size = picked;
            app.update();
            let Val::Px(room) = app.world().get::<Node>(blurb).unwrap().min_height else { panic!("no room") };
            assert!(room >= 2.0 * size, "{picked:?}: {room}");
        }
    }

    #[test]
    fn distances_wrap_the_shortest_way_round() {
        let carousel = Carousel::new(6, 0);
        assert_eq!(carousel.distance(1), 1.0);
        assert_eq!(carousel.distance(5), -1.0, "the last is left of the first");
        assert_eq!(carousel.distance(3).abs(), 3.0);
        let between = Carousel { position: 5.5, ..carousel };
        assert_eq!(between.distance(0), 0.5);
    }
}
