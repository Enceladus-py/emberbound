use bevy::prelude::*;
use bevy::state::state::FreelyMutableState;

/// Top-level screens.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    /// The old grid menu over the Hearth: shown with the Simple menu
    /// setting; otherwise asking for it opens the camp ([`GameState::Hearth`]).
    #[default]
    MainMenu,
    /// The Hearth camp (#424), where the game opens: the hero walks round
    /// the fire and talks to people to open each screen.
    Hearth,
    /// Preferences, reached from the main menu.
    Settings,
    /// The notices of the open-source software in the game, reached from the
    /// settings.
    Licences,
    /// The Forge, reached from the main menu: lasting upgrades bought with
    /// gold between runs.
    Forge,
    /// Equipment, reached from the main menu: the gear worn into every run,
    /// changed between runs.
    Equipment,
    /// Records, reached from the main menu: lifetime totals and the best run.
    Records,
    /// Achievements, the Records screen's other tab: every achievement,
    /// unlocked or not, with its progress.
    Achievements,
    /// The day's ranking, reached from the camp's board and the main menu.
    Ranking,
    /// The lore scrolls found (#548), read at the storyteller in camp.
    Scrolls,
    /// The undercity (#549): a statue for every foe beaten.
    Undercity,
    /// The ember vale (#650), where the spark bowl leads: the player flies the
    /// dragon and gathers embers.
    EmberVale,
    /// The Shop, reached from the main menu: looks bought with Dragon
    /// Scales, and the store's products.
    Shop,
    /// Skins, reached from the Shop: every hero's skins, previewed from
    /// every side, bought with Dragon Scales and worn.
    Skins,
    /// Potions (#421), reached from the Shop and the hero screen: potions
    /// bought with gold, and the belt of them carried into runs.
    Potions,
    /// Hero and weapon selection, reached from the main menu.
    Heroes,
    /// Dragon friend selection, after the hero.
    Dragons,
    /// Realm selection, after the dragon; the run starts from it.
    Realms,
    /// A run is in progress. Entering it starts a fresh run ([`RunSetup`]).
    /// Tag run-scoped entities with `DespawnOnExit(GameState::InRun)`.
    InRun,
    GameOver,
    Victory,
}

/// What is happening inside a run.
#[derive(SubStates, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[source(GameState = GameState::InRun)]
pub enum RunPhase {
    /// Normal gameplay; all [`GameSet`]s run.
    #[default]
    Fighting,
    /// Gameplay is frozen while the player picks a boon.
    ChoosingBoon,
    /// Gameplay is frozen until the player resumes. Only entered from
    /// [`RunPhase::Fighting`].
    Paused,
    /// The hero fell and gameplay is frozen on the death screen's offer: pay
    /// gold to revive (once a run), or give up and end the run.
    Fallen,
}

/// Ordered phases of a gameplay step in `FixedUpdate`.
/// They only run while in [`RunPhase::Fighting`].
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameSet {
    /// Turn [`crate::PlayerIntent`] into hero velocity, facing and attacks.
    Input,
    /// Monsters, dragons and the companion decide what to do.
    Ai,
    /// Velocities are integrated and terrain collisions resolved.
    Movement,
    /// Projectiles fly, hits are detected, damage is requested.
    Combat,
    /// Damage requests are applied; deaths, pickups and XP are settled.
    Resolve,
    /// Dead and expired entities are despawned.
    Cleanup,
}

impl GameSet {
    pub const ALL: [GameSet; 6] =
        [GameSet::Input, GameSet::Ai, GameSet::Movement, GameSet::Combat, GameSet::Resolve, GameSet::Cleanup];

    /// `owner`'s share of this step. Gameplay systems go in one of these
    /// rather than in the bare step, so systems of different crates that
    /// touch the same data run in a fixed order (see [`Owner`]).
    pub fn of(self, owner: Owner) -> StepOf {
        StepOf { step: self, owner }
    }

    /// The order in which the owners take their turn inside this step.
    fn turns(self) -> [Owner; 4] {
        match self {
            // Deaths are settled before the director and the session count them.
            GameSet::Resolve => [Owner::Combat, Owner::Monsters, Owner::App, Owner::World],
            // The hero steers before the sword swings, monsters move before
            // the companion picks a target, the hero moves before loot does.
            _ => [Owner::App, Owner::World, Owner::Monsters, Owner::Combat],
        }
    }
}

/// Who a gameplay system belongs to: the binary or one of the gameplay
/// crates. Inside each [`GameSet`] the owners take turns in a fixed order,
/// so a run plays out the same on every machine, however many threads run
/// the systems. Within one owner, the crate orders its own systems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Owner {
    App,
    World,
    Monsters,
    Combat,
}

/// One owner's share of a gameplay step; see [`GameSet::of`].
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StepOf {
    pub step: GameSet,
    pub owner: Owner,
}

/// Ordered steps of a boon pick in `Update`: the `ui` writes
/// [`crate::BoonChosen`] in `Choose`, the app applies it in `Apply`, so a
/// pick is always read in the frame it was made, against the offer it was
/// made from.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoonStep {
    Choose,
    Apply,
}

/// Ordered phases of `OnEnter(GameState::InRun)`, and of entering the camp
/// ([`GameState::Hearth`]), the undercity and the ember vale, which are drawn as a run's world is.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RunSetup {
    /// Run resources are reset (terrain generated, stats and progress zeroed).
    Reset,
    /// Entities are spawned from the freshly reset resources.
    Spawn,
}

/// The screens that show the world: a run, the Hearth camp (#424), the
/// undercity under it (#549) and the ember vale.
pub const WORLD_SCREENS: [GameState; 4] =
    [GameState::InRun, GameState::Hearth, GameState::Undercity, GameState::EmberVale];

/// Whether the world is on screen ([`WORLD_SCREENS`]).
pub fn world_shown(state: Option<Res<State<GameState>>>) -> bool {
    state.is_some_and(|state| WORLD_SCREENS.contains(state.get()))
}

/// Gameplay steps run while [`RunPhase::Fighting`] and no phase or screen
/// change is waiting. States only change once per frame, so a step that asks
/// for a boon pick or ends the run must freeze the steps after it in the
/// same frame; otherwise how much of the run plays out would depend on how
/// many steps fit in a frame.
pub fn fighting(
    phase: Option<Res<State<RunPhase>>>,
    next_phase: Option<Res<NextState<RunPhase>>>,
    next_screen: Option<Res<NextState<GameState>>>,
) -> bool {
    fn unchanged<S: FreelyMutableState>(next: &NextState<S>) -> bool {
        matches!(next, NextState::Unchanged)
    }
    phase.is_some_and(|phase| *phase.get() == RunPhase::Fighting)
        && next_phase.is_none_or(|next| unchanged(&next))
        && next_screen.is_none_or(|next| unchanged(&next))
}

pub(crate) fn register(app: &mut App) {
    for step in GameSet::ALL {
        let [a, b, c, d] = step.turns().map(|owner| step.of(owner));
        app.configure_sets(FixedUpdate, (a, b, c, d).chain().in_set(step));
    }
    app.init_state::<GameState>()
        .add_sub_state::<RunPhase>()
        .configure_sets(
            FixedUpdate,
            (
                GameSet::Input,
                GameSet::Ai,
                GameSet::Movement,
                GameSet::Combat,
                GameSet::Resolve,
                GameSet::Cleanup,
            )
                .chain()
                .run_if(fighting),
        )
        .configure_sets(Update, (BoonStep::Choose, BoonStep::Apply).chain())
        .configure_sets(OnEnter(GameState::InRun), (RunSetup::Reset, RunSetup::Spawn).chain())
        // The camp is laid out the same way: its ground, then who stands on it.
        .configure_sets(OnEnter(GameState::Hearth), (RunSetup::Reset, RunSetup::Spawn).chain())
        .configure_sets(OnEnter(GameState::Undercity), (RunSetup::Reset, RunSetup::Spawn).chain())
        .configure_sets(OnEnter(GameState::EmberVale), (RunSetup::Reset, RunSetup::Spawn).chain());
}
