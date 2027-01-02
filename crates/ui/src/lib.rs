//! # Emberbound UI
//!
//! Everything the player reads rather than fights: the main menu over the
//! Hearth, Settings, the Forge, the equipment screen, Records and achievements, hero, dragon and realm selection, the boon, pause and end screens, the first-run tutorial, the HUD, announcement
//! banners, achievement toasts and cosmetic world-space feedback (damage numbers, hit flashes,
//! particles). One module per concern; they
//! share only [`theme`] and [`widgets`].
//!
//! The UI never touches devices: it reads [`emberbound_core::MenuInput`]
//! and observes the game through core's components, resources and messages.

// Presentation only: its maths never feeds a run, so the platform's float functions are fine here (#410).
#![allow(clippy::disallowed_methods)]

mod achievements;
mod announce;
mod balbal;
mod boon_strip;
mod boons;
mod carousel;
mod dragons;
mod end_screens;
mod equipment;
mod forge;
mod fps;
mod fx;
mod hearth;
mod herd;
mod heroes;
mod hub;
mod hud;
mod hunt;
mod licences;
mod main_menu;
mod map;
mod menu;
mod missions;
mod notch;
mod objectives;
mod pad;
mod pause;
mod potions;
mod ranking;
mod realms;
mod records;
mod resuming;
mod revive;
mod scrolls;
mod settings;
mod share;
mod shop;
mod skins;
mod undercity;
mod vale;
// Run variety: synergies
mod calendar;
mod synergies;
mod theme;
mod tutorial;
mod widgets;
mod wishes;

pub use end_screens::ShowSeed;
pub use hub::CampHero;
pub use hub::guide::{CampGuide, GuidePage};
pub use ranking::Joining;
pub use settings::SettingsTab;
pub use undercity::Visitor;
pub use vale::Flyer;

use bevy::prelude::*;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            theme::plugin,
            (widgets::plugin, notch::plugin),
            menu::plugin,
            hearth::plugin,
            main_menu::plugin,
            (settings::plugin, licences::plugin),
            forge::plugin,
            equipment::plugin,
            (records::plugin, scrolls::plugin, undercity::plugin, vale::plugin),
            achievements::plugin,
            heroes::plugin,
            dragons::plugin,
            realms::plugin,
            fps::plugin,
        ))
        .add_plugins((
            hud::plugin,
            map::plugin,
            (
                objectives::plugin,
                hunt::plugin,
                wishes::plugin,
                calendar::plugin,
                balbal::plugin,
                herd::plugin,
            ),
            pad::plugin,
            boons::plugin,
            pause::plugin,
            revive::plugin,
            boon_strip::plugin,
            end_screens::plugin,
            announce::plugin,
            fx::plugin,
            tutorial::plugin,
            synergies::plugin,
            shop::plugin,
            skins::plugin,
        ))
        .add_plugins((potions::plugin, hub::plugin, ranking::plugin, resuming::plugin));
    }
}
