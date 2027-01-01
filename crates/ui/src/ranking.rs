//! The day's ranking (`emberbound_domain::ranking`), reached from the camp's
//! board and the simple main menu: on the left the player's
//! best run of the day, how its points came about, and joining or leaving; on
//! the right the best of the players with as many realms open, and where the
//! player stands among them. The app asks the server ([`RankingAsk`]) and keeps
//! what it heard in [`Ranking`]. Back returns to the main menu.

use std::time::Duration;

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, GameState, Language, MenuInput, PlayerProfile, Ranking, RankingAsk, SpriteLibrary, Today,
    Tuning,
};
use emberbound_domain::lexicon::{Key, Lang, fill, rank_name, text, upper};
use emberbound_domain::ranking::{RankName, RankRecord, RankingRules, Row, Score, league};

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuPressed, MenuRow, back_button, button, primary_button_sized};
use crate::theme::{self, font};
use crate::widgets::{DeviceText, label, panel, say, say_with, text_shadow, title_beside_back};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Ranking>()
        .add_message::<RankingAsk>()
        .add_systems(OnEnter(GameState::Ranking), (ask, spawn_screen))
        .add_systems(Update, (choose, go_back, fill_board).run_if(in_state(GameState::Ranking)));
}

/// What a button here does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Ask(RankingAsk),
    Back,
}

/// Holds both panels, each filled anew when something on it changes.
#[derive(Component)]
struct Board;

/// The player's own panel, and the list.
#[derive(Component)]
struct OwnPanel;
#[derive(Component)]
struct ListPanel;

/// What each panel last showed, and the day.
#[derive(Default)]
struct Shown {
    own: Option<(bool, Option<RankName>, Option<Score>)>,
    list: Option<(Ranking, u8)>,
    day: u32,
}

/// How long after joining or leaving no press is taken: other buttons come where
/// that one stood, and a double tap is not a change of mind.
const SECOND_THOUGHT: Duration = Duration::from_millis(600);

const OWN_WIDTH: f32 = 474.0;
const LIST_WIDTH: f32 = 680.0;
const PANEL_HEIGHT: f32 = 540.0;
/// The widths of a row's rank, realm and points; the name has the rest.
const RANK_WIDTH: f32 = 52.0;
const REALM_WIDTH: f32 = 192.0;
const POINTS_WIDTH: f32 = 100.0;

fn ask(mut asks: MessageWriter<RankingAsk>) {
    asks.write(RankingAsk::Look);
}

fn spawn_screen(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    language: Res<Language>,
) {
    let lang = language.0;
    commands.spawn((
        DespawnOnExit(GameState::Ranking),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(10),
            ..default()
        },
        BackgroundColor(theme::NIGHT),
        children![
            backdrop(&fire, MENU_DIM),
            (
                label(say(lang, Key::Ranking), font::TITLE, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
                title_beside_back(),
            ),
            (
                Board,
                Node { column_gap: px(20), margin: UiRect::top(px(48)), ..default() },
                children![(OwnPanel, panel(column(OWN_WIDTH))), (ListPanel, panel(column(LIST_WIDTH)))]
            ),
            (Item::Back, back_button(1000, say(lang, Key::Back), &library)),
            (label("", font::SMALL, theme::MUTED), DeviceText { keyboard: Key::MenuKeys, touch: None }),
        ],
    ));
}

/// Fills both panels, and each again when what it shows changes: the answer, the
/// player's own best, the language. A new day is asked about as it comes.
#[allow(clippy::too_many_arguments)]
fn fill_board(
    mut commands: Commands,
    boards: Query<Ref<Board>>,
    own: Query<Entity, With<OwnPanel>>,
    list: Query<Entity, With<ListPanel>>,
    ranking: Res<Ranking>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    today: Res<Today>,
    language: Res<Language>,
    mut asks: MessageWriter<RankingAsk>,
    mut shown: Local<Shown>,
) {
    let (Ok(board), Ok(own), Ok(list)) = (boards.single(), own.single(), list.single()) else { return };
    let lang = language.0;
    let league = league(&profile, tuning.realms.objectives_to_unlock);
    if board.is_added() || language.is_changed() || shown.day != today.day {
        if !board.is_added() && shown.day != today.day {
            asks.write(RankingAsk::Look);
        }
        *shown = Shown { day: today.day, ..default() };
    }
    let best = profile.ranking.best_on(today.day);
    let of_own = Some((profile.ranking.joined, profile.ranking.name, best));
    if shown.own != of_own {
        shown.own = of_own;
        commands.entity(own).despawn_related::<Children>().with_children(|own| {
            own.spawn(heading(say(lang, Key::RankingBest), theme::EMBER));
            match best {
                Some(best) => {
                    for (what, worth, color) in reckoning(&best, &tuning.ranking, lang) {
                        own.spawn(pair(what, worth, font::SMALL, color));
                    }
                    let points = fill(lang, Key::RankingPoints, &[&best.points]);
                    own.spawn(heading(upper(lang, &points), theme::XP));
                }
                None => _ = own.spawn(wrapped(say(lang, Key::RankingNone), theme::PARCHMENT)),
            }
            own.spawn(wrapped(say(lang, Key::RankingHint), theme::MUTED));
            own.spawn(Node { flex_grow: 1.0, ..default() });
            membership(own, &profile.ranking, lang);
        });
    }
    if shown.list.as_ref().is_some_and(|(told, of)| (told, *of) == (&*ranking, league)) {
        return;
    }
    shown.list = Some((ranking.clone(), league));
    commands.entity(list).despawn_related::<Children>().with_children(|list| {
        // An answer about another day or league is not this one.
        let standings =
            ranking.standings.as_ref().filter(|told| (told.day, told.league) == (today.day, league));
        let players = standings.map(|told| say_with(lang, Key::RankingPlayers, &[&told.players]));
        list.spawn(pair(
            say_with(lang, Key::RankingLeague, &[&league]),
            players.unwrap_or_default(),
            font::SMALL,
            theme::EMBER,
        ));
        let mut note = None;
        if let Some(told) = standings {
            for row in &told.top {
                list.spawn(row_line(row, told.you.as_ref() == Some(row), lang));
            }
            if let Some(you) = told.you.filter(|you| !told.top.contains(you)) {
                list.spawn(wrapped("...".to_owned(), theme::MUTED));
                list.spawn(row_line(&you, true, lang));
            }
            if told.top.is_empty() {
                note = Some(Key::RankingEmpty);
            }
        }
        if ranking.unreachable {
            note = Some(Key::RankingUnreachable);
        } else if ranking.asking && standings.is_none() {
            note = Some(Key::RankingAsking);
        }
        if let Some(note) = note {
            list.spawn(wrapped(say(lang, note), theme::MUTED));
        }
    });
}

fn column(width: f32) -> Node {
    Node {
        width: px(width),
        height: px(PANEL_HEIGHT),
        padding: UiRect::axes(px(20), px(16)),
        flex_direction: FlexDirection::Column,
        row_gap: px(8),
        ..default()
    }
}

fn heading(words: String, color: Color) -> impl Bundle {
    (label(words, font::BODY, color), text_shadow(font::BODY))
}

fn wrapped(words: String, color: Color) -> impl Bundle {
    (label(words, font::SMALL, color), TextLayout::justify(Justify::Left))
}

/// A line with one thing on the left and its number on the right.
fn pair(what: String, value: String, size: f32, color: Color) -> impl Bundle {
    (
        Node { justify_content: JustifyContent::SpaceBetween, column_gap: px(12), ..default() },
        children![label(what, size, color), label(value, size, color)],
    )
}

/// How `score` came about, a line for each part: what, how much, its color.
fn reckoning(score: &Score, rules: &RankingRules, lang: Lang) -> Vec<(String, String, Color)> {
    let counted = |key: Key, count: u32, each: u32| {
        (
            say(lang, key),
            format!("{count} x {each} = {}", u64::from(count) * u64::from(each)),
            theme::PARCHMENT,
        )
    };
    let share = |percent: u32| format!("x {}.{:02}", percent / 100, percent % 100);
    vec![
        counted(Key::RankingKills, score.kills, rules.kill),
        counted(Key::RankingBosses, score.bosses, rules.boss),
        counted(Key::RankingObjectives, score.objectives, rules.objective),
        (upper(lang, text(lang, Key::Realm(score.realm))), share(score.share), theme::FROST),
        (say(lang, Key::RankingLight), share(100 + score.light), theme::FROST),
    ]
}

/// Joining, or what who joined can do.
fn membership(own: &mut ChildSpawnerCommands, record: &RankRecord, lang: Lang) {
    let name = record.name.map(|name| rank_name(lang, name)).unwrap_or_default();
    if !record.joined {
        own.spawn(wrapped(say_with(lang, Key::RankingJoinHint, &[&name]), theme::MUTED));
        own.spawn((
            Item::Ask(RankingAsk::Join),
            primary_button_sized(0, say(lang, Key::RankingJoin), font::BODY, OWN_WIDTH - 44.0),
        ));
        return;
    }
    own.spawn(wrapped(say_with(lang, Key::RankingJoined, &[&name]), theme::PARCHMENT));
    own.spawn(Node { column_gap: px(12), ..default() }).with_children(|row| {
        for (order, ask, key, width) in [
            (0, RankingAsk::Rename, Key::RankingRename, 220.0),
            (1, RankingAsk::Leave, Key::RankingLeave, 144.0),
        ] {
            row.spawn((Item::Ask(ask), MenuRow(0), button(order, say(lang, key), font::SMALL, width)));
        }
    });
}

/// A player's line: the rank, the name, the realm and the points; the player's
/// own (`own`) in ember.
fn row_line(row: &Row, own: bool, lang: Lang) -> impl Bundle {
    let color = if own { theme::EMBER } else { theme::PARCHMENT };
    let cell = |width: f32, justify: JustifyContent| Node {
        width: px(width),
        flex_shrink: 0.0,
        justify_content: justify,
        ..default()
    };
    let small = |words: String, color: Color| (label(words, font::SMALL, color), TextLayout::no_wrap());
    (
        Node { align_items: AlignItems::Center, min_height: px(30), ..default() },
        children![
            (
                cell(RANK_WIDTH, JustifyContent::FlexStart),
                children![small(row.rank.to_string(), if row.rank <= 3 { theme::XP } else { theme::MUTED })]
            ),
            (
                Node { flex_grow: 1.0, ..default() },
                children![small(upper(lang, &rank_name(lang, row.name)), color)]
            ),
            (
                cell(REALM_WIDTH, JustifyContent::FlexStart),
                children![small(upper(lang, text(lang, Key::Realm(row.realm))), theme::MUTED)]
            ),
            (
                cell(POINTS_WIDTH, JustifyContent::FlexEnd),
                children![small(row.points.to_string(), if own { theme::EMBER } else { theme::XP })]
            ),
        ],
    )
}

/// The line the end screens show for a finished run: what it was worth, and
/// whether it is the player's best of the day.
pub(crate) fn end_line(score: Option<(Score, bool)>, lang: Lang) -> Option<String> {
    let (score, best) = score.filter(|(score, _)| score.points > 0)?;
    let points = say_with(lang, Key::RankingPoints, &[&score.points]);
    Some(if best { format!("{points}  {}", say(lang, Key::RankingNewBest)) } else { points })
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    items: Query<&Item>,
    time: Res<Time<Real>>,
    mut settled: Local<Duration>,
    mut asks: MessageWriter<RankingAsk>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    for press in pressed.read() {
        match items.get(press.item) {
            Ok(&Item::Ask(ask)) => {
                if time.elapsed() < *settled {
                    continue;
                }
                if matches!(ask, RankingAsk::Join | RankingAsk::Leave) {
                    *settled = time.elapsed() + SECOND_THOUGHT;
                }
                asks.write(ask);
            }
            Ok(Item::Back) => _ = screens.write(ChangeScreen(GameState::MainMenu)),
            Err(_) => {}
        }
    }
}

fn go_back(intent: Res<MenuInput>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;
    use emberbound_domain::profile::RealmId;
    use emberbound_domain::ranking::Standings;

    use super::*;

    const DAY: u32 = 365;

    fn app(edit: impl FnOnce(&mut RankRecord)) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_message::<MenuPressed>()
            .add_plugins((crate::hearth::plugin, plugin));
        app.world_mut().resource_mut::<Today>().day = DAY;
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        profile.ranking.named(1);
        edit(&mut profile.ranking);
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Ranking);
        app.update();
        app
    }

    fn score() -> Score {
        Score {
            points: 1_240,
            kills: 312,
            bosses: 2,
            objectives: 3,
            realm: RealmId::Frostfang,
            share: 105,
            light: 40,
            seconds: 431,
        }
    }

    fn row(rank: u32, points: u32) -> Row {
        Row { rank, name: RankName::from_roll(points.into()), points, realm: RealmId::Marsh, seconds: 60 }
    }

    fn texts(app: &mut App) -> Vec<String> {
        app.world_mut().query::<&Text>().iter(app.world()).map(|text| text.0.clone()).collect()
    }

    fn says(app: &mut App, words: &str) -> bool {
        texts(app).iter().any(|text| text.contains(words))
    }

    fn asked(app: &mut App) -> Vec<RankingAsk> {
        app.world_mut().resource_mut::<Messages<RankingAsk>>().drain().collect()
    }

    fn press(app: &mut App, wanted: Item) {
        let mut items = app.world_mut().query::<(Entity, &Item)>();
        let item = items.iter(app.world()).find(|(_, item)| **item == wanted).map(|(entity, _)| entity);
        app.world_mut().write_message(MenuPressed { item: item.unwrap(), step: 1 });
        app.update();
    }

    fn tell(app: &mut App, top: Vec<Row>, you: Option<Row>) {
        let league = league(
            app.world().resource::<PlayerProfile>(),
            app.world().resource::<Tuning>().realms.objectives_to_unlock,
        );
        let standings = Standings { day: DAY, league, players: 128, you, top };
        *app.world_mut().resource_mut::<Ranking>() =
            Ranking { standings: Some(standings), ..Default::default() };
        app.update();
    }

    #[test]
    fn opening_it_asks_and_shows_how_the_days_best_was_made() {
        let mut app = app(|record| _ = record.record(DAY, score()));
        assert_eq!(asked(&mut app), [RankingAsk::Look]);
        for words in ["312 x 1 = 312", "2 x 150 = 300", "3 x 75 = 225", "x 1.05", "x 1.40", "1240 POINTS"] {
            assert!(says(&mut app, words), "{words}: {:?}", texts(&mut app));
        }
    }

    #[test]
    fn the_player_joins_and_leaves_by_their_own_press() {
        let mut app = app(|_| {});
        asked(&mut app);
        assert!(says(&mut app, "NO RUN FINISHED YET TODAY") && says(&mut app, "NO ACCOUNT"));
        press(&mut app, Item::Ask(RankingAsk::Join));
        assert_eq!(asked(&mut app), [RankingAsk::Join]);
        app.world_mut().resource_mut::<PlayerProfile>().ranking.join();
        app.update();
        assert!(says(&mut app, "YOU ARE ") && !says(&mut app, "JOIN"));
        press(&mut app, Item::Ask(RankingAsk::Rename));
        press(&mut app, Item::Ask(RankingAsk::Leave));
        assert_eq!(asked(&mut app), [], "a double tap does nothing more");
        app.insert_resource(TimeUpdateStrategy::ManualDuration(SECOND_THOUGHT));
        app.update();
        app.update();
        press(&mut app, Item::Ask(RankingAsk::Rename));
        press(&mut app, Item::Ask(RankingAsk::Leave));
        assert_eq!(asked(&mut app), [RankingAsk::Rename, RankingAsk::Leave]);
    }

    #[test]
    fn an_answer_leaves_the_players_own_buttons_be() {
        let mut app = app(|record| record.join());
        let mut items = app.world_mut().query_filtered::<Entity, With<Item>>();
        let before: Vec<Entity> = items.iter(app.world()).collect();
        tell(&mut app, vec![row(1, 9_000)], None);
        app.world_mut().resource_mut::<PlayerProfile>().ranking.sent = Some(1);
        app.update();
        assert_eq!(items.iter(app.world()).collect::<Vec<_>>(), before, "the focus stays where it is");
    }

    #[test]
    fn the_list_shows_the_best_and_the_player_beyond_them() {
        let mut app = app(|_| {});
        tell(&mut app, vec![row(1, 9_000), row(2, 8_000)], Some(row(2, 8_000)));
        assert!(says(&mut app, "9000") && says(&mut app, "128 IN TODAY") && !says(&mut app, "..."));
        tell(&mut app, vec![row(1, 9_000)], Some(row(57, 300)));
        assert!(says(&mut app, "...") && says(&mut app, "57") && !says(&mut app, "8000"));
        tell(&mut app, vec![], None);
        assert!(says(&mut app, "NOBODY IS IN YET"));
    }

    #[test]
    fn a_silent_server_is_said_so_and_yesterdays_list_is_not_shown() {
        let mut app = app(|_| {});
        tell(&mut app, vec![row(1, 9_000)], None);
        app.world_mut().resource_mut::<Ranking>().unreachable = true;
        app.update();
        assert!(says(&mut app, "CAN'T BE REACHED") && says(&mut app, "9000"), "the last answer stays");
        app.world_mut().resource_mut::<Today>().day = DAY + 1;
        app.update();
        assert!(!says(&mut app, "9000"));
        assert_eq!(asked(&mut app), [RankingAsk::Look, RankingAsk::Look], "the new day is asked about");
    }

    #[test]
    fn an_end_screens_line_tells_the_points_and_a_new_best() {
        assert_eq!(end_line(None, Lang::En), None);
        assert_eq!(end_line(Some((Score { points: 0, ..score() }, false)), Lang::En), None);
        assert_eq!(end_line(Some((score(), false)), Lang::En).unwrap(), "1240 POINTS");
        assert!(end_line(Some((score(), true)), Lang::Tr).unwrap().starts_with("1240 PUAN  GÜNÜN"));
    }
}
