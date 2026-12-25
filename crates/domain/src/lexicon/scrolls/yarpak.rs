//! Yarpak Woods: the notebook of Ardil, the youngest novice of the Alazar.

use super::Page;

pub(super) const PAGES: [Page; 24] = [
    Page {
        title: ["The First Page", "İlk Sayfa"],
        text: [
            "I am Ardil, the youngest of the Alazar, so I carry water, sweep ash and write things down. Master Erkor says a fire nobody writes about goes out twice. So: today I carried water. I also swept ash.",
            "Ben Ardil, Alazar'ın en küçüğü. Su taşır, kül süpürür, olanı yazarım. Erkor Usta der ki, yazılmayan ateş iki kez sönermiş. Öyleyse yazıyorum: Bugün su taşıdım. Kül de süpürdüm.",
        ],
    },
    Page {
        title: ["The Hill Without Wood", "Odunsuz Tepe"],
        text: [
            "Before there were summers there was a hill, and on it a flame that burned on nothing. No wood, no oil, no one to tend it. The old people walked around that hill for a hundred years. They called the flame Alaz and were afraid of it.",
            "Yazlar yokken bir tepe varmış, tepede de hiçbir şeyle yanmayan bir alev. Ne odun ne yağ ne de bakanı varmış. Eskiler yüz yıl o tepenin çevresinden dolanmış. Aleve Alaz demiş, ondan korkmuşlar.",
        ],
    },
    Page {
        title: ["Otana Sits Down", "Otana Oturuyor"],
        text: [
            "A woman named Otana was too tired to walk around the hill, so she climbed it and sat. She did not pray or steal. She said: you must be cold up here, with no one. The flame leaned towards her. That is the whole of our religion, says Master Erkor.",
            "Otana adında bir kadın tepenin çevresini dolanamayacak kadar yorgunmuş, çıkıp oturmuş. Ne yakarmış ne çalmış. Burada kimsesiz üşüyorsundur, demiş. Alev ona doğru eğilmiş. Bütün inancımız bundan ibaret, der Erkor Usta.",
        ],
    },
    Page {
        title: ["The One Law", "Tek Yasa"],
        text: [
            "Otana lit a stick from Alaz and the flame was no smaller. She lit a hundred and it was brighter. From this comes our one law, cut over the door: fire given is not lost, fire kept is. I asked why we lock the door, then. I swept ash for a week.",
            "Otana Alaz'dan bir çırpı yakmış, alev küçülmemiş. Yüz çırpı yakmış, alev büyümüş. Tek yasamız buradan gelir, kapının üstüne kazılı: Verilen ateş eksilmez, saklanan söner. O zaman kapıyı niye kilitliyoruz, dedim. Bir hafta kül süpürdüm.",
        ],
    },
    Page {
        title: ["Five Who Came", "Gelen Beşler"],
        text: [
            "Five great beasts saw the light and came to it from the five ends of the land: one of moss, one of ice, one of sand, one of deep water and one of smoke. The people ran. Otana moved over to make room.",
            "Beş büyük yaratık ışığı görüp diyarın beş ucundan gelmiş: biri yosundan, biri buzdan, biri kumdan, biri derin sudan, biri dumandan. Herkes kaçmış. Otana yer açmak için kenara kaymış.",
        ],
    },
    Page {
        title: ["What Yosgar Carried", "Yosgar'ın Taşıdığı"],
        text: [
            "Each of the five was given one ember to carry home. Yosgar had no hands, so he held his under his tongue the whole way and never once spoke. That is why the woods are quiet, and why he hums when he sleeps.",
            "Beşinin her birine evine götürsün diye birer köz verilmiş. Yosgar'ın eli yokmuş, közü yol boyu dilinin altında tutmuş, tek söz etmemiş. Koru bu yüzden sessizdir, Yosgar da bu yüzden uykusunda mırıldanır.",
        ],
    },
    Page {
        title: ["How Yarpak Grew", "Yarpak Nasıl Büyüdü"],
        text: [
            "He buried the ember in bare rock and lay down on it like a hen. In spring there was a leaf. The people laughed: so much dragon for so little leaf. Yarpak means leaf. Nobody laughs at it now, you can walk nine days and not see the end.",
            "Közü çıplak kayaya gömmüş, tavuk gibi üstüne yatmış. Bahara bir yaprak çıkmış. Bunca ejdere bir yaprak, diye gülmüşler. Adı oradan gelir. Şimdi gülen yok, dokuz gün yürüsen sonunu göremezsin.",
        ],
    },
    Page {
        title: ["The Tamga", "Tamga"],
        text: [
            "To join the Alazar you press your palm on warm stone beside the paw of a hatchling. Both leave a mark. The mark is called a tamga, and it does not mean you own the dragon. Mine is a bit crooked. My hatchling sneezed.",
            "Alazar'a katılırken avucunu sıcak taşa, bir yavrunun pençesinin yanına basarsın. İkiniz de iz bırakırsınız. O ize tamga denir, ejder senindir demek değildir. Benimki biraz eğri. Yavrum hapşırdı.",
        ],
    },
    Page {
        title: ["Slimes Are Not Beasts", "Balçıklar Hayvan Değil"],
        text: [
            "Lesson of the day: a slime is rain that fell on a warm place and did not want to leave. It means no harm. It only wants to be near the fire in you, and it is very bad at hugging.",
            "Günün dersi: Balçık, ılık yere düşüp gitmek istemeyen yağmurdur. Kötülüğü yok. Yalnızca içindeki ateşe yakın olmak ister, sarılmayı da hiç beceremez.",
        ],
    },
    Page {
        title: ["The Goblin Market", "Goblin Pazarı"],
        text: [
            "We used to trade with the goblins every new moon. They gave mushrooms and gossip, we gave lamp oil. They count in threes and cheat in twos. The old goblin at the scales gave me a whistle and told me it calls no one. She was right.",
            "Her yeni ayda goblinlerle alışveriş ederdik. Onlar mantar ve dedikodu verirdi, biz kandil yağı. Üçer sayar, ikişer kandırırlar. Terazinin başındaki yaşlı goblin bana bir düdük verdi, kimseyi çağırmaz dedi. Doğruymuş.",
        ],
    },
    Page {
        title: ["Winter Comes Twice", "Kış İki Kez Geldi"],
        text: [
            "The snow melted, and then it came again. The old ones looked at each other over the soup. Master Erkor went down to the locked room where the great hearth is, and when he came back up he asked me to stop writing for a day. I did not.",
            "Kar eridi, sonra yeniden yağdı. Yaşlılar çorbanın üstünden birbirine baktı. Erkor Usta büyük ocağın olduğu kilitli odaya indi, çıkınca bana bir gün yazma dedi. Yazdım.",
        ],
    },
    Page {
        title: ["The Flame Is Smaller", "Alev Küçülmüş"],
        text: [
            "I have seen it through the keyhole. Alaz, the first flame, brought down from its hill to be safe with us. In the songs it is as tall as a pine. It is as tall as me, and I am not tall.",
            "Anahtar deliğinden gördüm. Alaz, ilk alev, yanımızda güvende olsun diye tepesinden indirilmiş. Türkülerde çam boyundadır. Oysa benim boyumda, ben de uzun değilim.",
        ],
    },
    Page {
        title: ["The Long Table", "Uzun Masa"],
        text: [
            "The council sat three nights. I poured the tea. One said: burn more wood. One said: pray. Erkor said: five embers were lent out, long ago. The room went as still as Yarpak. A loan, he said, can be called back.",
            "Kurul üç gece oturdu. Çayları ben doldurdum. Biri daha çok odun yakalım dedi. Biri yakaralım dedi. Erkor, beş köz vaktiyle ödünç verildi, dedi. Oda Yarpak gibi sustu. Ödünç geri istenir, dedi.",
        ],
    },
    Page {
        title: ["Who Would Ask Them", "Onlardan Kim İster"],
        text: [
            "No one at the table wanted to stand before the five and ask. So they chose the one the others trusted: Kulhan, the dragon of smoke, who lets children slide down his neck. He listened to the end. He asked only: will it save them? He meant us.",
            "Masadakilerden hiçbiri beşlerin karşısına çıkıp istemeye niyetli değildi. Ötekilerin güvendiğini seçtiler: Kulhan'ı, çocukları boynundan kaydıran duman ejderini. Sonuna dek dinledi. Tek şey sordu: Onları kurtarır mı? Bizi diyordu.",
        ],
    },
    Page {
        title: ["Alkor Packs a Bag", "Alkor Heybesini Topluyor"],
        text: [
            "Alkor shares a tamga with Kulhan and will ride with him. She packed one blanket, one pot and nine boiled eggs. I said that is not much for a journey to the five ends of the land. She said they would be home before the eggs went bad.",
            "Alkor, Kulhan'la aynı tamgayı taşır, onunla gidecek. Heybesine bir yorgan, bir tencere, dokuz haşlanmış yumurta koydu. Diyarın beş ucu için az değil mi, dedim. Yumurtalar bozulmadan döneriz, dedi.",
        ],
    },
    Page {
        title: ["Yosgar Opens His Mouth", "Yosgar Ağzını Açıyor"],
        text: [
            "I was there. Kulhan asked, and old Yosgar looked at him a long time, then dug up the ember himself and gave it. He tried to say something after. All that came out was moss.",
            "Oradaydım. Kulhan istedi, yaşlı Yosgar ona uzun uzun baktı, sonra közü kendisi kazıp verdi. Ardından bir şey söylemek istedi. Ağzından yalnızca yosun çıktı.",
        ],
    },
    Page {
        title: ["The Woods Forget", "Koru Unutuyor"],
        text: [
            "The trees near his den have no names for us any more. Birds I have fed for years flew at my eyes. When a wood loses its ember it does not die. It forgets who its friends are. Then it goes on growing.",
            "İnine yakın ağaçlar artık bizi tanımıyor. Yıllardır yem verdiğim kuşlar gözlerime saldırdı. Közünü yitiren koru ölmez. Dostlarını unutur. Sonra da büyümeyi sürdürür.",
        ],
    },
    Page {
        title: ["The Last New Moon", "Son Yeni Ay"],
        text: [
            "I went to the goblin market alone with the lamp oil. They came out of the trees with knives and did not know me. The old one from the scales was in front. I blew the whistle. She stopped, just for a breath, as if someone had called her.",
            "Goblin pazarına kandil yağıyla tek başıma gittim. Ağaçların arasından bıçaklarla çıktılar, beni tanımadılar. Terazideki yaşlı goblin en öndeydi. Düdüğü çaldım. Bir soluk kadar durdu, sanki biri onu çağırmıştı.",
        ],
    },
    Page {
        title: ["What Falls Out of Them", "İçlerinden Düşen"],
        text: [
            "I had to fight today. When the slime fell apart there was a tiny ember in it, warm as a fresh egg. There is one in all of them. They are not made of evil. They are made of what the land dropped when it was robbed.",
            "Bugün dövüşmek zorunda kaldım. Balçık dağılınca içinden minik bir köz çıktı, taze yumurta gibi ılıktı. Hepsinde var. Kötülükten yapılmamışlar. Diyar soyulurken yere ne döküldüyse ondan yapılmışlar.",
        ],
    },
    Page {
        title: ["The Eggs Went Bad", "Yumurtalar Bozuldu"],
        text: [
            "It has been a season. No word from Alkor. The flame behind the door jumped up last night, and everyone cheered, and it was smaller again by morning. Only I seem to have noticed. I am the one who sweeps the ash.",
            "Bir mevsim geçti. Alkor'dan haber yok. Kapının ardındaki alev dün gece bir sıçradı, herkes sevindi, sabaha yine küçülmüştü. Bir tek ben gördüm galiba. Külü süpüren benim.",
        ],
    },
    Page {
        title: ["A Question for Erkor", "Erkor'a Bir Soru"],
        text: [
            "I said: Master, the law says fire kept is lost. We have kept it behind a door for two hundred years. He did not send me to sweep. He sat down on the stairs like an old man, which I had not known he was.",
            "Usta, dedim, yasa saklanan söner diyor. Biz onu iki yüz yıldır kapı ardında saklıyoruz. Bu kez beni süpürmeye yollamadı. Yaşlı bir adam gibi merdivene çöktü. Yaşlı olduğunu bilmiyordum.",
        ],
    },
    Page {
        title: ["The Red Evening", "Kızıl Akşam"],
        text: [
            "The sky over the far mountains has been red since noon, and it is not the sun. The hatchlings are all looking the same way. Erkor has unlocked the door. It is the first time I have seen it open, and there is nobody guarding it.",
            "Uzak dağların üstü öğleden beri kızıl, güneşten de değil. Yavruların hepsi aynı yöne bakıyor. Erkor kapının kilidini açtı. İlk kez açık görüyorum, başında bekleyen de yok.",
        ],
    },
    Page {
        title: ["Why I Tear My Book", "Defterimi Niye Yırtıyorum"],
        text: [
            "They want the story told one way: a good order, a wicked dragon. I have heard them practise it. So I am tearing out my pages and leaving them where only someone who walks far, and stoops, will find them. If you are reading this, thank you for stooping.",
            "Hikâyeyi tek türlü anlatmak istiyorlar: İyi bir ocak, kötü bir ejder. Prova ederken duydum. Ben de sayfalarımı yırtıp uzağa yürüyenin, eğilip bakanın bulacağı yerlere bırakıyorum. Bunu okuyorsan, eğildiğin için sağ ol.",
        ],
    },
    Page {
        title: ["Ardil's Last Page", "Ardil'in Son Sayfası"],
        text: [
            "I will follow the embers and gather what others wrote: the snow watch, the grave carver, the captain. If I do not come back, someone should hum near Yosgar's den now and then. He used to like it. He may still.",
            "Közlerin izinden gidip başkalarının yazdıklarını toplayacağım: Kar nöbetçisinin, mezar oymacısının, kaptanın. Dönmezsem biri arada bir Yosgar'ın ininin yanında mırıldansın. Eskiden severdi. Belki hâlâ sever.",
        ],
    },
];
