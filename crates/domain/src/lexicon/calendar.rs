//! What the twelve years (#624) are called and what they bring, gift first.

use crate::calendar::Year;

pub(super) fn name(year: Year) -> [&'static str; 2] {
    match year {
        Year::Mouse => ["Year of the Mouse", "Sıçan Yılı"],
        Year::Ox => ["Year of the Ox", "Öküz Yılı"],
        Year::Leopard => ["Year of the Leopard", "Pars Yılı"],
        Year::Hare => ["Year of the Hare", "Tavşan Yılı"],
        Year::Dragon => ["Year of the Dragon", "Ejder Yılı"],
        Year::Snake => ["Year of the Snake", "Yılan Yılı"],
        Year::Horse => ["Year of the Horse", "At Yılı"],
        Year::Sheep => ["Year of the Sheep", "Koyun Yılı"],
        Year::Monkey => ["Year of the Monkey", "Maymun Yılı"],
        Year::Rooster => ["Year of the Rooster", "Horoz Yılı"],
        Year::Dog => ["Year of the Dog", "Köpek Yılı"],
        Year::Pig => ["Year of the Pig", "Domuz Yılı"],
    }
}

pub(super) fn omen(year: Year) -> [&'static str; 2] {
    match year {
        Year::Mouse => ["Richer embers, but more foes", "Köz bereketli, ama düşman çok"],
        Year::Ox => ["Wounds are shallow, but feet are slow", "Yaran hafif, ama adımın ağır"],
        Year::Leopard => ["Harder blows, but deeper wounds", "Vuruşun sert, ama yaran derin"],
        Year::Hare => ["Quick feet, but softer blows", "Adımın hızlı, ama vuruşun hafif"],
        Year::Dragon => {
            ["The dragon breathes more, you strike softer", "Ejder sık üfler, sen hafif vurursun"]
        }
        Year::Snake => {
            ["Your special move is back sooner, but fewer hearts", "Özel hamle çabuk dolar, ama kalp azalır"]
        }
        Year::Horse => {
            ["Very quick feet, but a slower special move", "Adımın çok hızlı, ama özel hamle geç dolar"]
        }
        Year::Sheep => ["Twice the hearts, but softer blows", "Kalp iki kat, ama vuruşun hafif"],
        Year::Monkey => [
            "Your special move twice as often, but wounds a little deeper",
            "Özel hamle iki kat sık, ama yaran biraz derin",
        ],
        Year::Rooster => ["Fewer foes, but fewer hearts", "Düşman az, ama kalp de az"],
        Year::Dog => ["Every kill mends you, but few hearts", "Her leş can verir, ama kalp az"],
        Year::Pig => ["Richer embers, but slower feet", "Köz bereketli, ama adımın ağır"],
    }
}
