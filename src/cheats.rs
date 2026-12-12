//! Play-testing shortcuts, compiled only with `--features cheats`. Each key
//! queues a debug [`Command`]; `crate::commands` carries it out.
//!
//! * `G` - grant a pile of embers (levels up)
//! * `H` - smite every lesser monster on the map
//! * `N` - smite the elder dragon
//! * `T` - fill the hero's health
//! * `B` - take the next boon in catalogue order (announced on screen)
//! * `X` - stress scenario: a horde of [`STRESS_HORDE`] monsters around the
//!   hero plus a late-run set of boons, and for [`STRESS_FX_SECONDS`] as
//!   many ember bursts and sparks as the effects' caps allow (#70). Pair it
//!   with `?debug` (or `EMBERBOUND_DEBUG=1`) for the frame-time report in
//!   `diagnostics`.
//!
//! The bursts are cosmetic requests ([`FxRequest`], drawn by `ui` from its
//! own rng): they fill the screen and change nothing in the run.

use std::f32::consts::TAU;

use bevy::prelude::*;
use emberbound_core::{Announce, CommandQueue, FxKind, FxRequest, GameState, Language, Player, RunPhase};
use emberbound_domain::boons::Boon;
use emberbound_domain::command::Command;
use emberbound_domain::lexicon::{Key, text};

/// Monsters the stress scenario adds at once.
const STRESS_HORDE: u32 = 300;
/// Boons the stress scenario grants: a late run's worth, cycling the catalogue.
const STRESS_BOONS: usize = 12;
/// Seconds the stress scenario keeps the effects at their caps.
const STRESS_FX_SECONDS: f32 = 60.0;
/// Ember bursts and sparks asked for each frame meanwhile: far more than the
/// caps let live (bursts last 0.7 s), so the caps, not this, set the load.
const STRESS_FX_PER_FRAME: usize = 6;
/// How far from the hero they land, in world units: on screen.
const STRESS_FX_REACH: f32 = 110.0;

/// Seconds of effects left in the stress scenario.
#[derive(Resource)]
struct StressFx {
    left: f32,
    /// Bursts asked for so far; spreads them around the hero.
    count: u32,
}

pub struct CheatsPlugin;

impl Plugin for CheatsPlugin {
    fn build(&self, app: &mut App) {
        // Read key presses per frame; the keys only queue commands, and
        // `commands` carries them out at the start of the next gameplay step.
        app.add_systems(
            Update,
            (cheat, bless, stress, stress_effects.run_if(resource_exists::<StressFx>))
                .chain()
                .run_if(in_state(RunPhase::Fighting)),
        )
        .add_systems(OnExit(GameState::InRun), |mut commands: Commands| {
            commands.remove_resource::<StressFx>();
        });
    }
}

fn cheat(keys: Res<ButtonInput<KeyCode>>, mut queue: ResMut<CommandQueue>) {
    let bindings = [
        (KeyCode::KeyG, Command::GrantEmbers { amount: 40 }),
        (KeyCode::KeyH, Command::SmiteMonsters),
        (KeyCode::KeyN, Command::SmiteDragon),
        (KeyCode::KeyT, Command::Heal),
    ];
    for (key, command) in bindings {
        if keys.just_pressed(key) {
            queue.push_back(command);
        }
    }
}

/// Walks through the boon catalogue one key press at a time.
fn bless(
    keys: Res<ButtonInput<KeyCode>>,
    mut next: Local<usize>,
    mut queue: ResMut<CommandQueue>,
    mut announce: MessageWriter<Announce>,
    language: Res<Language>,
) {
    if !keys.just_pressed(KeyCode::KeyB) {
        return;
    }
    let boon = Boon::ALL[*next % Boon::ALL.len()];
    *next += 1;
    queue.push_back(Command::GrantBoon { boon });
    let lang = language.0;
    announce.write(Announce {
        title: text(lang, Key::BoonTitle(boon)).into(),
        subtitle: text(lang, Key::BoonDescription(boon)).into(),
    });
}

/// The stress scenario: crowds, projectiles and effects as a long run
/// would have them, all at once.
fn stress(keys: Res<ButtonInput<KeyCode>>, mut queue: ResMut<CommandQueue>, mut commands: Commands) {
    if !keys.just_pressed(KeyCode::KeyX) {
        return;
    }
    queue.extend(Boon::ALL.into_iter().cycle().take(STRESS_BOONS).map(|boon| Command::GrantBoon { boon }));
    queue.push_back(Command::SpawnHorde { count: STRESS_HORDE });
    commands.insert_resource(StressFx { left: STRESS_FX_SECONDS, count: 0 });
}

/// Keeps the particles at their caps: bursts and sparks all around the hero,
/// spread by a golden-angle spiral (no rng needed).
fn stress_effects(
    time: Res<Time>,
    mut fx: ResMut<StressFx>,
    hero: Single<&Transform, With<Player>>,
    mut requests: MessageWriter<FxRequest>,
    mut commands: Commands,
) {
    fx.left -= time.delta_secs();
    if fx.left <= 0.0 {
        commands.remove_resource::<StressFx>();
        return;
    }
    let centre = hero.translation.truncate();
    for _ in 0..STRESS_FX_PER_FRAME {
        fx.count = fx.count.wrapping_add(1);
        let turn = fx.count as f32 * 0.618_034;
        let reach = STRESS_FX_REACH * ((fx.count % 97) as f32 / 97.0).sqrt();
        let at = centre + Vec2::from_angle(TAU * turn.fract()) * reach;
        requests.write(FxRequest::at(FxKind::EmberBurst, at));
        requests.write(FxRequest::at(FxKind::HitSpark, at));
    }
}
