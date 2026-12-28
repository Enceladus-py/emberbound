//! The dragons the player has but did not bring along live in the camp's
//! meadow: each flies from spot to spot over the grass, rests, and turns to a
//! hero who comes near or to the game being played. For the eye only.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::{
    FxRng, GameState, Heading, HeroState, PlayerProfile, RunSetup, SpriteAnim, SpriteLibrary, Tuning, YSort,
    companion_sprite, layer,
};
use emberbound_domain::companion::GrowthStage;
use emberbound_domain::hub::PlaceId;
use emberbound_domain::ports::RandomSource;
use emberbound_domain::profile::DragonId;

use super::{CampHero, stage};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Hearth), settle.in_set(RunSetup::Spawn).after(stage::raise))
        .add_systems(Update, roam.after(super::show_bubble).run_if(in_state(GameState::Hearth)));
}

/// How fast they fly in camp units a second, and the seconds they rest
/// between two flights, least and most.
const SPEED: f32 = 22.0;
const REST: (f32, f32) = (1.5, 5.0);
/// How near the hero draws their eye.
const NOTICE: f32 = 60.0;
/// How far they hover over their spot and bob, as shares of their height.
const HOVER: f32 = 0.22;
const BOB: f32 = 0.08;
const BOB_RATE: f32 = 2.6;

/// A dragon at home.
#[derive(Component, Debug)]
struct Resident {
    dragon: DragonId,
    at: Vec2,
    goal: Vec2,
    rest: f32,
}

/// Every dragon the player has, each on a spot of its own.
fn settle(
    mut commands: Commands,
    library: Res<SpriteLibrary>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    mut rng: ResMut<FxRng>,
) {
    for &dragon in &profile.unlocked_dragons {
        if !tuning.companions.is_playable(dragon) {
            continue;
        }
        let Some(at) = tuning.hub.spot_in(PlaceId::Meadow, || rng.range(-1.0, 1.0)).map(Vec2::from) else {
            continue;
        };
        commands.spawn((
            Resident { dragon, at, goal: at, rest: rng.range(0.0, REST.1) },
            library.animated(companion_sprite(dragon, GrowthStage::Hatchling), stage::DRAGON_FPS),
            Heading::default(),
            Anchor(Vec2::new(0.0, -HOVER)),
            Transform::from_translation(stage::to_world(at).extend(layer::ACTORS)),
            YSort,
            Visibility::Hidden,
            DespawnOnExit(GameState::Hearth),
        ));
    }
}

/// Flies them about. The one at the hero's side is not at home.
fn roam(
    time: Res<Time>,
    tuning: Res<Tuning>,
    camp: Res<CampHero>,
    hero: Res<HeroState>,
    mut rng: ResMut<FxRng>,
    library: Res<SpriteLibrary>,
    mut residents: Query<(
        &mut Resident,
        &mut Transform,
        &mut Anchor,
        &mut Sprite,
        &mut SpriteAnim,
        &mut Heading,
        &mut Visibility,
    )>,
) {
    let dt = time.delta_secs().min(0.1);
    let hero_at = camp.at.map(Vec2::from);
    for (mut resident, mut transform, mut anchor, mut sprite, mut anim, mut heading, mut visibility) in
        &mut residents
    {
        let home = resident.dragon != hero.dragon;
        visibility.set_if_neq(if home { Visibility::Inherited } else { Visibility::Hidden });
        let way = resident.goal - resident.at;
        let mut look = None;
        if way.length() > 0.5 {
            resident.at += way.clamp_length_max(SPEED * dt);
            look = Some(way);
        } else {
            resident.rest -= dt;
            let near = |at: &Vec2| camp.playing || at.distance(resident.at) < NOTICE;
            look = hero_at.filter(near).map(|at| at - resident.at).or(look);
            // Nobody flies into the game.
            if resident.rest <= 0.0 && !camp.playing {
                resident.rest = rng.range(REST.0, REST.1);
                if let Some(goal) = tuning.hub.spot_in(PlaceId::Meadow, || rng.range(-1.0, 1.0)) {
                    resident.goal = goal.into();
                }
            }
        }
        let to = stage::to_world(resident.at);
        transform.translation = to.extend(transform.translation.z);
        let phase = resident.dragon as usize as f32 * 1.7;
        anchor.0.y = -(HOVER + (time.elapsed_secs() * BOB_RATE + phase).sin() * BOB);
        let facing = heading.turn(look.unwrap_or_default(), dt);
        let shown = companion_sprite(resident.dragon, GrowthStage::Hatchling);
        library.face(&mut sprite, &mut anim, shown, facing, None);
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::hub::HubTable;

    use super::*;

    /// All the player has but the one along, in the meadow and on the move.
    #[test]
    fn the_dragons_left_at_home_roam_the_meadow() {
        let mut app = super::super::tests::app();
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(50),
        ));
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        profile.unlocked_dragons.extend([DragonId::Rime, DragonId::Volta]);
        for screen in [GameState::Settings, GameState::Hearth] {
            app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
            app.update();
        }
        app.update();
        let hub = HubTable::shipped();
        let seen = |app: &mut App| {
            let mut residents = app.world_mut().query::<(&Resident, &Visibility)>();
            let mut seen: Vec<(DragonId, Vec2)> = residents
                .iter(app.world())
                .filter(|(_, shown)| **shown != Visibility::Hidden)
                .map(|(resident, _)| (resident.dragon, resident.at))
                .collect();
            seen.sort_by_key(|(dragon, _)| *dragon);
            seen
        };
        let before = seen(&mut app);
        let who = |seen: &[(DragonId, Vec2)]| seen.iter().map(|(dragon, _)| *dragon).collect::<Vec<_>>();
        assert_eq!(who(&before), [DragonId::Rime, DragonId::Volta]);
        for _ in 0..400 {
            app.update();
            for (dragon, at) in seen(&mut app) {
                assert_eq!(hub.place_at(at.into()), Some(PlaceId::Meadow), "{dragon:?} at {at}");
            }
        }
        let after = seen(&mut app);
        assert!(before.iter().zip(&after).all(|(before, after)| before.1.distance(after.1) > 0.1));
        // Another one picked: it comes along, and the first stays at home.
        app.world_mut().resource_mut::<PlayerProfile>().selected.dragon = DragonId::Rime;
        app.update();
        app.update();
        assert_eq!(who(&seen(&mut app)), [DragonId::Cinder, DragonId::Volta]);
    }
}
