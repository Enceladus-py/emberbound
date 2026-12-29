//! The daily challenge (`emberbound_domain::daily`): the camp's board or the
//! simple menu's Daily button ([`StartDaily`]) plays today's run, the same for every player,
//! and its end is recorded as that day's in the profile (by `session`).

// The plugin is presentation (the menu asks for a daily); the headless sim uses only `commands`.
#![cfg_attr(not(feature = "presentation"), allow(dead_code))]

use bevy::prelude::*;
use emberbound_core::{CommandQueue, DailyRun, GameState, StartDaily};
use emberbound_domain::command::Command;
use emberbound_domain::daily::{Daily, day_of};

pub(crate) struct DailyPlugin;

impl Plugin for DailyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, keep_today)
            .add_systems(OnEnter(GameState::MainMenu), keep_today)
            // The camp may stay open past midnight.
            .add_systems(
                Update,
                turn_day.run_if(in_state(GameState::Hearth).or_else(in_state(GameState::EmberVale))),
            )
            .add_systems(OnEnter(GameState::Hearth), keep_today.before(emberbound_core::RunSetup::Reset))
            .add_systems(OnEnter(GameState::EmberVale), keep_today.before(emberbound_core::RunSetup::Reset))
            // From the camp's board or the main menu, or again from a daily's end screen.
            .add_systems(Update, start.run_if(not(in_state(GameState::InRun))))
            // Picking a run by hand plays an ordinary one.
            .add_systems(OnEnter(GameState::Heroes), forget);
    }
}

/// Seconds since 1970-01-01 UTC, by the device's clock.
fn now() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        (web_sys::js_sys::Date::now() / 1000.0) as u64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_secs())
    }
}

/// The commands that play `daily`: its loadout and seed, then its boons
/// from the first step on.
pub(crate) fn commands(daily: &Daily) -> Vec<Command> {
    let loadout = daily.loadout;
    let mut list = vec![
        Command::SetLoadout {
            hero: loadout.hero,
            weapon: Some(loadout.weapon),
            dragon: loadout.dragon,
            realm: loadout.realm,
        },
        Command::StartRun { seed: Some(daily.seed) },
    ];
    list.extend(daily.boons.iter().chain(&daily.twist).map(|&boon| Command::GrantBoon { boon }));
    list
}

fn start(mut asked: MessageReader<StartDaily>, mut queue: ResMut<CommandQueue>, mut run: ResMut<DailyRun>) {
    if asked.read().last().is_none() {
        return;
    }
    let today = day_of(now());
    let daily = Daily::of(today);
    queue.extend(commands(&daily));
    *run =
        DailyRun { day: Some(daily.day), today, seconds_left: seconds_left(now()), now: now(), ..default() };
}

/// Keeps the clock, and turns to the new day as it comes, so the board shows
/// what it starts.
fn turn_day(run: ResMut<DailyRun>) {
    if run.now != now() {
        keep_today(run);
    }
}

fn keep_today(mut run: ResMut<DailyRun>) {
    let now = now();
    run.now = now;
    run.today = day_of(now);
    run.seconds_left = seconds_left(now);
}

/// Seconds from `unix_seconds` to the next UTC midnight, when the next
/// daily comes.
fn seconds_left(unix_seconds: u64) -> u32 {
    (86_400 - unix_seconds % 86_400) as u32
}

fn forget(mut run: ResMut<DailyRun>) {
    *run = DailyRun { today: run.today, seconds_left: run.seconds_left, now: run.now, ..default() };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_daily_sets_the_days_loadout_starts_its_seed_and_grants_its_boons() {
        let daily = Daily::of(100);
        let list = commands(&daily);
        assert!(matches!(list[0], Command::SetLoadout { realm, .. } if realm == daily.loadout.realm));
        assert_eq!(list[1], Command::StartRun { seed: Some(daily.seed) });
        assert_eq!(
            list[2..],
            [Command::GrantBoon { boon: daily.boons[0] }, Command::GrantBoon { boon: daily.boons[1] }]
        );
        // A day with a twist starts with its pact too.
        let twisted = (emberbound_domain::daily::TWISTS_FROM..)
            .map(Daily::of)
            .find(|daily| daily.twist.is_some())
            .unwrap();
        assert_eq!(commands(&twisted).last(), Some(&Command::GrantBoon { boon: twisted.twist.unwrap() }));
    }
}
