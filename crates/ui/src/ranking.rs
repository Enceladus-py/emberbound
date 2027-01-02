//! The day's ranking (`emberbound_domain::ranking`), reached from the camp's
//! board and the simple main menu: on the left the player's
//! best run of the day, how its points came about, and joining or leaving; on
//! the right the best of the players with as many realms open, what each place
//! is paid the day after, where the player stands among them, and who was
//! first the day before: they wear a crown there. A prize not taken yet in the
//! camp (`hub/guide.rs`) is taken here. The app asks the server ([`RankingAsk`]) and keeps
//! what it heard in [`Ranking`]. Back returns to the main menu.

use std::time::Duration;

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, GameCue, GameState, Language, MenuInput, PlayerProfile, Ranking, RankingAsk, SpriteLibrary,
    Today, Tuning,
};
use emberbound_domain::lexicon::{Key, Lang, fill, rank_name, text, upper};
use emberbound_domain::privacy;
use emberbound_domain::ranking::{Finish, Prizes, RankName, RankRecord, RankingRules, Row, Score, league};
use emberbound_pixelart::UiIcon;

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuPressed, MenuRow, back_button, button, primary_button_sized};
use crate::settings::PRIVACY_LINKED;
use crate::theme::{self, font};
use crate::widgets::{DeviceText, label, panel, say, say_with, text_shadow, title_beside_back, ui_icon};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Ranking>()
        .add_message::<RankingAsk>()
        .add_message::<GameCue>()
        .init_resource::<Joining>()
        .add_systems(OnEnter(GameState::Ranking), (ask, spawn_screen))
        .add_systems(OnExit(GameState::Ranking), |mut joining: ResMut<Joining>| joining.0 = false)
        .add_systems(Update, ((choose, fill_board).chain(), go_back).run_if(in_state(GameState::Ranking)));
}

/// What a button here does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Ask(RankingAsk),
    /// Asks for the player's consent before they are in, or takes that back.
    Consent(bool),
    /// Opens the privacy policy in a browser.
    Policy,
    /// Takes the gold that waits for a place.
    Take,
    Back,
}

/// The player pressed Join and is asked for their consent, in the place of
/// their own panel.
#[derive(Resource, Default)]
pub struct Joining(pub bool);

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
    own: Option<(bool, bool, Option<RankName>, Option<Score>, Option<Finish>, Option<Finish>)>,
    list: Option<(Ranking, u8)>,
    day: u32,
}

/// How long after joining, leaving or taking a prize no press is taken: other buttons come where
/// that one stood, and a double tap is not a change of mind.
const SECOND_THOUGHT: Duration = Duration::from_millis(600);

const OWN_WIDTH: f32 = 474.0;
const LIST_WIDTH: f32 = 740.0;
const PANEL_HEIGHT: f32 = 540.0;
/// The widths of a row's rank, realm, points and prize; the name has the rest.
const RANK_WIDTH: f32 = 52.0;
const REALM_WIDTH: f32 = 190.0;
const POINTS_WIDTH: f32 = 76.0;
const PRIZE_WIDTH: f32 = 68.0;
const ROW_HEIGHT: f32 = 28.0;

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
    library: Res<SpriteLibrary>,
    joining: Res<Joining>,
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
    let (yesterday, prize) = (profile.ranking.yesterday(today.day), profile.ranking.prize());
    let of_own = Some((joining.0, profile.ranking.joined, profile.ranking.name, best, yesterday, prize));
    if shown.own != of_own {
        shown.own = of_own;
        commands.entity(own).despawn_related::<Children>().with_children(|own| {
            if joining.0 {
                return consent(own, &profile.ranking, lang);
            }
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
            // A prize that waits takes the place of the words: large text leaves
            // no room for both.
            if prize.is_none() {
                own.spawn(wrapped(say(lang, Key::RankingHint), theme::MUTED));
            }
            own.spawn(Node { flex_grow: 1.0, ..default() });
            // Beside an older day's prize its place would read as that one's.
            let told = prize.map_or(profile.ranking.joined, |prize| prize.day + 1 == today.day);
            if let Some(finish) = yesterday.filter(|_| told) {
                let place = say_with(lang, Key::RankingYesterday, &[&finish.rank, &finish.players]);
                own.spawn(wrapped(place, theme::XP));
            }
            if let Some(prize) = prize {
                let take = say_with(lang, Key::PrizeTake, &[&prize.gold]);
                own.spawn((Item::Take, primary_button_sized(0, take, font::BODY, OWN_WIDTH - 44.0)));
            }
            // Who has left takes what is theirs before joining again.
            if profile.ranking.joined || prize.is_none() {
                membership(own, &profile.ranking, lang);
            }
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
            let mut line = |row: &Row, own: bool| {
                let crowned = told.crowned.contains(&row.name);
                let gold = tuning.ranking.prizes.of(row.rank, told.players);
                row_line(list, &library, row, own, crowned, gold, lang);
            };
            for row in &told.top {
                line(row, told.you.as_ref() == Some(row));
            }
            let beyond = told.you.filter(|you| !told.top.contains(you));
            if let Some((you, last)) = beyond.zip(told.top.last()) {
                // Who did the same as the tenth shares the place, and the prize.
                let gold = tuning.ranking.prizes.of(you.rank, told.players);
                let short = (last.points + 1).saturating_sub(you.points).max(1);
                let between =
                    if gold > 0 { "...".into() } else { say_with(lang, Key::RankingToTen, &[&short]) };
                list.spawn(wrapped(between, theme::MUTED));
                row_line(list, &library, &you, true, told.crowned.contains(&you.name), gold, lang);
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
        // The note comes in its place under a full list.
        let room = note.is_none() || standings.is_none_or(|told| told.top.is_empty());
        if let Some(champion) = standings.and_then(|told| told.champion).filter(|_| room) {
            list.spawn(Node { flex_grow: 1.0, ..default() });
            list.spawn(Node { align_items: AlignItems::Center, column_gap: px(8), ..default() })
                .with_children(|line| {
                    line.spawn(label(say(lang, Key::RankingChampion), font::SMALL, theme::MUTED));
                    line.spawn(ui_icon(&library, UiIcon::Crown, CROWN_SCALE, theme::XP));
                    let name = upper(lang, &rank_name(lang, champion.name));
                    line.spawn(label(name, font::SMALL, theme::XP));
                });
        }
    });
}

/// How many times its art's size a crown beside a name is.
const CROWN_SCALE: f32 = 1.0;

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

/// What joining sends and what becomes of it, and apart from that the question
/// whether the player agrees.
fn consent(own: &mut ChildSpawnerCommands, record: &RankRecord, lang: Lang) {
    let name = record.name.map(|name| rank_name(lang, name)).unwrap_or_default();
    own.spawn(heading(say(lang, Key::RankingJoin), theme::EMBER));
    own.spawn(wrapped(say_with(lang, Key::RankingJoinText, &[&name]), theme::PARCHMENT));
    own.spawn(Node { flex_grow: 1.0, ..default() });
    own.spawn(wrapped(say(lang, Key::RankingConsent), theme::XP));
    own.spawn(Node { column_gap: px(12), ..default() }).with_children(|row| {
        // First, so that a key pressed twice agrees to nothing.
        let no = button(1, say(lang, Key::RankingConsentNo), font::SMALL, 144.0);
        row.spawn((Item::Consent(false), MenuRow(0), no));
        let yes = button(2, say(lang, Key::RankingConsentYes), font::SMALL, 220.0);
        row.spawn((Item::Ask(RankingAsk::Join), MenuRow(0), yes));
    });
    if PRIVACY_LINKED {
        let policy = button(3, say(lang, Key::PrivacyPolicy), font::SMALL, 376.0);
        own.spawn((Item::Policy, policy));
    }
}

/// Joining, or what who joined can do.
fn membership(own: &mut ChildSpawnerCommands, record: &RankRecord, lang: Lang) {
    let name = record.name.map(|name| rank_name(lang, name)).unwrap_or_default();
    if !record.joined {
        own.spawn(wrapped(say_with(lang, Key::RankingJoinHint, &[&name]), theme::MUTED));
        own.spawn((
            Item::Consent(true),
            primary_button_sized(1, say(lang, Key::RankingJoin), font::BODY, OWN_WIDTH - 44.0),
        ));
        return;
    }
    own.spawn(wrapped(say_with(lang, Key::RankingJoined, &[&name]), theme::PARCHMENT));
    own.spawn(Node { column_gap: px(12), ..default() }).with_children(|row| {
        for (order, ask, key, width) in [
            (1, RankingAsk::Rename, Key::RankingRename, 220.0),
            (2, RankingAsk::Leave, Key::RankingLeave, 144.0),
        ] {
            row.spawn((Item::Ask(ask), MenuRow(0), button(order, say(lang, key), font::SMALL, width)));
        }
    });
}

/// A player's line: the rank, the name, the realm, the points and what the
/// place is paid (`gold`; nothing for 0); the player's own (`own`) in ember,
/// with a crown for who was first the day before (`crowned`).
fn row_line(
    list: &mut ChildSpawnerCommands,
    library: &SpriteLibrary,
    row: &Row,
    own: bool,
    crowned: bool,
    gold: u32,
    lang: Lang,
) {
    let (name, points) = if own { (theme::EMBER, theme::EMBER) } else { (theme::PARCHMENT, theme::XP) };
    let cell = |width: f32, justify: JustifyContent| Node {
        width: px(width),
        flex_shrink: 0.0,
        justify_content: justify,
        ..default()
    };
    let small = |words: String, color: Color| (label(words, font::SMALL, color), TextLayout::no_wrap());
    list.spawn(Node { align_items: AlignItems::Center, min_height: px(ROW_HEIGHT), ..default() })
        .with_children(|line| {
            let rank = if row.rank <= 3 { theme::XP } else { theme::MUTED };
            line.spawn((
                cell(RANK_WIDTH, JustifyContent::FlexStart),
                children![small(row.rank.to_string(), rank)],
            ));
            line.spawn(Node {
                flex_grow: 1.0,
                align_items: AlignItems::Center,
                column_gap: px(4),
                ..default()
            })
            .with_children(|who| {
                who.spawn(small(upper(lang, &rank_name(lang, row.name)), name));
                if crowned {
                    who.spawn((Crown, ui_icon(library, UiIcon::Crown, CROWN_SCALE, theme::XP)));
                }
            });
            line.spawn((
                cell(REALM_WIDTH, JustifyContent::FlexStart),
                children![small(upper(lang, text(lang, Key::Realm(row.realm))), theme::MUTED)],
            ));
            line.spawn((
                cell(POINTS_WIDTH, JustifyContent::FlexEnd),
                children![small(row.points.to_string(), points)],
            ));
            let gold = if gold > 0 { say_with(lang, Key::GoldAmount, &[&gold]) } else { String::new() };
            line.spawn((cell(PRIZE_WIDTH, JustifyContent::FlexEnd), children![small(gold, theme::MUTED)]));
        });
}

/// The crown beside a name.
#[derive(Component)]
struct Crown;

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
    mut profile: ResMut<PlayerProfile>,
    mut joining: ResMut<Joining>,
    language: Res<Language>,
    mut cues: MessageWriter<GameCue>,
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
                joining.0 = false;
                asks.write(ask);
            }
            Ok(&Item::Consent(asked)) => {
                if time.elapsed() >= *settled {
                    *settled = time.elapsed() + SECOND_THOUGHT;
                    joining.0 = asked;
                }
            }
            Ok(Item::Policy) => _ = crate::share::open_page(&privacy::address(language.0)),
            Ok(Item::Take) => {
                take_prize(&mut profile, &mut cues);
                *settled = time.elapsed() + SECOND_THOUGHT;
            }
            Ok(Item::Back) => _ = screens.write(ChangeScreen(GameState::MainMenu)),
            Err(_) => {}
        }
    }
}

/// The same line once the server has told the player's place: what it would be
/// paid the day after, or for one that is not, that the run was their best.
pub(crate) fn place_line(score: &Score, you: &Row, players: u32, prizes: &Prizes, lang: Lang) -> String {
    let gold = prizes.of(you.rank, players);
    if gold > 0 {
        let points = say_with(lang, Key::RankingPoints, &[&score.points]);
        let place = say_with(lang, Key::RankingPlacePays, &[&you.rank, &players, &gold]);
        return format!("{points}  {place}");
    }
    let points = end_line(Some((*score, true)), lang).unwrap_or_default();
    format!("{points}  {}", say_with(lang, Key::RankingPlace, &[&you.rank, &players]))
}

/// Puts the prize that waits in the wallet, with the sound of coins.
pub(crate) fn take_prize(profile: &mut PlayerProfile, cues: &mut MessageWriter<GameCue>) {
    if profile.take_prize().is_some() {
        cues.write(GameCue::Trade);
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
        let standings = Standings { day: DAY, league, players: 128, you, top, ..Default::default() };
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
        press(&mut app, Item::Consent(true));
        assert!(says(&mut app, "EXPLICIT CONSENT") && !says(&mut app, "NO RUN FINISHED"));
        press(&mut app, Item::Ask(RankingAsk::Join));
        assert_eq!(asked(&mut app), [], "a double tap agrees to nothing");
        app.insert_resource(TimeUpdateStrategy::ManualDuration(SECOND_THOUGHT));
        app.update();
        app.update();
        press(&mut app, Item::Consent(false));
        assert!(says(&mut app, "NO RUN FINISHED") && asked(&mut app).is_empty());
        app.update();
        press(&mut app, Item::Consent(true));
        app.update();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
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
        assert!(says(&mut app, "9000") && says(&mut app, "128 IN TODAY") && !says(&mut app, "MORE POINTS"));
        tell(&mut app, vec![row(1, 9_000)], Some(row(57, 300)));
        assert!(says(&mut app, "8701 MORE POINTS") && says(&mut app, "57") && !says(&mut app, "8000"));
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
    fn each_of_the_first_ten_shows_what_it_pays_and_yesterdays_first_a_crown() {
        let mut app = app(|_| {});
        let gold = app.world().resource::<Tuning>().ranking.prizes.gold.clone();
        tell(&mut app, (1..=10).map(|rank| row(rank, 9_000 - rank)).collect(), Some(row(11, 30)));
        for paid in &gold {
            assert!(says(&mut app, &paid.to_string()), "{paid}: {:?}", texts(&mut app));
        }
        let mut crowns = app.world_mut().query_filtered::<(), With<Crown>>();
        assert_eq!(crowns.iter(app.world()).count(), 0);
        assert!(!says(&mut app, "YESTERDAY"));
        let mut ranking = app.world_mut().resource_mut::<Ranking>();
        let told = ranking.standings.as_mut().unwrap();
        (told.champion, told.crowned) = (Some(row(1, 5_000)), vec![row(2, 8_998).name]);
        app.update();
        assert_eq!(crowns.iter(app.world()).count(), 1);
        assert!(says(&mut app, "YESTERDAY'S FIRST"));
    }

    #[test]
    fn a_prize_is_taken_once_and_yesterdays_place_stays_told() {
        let finish = Finish { day: DAY - 1, rank: 3, players: 24, gold: 250, taken: false };
        let mut app = app(|record| {
            record.join();
            record.finishes.push(finish);
        });
        let gold = app.world().resource::<PlayerProfile>().gold;
        assert!(says(&mut app, "PLACE 3 OF 24") && says(&mut app, "TAKE"));
        press(&mut app, Item::Take);
        app.update();
        assert_eq!(app.world().resource::<PlayerProfile>().gold, gold + 250);
        assert!(says(&mut app, "PLACE 3 OF 24") && !says(&mut app, "TAKE"));
        let mut items = app.world_mut().query::<&Item>();
        assert!(!items.iter(app.world()).any(|item| *item == Item::Take));
    }

    #[test]
    fn an_end_screens_line_tells_the_points_and_a_new_best() {
        assert_eq!(end_line(None, Lang::En), None);
        assert_eq!(end_line(Some((Score { points: 0, ..score() }, false)), Lang::En), None);
        assert_eq!(end_line(Some((score(), false)), Lang::En).unwrap(), "1240 POINTS");
        assert!(end_line(Some((score(), true)), Lang::Tr).unwrap().starts_with("1240 PUAN  GÜNÜN"));
        let prizes = RankingRules::shipped().prizes;
        let placed = |rank| place_line(&score(), &row(rank, 1_240), 128, &prizes, Lang::En);
        assert_eq!(placed(3), format!("1240 POINTS  PLACE 3 OF 128: ¤{} TOMORROW", prizes.gold[2]));
        assert!(placed(11).ends_with("PLACE 11 OF 128") && placed(11).contains("BEST"));
    }
}
