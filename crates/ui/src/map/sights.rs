//! What there is to see on a map: the hero, the monsters about, the elite,
//! the bosses and the places the open objectives have in the world.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use emberbound_core::{Dragon, Elite, Facing, GrudgeFoe, Health, Monster, Player, RunStats};
use emberbound_domain::bestiary::BossKind;
use emberbound_domain::hunt::Lair;
use emberbound_domain::objective::Place;
use emberbound_domain::world::{TILE_SIZE, WorldMap};

use super::ground::plane;

#[derive(SystemParam)]
pub(crate) struct Sights<'w, 's> {
    pub stats: Res<'w, RunStats>,
    hero: Query<'w, 's, (&'static Transform, Option<&'static Facing>), With<Player>>,
    dragons: Query<'w, 's, (&'static Transform, &'static Dragon, &'static Health)>,
    elites: Query<'w, 's, (&'static Transform, &'static Monster, &'static Elite), Without<GrudgeFoe>>,
    grudges: Query<'w, 's, &'static Transform, (With<GrudgeFoe>, With<Monster>)>,
    monsters: Query<'w, 's, &'static Transform, (With<Monster>, Without<Elite>)>,
}

fn ground(transform: &Transform) -> Vec2 {
    transform.translation.truncate()
}

impl Sights<'_, '_> {
    pub fn hero(&self) -> Option<Vec2> {
        self.hero.single().ok().map(|(transform, _)| ground(transform))
    }

    /// Where the hero faces.
    pub fn facing(&self) -> Vec2 {
        self.hero.single().ok().and_then(|(_, facing)| facing).map_or(Vec2::X, |facing| facing.0)
    }

    /// The bosses still standing, the nearest to `from` first.
    pub fn bosses(&self, from: Vec2) -> Vec<(Vec2, BossKind)> {
        let mut found: Vec<_> = self
            .dragons
            .iter()
            .filter(|(.., health)| !health.is_dead())
            .map(|(transform, dragon, _)| (ground(transform), dragon.kind))
            .collect();
        found.sort_by(|a, b| a.0.distance_squared(from).total_cmp(&b.0.distance_squared(from)));
        found
    }

    /// The Elite objective's.
    pub fn elite(&self) -> Option<Vec2> {
        let (kind, quirk) = self.stats.objectives.elite_wanted()?;
        let wanted = |monster: &Monster, elite: &Elite| (monster.kind, elite.quirk) == (kind, Some(quirk));
        self.elites.iter().find(|(_, monster, elite)| wanted(monster, elite)).map(|(at, ..)| ground(at))
    }

    /// The elite that remembers the hero (#559).
    pub fn grudge(&self) -> Option<Vec2> {
        self.grudges.iter().next().map(ground)
    }

    /// At most `most` of the monsters, the nearest to `from` first, no two
    /// closer than `apart` tiles on the map: in a crowd one mark stands for
    /// its neighbours, so the map stays legible.
    pub fn monsters(&self, from: Vec2, apart: f32, most: usize) -> Vec<Vec2> {
        thinned(self.monsters.iter().map(ground).collect(), from, apart, most)
    }

    /// The lairs worth going to (#567), the nearest to `from` first, each
    /// with the place to go to in world units.
    pub fn lairs(&self, from: Vec2) -> Vec<(Vec2, Lair)> {
        let mut found: Vec<_> = self
            .stats
            .hunt
            .open()
            .map(|lair| (Vec2::from(WorldMap::tile_center(lair.at.0, lair.at.1)), *lair))
            .collect();
        found.sort_by(|a, b| a.0.distance_squared(from).total_cmp(&b.0.distance_squared(from)));
        found
    }

    /// The places the open objectives still send the hero to, the nearest
    /// to `from` first, each with its middle in world units.
    pub fn places(&self, from: Vec2) -> Vec<(Vec2, Place)> {
        let mut found: Vec<_> = self
            .stats
            .objectives
            .places()
            .into_iter()
            .filter(Place::is_open)
            .map(|place| (place_at(&place), place))
            .collect();
        found.sort_by(|a, b| a.0.distance_squared(from).total_cmp(&b.0.distance_squared(from)));
        found
    }
}

/// The middle of a place, in world units.
pub(crate) fn place_at(place: &Place) -> Vec2 {
    let (x, y) = place.tile();
    WorldMap::tile_center(x, y).into()
}

/// How far `to` is from `from`, in tiles, as the maps and arrows tell it.
pub(crate) fn paces(from: Vec2, to: Vec2) -> u32 {
    (from.distance(to) / TILE_SIZE).round() as u32
}

fn thinned(mut all: Vec<Vec2>, from: Vec2, apart: f32, most: usize) -> Vec<Vec2> {
    all.sort_by(|a, b| a.distance_squared(from).total_cmp(&b.distance_squared(from)));
    let mut kept: Vec<Vec2> = Vec::with_capacity(most.min(all.len()));
    for at in all {
        if kept.len() == most {
            break;
        }
        if kept.iter().all(|&other| plane(other).distance(plane(at)) >= apart) {
            kept.push(at);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crowd_is_thinned_nearest_first() {
        let right = emberbound_core::ViewAngle::get().steer(Vec2::X) * TILE_SIZE;
        let crowd: Vec<Vec2> = (0..100).map(|i| right * i as f32).collect();
        let kept = thinned(crowd.clone(), Vec2::ZERO, 9.9, 4);
        assert_eq!(kept, [crowd[0], crowd[10], crowd[20], crowd[30]]);
        assert_eq!(thinned(crowd.clone(), crowd[99], 9.9, 1), [crowd[99]]);
    }
}
