//! Kumsar: what Oyman the grave carver cut into stones nobody was meant to
//! read.

use super::Page;

pub(super) const PAGES: [Page; 24] = [
    Page {
        title: ["The Carver's Mark", "Oymacının İzi"],
        text: [
            "I, Oyman, carve the names of the dead. I am paid by the letter, so I am fond of long names and kind words. On the undersides of the stones, where nobody pays, I carve what is true. Turn them over, thief, and learn something.",
            "Ben Oyman, ölülerin adını oyarım. Harf başına alırım, bu yüzden uzun adı, tatlı sözü severim. Taşların altına, kimsenin ödemediği yere de doğrusunu oyarım. Çevir de bir şey öğren, hırsız.",
        ],
    },
    Page {
        title: ["A Sea Once", "Bir Zamanlar Deniz"],
        text: [
            "There was a sea here and it was vain. It said: I shall outlast the sun. The sun said nothing and came up every day. What you call dunes are only waves that have not yet understood.",
            "Burada bir deniz varmış, kibirliymiş. Güneşten uzun yaşarım, demiş. Güneş bir şey dememiş, her gün doğmuş. Kumul dediğin, durumu henüz kavramamış dalgadır.",
        ],
    },
    Page {
        title: ["Sahrak's Ember", "Sahrak'ın Közü"],
        text: [
            "Sahrak was given an ember and no advice. He swallowed it to have it near, and swam down through the sand. Wherever he turned, a spring came up behind him. Our wells are the places where a serpent changed his mind.",
            "Sahrak'a bir köz vermişler, öğüt vermemişler. Yakınında olsun diye yutmuş, kumun içine dalıp yüzmüş. Nerede dönse ardından bir pınar çıkmış. Kuyularımız, bir yılanın fikir değiştirdiği yerlerdir.",
        ],
    },
    Page {
        title: ["For a Water Seller", "Bir Sucu İçin"],
        text: [
            "Above: Here lies a generous man. Below: He sold water at a fair price to the rich and forgot to collect from the poor. He kept a careful list of who had not paid, and was buried with it, so that no one could ever ask.",
            "Üstte: Burada cömert biri yatıyor. Altta: Suyu zengine değerine sattı, yoksuldan almayı unuttu. Kimin ödemediğini özenle yazdı, kimse sormasın diye o listeyle gömüldü.",
        ],
    },
    Page {
        title: ["Sinbek's First Day", "Sinbek'in İlk Günü"],
        text: [
            "I carved Sinbek out of one red rock and cut one word inside his mouth: stay. In the evening I said good night, from habit. In the morning he had turned his head to the door I left by. I have never told the priests.",
            "Sinbek'i tek bir kızıl kayadan oydum, ağzının içine tek sözcük kazıdım: Kal. Akşam alışkanlıkla iyi geceler, dedim. Sabah başını çıktığım kapıya çevirmişti. Bunu kimseye anlatmadım.",
        ],
    },
    Page {
        title: ["The Archers' Oath", "Okçuların Andı"],
        text: [
            "The Kefnok asked to be buried standing, bow in hand, to guard those who sleep. I said: against whom? They said: we shall know. I wrapped them myself. The youngest asked me to leave the cloth loose over the ears, to hear if someone called.",
            "Kefnoklar ayakta, yay elde gömülmek istedi, uyuyanları koruyacaklarmış. Kimden, dedim. Biz anlarız, dediler. Kendi elimle sardım. En gençleri, biri çağırırsa duyayım diye kulak bezini gevşek bırakmamı istedi.",
        ],
    },
    Page {
        title: ["The Scorpion Lady", "Akrep Hatun"],
        text: [
            "Akratun is the finest mother in the desert. She carries all her children on her back, and there are four hundred. If one falls off she stops, and the whole dune waits. I have seen caravans lose a day over it. No one complained aloud.",
            "Akratun çölün en iyi anasıdır. Bütün yavrularını sırtında taşır, dört yüz tanedir. Biri düşse durur, bütün kumul bekler. Bu yüzden bir gün yitiren kervan gördüm. Kimse sesli yakınmadı.",
        ],
    },
    Page {
        title: ["A Riddle, Unpaid", "Ücretsiz Bilmece"],
        text: [
            "The more you take from me, the more I grow. The poor have me, the rich fear me, and a serpent lives in me. The caravan master guessed: a purse. The child guessed: a hole. I gave the child my lunch.",
            "Benden aldıkça büyürüm. Yoksulda bulunurum, zengin benden korkar, içimde bir yılan yaşar. Kervanbaşı kese dedi. Çocuk çukur dedi. Öğle azığımı çocuğa verdim.",
        ],
    },
    Page {
        title: ["The Scarab Road", "Kumbit Yolu"],
        text: [
            "Kumbit scarabs roll the sun's crumbs home at dusk. That is what I tell children. What they roll is dung. But I have cut one open, dead, and there was light in it. So perhaps I should be careful what I call a story.",
            "Kumbitler akşam olunca güneşin kırıntılarını yuvarlar. Çocuklara böyle derim. Yuvarladıkları tezek. Ama ölü birinin içine baktım, ışık vardı. Masal dediğim şeye dikkat etsem iyi olur.",
        ],
    },
    Page {
        title: ["The Smoke Guest", "Duman Konuk"],
        text: [
            "A dragon of smoke came to the tombs and read my stones. Both sides. No one ever has. He asked how much for a grave with no name on it. I said that is the cheapest kind. He said: keep one for me, then. His rider told him not to joke.",
            "Mezarlığa dumandan bir ejder geldi, taşlarımı okudu. İki yüzünü de. Hiç kimse okumamıştı. Adsız bir mezar kaça, dedi. En ucuzu odur, dedim. Bana bir tane ayır öyleyse, dedi. Binicisi şaka yapma, diye kızdı.",
        ],
    },
    Page {
        title: ["Three Days' Asking", "Üç Gün Sormak"],
        text: [
            "Sahrak would not give it. He said: if I stop, the wells stop. They argued three days with only their eyes above the sand. On the fourth, Kulhan wept, and it had been so long since water fell here that Sahrak gave him whatever he wanted.",
            "Sahrak vermek istemedi. Ben durursam kuyular durur, dedi. Üç gün tartıştılar, kumun üstünde yalnızca gözleri görünüyordu. Dördüncü gün Kulhan ağladı. Buraya su düşmeyeli öyle uzun zaman olmuştu ki Sahrak ne isterse verdi.",
        ],
    },
    Page {
        title: ["Price of Water", "Suyun Fiyatı"],
        text: [
            "Day one, the wells were low. Day ten, a cup cost a ring. Day thirty, a cup cost a well. Then nobody sold, and nobody carved, and I found I still got up each morning to sharpen the chisel.",
            "Birinci gün kuyular alçaldı. Onuncu gün bir tas su bir yüzük etti. Otuzuncu gün bir tas su bir kuyu etti. Sonra satan da kalmadı, taş yaptıran da. Yine de her sabah kalkıp keskimi biliyordum.",
        ],
    },
    Page {
        title: ["Stay", "Kal"],
        text: [
            "They came to break the tombs open for the water jars of the dead. Sinbek stood in the door. I had cut him to stay, not to strike. He looked at me. I looked at the word. It is a small thing to add a letter to a stone. I did not. He struck.",
            "Ölülerin su küpleri için mezarları kırmaya geldiler. Sinbek kapıda duruyordu. Ona kal demiştim, vur değil. Bana baktı. Sözcüğe baktım. Taşa bir harf eklemek kolaydır. Eklemedim. O vurdu.",
        ],
    },
    Page {
        title: ["The Loose Cloth", "Gevşek Bez"],
        text: [
            "The Kefnok walk at night. All of them but one shoot at whatever breathes. The youngest turns its head, as if listening. I called its name from behind a wall. It lowered the bow. Then the others began to turn, and I ran, being old, not brave.",
            "Kefnoklar geceleri yürüyor. Biri dışında hepsi soluk alan her şeye ok atıyor. En gençleri dinler gibi başını çeviriyor. Duvar ardından adını seslendim. Yayını indirdi. Sonra ötekiler de dönünce kaçtım, yaşlıyım, yiğit değil.",
        ],
    },
    Page {
        title: ["Four Hundred", "Dört Yüz"],
        text: [
            "Akratun walked past me with an empty back. She was counting. She would get to four hundred and begin again. When she saw me she raised her tail, and then seemed to lose the number, and went back to find it.",
            "Akratun yanımdan boş sırtla geçti. Sayıyordu. Dört yüze gelip baştan başlıyordu. Beni görünce kuyruğunu kaldırdı, sonra sayıyı şaşırdı galiba, bulmaya geri döndü.",
        ],
    },
    Page {
        title: ["The Buried One", "Gömülü Olan"],
        text: [
            "A Gomul wurm is not hunting you. It hears your feet and thinks: rain. It comes up with its whole mouth open, as we all would. I cut this on a high rock, for it is hard to feel sorry for one from lower down.",
            "Gomul solucanı seni avlamaz. Ayak sesini duyar, yağmur sanır. Hepimizin yapacağı gibi ağzını kocaman açıp yukarı çıkar. Bunu yüksek bir kayaya oydum, aşağıda dururken ona acımak zordur.",
        ],
    },
    Page {
        title: ["To Be Read Aloud", "Sesli Okunacak"],
        text: [
            "If a tomb archer has you in its sight, say: the watch is over, thank you. Say it slowly. It will not always work. But I have wrapped a hundred of them, and none was ever told.",
            "Bir mezar okçusu sana nişan alırsa şöyle de: Nöbet bitti, sağ ol. Ağır ağır söyle. Her zaman işe yaramaz. Ama yüz tanesini kendim sardım, hiçbirine söyleyen olmamıştı.",
        ],
    },
    Page {
        title: ["Stone for a Friend", "Bir Dosta Taş"],
        text: [
            "Above: nothing, for there was no one to pay. Below: She lent me her umbrella forty years ago against the sun, and each year I meant to return it. It is under this stone. It is a very good umbrella.",
            "Üstte: Hiçbir şey, çünkü ödeyecek kimse yoktu. Altta: Kırk yıl önce güneşe karşı bana şemsiyesini vermişti, her yıl geri verecektim. Bu taşın altında. Çok iyi bir şemsiyedir.",
        ],
    },
    Page {
        title: ["The Novice Buys a Letter", "Çömez Bir Harf Alıyor"],
        text: [
            "A thin novice with a whistle asked the price of my truest stone. I said a letter costs a cup of water. He had one cup. He bought a single letter and drank none. I gave him the lot. I am a bad merchant, see above, and below.",
            "Düdüklü, sıska bir çömez en doğru taşımın fiyatını sordu. Harfi bir tas su, dedim. Bir tas suyu vardı. Tek harf aldı, kendi içmedi. Hepsini verdim. Kötü tüccarım, bak: Üstte de yazar, altta da.",
        ],
    },
    Page {
        title: ["What Is a Name", "Ad Nedir"],
        text: [
            "I used to think that a name on a stone keeps someone. It does not. It keeps the place where someone would be, so that others can come and stand by it. The young man says his order does the same with a fire. Or did.",
            "Taştaki ad kişiyi saklar sanırdım. Saklamaz. Kişinin olacağı yeri saklar, başkaları gelip yanında dursun diye. Çömez, ocağının da ateşle bunu yaptığını söylüyor. Ya da eskiden yaptığını.",
        ],
    },
    Page {
        title: ["The Serpent's Circle", "Yılanın Çemberi"],
        text: [
            "Sahrak swims in one great circle now. He passes every dry well, in order, and stops at each as long as it takes to fill a jar. Then on to the next. You could set a clock by it. We have. It is the saddest clock in the world.",
            "Sahrak artık tek bir büyük çemberde yüzüyor. Kuru kuyuları sırayla dolanıyor, her birinde bir küp dolacak kadar duruyor. Sonra ötekine. Saatini ona göre kurabilirsin. Kurduk. Dünyanın en üzgün saati.",
        ],
    },
    Page {
        title: ["Instructions for Heroes", "Yiğitlere Yönerge"],
        text: [
            "If you have come to kill the serpent: when he rises he is looking for the well, not you. Stand where the well is not. If you win, pour out a little water. He will not know. You will.",
            "Yılanı öldürmeye geldiysen: Yukarı çıkınca seni değil, kuyuyu arar. Kuyunun olmadığı yerde dur. Kazanırsan biraz su dök. Onun haberi olmaz. Senin olur.",
        ],
    },
    Page {
        title: ["The Nameless Grave", "Adsız Mezar"],
        text: [
            "I have dug the grave the smoke dragon asked for. It is large, and faces the evening. I have not put a name on it, as agreed. But the underside is mine, and there I have cut: He read both sides.",
            "Duman ejderinin istediği mezarı kazdım. Büyük, akşama bakıyor. Anlaştığımız gibi ad koymadım. Ama taşın altı benimdir, oraya şunu oydum: İki yüzünü de okudu.",
        ],
    },
    Page {
        title: ["Oyman's Own", "Oyman'ın Kendi Taşı"],
        text: [
            "Above: Here lies Oyman, who was paid by the letter. Below: I have left room. If you knew somebody and there was no stone, cut them here. No charge. The chisel is on the ledge, and I have sharpened it.",
            "Üstte: Burada harf başına çalışan Oyman yatıyor. Altta: Yer bıraktım. Tanıdığın biri taşsız kaldıysa buraya oy. Para istemez. Keski çıkıntının üstünde, biledim.",
        ],
    },
];
