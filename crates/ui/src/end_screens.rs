//! Game-over and victory screens with the summary of the finished run.
//! The world is already despawned, so both are opaque.

use std::time::Duration;

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, GameState, HeroState, Language, MenuInput, NewBest, PlayerProfile, Ranking,
    RunAchievements, RunGear, RunScrolls, RunSeed, RunStats, SpriteLibrary, Today, Tuning,
};
use emberbound_domain::economy::Payout;
use emberbound_domain::gear::{Found, Rarity};
use emberbound_domain::lexicon::{Key, Lang, text, upper};
use emberbound_domain::objective::RunObjectives;
use emberbound_domain::profile::Profile;
use emberbound_domain::records::BestRun;

use crate::boon_strip::{BoonStrip, ICON_SIZE};
use crate::menu::{MenuPressed, MenuRow, button};
use crate::objectives::line;
use crate::theme::{self, font};
use crate::widgets::{
    centered_label, clock, fit_content, label, panel, say, say_with, screen_root, set_text, text_shadow,
};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<RunGear>()
        .init_resource::<Ranking>()
        .init_resource::<ShowSeed>()
        .init_resource::<Arming>()
        .add_systems(OnEnter(GameState::GameOver), (arm, spawn_game_over))
        .add_systems(OnEnter(GameState::Victory), (arm, spawn_victory))
        .add_systems(OnEnter(GameState::GameOver), (share_button, missions_banner).after(spawn_game_over))
        .add_systems(OnEnter(GameState::Victory), (share_button, missions_banner).after(spawn_victory))
        .add_systems(
            Update,
            (choose, list_run_achievements, list_run_gear, reveal_gear, count_up, tell_place).run_if(
                |state: Res<State<GameState>>| {
                    matches!(state.get(), GameState::GameOver | GameState::Victory)
                },
            ),
        );
}

/// Where to go once the run is over, or what to do on this screen.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum After {
    PlayAgain,
    MainMenu,
    /// Share the run's result ([`ShareText`]).
    Share,
}

/// The row of the end screen's buttons.
#[derive(Component)]
struct EndButtons;

/// Its [`MenuRow`]: left/right walks along them.
const BUTTON_ROW: MenuRow = MenuRow(0);

/// The words the share button sends.
#[derive(Component)]
struct ShareText(String);

/// Seconds the end screen ignores presses after it opens: Space attacks as
/// well as confirms, so a blow meant for the fight must not start the next run.
const ARM_SECONDS: f32 = 0.6;
/// A press while it waits says the player is still fighting: it waits this
/// much longer...
const CALM_SECONDS: f32 = 0.4;
/// ...but never longer than this since it opened.
const MOST_ARM_SECONDS: f32 = 2.5;

/// The real times from which the end screen takes presses, and by which it
/// does whatever is pressed.
#[derive(Resource, Debug, Default, Clone, Copy)]
struct Arming {
    at: Duration,
    latest: Duration,
}

fn arm(time: Res<Time<Real>>, mut arming: ResMut<Arming>) {
    let now = time.elapsed();
    *arming = Arming {
        at: now + Duration::from_secs_f32(ARM_SECONDS),
        latest: now + Duration::from_secs_f32(MOST_ARM_SECONDS),
    };
}

fn choose(
    intent: Res<MenuInput>,
    mut pressed: MessageReader<MenuPressed>,
    choices: Query<&After>,
    shares: Query<(&ShareText, &Children)>,
    mut texts: Query<&mut Text>,
    language: Res<Language>,
    mut screens: MessageWriter<ChangeScreen>,
    time: Res<Time<Real>>,
    mut arming: ResMut<Arming>,
) {
    let now = time.elapsed();
    // Escape too, which pauses a fight.
    let mut next = (intent.back && now >= arming.at).then_some(GameState::MainMenu);
    if now < arming.at && !pressed.is_empty() {
        pressed.clear();
        arming.at = (now + Duration::from_secs_f32(CALM_SECONDS)).min(arming.latest).max(arming.at);
    }
    for press in pressed.read() {
        next = match choices.get(press.item) {
            Ok(After::Share) => {
                if let Ok((share, children)) = shares.get(press.item)
                    && let Some(key) = crate::share::share(&share.0).says()
                {
                    for child in children.iter() {
                        if let Ok(mut text) = texts.get_mut(child) {
                            set_text(&mut text, say(language.0, key));
                        }
                    }
                }
                next
            }
            Ok(After::PlayAgain) => Some(GameState::InRun),
            Ok(After::MainMenu) => Some(GameState::MainMenu),
            Err(_) => next,
        };
    }
    if let Some(screen) = next {
        screens.write(ChangeScreen(screen));
    }
}

/// A button that shares the run's result, where it can be shared
/// ([`crate::share::AVAILABLE`]).
fn share_button(
    mut commands: Commands,
    state: Res<State<GameState>>,
    language: Res<Language>,
    stats: Res<RunStats>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    rows: Query<(Entity, &Children), With<EndButtons>>,
    mut nodes: Query<&mut Node>,
) {
    if !crate::share::AVAILABLE {
        return;
    }
    let lang = language.0;
    let run = BestRun {
        dragons_slain: stats.dragons_slain,
        level: hero.progress.level(),
        kills: stats.kills,
        elapsed: stats.elapsed,
        chain: tuning.realms.spec(hero.realm).chain_length(),
    };
    let cleared = *state.get() == GameState::Victory;
    let text = emberbound_domain::daily::share_text(lang, hero.realm, cleared, run);
    for (row, buttons) in &rows {
        // Three buttons side by side still fit a phone held sideways.
        for button in buttons.iter() {
            if let Ok(mut node) = nodes.get_mut(button) {
                node.width = px(260);
            }
        }
        commands.entity(row).with_child((
            After::Share,
            BUTTON_ROW,
            ShareText(text.clone()),
            button(2, say(lang, Key::ShareButton), font::TITLE, 240.0),
        ));
    }
}

/// Over the end screen: the daily missions the run finished and what they
/// paid, if it did any.
fn missions_banner(
    mut commands: Commands,
    today: Res<Today>,
    state: Res<State<GameState>>,
    language: Res<Language>,
) {
    let Some((done, scales)) = crate::missions::finished(today.run, language.0) else { return };
    commands.spawn((
        DespawnOnExit(*state.get()),
        // The end screen is opaque, and with no layer of its own the banner
        // was often drawn under it.
        GlobalZIndex(theme::z::BANNER),
        Node {
            position_type: PositionType::Absolute,
            top: px(16),
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            (label(done, font::TITLE, theme::EMBER), text_shadow(font::TITLE)),
            (label(scales, font::BODY, theme::XP), text_shadow(font::BODY)),
        ],
    ));
}

/// The two ways on, the first of which Enter takes: another run, or the camp
/// (the main menu, for who keeps the simple one). After a player's first run
/// the camp comes first, so they see it (#711).
fn ways(profile: &Profile) -> [(After, Key); 2] {
    let again = (After::PlayAgain, Key::PlayAgain);
    if profile.settings.simple_menu {
        [again, (After::MainMenu, Key::MainMenu)]
    } else if profile.stats.runs == 1 {
        [(After::MainMenu, Key::ToCamp), again]
    } else {
        [again, (After::MainMenu, Key::ToCamp)]
    }
}

fn spawn_game_over(
    mut commands: Commands,
    stats: Res<RunStats>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    new_best: Res<NewBest>,
    seed: Res<RunSeed>,
    (show_seed, today): (Res<ShowSeed>, Res<Today>),
    language: Res<Language>,
) {
    let lang = language.0;
    commands.spawn((
        DespawnOnExit(GameState::GameOver),
        end_screen(
            say(lang, Key::GameOverHeadline),
            say_with(lang, Key::GameOverVerdict, &[&text(lang, Key::Hero(hero.hero))]),
            theme::HEALTH,
            &stats,
            &hero,
            tuning.realms.spec(hero.realm).chain_length(),
            stats.payout(
                false,
                profile.forge.active().gold_percent(&tuning.forge)
                    + tuning.director.trials.gold_percent_at(hero.trial),
            ),
            profile.best_run,
            new_best.0,
            show_seed.0.then_some(seed.current),
            ways(&profile),
            crate::ranking::end_line(today.score, lang),
            lang,
        ),
    ));
}

fn spawn_victory(
    mut commands: Commands,
    stats: Res<RunStats>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    new_best: Res<NewBest>,
    seed: Res<RunSeed>,
    (show_seed, today): (Res<ShowSeed>, Res<Today>),
    language: Res<Language>,
) {
    let lang = language.0;
    commands.spawn((
        DespawnOnExit(GameState::Victory),
        end_screen(
            say(lang, Key::Hero(hero.hero)),
            say(lang, Key::VictoryVerdict),
            theme::XP,
            &stats,
            &hero,
            tuning.realms.spec(hero.realm).chain_length(),
            stats.payout(
                true,
                profile.forge.active().gold_percent(&tuning.forge)
                    + tuning.director.trials.gold_percent_at(hero.trial),
            ),
            profile.best_run,
            new_best.0,
            show_seed.0.then_some(seed.current),
            ways(&profile),
            crate::ranking::end_line(today.score, lang),
            lang,
        ),
    ));
}

fn end_screen(
    headline: String,
    verdict: String,
    accent: Color,
    stats: &RunStats,
    hero: &HeroState,
    chain: u32,
    paid: Payout,
    best: Option<BestRun>,
    new_best: bool,
    seed: Option<u64>,
    ways: [(After, Key); 2],
    ranked: Option<String>,
    lang: Lang,
) -> impl Bundle {
    let [first, second] = ways;
    (
        screen_root(),
        children![(
            fit_content(8.0),
            children![
                (
                    centered_label(headline, font::HEADLINE, accent),
                    TextShadow { color: accent.darker(0.35), ..text_shadow(font::HEADLINE) },
                ),
                centered_label(verdict, font::BODY, theme::MUTED),
                ranked_line(ranked),
                // Side by side, so a phone held sideways has the height for
                // the buttons (#375): what the run did on the left, what it
                // won on the right. A narrow window shrinks the whole screen.
                (
                    Node {
                        column_gap: px(COLUMN_GAP),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::FlexStart,
                        ..default()
                    },
                    children![
                        (
                            Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: px(10),
                                ..default()
                            },
                            children![
                                summary(stats, hero, chain, paid, lang),
                                objectives(&stats.objectives, stats.objectives_past, lang)
                            ],
                        ),
                        (
                            Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: px(10),
                                width: px(WON_COLUMN),
                                ..default()
                            },
                            children![
                                best_run(best, new_best, lang),
                                taken_boons(),
                                run_gear(),
                                run_achievements()
                            ],
                        ),
                    ],
                ),
                (
                    EndButtons,
                    Node { column_gap: px(20), margin: UiRect::top(px(6)), ..default() },
                    children![
                        (first.0, BUTTON_ROW, button(0, say(lang, first.1), font::TITLE, 320.0)),
                        (second.0, BUTTON_ROW, button(1, say(lang, second.1), font::TITLE, 320.0)),
                    ],
                ),
                seed_line(seed, lang),
            ],
        )],
    )
}

/// What the run was worth in the day's ranking, and, once the server has
/// answered who joined, where they stand.
#[derive(Component)]
struct RankedLine;

fn ranked_line(line: Option<String>) -> impl Bundle {
    let display = if line.is_some() { Display::Flex } else { Display::None };
    (
        Node { display, ..default() },
        children![(RankedLine, centered_label(line.unwrap_or_default(), font::BODY, theme::XP))],
    )
}

/// Adds the player's place once it is heard. The answer that was there when
/// the run ended is an older one's.
fn tell_place(
    ranking: Res<Ranking>,
    today: Res<Today>,
    language: Res<Language>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    mut lines: Query<&mut Text, With<RankedLine>>,
) {
    let sent = profile.ranking.joined && profile.ranking.sent.is_some() && !ranking.asking;
    let best = today.score.is_some_and(|(_, best)| best);
    let Some((score, _)) = today.score.filter(|_| sent && best) else { return };
    let Some(told) = ranking.standings.as_ref().filter(|told| told.day == today.day) else { return };
    // One from before this run says nothing of it.
    if let Some(you) = told.you.filter(|you| you.points == score.points) {
        let line = crate::ranking::place_line(&score, &you, told.players, &tuning.ranking.prizes, language.0);
        for mut text in &mut lines {
            set_text(&mut text, line.clone());
        }
    }
}

/// Whether the end screens name the run's seed: with `?debug`, so a bug report
/// can name the run and it can be played again. Players see none.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct ShowSeed(pub bool);

#[derive(Component)]
struct SeedLine;

fn seed_line(seed: Option<u64>, lang: Lang) -> impl Bundle {
    let line = seed.map(|seed| say_with(lang, Key::RunSeed, &[&seed]));
    let display = if line.is_some() { Display::Flex } else { Display::None };
    (
        SeedLine,
        Node { display, ..default() },
        centered_label(line.unwrap_or_default(), font::SMALL, theme::MUTED),
    )
}

/// The gap between the end screen's two columns.
const COLUMN_GAP: f32 = 32.0;
/// The width of the end screen's right column (the run's best, boons, gear
/// and achievements): twelve boons to a row.
const WON_COLUMN: f32 = 12.0 * (ICON_SIZE + 6.0);

/// "NEW BEST!" when the finished run set the record, otherwise the record
/// to beat. Where that is too long for a line, it breaks between its parts.
pub(crate) fn best_run(best: Option<BestRun>, new_best: bool, lang: Lang) -> impl Bundle {
    let (text, size, color) = match best {
        Some(_) if new_best => (say(lang, Key::NewBest), font::TITLE, theme::XP),
        Some(best) => (
            say_with(
                lang,
                Key::BestRun,
                &[&best.dragons_slain, &best.chain, &best.level, &best.kills, &clock(best.elapsed)],
            ),
            font::BODY,
            theme::MUTED,
        ),
        None => (String::new(), font::BODY, theme::MUTED),
    };
    // The lexicon sets the parts two spaces apart.
    let parts: Vec<String> = text.split("  ").map(|part| part.trim().to_owned()).collect();
    (
        BestLine,
        Node {
            // As wide as it may be, so that both its lines are measured.
            width: percent(100),
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            column_gap: px(16),
            ..default()
        },
        Children::spawn(SpawnIter(
            parts.into_iter().map(move |part| (label(part, size, color), TextLayout::no_wrap())),
        )),
    )
}

/// The line of the best run, a label for each of its parts.
#[derive(Component)]
pub(crate) struct BestLine;

/// The line of the achievements the run unlocked, filled in once the app
/// has weighed the finished run (the frame after the screen appears).
#[derive(Component)]
struct RunUnlocks;

fn run_achievements() -> impl Bundle {
    (
        RunUnlocks,
        Node { display: Display::None, max_width: px(WON_COLUMN), ..default() },
        centered_label("", font::SMALL, theme::XP),
    )
}

/// "Achievements unlocked: Blazing, First Steps", or nothing for a run
/// that unlocked none.
fn list_run_achievements(
    unlocked: Option<Res<RunAchievements>>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    mut lines: Query<(Ref<RunUnlocks>, &mut Text, &mut Node)>,
) {
    let Some(unlocked) = unlocked else { return };
    let lang = language.0;
    for (line, mut text, mut node) in &mut lines {
        if !(unlocked.is_changed() || line.is_added()) {
            continue;
        }
        let names: Vec<String> = unlocked
            .0
            .iter()
            .map(|&id| match tuning.achievements.get(id) {
                Some(achievement) => crate::achievements::name(lang, achievement, true),
                None => say(lang, Key::AchievementName(id)),
            })
            .collect();
        let shown = if names.is_empty() { Display::None } else { Display::Flex };
        if node.display != shown {
            node.display = shown;
        }
        set_text(&mut text, format!("{}: {}", say(lang, Key::AchievementsThisRun), names.join(", ")));
    }
}

/// The block of the gear the run found (#139), filled in once the app has
/// weighed the finished run (the frame after the screen appears): "Item
/// found!" over a row per item, its picture and its name in its rarity's
/// colour (and what an item already owned became), each row popping in after
/// the one before it.
#[derive(Component)]
struct RunFinds;

fn run_gear() -> impl Bundle {
    (
        RunFinds,
        Node {
            display: Display::None,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(2),
            max_width: px(WON_COLUMN),
            ..default()
        },
    )
}

/// The colour an item of `rarity` is named in.
pub(crate) fn gear_rarity_color(rarity: Rarity) -> Color {
    match rarity {
        Rarity::Common => theme::PARCHMENT,
        Rarity::Rare => theme::FROST,
        Rarity::Epic => theme::EMBER,
        Rarity::Legendary => theme::XP,
    }
}

/// One item found: its name, or for one already owned, its name and the
/// gold it became.
fn find_line(found: &Found, lang: Lang) -> String {
    let name = say(lang, Key::GearName(found.item));
    match found.duplicate_gold {
        None => name,
        Some(gold) => say_with(lang, Key::GearDuplicate, &[&name, &gold]),
    }
}

/// The side of a found item's icon, in pixels (the 16x16 glyph, doubled).
const FIND_ICON: f32 = 32.0;
/// Seconds between one found item's reveal and the next.
const REVEAL_STAGGER: f32 = 0.35;
/// Seconds one found item takes to pop in.
const REVEAL_SECONDS: f32 = 0.4;

/// A found item's row still popping in: it waits `delay` seconds, then grows
/// past its size and settles while its icon and name fade in. Presentation
/// only, timed by the frame clock.
#[derive(Component, Debug, Clone, Copy)]
struct Reveal {
    delay: f32,
    seconds: f32,
}

/// How far into its pop a row is, 0 to 1, after `seconds` past its delay.
fn reveal_progress(seconds: f32) -> f32 {
    (seconds / REVEAL_SECONDS).clamp(0.0, 1.0)
}

/// The row's scale at `progress`: from small, out past full size, back to it.
fn reveal_scale(progress: f32) -> f32 {
    // Ease out with a little overshoot ("back" easing).
    const OVERSHOOT: f32 = 1.7;
    let t = progress - 1.0;
    1.0 + (OVERSHOOT + 1.0) * t.powi(3) + OVERSHOOT * t.powi(2)
}

/// A found item's row: its icon tinted in its rarity's colour, then
/// its line, hidden until its [`Reveal`] runs.
fn find_row(library: &SpriteLibrary, found: &Found, index: usize, lang: Lang) -> impl Bundle {
    let tint = gear_rarity_color(found.rarity);
    (
        Node { column_gap: px(8), align_items: AlignItems::Center, ..default() },
        UiTransform { scale: Vec2::ZERO, ..UiTransform::IDENTITY },
        Reveal { delay: index as f32 * REVEAL_STAGGER, seconds: 0.0 },
        children![
            (
                Node { width: px(FIND_ICON), height: px(FIND_ICON), ..default() },
                crate::equipment::item_icon(library, found.item, tint.with_alpha(0.0)),
                Pickable::IGNORE,
            ),
            label(find_line(found, lang), font::SMALL, tint.with_alpha(0.0)),
        ],
    )
}

fn list_run_gear(
    mut commands: Commands,
    found: Option<Res<RunGear>>,
    scrolls: Option<Res<RunScrolls>>,
    library: Res<SpriteLibrary>,
    language: Res<Language>,
    mut blocks: Query<(Entity, Ref<RunFinds>, &mut Node)>,
) {
    let Some(found) = found else { return };
    let lang = language.0;
    let scrolls = scrolls.map_or(0, |run| run.found.len());
    for (block, marker, mut node) in &mut blocks {
        if !(found.is_changed() || marker.is_added()) {
            continue;
        }
        let nothing = found.0.is_empty() && scrolls == 0;
        let shown = if nothing { Display::None } else { Display::Flex };
        if node.display != shown {
            node.display = shown;
        }
        commands.entity(block).despawn_related::<Children>();
        // Lore scrolls (#548), kept already when they were gathered.
        if scrolls > 0 {
            let line = say_with(lang, Key::ScrollsThisRun, &[&scrolls]);
            commands.spawn((label(line, font::BODY, theme::XP), ChildOf(block)));
        }
        if found.0.is_empty() {
            continue;
        }
        let rows: Vec<_> =
            found.0.iter().enumerate().map(|(index, found)| find_row(&library, found, index, lang)).collect();
        commands.spawn((label(say(lang, Key::GearFound), font::BODY, theme::XP), ChildOf(block)));
        commands.spawn((
            Node {
                width: px(WON_COLUMN),
                column_gap: px(24),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Children::spawn(SpawnIter(rows.into_iter())),
            ChildOf(block),
        ));
    }
}

/// Pops the found items in one after another: each row grows into place
/// while its icon and name fade in, then keeps its full size and colour.
fn reveal_gear(
    mut commands: Commands,
    time: Res<Time>,
    mut rows: Query<(Entity, &mut Reveal, &mut UiTransform, &Children)>,
    mut icons: Query<&mut ImageNode>,
    mut texts: Query<&mut TextColor>,
) {
    for (row, mut reveal, mut transform, children) in &mut rows {
        let mut step = time.delta_secs();
        let waited = step.min(reveal.delay);
        reveal.delay -= waited;
        step -= waited;
        if reveal.delay > 0.0 {
            continue;
        }
        reveal.seconds += step;
        let progress = reveal_progress(reveal.seconds);
        transform.scale = Vec2::splat(reveal_scale(progress));
        let alpha = (progress * 2.0).min(1.0);
        for &child in children {
            if let Ok(mut icon) = icons.get_mut(child) {
                icon.color.set_alpha(alpha);
            }
            if let Ok(mut color) = texts.get_mut(child) {
                color.0.set_alpha(alpha);
            }
        }
        if progress >= 1.0 {
            transform.scale = Vec2::ONE;
            commands.entity(row).remove::<Reveal>();
        }
    }
}

/// The end screens' block of the run's objectives.
#[derive(Component)]
struct ObjectivesBlock;

/// One objective's row in [`ObjectivesBlock`]: its tracker line and its mark.
#[derive(Component)]
struct ObjectiveRow;

/// A row per objective of the run (its tracker line, and done or missed)
/// under a total, "Objectives 2/3", all in small type so the screen still
/// fits. A run with no objectives shows nothing. There is room under the
/// rows for what the objectives earned.
/// `past` are those done before they made way for the ones listed (#603).
fn objectives(run: &RunObjectives, past: u32, lang: Lang) -> impl Bundle {
    let rows: Vec<_> = run
        .0
        .iter()
        .map(|state| {
            let (mark, color) = if state.is_done() {
                (say(lang, Key::ObjectiveMet), theme::MOSS)
            } else {
                (say(lang, Key::ObjectiveMissed), theme::MUTED)
            };
            (upper(lang, &line(lang, state)), mark, color)
        })
        .collect();
    let done = past + run.completed();
    let tally = say_with(lang, Key::ObjectivesTally, &[&done, &(past + run.0.len() as u32)]);
    let shown = if rows.is_empty() { Display::None } else { Display::Flex };
    (
        ObjectivesBlock,
        Node {
            display: shown,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(2),
            ..default()
        },
        Children::spawn((
            Spawn(label(tally, font::SMALL, theme::EMBER)),
            SpawnIter(rows.into_iter().map(|(name, mark, color)| {
                (
                    ObjectiveRow,
                    Node {
                        // As wide as the widest, so the marks line up.
                        align_self: AlignSelf::Stretch,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: px(48),
                        min_width: px(420),
                        ..default()
                    },
                    children![label(name, font::SMALL, theme::PARCHMENT), label(mark, font::SMALL, color)],
                )
            })),
        )),
    )
}

/// The boons of the finished run, filled in by the strip.
fn taken_boons() -> impl Bundle {
    (
        BoonStrip,
        Node {
            // Not just at most: as wide as its icons, a screen's odd scale could
            // round it too narrow for the last one, which then stood under the
            // others, over what is below.
            width: px(WON_COLUMN),
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            column_gap: px(6),
            row_gap: px(6),
            ..default()
        },
    )
}

/// The run's stats, and beside them the gold it paid into the wallet, part
/// by part, in small type so the screen still fits.
/// `chain` is how many bosses the run's realm holds.
fn summary(stats: &RunStats, hero: &HeroState, chain: u32, paid: Payout, lang: Lang) -> impl Bundle {
    let mut rows = vec![
        (say(lang, Key::StatTime), clock(stats.elapsed)),
        (say(lang, Key::StatLevel), hero.progress.level().to_string()),
        (say(lang, Key::StatMonsters), stats.kills.to_string()),
        (say(lang, Key::StatDragons), format!("{}/{}", stats.dragons_slain, chain)),
    ];
    if hero.trial > 0 {
        rows.push((say(lang, Key::StatTrial), hero.trial.to_string()));
    }
    (
        panel(Node {
            column_gap: px(28),
            padding: UiRect::axes(px(24), px(12)),
            min_width: px(420),
            ..default()
        }),
        children![
            (
                Node { flex_direction: FlexDirection::Column, row_gap: px(6), ..default() },
                Children::spawn(SpawnIter(rows.into_iter().map(|(name, value)| {
                    (
                        Node {
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: px(28),
                            ..default()
                        },
                        children![
                            label(name, font::BODY, theme::MUTED),
                            label(value, font::BODY, theme::PARCHMENT)
                        ],
                    )
                }))),
            ),
            gold(paid, lang),
        ],
    )
}

/// The end screens' column of the run's gold.
#[derive(Component)]
struct GoldBlock;

/// How long the run's gold takes to count up when an end screen opens.
const COUNT_UP_SECONDS: f32 = 1.2;

/// A gold figure that counts up from nothing to `to` as the screen opens:
/// the total ("Gold earned +N") or a part's "+N". It is spawned showing
/// `to`, which [`count_up`] replaces from the first frame on.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
struct CountUp {
    to: u64,
    /// The total, in the language's own wording; otherwise a part's "+N".
    total: Option<Lang>,
    seconds: f32,
}

impl CountUp {
    /// The figure shown `seconds` in: easing out, so it slows as it lands,
    /// and exactly `to` once the count is over.
    fn shown(self) -> u64 {
        let t = (self.seconds / COUNT_UP_SECONDS).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - t) * (1.0 - t);
        ((self.to as f64) * f64::from(eased)).round() as u64
    }

    fn text(self) -> String {
        let gold = self.shown();
        match self.total {
            Some(lang) => say_with(lang, Key::GoldEarned, &[&gold]),
            None => format!("+{gold}"),
        }
    }
}

/// Counts the gold up; a figure that has landed stops counting.
fn count_up(mut commands: Commands, time: Res<Time>, mut figures: Query<(Entity, &mut CountUp, &mut Text)>) {
    for (entity, mut figure, mut text) in &mut figures {
        figure.seconds += time.delta_secs();
        set_text(&mut text, figure.text());
        if figure.seconds >= COUNT_UP_SECONDS {
            commands.entity(entity).remove::<CountUp>();
        }
    }
}

/// The parts of a run's gold that paid anything, as (name, gold).
/// What it spent (#558) is a row of its own, [`spent_row`].
fn gold_parts(paid: Payout, lang: Lang) -> Vec<(String, u64)> {
    [
        (say(lang, Key::PayKills), paid.kills),
        (say(lang, Key::PayMinutes), paid.minutes),
        (say(lang, Key::PayDragons), paid.dragons),
        (say(lang, Key::PayObjectives), paid.objectives),
        (say(lang, Key::PayClear), paid.clear_bonus),
        (say(lang, Key::PayShare), paid.greed),
        (say(lang, Key::PayGrudge), paid.grudge),
    ]
    .into_iter()
    .filter(|(_, gold)| *gold > 0)
    .collect()
}

/// A row of the gold column: a part's name and its figure beside it.
fn gold_row() -> Node {
    Node { justify_content: JustifyContent::SpaceBetween, column_gap: px(24), ..default() }
}

/// The row for what the run spent at the goblin merchant (#558), if it did.
fn spent_row(paid: Payout, lang: Lang) -> Option<impl Bundle> {
    (paid.spent > 0).then(|| {
        (
            gold_row(),
            children![
                label(say(lang, Key::PaySpent), font::SMALL, theme::MUTED),
                label(format!("-{}", paid.spent), font::SMALL, theme::PARCHMENT),
            ],
        )
    })
}

/// "Gold earned +N" over a row for each part of the run's gold that paid
/// anything, and one for what it spent.
fn gold(paid: Payout, lang: Lang) -> impl Bundle {
    (
        GoldBlock,
        Node { flex_direction: FlexDirection::Column, row_gap: px(2), min_width: px(220), ..default() },
        Children::spawn((
            Spawn((
                label(say_with(lang, Key::GoldEarned, &[&paid.total()]), font::SMALL, theme::XP),
                CountUp { to: paid.total(), total: Some(lang), seconds: 0.0 },
            )),
            SpawnIter(gold_parts(paid, lang).into_iter().map(|(name, gold)| {
                (
                    gold_row(),
                    children![
                        label(name, font::SMALL, theme::MUTED),
                        (
                            label(format!("+{gold}"), font::SMALL, theme::PARCHMENT),
                            CountUp { to: gold, total: None, seconds: 0.0 },
                        )
                    ],
                )
            })),
            SpawnIter(spent_row(paid, lang).into_iter()),
        )),
    )
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::state::app::StatesPlugin;
    use emberbound_domain::bestiary::MonsterKind;
    use emberbound_domain::objective::{EliteTrait, Objective, ObjectiveState};

    use super::*;

    fn app(objectives: Vec<ObjectiveState>) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, emberbound_core::CorePlugin))
            .init_resource::<ShowSeed>();
        app.world_mut().resource_mut::<RunStats>().objectives = RunObjectives(objectives);
        app.world_mut().run_system_once(spawn_game_over).unwrap();
        app.update();
        app
    }

    /// Each row's two texts, the line and the mark, in the block's order.
    fn rows(app: &mut App) -> Vec<(String, String)> {
        let block =
            app.world_mut().query_filtered::<Entity, With<ObjectivesBlock>>().single(app.world()).unwrap();
        let world = app.world();
        let rows: Vec<Entity> = world.get::<Children>(block).unwrap().to_vec();
        rows.into_iter()
            .filter(|&row| world.get::<ObjectiveRow>(row).is_some())
            .map(|row| {
                let texts: Vec<String> = world
                    .get::<Children>(row)
                    .unwrap()
                    .to_vec()
                    .into_iter()
                    .map(|child| world.get::<Text>(child).unwrap().0.clone())
                    .collect();
                (texts[0].clone(), texts[1].clone())
            })
            .collect()
    }

    fn tally_and_display(app: &mut App) -> (String, Display) {
        let (block, node) = app
            .world_mut()
            .query_filtered::<(Entity, &Node), With<ObjectivesBlock>>()
            .single(app.world())
            .unwrap();
        let display = node.display;
        let world = app.world();
        let first = world.get::<Children>(block).unwrap()[0];
        (world.get::<Text>(first).unwrap().0.clone(), display)
    }

    #[test]
    fn the_camp_comes_first_after_the_first_run_only() {
        let mut profile = Profile::default();
        let first = |profile: &Profile| ways(profile)[0].0;
        profile.stats.runs = 1;
        assert_eq!(ways(&profile)[0], (After::MainMenu, Key::ToCamp));
        profile.stats.runs = 2;
        assert_eq!(first(&profile), After::PlayAgain);
        (profile.stats.runs, profile.settings.simple_menu) = (1, true);
        assert_eq!(ways(&profile), [(After::PlayAgain, Key::PlayAgain), (After::MainMenu, Key::MainMenu)]);
    }

    #[test]
    fn the_fallen_screen_lists_each_objective_and_the_total() {
        let hunt = Objective::Hunter { kind: MonsterKind::Bat, count: 3 };
        let mut app = app(vec![
            ObjectiveState { progress: 3, ..ObjectiveState::new(hunt) },
            ObjectiveState::new(Objective::Relic { at: (4, 5) }),
            ObjectiveState::new(Objective::Elite { kind: MonsterKind::Slime, quirk: EliteTrait::Shielded }),
        ]);
        assert_eq!(tally_and_display(&mut app), ("OBJECTIVES 1/3".to_owned(), Display::Flex));
        assert_eq!(
            rows(&mut app),
            [
                ("HUNT DUSK BAT: 3/3".to_owned(), "DONE".to_owned()),
                ("RECOVER THE RELIC".to_owned(), "MISSED".to_owned()),
                ("SLAY THE ELITE: SHIELDED BOG SLIME".to_owned(), "MISSED".to_owned()),
            ]
        );
    }

    /// The whole screen laid out as the game does it, without a window or a
    /// GPU: nothing in the right column lies over what is below it, however
    /// many lines each part takes (#75).
    #[test]
    fn what_a_run_won_never_overlaps() {
        use bevy::render::RenderPlugin;
        use bevy::render::settings::{RenderCreation, WgpuSettings};

        // An iPad (its scale no whole number, where a strip as wide as its icons
        // came out too narrow for them), a phone and a computer.
        let screens = [(2420, 1668, 2.0), (2556, 1179, 3.0), (1280, 720, 1.0)];
        for ((width, height, scale), boons) in
            screens.into_iter().flat_map(|screen| [1, 2, 3, 5, 15].map(|boons| (screen, boons)))
        {
            let mut app = App::new();
            app.add_plugins(
                DefaultPlugins
                    .set(RenderPlugin {
                        render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                            backends: None,
                            ..default()
                        })),
                        ..default()
                    })
                    .set(WindowPlugin {
                        primary_window: Some(Window {
                            resolution: bevy::window::WindowResolution::new(width, height)
                                .with_scale_factor_override(scale),
                            ..default()
                        }),
                        ..default()
                    })
                    .disable::<bevy::log::LogPlugin>()
                    .disable::<bevy::audio::AudioPlugin>()
                    .disable::<bevy::gilrs::GilrsPlugin>()
                    .disable::<bevy::winit::WinitPlugin>(),
            );
            app.add_plugins((emberbound_core::CorePlugin, theme::plugin)).init_resource::<ShowSeed>();
            app.finish();
            app.cleanup();
            let world = app.world_mut();
            world.spawn(Camera2d);
            world.run_system_once(spawn_game_over).unwrap();
            let best = BestRun { dragons_slain: 2, chain: 5, level: 14, kills: 1234, elapsed: 615.0 };
            let line = world.query_filtered::<Entity, With<BestLine>>().single(world).unwrap();
            let column = world.get::<ChildOf>(line).unwrap().parent();
            world.entity_mut(line).despawn();
            let line = world.spawn(best_run(Some(best), false, Lang::En)).id();
            world.entity_mut(column).insert_children(0, &[line]);
            let strip = world.query_filtered::<Entity, With<BoonStrip>>().single(world).unwrap();
            for _ in 0..boons {
                let icon =
                    Node { width: px(ICON_SIZE), height: px(ICON_SIZE), flex_shrink: 0.0, ..default() };
                world.spawn((icon, ChildOf(strip)));
            }
            let (mut text, mut node) =
                world.query_filtered::<(&mut Text, &mut Node), With<RunUnlocks>>().single_mut(world).unwrap();
            text.0 = "ACHIEVEMENTS UNLOCKED: FIRST STEPS".into();
            node.display = Display::Flex;
            for _ in 0..3 {
                app.update();
            }
            let world = app.world();
            // The top and the bottom of all that a part of the column shows.
            let extent = |part: Entity| {
                let mut span: Option<(f32, f32)> = None;
                let held = world.get::<Children>(part).map(|held| held.to_vec()).unwrap_or_default();
                for entity in held.into_iter().chain([part]) {
                    let node = world.get::<ComputedNode>(entity).unwrap();
                    let middle = world.get::<UiGlobalTransform>(entity).unwrap().translation.y;
                    let (top, bottom) = (middle - node.size.y * 0.5, middle + node.size.y * 0.5);
                    if node.size.y > 0.0 {
                        span = Some(span.map_or((top, bottom), |(t, b)| (t.min(top), b.max(bottom))));
                    }
                }
                span
            };
            let spans: Vec<_> = world.get::<Children>(column).unwrap().iter().filter_map(extent).collect();
            assert!(spans.len() >= 3, "the best run, the boons and the achievements: {spans:?}");
            for two in spans.windows(2) {
                assert!(two[0].1 <= two[1].0 + 0.5, "{boons} boons at {width}x{height}: {spans:?}");
            }
        }
    }

    /// The seed is for bug reports: players never see one.
    #[test]
    fn the_seed_shows_only_when_asked_for() {
        for asked in [false, true] {
            let mut app = app(Vec::new());
            let world = app.world_mut();
            let lines: Vec<Entity> = world.query_filtered::<Entity, With<SeedLine>>().iter(world).collect();
            for line in lines {
                world.entity_mut(line).despawn();
            }
            world.insert_resource(ShowSeed(asked));
            world.run_system_once(spawn_victory).unwrap();
            let (text, node) =
                world.query_filtered::<(&Text, &Node), With<SeedLine>>().single(world).unwrap();
            assert_eq!(text.0.starts_with("SEED"), asked, "{}", text.0);
            assert_eq!(node.display == Display::None, !asked);
        }
    }

    /// Space strikes as well as confirms: whoever still mashes it as they
    /// fall sees what the run gave them first.
    #[test]
    fn blows_meant_for_the_fight_do_not_start_the_next_run() {
        let mut app = app(Vec::new());
        let frame = Duration::from_millis(100);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(frame))
            .add_message::<MenuPressed>()
            .init_resource::<Arming>()
            .add_systems(Update, choose);
        app.update();
        app.world_mut().run_system_once(arm).unwrap();
        let mut buttons = app.world_mut().query::<(Entity, &After)>();
        let again = buttons.iter(app.world()).find(|(_, after)| **after == After::PlayAgain).unwrap().0;
        let press = |app: &mut App| {
            app.world_mut().write_message(MenuPressed { item: again, step: 1 });
            app.update();
            app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().count()
        };
        // Five blows a second, for longer than the first wait.
        for _ in 0..8 {
            assert_eq!(press(&mut app), 0);
            app.update();
        }
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(press(&mut app), 1, "a press after a moment's calm counts");
    }

    /// A Share button that can only fail is worse than none: on a computer the
    /// end screen has just the other two.
    #[test]
    fn a_run_can_be_shared_only_where_there_is_somewhere_to() {
        let mut app = app(Vec::new());
        app.world_mut().run_system_once(share_button).unwrap();
        let mut buttons = app.world_mut().query::<&After>();
        let buttons: Vec<After> = buttons.iter(app.world()).copied().collect();
        assert!(buttons.contains(&After::PlayAgain) && buttons.contains(&After::MainMenu), "{buttons:?}");
        assert_eq!(buttons.contains(&After::Share), crate::share::AVAILABLE, "{buttons:?}");
    }

    #[test]
    fn the_end_screen_tells_the_missions_the_run_finished() {
        use emberbound_domain::daily::Tally;
        for (done, words) in
            [(0, None), (1, Some("DAILY MISSION DONE!")), (2, Some("2 DAILY MISSIONS DONE!"))]
        {
            let mut app = app(Vec::new());
            app.world_mut().resource_mut::<Today>().run = Tally { done, scales: 6 };
            app.world_mut().run_system_once(missions_banner).unwrap();
            let mut layers = app.world_mut().query::<&GlobalZIndex>();
            let over = layers.iter(app.world()).any(|layer| layer.0 > 0);
            assert_eq!(over, done > 0, "it lies over the opaque screen");
            let mut texts = app.world_mut().query::<&Text>();
            let texts: Vec<&str> = texts.iter(app.world()).map(|text| text.0.as_str()).collect();
            assert_eq!(texts.iter().find(|text| text.contains("MISSION")).copied(), words, "{texts:?}");
            assert_eq!(texts.contains(&"+6 DRAGON SCALES"), done > 0);
        }
    }

    #[test]
    fn the_end_screen_lists_what_the_run_unlocked() {
        use emberbound_domain::achievements::AchievementId;

        let mut app = app(Vec::new());
        app.add_systems(Update, list_run_achievements);
        app.init_resource::<RunAchievements>();
        app.update();
        let line = |app: &mut App| {
            let (text, node) = app
                .world_mut()
                .query_filtered::<(&Text, &Node), With<RunUnlocks>>()
                .single(app.world())
                .unwrap();
            (text.0.clone(), node.display)
        };
        assert_eq!(line(&mut app).1, Display::None, "nothing unlocked yet");
        app.world_mut().resource_mut::<RunAchievements>().0 =
            vec![AchievementId::Blazing, AchievementId::FirstSteps];
        app.update();
        assert_eq!(line(&mut app), ("ACHIEVEMENTS UNLOCKED: BLAZING, FIRST STEPS".to_owned(), Display::Flex));
    }

    #[test]
    fn the_end_screen_shows_the_gear_the_run_found() {
        use emberbound_domain::gear::GearId;

        let mut app = app(Vec::new());
        app.add_systems(Update, list_run_gear);
        app.init_resource::<RunGear>();
        app.update();
        let block = |app: &mut App| {
            let (block, node) = app
                .world_mut()
                .query_filtered::<(Entity, &Node), With<RunFinds>>()
                .single(app.world())
                .unwrap();
            let display = node.display;
            let world = app.world();
            let mut texts = Vec::new();
            for child in world.get::<Children>(block).map(|c| c.to_vec()).unwrap_or_default() {
                match world.get::<Text>(child) {
                    Some(text) => texts.push((text.0.clone(), None)),
                    None => texts.extend(world.get::<Children>(child).unwrap().iter().map(|row| {
                        let parts = world.get::<Children>(row).unwrap();
                        let icon = world.get::<ImageNode>(parts[0]).unwrap();
                        let line = parts[1];
                        let color = world.get::<TextColor>(line).unwrap().0;
                        assert_eq!(icon.color, color, "the icon is tinted like the name");
                        (world.get::<Text>(line).unwrap().0.clone(), Some(color.with_alpha(1.0)))
                    })),
                }
            }
            (texts, display)
        };
        assert_eq!(block(&mut app), (Vec::new(), Display::None), "nothing found yet");
        app.world_mut().resource_mut::<RunGear>().0 = vec![
            Found { item: GearId::WindstriderBoots, rarity: Rarity::Legendary, duplicate_gold: None },
            Found { item: GearId::CopperRing, rarity: Rarity::Common, duplicate_gold: Some(20) },
        ];
        app.update();
        app.update();
        assert_eq!(
            block(&mut app),
            (
                vec![
                    ("ITEM FOUND!".to_owned(), None),
                    ("WINDSTRIDER BOOTS".to_owned(), Some(theme::XP)),
                    ("COPPER RING (ALREADY OWNED: +¤20)".to_owned(), Some(theme::PARCHMENT)),
                ],
                Display::Flex
            )
        );
        app.world_mut().resource_mut::<RunGear>().0.clear();
        app.update();
        app.update();
        assert_eq!(block(&mut app), (Vec::new(), Display::None), "a run that found nothing shows nothing");
    }

    #[test]
    fn found_items_pop_in_one_after_another_and_settle() {
        use bevy::time::TimeUpdateStrategy;
        use emberbound_domain::gear::GearId;
        use std::time::Duration;

        let mut app = app(Vec::new());
        app.add_systems(Update, (list_run_gear, reveal_gear).chain());
        app.init_resource::<RunGear>();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(50)));
        app.world_mut().resource_mut::<RunGear>().0 = vec![
            Found { item: GearId::WindstriderBoots, rarity: Rarity::Legendary, duplicate_gold: None },
            Found { item: GearId::CopperRing, rarity: Rarity::Common, duplicate_gold: None },
        ];
        app.update();
        app.update();
        let rows = |app: &mut App| {
            let mut rows: Vec<(f32, f32, bool)> = app
                .world_mut()
                .query::<(&UiTransform, &Children, Option<&Reveal>)>()
                .iter(app.world())
                .filter(|(_, children, _)| {
                    children.len() == 2 && app.world().get::<ImageNode>(children[0]).is_some()
                })
                .map(|(transform, children, reveal)| {
                    let alpha = app.world().get::<TextColor>(children[1]).unwrap().0.alpha();
                    (transform.scale.x, alpha, reveal.is_some())
                })
                .collect();
            rows.sort_by(|a, b| b.0.total_cmp(&a.0));
            rows
        };
        let early = rows(&mut app);
        assert_eq!(early.len(), 2);
        assert!(early[0].0 > 0.0 && early[0].0 < 1.0, "the first item is popping in: {early:?}");
        assert_eq!((early[1].0, early[1].1), (0.0, 0.0), "the second waits its turn: {early:?}");
        for _ in 0..40 {
            app.update();
        }
        assert_eq!(rows(&mut app), vec![(1.0, 1.0, false); 2], "both settle at full size and colour");
    }

    #[test]
    fn the_reveal_starts_small_overshoots_and_settles() {
        assert_eq!(reveal_scale(0.0), 0.0);
        assert!((reveal_scale(1.0) - 1.0).abs() < 1e-6);
        assert!((0..=20).any(|i| reveal_scale(i as f32 / 20.0) > 1.05), "it grows past full size");
        assert_eq!(reveal_progress(-1.0), 0.0);
        assert_eq!(reveal_progress(REVEAL_SECONDS * 2.0), 1.0);
    }

    #[test]
    fn a_run_with_no_objectives_shows_no_objectives_block() {
        let mut app = app(Vec::new());
        assert!(rows(&mut app).is_empty());
        assert_eq!(tally_and_display(&mut app).1, Display::None);
    }

    /// The gold column's texts, in order: the total, then each part's name
    /// and gold.
    fn gold_texts(app: &mut App) -> Vec<String> {
        let block = app.world_mut().query_filtered::<Entity, With<GoldBlock>>().single(app.world()).unwrap();
        let world = app.world();
        let mut texts = Vec::new();
        for child in world.get::<Children>(block).unwrap().to_vec() {
            match world.get::<Text>(child) {
                Some(text) => texts.push(text.0.clone()),
                None => texts.extend(
                    world
                        .get::<Children>(child)
                        .unwrap()
                        .iter()
                        .map(|part| world.get::<Text>(part).unwrap().0.clone()),
                ),
            }
        }
        texts
    }

    #[test]
    fn the_fallen_screen_shows_the_gold_the_run_paid() {
        let hunt = Objective::Hunter { kind: MonsterKind::Bat, count: 3 };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, emberbound_core::CorePlugin))
            .init_resource::<ShowSeed>();
        {
            let mut stats = app.world_mut().resource_mut::<RunStats>();
            stats.objectives =
                RunObjectives(vec![ObjectiveState { progress: 3, ..ObjectiveState::new(hunt) }]);
            stats.kills = 12;
            stats.elapsed = 125.0;
        }
        app.world_mut().run_system_once(spawn_game_over).unwrap();
        app.update();
        // 12 kills, two full minutes and one objective; no dragons, no clear.
        assert_eq!(
            gold_texts(&mut app),
            ["EARNED +¤107", "MONSTERS", "+12", "MINUTES", "+20", "OBJECTIVES", "+75"]
        );
    }

    #[test]
    fn gold_spent_at_the_merchant_is_a_row_and_off_the_total() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, emberbound_core::CorePlugin))
            .init_resource::<ShowSeed>();
        {
            let mut stats = app.world_mut().resource_mut::<RunStats>();
            stats.kills = 80;
            assert!(stats.spend(45));
        }
        app.world_mut().run_system_once(spawn_game_over).unwrap();
        app.update();
        assert_eq!(gold_texts(&mut app), ["EARNED +¤35", "MONSTERS", "+80", "GOBLIN TRADER", "-45"]);
    }

    #[test]
    fn the_gold_counts_up_and_lands_on_what_was_paid() {
        let figure = CountUp { to: 107, total: None, seconds: 0.0 };
        assert_eq!(figure.shown(), 0);
        let halfway = CountUp { seconds: COUNT_UP_SECONDS / 2.0, ..figure }.shown();
        assert!(halfway > 107 / 2 && halfway < 107, "it eases out: {halfway}");
        assert_eq!(CountUp { seconds: COUNT_UP_SECONDS, ..figure }.shown(), 107);
        assert_eq!(CountUp { seconds: 99.0, ..figure }.shown(), 107);
        assert_eq!(CountUp { to: u64::MAX, seconds: 99.0, ..figure }.shown(), u64::MAX);

        // On the screen: the total and every part count, then stop.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, emberbound_core::CorePlugin))
            .init_resource::<ShowSeed>()
            .add_systems(Update, count_up)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(100),
            ));
        app.world_mut().resource_mut::<RunStats>().kills = 12;
        app.world_mut().run_system_once(spawn_game_over).unwrap();
        app.update();
        app.update();
        let counting = gold_texts(&mut app);
        assert_eq!(counting[1], "MONSTERS");
        assert!(counting[0] != "EARNED +¤12" && counting[2] != "+12", "{counting:?}");
        for _ in 0..20 {
            app.update();
        }
        assert_eq!(gold_texts(&mut app), ["EARNED +¤12", "MONSTERS", "+12"]);
        assert!(app.world_mut().query::<&CountUp>().iter(app.world()).next().is_none(), "the count is over");
    }
}
