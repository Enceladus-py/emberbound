//! The day by the device's clock ([`Today`]), and its missions
//! (`emberbound_domain::missions`): drawn as the day is first seen outside a
//! run, from what the player has open then, and kept in the profile. What a
//! run does for them is counted as it ends (by `session`).

use bevy::prelude::*;
use emberbound_core::{GameState, PlayerProfile, Today, Tuning, catching_up};
use emberbound_domain::daily::day_of;
use emberbound_domain::hub::NpcId;

pub(crate) struct DailyPlugin;

impl Plugin for DailyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, keep_today)
            .add_systems(OnEnter(GameState::MainMenu), keep_today)
            // The camp and the menus may stay open past midnight, and runs be
            // played one after another through it.
            .add_systems(Update, turn_day.run_if(not(in_state(GameState::InRun))))
            .add_systems(OnEnter(GameState::Hearth), keep_today.before(emberbound_core::RunSetup::Reset))
            .add_systems(OnEnter(GameState::EmberVale), keep_today.before(emberbound_core::RunSetup::Reset))
            // A run ends on the missions it began with, and a run played over
            // has the profile of when it began.
            .add_systems(
                Update,
                draw_missions
                    .after(turn_day)
                    .run_if(not(in_state(GameState::InRun)).and_then(not(catching_up))),
            );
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

/// Keeps the clock, and turns to the new day as it comes, so the board shows
/// what it starts.
pub(crate) fn turn_day(today: ResMut<Today>) {
    if today.now != now() {
        keep_today(today);
    }
}

fn keep_today(mut today: ResMut<Today>) {
    let now = now();
    today.now = now;
    today.day = day_of(now);
    today.seconds_left = seconds_left(now);
}

/// Seconds from `unix_seconds` to the next UTC midnight, when the next
/// daily comes.
fn seconds_left(unix_seconds: u64) -> u32 {
    (86_400 - unix_seconds % 86_400) as u32
}

/// Posts the day's missions, once the camp's board is up (a player's first
/// runs have enough to learn).
fn draw_missions(today: Res<Today>, tuning: Res<Tuning>, mut profile: ResMut<PlayerProfile>) {
    if !profile.daily.wants_missions(today.day) {
        return;
    }
    let up = tuning.hub.shown(profile.camp_runs()).any(|spec| spec.npc == NpcId::NoticeBoard);
    if up || profile.settings.simple_menu {
        let missions = tuning.missions.draw(today.day, &profile, &tuning, &profile.daily.missions);
        profile.daily.post(today.day, missions);
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn a_days_missions_are_drawn_once_and_only_when_the_board_is_up() {
        let mut world = World::new();
        world.insert_resource(Today { day: 40, ..default() });
        world.init_resource::<Tuning>();
        world.init_resource::<PlayerProfile>();
        let mut look = |runs: u32, day: u32| {
            world.resource_mut::<PlayerProfile>().stats.runs = runs;
            world.resource_mut::<Today>().day = day;
            world.run_system_once(draw_missions).unwrap();
            world.resource::<PlayerProfile>().daily.clone()
        };
        assert_eq!(look(0, 40).drawn, None, "a newcomer has no board yet");
        let first = look(50, 40);
        assert_eq!((first.drawn, first.missions.len()), (Some(40), 3));
        assert_eq!(look(90, 40), first, "what opens later in the day changes nothing");
        let next = look(90, 41);
        assert_eq!(next.drawn, Some(41));
        assert_ne!(next.missions, first.missions);
    }
}
