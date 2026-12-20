//! Hero looks: each hero shows the dye they wear in the profile's
//! wardrobe ([`emberbound_domain::looks`]), wherever their sprites are
//! drawn: on the field, in its 3D twin and on the menus.

use std::collections::HashMap;

use bevy::prelude::*;
use emberbound_domain::looks::Dye;
use emberbound_domain::profile::HeroId;
use emberbound_pixelart::{Rgba, SpriteId, dyes};

use crate::{PlayerProfile, SpriteLibrary, hero_cycle, hero_strike, hero_tumble};

/// The colours of `dye`, light then deep.
pub fn dye_colors(dye: Dye) -> [Rgba; 2] {
    match dye {
        Dye::Ember => dyes::EMBER,
        Dye::Frost => dyes::FROST,
        Dye::Royal => dyes::ROYAL,
        Dye::Gilded => dyes::GILDED,
        Dye::Night => dyes::NIGHT,
        Dye::Jade => dyes::JADE,
        Dye::Rose => dyes::ROSE,
    }
}

/// Every sprite `hero` is drawn with: each weapon's idle, walk, strike and
/// tumble.
pub fn hero_sprites(hero: HeroId) -> Vec<SpriteId> {
    hero.armory()
        .into_iter()
        .flat_map(|weapon| {
            [hero_cycle(weapon, false), hero_cycle(weapon, true), hero_strike(weapon)]
                .into_iter()
                .chain(hero_tumble(weapon))
        })
        .collect()
}

/// Redraws a hero's sprites whenever the dye they wear changes.
fn dress_heroes(
    profile: Res<PlayerProfile>,
    mut library: ResMut<SpriteLibrary>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut dressed: Local<HashMap<HeroId, Option<Dye>>>,
) {
    for &hero in HeroId::ALL {
        let worn = profile.wardrobe.worn_by(hero);
        if dressed.get(&hero).copied().flatten() == worn {
            continue;
        }
        dressed.insert(hero, worn);
        for id in hero_sprites(hero) {
            library.redye(id, worn.map(dye_colors), images.as_deref_mut());
        }
    }
}

pub(crate) fn register(app: &mut App) {
    app.add_systems(Update, dress_heroes.run_if(resource_changed::<PlayerProfile>));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hero_sprite_takes_a_dye() {
        for &hero in HeroId::ALL {
            let sprites = hero_sprites(hero);
            assert!(sprites.len() >= 9, "{hero:?}");
            for id in sprites {
                assert!(emberbound_pixelart::takes_dye(id), "{hero:?}: {id:?}");
            }
        }
    }
}
