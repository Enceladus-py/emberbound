//! The lexicon's entries: `[English, Turkish]` for every [`Key`].
//!
//! Names follow the lexicon signed off in issue #79 (roots and meanings in
//! `docs/naming.md`); renaming anything is a change to this file alone.

use super::{Key, Lang};
use crate::achievements::AchievementId as Feat;
use crate::bestiary::{BossKind, MonsterKind};
use crate::boons::{self, Boon};
use crate::game_account::Service;
use crate::gear::{self, GearId, Slot};
use crate::grudge::GrudgeName as Vengeful;
use crate::looks::{Dye, Skin, SkinTier};
use crate::missions::Deed;
use crate::potions::PotionId;
use crate::profile::{DragonId, HeroId, RealmId};
use crate::roster::{Signature as Move, WeaponId};
use crate::synergy::Synergy;
use crate::tutorial::TutorialLine as Line;
use crate::{companion, forge, objective, profile};

pub(super) fn entry(key: Key) -> [&'static str; 2] {
    use Key::*;
    match key {
        GameName => same("Alazar"),
        HeroName => same("Tamrin"),
        HeroOrder => same("Alazar"),
        CompanionName => same("Kivo"),
        DragonName(kind) => same(match kind {
            BossKind::MossWyrm => "Yosgar",
            BossKind::FrostDrake => "Buzhan",
            BossKind::AshenTyrant => "Kulhan",
            BossKind::YetiChieftain => "Bozbek",
            BossKind::FrostShaman => "Kamayaz",
            // The same elder as the woods' Frost Drake, in his home.
            BossKind::FrostDrakeTrue => "Buzhan",
            BossKind::DrownedCaptain => "Bogbas",
            BossKind::BogWitch => "Puskara",
            BossKind::LeechMother => "Emsana",
            BossKind::Hydra => "Yedra",
            BossKind::ScorpionQueen => "Akratun",
            BossKind::TombGuardian => "Sinbek",
            BossKind::SandSerpent => "Sahrak",
            BossKind::ObsidianColossus => "Kordag",
            BossKind::ImpLord => "Cinkagan",
            BossKind::WraithQueen => "Yeltun",
            // The same elder as the woods' Ashen Tyrant, in his home.
            BossKind::AshenTyrantTrue => "Kulhan",
            BossKind::GoblinKing => "Tokmak",
            BossKind::IceSentinel => "Buzgoz",
            BossKind::DuneBreaker => "Kumkan",
            BossKind::ReedWatcher => "Sazgoz",
            BossKind::CinderCaller => "Kozhan",
        }),
        Hero(hero) => match hero {
            HeroId::Warrior => entry(HeroName),
            HeroId::Duelist => same("Yildra"),
            HeroId::Emberseer => same("Odhan"),
            HeroId::Ranger => same("Tozgun"),
            HeroId::Bastion => same("Taskurt"),
            HeroId::Wyrmcaller => same("Evrenya"),
        },

        DragonEpithet(kind) => match kind {
            BossKind::MossWyrm => ["the Moss Wyrm", "Yosun Ejderi"],
            BossKind::FrostDrake => ["the Frost Drake", "Ayaz Ejderi"],
            BossKind::AshenTyrant => ["the Ashen Tyrant", "Kül Zorbası"],
            BossKind::YetiChieftain => ["the Yeti Chieftain", "Yeti Beyi"],
            BossKind::FrostShaman => ["the Frost Shaman", "Ayaz Kamı"],
            BossKind::FrostDrakeTrue => ["the Lord of Buzkar", "Buzkar'ın Hanı"],
            BossKind::DrownedCaptain => ["the Drowned Captain", "Boğulmuş Kaptan"],
            BossKind::BogWitch => ["the Bog Witch", "Bataklık Cadısı"],
            BossKind::LeechMother => ["the Leech Mother", "Sülük Ana"],
            BossKind::Hydra => ["the Hydra", "Hidra"],
            BossKind::ScorpionQueen => ["the Scorpion Queen", "Akrep Kraliçesi"],
            BossKind::TombGuardian => ["the Tomb Guardian", "Mezar Bekçisi"],
            BossKind::SandSerpent => ["the Sand Serpent", "Kum Yılanı"],
            BossKind::ObsidianColossus => ["the Obsidian Colossus", "Obsidyen Dev"],
            BossKind::ImpLord => ["the Imp Lord", "Cin Beyi"],
            BossKind::WraithQueen => ["the Ash Wraith Queen", "Hortlak Kraliçesi"],
            BossKind::AshenTyrantTrue => ["the Ash Lord", "Kül Hanı"],
            BossKind::GoblinKing => ["the Goblin King", "Goblin Kralı"],
            BossKind::IceSentinel => ["the Ice Watcher", "Buz Gözcüsü"],
            BossKind::DuneBreaker => ["the Dune Breaker", "Kumul Kırıcı"],
            BossKind::ReedWatcher => ["the Reed Watcher", "Saz Gözcüsü"],
            BossKind::CinderCaller => ["the Cinder Caller", "Köz Çağıran"],
        },
        HeroEpithet(hero) => match hero {
            HeroId::Warrior => ["the sword knight", "kılıç şövalyesi"],
            HeroId::Duelist => ["the lightning duelist", "şimşek düellocu"],
            HeroId::Emberseer => ["the fire mage", "ateş büyücüsü"],
            HeroId::Ranger => ["the dust-runner archer", "toz koşucusu okçu"],
            HeroId::Bastion => ["the stone shield", "taş kalkan"],
            HeroId::Wyrmcaller => ["the dragon priestess", "ejder rahibesi"],
        },
        Weapon(weapon) => weapon_name(weapon),
        Signature(signature) => match signature {
            Move::Dash => ["Dash", "Atılma"],
            Move::Shadowstep => ["Shadowstep", "Gölge Adımı"],
            Move::FlameNova => ["Flame Nova", "Alev Halkası"],
            Move::VolleyRoll => ["Volley Roll", "Yaylım Takla"],
            Move::Bulwark => ["Bulwark", "Siper"],
            Move::Rally => ["Rally", "Çağrı"],
        },
        SignatureBlurb(signature) => match signature {
            Move::Dash => ["A quick dash that slips past blows", "Darbelerden sıyıran hızlı bir atılma"],
            Move::Shadowstep => [
                "Dash through foes; your next hit is critical",
                "Düşmanların içinden geç; sonraki vuruşun kritik olur",
            ],
            Move::FlameNova => {
                ["A ring of fire throws back what is close", "Bir ateş halkası yakındakileri savurur"]
            }
            Move::VolleyRoll => {
                ["Roll back and loose a fan of arrows", "Geri yuvarlan ve yelpaze gibi ok sal"]
            }
            Move::Bulwark => {
                ["Block for a moment and turn missiles back", "Bir an siper al ve mermileri geri çevir"]
            }
            Move::Rally => {
                ["Your dragon attacks twice as fast for a while", "Ejderin bir süre iki kat hızlı saldırır"]
            }
        },
        Monster(kind) => match kind {
            MonsterKind::Slime => ["Bog Slime", "Bataklık Balçığı"],
            MonsterKind::Bat => ["Dusk Bat", "Akşam Yarasası"],
            MonsterKind::Goblin => ["Goblin Slinger", "Sapancı Goblin"],
            MonsterKind::Wyrmling => ["Wyrmling", "Ejder Yavrusu"],
            // Buzkar's (#191): coined names (docs/naming.md) and what they are.
            MonsterKind::FrostSlime => ["Kirak Slime", "Kirak Balçığı"],
            MonsterKind::IceBat => ["Yelbuz Bat", "Yelbuz Yarasası"],
            MonsterKind::Yeti => ["Iriboz Brute", "Iriboz Devi"],
            MonsterKind::SnowWolf => ["Karbori Wolf", "Karbori Kurdu"],
            // Kumsar's (#193).
            MonsterKind::Scarab => ["Kumbit Scarab", "Kumbit Böceği"],
            MonsterKind::MummyArcher => ["Kefnok Archer", "Kefnok Okçusu"],
            MonsterKind::DuneScorpion => ["Agrep Scorpion", "Agrep Akrebi"],
            MonsterKind::SandWurm => ["Gomul Wurm", "Gomul Kurdu"],
            // Sazkara's (#194).
            MonsterKind::BogToad => ["Batbak Toad", "Batbak Kurbağası"],
            MonsterKind::Leech => ["Emsul Leech", "Emsul Sülüğü"],
            MonsterKind::DrownedKnight => ["Bogalp Knight", "Bogalp Şövalyesi"],
            MonsterKind::Wisp => ["Sonyan Wisp", "Sonyan Feneri"],
            // Kulzar's (#195).
            MonsterKind::MagmaSlime => ["Kizgun Slime", "Kizgun Balçığı"],
            MonsterKind::Imp => ["Odcin Imp", "Odcin Cini"],
            MonsterKind::ObsidianGolem => ["Karkaya Golem", "Karkaya Golemi"],
            MonsterKind::AshWraith => ["Kulyel Wraith", "Kulyel Hortlağı"],
            MonsterKind::Boar => ["Aziban Boar", "Aziban Domuzu"],
            MonsterKind::Drummer => ["Davcin Drummer", "Davcin Davulcusu"],
            MonsterKind::IceThrower => ["Buzatan Imp", "Buzatan Cini"],
            MonsterKind::FrostSprite => ["Ayazper Sprite", "Ayazper Perisi"],
            MonsterKind::Vulture => ["Leskan Vulture", "Leskan Akbabası"],
            MonsterKind::BurstBeetle => ["Patbit Beetle", "Patbit Böceği"],
            MonsterKind::Mosquito => ["Vizkan Mosquito", "Vizkan Sivrisineği"],
            MonsterKind::Crocodile => ["Batdis Crocodile", "Batdis Timsahı"],
            MonsterKind::EmberHound => ["Korit Hound", "Korit Tazısı"],
            MonsterKind::CinderBomb => ["Kulpat Cinder", "Kulpat Közü"],
        },
        GrowthStage(stage) => match stage {
            companion::GrowthStage::Hatchling => ["Hatchling", "Yavru"],
            companion::GrowthStage::Fledgling => ["Fledgling", "Genç"],
            companion::GrowthStage::Drake => ["Drake", "Ejder"],
        },
        Rarity(rarity) => match rarity {
            boons::Rarity::Common => ["Common", "Sıradan"],
            boons::Rarity::Rare => ["Rare", "Nadir"],
            boons::Rarity::Legendary => ["Legendary", "Efsanevi"],
        },
        Aspect(aspect) => match aspect {
            boons::Aspect::Blade => ["Strike", "Vuruş"],
            boons::Aspect::Vigor => ["Vigor", "Dirilik"],
            boons::Aspect::Flight => ["Flight", "Çeviklik"],
            // Whichever dragon flies along.
            boons::Aspect::Cinder => ["Dragon", "Ejderha"],
            boons::Aspect::Embers => ["Embers", "Köz"],
        },
        BoonTitle(boon) => boon_title(boon),
        BoonDescription(boon) => boon_description(boon),
        BoonCurse(boon) => match boon {
            Boon::MoltenHeart => ["-30 max health", "-30 azami can"],
            // Run variety: new kut.
            Boon::BloodPact => ["-15% attack damage", "-%15 saldırı hasarı"],
            Boon::WindbornPact => ["-20% max health", "-%20 azami can"],
            _ => ["", ""],
        },

        Tagline => [
            "{0}, last of the {1}, and her hatchling {2} against the elder dragons",
            "{1} soyunun sonu {0} ve yavru ejderi {2}, kadim ejderlere karşı",
        ],
        MenuPlay => ["Play", "Oyna"],
        MenuSettings => ["Settings", "Ayarlar"],
        MenuHeroes => ["Heroes", "Kahramanlar"],
        GoldAmount => ["¤{0}", "¤{0}"],
        MenuKeys => {
            ["Arrows: choose  -  Enter: select  -  Esc: back", "Oklar: seç  -  Enter: onayla  -  Esc: geri"]
        }
        ActionMove => ["Move", "Yürü"],
        ActionSword => ["Attack", "Saldır"],
        ActionDash => ["Special", "Özel hamle"],
        ActionBoons => same("Kut"),
        KeysMove => ["WASD / Arrows", "WASD / Oklar"],
        KeysSword => ["Space / J / Click", "Boşluk / J / Tık"],
        KeysDash => same("Shift / K"),
        KeysBoons => same("1  2  3"),
        TouchMove => ["Left thumb", "Sol başparmak"],
        TouchMoveLeftHanded => ["Right thumb", "Sağ başparmak"],
        TouchSword => ["Hold + slide right", "Sağda tut + kaydır"],
        TouchSwordLeftHanded => ["Hold + slide left", "Solda tut + kaydır"],
        TouchDash => ["Special button", "Özel hamle düğmesi"],
        TouchBoons => ["Tap a card", "Bir karta dokun"],

        BeginRun => ["Begin", "Başla"],
        StatHealth => ["Health", "Can"],
        StatSpeed => ["Speed", "Hız"],
        StatAttack => ["Attack", "Saldırı"],
        SignatureMove => ["Signature", "Özel hamle"],
        ComingSoon => ["Coming soon", "Yakında"],
        RealmLocked => ["Locked: {0}/{1} objectives in {2}", "Kilitli: {2} diyarında {0}/{1} görev"],
        Selected => ["Selected", "Seçili"],
        UnlockFor => ["Unlock ¤{0}", "¤{0} ile aç"],
        SwipeHint => ["Swipe to see the others", "Diğerlerini görmek için kaydır"],
        MenuDragons => ["Dragons", "Ejderler"],
        NextStep => ["Next", "İleri"],
        ReadyStep => ["Done", "Tamam"],
        BreathLabel => ["Breath", "Nefes"],
        BondLabel => ["Bond", "Bağ"],
        Companion(dragon) => match dragon {
            DragonId::Cinder => entry(CompanionName),
            DragonId::Rime => same("Ayazel"),
            DragonId::Volta => same("Simrek"),
            DragonId::Mossback => same("Ormak"),
            DragonId::Umbra => same("Karanu"),
            DragonId::Aurelion => same("Kunay"),
        },
        MenuRealms => ["Realms", "Diyarlar"],
        ElderLabel => ["Ruled by", "Hükümdarı"],
        Realm(realm) => match realm {
            RealmId::Emberwood => ["Yarpak Woods", "Yarpak Ormanı"],
            RealmId::Frostfang => same("Buzkar"),
            RealmId::Sunscar => same("Kumsar"),
            RealmId::Marsh => same("Sazkara"),
            RealmId::Caldera => same("Kulzar"),
        },
        RealmBlurb(realm) => match realm {
            RealmId::Emberwood => ["Green woods and old ruins", "Yeşil ormanlar ve eski yıkıntılar"],
            RealmId::Frostfang => ["Snow, ice and dark pines", "Kar, buz ve kara çamlar"],
            RealmId::Sunscar => {
                ["Dunes, oases and bleached bones", "Kum tepeleri, vahalar ve ağarmış kemikler"]
            }
            RealmId::Marsh => ["Dark water, reeds and fog", "Kara sular, sazlar ve sis"],
            RealmId::Caldera => ["Basalt, lava and falling ash", "Bazalt, lav ve yağan kül"],
        },
        RealmElder(realm) => same(match realm {
            RealmId::Emberwood => "Yosgar",
            RealmId::Frostfang => "Buzhan",
            RealmId::Sunscar => "Sahrak",
            RealmId::Marsh => "Yedra",
            RealmId::Caldera => "Kulhan",
        }),
        MenuForge => ["Forge", "Ocak"],
        MenuRecords => ["Records", "Rekorlar"],
        MenuUndercity => ["The undercity", "Yeraltı şehri"],
        FoeLore(foe) => super::undercity::lore(foe),
        MealName(meal) => super::hunt::meal_name(meal),
        MealPower(meal) => super::hunt::meal_power(meal),
        MixName(mix) => super::hunt::mix_name(mix),
        MixPower(mix) => super::hunt::mix_power(mix),
        LairAsks(challenge) => super::hunt::asks(challenge),
        LairCalls(challenge) => super::hunt::calls(challenge),
        LairHow(challenge) => super::hunt::how(challenge),
        LairHoldLeft => ["{0} s left", "{0} sn kaldı"],
        LairsOpen => ["Two new lairs open", "İki yeni in açıldı"],
        LairsOpenHint => ["Look for them on your map", "Yerleri haritanda"],
        LairShuts => ["The other lair shuts", "Öbür in kapandı"],
        LairShutsHint => ["New ones open once a boss falls", "Bir boss yenilince yenileri açılır"],
        NewObjectives => ["New objectives", "Yeni görevler"],
        NewObjectivesHint => ["The old ones made way for others", "Eskilerin yerini başkaları aldı"],
        WeatherName(kind) => super::weather::name(kind),
        WeatherHint(kind) => super::weather::hint(kind),
        WishTree => ["A wishing tree", "Dilek ağacı"],
        WishTreeHint => [
            "Stand in a ribbon's ring to tie it: a gift, for a price",
            "Bir çaputun halkasında dur, bağla: her armağanın bedeli var",
        ],
        WishStand => ["Stand in the ring to tie it", "Bağlamak için halkada dur"],
        WishOver => ["The ribbon comes loose", "Çaput çözüldü"],
        WishName(wish) => super::wishes::name(wish),
        WishGift(wish) => super::wishes::gift(wish),
        WishPrice(wish) => super::wishes::price(wish),
        Herd => ["The ground trembles", "Yer titriyor"],
        HerdHint => ["A wild herd! Off its track", "Yılkı geliyor! Yolundan çekil"],
        Balbal => ["Your balbal", "Senin balbalın"],
        BalbalHint => [
            "A stone for your last fall. Come near, and your shade rises",
            "Son düşüşünün taşı. Yaklaşırsan gölgen kalkar",
        ],
        ShadeRises => ["Your shade rises!", "Gölgen kalktı!"],
        ShadeHolds => ["Beat it and win back {0}", "Yen ve geri al: {0}"],
        ShadeBeaten => ["Your strength is yours again", "Gücün yine senin"],
        YearName(year) => super::calendar::name(year),
        YearOmen(year) => super::calendar::omen(year),
        TideRises => ["A tide rises!", "Akın var!"],
        TideOf => ["{0} on every side", "Her yandan {0}"],
        LairsWake => ["Two lairs open", "İki in açıldı"],
        LairsWakeHint => {
            ["Win one to feed your dragon; the other shuts", "Birini kazan, ejderini doyur; öbürü kapanır"]
        }
        RideBegins => ["On dragonback!", "Ejder sırtında!"],
        RideHint => [
            "Rested, {0} carries you over the horde when you run",
            "{0} dinlenince, koştuğunda seni sürünün üstünden taşır",
        ],
        DragonAte => ["{0} has eaten: {1}", "{0} yedi: {1}"],
        LairLine => ["{0} lair: {1}. Reward: {2}", "{0} ini: {1}. Ödül: {2}"],
        MorselReplaces => ["instead of: {0}", "şunun yerine: {0}"],
        HallBeaten => ["{0} / {1} beaten", "{0} / {1} yenildi"],
        FoeSlain => ["Slain: {0}", "Yenilen: {0}"],
        FoeUnknown => ["Under the cloth", "Örtünün altında"],
        HallShut => {
            ["The gate is barred. It opens once {0} does.", "Kapı sürgülü. {0} açılınca bu kapı da açılır."]
        }
        HallHintKeys => ["Move with WASD, back up with Esc", "WASD ile yürü, Esc ile yukarı çık"],
        HallHintTouch => ["Tap a statue to walk over to it", "Yanına gitmek için bir heykele dokun"],
        FoeUnknownBlurb => [
            "You have not beaten this one yet. Do, and the cloth comes off.",
            "Bunu henüz yenmedin. Yenersen örtüsü kalkar.",
        ],
        MenuScrolls => ["Scrolls", "Parşömenler"],
        ScrollTitle(scroll) => super::scrolls::title(scroll),
        ScrollText(scroll) => super::scrolls::story(scroll),
        ScrollMissing => ["Not found yet", "Henüz bulunmadı"],
        ScrollsNone => [
            "No scroll of this realm yet. Strong foes and bosses sometimes drop one.",
            "Bu diyardan parşömen yok. Güçlü düşmanlar ve bosslar bazen düşürür.",
        ],
        ScrollsFound => ["{0} / {1} found", "{0} / {1} bulundu"],
        PerfectDodge => ["Perfect!", "Kusursuz!"],
        DuetStruck => ["Duet!", "Düet!"],
        ScrollPicked => ["Scroll: {0}", "Parşömen: {0}"],
        ScrollSpare => ["Old scroll, sold +¤{0}", "Eski parşömen, satıldı +¤{0}"],
        ScrollsThisRun => ["New scrolls: {0}", "Yeni parşömen: {0}"],
        MenuDaily => ["Daily missions", "Günlük görevler"],
        TrialOff => ["No trial", "Sınavsız"],
        TrialLevel => ["Ember Trial {0}", "Köz Sınavı {0}"],
        TrialHint => [
            "Harder foes, more at once. Boss health +{0}%. The run pays +{1}% ¤",
            "Daha zorlu, daha kalabalık düşmanlar. Boss canı +%{0}. Tur +%{1} ¤ öder",
        ],
        HudTrial => ["Trial {0}", "Sınav {0}"],
        StatTrial => ["Ember Trial", "Köz Sınavı"],
        TrialLocked => ["Trials: clear it first", "Sınav: önce temizle"],
        DailyNextIn => ["All done! New ones in {0}h {1}m", "Hepsi tamam! Yenileri {0}sa {1}dk sonra"],
        DailyKeepStreak => ["Keep your {0}-day streak", "{0} günlük seriyi sürdür"],
        DailyTally => ["{0} of {1} done", "{0}/{1} tamam"],
        DailyHint => ["Every run counts", "Her tur sayılır"],
        Mission(deed) => mission(deed),
        Ranking => ["Today's ranking", "Günün sıralaması"],
        RankingBoard => ["Open: today's ranking", "Aç: günün sıralaması"],
        RankingHint => [
            "Your best run today counts, in any realm. The first ten get ¤ tomorrow.",
            "Bugünkü en iyi turun sayılır, diyar fark etmez. İlk on yarın ¤ alır.",
        ],
        RankingBest => ["Your best today", "Bugünkü en iyin"],
        RankingNone => ["No run finished yet today", "Bugün henüz tur bitirmedin"],
        RankingKills => ["Foes slain", "Kesilen canavar"],
        RankingBosses => ["Bosses", "Boss"],
        RankingObjectives => ["Objectives", "Görevler"],
        RankingLight => ["Light on gear", "Hafif donanım"],
        RankingPoints => ["{0} points", "{0} puan"],
        RankingNewBest => ["Your best of the day!", "Günün en iyi turun!"],
        RankingPlace => ["Place {0} of {1}", "Sıran {0}/{1}"],
        RankingPlacePays => ["Place {0} of {1}: ¤{2} tomorrow", "Sıran {0}/{1}: yarın ¤{2}"],
        RankingToTen => ["{0} more points to the first ten", "İlk ona {0} puan kaldı"],
        RankingChampion => ["Yesterday's first:", "Dünün birincisi:"],
        RankingYesterday => ["Yesterday: place {0} of {1}", "Dün: {1} kişi arasında {0}. oldun"],
        PrizeWaits => ["Your prize waits: ¤{0}", "Ödülün seni bekliyor: ¤{0}"],
        PrizeTitle => ["Your ranking prize", "Sıralama ödülün"],
        PrizePlace => [
            "You finished in place {0} of {1} in the day's ranking!",
            "Günün sıralamasında {1} oyuncu arasında {0}. oldun!",
        ],
        PrizeFirst => [
            "You came first of {0} in the day's ranking!",
            "Günün sıralamasında {0} oyuncu arasında birinci oldun!",
        ],
        PrizeAlone => [
            "You came first in the day's ranking! The more players there are, the larger the prize.",
            "Günün sıralamasında birinci oldun! Oyuncu arttıkça ödül de büyür.",
        ],
        PrizeCrown => {
            ["Today your name stands in the ranking with a crown.", "Bugün adın sıralamada taçla görünüyor."]
        }
        PrizeTake => ["Take ¤{0}", "¤{0} al"],
        RankingLeague => ["Players with {0} realms open", "{0} diyar açmış oyuncular"],
        RankingPlayers => ["{0} in today", "Bugün {0} kişi"],
        RankingAsking => ["Asking for the ranking...", "Sıralama getiriliyor..."],
        RankingUnreachable => ["The ranking can't be reached right now", "Sıralamaya şu an ulaşılamıyor"],
        RankingEmpty => ["Nobody is in yet today", "Bugün henüz kimse yok"],
        RankingJoin => ["Join the ranking", "Sıralamaya katıl"],
        RankingJoinHint => [
            "Everyone will see your best of the day as {0}. No account, and you can leave any time.",
            "Günün en iyi turunu herkes {0} adıyla görür. Hesap yok, istediğin an çıkabilirsin.",
        ],
        RankingJoinText => [
            "If you join, your best run of the day comes to us: its points, realm, length and what you did in it, how many realms you have open, and a random key drawn anew each day. The first ten are seen by everyone; you would be {0}. We use it only for the ranking and its prizes, and keep it about three days, on our server outside Türkiye. Leaving deletes it. If you are under 18, ask a parent first.",
            "Katılırsan günün en iyi turun bize gelir: puanı, diyarı, süresi, içinde neler yaptığın, kaç diyar açtığın ve her gün yenilenen rastgele bir anahtar. İlk onu herkes görür; senin adın {0} olur. Yalnızca sıralama ve ödülleri için kullanır, yurt dışındaki sunucumuzda yaklaşık üç gün saklarız. Çıkınca silinir. 18 yaşından küçüksen önce ailene sor.",
        ],
        RankingConsent => [
            "Do you give your explicit consent to our using your results for this?",
            "Sonuçlarının bunun için işlenmesine açık rıza veriyor musun?",
        ],
        RankingConsentYes => ["Yes, join", "Evet, katıl"],
        RankingConsentNo => ["No", "Hayır"],
        RankingJoined => ["You are {0}", "Adın: {0}"],
        RankingRename => ["Another name", "Başka ad"],
        RankingLeave => ["Leave", "Çık"],
        MissionBoss => ["Bring down {1}", "Boss'u devir: {1}"],
        MissionProgress => ["{0}/{1}", "{0}/{1}"],
        MissionDone => ["Daily mission done!", "Günlük görev tamam!"],
        MissionsDone => ["{0} daily missions done!", "{0} günlük görev tamam!"],
        ScalesEarned => ["+{0} Dragon Scales", "+{0} Ejder Pulu"],
        ShareButton => ["Share", "Paylaş"],
        ShareCopied => ["Copied!", "Kopyalandı!"],
        ShareFailed => ["Can't share here", "Burada paylaşılamıyor"],
        ShareRun => ["Alazar: Dragon of Embers - {0}", "Alazar: Dragon of Embers - {0}"],
        ShareCleared => ["Cleared in {0}", "{0} içinde temizlendi"],
        ShareFell => ["Fell at {0}", "{0} dayandı"],
        ShareTally => ["{0} slain, {1}/{2} bosses", "{0} canavar, {1}/{2} boss"],
        MenuShop => ["Shop", "Dükkân"],
        ScalesAmount => ["{0} Scales", "{0} Pul"],
        DyeName(dye) => match dye {
            Dye::Ember => ["Ember", "Köz"],
            Dye::Frost => ["Frost", "Ayaz"],
            Dye::Royal => ["Royal", "Erguvan"],
            Dye::Gilded => ["Gilded", "Yaldız"],
            Dye::Night => ["Night", "Gece"],
            Dye::Jade => ["Jade", "Yeşim"],
            Dye::Rose => ["Rose", "Gül"],
        },
        ShopOwnColours => ["Own colours", "Kendi renkleri"],
        SkinName(skin) => match skin {
            Skin::Ashsteppe => ["Ashsteppe Rider", "Külbozkır Atlısı"],
            Skin::AshenBastion => ["Ashen Bastion", "Kül Kalesi"],
            Skin::SkyWolf => ["Sky Wolf", "Gökbörü"],
            Skin::Snowveil => ["Snowveil Stalker", "Kar Peçeli Avcı"],
            Skin::DuneFalconer => ["Dune Falconer", "Kum Doğancısı"],
            Skin::StormKam => ["Storm Kam", "Fırtına Kamı"],
            Skin::Starweaver => ["Starweaver", "Yıldız Dokuyan"],
            Skin::CrimsonFox => ["Crimson Fox", "Kızıl Tilki"],
            Skin::Moonblade => ["Moonblade", "Ay Kılıcı"],
            Skin::CaveBear => ["Cave Bear", "Mağara Ayısı"],
            Skin::FrostWarden => ["Frost Warden", "Ayaz Bekçisi"],
            Skin::EmberPriestess => ["Ember Priestess", "Köz Rahibesi"],
            Skin::MoonWyrm => ["Moon Wyrm", "Ay Ejderi"],
        },
        ShopOwnLook => ["Own look", "Kendi görünümü"],
        ShopTryingOn => ["Trying on {0}", "{0} deneniyor"],
        MenuSkins => ["Skins", "Kıyafetler"],
        SkinsOwned => ["{0} of {1} owned", "{0}/{1}"],
        SkinTierName(tier) => match tier {
            SkinTier::Rare => ["Rare", "Nadir"],
            SkinTier::Epic => ["Epic", "Destansı"],
            SkinTier::Legendary => ["Legendary", "Efsanevi"],
        },
        SkinsPressAgain => ["Press again to buy", "Almak için tekrar bas"],
        SkinsPlayAs => ["Play as {0}", "{0} ile oyna"],
        SkinsHeroLocked => ["Unlock {0} first", "Önce {0} açılmalı"],
        ShopLooksFor => ["Looks for {0}", "{0} için görünüm"],
        ShopBuyFor => ["Buy: {0} Scales", "Al: {0} Pul"],
        ShopNeedScales => ["{0} Scales short", "{0} Pul eksik"],
        ShopWear => ["Wear", "Giy"],
        ShopWorn => ["Worn", "Giyili"],
        ShopEarnHint => ["Do daily missions to earn Scales", "Pul kazanmak için günlük görevleri yap"],
        StatRuns => ["Runs played", "Oynanan tur"],
        StatVictories => ["Victories", "Kazanılan zafer"],
        StatGoldEarned => ["¤ earned", "Kazanılan ¤"],
        StatTimePlayed => ["Time played", "Oynama süresi"],
        StatDailyStreak => ["Longest daily streak", "En uzun günlük seri"],
        NoRunsYet => {
            ["No runs yet: your best run will show here", "Henüz tur yok: en iyi turun burada görünecek"]
        }
        TabStats => ["Stats", "İstatistik"],
        MenuAchievements => ["Achievements", "Başarımlar"],
        GearName(item) => gear_name(item),
        GearCount => ["x{0}", "x{0}"],
        GearSell => ["Sell +¤{0}", "Sat +¤{0}"],
        GearSellConfirm => ["Tap again: +¤{0}", "Yine dokun: +¤{0}"],
        GearSellCommons => ["Sell spare Commons", "Fazla Sıradanları sat"],
        GearBlurb(item) => gear_blurb(item),
        PotionName(potion) => match potion {
            PotionId::HealingDraught => ["Healing Draught", "Şifa Şerbeti"],
            PotionId::EmberShield => ["Ember Shield", "Köz Kalkanı"],
            PotionId::SwiftfootTonic => ["Swiftfoot Tonic", "Yel Ayak Şurubu"],
            PotionId::FuryFlask => ["Fury Flask", "Öfke Matarası"],
            PotionId::LodestoneDust => ["Lodestone Dust", "Mıknatıs Tozu"],
        },
        PotionBlurb(potion) => match potion {
            PotionId::HealingDraught => {
                ["Low on health? Heals 40%, once", "Can azalınca bir kez %40 yeniler"]
            }
            PotionId::EmberShield => {
                ["Soaks up the first hits, 40% of health", "İlk darbeleri emer, canın %40'ı kadar"]
            }
            PotionId::SwiftfootTonic => ["+10% speed all run", "+%10 hız, tur boyunca"],
            PotionId::FuryFlask => ["+10% damage all run", "+%10 hasar, tur boyunca"],
            PotionId::LodestoneDust => ["Pulls orbs from 60% farther", "Kürecikleri %60 uzaktan çeker"],
        },
        MenuPotions => ["Potions", "İksirler"],
        PotionsHeld => ["x{0}", "x{0}"],
        PotionBuyFor => ["Buy ¤{0}", "Al ¤{0}"],
        PotionsFull => ["Full", "Dolu"],
        PotionBelt => ["Belt", "Kuşak"],
        PotionBeltHint => [
            "Belt potions work by themselves. Each run uses one of each.",
            "Kuşaktakiler kendiliğinden etki eder. Her tur birer tane harcar.",
        ],
        PotionSlotEmpty => ["Empty", "Boş"],
        PotionBeltCount => ["Potions {0}/{1}", "İksir {0}/{1}"],
        GearSlot(slot) => match slot {
            Slot::Ring => ["Ring", "Yüzük"],
            Slot::Amulet => ["Amulet", "Tılsım"],
            Slot::Boots => ["Boots", "Çizme"],
            Slot::Bracers => ["Bracers", "Bileklik"],
        },
        GearRarity(rarity) => match rarity {
            gear::Rarity::Common => entry(Rarity(boons::Rarity::Common)),
            gear::Rarity::Rare => entry(Rarity(boons::Rarity::Rare)),
            gear::Rarity::Epic => ["Epic", "Destansı"],
            gear::Rarity::Legendary => entry(Rarity(boons::Rarity::Legendary)),
        },
        StatName(stat) => stat_name(stat),
        EffectPercent => ["{0}{1}% {2}", "{0}%{1} {2}"],
        EffectAmount => ["{0}{1} {2}", "{0}{1} {2}"],
        EffectSet => ["{0}: {1}", "{0}: {1}"],
        StatChange => ["{0}: {1} > {2}", "{0}: {1} > {2}"],
        MenuEquipment => ["Equipment", "Ekipman"],
        GearFoundOf => ["{0} / {1} found", "{0} / {1} bulundu"],
        SlotEmpty => ["Empty", "Boş"],
        GearUnknown => ["???", "???"],
        GearNotFound => ["Not found yet", "Henüz bulunmadı"],
        GearWorn => ["Worn", "Kuşanıldı"],
        GearEquip => ["Equip", "Kuşan"],
        GearUnequip => ["Take off", "Çıkar"],
        GearKind => ["{0} {1}", "{0} {1}"],
        AchievementName(id) => achievement_name(id),
        AchievementBlurb(id) => achievement_blurb(id),
        AchievementsUnlocked => ["{0} / {1} unlocked", "{0} / {1} açıldı"],
        AchievementUnlocked => ["Achievement unlocked", "Başarım açıldı"],
        AchievementSecret => ["???", "???"],
        AchievementSecretBlurb => ["A secret, yet to be found", "Henüz bulunmamış bir sır"],
        AchievementReward => ["+¤{0}", "+¤{0}"],
        AchievementProgress => ["{0} / {1}", "{0} / {1}"],
        AchievementsThisRun => ["Achievements unlocked", "Açılan başarımlar"],
        AchievementGearReward => ["Item: {0}", "Eşya: {0}"],
        // The services' own names, which are not translated.
        ServiceName(Service::PlayGames) => same("Google Play Games"),
        ServiceName(Service::GameCenter) => same("Game Center"),
        LinkTo(Service::PlayGames) => ["Link Google Play Games", "Google Play Games'e bağla"],
        LinkTo(Service::GameCenter) => ["Link Game Center", "Game Center'a bağla"],
        ShowIn(Service::PlayGames) => ["Show in Google Play Games", "Google Play Games'de göster"],
        ShowIn(Service::GameCenter) => ["Show in Game Center", "Game Center'da göster"],
        AccountLinked => ["Linked", "Bağlı"],
        AccountNotLinked => ["Not linked", "Bağlı değil"],
        AccountLinking => ["Linking...", "Bağlanıyor..."],
        AccountFailed => ["Could not link", "Bağlanamadı"],
        GearFound => ["Item found!", "Eşya bulundu!"],
        GearDuplicate => ["{0} (already owned: +¤{1})", "{0} (zaten sende: +¤{1})"],
        ForgeUpgrade(upgrade) => match upgrade {
            forge::ForgeUpgrade::Vitality => ["Vitality", "Dayanıklılık"],
            forge::ForgeUpgrade::Might => ["Might", "Kudret"],
            forge::ForgeUpgrade::Greed => ["Greed", "Açgözlülük"],
        },
        ForgeNodeName(node) => forge_node(node),
        NpcName(npc) => npc_name(npc),
        PlaceName(place) => place_name(place),
        NpcGreeting(npc, line) => npc_greeting(npc, line),
        HubTalk => ["Talk", "Konuş"],
        AreaName(dragon) => match dragon {
            DragonId::Cinder => ["Ember vale", "Köz vadisi"],
            DragonId::Rime => ["Frozen lake", "Donmuş göl"],
            DragonId::Volta => ["Storm steppe", "Fırtına bozkırı"],
            DragonId::Mossback => ["Moss glade", "Yosunlu açıklık"],
            DragonId::Umbra => ["Shadow marsh", "Gölge sazlığı"],
            DragonId::Aurelion => ["Sun and moon dunes", "Güneş ve ay kumulları"],
        },
        AreaTwist(dragon) => match dragon {
            DragonId::Cinder => ["The bright ember goes round and round", "Parlak köz döner durur"],
            DragonId::Rime => ["You glide far over the ice", "Buzun üstünde uzun uzun süzülürsün"],
            DragonId::Volta => ["Gusts carry you along", "Rüzgar seni sürükler"],
            DragonId::Mossback => {
                ["Embers hang in rings, like petals", "Közler taç yaprağı gibi halka halka dizilir"]
            }
            DragonId::Umbra => ["The bright ember wanders wide", "Parlak köz uzaklarda gezinir"],
            DragonId::Aurelion => ["The moon's trail answers the sun's", "Ayın izi güneşin izini yanıtlar"],
        },
        FlightScore => ["Embers {0} - {1} s", "Köz {0} - {1} sn"],
        FlightChain => ["{0} in a row", "Üst üste {0}"],
        FlightNext => ["{0} embers win a heart", "{0} köz bir kalp kazandırır"],
        FlightAll => ["Every heart of the vale is won", "Vadinin bütün kalpleri kazanıldı"],
        FlightResult => ["Embers {0} - best {1}", "Köz {0} - en iyi {1}"],
        FlightWon => {
            ["{0}: hearts +{1}, breath +{2}% for good", "{0}: +{1} kalp, nefesi kalıcı olarak +%{2}"]
        }
        FlightPaid => ["Brought home: ¤{0}", "Eve getirdiğin: ¤{0}"],
        FlightStreak => ["Flight streak {0}: ¤ +{1}%", "Uçuş serisi {0}: ¤ +%{1}"],
        FlightRests => ["The embers gather again in {0}h {1}m", "Közler {0}sa {1}dk sonra yine toplanır"],
        FlightGo => ["Fly", "Uç"],
        FlightHintKeys => ["Fly through the embers with WASD", "WASD ile közlerin içinden uç"],
        FlightHintTouch => ["Drag to fly through the embers", "Közlerin içinden uçmak için sürükle"],
        HubOpen => ["Go on", "Devam"],
        HubHintKeys => ["Move with WASD, talk with E or Enter", "WASD ile yürü, E ya da Enter ile konuş"],
        HubHintTouch => ["Tap someone to walk over and talk", "Konuşmak için birine dokun"],
        SetOutAgain => ["Set out again", "Yine yola çık"],
        SetOutAgainKey => ["R: set out again", "R: yine yola çık"],
        ToCamp => ["To camp", "Kampa dön"],
        CreditsAuthor => ["Developed by Berat Dalsuna", "Geliştiren: Berat Dalsuna"],
        CreditsThanks => ["Special thanks", "Özel teşekkür"],
        SettingSimpleMenu => ["Simple menu", "Sade menü"],
        ForgeBuildTab => ["Build {0}", "Dizilim {0}"],
        ForgeTake => ["Take: {0} pt", "Al: {0} puan"],
        ForgeGiveBack => ["Give back: {0} pt", "Geri ver: {0} puan"],
        ForgeHeld => ["Others hang on it", "Başka düğümler ona bağlı"],
        ForgeNeeds => ["Needs {0} free pt", "{0} boş puan gerek"],
        ForgePoints => ["Points: {0} of {1} free", "Puan: {1} içinden {0} boş"],
        ForgeBuyPoint => ["+1 point ¤{0}", "+1 puan ¤{0}"],
        ForgeAllPoints => ["All {0} points bought", "{0} puanın tümü alındı"],
        ForgeOwned => ["Owned", "Alındı"],
        ForgeNotLinked => ["Take a linked node first", "Önce bağlı bir düğüm al"],
        ForgeGoldShare => ["+{0}% ¤ from runs", "Turlardan +%{0} ¤"],
        ForgeReset => ["Reset", "Sıfırla"],
        ForgeResetConfirm => ["Tap again: clear", "Yine dokun: boşalt"],
        ForgeRefunded => {
            ["The Forge runs on points now: ¤{0} came back", "Ocak artık puanla işliyor: ¤{0} geri geldi"]
        }
        ForgeBranch(branch) => match branch {
            forge::Branch::Start => ["Hearthstone {0}/{1}", "Ocak Taşı {0}/{1}"],
            forge::Branch::Blade => ["Blade {0}/{1}", "Kılıç {0}/{1}"],
            forge::Branch::Hearth => ["Hearth {0}/{1}", "Yürek {0}/{1}"],
            forge::Branch::Ember => ["Ember {0}/{1}", "Köz {0}/{1}"],
            forge::Branch::Bridge => ["Bridge {0}/{1}", "Köprü {0}/{1}"],
        },
        ForgeHint => ["Drag to move, +/- to zoom", "Kaydırmak için sürükle, yakınlaştırmak için +/-"],
        ForgeStartLine => ["Every build grows from here", "Her dizilim buradan büyür"],
        GoldEarned => ["Earned +¤{0}", "Kazanılan +¤{0}"],
        PayKills => ["Monsters", "Canavarlar"],
        PayMinutes => ["Minutes", "Dakikalar"],
        PayDragons => ["Bosses", "Bosslar"],
        PayObjectives => ["Objectives", "Görevler"],
        PayGrudge => ["Grudge settled", "Hesap görüldü"],
        PayShare => ["Forge and trial", "Ocak ve sınav"],
        PayClear => ["Realm cleared", "Diyar temizlendi"],
        PaySpent => ["Goblin trader", "Goblin tüccar"],
        MerchantGreeting(0) => ["One, two, three... a bargain!", "Bir, iki, üç... kelepir!"],
        MerchantGreeting(1) => ["I count in threes, friend!", "Ben üçer sayarım, dostum!"],
        MerchantGreeting(2) => ["No cheating! Only in twos.", "Hile yok! Sadece ikişer."],
        MerchantGreeting(3) => ["Fresh off the road, cheap as mud!", "Yoldan taze geldi, sudan ucuz!"],
        MerchantGreeting(4) => ["Psst! The dragon need not know.", "Hişt! Ejderha duymasın."],
        MerchantGreeting(5) => ["Four is bad luck. Take one!", "Dört uğursuzdur. Bir tane al!"],
        MerchantGreeting(6) => ["My pack is heavy. Help a goblin!", "Çantam ağır. Bir gobline yardım et!"],
        MerchantGreeting(_) => ["Stolen? No, no. Found!", "Çalıntı mı? Yok yok. Buldum!"],
        MerchantRefusal => ["Count again!", "Bir daha say!"],
        MerchantThanks => ["Two, two, two. Done!", "İki, iki, iki. Tamam!"],
        WareHeal => ["+ Full health", "+ Tam can"],
        WareReroll => ["+1 reroll", "+1 yeniden çekme"],
        ReviveHeadline => ["You fell", "Düştün"],
        ReviveOffer => [
            "Rise again at half health for ¤{0}. Once a run.",
            "¤{0} karşılığında canının yarısıyla kalk. Turda bir kez.",
        ],
        ReviveFor => ["Revive ¤{0}", "Diril: ¤{0}"],
        GiveUp => ["Give up", "Pes et"],
        WalletHolds => ["You have ¤{0}", "Kesende ¤{0} var"],
        CompanionEpithet(dragon) => match dragon {
            DragonId::Cinder => ["the spark hatchling", "kıvılcım yavrusu"],
            DragonId::Rime => ["the frost hatchling", "ayaz yavrusu"],
            DragonId::Volta => ["the storm hatchling", "fırtına yavrusu"],
            DragonId::Mossback => ["the forest hatchling", "orman yavrusu"],
            DragonId::Umbra => ["the shadow hatchling", "gölge yavrusu"],
            DragonId::Aurelion => ["the sun-and-moon hatchling", "gün-ay yavrusu"],
        },
        BreathBlurb(breath) => match breath {
            companion::Breath::FireBolts => {
                ["Fire bolts that burn through a foe", "Düşmanı delip geçen ateş topları"]
            }
            companion::Breath::FrostShards => {
                ["Ice shards that slow your foes", "Düşmanları yavaşlatan buz kıymıkları"]
            }
            companion::Breath::ChainLightning => {
                ["Lightning that leaps from foe to foe", "Düşmandan düşmana sıçrayan yıldırım"]
            }
            companion::Breath::SporeLobs => {
                ["Spores that leave healing moss", "Şifalı yosun bırakan sporlar"]
            }
            companion::Breath::CurseBolts => {
                ["Bolts that curse foes to take more harm", "Vurduğu düşmanı lanetler, daha çok yara aldırır"]
            }
            companion::Breath::SweepingBeam => ["A beam that sweeps an arc", "Yay çizerek tarayan bir ışın"],
        },
        BondBlurb(perk) => match perk {
            companion::BondPerk::None => {
                ["A loyal spark, growing with you", "Seninle büyüyen sadık bir kıvılcım"]
            }
            companion::BondPerk::ContactWard => {
                ["You take less harm from blows", "Darbelerden daha az yara alırsın"]
            }
            companion::BondPerk::Swiftness => ["You run faster", "Daha hızlı koşarsın"],
            companion::BondPerk::Regrowth => ["You slowly heal", "Yavaş yavaş iyileşirsin"],
            companion::BondPerk::DoubleEmbers => {
                ["Foes sometimes drop double embers", "Düşmanlar bazen çift köz düşürür"]
            }
            companion::BondPerk::FreeRevive => {
                ["Lifts you back up once a run", "Turda bir kez seni ayağa kaldırır"]
            }
        },

        HudHealth => ["HP {0}/{1}", "Can {0}/{1}"],
        HudLevel => ["Lv {0}", "Sv {0}"],
        HudKills => ["Kills {0}", "Leş {0}"],
        HudDragons => ["Bosses {0}/{1}", "Boss {0}/{1}"],
        HudDragonsCleared => ["Bosses {0}, cleared", "Boss {0}, temiz"],
        HintKeyboard => [
            "Move: WASD / Arrows  -  Attack: Space / J / Click  -  Special: Shift / K  -  Pause: Esc",
            "Yürü: WASD / Oklar  -  Saldır: Boşluk / J / Tık  -  Özel: Shift / K  -  Duraklat: Esc",
        ],
        HintTouch => [
            "Move: left thumb  -  Attack: hold right side, slide to aim  -  Special: the small button",
            "Yürü: sol başparmak  -  Saldır: sağ tarafı tut, nişan için kaydır  -  Özel: küçük düğme",
        ],
        HintTouchLeftHanded => [
            "Move: right thumb  -  Attack: hold left side, slide to aim  -  Special: the small button",
            "Yürü: sağ başparmak  -  Saldır: sol tarafı tut, nişan için kaydır  -  Özel: küçük düğme",
        ],
        LureStirs => ["{0} stirs", "{0} kıpırdanıyor"],
        BossEnraged => ["{0} - enraged", "{0} - öfkeli"],
        HudHeads => ["Heads {0}/{1} - body guarded", "Kafa {0}/{1} - gövde kapalı"],
        HudBodyOpen => ["Body open - strike!", "Gövde açık - vur!"],
        ObjectivesTitle => ["Objectives", "Görevler"],
        // Run objectives: each kind's titles, drawn at random per run (the
        // blanks every title of a kind fills are listed at `Key::ObjectiveTitle`).
        ObjectiveTitle(kind, title) => objective_title(kind, title),
        HomecomingFind => ["find it", "onu bul"],
        HomecomingCarry => ["carry it back", "geri taşı"],
        EliteTrait(quirk) => match quirk {
            objective::EliteTrait::Swift => ["Swift", "Hızlı"],
            objective::EliteTrait::Splitting => ["Splitting", "Bölünen"],
            objective::EliteTrait::Shielded => ["Shielded", "Kalkanlı"],
        },
        EliteName => ["{0} {1}", "{0} {1}"],
        GrudgeName(name) => same(match name {
            Vengeful::Kindar => "Kindar",
            Vengeful::Unutmaz => "Unutmaz",
            Vengeful::Kankor => "Kankor",
            Vengeful::Izbul => "Izbul",
            Vengeful::Dishan => "Dishan",
            Vengeful::Penkan => "Penkan",
            Vengeful::Hincar => "Hincar",
            Vengeful::Yaralp => "Yaralp",
            Vengeful::Dinmez => "Dinmez",
            Vengeful::Kovgun => "Kovgun",
            Vengeful::Donbek => "Donbek",
            Vengeful::Azgur => "Azgur",
        }),
        GrudgeTitle => ["{0} the {1}", "{0}, {1}"],

        LevelUp => ["Level up", "Seviye atladın"],
        ChestOffer => ["Boss's hoard", "Boss hazinesi"],
        Evolution => ["Weapon evolution", "Silah evrimi"],
        ChooseBoon => ["Level {0}  -  choose a kut", "Seviye {0}  -  bir kut seç"],
        ChooseBoonDoses => {
            ["Level {0}  -  choose a kut, it counts x{1}", "Seviye {0}  -  bir kut seç, x{1} sayılır"]
        }
        RerollBoons => ["Reroll ({0} left)", "Yeniden çek ({0} hak)"],
        BanishBoons => ["Banish ({0} left)", "Kov ({0} hak)"],
        BanishPick => ["Pick a card to banish", "Kovulacak kartı seç"],
        OncePerRun => ["Once per run", "Turda bir kez"],
        New => ["New", "Yeni"],
        NewUpTo => ["New - up to {0}", "Yeni - en çok {0}"],
        Owned => ["Owned {0}", "Sende {0}"],
        OwnedOf => ["Owned {0}/{1}", "Sende {0}/{1}"],
        Curse => ["Curse: {0}", "Lanet: {0}"],
        CardHotkey(index) => same(match index {
            0 => "[1]",
            1 => "[2]",
            _ => "[3]",
        }),

        Paused => ["Paused", "Duraklatıldı"],
        ResumeKeys => ["Press Esc or Enter to resume", "Devam için Esc ya da Enter'a bas"],
        ResumeTouch => ["Tap to resume", "Devam için dokun"],
        Resume => ["Resume", "Devam et"],
        SwapObjective => ["Swap an objective", "Görev değiştir"],
        SwapObjectiveHint => ["Pause to trade one for another", "Duraklat ve birini başkasıyla değiş"],
        SwapPick => ["Which one goes?", "Hangisi gitsin?"],
        ObjectiveSwapped => ["A new objective", "Yeni bir görev"],
        LeaveRun => ["Leave run", "Turdan çık"],
        MapTitle => ["Map", "Harita"],
        MapCloseKeys => ["Press M or Esc to close", "Kapatmak için M ya da Esc"],
        MapCloseTouch => ["Tap anywhere to close", "Kapatmak için dokun"],
        Paces => ["{0} m", "{0} m"],
        LeaveConfirm => ["Press again to leave", "Çıkmak için tekrar bas"],

        GameOverHeadline => ["The ember fades", "Köz söndü"],
        GameOverVerdict => {
            ["{0} has fallen and darkness rules the land", "{0} düştü, diyara artık karanlık hükmediyor"]
        }
        VictoryVerdict => ["The bosses are slain and the realm is free", "Bosslar öldü, diyar artık özgür"],
        PlayAgain => ["Play again", "Yine oyna"],
        MainMenu => ["Main menu", "Ana menü"],
        NewBest => ["New best!", "Yeni rekor!"],
        BestRun => [
            "Best  {0}/{1} bosses  level {2}  {3} slain  {4}",
            "Rekor  {0}/{1} boss  seviye {2}  {3} leş  {4}",
        ],
        StatTime => ["Time", "Süre"],
        StatLevel => ["Level reached", "Ulaşılan seviye"],
        StatMonsters => ["Monsters slain", "Öldürülen canavar"],
        StatDragons => ["Bosses slain", "Öldürülen boss"],
        RunSeed => ["Seed {0}", "Tohum {0}"],

        DragonDescends => ["{0} descends", "{0} iniyor"],
        BruteStomps => ["{0} stomps in", "{0} yeri sarsarak geliyor"],
        SummonerRises => ["{0} rises from the bog", "{0} bataklıktan yükseliyor"],
        ShamanAppears => ["{0} steps out of the snow", "{0} karların içinden çıkıyor"],
        TrueFormReturns => [
            "{0}: the elder you met in Yarpak, at home in the snow",
            "{0}: Yarpak'ta karşılaştığın kadim ejder, karlı yurdunda",
        ],
        BlizzardCloses => ["A blizzard closes in", "Tipi bastırıyor"],
        BlizzardSweeps => ["{0} sweeps frost across the snow", "{0} karı ayazla süpürüyor"],
        BossCallsWeather => ["{0} calls the sky down", "{0} göğü çağırıyor"],
        DragonEnrages => ["{0} enrages", "{0} öfkeleniyor"],
        DragonDefiant => ["{0} will not fall quietly", "{0} sessizce düşmeyecek"],
        CompanionGrows => ["{0} grows!", "{0} büyüyor!"],
        CompanionVolley(breath) => match breath {
            companion::Breath::FireBolts => {
                ["{0} - spits {1} fire bolts per volley", "{0} - her atışta {1} ateş topu"]
            }
            companion::Breath::FrostShards => {
                ["{0} - throws {1} ice shards per volley", "{0} - her atışta {1} buz kıymığı"]
            }
            companion::Breath::ChainLightning => {
                ["{0} - looses {1} lightning bolts per volley", "{0} - her atışta {1} yıldırım"]
            }
            companion::Breath::SporeLobs => ["{0} - lobs {1} spores per volley", "{0} - her atışta {1} spor"],
            companion::Breath::CurseBolts => {
                ["{0} - casts {1} curse bolts per volley", "{0} - her atışta {1} lanet topu"]
            }
            companion::Breath::SweepingBeam => {
                ["{0} - the beam sweeps {1} times as wide", "{0} - ışın {1} kat geniş tarıyor"]
            }
        },
        Rekindled => ["Rekindled", "Yeniden alevlendin"],
        BoonBurnsAway => ["The {0} burns away", "{0} yanıp kül oldu"],
        CompanionRevives => ["{0} lifts you back up", "{0} seni yeniden ayağa kaldırdı"],
        GrudgeArrives => ["It remembers you", "Seni hatırlıyor"],
        GrudgeSettled => ["Grudge settled", "Hesap görüldü"],
        GrudgeFalls => ["{0} has fallen: +¤{1}", "{0} düştü: +¤{1}"],
        EliteArrives => ["An elite approaches", "Seçkin bir düşman yaklaşıyor"],
        ObjectiveDone => ["Objective complete", "Görev tamam"],
        ObjectiveFailed => ["Objective missed", "Görev kaçtı"],
        AllObjectivesDone => ["Every objective complete", "Bütün görevler tamam"],
        ChestFound => {
            ["Chest found: an item, and a kut to choose", "Sandık bulundu: bir ekipman ve seçeceğin bir kut"]
        }
        ObjectivesTally => ["Objectives {0}/{1}", "Görevler {0}/{1}"],
        ObjectiveMet => ["Done", "Tamamlandı"],
        ObjectiveMissed => ["Missed", "Tamamlanmadı"],

        SettingsTitle => ["Settings", "Ayarlar"],
        SettingLanguage => ["Language", "Dil"],
        // Each language by its own name, whatever the game speaks.
        LanguageName(lang) => match lang {
            Lang::En => ["English", "English"],
            Lang::Tr => ["Türkçe", "Türkçe"],
        },
        SettingScreenShake => ["Screen shake", "Ekran sarsıntısı"],
        SettingHaptics => ["Vibration", "Titreşim"],
        SettingStickSize => ["Stick size", "Joystick boyutu"],
        StickSize(size) => match size {
            profile::StickSize::Small => ["Small", "Küçük"],
            profile::StickSize::Medium => ["Medium", "Orta"],
            profile::StickSize::Large => ["Large", "Büyük"],
        },
        SettingLeftHanded => ["Left-handed controls", "Solak kontroller"],
        SettingShowFps => ["Show FPS", "FPS göster"],
        SettingGraphics => ["Graphics", "Grafik"],
        GraphicsQuality(quality) => match quality {
            profile::GraphicsQuality::Low => ["Low", "Düşük"],
            profile::GraphicsQuality::High => ["High", "Yüksek"],
        },
        AutoPicked => ["{0} (auto)", "{0} (otomatik)"],
        SettingAnalytics => ["Share play stats", "İstatistikleri paylaş"],
        AnalyticsNote => [
            "Play stats: runs, deaths, kut picks, gear, achievements, ¤ earned and spent, tutorial steps and a random key drawn anew each day. No name, account or device ID. More under About, in the privacy policy.",
            "Oyun istatistikleri: turlar, ölümler, kut seçimleri, ekipman, başarımlar, kazanılan ve harcanan ¤, eğitim adımları ve her gün yenilenen rastgele bir anahtar. Ad, hesap ya da cihaz kimliği yok. Ayrıntısı Hakkında'daki gizlilik politikasında.",
        ],
        AnalyticsConsent => [
            "Turning it on gives your explicit consent to our using them to balance the game. Turning it off takes it back.",
            "Açarsan bunların oyunu dengelemek için işlenmesine açık rıza vermiş olursun. Kapatırsan rızanı geri alırsın.",
        ],
        BackToRun => ["Back to your run...", "Turuna dönülüyor..."],
        ShareStatsTitle => ["Help us balance the game?", "Oyunu dengelememize yardım eder misin?"],
        ShareStatsText => [
            "If you share, how your runs went comes to us: how long they last, what ends them, what you pick and what you spend ¤ on, with a random key drawn anew each day. No name, account or device ID. We use it only to balance the game, and keep it for 12 months at most, on our server outside Türkiye. In Settings you can stop at any time and have what you sent deleted. If you are under 18, ask a parent first.",
            "Paylaşırsan turlarının nasıl geçtiği bize gelir: ne kadar sürdüğü, nasıl bittiği, neler seçtiğin, ¤ ile ne aldığın ve her gün yenilenen rastgele bir anahtar. Ad, hesap ya da cihaz kimliği gelmez. Yalnızca oyunu dengelemek için kullanır, yurt dışındaki sunucumuzda en çok 12 ay saklarız. Ayarlar'dan istediğin an kapatabilir, gönderdiklerini sildirebilirsin. 18 yaşından küçüksen önce ailene sor.",
        ],
        ShareStatsConsent => [
            "Do you give your explicit consent to our using your play stats for this?",
            "Oyun istatistiklerinin bunun için işlenmesine açık rıza veriyor musun?",
        ],
        ShareStatsYes => ["Yes, share", "Evet, paylaş"],
        ShareStatsNo => ["No", "Hayır"],
        SettingMasterVolume => ["Volume", "Ses düzeyi"],
        SettingVolume(bus) => match bus {
            profile::Bus::Music => ["Music and ambience", "Müzik ve ortam"],
            profile::Bus::Effects => ["Effects", "Efektler"],
            profile::Bus::Interface => ["Interface", "Arayüz"],
        },
        SettingMute => ["Mute", "Sessiz"],
        Percent => ["{0}%", "%{0}"],
        On => ["On", "Açık"],
        Off => ["Off", "Kapalı"],
        PrivacyPolicy => ["Privacy policy", "Gizlilik politikası"],
        DeleteData => ["Delete my data", "Verilerimi sil"],
        DeleteDataConfirm => [
            "Select again: the play stats and ranking results you sent us are deleted from our server, sharing turns off and you leave the ranking. Your progress stays.",
            "Tekrar seç: bize gönderdiğin istatistikler ve sıralama sonuçların sunucumuzdan silinir, paylaşım kapanır, sıralamadan çıkarsın. İlerlemen kalır.",
        ],
        DeleteDataAsking => ["Deleting...", "Siliniyor..."],
        DeleteDataWaits => ["When online", "Bağlanınca silinecek"],
        DeleteDataDone => ["Deleted", "Silindi"],
        Contact => ["Contact us", "Bize ulaş"],
        Licences => ["Licences", "Lisanslar"],
        TabGame => ["Game", "Oyun"],
        TabDisplay => ["Display", "Görüntü"],
        TabSound => ["Sound", "Ses"],
        TabControls => ["Controls", "Kontroller"],
        TabAbout => ["About", "Hakkında"],
        ResetProgress => ["Reset progress", "İlerlemeyi sıfırla"],
        ResetConfirm => ["Select again to erase all progress", "Tüm ilerlemeyi silmek için tekrar seç"],
        ProgressErased => ["Progress reset", "İlerleme sıfırlandı"],
        HowToPlay => ["How to play", "Nasıl oynanır"],
        SettingTutorial => ["Tutorial next run", "Sonraki turda eğitim"],
        GuideOpen => ["Guide", "Rehber"],
        GuideStory => ["The story", "Hikâye"],
        GuideNext => ["Next", "İleri"],
        GuideSkip => ["Skip", "Geç"],
        GuideDone => ["Go on", "Devam"],
        GuidePage => ["{0} / {1}", "{0} / {1}"],
        GuideLater => ["Runs until this page opens: {0}", "Bu sayfa açılana dek kalan tur: {0}"],
        StoryText(line) => super::guide::story_text(line),
        NpcIntroduction(npc) => super::guide::introduction(npc),
        GuideTitle(topic) => super::guide::topic_title(topic),
        GuideText(topic) => super::guide::topic_text(topic),
        Back => ["Back", "Geri"],
        FpsCounter => same("{0} FPS"),

        TutorialHatched => ["{0} has hatched!", "{0} yumurtadan çıktı!"],
        TutorialOffer => ["Shall {0} show you how to fight?", "{0} sana dövüşmeyi göstersin mi?"],
        TutorialShowMe => ["Show me", "Göster"],
        TutorialSkip => ["Skip tutorial", "Eğitimi atla"],
        TutorialSkipKeys => ["Tab: skip tutorial", "Tab: eğitimi atla"],
        Tutorial(line) => match line {
            Line::MoveKeys => ["Walk with WASD or the arrows", "WASD ya da oklarla yürü"],
            Line::MoveTouch => ["Slide your left thumb to walk", "Yürümek için sol başparmağını kaydır"],
            Line::MoveTouchLeftHanded => {
                ["Slide your right thumb to walk", "Yürümek için sağ başparmağını kaydır"]
            }
            Line::StrikeKeys => [
                "Slay {0} monsters: hold Space, J or click",
                "{0} canavar yen: Boşluk, J ya da fareyi basılı tut",
            ],
            Line::StrikeTouch => {
                ["Slay {0} monsters: hold the right side", "{0} canavar yen: sağ tarafı basılı tut"]
            }
            Line::StrikeTouchLeftHanded => {
                ["Slay {0} monsters: hold the left side", "{0} canavar yen: sol tarafı basılı tut"]
            }
            Line::SpecialKeys => {
                ["Press Shift or K for your special: {0}", "Özel hamlen için Shift ya da K: {0}"]
            }
            Line::SpecialTouch => {
                ["Tap the small button for your special: {0}", "Özel hamlen için küçük düğmeye dokun: {0}"]
            }
            Line::Embers => {
                ["Gather the embers they drop to level up", "Seviye atlamak için düşen közleri topla"]
            }
            Line::ChooseKeys => {
                ["Pick a kut with 1, 2 or 3. It lasts all run", "1, 2 ya da 3 ile kut seç, tur boyunca sürer"]
            }
            Line::ChooseTouch => {
                ["Tap a kut to take it. It lasts all run", "Bir kuta dokun, tur boyunca sürer"]
            }
            Line::Cheer => ["Well done!", "Aferin!"],
            Line::Ready => ["You are ready. Now find the bosses!", "Artık hazırsın. Şimdi bossları bul!"],
        },
        GuardianWakes => ["{0} wakes in the sand", "{0} kumların içinde uyanıyor"],
        SerpentSurfaces => ["{0} bursts from the dunes", "{0} kum tepelerinden fırlıyor"],
        PortalsTear => ["{0} tears open the portals", "{0} geçitleri yırtıp açıyor"],
        WraithDrifts => ["{0} drifts out of the ash", "{0} külün içinden süzülüyor"],
        AshLordReturns => [
            "{0}: the elder you met in Yarpak, at home in the ash",
            "{0}: Yarpak'ta karşılaştığın kadim ejder, küllü yurdunda",
        ],
        EldersReturn => ["The bosses return, together", "Bosslar birlikte geri döndü"],
        RealmCleared => ["Realm cleared", "Diyar temizlendi"],
        EncoreBegins => [
            "Your win is kept. The gate breaks: bosses of every realm come through",
            "Zaferin kayıtlı. Kapı kırıldı: her diyarın bossları geliyor",
        ],
        GuestArrives => {
            ["{0} of {1} comes through the broken gate", "{1} diyarından {0} kırık kapıdan geçti"]
        }
        GuestsArrive => ["Two through the gate", "Kapıdan iki boss geçti"],
        LavaFloorRises => ["The ground melts", "Toprak eriyor"],
        LavaFloorFlows => ["{0} floods the caldera with lava", "{0} krateri lavla dolduruyor"],
        HudMoreBosses => ["{0} and {1} more", "{0} ve {1} tane daha"],
        // HUD size (#66).
        SettingHudSize => ["HUD size", "Arayüz boyutu"],
        SettingTextSize => ["Small text", "Küçük yazılar"],
        TextSize(size) => match size {
            profile::TextSize::Normal => ["Normal", "Normal"],
            profile::TextSize::Large => ["Larger", "Daha büyük"],
        },
        HudSize(size) => match size {
            profile::HudSize::Small => ["Small", "Küçük"],
            profile::HudSize::Medium => ["Medium", "Orta"],
            profile::HudSize::Large => ["Large", "Büyük"],
        },
        // Run variety: synergies.
        SynergyName(synergy) => synergy_name(synergy),
        SynergyBlurb(synergy) => synergy_blurb(synergy),
        SynergyAwakens => ["{0} awakens", "{0} uyandı"],
        SynergyCompletes => ["Awakens: {0}", "Uyandırır: {0}"],
        SynergyCloser => ["Toward {0}: {1} more", "{0} için {1} kut daha"],
        SynergiesAwake => ["Awakened: {0}", "Uyananlar: {0}"],
    }
}

// Run variety: synergies.
fn synergy_name(synergy: Synergy) -> [&'static str; 2] {
    match synergy {
        Synergy::CometTrail => ["Comet Trail", "Kuyrukluyıldız"],
        Synergy::Bloodmoon => ["Blood Moon", "Kızıl Ay"],
        Synergy::Dragonstorm => ["Dragonstorm", "Ejder Fırtınası"],
        Synergy::BrambleFortress => ["Bramble Fortress", "Diken Kale"],
        Synergy::PyreReborn => ["Pyre Reborn", "Közden Doğuş"],
        Synergy::EmberHarvest => ["Ember Harvest", "Köz Hasadı"],
        Synergy::WildfireCrown => ["Wildfire Crown", "Yangın Tacı"],
        Synergy::Tidebreaker => ["Tidebreaker", "Dalgakıran"],
        Synergy::HearthAndHome => ["Hearth and Home", "Ocak ve Yurt"],
        Synergy::LastLight => ["Last Light", "Son Işık"],
    }
}

fn synergy_blurb(synergy: Synergy) -> [&'static str; 2] {
    match synergy {
        Synergy::CometTrail => [
            "A comet strikes where your special move ends, for 30 damage",
            "Özel hamlen nerede biterse oraya 30 hasarlık bir kuyrukluyıldız düşer",
        ],
        Synergy::Bloodmoon => [
            "Critical hits arc to the nearest foe for 60% of their damage, and heal 1 more",
            "Kritik vuruşlar en yakın düşmana %60 hasarla sıçrar ve 1 can fazla iyileştirir",
        ],
        Synergy::Dragonstorm => [
            "Your dragon waits 15% less between attacks, hits 20% harder and pierces one more foe",
            "Ejderin saldırıları arasında %15 daha az bekler, %20 daha sert vurur ve bir düşmanı daha deler",
        ],
        Synergy::BrambleFortress => [
            "Thorns deal double, and each blow you take bursts thorns around you for 25 damage",
            "Dikenler iki kat hasar verir, aldığın her darbe çevrene 25 hasarlık diken saçar",
        ],
        Synergy::PyreReborn => [
            "Rise from the pyre once more, and regenerate 1 more health per second",
            "Közlerden bir kez daha doğarsın ve saniyede 1 can fazla yenilenir",
        ],
        Synergy::EmberHarvest => [
            "Embers fly to you from twice as far and grant 25% more experience",
            "Közler sana iki kat uzaktan uçar ve %25 daha fazla deneyim verir",
        ],
        Synergy::WildfireCrown => [
            "+25% chance that slain monsters burst into fire bolts, and +25% dragon bolt damage",
            "Ölen canavarların ateş toplarına dönüşüp patlama ihtimali +%25, ejder ateşi hasarı +%25",
        ],
        Synergy::Tidebreaker => [
            "Every second attack hurls a crescent of light, and your reach grows 15%",
            "Her ikinci saldırın bir ışık hilali fırlatır ve menzilin %15 büyür",
        ],
        Synergy::HearthAndHome => [
            "+20 max health, and hearts drop more often and heal 15 more",
            "+20 azami can, kalpler daha sık düşer ve 15 can fazla iyileştirir",
        ],
        Synergy::LastLight => [
            "In Last Stand the wait between your attacks is 45% shorter",
            "Son Direniş'teyken saldırıların arasındaki bekleme %45 kısalır",
        ],
    }
}

/// A proper noun: the same in every language.
const fn same(name: &'static str) -> [&'static str; 2] {
    [name, name]
}

fn weapon_name(weapon: WeaponId) -> [&'static str; 2] {
    match weapon {
        WeaponId::Longsword => ["Longsword", "Uzun Kılıç"],
        WeaponId::Greatsword => ["Greatsword", "Koca Kılıç"],
        WeaponId::Spear => ["Spear", "Mızrak"],
        WeaponId::TwinDaggers => ["Twin Daggers", "İkiz Hançer"],
        WeaponId::Katana => ["Katana", "Katana"],
        WeaponId::ThrowingKnives => ["Throwing Knives", "Fırlatma Bıçağı"],
        WeaponId::EmberStaff => ["Ember Staff", "Köz Asası"],
        WeaponId::FlameTome => ["Flame Tome", "Alev Kitabı"],
        WeaponId::MeteorRod => ["Meteor Rod", "Göktaşı Değneği"],
        WeaponId::Longbow => ["Longbow", "Uzun Yay"],
        WeaponId::Crossbow => ["Crossbow", "Arbalet"],
        WeaponId::Glaive => ["Boomerang Glaive", "Bumerang Pala"],
        WeaponId::ShieldMace => ["Shield and Mace", "Kalkan ve Gürz"],
        WeaponId::Warhammer => ["Warhammer", "Savaş Çekici"],
        WeaponId::Halberd => ["Halberd", "Teber"],
        WeaponId::BoneStaff => ["Bone Staff", "Kemik Asa"],
        WeaponId::DragonWhistle => ["Dragon Whistle", "Ejder Düdüğü"],
        WeaponId::ChainFlail => ["Chain Flail", "Zincirli Topuz"],
    }
}

/// What a daily mission asks for: `{0}` how much of it, `{1}` whom or what
/// it is about.
fn mission(deed: Deed) -> [&'static str; 2] {
    use Deed::*;
    match deed {
        Slay => ["Slay {0} monsters", "{0} canavar öldür"],
        SlayKind => ["Hunt {1} x{0}", "{0} {1} avla"],
        SlayIn => ["{1}: slay {0} monsters", "{1}: {0} canavar öldür"],
        SlayAs => ["Slay {0} monsters as {1}", "{1} ile {0} canavar öldür"],
        SlayWith => ["Slay {0} monsters with {1}", "{1} ile {0} canavar öldür"],
        Bosses => ["Slay bosses: {0}", "{0} boss öldür"],
        BossKind => ["Bring down {1} x{0}", "Boss'u devir: {1} x{0}"],
        Dodges => ["Make {0} perfect dodges", "{0} kusursuz kaçış yap"],
        Crashes => ["Knock foes into things {0} times", "Düşmanları {0} kez bir yere çarptır"],
        Duets => ["Strike {0} dragon duets", "Ejderinle {0} düet yap"],
        RunKills => ["Slay {0} monsters in one run", "Tek turda {0} canavar öldür"],
        RunLevel => ["Reach level {0} in a run", "Bir turda {0}. seviyeye ulaş"],
        RunMinutes => ["Last {0} minutes in one run", "Tek turda {0} dakika dayan"],
        RunBosses => ["Slay {0} bosses in one run", "Tek turda {0} boss öldür"],
        Objectives => ["Complete {0} objectives in runs", "Turlarda {0} hedef tamamla"],
        ObjectivesIn => ["{1}: complete {0} objectives", "{1}: {0} hedef tamamla"],
        Lairs => ["Feed your dragon at {0} lairs", "Ejderini {0} inde doyur"],
        Rides => ["Ride your dragon {0} times", "Ejderine {0} kez bin"],
        Wishes => ["Wishing tree ribbons: {0}", "Dilek ağacına {0} çaput bağla"],
        Merchant => ["Spend ¤{0} at the goblin merchant", "Goblin tüccarda ¤{0} harca"],
        Grudge => ["Settle your grudge", "Seni deviren düşmanla hesaplaş"],
        Shade => ["Beat the shade of your fallen hero", "Düşen kahramanının gölgesini yen"],
        Minutes => ["Fight for {0} minutes in all", "Toplam {0} dakika savaş"],
        MinutesBeside => ["Fight {0} minutes beside {1}", "{1} ile {0} dakika savaş"],
        Gold => ["Bring home ¤{0} from runs", "Turlardan ¤{0} kazan"],
        Vale => ["Catch {0} embers over the vale", "Vadide {0} köz yakala"],
        Clear => ["Clear {1}", "Temizle: {1}"],
        Trial => ["Win an Ember Trial", "Bir Köz Sınavı kazan"],
    }
}

fn place_name(place: crate::hub::PlaceId) -> [&'static str; 2] {
    use crate::hub::PlaceId::*;
    match place {
        Hearth => ["The hearth", "Ocak başı"],
        Meadow => ["Dragon meadow", "Ejder otlağı"],
        Bazaar => ["Bazaar", "Pazar yeri"],
        Stones => ["Old stones", "Eski taşlar"],
    }
}

fn npc_name(npc: crate::hub::NpcId) -> [&'static str; 2] {
    use crate::hub::NpcId::*;
    match npc {
        Smith => ["Smith", "Demirci"],
        Quartermaster => ["Quartermaster", "Levazımcı"],
        Alchemist => ["Alchemist", "Simyacı"],
        Tailor => ["Tailor", "Terzi"],
        Chronicler => ["Chronicler", "Tarihçi"],
        DragonKeeper => ["Dragon keeper", "Ejder bakıcısı"],
        RealmGate => ["Realm gate", "Diyar kapısı"],
        NoticeBoard => ["Daily board", "Günün panosu"],
        Storyteller => ["Storyteller", "Ozan"],
        Undercity => ["Undercity", "Yeraltı şehri"],
        SparkBowl => ["Spark bowl", "Kıvılcım çanağı"],
    }
}

/// Each NPC's greetings, under 40 characters in both languages. An NPC
/// with fewer lines in `hub.ron` never says the later ones.
fn npc_greeting(npc: crate::hub::NpcId, line: u8) -> [&'static str; 2] {
    use crate::hub::NpcId::*;
    match (npc, line) {
        (Smith, 0) => ["The anvil's warm. Build something.", "Örs sıcak. Bir şey dövelim."],
        (Smith, 1) => ["Pay the anvil, grow stronger.", "Örse öde, güçlen."],
        (Smith, _) => ["Every build starts at the stone.", "Her dizilim taştan başlar."],
        (Quartermaster, 0) => ["Let's see what you found.", "Bakalım ne bulmuşsun."],
        (Quartermaster, 1) => ["Rings, boots, all sorted.", "Yüzük, çizme, hepsi yerinde."],
        (Quartermaster, _) => ["Sell me your spares.", "Fazlalarını bana sat."],
        (Alchemist, 0) => ["A draught for the road?", "Yol için bir şerbet?"],
        (Alchemist, 1) => ["Three to a belt, no more.", "Kuşağa üç, fazlası yok."],
        (Alchemist, _) => ["Fresh from the cauldron.", "Kazandan yeni çıktı."],
        (Tailor, 0) => ["Dyes and skins, friend.", "Boyalar, kıyafetler, dostum."],
        (Tailor, 1) => ["Look sharp out there.", "Orada şık görün."],
        (Tailor, _) => ["Scales buy the finest cloth.", "En iyi kumaş pulla alınır."],
        (Chronicler, 0) => ["Your deeds are written here.", "Yaptıkların burada yazılı."],
        (Chronicler, _) => ["Shall I read your records?", "Kayıtlarını okuyayım mı?"],
        (DragonKeeper, 0) => ["The dragons are restless.", "Ejderler huzursuz."],
        (DragonKeeper, 1) => ["Pick a friend for the road.", "Yol için bir dost seç."],
        (DragonKeeper, _) => ["Kivo saved you a spark.", "Kivo sana bir kıvılcım ayırdı."],
        (RealmGate, 0) => ["The gate hums with embers.", "Kapı közlerle uğulduyor."],
        (RealmGate, _) => ["Beyond: the realms.", "Ötede: diyarlar."],
        (NoticeBoard, _) => ["Today's missions are up.", "Günün görevleri asıldı."],
        (Undercity, _) => ["Steps go down. Someone lit the lamps.", "Basamaklar iniyor. Kandiller yanık."],
        (SparkBowl, 0) => ["Your dragon wants to fly.", "Ejderin uçmak istiyor."],
        (SparkBowl, 1) => ["Up there, you are the dragon.", "Yukarıda ejder sensin."],
        (SparkBowl, _) => ["Bright embers count for three.", "Parlak köz üç sayılır."],
        (Storyteller, 0) => ["Bring me what the wind tore out.", "Yelin kopardığı sayfaları getir."],
        (Storyteller, 1) => ["Sit. This one is about you.", "Otur. Bu senin hikâyen."],
        (Storyteller, _) => ["Every scroll is half a truth.", "Her parşömen yarım bir gerçek."],
    }
}

fn forge_node(node: forge::ForgeNode) -> [&'static str; 2] {
    use forge::ForgeNode::*;
    match node {
        Start => ["Hearthstone", "Ocak Taşı"],
        BladeEdge => ["Honed Edge", "Bilenmiş Ağız"],
        BladeHaste => ["Quick Hand", "Çevik El"],
        BladePoint => ["Keen Point", "Sivri Uç"],
        Whetstone => ["Whetstone", "Bileği Taşı"],
        BladeKeen => ["Sharp Eye", "Keskin Bakış"],
        BladeReach => ["Long Arm", "Uzun Kol"],
        DuelistsEye => ["Duelist's Eye", "Düellocu Gözü"],
        BladeBite => ["Deep Bite", "Derin Isırık"],
        GlassEmber => ["Glass Ember", "Cam Köz"],
        HearthVigor => ["Vigor", "Dinçlik"],
        HearthHide => ["Thick Hide", "Kalın Post"],
        HearthRoot => ["Hearth Root", "Ocak Kökü"],
        StoutHeart => ["Stout Heart", "Yiğit Yürek"],
        HearthWarmth => ["Hearth Warmth", "Ocak Sıcaklığı"],
        HearthPlate => ["Iron Plate", "Demir Levha"],
        KindledBlood => ["Kindled Blood", "Tutuşmuş Kan"],
        HearthMarrow => ["Strong Marrow", "Sağlam İlik"],
        IronHearth => ["Iron Hearth", "Demir Ocak"],
        EmberSpark => ["Spark", "Kıvılcım"],
        EmberPull => ["Ember Pull", "Köz Çekimi"],
        EmberCoin => ["Coin Purse", "Akçe Kesesi"],
        WyrmBond => ["Wyrm Bond", "Ejder Bağı"],
        EmberLore => ["Ember Lore", "Köz Bilgisi"],
        EmberPurse => ["Heavy Purse", "Ağır Kese"],
        GoldenHoard => ["Dragon Hoard", "Ejder Hazinesi"],
        EmberWing => ["Ember Wing", "Köz Kanat"],
        DragonsPact => ["Dragon's Pact", "Ejder Andı"],
        BridgeSteel => ["Steel and Hearth", "Çelik ve Ocak"],
        BridgeAsh => ["Ash Road", "Kül Yolu"],
    }
}

fn gear_name(item: GearId) -> [&'static str; 2] {
    match item {
        GearId::CopperRing => ["Copper Ring", "Bakır Yüzük"],
        GearId::EmberRing => ["Ember Ring", "Köz Yüzük"],
        GearId::AlazarSignet => ["Alazar Signet", "Alazar Mührü"],
        GearId::BoneCharm => ["Bone Charm", "Kemik Muska"],
        GearId::HearthAmulet => ["Hearth Amulet", "Ocak Tılsımı"],
        GearId::WyrmheartAmulet => ["Wyrmheart Amulet", "Ejder Yüreği Tılsımı"],
        GearId::LeatherBoots => ["Leather Boots", "Deri Çizme"],
        GearId::SwiftBoots => ["Swift Boots", "Çevik Çizme"],
        GearId::WindstriderBoots => ["Windstrider Boots", "Yel Adımı Çizme"],
        GearId::IronBracers => ["Iron Bracers", "Demir Bileklik"],
        GearId::ThornguardBracers => ["Thornguard Bracers", "Dikenli Bileklik"],
        GearId::FuryBracers => ["Fury Bracers", "Öfke Bilekliği"],
        GearId::IronBand => ["Iron Band", "Demir Halka"],
        GearId::BoneRing => ["Bone Ring", "Kemik Yüzük"],
        GearId::SilverRing => ["Silver Ring", "Gümüş Yüzük"],
        GearId::StormRing => ["Storm Ring", "Fırtına Yüzüğü"],
        GearId::FangRing => ["Fang Ring", "Diş Yüzük"],
        GearId::BlazeRing => ["Blaze Ring", "Alev Yüzüğü"],
        GearId::WyrmEyeRing => ["Wyrm Eye Ring", "Ejder Gözü Yüzüğü"],
        GearId::FeatherCharm => ["Feather Charm", "Tüy Muska"],
        GearId::ClayAmulet => ["Clay Amulet", "Kil Tılsım"],
        GearId::SpiritTotem => ["Spirit Totem", "Ruh Totemi"],
        GearId::MoonPendant => ["Moon Pendant", "Ay Kolyesi"],
        GearId::SunPendant => ["Sun Pendant", "Güneş Kolyesi"],
        GearId::DragonTooth => ["Dragon Tooth", "Ejder Dişi"],
        GearId::PhoenixAmulet => ["Phoenix Amulet", "Anka Tılsımı"],
        GearId::TravelerBoots => ["Traveler's Boots", "Yolcu Çizmesi"],
        GearId::SoftSoles => ["Soft Soles", "Yumuşak Taban"],
        GearId::MarshWaders => ["Marsh Waders", "Bataklık Çizmesi"],
        GearId::DuneRunners => ["Dune Runners", "Kum Koşucuları"],
        GearId::ShadowTreads => ["Shadow Treads", "Gölge Adımları"],
        GearId::IronGreaves => ["Iron Greaves", "Demir Dizlik"],
        GearId::StormStriders => ["Storm Striders", "Fırtına Adımları"],
        GearId::LeatherBracers => ["Leather Bracers", "Deri Bileklik"],
        GearId::CordWraps => ["Cord Wraps", "Sargı Bileklik"],
        GearId::ScaleBracers => ["Scale Bracers", "Pullu Bileklik"],
        GearId::HunterBracers => ["Hunter's Bracers", "Avcı Bilekliği"],
        GearId::BloodBracers => ["Blood Bracers", "Kan Bilekliği"],
        GearId::WardenBracers => ["Warden's Bracers", "Bekçi Bilekliği"],
        GearId::AshenGauntlets => ["Ashen Gauntlets", "Küllü Eldiven"],
    }
}

fn stat_name(stat: boons::Stat) -> [&'static str; 2] {
    use boons::Stat;
    match stat {
        Stat::MaxHealth => ["max health", "azami can"],
        Stat::MoveSpeed => ["movement speed", "hareket hızı"],
        Stat::Damage => ["attack damage", "saldırı hasarı"],
        Stat::CritChance => ["critical chance", "kritik vuruş şansı"],
        Stat::AttackCooldown => ["time between attacks", "saldırı arası süre"],
        Stat::AttackReach => ["attack reach", "saldırı menzili"],
        Stat::Armor => ["armor", "zırh"],
        Stat::DashCooldown => ["special move cooldown", "özel hamle bekleme süresi"],
        Stat::PickupRadius => ["pickup range", "toplama menzili"],
        Stat::RegenPerSecond => ["health regained per second", "saniyede yenilenen can"],
        Stat::CompanionDamage => ["dragon bolt damage", "ejder ateşi hasarı"],
        Stat::CompanionCooldown => ["time between dragon volleys", "ejder atışları arası süre"],
        Stat::CompanionPierce => ["foes a dragon bolt pierces", "ejder ateşinin deldiği düşman"],
        Stat::DashTrailDamage => ["dash trail damage", "atılma izi hasarı"],
        Stat::Thorns => ["damage to monsters that touch you", "sana dokunan canavarlara hasar"],
        Stat::CritHeal => ["health per critical hit", "kritik vuruş başına can"],
        Stat::WaveEvery => ["swings per wave of light", "ışık dalgası başına savuruş"],
        Stat::LastStand => ["Last Stand", "Son Direniş"],
        Stat::Rebirths => ["Rebirths", "Yeniden doğuş"],
        Stat::XpMultiplier => ["experience gained", "kazanılan deneyim"],
        Stat::CorpseBurstChance => ["chance a slain monster bursts", "ölen canavarın patlama şansı"],
        Stat::HeartChance => ["heart drop chance", "kalp düşme şansı"],
        Stat::HeartHeal => ["health per heart", "kalp başına can"],
        // Run variety: new boon stats.
        Stat::Lifesteal => ["of your blows' damage healed", "vuruş hasarından iyileşme"],
        Stat::ExecuteBelow => ["health under which monsters fall", "canavarın düştüğü can eşiği"],
        Stat::SmoulderDamage => ["smoulder damage per second", "saniyede kor yanığı hasarı"],
        Stat::ChillOnHit => ["slow of your blows", "vuruşlarının yavaşlatması"],
        Stat::HaloEmbers => ["embers circling you", "çevrende dönen köz"],
        Stat::HaloDamage => ["ember halo damage", "köz halesi hasarı"],
        Stat::SkyfallDamage => ["falling star damage", "kayan yıldız hasarı"],
        Stat::RushHaste => ["attack speed per recent kill", "son öldürme başına saldırı hızı"],
        Stat::BossDamage => ["damage to bosses", "bosslara hasar"],
        Stat::WardSeconds => ["seconds for the ember ward to rekindle", "köz siperinin yenilenme süresi"],
        Stat::ArcShare => ["of critical damage arcing on", "kritik hasarın sıçrayan payı"],
        Stat::LevelHeal => ["health healed per level", "seviye başına iyileşen can"],
        Stat::Knockback => ["knockback", "geri itme"],
        Stat::CritMultiplier => ["critical hit damage", "kritik vuruş hasarı"],
        // Run variety: synergy powers
        Stat::DashBlast => ["blast where your special move ends", "özel hamlenin bittiği yerde patlama"],
        Stat::CritArc => ["of a critical hit arcing on", "kritik vuruşun sıçrayan payı"],
        Stat::ThornBurst => ["thorn burst when you are hit", "vurulunca diken patlaması"],
        Stat::LastLight => ["faster attacks in Last Stand", "Son Direniş'te daha hızlı saldırı"],
        Stat::ThunderDamage => ["thunderhead damage", "kara bulut hasarı"],
        Stat::FrostNovaDamage => ["frost nova damage", "ayaz halkası hasarı"],
    }
}

fn gear_blurb(item: GearId) -> [&'static str; 2] {
    match item {
        GearId::CopperRing => ["+5% attack damage", "+%5 saldırı hasarı"],
        GearId::EmberRing => ["+5% critical chance", "+%5 kritik vuruş şansı"],
        GearId::AlazarSignet => [
            "+12% attack damage, and a star falls where your special move ends",
            "+%12 saldırı hasarı; özel hamlenin bittiği yere yıldız düşer",
        ],
        GearId::BoneCharm => ["+8 max health", "+8 azami can"],
        GearId::HearthAmulet => ["Regenerate 0.5 health per second", "Saniyede 0,5 can yenilenir"],
        GearId::WyrmheartAmulet => [
            "+15% dragon bolt damage, and its bolts pierce one more foe",
            "+%15 ejder ateşi hasarı; atışları bir düşmanı daha deler",
        ],
        GearId::LeatherBoots => ["+4% movement speed", "+%4 hareket hızı"],
        GearId::SwiftBoots => ["+7% movement speed", "+%7 hareket hızı"],
        GearId::WindstriderBoots => [
            "+8% movement speed, and your special move leaves a trail of fire",
            "+%8 hareket hızı; özel hamlen ardında ateşten iz bırakır",
        ],
        GearId::IronBracers => ["+1 armor", "+1 zırh"],
        GearId::ThornguardBracers => [
            "+1 armor, and monsters that touch you take 5 damage",
            "+1 zırh ve sana dokunan canavarlar 5 hasar alır",
        ],
        GearId::FuryBracers => [
            "Attack 8% faster, and faster still for each fresh kill",
            "%8 daha hızlı saldır; her yeni leşle daha da hızlan",
        ],
        GearId::IronBand => ["Attacks 2% faster", "%2 daha hızlı saldırı"],
        GearId::BoneRing => ["+2% critical chance", "+%2 kritik vuruş şansı"],
        GearId::SilverRing => ["+7% attack damage", "+%7 saldırı hasarı"],
        GearId::StormRing => ["+6% reach", "+%6 menzil"],
        GearId::FangRing => ["+20% critical damage", "+%20 kritik hasar"],
        GearId::BlazeRing => ["+10% attack damage, -5 max health", "+%10 saldırı hasarı, -5 azami can"],
        GearId::WyrmEyeRing => [
            "+6% critical chance, and critical hits leap to another foe",
            "+%6 kritik vuruş şansı; kritikler başka düşmana sıçrar",
        ],
        GearId::FeatherCharm => ["+5 pickup reach", "+5 toplama menzili"],
        GearId::ClayAmulet => ["+6 max health", "+6 azami can"],
        GearId::SpiritTotem => ["+8% dragon bolt damage", "+%8 ejder ateşi hasarı"],
        GearId::MoonPendant => ["Regenerate 0.25 health per second", "Saniyede 0,25 can yenilenir"],
        GearId::SunPendant => ["+6% experience", "+%6 deneyim"],
        GearId::DragonTooth => ["Your dragon breathes 8% faster", "Ejderin %8 daha sık ateş eder"],
        GearId::PhoenixAmulet => [
            "+10 max health, and a ward takes one blow every 25 seconds",
            "+10 azami can; bir siper 25 saniyede bir darbeyi savuşturur",
        ],
        GearId::TravelerBoots => {
            ["+3% movement speed, +3 pickup reach", "+%3 hareket hızı, +3 toplama menzili"]
        }
        GearId::SoftSoles => ["Your special move recharges 3% faster", "Özel hamlen %3 daha hızlı dolar"],
        GearId::MarshWaders => ["+1 armor", "+1 zırh"],
        GearId::DuneRunners => [
            "+5% movement speed, your special move recharges 4% faster",
            "+%5 hareket hızı, özel hamlen %4 daha hızlı dolar",
        ],
        GearId::ShadowTreads => {
            ["Your special move recharges 10% faster", "Özel hamlen %10 daha hızlı dolar"]
        }
        GearId::IronGreaves => ["+2 armor, 4% slower", "+2 zırh, %4 daha yavaş"],
        GearId::StormStriders => [
            "+10% movement speed, and lightning strikes near you",
            "+%10 hareket hızı; yakınına yıldırımlar düşer",
        ],
        GearId::LeatherBracers => ["+5 max health", "+5 azami can"],
        GearId::CordWraps => ["Attacks 2% faster", "%2 daha hızlı saldırı"],
        GearId::ScaleBracers => ["+1 armor, +3 max health", "+1 zırh, +3 azami can"],
        GearId::HunterBracers => ["+3% critical chance, +3% reach", "+%3 kritik vuruş şansı, +%3 menzil"],
        GearId::BloodBracers => ["+5% attack damage, -4 max health", "+%5 saldırı hasarı, -4 azami can"],
        GearId::WardenBracers => ["+1 armor, +6 max health", "+1 zırh, +6 azami can"],
        GearId::AshenGauntlets => [
            "+8% attack damage, and your blows set foes alight",
            "+%8 saldırı hasarı; darbelerin düşmanı tutuşturur",
        ],
    }
}

fn boon_title(boon: Boon) -> [&'static str; 2] {
    match boon {
        Boon::WhettedEdge => ["Whetted Edge", "Bilenmiş Uç"],
        Boon::WardensVigor => ["Alazar's Vigor", "Alazar Gücü"],
        Boon::Fleetfoot => ["Fleetfoot", "Çevik Adım"],
        Boon::KeenEye => ["Keen Eye", "Keskin Göz"],
        Boon::EmberHeart => ["Ember Heart", "Köz Yürek"],
        Boon::Wingbeat => ["Wingbeat", "Kanat Çırpışı"],
        Boon::Lodestone => ["Lodestone", "Mıknatıs Taşı"],
        Boon::Scalemail => ["Scalemail", "Pul Zırh"],
        Boon::SweepingArc => ["Long Reach", "Uzun Erim"],
        Boon::Kindling => ["Kindling", "Çıra"],
        Boon::Fervor => ["Fervor", "Coşku"],
        Boon::Stokedflame => ["Stoked Flame", "Harlanan Alev"],
        Boon::EmberWake => ["Ember Wake", "Köz İzi"],
        Boon::Thornhide => ["Thornhide", "Diken Deri"],
        Boon::SanguineEdge => ["Sanguine Edge", "Kanlı Uç"],
        Boon::CrescentWave => ["Crescent Wave", "Hilal Dalgası"],
        Boon::TwinFlame => ["Twin Flame", "İkiz Alev"],
        Boon::LastStand => ["Last Stand", "Son Direniş"],
        Boon::MoltenHeart => ["Molten Heart", "Erimiş Yürek"],
        Boon::PhoenixFeather => ["Phoenix Feather", "Anka Tüyü"],
        Boon::EmberTithe => ["Ember Tithe", "Köz Vergisi"],
        Boon::Wildfire => ["Wildfire", "Yangın Fırtınası"],
        Boon::Hearthkeeper => ["Hearthkeeper", "Ocak Bekçisi"],
        // Run variety: new kut. Erlik rules the underworld, Tengri the sky,
        // Asena is the she-wolf of the old tales and Umay the mother who
        // shelters.
        Boon::ErliksThirst => ["Erlik's Thirst", "Erlik'in Susuzluğu"],
        Boon::MercyStroke => ["Mercy Stroke", "Son Darbe"],
        Boon::Smoulder => ["Smoulder", "Kor Yanığı"],
        Boon::Rimebite => ["Rimebite", "Ayaz Isırığı"],
        Boon::EmberHalo => ["Ember Halo", "Köz Halesi"],
        Boon::TengrisWrath => ["Tengri's Wrath", "Tengri'nin Gazabı"],
        Boon::AsenasFury => ["Asena's Fury", "Asena'nın Hiddeti"],
        Boon::Dragonbane => ["Dragonbane", "Ejderkıran"],
        Boon::EmberWard => ["Ember Ward", "Köz Siperi"],
        Boon::Stormcall => ["Stormcall", "Fırtına Çağrısı"],
        Boon::SecondWind => ["Second Wind", "İkinci Nefes"],
        Boon::RamsHorn => ["Ram's Horn", "Koç Boynuzu"],
        Boon::FalconsTalon => ["Falcon's Talon", "Şahin Pençesi"],
        Boon::HeavyHand => ["Heavy Hand", "Ağır El"],
        Boon::BloodPact => ["Blood Pact", "Kan Ahdi"],
        Boon::WindbornPact => ["Windborn Pact", "Yel Ahdi"],
        Boon::Tailwind => ["Tailwind", "Arka Rüzgâr"],
        Boon::DeepRoots => ["Deep Roots", "Derin Kökler"],
        Boon::EmberHoard => ["Ember Hoard", "Köz Hazinesi"],
        Boon::KinshipOfWyrms => ["Kinship of Wyrms", "Ejder Kardeşliği"],
        Boon::ScorchingBreath => ["Scorching Breath", "Kavurucu Nefes"],
        Boon::UmaysGrace => ["Umay's Grace", "Umay'ın Lütfu"],
        Boon::Dawnblade => ["Dawnblade", "Şafak Kılıcı"],
        Boon::Skypiercer => ["Skypiercer", "Gökdelen"],
        Boon::InfernoMaw => ["Inferno Maw", "Cehennem Ağzı"],
        Boon::StormVolley => ["Storm Volley", "Fırtına Yağmuru"],
        Boon::SunWheel => ["Sun Wheel", "Güneş Çarkı"],
        Boon::Earthshaker => ["Earthshaker", "Yer Sarsan"],
        Boon::ShadowRend => ["Shadow Rend", "Gölge Yarığı"],
        Boon::ElderBond => ["Elder Bond", "Kadim Bağ"],
        Boon::Thunderhead => ["Thunderhead", "Kara Bulut"],
        Boon::FrostNova => ["Frost Nova", "Ayaz Halkası"],
    }
}

fn boon_description(boon: Boon) -> [&'static str; 2] {
    match boon {
        Boon::WhettedEdge => ["+25% attack damage", "+%25 saldırı hasarı"],
        Boon::WardensVigor => ["+25 max health, and heal it", "+25 azami can ve o kadar iyileşme"],
        Boon::Fleetfoot => ["+12% movement speed", "+%12 hareket hızı"],
        Boon::KeenEye => ["+10% critical chance", "+%10 kritik vuruş şansı"],
        Boon::EmberHeart => ["+40% dragon bolt damage", "+%40 ejder ateşi hasarı"],
        Boon::Wingbeat => ["Your special move recharges 25% faster", "Özel hamlen %25 daha hızlı dolar"],
        Boon::Lodestone => ["+50% ember pickup range", "+%50 köz toplama menzili"],
        Boon::Scalemail => ["+2 armor", "+2 zırh"],
        Boon::SweepingArc => ["+20% attack reach and area", "+%20 saldırı menzili ve alanı"],
        Boon::Kindling => ["Regenerate 1 health per second", "Saniyede 1 can yenilenir"],
        Boon::Fervor => ["Attack 15% faster", "%15 daha hızlı saldır"],
        Boon::Stokedflame => ["Your dragon attacks 20% faster", "Ejderin %20 daha hızlı saldırır"],
        Boon::EmberWake => [
            "Your special move sets the ground alight: a trail if it moves you, a ring if you stand",
            "Özel hamlen yeri tutuşturur: seni taşırsa ardında iz, yerinde kalırsan çevrende halka",
        ],
        Boon::Thornhide => ["Monsters that touch you take 8 damage", "Sana dokunan canavarlar 8 hasar alır"],
        Boon::SanguineEdge => ["Critical hits heal you for 2", "Kritik vuruşlar 2 can iyileştirir"],
        Boon::CrescentWave => [
            "Every third attack hurls a crescent of light that cuts through foes",
            "Her üçüncü saldırın, düşmanları biçen bir ışık hilali fırlatır",
        ],
        Boon::TwinFlame => {
            ["Your dragon's bolts pierce one more foe", "Ejderinin ateşi bir düşmanı daha deler"]
        }
        Boon::LastStand => [
            "Below 35% health: +50% attack damage and +15% speed",
            "Can %35'in altındayken: +%50 saldırı hasarı ve +%15 hız",
        ],
        Boon::MoltenHeart => [
            "+60% attack damage and +30% dragon bolt damage",
            "+%60 saldırı hasarı ve +%30 ejder ateşi hasarı",
        ],
        Boon::PhoenixFeather => [
            "Once, a fatal blow instead rekindles you at half health in a burst of flame",
            "Bir kez, ölümcül darbe seni öldürmek yerine bir alev patlamasıyla yarı canla diriltir",
        ],
        Boon::EmberTithe => ["Embers grant 25% more experience", "Közler %25 daha fazla deneyim verir"],
        Boon::Wildfire => [
            "Slain monsters have a 20% chance to burst into fire bolts",
            "Ölen canavarlar %20 ihtimalle ateş toplarına dönüşüp patlar",
        ],
        Boon::Hearthkeeper => {
            ["Hearts drop more often and heal 10 more", "Kalpler daha sık düşer ve 10 can fazla iyileştirir"]
        }
        // Run variety: new kut.
        Boon::ErliksThirst => [
            "Your blows heal you for 3% of the damage they deal",
            "Vuruşların verdikleri hasarın %3'ü kadar seni iyileştirir",
        ],
        Boon::MercyStroke => [
            "Lesser monsters your blows leave under 8% health fall at once",
            "Vuruşlarının %8 canın altında bıraktığı sıradan canavarlar anında düşer",
        ],
        Boon::Smoulder => [
            "Your blows set monsters smouldering: 4 damage a second for 3 seconds",
            "Vuruşların canavarları tutuşturur: 3 saniye boyunca saniyede 4 hasar",
        ],
        Boon::Rimebite => [
            "Your blows chill monsters, slowing them 20% for a moment",
            "Vuruşların canavarları üşütür, bir anlığına %20 yavaşlatır",
        ],
        Boon::EmberHalo => [
            "Two embers circle you, burning what they touch for 5",
            "Çevrende iki köz döner, dokunduğunu 5 hasarla yakar",
        ],
        Boon::TengrisWrath => [
            "A falling star strikes where your special move ends, for 25 damage",
            "Özel hamlenin bittiği yere bir yıldız düşer, 25 hasar verir",
        ],
        Boon::AsenasFury => [
            "Each kill hastens your attacks by 8% for 3 seconds, up to 5 kills",
            "Her öldürme 3 saniyeliğine saldırılarını %8 hızlandırır, en çok 5 öldürme",
        ],
        Boon::Dragonbane => ["+25% damage to bosses", "Bosslara +%25 hasar"],
        Boon::EmberWard => [
            "A ward of embers turns aside one blow, rekindling after 12 seconds",
            "Bir köz siperi bir darbeyi savuşturur, 12 saniye sonra yeniden yanar",
        ],
        Boon::Stormcall => [
            "+5% critical chance, and critical hits arc to a nearby monster for 60% of their damage",
            "+%5 kritik vuruş şansı ve kritik vuruşlar hasarlarının %60'ıyla yakındaki bir canavara sıçrar",
        ],
        Boon::SecondWind => ["Each level you gain heals you for 20", "Kazandığın her seviye 20 can yeniler"],
        Boon::RamsHorn => {
            ["Your blows throw monsters 50% harder", "Vuruşların canavarları %50 daha sert savurur"]
        }
        Boon::FalconsTalon => ["Critical hits strike 25% harder", "Kritik vuruşlar %25 daha sert iner"],
        Boon::HeavyHand => [
            "+40% attack damage, but you attack 15% slower",
            "+%40 saldırı hasarı, ama %15 daha yavaş saldırırsın",
        ],
        Boon::BloodPact => [
            "Attack 25% faster, and your blows heal you for 5% of their damage",
            "%25 daha hızlı saldır, vuruşların hasarlarının %5'i kadar seni iyileştirir",
        ],
        Boon::WindbornPact => [
            "+20% movement speed, and your special move recharges 30% faster",
            "+%20 hareket hızı ve özel hamlen %30 daha hızlı dolar",
        ],
        Boon::Tailwind => [
            "+6% movement speed, and your special move recharges 10% faster",
            "+%6 hareket hızı ve özel hamlen %10 daha hızlı dolar",
        ],
        Boon::DeepRoots => [
            "+15 max health, and regenerate 0.4 health per second",
            "+15 azami can ve saniyede 0,4 can yenilenir",
        ],
        Boon::EmberHoard => [
            "Embers grant 15% more experience, +25% ember pickup range",
            "Közler %15 daha fazla deneyim verir, +%25 köz toplama menzili",
        ],
        Boon::KinshipOfWyrms => [
            "+50% dragon bolt damage, your dragon attacks 15% faster and its bolts pierce one more foe",
            "+%50 ejder ateşi hasarı, ejderin %15 daha hızlı saldırır ve ateşi bir düşmanı daha deler",
        ],
        Boon::ScorchingBreath => [
            "+20% dragon bolt damage, and slain monsters have a 10% chance to burst into fire bolts",
            "+%20 ejder ateşi hasarı ve ölen canavarlar %10 ihtimalle ateş toplarına dönüşüp patlar",
        ],
        Boon::UmaysGrace => [
            "+40 max health, regenerate 1.5 health per second, and hearts heal 10 more",
            "+40 azami can, saniyede 1,5 can yenilenir ve kalpler 10 can fazla iyileştirir",
        ],
        Boon::Dawnblade => {
            ["Your sweep evolves: +40% damage, +25% reach", "Savuruşun evrilir: +%40 hasar, +%25 menzil"]
        }
        Boon::Skypiercer => [
            "Your thrust evolves: +15% crit chance, crits hit 50% harder, +30% reach",
            "Saplaman evrilir: +%15 kritik şansı, kritikler %50 daha sert, +%30 menzil",
        ],
        Boon::InfernoMaw => [
            "Your cone evolves: +30% damage, +20% reach, burns hotter",
            "Alevin evrilir: +%30 hasar, +%20 menzil, daha kızgın yakar",
        ],
        Boon::StormVolley => [
            "Your shots evolve: 30% faster attacks, +20% damage",
            "Atışların evrilir: %30 daha hızlı saldırı, +%20 hasar",
        ],
        Boon::SunWheel => [
            "Your orbit evolves: +35% damage, +20% reach, a brighter halo",
            "Yörüngen evrilir: +%35 hasar, +%20 menzil, daha parlak hale",
        ],
        Boon::Earthshaker => [
            "Your impacts evolve: +45% damage, +50% knockback",
            "Darbelerin evrilir: +%45 hasar, +%50 savurma",
        ],
        Boon::ShadowRend => [
            "Your dash-cut evolves: 30% shorter dash wait, +30% damage, a burning trail",
            "Atılma vuruşun evrilir: atılman %30 daha hızlı dolar, +%30 hasar, yanan iz",
        ],
        Boon::ElderBond => [
            "Your dragon evolves: +50% damage, 25% faster breath, pierces one more",
            "Ejderin evrilir: +%50 hasar, %25 daha hızlı nefes, bir fazla deler",
        ],
        Boon::Thunderhead => [
            "Every 2.4 seconds lightning strikes a monster near you for 16 damage",
            "Her 2,4 saniyede yakınındaki bir canavara yıldırım düşer: 16 hasar",
        ],
        Boon::FrostNova => [
            "Every 5 seconds a ring of frost bursts from you: 10 damage, and it slows monsters 35%",
            "Her 5 saniyede senden bir ayaz halkası yayılır: 10 hasar ve canavarları %35 yavaşlatır",
        ],
    }
}

fn achievement_name(id: Feat) -> [&'static str; 2] {
    match id {
        Feat::FirstSteps => ["First Steps", "İlk Adımlar"],
        Feat::Seasoned => ["Seasoned", "Pişkin"],
        Feat::FirstVictory => ["First Victory", "İlk Zafer"],
        Feat::Champion => ["Champion of the Flame", "Alevin Şampiyonu"],
        Feat::MonsterBane => ["Monster Bane", "Canavar Belası"],
        Feat::LegionBreaker => ["Legion Breaker", "Ordu Kıran"],
        Feat::Dragonslayer => ["Dragonslayer", "Ejder Avcısı"],
        Feat::Hearthbound => ["Hearthbound", "Ocak Başında"],
        Feat::RisingFlame => ["Rising Flame", "Yükselen Alev"],
        Feat::Blazing => ["Blazing", "Harlı"],
        Feat::Cleaver => ["Cleaver", "Biçici"],
        Feat::KutCollector => ["Blessed", "Kutlu"],
        Feat::CursedBargain => ["Cursed Bargain", "Lanetli Pazarlık"],
        Feat::SwiftHunter => ["Swift Hunter", "Çevik Avcı"],
        Feat::Untouchable => ["Untouchable", "Dokunulmaz"],
        Feat::SwiftVictory => ["Swift Victory", "Hızlı Zafer"],
        Feat::Taskmaster => ["Taskmaster", "Görev Ustası"],
        Feat::FrostWalker => ["Frost Walker", "Ayaz Yolcusu"],
        Feat::FullArmory => ["Full Armory", "Tam Cephanelik"],
        Feat::Fellowship => ["Fellowship", "Yoldaşlık"],
        Feat::ForgeMaster => ["Forge Master", "Ocak Ustası"],
        Feat::RealmWalker => ["Realm Walker", "Diyar Gezgini"],
        Feat::SandWalker => ["Sand Walker", "Kum Yolcusu"],
        Feat::ReedWalker => ["Reed Walker", "Saz Yolcusu"],
        Feat::AshWalker => ["Ash Walker", "Kül Yolcusu"],
        Feat::FiveRealms => ["Khan of Five Realms", "Beş Diyarın Hanı"],
        Feat::FirstSpoils => ["First Spoils", "İlk Ganimet"],
        Feat::Heirloom => ["Heirloom", "Ata Yadigârı"],
        Feat::FullyGirded => ["Fully Girded", "Tam Kuşanmış"],
        Feat::KurganHoard => ["Kurgan Hoard", "Kurgan Hazinesi"],
        Feat::DailyDevotee => ["Daily Devotee", "Her Gün Ocakta"],
        Feat::EmberVigil => ["Ember Vigil", "Köz Nöbeti"],
    }
}

/// `{0}` is the number, minutes or realm the achievement's condition names.
fn achievement_blurb(id: Feat) -> [&'static str; 2] {
    match id {
        Feat::FirstSteps => ["Finish a run", "Bir turu bitir"],
        Feat::Seasoned => ["Play {0} runs", "{0} tur oyna"],
        Feat::FirstVictory => ["Win a run", "Bir turu kazan"],
        Feat::Champion => ["Win {0} runs", "{0} tur kazan"],
        Feat::MonsterBane | Feat::LegionBreaker => ["Slay {0} monsters", "{0} canavar öldür"],
        Feat::Dragonslayer => ["Slay {0} bosses", "{0} boss öldür"],
        Feat::Hearthbound => ["Fight for {0} minutes in all", "Toplam {0} dakika savaş"],
        Feat::RisingFlame | Feat::Blazing => ["Reach level {0} in a run", "Bir turda {0}. seviyeye ulaş"],
        Feat::Cleaver => ["Slay {0} monsters in one run", "Tek turda {0} canavar öldür"],
        Feat::KutCollector => ["Hold {0} different kuts in one run", "Tek turda {0} farklı kut taşı"],
        Feat::CursedBargain => ["Take a cursed kut", "Lanetli bir kut al"],
        Feat::SwiftHunter => ["Slay a boss in the first {0} minutes", "İlk {0} dakikada bir boss öldür"],
        Feat::Untouchable => [
            "Win a run without a scratch after minute {0}",
            "{0}. dakikadan sonra hiç yara almadan bir tur kazan",
        ],
        Feat::SwiftVictory => ["Win a run within {0} minutes", "Bir turu {0} dakikada kazan"],
        Feat::Taskmaster => ["Complete every objective of a run", "Bir turun bütün görevlerini tamamla"],
        Feat::FrostWalker | Feat::SandWalker | Feat::ReedWalker | Feat::AshWalker => {
            ["Win a run in {0}", "{0} diyarında bir tur kazan"]
        }
        Feat::FullArmory => ["Own every weapon of one hero", "Bir kahramanın bütün silahlarına sahip ol"],
        Feat::Fellowship => ["Own {0} heroes", "{0} kahramana sahip ol"],
        Feat::ForgeMaster => ["Own {0} Forge nodes in one build", "Bir dizilimde {0} Ocak düğümü edin"],
        Feat::RealmWalker | Feat::FiveRealms => {
            ["Win a run in each of {0} realms", "{0} diyarın her birinde bir tur kazan"]
        }
        Feat::FirstSpoils => ["Find your first item of gear", "İlk eşyanı bul"],
        Feat::Heirloom => ["Find a {0} item of gear", "{0} bir eşya bul"],
        Feat::FullyGirded => ["Wear an item in all {0} slots", "{0} yuvanın hepsinde bir eşya kuşan"],
        Feat::KurganHoard => ["Own every item of one slot", "Bir yuvanın bütün eşyalarına sahip ol"],
        Feat::DailyDevotee | Feat::EmberVigil => {
            ["Do a daily mission {0} days in a row", "{0} gün üst üste günlük görev yap"]
        }
    }
}

/// A run objective's titles: `[English, Turkish]` for title `title` of
/// `kind` (past its last title, the last). Turkic touches follow
/// `docs/naming.md`: the kurgan (burial mound), the tamga (clan seal), the
/// ocak (hearth), the kam (shaman), balbal stones, the yurt, Bozkurt (the
/// grey wolf), kut (heaven's blessing), the tug (horse-tail standard), the
/// ulak (the khan's courier), the akın (raid) and the göçer (nomad).
fn objective_title(kind: objective::ObjectiveKind, title: u8) -> [&'static str; 2] {
    use objective::ObjectiveKind::*;
    match (kind, title) {
        (Relic, 0) => ["Recover the relic", "Kadim emaneti bul"],
        (Relic, 1) => ["Unearth the kurgan's ember", "Kurgandaki közü çıkar"],
        (Relic, 2) => ["Find the lost tamga", "Kayıp tamgayı bul"],
        (Relic, _) => ["Claim the ancestors' gift", "Ataların armağanını al"],
        (Elite, 0) => ["Slay the elite: {0}", "Seçkin düşmanı yen: {0}"],
        (Elite, 1) => ["Champion of the horde: {0}", "Sürünün başı: {0}"],
        (Elite, _) => ["A worthy foe: {0}", "Denk bir hasım: {0}"],
        (Hunter, 0) => ["Hunt {0}: {1}/{2}", "{0} avla: {1}/{2}"],
        (Hunter, 1) => ["Great hunt: {0} {1}/{2}", "Sürek avı: {0} {1}/{2}"],
        (Hunter, _) => ["Bounty of the steppe: {0} {1}/{2}", "Bozkır avı: {0} {1}/{2}"],
        (Shrine, 0) => ["Kindle the ember shrine: {0}/{1} s", "Köz sunağını yak: {0}/{1} sn"],
        (Shrine, 1) => ["Keep the ocak burning: {0}/{1} s", "Ocağı tüttür: {0}/{1} sn"],
        (Shrine, _) => ["Hold the kam's circle: {0}/{1} s", "Kam çemberinde dur: {0}/{1} sn"],
        (Beacons, 0) => ["Light the beacons: {0}/{1}", "İşaret ateşlerini yak: {0}/{1}"],
        (Beacons, 1) => ["Wake the watchfires: {0}/{1}", "Gözcü ateşlerini uyandır: {0}/{1}"],
        (Beacons, _) => ["Kindle the balbal fires: {0}/{1}", "Balbal ateşlerini yak: {0}/{1}"],
        (Homecoming, 0) => ["Bring the ember home: {0}", "Közü yurda getir: {0}"],
        (Homecoming, 1) => ["The hearth's ember: {0}", "Ocağın közü: {0}"],
        (Homecoming, _) => ["Back to the yurt: {0}", "Yurda dönüş: {0}"],
        (Untouched, 0) => ["Stay unhurt: {0}/{1} s", "Yara almadan dayan: {0}/{1} sn"],
        (Untouched, 1) => ["Dance with the wind: {0}/{1} s", "Rüzgârla dans: {0}/{1} sn"],
        (Untouched, _) => ["Not a scratch: {0}/{1} s", "Tek çizik yok: {0}/{1} sn"],
        (Frenzy, 0) => ["Frenzy: {0}/{1} slain, {2} s apart", "Öfke nöbeti: {0}/{1} leş, {2} sn arayla"],
        (Frenzy, 1) => ["Blood rush: {0}/{1} slain, {2} s apart", "Kan coşkusu: {0}/{1} leş, {2} sn arayla"],
        (Frenzy, _) => {
            ["Bozkurt's fury: {0}/{1} slain, {2} s apart", "Bozkurt öfkesi: {0}/{1} leş, {2} sn arayla"]
        }
        (Keen, 0) => ["Land critical hits: {0}/{1}", "Kritik vuruş indir: {0}/{1}"],
        (Keen, 1) => ["Keen strikes: {0}/{1}", "Keskin darbeler: {0}/{1}"],
        (Keen, _) => ["Eagle's eye: {0}/{1} crits", "Kartal gözü: {0}/{1} kritik"],
        (Reckoning, 0) => ["Slay a boss within {0} min", "{0} dakika içinde bir boss yen"],
        (Reckoning, 1) => ["The boss's reckoning: {0} min", "Bossun hesabı: {0} dakika"],
        (Reckoning, _) => ["Kam's omen: a boss falls within {0} min", "Kamın kehaneti: {0} dakikada boss"],
        (Embers, 0) => ["Gather embers: {0}/{1}", "Köz topla: {0}/{1}"],
        (Embers, 1) => ["Feed the hearth: {0}/{1} embers", "Ocağı besle: {0}/{1} köz"],
        (Embers, _) => ["Kut of the flame: {0}/{1} embers", "Alevin kutu: {0}/{1} köz"],
        (Ascent, 0) => ["Reach level {0} within {1} min", "{1} dakika içinde {0}. seviyeye ulaş"],
        (Ascent, 1) => {
            ["Rise of the Alazar: level {0} in {1} min", "Alazar yükselişi: {1} dakikada {0}. seviye"]
        }
        (Ascent, _) => ["Swift ascent: level {0} in {1} min", "Hızlı yükseliş: {1} dakikada {0}. seviye"],
        (Cull, 0) => ["Slay in the marked ring: {0}/{1}", "İşaretli halkada öldür: {0}/{1}"],
        (Cull, 1) => ["Hold the kurgan: {0}/{1} slain there", "Kurganı tut: orada {0}/{1} leş"],
        (Cull, _) => ["Guard the tug banner: {0}/{1} slain", "Tuğu koru: başında {0}/{1} leş"],
        (Sprint, 0) => ["Reach the far stone within {0} min", "{0} dakika içinde uzak taşa ulaş"],
        (Sprint, 1) => ["Run to the balbal: {0} min", "Balbala koş: {0} dakika"],
        (Sprint, _) => ["The khan's courier: {0} min", "Hanın ulağı: {0} dakika"],
        (Purge, 0) => ["Purge {0}: {1}/{2} within {3} min", "{3} dakikada {0} temizle: {1}/{2}"],
        (Purge, 1) => ["Thin the horde: {0} {1}/{2}, {3} min", "Sürüyü seyrelt: {0} {1}/{2}, {3} dk"],
        (Purge, _) => ["Steppe raid: {0} {1}/{2}, {3} min", "Akın: {0} {1}/{2}, {3} dk"],
        (Wander, 0) => ["Roam the land: {0}/{1} steps", "Diyarı dolaş: {0}/{1} adım"],
        (Wander, 1) => ["Nomad's road: {0}/{1} steps", "Göçer yolu: {0}/{1} adım"],
        (Wander, _) => ["The caravan road: {0}/{1} steps", "Kervan yolu: {0}/{1} adım"],
        (Shards, 0) => ["Gather the mirror's shards: {0}/{1}", "Ayna kırıklarını topla: {0}/{1}"],
        (Shards, 1) => ["The broken bronze mirror: {0}/{1}", "Kırık tunç ayna: {0}/{1}"],
        (Shards, _) => ["Mend the kam's mirror: {0}/{1}", "Kamın aynasını onar: {0}/{1}"],
        (Captive, 0) => ["Free the caged eagle: {0}/{1} s unhurt", "Kartalı kurtar: yara almadan {0}/{1} sn"],
        (Captive, 1) => ["Break the eagle's lock: {0}/{1} s unhurt", "Kilidi kır: yara almadan {0}/{1} sn"],
        (Captive, _) => ["Wings behind bars: {0}/{1} s unhurt", "Tutsak kanatlar: yara almadan {0}/{1} sn"],
        (Cache, 0) => ["Slay the hoard's guards: {0}/{1}", "Hazinenin bekçilerini yen: {0}/{1}"],
        (Cache, 1) => ["Open the sealed chest: {0}/{1} slain", "Mühürlü sandığı aç: {0}/{1} leş"],
        (Cache, _) => ["The raiders' hoard: {0}/{1} slain", "Akıncı hazinesi: {0}/{1} leş"],
        (Wisp, 0) => ["Follow the marsh light: {0}/{1}", "Bataklık ışığını izle: {0}/{1}"],
        (Wisp, 1) => ["Chase the will-o'-wisp: {0}/{1}", "Gezgin alevin peşine düş: {0}/{1}"],
        (Wisp, _) => ["The drowned lantern: {0}/{1}", "Boğulanların feneri: {0}/{1}"],
    }
}
