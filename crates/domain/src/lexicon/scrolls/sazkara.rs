//! Sazkara: the log of a river captain who kept writing after the river
//! took the ship.

use super::Page;

pub(super) const PAGES: [Page; 24] = [
    Page {
        title: ["Log, Day 1", "Seyir Defteri, Gün 1"],
        text: [
            "Ship: the Heron. Crew: nineteen, and a cook. Cargo: salt, rope and reed mats. River clear enough to count the pebbles. Captain in good spirits. The cook has asked me to note that the soup was excellent. It was soup.",
            "Tekne: Balıkçıl. Tayfa: on dokuz kişi, bir de aşçı. Yük: tuz, halat, hasır. Irmak çakıl sayılacak kadar duru. Kaptanın keyfi yerinde. Aşçı, çorbanın enfes olduğunu yazmamı istiyor. Çorbaydı.",
        ],
    },
    Page {
        title: ["Log, Day 3", "Gün 3"],
        text: [
            "Reached the seven channels. The pilot says each belongs to one of Yedra's heads, and that they quarrel over which is prettiest. We praised the one we were on. We had a following wind all day.",
            "Yedi kola vardık. Kılavuz, her kolun Yedra'nın bir başına ait olduğunu, hangisi daha güzel diye didiştiklerini söylüyor. Bulunduğumuz kolu övdük. Bütün gün yel arkamızdan esti.",
        ],
    },
    Page {
        title: ["Log, Day 4", "Gün 4"],
        text: [
            "Saw her. Seven heads: one was asleep, two were fishing, three were arguing, and one was watching our cook with great interest. The pilot says that when the ember was given to her, she held it in the seventh mouth, and that is why the seventh never argues.",
            "Onu gördük. Yedi baş: biri uyuyor, ikisi balık tutuyor, üçü çekişiyor, biri de aşçımıza ilgiyle bakıyordu. Kılavuz, köz verilince onu yedinci ağzında tuttuğunu söylüyor, yedinci baş o yüzden hiç çekişmezmiş.",
        ],
    },
    Page {
        title: ["Log, Day 6", "Gün 6"],
        text: [
            "Traded salt with the marsh woman, Puskara. She keeps the mist in jars and lets it out at dawn, to hide the nests from hawks. She would take no coin. She wanted a word she had not heard before. The cook gave her one. I shall not write it.",
            "Bataklıktaki kadınla, Puskara'yla tuz değiştik. Sisi küplerde tutar, yuvaları şahinden gizlesin diye şafakta salarmış. Para almadı. Hiç duymadığı bir sözcük istedi. Aşçı bir tane verdi. Onu yazmayacağım.",
        ],
    },
    Page {
        title: ["Log, Day 7", "Gün 7"],
        text: [
            "Deckhand cut his leg badly. Puskara took him to Emsana, mother of the leeches. He came back whole and rather embarrassed. She takes only the bad blood, he says, and sings while she does it. He is humming it still.",
            "Tayfadan biri bacağını kötü kesti. Puskara onu Sülük Ana'ya, Emsana'ya götürdü. Sapasağlam, biraz da utanmış döndü. Yalnız kötü kanı alırmış, alırken de ninni söylermiş. Çocuk hâlâ mırıldanıyor.",
        ],
    },
    Page {
        title: ["Log, Day 9", "Gün 9"],
        text: [
            "Night on the water. The Sonyan came out, small lights, on and off. The pilot says that they are the river's way of blinking. We put out our lamp, to be polite. It was the best night of my life, and nothing happened in it.",
            "Gece, suyun üstü. Sonyanlar çıktı, yanıp sönen küçük ışıklar. Kılavuz, ırmak göz kırpıyor, diyor. Ayıp olmasın diye kandilimizi söndürdük. Yaşamımın en güzel gecesiydi, hiçbir şey de olmadı.",
        ],
    },
    Page {
        title: ["Log, Day 12", "Gün 12"],
        text: [
            "Passenger taken on: a rider called Alkor. Her dragon will not come aboard, he says he would sink us, and flies very slowly beside. She pays in boiled eggs. The cook has inspected them and says they are past their time.",
            "Bir yolcu aldık: Alkor adında bir binici. Ejderi tekneye binmiyor, batırırım diyor, yanımızda ağır ağır uçuyor. Ücreti haşlanmış yumurtayla ödüyor. Aşçı baktı, vakti geçmiş dedi.",
        ],
    },
    Page {
        title: ["Log, Day 13", "Gün 13"],
        text: [
            "The dragon asked me tonight if a captain is ever ordered to do a wrong thing for a right reason. I said: daily. He asked what I do. I said I do it slowly, and hope for a second order. He flew slower after that.",
            "Ejder bu gece, bir kaptana hiç doğru nedenle yanlış iş buyrulur mu, dedi. Her gün, dedim. Ne yaparsın, dedi. Ağırdan alır, ikinci bir buyruk beklerim, dedim. Ondan sonra daha da yavaş uçtu.",
        ],
    },
    Page {
        title: ["Log, Day 15", "Gün 15"],
        text: [
            "No second order came. Six of her heads said no. The seventh, which never argues, opened its mouth and let the ember go. I think it was tired of being the only one who was happy.",
            "İkinci buyruk gelmedi. Altı baş hayır dedi. Hiç çekişmeyen yedinci ağzını açtı, közü bıraktı. Bence tek mutlu baş olmaktan yorulmuştu.",
        ],
    },
    Page {
        title: ["Log, Day 16", "Gün 16"],
        text: [
            "River stopped. I do not know how else to write it. It did not dry up, it stopped, like a man in a doorway who has forgotten what he came for. Then it began to rise.",
            "Irmak durdu. Başka nasıl yazılır bilmiyorum. Kurumadı, durdu. Ne almaya geldiğini kapıda unutan biri gibi. Sonra yükselmeye başladı.",
        ],
    },
    Page {
        title: ["Log, Day 17", "Gün 17"],
        text: [
            "Water in the hold. Threw over the salt, the rope and the mats. The rider offered to carry us off, four at a time. We drew reeds. I put mine back and said it was a long one.",
            "Ambarda su var. Tuzu, halatı, hasırı attık. Binici bizi dörder dörder taşımayı önerdi. Kamış çektik. Kendiminkini yerine koydum, uzun çıktı dedim.",
        ],
    },
    Page {
        title: ["Log, Day 17, Later", "Gün 17, Sonrası"],
        text: [
            "She got twelve away. The mist came up then, all of it, every jar at once. We could hear the dragon calling for us in it until morning. He was very close, several times. We shouted. The mist ate it.",
            "On ikisini kurtardı. Sonra sis çıktı, bütün küplerden aynı anda. Ejderin sabaha kadar sisin içinde bizi çağırdığını duyduk. Kaç kez dibimizden geçti. Bağırdık. Sis yuttu.",
        ],
    },
    Page {
        title: ["Log, No Day", "Günsüz"],
        text: [
            "Went down with the ship, as is proper. It was not what I expected. It was a good deal like oversleeping. Eight of us at breakfast. The soup is cold and has a fish in it. The cook says that is an improvement.",
            "Gemiyle birlikte battım, usulünce. Umduğum gibi değildi. Uyuyakalmaya benziyordu. Kahvaltıda sekiz kişiydik. Çorba soğuk, içinde balık var. Aşçı daha iyi olmuş diyor.",
        ],
    },
    Page {
        title: ["Log, No Day, Cold", "Günsüz, Soğuk"],
        text: [
            "The men no longer use their names. I call the roll and they all answer at once: here. They have put on armour out of the mud, from some older war. I asked whose side. They said: the captain's.",
            "Tayfa artık adını kullanmıyor. Yoklama yapıyorum, hepsi bir ağızdan burada, diyor. Çamurdan, eski bir savaştan kalma zırhlar giymişler. Kimin yanındasınız, dedim. Kaptanın, dediler.",
        ],
    },
    Page {
        title: ["Log, Bogbas", "Bogbas'ın Defteri"],
        text: [
            "Someone on the bank screamed a word when I came up: Bogbas. The drowned chief. It has a ring to it. I cannot find the old name anywhere in this log. I have looked. I must have thought that I would remember it.",
            "Su yüzüne çıkınca kıyıda biri haykırdı: Bogbas. Boğulmuş başkan. Kulağa hoş geliyor. Eski adımı bu defterde bulamıyorum. Aradım. Unutmam sanmış olmalıyım.",
        ],
    },
    Page {
        title: ["Log, the Toads", "Kurbağalar"],
        text: [
            "The Batbak toads have moved into the hold. They are large and rude and spit. The men wished to drive them out. I said a ship with no passengers is only wood. They sing at night, badly. We are nearly a full crew again.",
            "Batbak kurbağaları ambara yerleşti. İri, kaba, tükürük saçan şeyler. Tayfa kovmak istedi. Yolcusuz gemi yalnızca tahtadır, dedim. Geceleri şarkı söylüyorlar, kötü. Neredeyse yine tam tayfayız.",
        ],
    },
    Page {
        title: ["Log, Puskara", "Puskara"],
        text: [
            "Saw the marsh woman. She keeps opening empty jars, one after another, and looks into each. I asked what she had lost. She said a word somebody once gave her, that made her laugh. I told her the word. She did not laugh. She said: no, not that.",
            "Bataklıktaki kadını gördüm. Boş küpleri birer birer açıp içine bakıyor. Neyini yitirdin, dedim. Biri ona bir sözcük vermiş, çok gülmüş. Sözcüğü söyledim. Gülmedi. Hayır, dedi, o değil.",
        ],
    },
    Page {
        title: ["Log, Emsana", "Emsana"],
        text: [
            "The leech mother does not sing. She takes the good blood and the bad now, because she cannot tell them apart. Her young ones follow anything warm. If you are bitten: walk, do not sit. If you sit, you will listen for the lullaby.",
            "Sülük Ana artık ninni söylemiyor. İyi kanı da kötüyü de alıyor, ayıramıyor çünkü. Yavruları ılık ne varsa peşine düşüyor. Isırılırsan yürü, oturma. Oturursan ninniyi beklersin.",
        ],
    },
    Page {
        title: ["Log, Seven", "Yedi"],
        text: [
            "They cut at her, the brave ones. Each head they take grows back, and it comes back asking the same thing. I have been near enough to hear. It asks: was it my turn to hold it?",
            "Yiğitler ona kılıç sallıyor. Kestikleri her baş yeniden çıkıyor, çıkınca da hep aynı şeyi soruyor. Duyacak kadar yakındaydım. Diyor ki: Tutma sırası bende miydi?",
        ],
    },
    Page {
        title: ["Log, a Visitor", "Bir Konuk"],
        text: [
            "A boy waded out to us with a book on his head. I drew my sword, as one does now. He whistled. The men stood up straight, all of them, as if it were a morning long ago and I had called all hands. It lasted a minute. I would drown again for it.",
            "Başında defterle suya girmiş bir çocuk bize doğru geldi. Kılıcı çektim, artık öyle yapıyorum. Düdük çaldı. Tayfanın hepsi dimdik oldu, sanki eski bir sabah, herkesi güverteye çağırmışım. Bir dakika sürdü. Yine boğulurum onun için.",
        ],
    },
    Page {
        title: ["Log, in His Hand", "Onun El Yazısıyla"],
        text: [
            "The captain cannot hold the pen for long, so I am writing. He asks me to put down that he is sorry about the fishermen. He asks me to put down that he will be sorry again tomorrow, and not know why. Ardil.",
            "Kaptan kalemi uzun tutamıyor, ben yazıyorum. Balıkçılar için üzgün olduğunu yazmamı istiyor. Yarın yine üzgün olacağını, nedenini de bilmeyeceğini yazmamı istiyor. Ardil.",
        ],
    },
    Page {
        title: ["Log, Orders", "Buyruklar"],
        text: [
            "To whoever fights us: the big swing comes from the left, I was always left-handed. After it I am open for a breath. I am telling you this today because today I can. Do not feel bad. We have been trying to finish this voyage for a long time.",
            "Bizimle dövüşecek olana: Büyük savuruş soldan gelir, hep solaktım. Ardından bir soluk açık kalırım. Bugün söylüyorum, çünkü bugün söyleyebiliyorum. Üzülme. Bu yolculuğu bitirmeye çoktandır uğraşıyoruz.",
        ],
    },
    Page {
        title: ["Log, Light Ahead", "İleride Işık"],
        text: [
            "When one of us is cut down there is a small light, and he is gone from the roll, and in the morning he is back. But each time he is a little more himself. Yesterday one of them asked what was for breakfast.",
            "Birimiz düşünce küçük bir ışık çıkıyor, yoklamadan siliniyor, sabaha geri geliyor. Ama her seferinde biraz daha kendisi. Dün biri kahvaltıda ne var diye sordu.",
        ],
    },
    Page {
        title: ["Log, Day 1 Again", "Gün 1, Yeniden"],
        text: [
            "Ship: the Heron. Crew: seven, a cook and some toads. Cargo: one book, given to a boy to carry on. River dark. Captain in good spirits. I have asked the cook to note that the soup was excellent.",
            "Tekne: Balıkçıl. Tayfa: yedi kişi, bir aşçı, birkaç kurbağa. Yük: bir defter, bir çocuğa emanet. Irmak karanlık. Kaptanın keyfi yerinde. Aşçıya, çorbanın enfes olduğunu yazmasını söyledim.",
        ],
    },
];
