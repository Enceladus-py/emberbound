//! The words of the newcomers' guide (`crate::guide`): the opening story,
//! what each of the camp's people says of themselves, and the guide's pages.
//!
//! The story is the one Tamrin was told as a child (`scrolls/kulzar.rs`), so
//! it says "they say" of Kulhan: the scrolls tell the rest.

use crate::guide::Topic;
use crate::hub::NpcId;

/// Spoken by `crate::guide::STORY`'s speakers.
pub(super) fn story_text(line: u8) -> [&'static str; 2] {
    match line {
        0 => [
            "Sit, Tamrin. This fire once warmed five lands. Five dragons carried its embers home.",
            "Otur Tamrin. Bu ateş bir zamanlar beş diyarı ısıtırdı. Közlerini yurtlarına beş ejder taşıdı.",
        ],
        1 => [
            "Then Kulhan, the dragon of smoke, swallowed the flame. Or so the songs say.",
            "Sonra duman ejderi Kulhan alevi yuttu. Türküler öyle der.",
        ],
        2 => [
            "Our hall burned that night. One child was carried out of the smoke, hugging a hatchling.",
            "O gece ocağımız yandı. Dumanların içinden bir çocuk çıkarıldı, kucağında yavru bir ejderle.",
        ],
        3 => [
            "That was me. And Kivo has never left my side.",
            "O çocuk bendim. Kivo da yanımdan hiç ayrılmadı.",
        ],
        4 => ["Prrrp!", "Mırrr!"],
        5 => [
            "Without their embers, the lands forgot us. Every foe out there holds a lost spark.",
            "Közleri gidince diyarlar bizi unuttu. Dışarıdaki her düşman yitik bir kıvılcım taşıyor.",
        ],
        6 => [
            "Then we beat them, set the sparks free, and bring all five lands home.",
            "Öyleyse onları yener, kıvılcımları kurtarır, beş diyarı yuvasına kavuştururuz.",
        ],
        _ => [
            "Spoken like the last of the Alazar. The gate is behind the fire. Whoever has a ! can help you.",
            "İşte Alazar'ın sonuncusu! Kapı ateşin ardında. Başında ! olan herkes sana yardım eder.",
        ],
    }
}

/// Who they are and what they do for the hero.
pub(super) fn introduction(npc: NpcId) -> [&'static str; 2] {
    match npc {
        NpcId::RealmGate => [
            "The way out to the realms. Pick your hero, weapon, dragon and realm, then set out. Win or lose, you come back here, and the ¤ and gear you found stay yours.",
            "Diyarlara buradan çıkılır. Kahramanını, silahını, ejderini ve diyarını seç, yola koyul. Yensen de yenilsen de buraya dönersin, bulduğun ¤ ve ekipman sende kalır.",
        ],
        NpcId::Storyteller => [
            "I keep the history of Alaz, or what the wind left of it. Foes sometimes drop a torn page. Every one you find can be read here, and they do not all agree with the songs.",
            "Alaz'ın geçmişini ben saklarım, yelin bıraktığı kadarını. Düşmanlardan bazen yırtık bir sayfa düşer. Bulduklarını burada okursun. Hepsi türkülerin dediğini demez.",
        ],
        NpcId::DragonKeeper => [
            "I look after the dragons. Yours fights beside you and grows with you, but it cannot win alone: strike the foe it marks. Here you choose who flies with you, and meet new ones.",
            "Ejderlere ben bakarım. Seninki yanında savaşır, seninle büyür, ama tek başına kazanamaz: işaretlediği düşmana sen de vur. Yanında kimin uçacağını burada seçer, yenileriyle tanışırsın.",
        ],
        NpcId::Smith => [
            "Bring me ¤ and I turn it into strength that lasts. Each point opens a node on the Forge's tree: Blade for harder blows, Hearth for a longer life, Ember for your dragon.",
            "¤ getir, kalıcı güce çevireyim. Her puan Ocak ağacında bir düğüm açar: Kılıç daha sert vurmak, Yürek daha uzun yaşamak, Köz de ejderin için.",
        ],
        NpcId::Quartermaster => [
            "Rings, amulets, boots and bracers: what you find in the realms ends up on my table. Wear one of each before you set out, and sell me the spares.",
            "Yüzük, tılsım, çizme, bileklik: diyarlarda bulduğun her şey masama gelir. Yola çıkmadan her birinden birer tane kuşan, fazlasını bana sat.",
        ],
        NpcId::Alchemist => [
            "I brew potions for ¤. Put up to three in your belt before a run. There is nothing to press out there: each does its work by itself, once, and is gone.",
            "¤ karşılığı iksir kaynatırım. Yola çıkmadan kuşağına en çok üç tane koy. Orada bir şeye basman gerekmez: her biri işini kendi görür, bir kez, sonra biter.",
        ],
        NpcId::SparkBowl => [
            "Look in and you are your dragon, over the ember vale. Embers turn into ¤, more for flights in a row, and a good flight wins hearts for a stronger breath. It fills again every four hours.",
            "Çanağa bak, köz vadisinde ejderin sen ol. Közler ¤ olur, üst üste uçuşlarda daha çok. İyi uçuş, nefesini güçlendiren kalpler kazandırır. Vadi dört saatte bir yeniden dolar.",
        ],
        NpcId::Chronicler => [
            "I write down what you do: your best runs, all you have slain, and your achievements. Some of those pay ¤, so look in now and then.",
            "Yaptıklarını ben yazarım: en iyi turların, yendiklerin, başarımların. Kimi başarım ¤ da verir, arada bir uğra.",
        ],
        NpcId::Undercity => [
            "Steps lead down to a quiet hall. Every foe you have beaten stands there in stone, with a few words on who they were before they forgot.",
            "Basamaklar sessiz bir salona iner. Yendiğin her düşman orada taştan durur, yanında da unutmadan önce kim olduğuna dair birkaç söz.",
        ],
        NpcId::NoticeBoard => [
            "Three missions a day, only about what you have opened. Play as you like: every run counts. They pay Dragon Scales, and more for a week in a row.",
            "Her gün üç görev, yalnızca açtıkların üzerine. Dilediğin gibi oyna: her tur sayılır. Ejder Pulu kazandırırlar, bir hafta üst üste yaparsan fazlasını.",
        ],
        NpcId::Tailor => [
            "Skins and dyes for every hero, paid for in Dragon Scales. They change how you look and never how hard you hit. Vanity, friend, is its own reward.",
            "Her kahramana kıyafet ve boya, ödemesi Ejder Pulu. Görünüşünü değiştirir, gücünü değil. Şık olmak, dostum, kendi ödülüdür.",
        ],
    }
}

pub(super) fn topic_title(topic: Topic) -> [&'static str; 2] {
    match topic {
        Topic::Fight => ["Fighting", "Dövüş"],
        Topic::Kut => ["Kut", "Kut"],
        Topic::Dragon => ["Your dragon", "Ejderin"],
        Topic::Bosses => ["Bosses", "Bosslar"],
        Topic::Camp => ["The camp", "Kamp"],
        Topic::Lairs => ["Lairs", "İnler"],
        Topic::Finds => ["Finds", "Ganimet"],
        Topic::Wilds => ["The wilds", "Yaban"],
        Topic::Realms => ["Realms", "Diyarlar"],
    }
}

pub(super) fn topic_text(topic: Topic) -> [&'static str; 2] {
    match topic {
        Topic::Fight => [
            "Hold attack to strike the nearest foe, and use your special move to get out of trouble. Turn a blow aside with it at the last moment and your next strike lands harder. The slain drop embers: gather them to level up. Hearts heal you. Throw foes into trees, rocks or each other to daze them.",
            "En yakın düşmana vurmak için saldırıyı basılı tut, sıkışınca özel hamleni kullan. Bir vuruşu son anda onunla savuşturursan sonraki darben daha sert iner. Yenilenler köz düşürür: toplayıp seviye atla. Kalpler iyileştirir. Düşmanları ağaca, kayaya ya da birbirine savurup sersemlet.",
        ],
        Topic::Kut => [
            "Kut is the blessing of the sky. The first levels each offer you a choice of kut. Later ones offer it less often, but a kut picked then counts three times. Some belong together and wake a synergy, so look for what fits what you hold. Kut last for one run only.",
            "Kut, göğün bağışıdır. İlk seviyelerin her biri sana seçmen için kut sunar. Sonrakiler daha seyrek sunar, ama o zaman seçtiğin kut üç kat sayılır. Kimileri birbirini tamamlayıp bir uyum uyandırır, elindekine uyanı ara. Kut yalnızca o tur sürer.",
        ],
        Topic::Dragon => [
            "Your dragon breathes at foes by itself and grows twice as you level up. Its breath marks a foe with a golden ring: strike that one yourself and both blows burst together. Run one way for a moment and a grown dragon carries you. It is a partner, not a bodyguard. Bosses shrug off much of a breath that fights alone.",
            "Ejderin düşmanlara kendiliğinden üfler, sen seviye atladıkça iki kez büyür. Nefesi bir düşmanı parlak halkayla işaretler: ona kendin vur, iki darbe birlikte patlasın. Bir süre aynı yöne koşarsan büyümüş ejderin seni taşır. O bir yoldaş, koruma değil. Tek başına savaşan bir nefes bosslara pek işlemez.",
        ],
        Topic::Bosses => [
            "Slaying foes fills the bar at the top. When it is full, a boss comes. Watch for the mark on the ground before each attack and step off it. Bosses are tougher the later they come, and tougher still when you have grown very strong. When the realm's last one falls, the realm is cleared.",
            "Düşman yendikçe üstteki çubuk dolar. Dolunca boss gelir. Her saldırıdan önce yerde beliren işarete bak, üstünden çekil. Bosslar ne kadar geç gelirse o kadar dayanıklıdır, sen çok güçlendiysen daha da çetin olurlar. Diyarın son bossu düşünce diyar temizlenir.",
        ],
        Topic::Camp => [
            "The fire is the middle of the camp. Signposts lead to the dragon meadow, the bazaar and the old stones, and a torch-lit path to the cliff under the stars. People arrive as you play. A ! means someone has something new to tell you. Talk once to hear them, and again to see what they offer.",
            "Kampın ortası ateştir. Tabelalar ejder otlağına, pazar yerine ve eski taşlara, meşaleli yol da yıldızların altındaki uçuruma çıkar. Sen oynadıkça yeni insanlar gelir. ! işareti, birinin sana yeni bir diyeceği var demektir. Dinlemek için bir kez, sunduğunu görmek için bir kez daha konuş.",
        ],
        Topic::Lairs => [
            "Two lairs stand open between bosses, and you may win only one. Each asks for something: hold its ground, beat a giant, or catch a meal that runs. Win, and your dragon eats and takes on that foe's power for the run. It holds two powers at once, and some pairs mix into something new.",
            "Bosslar arasında iki in açık durur, yalnızca birini kazanabilirsin. Her biri bir şey ister: yerini koru, bir devi yen ya da kaçan avı yakala. Kazanırsan ejderin doyar ve o tur boyunca o düşmanın gücünü alır. Aynı anda iki güç taşır, kimi ikili yeni bir şeye dönüşür.",
        ],
        Topic::Finds => [
            "Your objectives are on the map: do them for ¤, and to open the next realm. Bosses leave chests with rare kut. Gear you pick up is yours to keep. Torn pages go to the Storyteller. If a goblin with a pack walks up, it means no harm: stand beside it to buy its ware with ¤ from this run.",
            "Görevlerin haritada: ¤ kazanmak ve sonraki diyarı açmak için yap. Bosslar nadir kut dolu sandık bırakır. Topladığın ekipman sende kalır. Yırtık sayfalar Ozan'a gider. Sırtında yükle bir goblin yaklaşırsa kötü niyeti yoktur: malını o turun ¤ parasıyla almak için yanında dur.",
        ],
        Topic::Wilds => [
            "The land has moods. Storms strike friend and foe alike, and when the ground trembles a wild herd is coming: get off its track and let the horses do the work. A white birch offers two bargains, each a gift with a price. A carved stone marks where you last fell: beat the shade that rises there to win back a kut.",
            "Yabanın huyu değişir. Fırtına dosta da düşmana da vurur. Yer titrerse yılkı geliyordur: yolundan çekil, işi atlara bırak. Ak kayın iki pazarlık sunar, her biri bedelli bir armağan. Yontulu taş son düştüğün yeri gösterir: orada kalkan gölgeyi yen, bir kutunu geri kazan.",
        ],
        Topic::Realms => [
            "Five realms, each with its own foes, bosses and weather. Complete objectives in one to open the next. A realm you have cleared can be played again as an Ember Trial: harder foes, more ¤, and one more trial after each win. If you stay after a clear, bosses from every realm come through the broken gate.",
            "Beş diyar var, her birinin düşmanı, bossu, havası ayrı. Birinde görev yaptıkça sonraki açılır. Temizlediğin diyarı Köz Sınavı olarak yeniden oynayabilirsin: daha çetin düşman, daha çok ¤, her zaferde bir sınav daha. Temizledikten sonra kalırsan kırık kapıdan her diyarın bossları gelir.",
        ],
    }
}
