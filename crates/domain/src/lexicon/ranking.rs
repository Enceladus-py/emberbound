//! The names players show under in the day's ranking: a quality and an animal
//! of the steppe and the woods, and a number ("Golden Fox 42" / "Altın Tilki
//! 42"). Every pair must read well, and as nothing else, in both languages:
//! no grey wolf (a political badge in Turkey), no bear (an insult there).
//! What is sent is a word's place in its list, so words are only ever added at
//! the end.

use super::Lang;
use crate::ranking::RankName;

pub const RANK_TRAITS: [[&str; 2]; 16] = [
    ["Swift", "Hızlı"],
    ["Brave", "Cesur"],
    ["Iron", "Demir"],
    ["Golden", "Altın"],
    ["Silent", "Sessiz"],
    ["Red", "Kızıl"],
    ["White", "Beyaz"],
    ["Black", "Siyah"],
    ["Wise", "Bilge"],
    ["Copper", "Bakır"],
    ["Silver", "Gümüş"],
    ["Blue", "Mavi"],
    ["Merry", "Neşeli"],
    ["Patient", "Sabırlı"],
    ["Amber", "Kehribar"],
    ["Lone", "Yalnız"],
];

pub const RANK_ANIMALS: [[&str; 2]; 16] = [
    ["Falcon", "Şahin"],
    ["Eagle", "Kartal"],
    ["Lynx", "Vaşak"],
    ["Stag", "Geyik"],
    ["Hawk", "Doğan"],
    ["Fox", "Tilki"],
    ["Leopard", "Pars"],
    ["Owl", "Baykuş"],
    ["Raven", "Kuzgun"],
    ["Badger", "Porsuk"],
    ["Crane", "Turna"],
    ["Hedgehog", "Kirpi"],
    ["Lion", "Aslan"],
    ["Swan", "Kuğu"],
    ["Hare", "Tavşan"],
    ["Otter", "Su Samuru"],
];

/// `name` as read in `lang`.
pub fn rank_name(lang: Lang, name: RankName) -> String {
    let [quality, animal] = [
        RANK_TRAITS[usize::from(name.quality) % RANK_TRAITS.len()],
        RANK_ANIMALS[usize::from(name.animal) % RANK_ANIMALS.len()],
    ];
    format!("{} {} {}", quality[lang as usize], animal[lang as usize], name.number)
}
