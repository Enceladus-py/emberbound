//! What beating one's own shade gives (#627): the kut it held, and the hero's
//! health back. The stone and the shade are `monsters`'; whom a fall leaves
//! behind is written to the profile when the run ends (`session`).

use bevy::prelude::*;
use emberbound_core::{
    ActorDied, AnalyticsSink, Announce, Armor, Health, HeroState, Language, Player, RunStats, ShadeFoe,
    Tuning,
};
use emberbound_domain::lexicon::{Key, text};

#[allow(clippy::too_many_arguments)]
pub(crate) fn win_back(
    mut deaths: MessageReader<ActorDied>,
    shades: Query<&ShadeFoe>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    mut hero: ResMut<HeroState>,
    mut player: Query<(&mut Health, &mut Armor), With<Player>>,
    mut stats: ResMut<RunStats>,
    mut analytics: ResMut<AnalyticsSink>,
    mut announce: MessageWriter<Announce>,
) {
    for death in deaths.read() {
        // Still about: the dead are buried in `GameSet::Cleanup`.
        let Ok(&ShadeFoe(shade)) = shades.get(death.entity) else { continue };
        stats.shade.beaten = true;
        if hero.stats.can_take(shade.boon, &tuning.boons) {
            crate::synergies::take(&tuning, &mut hero, shade.boon, &mut analytics);
        }
        if let Ok((mut health, mut armor)) = player.single_mut()
            && !health.is_dead()
        {
            health.set_max(hero.stats.max_health);
            health.heal(hero.stats.max_health);
            armor.0 = hero.stats.armor;
        }
        announce.write(Announce {
            title: text(language.0, Key::ShadeBeaten).into(),
            subtitle: text(language.0, Key::BoonTitle(shade.boon)).into(),
        });
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::boons::Boon;
    use emberbound_domain::command::Command;
    use emberbound_domain::roster::WeaponId;
    use emberbound_domain::shade::Shade;

    use super::*;
    use emberbound_core::{CommandQueue, DailyRun, GameState, PlayerProfile};

    const HELD: Shade = Shade { weapon: WeaponId::Longbow, boon: Boon::KeenEye };

    fn play(app: &mut App, commands: &[Command]) {
        app.world_mut().resource_mut::<CommandQueue>().extend(commands.iter().cloned());
        for _ in 0..6 {
            app.update();
        }
    }

    /// A run (from `day`'s daily, if given) whose profile holds `held`.
    fn run(held: Option<Shade>, day: Option<u32>) -> App {
        let mut app = crate::headless_gameplay();
        app.world_mut().resource_mut::<PlayerProfile>().shade = held;
        app.world_mut().resource_mut::<DailyRun>().day = day;
        play(&mut app, &[Command::StartRun { seed: Some(3) }]);
        app
    }

    /// Strikes the hero down `after` seconds into the run, and gives the shade
    /// then held.
    fn fall(app: &mut App, after: f32) -> Option<Shade> {
        app.world_mut().resource_mut::<RunStats>().elapsed = after;
        for _ in 0..60 {
            // Again and again: a level-up or the mercy after a hit may hold a
            // blow back. A revive offered is turned down.
            let blow = Command::Hurt { amount: 100_000.0 };
            play(app, &[Command::ChooseBoon { index: 0 }, blow, Command::GiveUp]);
            if *app.world().resource::<State<GameState>>().get() == GameState::GameOver {
                return app.world().resource::<PlayerProfile>().shade;
            }
        }
        panic!("the run never ended");
    }

    #[test]
    fn beaten_it_gives_back_its_kut_and_rests() {
        let mut app = run(Some(HELD), None);
        play(&mut app, &[Command::SetBalbal]);
        let stone = app.world().resource::<RunStats>().shade.stone.expect("a stone stands");
        play(&mut app, &[Command::Teleport { pos: stone }]);
        play(&mut app, &[Command::SetHealth { value: 5.0 }]);
        assert!(app.world().resource::<RunStats>().shade.risen);
        play(&mut app, &[Command::SmiteMonsters]);
        assert!(app.world().resource::<RunStats>().shade.beaten);
        assert_eq!(app.world().resource::<HeroState>().stats.stacks(HELD.boon), 1);
        let mut heroes = app.world_mut().query_filtered::<&Health, With<Player>>();
        assert!(heroes.single(app.world()).unwrap().current() > 5.0, "and heals");
        assert_eq!(fall(&mut app, 10.0), None, "it rests, and a short run leaves none");
    }

    #[test]
    fn a_hero_who_falls_late_enough_leaves_their_own() {
        for (after, left) in [(10.0, Some(HELD)), (100.0, Some(Shade { boon: Boon::Fleetfoot, ..HELD }))] {
            let mut app = run(Some(HELD), None);
            play(&mut app, &[Command::GrantBoon { boon: Boon::Fleetfoot }]);
            let weapon = app.world().resource::<HeroState>().weapon;
            let left = left.map(|shade| if after > 60.0 { Shade { weapon, ..shade } } else { shade });
            assert_eq!(fall(&mut app, after), left);
        }
    }

    #[test]
    fn a_daily_has_no_stone_and_leaves_none() {
        let mut app = run(Some(HELD), Some(100));
        assert_eq!(app.world().resource::<RunStats>().shade.held, None);
        play(&mut app, &[Command::GrantBoon { boon: Boon::Fleetfoot }]);
        assert_eq!(fall(&mut app, 100.0), Some(HELD));
    }
}
