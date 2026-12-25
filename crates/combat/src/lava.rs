//! A realm with `lava` (Kulzar) burns the hero who stands on its molten
//! banks.
//!
//! The banks are the realm's sand tiles (its deep lava rivers are water
//! tiles, which nothing walks). Every step the hero's feet are on one, the
//! lava asks for a flat hit. Like a touch it needs no clock of its own: a
//! hurt hero is briefly invulnerable, and invulnerable targets ignore
//! damage requests, so the burn lands once per mercy window, the same at
//! any frame rate.

use bevy::prelude::*;
use emberbound_core::{DamageRequest, Health, HeroState, Player, Riding, Terrain, Tuning};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::world::{Tile, WorldMap};

/// Whether the ground at a world position is a burning bank.
fn burns(terrain: &Terrain, position: Vec2) -> bool {
    let (x, y) = WorldMap::tile_coords(position.x, position.y);
    terrain.tiles().tile(x, y) == Tile::Sand
}

/// Whether the hero's realm burns them where their `feet` stand.
pub(crate) fn scorches(tuning: &Tuning, hero: &HeroState, terrain: &Terrain, feet: Vec2) -> bool {
    tuning.realms.spec(hero.realm).lava.is_some() && burns(terrain, feet)
}

/// Burns the hero standing on a molten bank in a realm with lava.
pub fn scorch(
    // Not one the dragon friend carries over it (#591).
    hero: Single<(Entity, &Transform, &Health), (With<Player>, Without<Riding>)>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    terrain: Res<Terrain>,
    mut damage: MessageWriter<DamageRequest>,
) {
    let Some(lava) = tuning.realms.spec(hero_state.realm).lava else { return };
    let (target, at, health) = *hero;
    let feet = at.translation.truncate();
    if health.is_dead() || !burns(&terrain, feet) {
        return;
    }
    damage.write(DamageRequest { target, attack: AttackProfile::flat(lava.damage, 0.0), origin: feet });
}

#[cfg(test)]
mod tests {
    use emberbound_domain::profile::RealmId;

    use super::*;

    /// A valley of grass with one molten bank at tile (2, 2).
    fn terrain() -> Terrain {
        let mut tiles = vec![Tile::Grass; 8 * 8];
        tiles[2 * 8 + 2] = Tile::Sand;
        Terrain::Valley(WorldMap::from_tiles(8, 8, tiles))
    }

    fn app(realm: RealmId, at: (i32, i32)) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<DamageRequest>()
            .insert_resource(HeroState { realm, ..default() })
            .insert_resource(Tuning::default())
            .insert_resource(terrain())
            .add_systems(Update, scorch);
        let (x, y) = WorldMap::tile_center(at.0, at.1);
        app.world_mut().spawn((Player, Transform::from_xyz(x, y, 0.0), Health::full(100.0)));
        app
    }

    /// The burns asked for this frame.
    fn burns_asked(app: &mut App) -> Vec<f32> {
        app.update();
        let messages = app.world().resource::<Messages<DamageRequest>>();
        messages.iter_current_update_messages().map(|request| request.attack.damage).collect()
    }

    #[test]
    fn a_molten_bank_in_kulzar_burns_the_hero() {
        let lava = Tuning::default().realms.spec(RealmId::Caldera).lava.expect("Kulzar has lava");
        assert_eq!(burns_asked(&mut app(RealmId::Caldera, (2, 2))), vec![lava.damage]);
    }

    #[test]
    fn open_ground_and_realms_without_lava_do_not_burn() {
        assert!(burns_asked(&mut app(RealmId::Caldera, (4, 4))).is_empty());
        assert!(burns_asked(&mut app(RealmId::Emberwood, (2, 2))).is_empty(), "the woods' sand is just sand");
    }
}
