//! The game at the spark bowl in the dragon meadow (#650): for half a minute
//! sparks light up over the grass, and the dragon, who flies where the hero
//! runs, catches those it passes through. The rules are the domain's
//! (`emberbound_domain::bond`); here they are drawn, counted on a panel and
//! the most points kept in the profile, where they earn that dragon hearts.
//! Leaving the meadow or the camp ends the game.

use bevy::prelude::*;
use emberbound_core::{
    FxRng, GameCue, GameState, HeroState, Language, PlayerProfile, RunSetup, SpriteId, SpriteLibrary, Tuning,
    YSort, layer,
};
use emberbound_domain::bond::{BondRules, Chase, Spark};
use emberbound_domain::hub::PlaceId;
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::ports::RandomSource;
use emberbound_domain::profile::DragonId;

use super::{CampHero, stage};
use crate::achievements::TopBoard;
use crate::theme::{self, font};
use crate::widgets::{label, panel, say, say_with, set_text, text_shadow};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Meadow>()
        .add_systems(OnEnter(GameState::Hearth), open.in_set(RunSetup::Spawn))
        .add_systems(
            Update,
            (play, show_sparks, show_board)
                .chain()
                .after(super::show_bubble)
                .run_if(in_state(GameState::Hearth)),
        );
}

/// How long what a game came to stays on the board.
const RESULT_SECONDS: f32 = 6.0;
/// How high over the grass a spark floats, how far it bobs, and how much
/// larger than its art it is, plain and golden.
const FLOAT: f32 = 7.0;
const BOB: f32 = 1.6;
const BOB_RATE: f32 = 5.0;
const PLAIN: f32 = 1.4;
const GOLDEN: f32 = 2.0;
const GOLDEN_TINT: Color = Color::srgb(1.0, 0.92, 0.35);
/// The share of its burning a spark dwindles over, at the end.
const DWINDLE: f32 = 0.3;
const BOARD_TOP: f32 = 14.0;
const BOARD_WIDTH: f32 = 460.0;

/// The game being played, and what the last one came to.
#[derive(Resource, Debug, Default)]
pub(super) struct Meadow {
    game: Option<Chase>,
    /// Sparks caught so far, for the climbing sound.
    caught: u8,
    result: Option<Outcome>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Outcome {
    dragon: DragonId,
    points: u32,
    best: u32,
    /// Hearts won by it.
    won: u32,
    shown: f32,
}

/// A spark over the meadow, by its number in the game.
#[derive(Component, Debug)]
struct Lit(u32);
#[derive(Component)]
struct Board;
/// The board's lines, the large one first.
#[derive(Component)]
struct Line(usize);

/// Clears the meadow and hangs the board, unseen.
fn open(mut commands: Commands, mut meadow: ResMut<Meadow>) {
    *meadow = Meadow::default();
    commands
        .spawn((
            DespawnOnExit(GameState::Hearth),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                top: px(BOARD_TOP),
                left: px(0),
                right: px(0),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Board,
                TopBoard,
                Visibility::Hidden,
                Pickable::IGNORE,
                panel(Node {
                    width: px(BOARD_WIDTH),
                    padding: UiRect::axes(px(14), px(8)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(4),
                    ..default()
                }),
                children![
                    (
                        Line(0),
                        label("", font::TITLE, theme::XP),
                        TextLayout::new(Justify::Center, LineBreak::NoWrap),
                        text_shadow(font::TITLE)
                    ),
                    (
                        Line(1),
                        label("", font::SMALL, theme::PARCHMENT),
                        TextLayout::justify(Justify::Center),
                        text_shadow(font::SMALL)
                    ),
                ],
            ));
        });
}

/// Plays the game on, from the bowl's word to its end.
#[allow(clippy::too_many_arguments)]
fn play(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: Res<HeroState>,
    dragon: Query<&stage::Dragon>,
    mut camp: ResMut<CampHero>,
    mut meadow: ResMut<Meadow>,
    mut profile: ResMut<PlayerProfile>,
    mut rng: ResMut<FxRng>,
    mut cues: MessageWriter<GameCue>,
) {
    let meadow = &mut *meadow;
    if let Some(result) = &mut meadow.result {
        result.shown += time.delta_secs();
        if result.shown > RESULT_SECONDS {
            meadow.result = None;
        }
    }
    if !camp.playing {
        return;
    }
    let (hub, rules) = (&tuning.hub, &tuning.bond);
    if meadow.game.is_none() {
        meadow.result = None;
        meadow.caught = 0;
    }
    let game = meadow.game.get_or_insert_with(|| Chase::new(&rules.chase));
    if let Ok(dragon) = dragon.single() {
        let spot = || hub.spot_in(PlaceId::Meadow, || rng.range(-1.0, 1.0)).unwrap_or(hub.start);
        for _ in game.step(time.delta_secs().min(0.1), dragon.at.into(), &rules.chase, spot) {
            meadow.caught = meadow.caught.saturating_add(1);
            cues.write(GameCue::Spark { streak: meadow.caught });
        }
    }
    let left = camp.at.and_then(|at| hub.place_at(at)) != Some(PlaceId::Meadow);
    if !game.over() && !left {
        return;
    }
    camp.playing = false;
    let points = game.points;
    meadow.game = None;
    let bond = profile.bond(hero.dragon);
    let mut after = bond;
    after.best = bond.best.max(points);
    // Only a new best is a change to save.
    if after != bond {
        profile.bonds.insert(hero.dragon, after);
    }
    let won = rules.hearts(after) - rules.hearts(bond);
    if won > 0 {
        cues.write(GameCue::Wish);
    }
    meadow.result = Some(Outcome { dragon: hero.dragon, points, best: after.best, won, shown: 0.0 });
}

/// Draws every spark where the game has it.
fn show_sparks(
    time: Res<Time>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    meadow: Res<Meadow>,
    mut lit: Query<(Entity, &Lit, &mut Transform)>,
    mut commands: Commands,
) {
    let rules = &tuning.bond.chase;
    let sparks: &[Spark] = meadow.game.as_ref().map_or(&[], |game| &game.sparks);
    let stand = |spark: &Spark| {
        let bob = (time.elapsed_secs() * BOB_RATE + spark.id as f32).sin() * BOB;
        let at = Vec2::from(spark.at(rules)) + Vec2::Y * (FLOAT + bob);
        let full = if spark.golden { GOLDEN } else { PLAIN };
        let size = full * (spark.left(rules) / DWINDLE).clamp(0.1, 1.0);
        Transform::from_translation(stage::to_world(at).extend(layer::ACTORS)).with_scale(Vec3::splat(size))
    };
    for (entity, &Lit(id), mut transform) in &mut lit {
        match sparks.iter().find(|spark| spark.id == id) {
            // The y-sort owns its depth.
            Some(spark) => {
                let to = stand(spark);
                transform.translation = to.translation.truncate().extend(transform.translation.z);
                transform.scale = to.scale;
            }
            None => commands.entity(entity).despawn(),
        }
    }
    for spark in sparks.iter().filter(|spark| !lit.iter().any(|(_, lit, _)| lit.0 == spark.id)) {
        let mut sprite = library.sprite(SpriteId::EmberOrb);
        if spark.golden {
            sprite.color = GOLDEN_TINT;
        }
        commands.spawn((Lit(spark.id), sprite, stand(spark), YSort, DespawnOnExit(GameState::Hearth)));
    }
}

/// The board's two lines, while there is a game or its outcome.
fn lines(meadow: &Meadow, rules: &BondRules, lang: Lang) -> Option<[String; 2]> {
    if let Some(game) = &meadow.game {
        let head = say_with(lang, Key::ChaseScore, &[&game.points, &(game.left.ceil() as u32)]);
        let next = match rules.next_medal(game.points) {
            Some(points) => say_with(lang, Key::ChaseNext, &[&points]),
            None => say(lang, Key::ChaseAll),
        };
        return Some([head, next]);
    }
    let result = meadow.result?;
    let head = say_with(lang, Key::ChaseResult, &[&result.points, &result.best]);
    let foot = if result.won > 0 {
        let name = say(lang, Key::Companion(result.dragon));
        let percent = (rules.breath * 100.0).round() as u32 * result.won;
        say_with(lang, Key::ChaseWon, &[&name, &result.won, &percent])
    } else {
        match rules.next_medal(result.best) {
            Some(points) => say_with(lang, Key::ChaseNext, &[&points]),
            None => say(lang, Key::ChaseAll),
        }
    };
    Some([head, foot])
}

fn show_board(
    tuning: Res<Tuning>,
    language: Res<Language>,
    meadow: Res<Meadow>,
    mut board: Query<&mut Visibility, With<Board>>,
    mut texts: Query<(&Line, &mut Text)>,
) {
    let lines = lines(&meadow, &tuning.bond, language.0);
    for mut visibility in &mut board {
        visibility.set_if_neq(if lines.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    }
    let Some(lines) = lines else { return };
    for (&Line(index), mut text) in &mut texts {
        set_text(&mut text, lines[index].clone());
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::hub::HubTable;

    use super::*;

    fn game() -> App {
        let mut app = super::super::tests::app();
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ));
        let meadow = HubTable::shipped().place(PlaceId::Meadow).unwrap().at;
        app.world_mut().resource_mut::<CampHero>().at = Some(meadow);
        app.update();
        app.world_mut().resource_mut::<CampHero>().play();
        app.update();
        app
    }

    fn board(app: &mut App) -> Option<String> {
        let mut boards = app.world_mut().query_filtered::<&Visibility, With<Board>>();
        let shown = *boards.single(app.world()).unwrap() == Visibility::Inherited;
        let mut texts = app.world_mut().query::<(&Line, &Text)>();
        shown.then(|| texts.iter(app.world()).find(|(line, _)| line.0 == 0).unwrap().1.0.clone())
    }

    /// The hero runs from spark to spark, the dragon catches them, and the
    /// most points are kept and win hearts.
    #[test]
    fn a_game_is_played_to_its_end_and_wins_hearts() {
        let mut app = game();
        let hub = HubTable::shipped();
        assert!(board(&mut app).is_some());
        let mut steps = 0;
        while app.world().resource::<CampHero>().playing {
            let sparks = app.world().resource::<Meadow>().game.as_ref().map(|game| game.sparks.clone());
            let rules = app.world().resource::<Tuning>().bond.chase;
            let mut camp = app.world_mut().resource_mut::<CampHero>();
            if let Some(spark) = sparks.unwrap_or_default().first() {
                camp.stroll(&hub, spark.at(&rules), hub.speed * 0.016);
            }
            app.update();
            let sparks = app.world().resource::<Meadow>().game.as_ref().map_or(0, |game| game.sparks.len());
            let drawn = app.world_mut().query::<&Lit>().iter(app.world()).count();
            assert!(drawn.abs_diff(sparks) <= 1, "{drawn} drawn of {sparks}");
            steps += 1;
            assert!(steps < 3_000, "it never ends");
        }
        let rules = app.world().resource::<Tuning>().bond.clone();
        let bond = app.world().resource::<PlayerProfile>().bond(DragonId::Cinder);
        assert!(rules.hearts(bond) >= 1, "{bond:?}");
        let result = app.world().resource::<Meadow>().result.unwrap();
        assert_eq!((result.points, result.won), (bond.best, rules.hearts(bond)));
        assert!(board(&mut app).is_some(), "what it came to is shown");
        app.update();
        assert_eq!(app.world_mut().query::<&Lit>().iter(app.world()).count(), 0);
        // A worse game takes nothing away.
        app.world_mut().resource_mut::<CampHero>().play();
        for _ in 0..3 {
            app.update();
        }
        app.world_mut().resource_mut::<CampHero>().at = Some(hub.start);
        app.update();
        assert!(!app.world().resource::<CampHero>().playing, "leaving the meadow ends it");
        assert_eq!(app.world().resource::<PlayerProfile>().bond(DragonId::Cinder), bond);
    }

    #[test]
    fn leaving_the_camp_ends_the_game() {
        let mut app = game();
        for screen in [GameState::Settings, GameState::Hearth] {
            app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
            app.update();
        }
        app.update();
        assert!(!app.world().resource::<CampHero>().playing);
        assert_eq!(board(&mut app), None);
        assert_eq!(app.world().resource::<PlayerProfile>().bond(DragonId::Cinder).best, 0);
    }
}
