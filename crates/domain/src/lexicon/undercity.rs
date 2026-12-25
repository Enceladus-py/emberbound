//! What the undercity's plaques say (#549): a few words on each foe, cut by
//! Ardil of the lore scrolls (`lexicon/scrolls`), whose story they keep to.

use crate::bestiary::{BossKind, Foe, MonsterKind};

pub(super) fn lore(foe: Foe) -> [&'static str; 2] {
    match foe {
        Foe::Monster(kind) => monster(kind),
        Foe::Boss(kind) => boss(kind),
    }
}

fn monster(kind: MonsterKind) -> [&'static str; 2] {
    match kind {
        MonsterKind::Slime => [
            "Rain that fell on warm ground and would not leave. It only wants to be near your fire.",
            "Ilık toprağa düşüp gitmek istemeyen yağmur. Tek istediği ateşine yakın olmak.",
        ],
        MonsterKind::Bat => [
            "They used to carry the evening to the far side of the wood. Now they drop it halfway.",
            "Eskiden akşamı korunun öbür ucuna taşırlardı. Şimdi yarı yolda düşürüyorlar.",
        ],
        MonsterKind::Goblin => [
            "Traders once, who counted in threes and cheated in twos. The slings were for walnuts.",
            "Bir zamanlar tüccardı, üçer sayar, ikişer kandırırlardı. Sapanlar ceviz içindi.",
        ],
        MonsterKind::Wyrmling => [
            "Hatched after the ember was gone, with no one to press a palm beside its paw.",
            "Köz gittikten sonra yumurtadan çıktı. Pençesinin yanına avuç basan kimse olmadı.",
        ],
        MonsterKind::FrostSlime => [
            "A snowflake that met too many others. It walks uphill, looking for the cloud.",
            "Pek çok başkasıyla karşılaşmış bir kar tanesi. Yokuş yukarı gider, bulutunu arar.",
        ],
        MonsterKind::IceBat => [
            "It hung by the frozen lake on the longest night, to watch the lights. It still circles there.",
            "En uzun gecede ışıkları izlemek için donmuş göle asılırdı. Hâlâ orada döner durur.",
        ],
        MonsterKind::Yeti => [
            "It knocked before entering, and stacked your firewood by way of thanks. Take off your hat.",
            "Girmeden kapıyı çalar, sağ ol demek için odununu yığardı. Başlığını çıkar.",
        ],
        MonsterKind::SnowWolf => [
            "Keeps a bet its great-grandmother lost, though nobody recalls the bet. Likes its ear scratched.",
            "Büyük ninesinin yitirdiği bahse sadık, bahsi anımsayan yok. Kulağının kaşınmasını sever.",
        ],
        MonsterKind::Scarab => [
            "Small, many, and always late. They were rolling the sun home and lost the road.",
            "Küçük, kalabalık, hep geç kalmış. Güneşi evine yuvarlıyorlardı, yolu yitirdiler.",
        ],
        MonsterKind::MummyArcher => [
            "Asked to be buried standing, to guard the sleepers. No one told them the watch was over.",
            "Uyuyanları korumak için ayakta gömülmek istedi. Nöbetin bittiğini kimse söylemedi.",
        ],
        MonsterKind::DuneScorpion => [
            "One of four hundred. It fell off its mother's back and has been walking in circles since.",
            "Dört yüzden biri. Anasının sırtından düştü, o gün bugündür çember çiziyor.",
        ],
        MonsterKind::SandWurm => [
            "It hears your steps and thinks of rain. It comes up with its whole mouth open.",
            "Ayak sesini duyar, yağmur sanır. Ağzını kocaman açıp yukarı çıkar.",
        ],
        MonsterKind::BogToad => [
            "Rude, loud and loyal. They sing in the hold of a sunken ship, so that it has a crew.",
            "Kaba, gürültücü, sadık. Batık bir geminin ambarında şarkı söylerler, tayfasız kalmasın diye.",
        ],
        MonsterKind::Leech => [
            "It took only bad blood, once, and a lullaby came with it. Walk, do not sit.",
            "Eskiden yalnız kötü kanı alırdı, yanında ninnisiyle. Yürü, oturma.",
        ],
        MonsterKind::DrownedKnight => [
            "Answers the roll with all the others: here. The armour is from an older war than his.",
            "Yoklamaya ötekilerle bir ağızdan yanıt verir: Burada. Zırhı kendi savaşından eskidir.",
        ],
        MonsterKind::Wisp => [
            "The river's way of blinking. Put out your lamp, to be polite.",
            "Irmağın göz kırpışı. Ayıp olmasın, kandilini söndür.",
        ],
        MonsterKind::MagmaSlime => [
            "The mountain wept, and this is one tear. Strike it and it remembers it was two.",
            "Dağ ağladı, bu da bir damlası. Vurursan iki damla olduğunu anımsar.",
        ],
        MonsterKind::Imp => [
            "Sold fire on sticks and sang rude songs. It blinks away because the doors are still open.",
            "Çubukta ateş satar, ayıp türkü söylerdi. Kapılar hâlâ açık, o yüzden bir görünür bir yiter.",
        ],
        MonsterKind::ObsidianGolem => [
            "The lava cooled on whoever was running. Do not look too long at how it holds its arms.",
            "Lav, kaçanların üstünde soğudu. Kollarını nasıl tuttuğuna uzun uzun bakma.",
        ],
        MonsterKind::AshWraith => [
            "What the wind kept of someone. It goes through walls, looking for the one that was home.",
            "Yelin birinden geriye sakladığı. Duvarlardan geçer, hangisi eviydi diye bakar.",
        ],
        MonsterKind::Boar => [
            "It has never gone round anything. The oldest trees in the wood lean a little, all one way.",
            "Ömründe hiçbir şeyin çevresinden dolaşmadı. Ormanın yaşlı ağaçları hep aynı yana biraz eğiktir.",
        ],
        MonsterKind::Drummer => [
            "Cannot fight and knows it. But the others run faster when he plays, so nobody tells him.",
            "Dövüşemez, kendi de bilir. Ama o çalınca ötekiler daha hızlı koşar, kimse yüzüne vurmaz.",
        ],
        MonsterKind::IceThrower => [
            "Picks icicles as others pick fruit, and is just as careful to choose the ripe ones.",
            "Başkası nasıl meyve toplarsa o da buz sarkıtı toplar, olgununu seçmeye de özen gösterir.",
        ],
        MonsterKind::FrostSprite => [
            "Breath on a cold morning that did not go away. It comes close because you are warm.",
            "Soğuk sabahta dağılmayan bir soluk. Sokulması senin sıcaklığındandır.",
        ],
        MonsterKind::Vulture => [
            "Patient for a hundred years, then the desert ran out of dead. Now it does not wait.",
            "Yüz yıl sabretti, sonra çölde ölü kalmadı. Artık beklemiyor.",
        ],
        MonsterKind::BurstBeetle => [
            "It drank the noon sun and cannot hold it. It only wants company when it goes.",
            "Öğle güneşini içti, tutamıyor. Giderken yalnız kalmak istemez, o kadar.",
        ],
        MonsterKind::Mosquito => [
            "One is nothing. They know this, and so there is never one.",
            "Biri hiçtir. Bunu bilirler, o yüzden hiçbir zaman bir tane değildirler.",
        ],
        MonsterKind::Crocodile => [
            "Old as the river and quieter. The log you meant to step on has been watching you.",
            "Irmak kadar yaşlı, ondan sessiz. Üstüne basacağın kütük deminden beri sana bakıyor.",
        ],
        MonsterKind::EmberHound => [
            "They guarded a house that burned. They still run round it, and you are standing in it.",
            "Yanan bir evi beklerlerdi. Hâlâ çevresinde koşarlar, sen de tam içinde duruyorsun.",
        ],
        MonsterKind::CinderBomb => [
            "A coal that would not go out. Let it come close, step back, and see who else was near.",
            "Sönmek bilmeyen bir köz. Bırak yaklaşsın, geri çekil, yanında kim varmış gör.",
        ],
    }
}

fn boss(kind: BossKind) -> [&'static str; 2] {
    match kind {
        BossKind::MossWyrm => [
            "He carried an ember under his tongue and never spoke, and a forest grew. Hum near him.",
            "Közü dilinin altında taşıdı, hiç konuşmadı, bir orman büyüdü. Yanında mırıldan.",
        ],
        BossKind::FrostDrake => [
            "Far from his snow, asking every tree for something the size of a hazelnut.",
            "Karından uzakta, her ağaca fındık kadar bir şeyi soruyor.",
        ],
        BossKind::AshenTyrant => [
            "He walks in his sleep. He came to say hello, and the trees caught fire.",
            "Uykusunda yürüyor. Selam vermeye geldi, ağaçlar tutuştu.",
        ],
        BossKind::GoblinKing => [
            "Tokmak wears the crown the market gave the best cheat. He has forgotten it was a joke.",
            "Tokmak, pazarın en iyi hilecisine takılan tacı takıyor. Şaka olduğunu unuttu.",
        ],
        BossKind::YetiChieftain => [
            "He never entered a house without a gift. The night he took his boulder back, I wept.",
            "Hiçbir eve armağansız girmezdi. Kayasını geri aldığı gece ağladım.",
        ],
        BossKind::FrostShaman => [
            "Tied a knot of home into the wind for any traveller who asked. The wind has no knots now.",
            "İsteyen her yolcu için yele memleketinden bir düğüm atardı. Artık yel düğümsüz.",
        ],
        BossKind::FrostDrakeTrue => [
            "Every rock he lifts, he puts down gently. He was given the smallest ember and minded it the most.",
            "Kaldırdığı her taşı usulca yerine koyar. En küçük köz onundu, en çok o özen gösterdi.",
        ],
        BossKind::IceSentinel => [
            "Buzgoz was the lamp at the pass, for people lost in snow. It still looks for them, hard.",
            "Buzgoz geçitteki kandildi, karda yolunu yitirenler için. Onları hâlâ arıyor, var gücüyle.",
        ],
        BossKind::ScorpionQueen => [
            "The finest mother in the desert. She counts to four hundred, and begins again.",
            "Çölün en iyi anası. Dört yüze kadar sayar, baştan başlar.",
        ],
        BossKind::TombGuardian => [
            "One word is cut inside his mouth: stay. He has never been told anything else.",
            "Ağzının içine tek sözcük kazılı: Kal. Ona başka hiçbir şey söylenmedi.",
        ],
        BossKind::SandSerpent => [
            "Springs came up wherever he turned. He passes every dry well, and waits as long as a jar takes.",
            "Nerede dönse pınar çıkardı. Kuru kuyuları dolaşır, her birinde bir küp dolacak kadar bekler.",
        ],
        BossKind::DuneBreaker => [
            "Kumkan dug the wells deeper when they failed. He is digging still, and has gone past water.",
            "Kumkan, kuruyan kuyuları derinleştirirdi. Hâlâ kazıyor, suyu çoktan geçti.",
        ],
        BossKind::DrownedCaptain => [
            "He drew the short reed and said it was long. The big swing comes from the left.",
            "Kısa kamışı çekti, uzun dedi. Büyük savuruşu soldan gelir.",
        ],
        BossKind::BogWitch => [
            "She kept the mist in jars, to hide the nests from hawks. She lost a word that made her laugh.",
            "Yuvaları şahinden gizlemek için sisi küplerde tutardı. Onu güldüren bir sözcüğü yitirdi.",
        ],
        BossKind::LeechMother => [
            "She sang to the sick while her children mended them. If you sit, you will listen for it.",
            "Yavruları hastaları iyileştirirken o ninni söylerdi. Oturursan ninniyi beklersin.",
        ],
        BossKind::Hydra => [
            "Every head that grows back asks the same thing: was it my turn to hold it?",
            "Yeniden çıkan her baş aynı şeyi sorar: Tutma sırası bende miydi?",
        ],
        BossKind::ReedWatcher => [
            "Sazgoz stood in the reeds and called the depth to passing boats. He calls it yet. It is wrong.",
            "Sazgoz sazlıkta durur, geçen teknelere derinliği seslenirdi. Hâlâ seslenir. Yanlış söyler.",
        ],
        BossKind::ObsidianColossus => [
            "A village wall, with forty people behind it. It stood up to be a better one.",
            "Ardında kırk kişi olan bir köy duvarı. Daha iyi bir duvar olmak için ayağa kalktı.",
        ],
        BossKind::ImpLord => [
            "He opened a door in the air to get his people out, and one more, and one more.",
            "Halkını çıkarmak için havada bir kapı açtı, sonra bir tane daha, bir tane daha.",
        ],
        BossKind::WraithQueen => [
            "She swept the temple steps for fifty years. She wants it done before the guests arrive.",
            "Elli yıl tapınağın basamaklarını süpürdü. Konuklar gelmeden bitirmek istiyor.",
        ],
        BossKind::AshenTyrantTrue => [
            "He asked one thing before he flew: will it save them? I have left the plinth beside him empty.",
            "Uçmadan önce tek şey sordu: Onları kurtarır mı? Yanındaki kaideyi boş bıraktım.",
        ],
        BossKind::CinderCaller => [
            "Kozhan kept the mountain's hearths, and called each one by name at dusk. None of them answer.",
            "Kozhan dağın ocaklarına bakar, akşamları her birini adıyla çağırırdı. Yanıt veren yok.",
        ],
    }
}
