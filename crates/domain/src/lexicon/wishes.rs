//! What the wishing tree's bargains are called, and what they give and take
//! (#615).

use crate::wishes::Wish;

pub(super) fn name(wish: Wish) -> [&'static str; 2] {
    match wish {
        Wish::Wrath => ["Ribbon of Wrath", "Öfke Çaputu"],
        Wish::Gale => ["Ribbon of the Gale", "Yel Çaputu"],
        Wish::Harvest => ["Ribbon of Harvest", "Bereket Çaputu"],
        Wish::Dragonsong => ["Ribbon of Dragonsong", "Ejder Çaputu"],
        Wish::Bloodroot => ["Ribbon of Bloodroot", "Kan Çaputu"],
        Wish::Feather => ["Ribbon of the Feather", "Tüy Çaputu"],
    }
}

pub(super) fn gift(wish: Wish) -> [&'static str; 2] {
    match wish {
        Wish::Wrath => ["Much harder blows", "Çok daha sert vuruş"],
        Wish::Gale => ["Quicker feet", "Daha hızlı yürüyüş"],
        Wish::Harvest => ["Far richer embers", "Çok daha bereketli köz"],
        Wish::Dragonsong => ["The dragon breathes twice as often", "Ejder iki kat sık üfler"],
        Wish::Bloodroot => ["Every kill mends you", "Her leş can verir"],
        Wish::Feather => ["The special move is back sooner", "Özel hamle çabuk dolar"],
    }
}

pub(super) fn price(wish: Wish) -> [&'static str; 2] {
    match wish {
        Wish::Wrath => ["but wounds are deeper", "ama yaran derin olur"],
        Wish::Gale => ["but the dragon is silent", "ama ejder susar"],
        Wish::Harvest => ["but more foes come", "ama düşman çoğalır"],
        Wish::Dragonsong => ["but your blows are weak", "ama vuruşun zayıflar"],
        Wish::Bloodroot => ["but no hearts fall", "ama kalp düşmez"],
        Wish::Feather => ["but wounds are deeper", "ama yaran derin olur"],
    }
}
