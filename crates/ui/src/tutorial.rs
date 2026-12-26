//! The first-run tutorial (`emberbound_domain::tutorial`), shown while the
//! profile says it is not done yet. The run opens frozen on a card: the
//! dragon friend hatches and offers to show the player how to fight ("Show
//! me" or "Skip tutorial"). Then, in the fight, it speaks one lesson at a
//! time from a speech bubble at the bottom of the screen (move, strike, the
//! special move, gather embers, pick a kut), worded for keys or fingers.
//! Each lesson is learned by doing it; Tab skips the rest.
//!
//! Presentation only: it reads the run (the run's clock and kills, the
//! player's intent, the signature and kut messages) and never takes part in
//! the gameplay step. The opening card freezes the fight with a
//! [`Command::Pause`], which a replay does not record, and a run started
//! with commands already queued (a script, the stress test) never gets the
//! tutorial. When it ends (played through, skipped, or the run left first)
//! the profile marks it done; Settings can turn it back on for the next run.
//! Until then the objectives, the minimap and the pointers stay away: a first
//! lesson has one thing to say (#643).

use bevy::prelude::*;
use emberbound_core::{
    AnalyticsSink, BoonChosen, CommandQueue, GameState, HeroState, InputMode, Language, MenuInput,
    PlayerIntent, PlayerProfile, RunPhase, RunSetup, RunStats, SignatureUsed, SpriteLibrary,
    companion_sprite,
};
use emberbound_domain::analytics::GameEvent;
use emberbound_domain::command::Command;
use emberbound_domain::companion::GrowthStage;
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::roster::Signature;
use emberbound_domain::tutorial::{Lesson, Progress, Prompt, STRIKE_KILLS, Seen, Tutorial, TutorialOutcome};

use crate::hud::pointers;
use crate::map::minimap::MinimapSlot;
use crate::menu::{MenuPressed, button};
use crate::objectives::ObjectivesSlot;
use crate::theme::{self, font};
use crate::widgets::{DeviceText, label, panel, say, say_with, set_text, sprite_image, text_shadow};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::InRun), begin.in_set(RunSetup::Spawn))
        .add_systems(OnExit(GameState::InRun), leave)
        .add_systems(
            Update,
            (answer_intro, skip_by_key, follow, show_bubble, clear_the_view)
                .chain()
                .run_if(in_state(GameState::InRun)),
        );
}

/// Stick movement past this counts as walking.
const WALKING: f32 = 0.2;
const BUTTON_WIDTH: f32 = 340.0;
/// How far up the bubble stands in a fight, and while a kut is picked: there
/// it keeps under the reroll and banish buttons (#546).
const BUBBLE_BOTTOM: f32 = 64.0;
const BUBBLE_BOTTOM_CHOOSING: f32 = 14.0;

/// The tutorial of the run in progress; there only while it runs.
#[derive(Resource, Debug)]
pub(crate) struct TutorialRun {
    tutorial: Tutorial,
    /// The run's clock when last looked at.
    clock: f32,
}

/// The opening card, over the frozen fight. The pause screen stays away
/// while it is up.
#[derive(Component, Debug, Default)]
pub(crate) struct IntroCard {
    /// The fight has frozen under it; once it thaws the card goes.
    frozen: bool,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum IntroButton {
    ShowMe,
    Skip,
}

/// The speech bubble and its line.
#[derive(Component)]
struct Bubble;
#[derive(Component)]
struct BubbleText;

/// Starts the tutorial for a player who hasn't done it: freezes the fight
/// on the opening card and readies the bubble.
fn begin(
    mut commands: Commands,
    profile: Res<PlayerProfile>,
    mut queue: ResMut<CommandQueue>,
    hero: Res<HeroState>,
    library: Res<SpriteLibrary>,
    language: Res<Language>,
) {
    // A scripted run (anything already queued) plays as a returning player.
    if profile.tutorial_done || !queue.is_empty() {
        return;
    }
    commands.insert_resource(TutorialRun { tutorial: Tutorial::new(), clock: 0.0 });
    queue.push_front(Command::Pause);
    let lang = language.0;
    let hatchling = companion_sprite(hero.dragon, GrowthStage::Hatchling);
    let friend = say(lang, Key::Companion(hero.dragon));
    commands.spawn((
        IntroCard::default(),
        DespawnOnExit(GameState::InRun),
        GlobalZIndex(theme::z::TUTORIAL),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::NIGHT.with_alpha(0.72)),
        children![(
            panel(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(12),
                padding: UiRect::axes(px(32), px(22)),
                ..default()
            }),
            children![
                sprite_image(&library, hatchling, 5.0, 6.0),
                (
                    label(say_with(lang, Key::TutorialHatched, &[&friend]), font::TITLE, theme::EMBER),
                    TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
                ),
                label(say_with(lang, Key::TutorialOffer, &[&friend]), font::BODY, theme::PARCHMENT),
                (IntroButton::ShowMe, button(0, say(lang, Key::TutorialShowMe), font::BODY, BUTTON_WIDTH)),
                (IntroButton::Skip, button(1, say(lang, Key::TutorialSkip), font::BODY, BUTTON_WIDTH)),
                (label("", font::SMALL, theme::MUTED), DeviceText { keyboard: Key::MenuKeys, touch: None }),
            ],
        )],
    ));
    commands.spawn((
        Bubble,
        DespawnOnExit(GameState::InRun),
        GlobalZIndex(theme::z::TUTORIAL),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            bottom: px(BUBBLE_BOTTOM),
            left: px(0),
            width: percent(100),
            justify_content: JustifyContent::Center,
            display: Display::None,
            ..default()
        },
        children![(
            panel(Node {
                align_items: AlignItems::Center,
                column_gap: px(12),
                // A lesson on one line, clear of the stick and the buttons.
                max_width: px(720),
                padding: UiRect::axes(px(14), px(8)),
                ..default()
            }),
            Pickable::IGNORE,
            // The sprite and the column let clicks through too (`Pickable::IGNORE`
            // doesn't pass to children; labels set it themselves), so the
            // bubble never hides the kut cards.
            children![
                (sprite_image(&library, hatchling, 2.0, 6.0), Pickable::IGNORE),
                (
                    Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() },
                    Pickable::IGNORE,
                    children![
                        (label("", font::BODY, theme::PARCHMENT), BubbleText),
                        (
                            label("", font::SMALL, theme::MUTED),
                            DeviceText { keyboard: Key::TutorialSkipKeys, touch: None }
                        ),
                    ],
                ),
            ],
        )],
    ));
}

/// The opening card's buttons. Enter or a tap also resume the fight (the
/// app's pause handling); a click does not, so a press resumes it here too.
/// Once the fight thaws, by a button or otherwise, the card goes and the
/// tutorial carries on unless it was skipped.
fn answer_intro(
    mut commands: Commands,
    mut pressed: MessageReader<MenuPressed>,
    buttons: Query<&IntroButton>,
    mut cards: Query<(Entity, &mut IntroCard)>,
    phase: Option<Res<State<RunPhase>>>,
    mut queue: ResMut<CommandQueue>,
    mut ending: Ending,
) {
    for press in pressed.read() {
        let Ok(&choice) = buttons.get(press.item) else { continue };
        if choice == IntroButton::Skip {
            ending.end(TutorialOutcome::Skipped);
        }
        resume(&mut queue);
    }
    let paused = phase.is_some_and(|phase| *phase.get() == RunPhase::Paused);
    for (entity, mut card) in &mut cards {
        if paused {
            card.frozen = true;
        } else if card.frozen {
            commands.entity(entity).despawn();
        }
    }
}

fn resume(queue: &mut CommandQueue) {
    if !queue.has_waiting(&Command::Resume) {
        queue.push_back(Command::Resume);
    }
}

/// Tab skips the rest, on the opening card too.
fn skip_by_key(
    input: Res<MenuInput>,
    cards: Query<(), With<IntroCard>>,
    mut queue: ResMut<CommandQueue>,
    mut ending: Ending,
) {
    if input.skip && ending.run.is_some() {
        ending.end(TutorialOutcome::Skipped);
        if !cards.is_empty() {
            resume(&mut queue);
        }
    }
}

/// Ends the run's tutorial: done in the profile, counted, gone.
#[derive(bevy::ecs::system::SystemParam)]
struct Ending<'w, 's> {
    commands: Commands<'w, 's>,
    run: Option<ResMut<'w, TutorialRun>>,
    profile: ResMut<'w, PlayerProfile>,
    analytics: Option<ResMut<'w, AnalyticsSink>>,
}

impl Ending<'_, '_> {
    fn end(&mut self, outcome: TutorialOutcome) {
        let Some(run) = self.run.as_ref() else { return };
        let (at, seconds) = (run.tutorial.current(), run.tutorial.elapsed());
        if let Some(analytics) = self.analytics.as_mut() {
            analytics.record(GameEvent::TutorialEnd { outcome, at, seconds });
        }
        self.profile.tutorial_done = true;
        self.commands.remove_resource::<TutorialRun>();
        self.run = None;
    }
}

/// Leaving the run before the tutorial ended counts it done: the player has
/// had a run to learn from.
fn leave(mut ending: Ending) {
    ending.end(TutorialOutcome::Left);
}

/// Feeds the tutorial what the player did since the last frame.
fn follow(
    stats: Res<RunStats>,
    intent: Res<PlayerIntent>,
    mut specials: MessageReader<SignatureUsed>,
    mut picks: MessageReader<BoonChosen>,
    mut ending: Ending,
) {
    // Read every frame, so a message from before the tutorial never counts.
    let special = specials.read().count() > 0;
    let boon_picked = picks.read().count() > 0;
    let Some(run) = ending.run.as_mut() else { return };
    let dt = stats.elapsed - run.clock;
    run.clock = stats.elapsed;
    let seen = Seen { moving: intent.movement.length() > WALKING, kills: stats.kills, special, boon_picked };
    let mut finished = false;
    for step in run.tutorial.update(dt, seen) {
        let event = match step {
            Progress::Lesson { lesson, learned, at } => {
                GameEvent::TutorialStep { lesson, learned, seconds: at }
            }
            Progress::Finished { .. } => {
                finished = true;
                continue;
            }
        };
        if let Some(analytics) = ending.analytics.as_mut() {
            analytics.record(event);
        }
    }
    if finished {
        ending.end(TutorialOutcome::Completed);
    }
}

/// What waits for the end of the lesson: whatever sends the player somewhere.
type LaterParts = Or<(With<ObjectivesSlot>, With<MinimapSlot>, With<pointers::Layer>)>;

/// Hides what a new player does not need yet, and brings it back when the
/// tutorial has ended.
fn clear_the_view(run: Option<Res<TutorialRun>>, mut parts: Query<&mut Visibility, LaterParts>) {
    let wanted = if run.is_some() { Visibility::Hidden } else { Visibility::Inherited };
    for mut visibility in &mut parts {
        visibility.set_if_neq(wanted);
    }
}

/// The bubble's line: the prompt in the player's language, for their device
/// and the hand they play with.
fn words(prompt: Prompt, mode: InputMode, left_handed: bool, lang: Lang, signature: Signature) -> String {
    let line = Key::Tutorial(prompt.line(mode == InputMode::Touch)).for_hand(left_handed);
    match prompt {
        Prompt::Lesson(Lesson::Strike) => say_with(lang, line, &[&STRIKE_KILLS]),
        Prompt::Lesson(Lesson::Special) => say_with(lang, line, &[&say(lang, Key::Signature(signature))]),
        _ => say(lang, line),
    }
}

fn show_bubble(
    run: Option<Res<TutorialRun>>,
    phase: Option<Res<State<RunPhase>>>,
    cards: Query<(), With<IntroCard>>,
    mode: Res<InputMode>,
    language: Res<Language>,
    profile: Res<PlayerProfile>,
    hero: Res<HeroState>,
    mut bubble: Query<&mut Node, With<Bubble>>,
    mut text: Query<&mut Text, With<BubbleText>>,
) {
    let Ok(mut node) = bubble.single_mut() else { return };
    let phase = phase.map(|phase| *phase.get());
    let choosing = phase == Some(RunPhase::ChoosingBoon);
    let prompt = run
        .filter(|_| cards.is_empty() && matches!(phase, Some(RunPhase::Fighting | RunPhase::ChoosingBoon)))
        .and_then(|run| run.tutorial.prompt(choosing));
    let display = if prompt.is_some() { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
    let bottom = px(if choosing { BUBBLE_BOTTOM_CHOOSING } else { BUBBLE_BOTTOM });
    if node.bottom != bottom {
        node.bottom = bottom;
    }
    if let (Some(prompt), Ok(mut text)) = (prompt, text.single_mut()) {
        let left_handed = profile.settings.left_handed;
        set_text(&mut text, words(prompt, *mode, left_handed, language.0, hero.hero.signature()));
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::analytics::Analytics;
    use emberbound_domain::tutorial::CHEER_SECONDS;

    use super::*;

    /// Analytics that keep every event, shared with the test.
    #[derive(Clone, Default)]
    struct Kept(std::sync::Arc<std::sync::Mutex<Vec<GameEvent>>>);

    impl Analytics for Kept {
        fn record(&mut self, event: &GameEvent) {
            self.0.lock().unwrap().push(event.clone());
        }
    }

    fn app(tutorial_done: bool) -> (App, Kept) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_plugins((crate::menu::plugin, crate::widgets::plugin, plugin));
        app.world_mut().spawn((Window::default(), bevy::window::PrimaryWindow));
        let kept = Kept::default();
        app.insert_resource(AnalyticsSink(Box::new(kept.clone())));
        app.world_mut().resource_mut::<PlayerProfile>().tutorial_done = tutorial_done;
        app.update();
        (app, kept)
    }

    fn enter_run(app: &mut App) {
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
    }

    /// Stands in for the app: carries out the pause and resume commands.
    fn carry_out_commands(app: &mut App) {
        let command = app.world_mut().resource_mut::<CommandQueue>().pop_front();
        let phase = match command {
            Some(Command::Pause) => RunPhase::Paused,
            Some(Command::Resume) => RunPhase::Fighting,
            _ => return,
        };
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(phase);
        app.update();
    }

    fn intro_buttons(app: &mut App) -> Vec<(Entity, IntroButton)> {
        app.world_mut().query::<(Entity, &IntroButton)>().iter(app.world()).map(|(e, b)| (e, *b)).collect()
    }

    fn press(app: &mut App, choice: IntroButton) {
        let (item, _) = intro_buttons(app).into_iter().find(|(_, button)| *button == choice).unwrap();
        app.world_mut().write_message(MenuPressed { item, step: 1 });
        app.update();
    }

    fn bubble(app: &mut App) -> Option<String> {
        let shown = app
            .world_mut()
            .query_filtered::<&Node, With<Bubble>>()
            .single(app.world())
            .is_ok_and(|node| node.display != Display::None);
        let text = app.world_mut().query_filtered::<&Text, With<BubbleText>>().single(app.world()).ok()?;
        shown.then(|| text.0.clone())
    }

    fn events(kept: &Kept) -> Vec<String> {
        kept.0.lock().unwrap().iter().map(GameEvent::to_json).collect()
    }

    /// The reroll and banish buttons lie where the bubble stands in a fight.
    #[test]
    fn the_bubble_makes_room_for_the_buttons_under_the_kuts() {
        let (mut app, _) = app(false);
        enter_run(&mut app);
        carry_out_commands(&mut app);
        press(&mut app, IntroButton::ShowMe);
        carry_out_commands(&mut app);
        app.update();
        let bottom = |app: &mut App| {
            app.world_mut().query_filtered::<&Node, With<Bubble>>().single(app.world()).unwrap().bottom
        };
        assert_eq!(bottom(&mut app), px(BUBBLE_BOTTOM));
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(RunPhase::ChoosingBoon);
        app.update();
        assert!(bubble(&mut app).is_some_and(|words| words.contains("KUT")), "{:?}", bubble(&mut app));
        assert_eq!(bottom(&mut app), px(BUBBLE_BOTTOM_CHOOSING));
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(RunPhase::Fighting);
        app.update();
        assert_eq!(bottom(&mut app), px(BUBBLE_BOTTOM));
    }

    #[test]
    fn a_returning_player_goes_straight_into_the_fight() {
        let (mut app, kept) = app(true);
        enter_run(&mut app);
        assert!(app.world().get_resource::<TutorialRun>().is_none());
        assert!(app.world().resource::<CommandQueue>().is_empty(), "nothing freezes the fight");
        assert!(intro_buttons(&mut app).is_empty());
        assert_eq!(bubble(&mut app), None);
        assert!(events(&kept).is_empty());
    }

    #[test]
    fn a_scripted_run_never_gets_the_tutorial() {
        let (mut app, _) = app(false);
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::Wait { ticks: 60 });
        enter_run(&mut app);
        assert!(app.world().get_resource::<TutorialRun>().is_none());
        assert_eq!(app.world().resource::<CommandQueue>().len(), 1);
        assert!(!app.world().resource::<PlayerProfile>().tutorial_done, "still waiting for a real first run");
    }

    #[test]
    fn a_new_player_is_offered_the_tutorial_and_learns_by_playing() {
        let (mut app, kept) = app(false);
        enter_run(&mut app);
        assert!(app.world().get_resource::<TutorialRun>().is_some());
        assert_eq!(app.world().resource::<CommandQueue>().front(), Some(&Command::Pause));
        carry_out_commands(&mut app);
        assert_eq!(intro_buttons(&mut app).len(), 2);
        assert_eq!(bubble(&mut app), None, "the opening card speaks first");

        press(&mut app, IntroButton::ShowMe);
        assert_eq!(app.world().resource::<CommandQueue>().front(), Some(&Command::Resume));
        carry_out_commands(&mut app);
        app.update();
        assert!(intro_buttons(&mut app).is_empty(), "the card goes once the fight thaws");
        assert_eq!(bubble(&mut app).as_deref(), Some("WALK WITH WASD OR THE ARROWS"));

        // Walk for a while on the run's clock.
        app.world_mut().resource_mut::<PlayerIntent>().movement = Vec2::X;
        for _ in 0..90 {
            app.world_mut().resource_mut::<RunStats>().elapsed += 1.0 / 60.0;
            app.update();
        }
        assert_eq!(bubble(&mut app).as_deref(), Some("WELL DONE!"));
        app.world_mut().resource_mut::<PlayerIntent>().movement = Vec2::ZERO;
        let slot = app.world_mut().spawn((ObjectivesSlot, Node::default())).id();
        app.update();
        assert_eq!(app.world().get::<Visibility>(slot), Some(&Visibility::Hidden), "one thing at a time");
        app.world_mut().resource_mut::<RunStats>().elapsed += CHEER_SECONDS + 0.1;
        app.update();
        app.update();
        assert_eq!(bubble(&mut app).as_deref(), Some("SLAY 3 MONSTERS: HOLD SPACE, J OR CLICK"));

        *app.world_mut().resource_mut::<InputMode>() = InputMode::Touch;
        app.world_mut().resource_mut::<Language>().0 = Lang::Tr;
        app.update();
        assert_eq!(bubble(&mut app).as_deref(), Some("3 CANAVAR YEN: SAĞ TARAFI BASILI TUT"));
        app.world_mut().resource_mut::<PlayerProfile>().settings.left_handed = true;
        app.update();
        assert_eq!(bubble(&mut app).as_deref(), Some("3 CANAVAR YEN: SOL TARAFI BASILI TUT"));
        assert!(events(&kept).iter().any(|event| event.contains(r#""lesson":"move","learned":1"#)));
        assert!(!app.world().resource::<PlayerProfile>().tutorial_done, "not done halfway");
    }

    #[test]
    fn skipping_from_the_opening_card_marks_it_done() {
        let (mut app, kept) = app(false);
        enter_run(&mut app);
        carry_out_commands(&mut app);
        press(&mut app, IntroButton::Skip);
        assert!(app.world().get_resource::<TutorialRun>().is_none());
        assert!(app.world().resource::<PlayerProfile>().tutorial_done);
        assert_eq!(
            app.world().resource::<CommandQueue>().front(),
            Some(&Command::Resume),
            "back to the fight"
        );
        carry_out_commands(&mut app);
        app.update();
        assert!(intro_buttons(&mut app).is_empty());
        assert_eq!(bubble(&mut app), None);
        assert_eq!(
            events(&kept),
            [r#"{"event":"tutorial_end","outcome":"skipped","at":"move","seconds":0}"#]
        );
    }

    #[test]
    fn tab_skips_mid_fight_and_leaving_the_run_ends_it_too() {
        let (mut app, kept) = app(false);
        enter_run(&mut app);
        carry_out_commands(&mut app);
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::Resume);
        carry_out_commands(&mut app);
        app.update();
        assert!(bubble(&mut app).is_some());
        let slot = app.world_mut().spawn((MinimapSlot, Node::default())).id();
        app.world_mut().resource_mut::<MenuInput>().skip = true;
        app.update();
        app.world_mut().resource_mut::<MenuInput>().skip = false;
        app.update();
        assert_eq!(bubble(&mut app), None);
        assert!(app.world().resource::<PlayerProfile>().tutorial_done);
        assert_eq!(app.world().get::<Visibility>(slot), Some(&Visibility::Inherited), "back again");
        assert!(events(&kept)[0].contains(r#""outcome":"skipped""#));

        // Turned back on, then the run is left before it ends.
        app.world_mut().resource_mut::<PlayerProfile>().tutorial_done = false;
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::MainMenu);
        app.update();
        enter_run(&mut app);
        assert!(app.world().get_resource::<TutorialRun>().is_some());
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::GameOver);
        app.update();
        assert!(app.world().get_resource::<TutorialRun>().is_none());
        assert!(app.world().resource::<PlayerProfile>().tutorial_done);
        assert!(events(&kept).last().unwrap().contains(r#""outcome":"left""#), "{:?}", events(&kept));
    }

    #[test]
    fn the_special_prompt_names_the_heros_move() {
        let prompt = Prompt::Lesson(Lesson::Special);
        assert_eq!(
            words(prompt, InputMode::Keyboard, false, Lang::En, Signature::Dash),
            "PRESS SHIFT OR K FOR YOUR SPECIAL: DASH"
        );
        assert!(
            words(prompt, InputMode::Touch, false, Lang::En, Signature::Bulwark)
                .starts_with("TAP THE SMALL BUTTON")
        );
        assert_eq!(
            words(Prompt::Choose, InputMode::Touch, false, Lang::En, Signature::Dash),
            "TAP A KUT TO TAKE IT. IT LASTS ALL RUN"
        );
    }
}
