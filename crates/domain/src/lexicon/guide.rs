//! The words of the newcomers' guide (`crate::guide`): the opening story,
//! what each of the camp's people says of themselves, and the guide's pages.
//!
//! The story is the one Tamrin was told as a child (`scrolls/kulzar.rs`), so
//! it says "they say" of Kulhan: the scrolls tell the rest.

use crate::guide::Topic;
use crate::hub::NpcId;

pub(super) fn story_title(page: u8) -> [&'static str; 2] {
    match page {
        0 => ["The first flame", "İlk alev"],
        1 => ["The night it was taken", "Alındığı gece"],
        2 => ["The lands forgot", "Diyarlar unuttu"],
        3 => ["You and Kivo", "Sen ve Kivo"],
        4 => ["Why we fight", "Neden savaşıyoruz"],
        _ => ["The last hearth", "Son ocak"],
    }
}

pub(super) fn story_text(page: u8) -> [&'static str; 2] {
    match page {
        0 => [
            "On a bare hill there once burned a flame that needed no wood. People called it Alaz. Five dragons each carried one ember of it home, and round those embers five lands came to life.",
            "Bir zamanlar çıplak bir tepede odunsuz yanan bir alev vardı. Ona Alaz dediler. Beş ejder ondan birer köz alıp yurduna götürdü, o közlerin çevresinde beş diyar yeşerdi.",
        ],
        1 => [
            "Then the embers were taken. They say Kulhan, the dragon of smoke, swallowed the whole fire. His green mountain burned, and with it the hall of the Alazar, who had kept the flame.",
            "Sonra közler alındı. Derler ki duman ejderi Kulhan bütün ateşi yuttu. Yeşil dağı yandı, alevi koruyan Alazar'ın ocağı da onunla birlikte.",
        ],
        2 => [
            "A land without its ember forgets its friends. Goblins who once traded with us draw knives, and the elder dragons rage in the lands they used to guard. A spark of the lost fire is caught in every one of them.",
            "Közü alınan diyar dostlarını unutur. Bir zamanlar bizimle alışveriş eden goblinler bıçak çekiyor, ulu ejderler korudukları diyarları yakıp yıkıyor. Yitik ateşin bir kıvılcımı her birinin içinde.",
        ],
        3 => [
            "That night a child was carried out of the smoke, holding an orange hatchling and not letting go. That child was you. You are Tamrin, last of the Alazar, and Kivo has never left your side.",
            "O gece dumanların içinden bir çocuk çıkarıldı. Kucağında turuncu bir yavru ejder vardı, bir türlü bırakmıyordu. O çocuk sendin. Sen Tamrin'sin, Alazar'ın sonuncusu. Kivo da yanından hiç ayrılmadı.",
        ],
        4 => [
            "We do not fight for revenge. When a foe falls, its ember goes free and finds its way back to the fire, and the land remembers a little more. Free the embers, face the elder dragons, and bring the five lands home.",
            "Öç için savaşmıyoruz. Bir düşman yenilince içindeki köz özgür kalır, ateşe geri döner, diyar da biraz daha anımsar. Közleri kurtar, ulu ejderlerin karşısına çık, beş diyarı yuvasına kavuştur.",
        ],
        _ => [
            "This small fire is what is left of Alaz, and these people keep it alive. Whoever has a ! over them has something to tell you, and more will come as you play. When you are ready, the gate stands behind the fire.",
            "Bu küçük ateş Alaz'dan geriye kalan, bu insanlar da onu yaşatıyor. Başında ! olanın sana diyeceği var, sen oynadıkça yenileri de gelecek. Hazır olduğunda kapı ateşin ardında.",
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
            "Yüzük, kolye, çizme, bileklik: diyarlarda bulduğun her şey masama gelir. Yola çıkmadan her birinden birer tane kuşan, fazlasını bana sat.",
        ],
        NpcId::Alchemist => [
            "I brew potions for ¤. Put up to three in your belt before a run. There is nothing to press out there: each does its work by itself, once, and is gone.",
            "¤ karşılığı iksir kaynatırım. Yola çıkmadan kuşağına en çok üç tane koy. Orada bir şeye basman gerekmez: her biri işini kendi görür, bir kez, sonra biter.",
        ],
        NpcId::SparkBowl => [
            "A bowl of embers, and your dragon's favourite game. Run and it chases the sparks behind you. A good game wins hearts, and each heart makes its breath a little stronger for good.",
            "Köz dolu bir çanak, ejderinin de en sevdiği oyun. Sen koş, o ardından kıvılcım kovalasın. İyi bir oyun kalp kazandırır, her kalp nefesini kalıcı olarak biraz güçlendirir.",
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
            "One challenge a day, the same for everyone: a set hero, weapon and realm, and orders of its own. Play it day after day to keep your streak.",
            "Her gün tek bir sınav, herkese aynı: belirli bir kahraman, silah ve diyar, kendine has buyruklar. Serini bozmamak için her gün oyna.",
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
