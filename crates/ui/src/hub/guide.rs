//! The newcomers' guide, over the camp: the opening story the first time the
//! camp opens, a card on which each of its people introduces themselves the
//! first time they are talked to, and the guide's pages, from the button
//! beside Settings. While one is open the hero stands still. The rules and
//! what a player has seen are `emberbound_domain::guide`, the words the
//! lexicon's.

use bevy::prelude::*;
use emberbound_core::{GameState, Language, MenuInput, PlayerProfile, Tuning};
use emberbound_domain::guide::{STORY_PAGES, Topic};
use emberbound_domain::hub::{NpcId, PlaceId};
use emberbound_domain::lexicon::{Key, Lang};

use crate::menu::{MenuFocus, MenuItem, MenuPressed, button};
use crate::theme::{self, font};
use crate::widgets::{label, say, say_with, text_shadow};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<CampGuide>()
        .add_systems(
            Update,
            (turn.before(super::choose), (lay_out, show_marks).after(super::walk))
                .run_if(in_state(GameState::Hearth)),
        )
        .add_systems(
            PostUpdate,
            keep_page_focused.after(super::keep_talk_focused).run_if(in_state(GameState::Hearth)),
        );
}

/// The ink the pages are written in, and the paler one round them.
const INK: Color = Color::srgb_u8(0x3a, 0x24, 0x22);
const FADED_INK: Color = Color::srgb_u8(0x7c, 0x5a, 0x48);
const PAGE_WIDTH: f32 = 760.0;
const STORY_HEIGHT: f32 = 340.0;
const TOPIC_HEIGHT: f32 = 470.0;
const TAB_WIDTH: f32 = 220.0;
const BUTTON_WIDTH: f32 = 200.0;

/// A page that can lie open over the camp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuidePage {
    Story(u8),
    Meet(NpcId),
    Topic(Topic),
}

/// The page open over the camp, if any.
#[derive(Resource, Debug, Default)]
pub struct CampGuide {
    pub open: Option<GuidePage>,
    /// One was open as the frame began, so its presses are not the camp's.
    busy: bool,
}

impl CampGuide {
    /// Whether the camp's own buttons and the hero's feet rest.
    pub(super) fn holds(&self) -> bool {
        self.busy || self.open.is_some()
    }
}

/// What a button on a page does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Turn {
    /// To the next page of the story, or away with the last one.
    On,
    Close,
    Open(GuidePage),
}

/// The page on the screen, and its button that Enter presses first.
#[derive(Component)]
struct Sheet(GuidePage);
#[derive(Component)]
struct Main;

/// The "!" over someone not met yet, or over a sign that leads to one.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Npc(NpcId),
    Place(PlaceId),
}

/// The mark itself, `up` percent over the foot of what it is on.
pub(super) fn mark(of: Mark, up: f32) -> impl Bundle {
    (
        of,
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            bottom: percent(up),
            width: px(200),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
        children![(label("!", font::TITLE, theme::XP), text_shadow(font::TITLE))],
    )
}

fn show_marks(tuning: Res<Tuning>, profile: Res<PlayerProfile>, mut marks: Query<(&Mark, &mut Visibility)>) {
    for (&mark, mut visibility) in &mut marks {
        let news = match mark {
            Mark::Npc(npc) => !profile.guide.knows(npc),
            Mark::Place(place) => {
                tuning.hub.people_in(place, profile.camp_runs()).any(|npc| !profile.guide.knows(npc))
            }
        };
        visibility.set_if_neq(if news { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Turns the pages: by their buttons, E, or the back input, which closes.
fn turn(
    mut pressed: MessageReader<MenuPressed>,
    buttons: Query<&Turn>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    intent: Res<MenuInput>,
    mut guide: ResMut<CampGuide>,
    mut profile: ResMut<PlayerProfile>,
) {
    let busy = guide.open.is_some();
    if guide.busy != busy {
        guide.busy = busy;
    }
    let mut turned = pressed.read().filter_map(|press| buttons.get(press.item).ok()).last().copied();
    let Some(page) = guide.open else { return };
    if intent.back {
        turned = Some(Turn::Close);
    } else if keys.is_some_and(|keys| keys.just_pressed(KeyCode::KeyE))
        && !matches!(page, GuidePage::Topic(_))
    {
        turned = Some(Turn::On);
    }
    let Some(turned) = turned else { return };
    let next = match (turned, page) {
        (Turn::Open(next), _) => Some(next),
        (Turn::On, GuidePage::Story(at)) if at + 1 < STORY_PAGES => Some(GuidePage::Story(at + 1)),
        _ => None,
    };
    if next.is_none() {
        match page {
            GuidePage::Story(_) if !profile.guide.story => profile.guide.story = true,
            GuidePage::Meet(npc) => _ = profile.guide.meet(npc),
            _ => {}
        }
    }
    guide.open = next;
}

/// Lays the open page over the camp, and takes the one before away.
fn lay_out(
    mut commands: Commands,
    guide: Res<CampGuide>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    sheets: Query<(Entity, &Sheet)>,
) {
    if sheets.iter().next().map(|(_, sheet)| sheet.0) == guide.open {
        return;
    }
    for (sheet, _) in &sheets {
        commands.entity(sheet).despawn();
    }
    let Some(page) = guide.open else { return };
    let lang = language.0;
    commands
        .spawn((
            Sheet(page),
            DespawnOnExit(GameState::Hearth),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(16),
                ..default()
            },
            BackgroundColor(theme::NIGHT.with_alpha(0.72)),
            GlobalZIndex(theme::z::TUTORIAL),
        ))
        .with_children(|root| match page {
            GuidePage::Story(at) => {
                let last = at + 1 == STORY_PAGES;
                root.spawn(column()).with_children(|side| {
                    let title = say(lang, Key::StoryTitle(at));
                    side.spawn(parchment(title, say(lang, Key::StoryText(at)), STORY_HEIGHT));
                    side.spawn(row()).with_children(|row| {
                        if !last {
                            let skip = button(101, say(lang, Key::GuideSkip), font::BODY, BUTTON_WIDTH);
                            row.spawn((Turn::Close, skip));
                        }
                        let count = say_with(lang, Key::GuidePage, &[&(at + 1), &STORY_PAGES]);
                        row.spawn((label(count, font::BODY, theme::PARCHMENT), text_shadow(font::BODY)));
                        let on = if last { Key::GuideDone } else { Key::GuideNext };
                        row.spawn((Turn::On, Main, button(100, say(lang, on), font::BODY, BUTTON_WIDTH)));
                    });
                });
            }
            GuidePage::Meet(npc) => {
                root.spawn(column()).with_children(|side| {
                    let title = say(lang, Key::NpcName(npc));
                    side.spawn(parchment(title, say(lang, Key::NpcIntroduction(npc)), 0.0));
                    let on = say(lang, Key::GuideDone);
                    side.spawn((Turn::On, Main, button(100, on, font::BODY, BUTTON_WIDTH)));
                });
            }
            GuidePage::Topic(topic) => {
                let runs = profile.camp_runs();
                root.spawn(Node { row_gap: px(6), ..column() }).with_children(|tabs| {
                    let story = button(110, say(lang, Key::GuideStory), font::BODY, TAB_WIDTH);
                    tabs.spawn((Turn::Open(GuidePage::Story(0)), story));
                    for (index, each) in Topic::ALL.into_iter().enumerate() {
                        let color = match (each == topic, each.open(runs)) {
                            (true, _) => theme::EMBER,
                            (_, true) => theme::PARCHMENT,
                            _ => theme::MUTED,
                        };
                        tabs.spawn(tab(each, 111 + index as u32, say(lang, Key::GuideTitle(each)), color));
                    }
                });
                root.spawn(column()).with_children(|side| {
                    let text = if topic.open(runs) {
                        say(lang, Key::GuideText(topic))
                    } else {
                        say_with(lang, Key::GuideLater, &[&(topic.after_runs() - runs)])
                    };
                    side.spawn(parchment(say(lang, Key::GuideTitle(topic)), text, TOPIC_HEIGHT));
                    let back = say(lang, Key::Back);
                    side.spawn((Turn::Close, Main, button(130, back, font::BODY, BUTTON_WIDTH)));
                });
            }
        });
}

fn column() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(14),
        ..default()
    }
}

fn row() -> Node {
    Node { align_items: AlignItems::Center, column_gap: px(24), ..default() }
}

fn tab(topic: Topic, order: u32, title: String, color: Color) -> impl Bundle {
    (
        Turn::Open(GuidePage::Topic(topic)),
        MenuItem { order, adjustable: false },
        Node {
            width: px(TAB_WIDTH),
            padding: UiRect::axes(px(12), px(8)),
            border: px(2).all(),
            border_radius: BorderRadius::all(px(crate::menu::BUTTON_RADIUS)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![label(title, font::BODY, color)],
    )
}

fn parchment(title: String, text: String, height: f32) -> impl Bundle {
    (
        Node {
            width: px(PAGE_WIDTH),
            min_height: px(height),
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(32), px(24)),
            border: px(4).all(),
            row_gap: px(16),
            ..default()
        },
        BackgroundColor(theme::PARCHMENT),
        BorderColor::all(FADED_INK),
        Pickable::IGNORE,
        children![
            (Text::new(title), theme::text_font(font::TITLE), TextColor(theme::FLAME.mix(&INK, 0.35))),
            (
                Text::new(text),
                theme::text_font(font::BODY),
                TextColor(INK),
                bevy::text::LineHeight::RelativeToFont(1.35),
            ),
        ],
    )
}

/// Keeps the keyboard on the open page: its main button, until another of
/// the page's is picked.
fn keep_page_focused(
    guide: Res<CampGuide>,
    buttons: Query<(), With<Turn>>,
    main: Query<Entity, With<Main>>,
    mut kept: Local<Option<Entity>>,
    focus: Option<ResMut<MenuFocus>>,
) {
    let Some(mut focus) = focus.filter(|_| guide.open.is_some()) else { return };
    if focus.0.is_some_and(|item| buttons.contains(item)) {
        *kept = focus.0;
        return;
    }
    let wanted = kept.filter(|&item| buttons.contains(item)).or_else(|| main.iter().next());
    if wanted.is_some() && focus.0 != wanted {
        focus.0 = wanted;
    }
}

/// The word for the button that opens the guide.
pub(super) fn caption(lang: Lang) -> String {
    say(lang, Key::GuideOpen)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{app, newcomer, press, screens, stand_by};
    use super::super::{CampHero, Item};
    use super::*;

    fn open(app: &App) -> Option<GuidePage> {
        app.world().resource::<CampGuide>().open
    }

    fn turn(app: &mut App, wanted: Turn) {
        let mut buttons = app.world_mut().query::<(Entity, &Turn)>();
        let item = buttons.iter(app.world()).find(|(_, turn)| **turn == wanted).unwrap().0;
        app.world_mut().write_message(MenuPressed { item, step: 1 });
        app.update();
    }

    #[test]
    fn a_new_player_is_told_the_story_once() {
        let mut app = newcomer();
        for page in 0..STORY_PAGES {
            assert_eq!(open(&app), Some(GuidePage::Story(page)));
            assert!(!app.world().resource::<PlayerProfile>().guide.story);
            turn(&mut app, Turn::On);
        }
        assert_eq!(open(&app), None);
        assert!(app.world().resource::<PlayerProfile>().guide.story);
        for screen in [GameState::Settings, GameState::Hearth] {
            app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
            app.update();
        }
        assert_eq!(open(&app), None, "not again");
    }

    #[test]
    fn the_story_can_be_skipped() {
        let mut app = newcomer();
        turn(&mut app, Turn::Close);
        assert_eq!(open(&app), None);
        assert!(app.world().resource::<PlayerProfile>().guide.story);
    }

    #[test]
    fn someone_new_introduces_themselves_before_their_screen_opens() {
        let mut app = newcomer();
        turn(&mut app, Turn::Close);
        let marked = |app: &mut App| {
            let mut marks = app.world_mut().query::<(&Mark, &Visibility)>();
            let shown = |(mark, seen): (&Mark, &Visibility)| {
                (*mark == Mark::Npc(NpcId::RealmGate)).then_some(*seen == Visibility::Inherited)
            };
            marks.iter(app.world()).find_map(shown).unwrap()
        };
        assert!(marked(&mut app));
        stand_by(&mut app, NpcId::RealmGate);
        press(&mut app, Item::Talk);
        assert_eq!(open(&app), Some(GuidePage::Meet(NpcId::RealmGate)));
        press(&mut app, Item::Talk);
        assert!(screens(&mut app).is_empty(), "the page has the presses");
        turn(&mut app, Turn::On);
        app.update();
        assert_eq!(open(&app), None);
        assert!(!marked(&mut app), "met");
        press(&mut app, Item::Talk);
        assert_eq!(screens(&mut app).len(), 1);
    }

    #[test]
    fn the_guide_opens_from_its_button_and_holds_the_hero() {
        let mut app = app();
        assert_eq!(open(&app), None, "a returning player is left alone");
        press(&mut app, Item::Guide);
        app.update();
        assert_eq!(open(&app), Some(GuidePage::Topic(Topic::Camp)));
        let before = app.world().resource::<CampHero>().at;
        app.world_mut()
            .resource_mut::<emberbound_core::CommandQueue>()
            .set_live(emberbound_domain::command::Intent { movement: (1.0, 0.0), ..default() });
        app.update();
        assert_eq!(app.world().resource::<CampHero>().at, before);
        turn(&mut app, Turn::Open(GuidePage::Topic(Topic::Wilds)));
        assert_eq!(open(&app), Some(GuidePage::Topic(Topic::Wilds)));
        turn(&mut app, Turn::Close);
        assert_eq!(open(&app), None);
    }

    /// The longest page of each kind still fits a 720-pixel screen, by the
    /// letters a line holds.
    #[test]
    fn every_page_fits_its_parchment() {
        for lang in Lang::ALL {
            let lines = |key| {
                let letters = emberbound_domain::lexicon::text(lang, key).chars().count() as f32;
                letters / ((PAGE_WIDTH - 72.0) / (font::BODY * 0.55))
            };
            for topic in Topic::ALL {
                assert!(lines(Key::GuideText(topic)) * font::BODY * 1.35 < TOPIC_HEIGHT - 90.0, "{topic:?}");
            }
            for page in 0..STORY_PAGES {
                assert!(lines(Key::StoryText(page)) * font::BODY * 1.35 < STORY_HEIGHT - 90.0, "{page}");
            }
        }
    }
}
