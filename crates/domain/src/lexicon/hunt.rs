//! What the dragon friend's meals and their mixes are called and do (#567).

use crate::hunt::{Challenge, Meal, Mix};

/// What a lair asks, in a word or two.
pub(super) fn asks(challenge: Challenge) -> [&'static str; 2] {
    match challenge {
        Challenge::Hold => ["hold the ground", "yerini koru"],
        Challenge::Giant => ["beat the giant", "devi yen"],
        Challenge::Runaway => ["catch the meal", "avı yakala"],
    }
}

/// The banner's title as a lair wakes.
pub(super) fn calls(challenge: Challenge) -> [&'static str; 2] {
    match challenge {
        Challenge::Hold => ["Hold the ground!", "Yerini koru!"],
        Challenge::Giant => ["A giant wakes!", "Bir dev uyandı!"],
        Challenge::Runaway => ["The meal runs!", "Av kaçıyor!"],
    }
}

/// And how to win it: `{0}` the seconds ground is held for.
pub(super) fn how(challenge: Challenge) -> [&'static str; 2] {
    match challenge {
        Challenge::Hold => ["Stay in the ring for {0} seconds", "{0} saniye çemberin içinde kal"],
        Challenge::Giant => ["Beat it and feed your dragon", "Onu yen, ejderini doyur"],
        Challenge::Runaway => ["Catch it when it tires", "Yorulunca yetişip yakala"],
    }
}

pub(super) fn meal_name(meal: Meal) -> [&'static str; 2] {
    match meal {
        Meal::Slime => ["Splitting breath", "Bölünen soluk"],
        Meal::Bat => ["Echoing breath", "Yankılı soluk"],
        Meal::Goblin => ["Thieving breath", "Hırsız soluk"],
        Meal::Wyrmling => ["Elder breath", "Ulu soluk"],
        Meal::FrostSlime => ["Rime breath", "Kırağılı soluk"],
        Meal::IceBat => ["Shattering breath", "Çatlayan soluk"],
        Meal::SnowWolf => ["Pack breath", "Sürü soluğu"],
        Meal::Yeti => ["Avalanche breath", "Çığ soluğu"],
        Meal::Scarab => ["Swarming breath", "Kaynaşan soluk"],
        Meal::DuneScorpion => ["Venomous breath", "Zehirli soluk"],
        Meal::MummyArcher => ["Piercing breath", "Delici soluk"],
        Meal::SandWurm => ["Devouring breath", "Yutan soluk"],
        Meal::BogToad => ["Mire breath", "Balçık soluğu"],
        Meal::Leech => ["Bleeding breath", "Kanatan soluk"],
        Meal::DrownedKnight => ["Iron breath", "Demir soluk"],
        Meal::Wisp => ["Ghostlight breath", "Hayalet soluk"],
        Meal::MagmaSlime => ["Erupting breath", "Püsküren soluk"],
        Meal::Imp => ["Gleeful breath", "Şen soluk"],
        Meal::ObsidianGolem => ["Stone breath", "Taş soluk"],
        Meal::AshWraith => ["Withering breath", "Solduran soluk"],
    }
}

pub(super) fn meal_power(meal: Meal) -> [&'static str; 2] {
    match meal {
        Meal::Slime => ["more shots a breath", "her solukta daha çok atış"],
        Meal::Bat => ["shots leap to more foes", "atışlar başka düşmanlara sıçrar"],
        Meal::Goblin => ["quicker breath, more embers", "daha hızlı soluk, daha çok köz"],
        Meal::Wyrmling => ["bigger, harder shots", "daha iri, daha sert atışlar"],
        Meal::FrostSlime => ["more shots, and they slow", "daha çok atış, hem de yavaşlatır"],
        Meal::IceBat => ["shots leap to more foes", "atışlar başka düşmanlara sıçrar"],
        Meal::SnowWolf => ["much quicker breath", "çok daha hızlı soluk"],
        Meal::Yeti => ["bigger, harder shots", "daha iri, daha sert atışlar"],
        Meal::Scarab => ["more shots a breath", "her solukta daha çok atış"],
        Meal::DuneScorpion => ["more shots, and they weaken", "daha çok atış, hem de zayıflatır"],
        Meal::MummyArcher => ["shots pass through foes", "atışlar düşmanların içinden geçer"],
        Meal::SandWurm => ["bigger, harder shots", "daha iri, daha sert atışlar"],
        Meal::BogToad => ["bigger shots that slow", "yavaşlatan daha iri atışlar"],
        Meal::Leech => ["quicker, and the struck weaken", "daha hızlı, vurulan zayıflar"],
        Meal::DrownedKnight => ["harder shots that pass through", "delip geçen daha sert atışlar"],
        Meal::Wisp => ["shots leap to more foes", "atışlar başka düşmanlara sıçrar"],
        Meal::MagmaSlime => ["more shots a breath", "her solukta daha çok atış"],
        Meal::Imp => ["quicker breath, more embers", "daha hızlı soluk, daha çok köz"],
        Meal::ObsidianGolem => ["bigger, harder shots", "daha iri, daha sert atışlar"],
        Meal::AshWraith => ["passes through, and they weaken", "deler geçer, vurulan zayıflar"],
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
        Mix::Hailstorm => ["Hailstorm", "Dolu fırtınası"],
        Mix::ColdHunt => ["Cold hunt", "Soğuk av"],
        Mix::DeepWinter => ["Deep winter", "Kara kış"],
        Mix::WhiteWind => ["White wind", "Ak yel"],
        Mix::Icefall => ["Icefall", "Buz çöküşü"],
        Mix::Blizzard => ["Blizzard", "Tipi"],
        Mix::Plague => ["Plague", "Salgın"],
        Mix::ArrowStorm => ["Arrow storm", "Ok yağmuru"],
        Mix::Sandstorm => ["Sandstorm", "Kum fırtınası"],
        Mix::CursedTomb => ["Cursed tomb", "Lanetli mezar"],
        Mix::DeepSting => ["Deep sting", "Derin iğne"],
        Mix::BuriedSpear => ["Buried spear", "Gömülü mızrak"],
        Mix::BlackWater => ["Black water", "Kara su"],
        Mix::SunkenAnchor => ["Sunken anchor", "Batık çapa"],
        Mix::MarshLight => ["Marsh light", "Bataklık ışığı"],
        Mix::OpenWound => ["Open wound", "Açık yara"],
        Mix::SoulThirst => ["Soul thirst", "Can susuzluğu"],
        Mix::DrownedHost => ["Drowned host", "Boğulmuş ordu"],
        Mix::BurningLaughter => ["Burning laughter", "Yanan kahkaha"],
        Mix::LavaFlow => ["Lava flow", "Lav akışı"],
        Mix::FallingAsh => ["Falling ash", "Yağan kül"],
        Mix::ForgeFury => ["Forge fury", "Ocak öfkesi"],
        Mix::DarkBargain => ["Dark bargain", "Karanlık pazarlık"],
        Mix::Gravestone => ["Gravestone", "Mezar taşı"],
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
        Mix::Hailstorm => ["more shots, and quicker", "daha çok ve daha hızlı atış"],
        Mix::ColdHunt => ["the struck take more harm", "vurulan daha çok zarar görür"],
        Mix::DeepWinter => ["shots pass through foes", "atışlar düşmanların içinden geçer"],
        Mix::WhiteWind => ["quicker, and leaps farther", "daha hızlı, daha uzağa sıçrar"],
        Mix::Icefall => ["one more shot a breath", "her solukta bir atış daha"],
        Mix::Blizzard => ["harder and quicker breath", "daha sert ve daha hızlı soluk"],
        Mix::Plague => ["shots leap to more foes", "atışlar başka düşmanlara sıçrar"],
        Mix::ArrowStorm => ["more shots, and quicker", "daha çok ve daha hızlı atış"],
        Mix::Sandstorm => ["shots slow what they hit", "atışlar vurduğunu yavaşlatır"],
        Mix::CursedTomb => ["quicker, and more embers", "daha hızlı, daha çok köz"],
        Mix::DeepSting => ["harder breath", "daha sert soluk"],
        Mix::BuriedSpear => ["passes through still more foes", "daha da çok düşmanı deler"],
        Mix::BlackWater => ["more shots a breath", "her solukta daha çok atış"],
        Mix::SunkenAnchor => ["bigger, harder shots", "daha iri, daha sert atışlar"],
        Mix::MarshLight => ["quicker breath", "daha hızlı soluk"],
        Mix::OpenWound => ["harder breath", "daha sert soluk"],
        Mix::SoulThirst => ["quicker, and more embers", "daha hızlı, daha çok köz"],
        Mix::DrownedHost => ["even more shots that leap", "daha da çok sıçrayan atış"],
        Mix::BurningLaughter => ["shots leap to more foes", "atışlar başka düşmanlara sıçrar"],
        Mix::LavaFlow => ["shots pass through foes", "atışlar düşmanların içinden geçer"],
        Mix::FallingAsh => ["quicker shots that slow", "yavaşlatan daha hızlı atışlar"],
        Mix::ForgeFury => ["harder and quicker breath", "daha sert ve daha hızlı soluk"],
        Mix::DarkBargain => ["quicker still, and richer", "daha da hızlı, daha da bereketli"],
        Mix::Gravestone => ["harder still, through more foes", "daha da sert, daha çok deler"],
    }
}
