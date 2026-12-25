//! What the dragon friend's meals and their mixes are called and do (#567).

use crate::hunt::{Meal, Mix};

pub(super) fn meal_name(meal: Meal) -> [&'static str; 2] {
    match meal {
        Meal::Slime => ["Splitting breath", "Bölünen soluk"],
        Meal::Bat => ["Echoing breath", "Yankılı soluk"],
        Meal::Goblin => ["Thieving breath", "Hırsız soluk"],
        Meal::Wyrmling => ["Elder breath", "Ulu soluk"],
    }
}

pub(super) fn meal_power(meal: Meal) -> [&'static str; 2] {
    match meal {
        Meal::Slime => ["more shots a breath", "her solukta daha çok atış"],
        Meal::Bat => ["shots leap to more foes", "atışlar başka düşmanlara sıçrar"],
        Meal::Goblin => ["quicker breath, more embers", "daha hızlı soluk, daha çok köz"],
        Meal::Wyrmling => ["bigger, harder shots", "daha iri, daha sert atışlar"],
    }
}

pub(super) fn mix_name(mix: Mix) -> [&'static str; 2] {
    match mix {
        Mix::Cloudburst => ["Cloudburst", "Sağanak"],
        Mix::StickyFingers => ["Sticky fingers", "Yapışkan eller"],
        Mix::MoltenRain => ["Molten rain", "Erimiş yağmur"],
        Mix::NightMarket => ["Night market", "Gece pazarı"],
        Mix::DuskCurse => ["Dusk curse", "Alacakaranlık laneti"],
        Mix::HoardFever => ["Hoard fever", "Define ateşi"],
    }
}

pub(super) fn mix_power(mix: Mix) -> [&'static str; 2] {
    match mix {
        Mix::Cloudburst => ["even more shots that leap", "daha da çok sıçrayan atış"],
        Mix::StickyFingers => ["shots slow what they hit", "atışlar vurduğunu yavaşlatır"],
        Mix::MoltenRain => ["shots pass through foes", "atışlar düşmanların içinden geçer"],
        Mix::NightMarket => ["quicker still, and richer", "daha da hızlı, daha da bereketli"],
        Mix::DuskCurse => ["the struck take more harm", "vurulan daha çok zarar görür"],
        Mix::HoardFever => ["harder and quicker breath", "daha sert ve daha hızlı soluk"],
    }
}
