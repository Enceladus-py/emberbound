//! Play-testing shortcuts, compiled only with `--features cheats`. Each key
//! queues a debug [`Command`]; `crate::commands` carries it out.
//!
//! * `G` - grant a pile of embers (levels up)
//! * `H` - smite every lesser monster on the map
//! * `N` - smite the elder dragon
//! * `T` - fill the hero's health
//! * `B` - take the next boon in catalogue order (announced on screen)
//! * `X` - stress scenario: a horde of [`STRESS_HORDE`] monsters around the
//!   hero plus a late-run set of boons. Pair it with `?debug` (or
//!   `EMBERBOUND_DEBUG=1`) for the frame-time report in `diagnostics`.

use bevy::prelude::*;
use emberbound_core::{Announce, CommandQueue, Language, RunPhase};
use emberbound_domain::boons::Boon;
use emberbound_domain::command::Command;
use emberbound_domain::lexicon::{Key, text};

/// Monsters the stress scenario adds at once.
const STRESS_HORDE: u32 = 300;
/// Boons the stress scenario grants: a late run's worth, cycling the catalogue.
const STRESS_BOONS: usize = 12;

pub struct CheatsPlugin;

impl Plugin for CheatsPlugin {
    fn build(&self, app: &mut App) {
        // The keys only queue commands; `commands` carries them out in the same step.
        app.add_systems(
            Update,
            (cheat, bless, stress)
                .before(crate::commands::apply_commands)
                .run_if(in_state(RunPhase::Fighting)),
        );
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
fn stress(keys: Res<ButtonInput<KeyCode>>, mut queue: ResMut<CommandQueue>) {
    if !keys.just_pressed(KeyCode::KeyX) {
        return;
    }
    queue.extend(Boon::ALL.into_iter().cycle().take(STRESS_BOONS).map(|boon| Command::GrantBoon { boon }));
    queue.push_back(Command::SpawnHorde { count: STRESS_HORDE });
}
