use bevy::prelude::*;

/// Top-level screens.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    /// The main menu over the Hearth, where the game starts.
    #[default]
    MainMenu,
    /// Preferences, reached from the main menu.
    Settings,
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

/// Ordered steps of a boon pick in `Update`: the `ui` writes
/// [`crate::BoonChosen`] in `Choose`, the app applies it in `Apply`, so a
/// pick is always read in the frame it was made, against the offer it was
/// made from.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoonStep {
    Choose,
    Apply,
}

/// Ordered phases of `OnEnter(GameState::InRun)`.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RunSetup {
    /// Run resources are reset (terrain generated, stats and progress zeroed).
    Reset,
    /// Entities are spawned from the freshly reset resources.
    Spawn,
}

/// Gameplay steps run while [`RunPhase::Fighting`] and no phase change is
/// waiting. States only change once per frame, so a step that asks for a
/// boon pick must freeze the steps after it in the same frame; otherwise how
/// much of the run plays out would depend on how many steps fit in a frame.
pub fn fighting(phase: Option<Res<State<RunPhase>>>, next: Option<Res<NextState<RunPhase>>>) -> bool {
    phase.is_some_and(|phase| *phase.get() == RunPhase::Fighting)
        && next.is_none_or(|next| matches!(*next, NextState::Unchanged))
}

pub(crate) fn register(app: &mut App) {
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
        .configure_sets(OnEnter(GameState::InRun), (RunSetup::Reset, RunSetup::Spawn).chain());
}
