//! The newcomers' guide, over the camp: the opening story the first time the
//! camp opens and the introduction of each of its people the first time they
//! are talked to, both spoken in scenes ([`super::scene`]), and the guide's
//! pages, from the button beside Settings. The prize of a day's ranking is
//! handed over on one too, as soon as the server has told the place. While one is open the hero stands
//! still. The rules and
//! what a player has seen are `emberbound_domain::guide`, the words the
//! lexicon's.

use bevy::prelude::*;
use emberbound_core::{
    CanSendStats, GameCue, GameState, Language, MenuInput, PlayerProfile, SpriteLibrary, Today, Tuning,
};
use emberbound_domain::guide::{STORY_PAGES, Topic};
use emberbound_domain::hub::{NpcId, PlaceId};
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::privacy;
use emberbound_domain::profile::Profile;
use emberbound_domain::ranking::Finish;
use emberbound_pixelart::UiIcon;

use crate::menu::{MenuFocus, MenuItem, MenuPressed, MenuRow, RowEntry, button};
use crate::settings::PRIVACY_LINKED;
use crate::theme::{self, font};
use crate::widgets::{label, say, say_with, text_shadow, ui_icon};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<CampGuide>()
        .add_systems(
            Update,
            (
                (bring_prize, turn).chain().before(super::choose),
                (lay_out, super::scene::speak, show_marks).chain().after(super::walk),
            )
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
const TOPIC_HEIGHT: f32 = 470.0;
const TAB_WIDTH: f32 = 220.0;
const BUTTON_WIDTH: f32 = 200.0;
const ANSWER_WIDTH: f32 = 260.0;

/// A page that can lie open over the camp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuidePage {
    Story(u8),
    Meet(NpcId),
    Topic(Topic),
    /// The question whether to share play stats, asked once after a run.
    Share,
    /// The gold that waits for a place in a day's ranking.
    Prize,
}

/// The question about play stats, if it is still to be asked and this build
/// can send them.
pub(super) fn question(profile: &Profile, can_send: bool) -> Option<GuidePage> {
    (can_send && profile.asks_to_share()).then_some(GuidePage::Share)
}

/// The page open over the camp, if any.
#[derive(Resource, Debug, Default)]
pub struct CampGuide {
    pub open: Option<GuidePage>,
    /// The line being spoken stands whole: until then a press only
    /// finishes it.
    pub whole: bool,
    /// One was open as the frame began, so its presses are not the camp's.
    busy: bool,
}

impl CampGuide {
    /// Opens `page` (or closes the one open), its line yet to be spoken.
    pub fn show(&mut self, page: Option<GuidePage>) {
        self.open = page;
        self.whole = false;
    }

    /// Whether the camp's own buttons and the hero's feet rest.
    pub(super) fn holds(&self) -> bool {
        self.busy || self.open.is_some()
    }
}

/// What a button on a page does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Turn {
    /// Finishes the line being spoken, then on to the next, or away with
    /// the last one.
    On,
    Close,
    Open(GuidePage),
    /// Answers [`GuidePage::Share`].
    Share(bool),
    /// Opens the privacy policy in a browser; the page stays.
    Policy,
}

/// The page on the screen, and its button that Enter presses first.
#[derive(Component)]
struct Sheet(GuidePage);
#[derive(Component)]
pub(super) struct Main;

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

/// Lays out the prize that waits, once nothing else is open.
fn bring_prize(profile: Res<PlayerProfile>, mut guide: ResMut<CampGuide>) {
    if guide.open.is_none() && profile.ranking.prize().is_some() {
        guide.show(Some(GuidePage::Prize));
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
    can_send: Option<Res<CanSendStats>>,
    language: Res<Language>,
    mut cues: MessageWriter<GameCue>,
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
        && !matches!(page, GuidePage::Topic(_) | GuidePage::Share | GuidePage::Prize)
    {
        turned = Some(Turn::On);
    }
    let Some(turned) = turned else { return };
    if turned == Turn::Policy {
        crate::share::open_page(&privacy::address(language.0));
        return;
    }
    if turned == Turn::On && !guide.whole {
        guide.whole = true;
        return;
    }
    let mut next = match (turned, page) {
        (Turn::Open(next), _) => Some(next),
        (Turn::On, GuidePage::Story(at)) if at + 1 < STORY_PAGES => Some(GuidePage::Story(at + 1)),
        _ => None,
    };
    if next.is_none() {
        match page {
            GuidePage::Story(_) if !profile.guide.story => {
                profile.guide.story = true;
                next = question(&profile, can_send.is_some());
            }
            // Going back is a no.
            GuidePage::Share => profile.settings.choose_analytics(turned == Turn::Share(true)),
            GuidePage::Meet(npc) => _ = profile.guide.meet(npc),
            // Going back takes it too.
            GuidePage::Prize => crate::ranking::take_prize(&mut profile, &mut cues),
            GuidePage::Topic(_) | GuidePage::Story(_) => {}
        }
    }
    guide.show(next);
}

/// Lays the open page over the camp, and takes the one before away.
fn lay_out(
    mut commands: Commands,
    guide: Res<CampGuide>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    library: Res<SpriteLibrary>,
    today: Res<Today>,
    sheets: Query<(Entity, &Sheet)>,
    mut cues: MessageWriter<GameCue>,
) {
    if sheets.iter().next().map(|(_, sheet)| sheet.0) == guide.open {
        return;
    }
    for (sheet, _) in &sheets {
        commands.entity(sheet).despawn();
    }
    let Some(page) = guide.open else { return };
    let lang = language.0;
    if let GuidePage::Story(line) = page {
        cues.write(super::scene::voice(line));
    }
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
            BackgroundColor(theme::NIGHT.with_alpha(match page {
                GuidePage::Meet(_) => 0.4,
                _ => 0.72,
            })),
            GlobalZIndex(theme::z::TUTORIAL),
        ))
        .with_children(|root| match page {
            GuidePage::Story(line) => super::scene::story(root, &library, lang, line),
            GuidePage::Meet(npc) => super::scene::introduction(root, &library, lang, npc),
            GuidePage::Share => {
                root.spawn(column()).with_children(|side| {
                    let text = say(lang, Key::ShareStatsText);
                    side.spawn(parchment(say(lang, Key::ShareStatsTitle), text, 0.0));
                    // Apart from what it is about, as the law wants it.
                    side.spawn((
                        label(say(lang, Key::ShareStatsConsent), font::BODY, theme::PARCHMENT),
                        Node { max_width: px(PAGE_WIDTH), ..default() },
                    ));
                    side.spawn(Node { column_gap: px(20), ..default() }).with_children(|row| {
                        let yes = button(110, say(lang, Key::ShareStatsYes), font::BODY, ANSWER_WIDTH);
                        row.spawn((Turn::Share(true), MenuRow(0), yes));
                        let no = button(111, say(lang, Key::ShareStatsNo), font::BODY, ANSWER_WIDTH);
                        // Enter pressed in passing shares nothing.
                        row.spawn((Turn::Share(false), Main, MenuRow(0), RowEntry, no));
                        if PRIVACY_LINKED {
                            let policy = say(lang, Key::PrivacyPolicy);
                            let policy = button(112, policy, font::SMALL, ANSWER_WIDTH);
                            row.spawn((Turn::Policy, MenuRow(0), policy));
                        }
                    });
                });
            }
            GuidePage::Prize => {
                let Some(prize) = profile.ranking.prize() else { return };
                root.spawn(column()).with_children(|side| {
                    if prize.rank == 1 {
                        side.spawn(ui_icon(&library, UiIcon::Crown, PRIZE_CROWN, theme::XP));
                    }
                    side.spawn(parchment(
                        say(lang, Key::PrizeTitle),
                        prize_words(&prize, today.day, lang),
                        0.0,
                    ));
                    let take = say_with(lang, Key::PrizeTake, &[&prize.gold]);
                    side.spawn((Turn::Close, Main, button(110, take, font::BODY, ANSWER_WIDTH)));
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

/// How many times its art's size the first's crown is over the card.
const PRIZE_CROWN: f32 = 5.0;

/// What the card of `prize` says on `day`.
fn prize_words(prize: &Finish, day: u32, lang: Lang) -> String {
    let Finish { rank, players, .. } = prize;
    let mut words = match (rank, players) {
        (1, ..=1) => say(lang, Key::PrizeAlone),
        (1, _) => say_with(lang, Key::PrizeFirst, &[players]),
        _ => say_with(lang, Key::PrizePlace, &[rank, players]),
    };
    if prize.crowns(day) {
        words += "\n";
        words += &say(lang, Key::PrizeCrown);
    }
    words
}

fn column() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(14),
        ..default()
    }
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
            assert_eq!(open(&app), Some(GuidePage::Story(page)), "the first press finishes the line");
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
    fn a_prize_is_handed_over_once_and_wakes_over_the_open_camp() {
        let mut app = app();
        let wallet = |app: &mut App| {
            let mut labels = app.world_mut().query_filtered::<&Text, With<super::super::Wallet>>();
            labels.single(app.world()).unwrap().0.clone()
        };
        let gold = app.world().resource::<PlayerProfile>().gold;
        assert_eq!(open(&app), None);
        // The server answers a while after the camp has opened.
        let day = app.world().resource::<Today>().day + 9;
        app.world_mut().resource_mut::<Today>().day = day;
        let first = Finish { day: day - 1, rank: 1, players: 1, gold: 100, taken: false };
        let older = Finish { day: day - 2, rank: 4, players: 24, gold: 200, taken: false };
        app.world_mut().resource_mut::<PlayerProfile>().ranking.finishes = vec![older, first];
        app.update();
        assert_eq!(open(&app), Some(GuidePage::Prize));
        turn(&mut app, Turn::Close);
        assert_eq!(app.world().resource::<PlayerProfile>().gold, gold + 200);
        app.update();
        assert_eq!(open(&app), Some(GuidePage::Prize), "then the next one");
        let mut sheets = app.world_mut().query::<&Sheet>();
        assert_eq!(sheets.iter(app.world()).count(), 1);
        turn(&mut app, Turn::Close);
        app.update();
        assert_eq!(open(&app), None);
        assert_eq!(app.world().resource::<PlayerProfile>().gold, gold + 300);
        assert!(wallet(&mut app).contains(&(gold + 300).to_string()), "the wallet on the screen too");

        let words = prize_words(&first, day, Lang::En);
        assert!(words.contains("FIRST") && words.contains("CROWN"), "{words}");
        assert!(!prize_words(&first, day + 1, Lang::En).contains("CROWN"), "a day late");
        assert!(prize_words(&older, day, Lang::Tr).contains("24 OYUNCU ARASINDA 4. OLDUN"));
    }

    #[test]
    fn the_story_can_be_skipped() {
        let mut app = newcomer();
        turn(&mut app, Turn::Close);
        assert_eq!(open(&app), None);
        assert!(app.world().resource::<PlayerProfile>().guide.story);
    }

    /// The camp after a first run, where play stats can be sent or not.
    fn after_a_run(can_send: bool) -> App {
        let mut app = newcomer();
        app.world_mut().resource_mut::<PlayerProfile>().stats.runs = 1;
        if can_send {
            app.insert_resource(CanSendStats);
        }
        turn(&mut app, Turn::Close);
        app
    }

    #[test]
    fn sharing_is_asked_after_the_story_and_the_answer_holds() {
        for (answer, shares) in [(Turn::Share(true), true), (Turn::Share(false), false)] {
            let mut app = after_a_run(true);
            assert_eq!(open(&app), Some(GuidePage::Share));
            assert!(!app.world().resource::<PlayerProfile>().settings.analytics, "off until the answer");
            app.update();
            turn(&mut app, answer);
            assert_eq!(open(&app), None);
            assert_eq!(app.world().resource::<PlayerProfile>().settings.analytics, shares);
            for screen in [GameState::Settings, GameState::Hearth] {
                app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
                app.update();
            }
            assert_eq!(open(&app), None, "asked once");
        }
    }

    #[test]
    fn going_back_from_the_question_shares_nothing() {
        let mut app = after_a_run(true);
        app.world_mut().resource_mut::<MenuInput>().back = true;
        app.update();
        let settings = app.world().resource::<PlayerProfile>().settings;
        assert_eq!((open(&app), settings.analytics, settings.analytics_asked), (None, false, true));
    }

    #[test]
    fn nobody_is_asked_where_nothing_can_be_sent() {
        assert_eq!(open(&after_a_run(false)), None);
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
        }
    }
}
