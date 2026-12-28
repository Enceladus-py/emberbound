//! Hero looks: each hero shows the skin and dye they wear in the
//! profile's wardrobe ([`emberbound_domain::looks`]), wherever their
//! sprites are drawn: on the field, in its 3D twin and on the menus.

use std::collections::HashMap;

use bevy::prelude::*;
use emberbound_domain::hunt::Meal;
use emberbound_domain::looks::{Dye, Skin};
use emberbound_domain::profile::HeroId;
use emberbound_pixelart::{Outfit, Rgba, SpriteId, SpriteSheet, dyes};

use crate::{PlayerProfile, SpriteLibrary, hero_cycle, hero_deeds, hero_strike, hero_tumble};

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

/// The outfit `skin` is drawn in.
pub fn skin_outfit(skin: Skin) -> Outfit {
    match skin {
        Skin::Ashsteppe => Outfit::Ashsteppe,
        Skin::AshenBastion => Outfit::AshenBastion,
        Skin::SkyWolf => Outfit::SkyWolf,
        Skin::Snowveil => Outfit::Snowveil,
        Skin::DuneFalconer => Outfit::DuneFalconer,
        Skin::StormKam => Outfit::StormKam,
        Skin::Starweaver => Outfit::Starweaver,
        Skin::CrimsonFox => Outfit::CrimsonFox,
        Skin::Moonblade => Outfit::Moonblade,
        Skin::CaveBear => Outfit::CaveBear,
        Skin::FrostWarden => Outfit::FrostWarden,
        Skin::EmberPriestess => Outfit::EmberPriestess,
        Skin::MoonWyrm => Outfit::MoonWyrm,
    }
}

/// Sprite `id` in `outfit` (a skin) or, without one or for a sprite it isn't
/// drawn for, the hero's own look, its cloth in `dye` (light, deep) or its
/// own colours.
pub fn look_sheet(id: SpriteId, outfit: Option<Outfit>, dye: Option<[Rgba; 2]>) -> SpriteSheet {
    let dressed = outfit.and_then(|outfit| match dye {
        Some(dye) => emberbound_pixelart::dyed_outfit_sheet(id, outfit, dye),
        None => emberbound_pixelart::outfit_sheet(id, outfit),
    });
    dressed.unwrap_or_else(|| match dye {
        Some(dye) => emberbound_pixelart::dyed_sheet(id, dye),
        None => emberbound_pixelart::sheet(id),
    })
}

/// Every sprite `hero` is drawn with: each weapon's idle, walk, strike,
/// deeds and tumble.
pub fn hero_sprites(hero: HeroId) -> Vec<SpriteId> {
    hero.armory()
        .into_iter()
        .flat_map(|weapon| {
            [hero_cycle(weapon, false), hero_cycle(weapon, true), hero_strike(weapon), hero_deeds(weapon)]
                .into_iter()
                .chain(hero_tumble(weapon))
        })
        .collect()
}

/// Redraws a hero's sprites whenever the skin or dye they wear changes.
fn dress_heroes(
    profile: Res<PlayerProfile>,
    mut library: ResMut<SpriteLibrary>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut dressed: Local<HashMap<HeroId, (Option<Skin>, Option<Dye>)>>,
) {
    for &hero in HeroId::ALL {
        let worn = (profile.wardrobe.skin_of(hero), profile.wardrobe.worn_by(hero));
        if dressed.get(&hero).copied().unwrap_or_default() == worn {
            continue;
        }
        dressed.insert(hero, worn);
        let (skin, dye) = worn;
        for id in hero_sprites(hero) {
            library.redye(id, skin.map(skin_outfit), dye.map(dye_colors), images.as_deref_mut());
        }
    }
}

pub(crate) fn register(app: &mut App) {
    app.add_systems(Update, dress_heroes.run_if(resource_changed::<PlayerProfile>));
}

/// The colour of a meal's power (#567): its morsel, its mote round the dragon
/// friend and its dot in the HUD.
pub fn meal_tint(meal: Meal) -> Color {
    match meal {
        Meal::Slime => Color::srgb_u8(0x98, 0xd6, 0x60),
        Meal::Bat => Color::srgb_u8(0xb8, 0x84, 0xf0),
        Meal::Goblin => Color::srgb_u8(0xfa, 0xcd, 0x4e),
        Meal::Wyrmling => Color::srgb_u8(0xff, 0x6e, 0x50),
        Meal::FrostSlime => Color::srgb_u8(0x8c, 0xd8, 0xf0),
        Meal::IceBat => Color::srgb_u8(0x8a, 0x9c, 0xf8),
        Meal::SnowWolf => Color::srgb_u8(0xd8, 0xe0, 0xea),
        Meal::Yeti => Color::srgb_u8(0xf0, 0xb0, 0x6a),
        Meal::Scarab => Color::srgb_u8(0x5c, 0x8c, 0xe8),
        Meal::DuneScorpion => Color::srgb_u8(0xf0, 0x5a, 0x48),
        Meal::MummyArcher => Color::srgb_u8(0xf0, 0xdc, 0xa8),
        Meal::SandWurm => Color::srgb_u8(0xe0, 0x90, 0x40),
        Meal::BogToad => Color::srgb_u8(0xa8, 0xc8, 0x50),
        Meal::Leech => Color::srgb_u8(0xe8, 0x60, 0x88),
        Meal::DrownedKnight => Color::srgb_u8(0x6c, 0xb0, 0xb8),
        Meal::Wisp => Color::srgb_u8(0xd0, 0xf4, 0xff),
        Meal::MagmaSlime => Color::srgb_u8(0xff, 0x8a, 0x3c),
        Meal::Imp => Color::srgb_u8(0xf0, 0x50, 0x58),
        Meal::ObsidianGolem => Color::srgb_u8(0x9c, 0x8c, 0xb4),
        Meal::AshWraith => Color::srgb_u8(0xd4, 0xd0, 0xcc),
    }
}

/// The dragon friend's colour once it has eaten: its own, leaning to those of
/// the powers it `held`.
pub fn fed_tint(held: &[Meal]) -> Color {
    let Some((first, rest)) = held.split_first() else { return Color::WHITE };
    let both = rest.iter().fold(meal_tint(*first), |tint, &meal| tint.mix(&meal_tint(meal), 0.5));
    Color::WHITE.mix(&both, 0.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_skin_is_drawn_for_each_of_its_heros_sprites() {
        for &skin in Skin::ALL {
            for id in hero_sprites(skin.hero()) {
                assert!(
                    emberbound_pixelart::outfit_sheet(id, skin_outfit(skin)).is_some(),
                    "{skin:?}: {id:?}"
                );
            }
        }
    }

    /// A skin keeps its colour in the world: worn with a dye, the hero is
    /// drawn in that skin and that dye.
    #[test]
    fn a_dyed_skin_is_worn_dyed() {
        let mut app = App::new();
        let library = crate::sprites::build_library(app.world_mut());
        app.init_resource::<PlayerProfile>().insert_resource(library);
        register(&mut app);
        let (hero, skin, dye) = (HeroId::Warrior, Skin::SkyWolf, Dye::Jade);
        {
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            profile.wardrobe.skins.insert(skin);
            profile.wardrobe.owned.insert(dye);
            profile.wardrobe.wear_skin(hero, Some(skin)).unwrap();
            profile.wardrobe.wear(hero, Some(dye)).unwrap();
        }
        app.update();
        let library = app.world().resource::<SpriteLibrary>();
        for id in hero_sprites(hero) {
            let dyed =
                emberbound_pixelart::dyed_outfit_sheet(id, skin_outfit(skin), dye_colors(dye)).unwrap();
            assert_eq!(library.pixels(id, 0), dyed.frames[0], "{id:?}");
        }
    }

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
