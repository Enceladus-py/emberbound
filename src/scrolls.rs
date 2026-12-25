//! Lore scrolls (#548), as the app keeps them: a scroll gathered in a run is
//! the next of its realm's, kept in the profile at once, so it is never lost
//! however the run ends. Once a realm's are all found, one pays a little gold
//! when the run ends instead (not at once, so it can't pay for that run's
//! revive). Profile and presentation only: gameplay never reads the scrolls,
//! so runs and replays play the same whatever is found.

use bevy::prelude::*;
use emberbound_core::{GameState, HeroState, PlayerProfile, RunScrolls, ScrollFound, ScrollPickedUp, Tuning};

pub struct ScrollsPlugin;

impl Plugin for ScrollsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunScrolls>()
            .add_message::<ScrollFound>()
            .add_systems(OnEnter(GameState::InRun), |mut run: ResMut<RunScrolls>| {
                *run = RunScrolls::default()
            })
            .add_systems(OnEnter(GameState::GameOver), pay_spares)
            .add_systems(OnEnter(GameState::Victory), pay_spares)
            .add_systems(Update, keep_scrolls);
    }
}

fn keep_scrolls(
    mut picked: MessageReader<ScrollPickedUp>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    mut profile: ResMut<PlayerProfile>,
    mut run: ResMut<RunScrolls>,
    mut found: MessageWriter<ScrollFound>,
) {
    for scroll in picked.read() {
        let kept = profile.scrolls.find(hero.realm).ok_or(tuning.progression.loot.scrolls.spare_gold);
        match kept {
            Ok(id) => run.found.push(id),
            Err(gold) => run.spare_gold += gold,
        }
        found.write(ScrollFound { found: kept, position: scroll.position });
    }
}

fn pay_spares(mut profile: ResMut<PlayerProfile>, mut run: ResMut<RunScrolls>) {
    if run.spare_gold > 0 {
        profile.gold = profile.gold.saturating_add(std::mem::take(&mut run.spare_gold));
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::profile::RealmId;
    use emberbound_domain::scrolls::PER_REALM;

    use super::*;

    fn gather(app: &mut App) {
        app.world_mut().write_message(ScrollPickedUp { position: Vec2::ZERO });
        app.update();
    }

    #[test]
    fn a_scroll_is_kept_at_once_and_a_spare_pays_when_the_run_ends() {
        let mut app = crate::headless_gameplay();
        app.add_plugins(ScrollsPlugin);
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        let gold = app.world().resource::<PlayerProfile>().gold;
        gather(&mut app);
        assert_eq!(app.world().resource::<PlayerProfile>().scrolls.found(RealmId::Emberwood), 1);
        assert_eq!(app.world().resource::<RunScrolls>().found.len(), 1);
        for _ in 0..PER_REALM {
            gather(&mut app);
        }
        let profile = app.world().resource::<PlayerProfile>();
        assert_eq!((profile.scrolls.found(RealmId::Emberwood), profile.gold), (PER_REALM, gold));
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::GameOver);
        app.update();
        let spare = Tuning::default().progression.loot.scrolls.spare_gold;
        assert_eq!(app.world().resource::<PlayerProfile>().gold, gold + spare);
    }
}
