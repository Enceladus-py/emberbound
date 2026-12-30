# Naming: the ALAZ lexicon

The game is **Alazar: Dragon of Embers**, *Alazar* for short: "those of the flame", from *alaz*, Turkish for
"flame". **Alaz** alone is the first flame of its story.
Every hero, dragon, realm, boss and currency has an original name: an invented
word built from Turkic roots, so it sounds Turkic and carries meaning, but is
our own, unique, searchable and easy to say in English. Signed off in issue #79.

The names live in one place in code, the lexicon
(`crates/domain/src/lexicon/table.rs`). Names not yet in the game (heroes,
dragons, realms and currencies from the v0.2 issues) join it as their screens
land.

## Rules

- Coin new words from Turkic roots (old or modern) plus a sound that fits the
  character. Strong real words are fine (Alaz, Kut, Ocak); invented ones are
  preferred for characters.
- Short (2-3 syllables), readable in English, unique enough to search for.
- **Plain letters only in names:** no ç, ğ, ı, ö, ş, ü, so anyone can say and
  type them (the roots may use them). A unit test enforces this.
- **Proper nouns** are the same in every language, with a short English gloss
  where helpful ("Kivo, the spark hatchling").
- **Common UI words** (Play, Settings, Health...) are translated per language.
  One word for one thing: in Turkish a run is a "tur" and gear is "ekipman".
- The repository, crates (`emberbound_*`) and save keys (`emberbound.*`) keep
  their original names, so existing saves still load.

## Lexicon

**Game:** **Alazar**. Store title *Alazar: Dragon of Embers*.
**The first flame:** **Alaz** (flame).
**The hero's order:** the **Alazar**, "those of the flame" (from *alaz*).

Lore line: *Tamrin, last of the Alazar, and her hatchling Kivo against the
elder dragons of Alaz.*

### Heroes (#60)

| Working name | Name | Built from | In game |
|---|---|---|---|
| Wyrmwarden (sword, current hero) | **Tamrin** | *tamga* (seal): "the sealed one", bound to her dragon | yes |
| Ashblade Duelist | **Yildra** | *yıldırım* (lightning): "the lightning-quick" | |
| Emberseer (mage) | **Odhan** | *od* (fire) + *han* (lord): "fire-lord" | |
| Thornwood Ranger (archer) | **Tozgun** | *toz* (dust) + *gün*: "the dust-runner" | |
| Bastion (shield) | **Taskurt** | *taş* (stone) + *kurt* (wolf): "stonewolf" | |
| Wyrmcaller (dragon priestess) | **Evrenya** | *evren* (dragon): "dragon-daughter" | |

### Dragon friends (#61)

| Working name | Name | Built from | In game |
|---|---|---|---|
| Cinder (current) | **Kivo** | *kıvılcım* (spark): the spark hatchling | yes |
| Rime (frost) | **Ayazel** | *ayaz* (frost) + *el*: "frost-wing" | |
| Volta (storm) | **Simrek** | *şimşek* (lightning) | |
| Mossback (earth) | **Ormak** | *orman* (forest): "the forest-back" | |
| Umbra (shadow) | **Karanu** | *karanlık* (darkness) | |
| Aurelion (radiant) | **Kunay** | *kün* (sun) + *ay* (moon): "sun-and-moon" | |

### Realms (#62)

| Working name | Name | Built from |
|---|---|---|
| Emberwood Vale (current) | **Yarpak Woods** | *yaprak* (leaf) |
| Frostfang Tundra | **Buzkar** | *buz* (ice) + *kar* (snow) |
| Sunscar Dunes | **Kumsar** | *kum* (sand) |
| Drowned Marsh | **Sazkara** | *saz* (reeds) + *kara* (dark) |
| Ashen Caldera | **Kulzar** | *kül* (ash) |

### Elder dragons

Only Yosgar, Buzhan and Kulhan are dragons; Sahrak is a serpent and Yedra a
hydra. Any text that speaks of bosses in general says "boss" (Turkish "boss",
"bosslar"), never "dragon" or "elder".

Each keeps its old title as an epithet, translated per language
("Yosgar, the Moss Wyrm" / "Yosgar, Yosun Ejderi").

| Epithet | Name | Built from | In game |
|---|---|---|---|
| the Moss Wyrm | **Yosgar** | *yosun* (moss) | yes |
| the Frost Drake | **Buzhan** | *buz* (ice) + *han*: "the ice lord" | yes |
| the Sand Serpent (new) | **Sahrak** | *sahra* (desert) | yes (Kumsar's last boss) |
| the Hydra (new) | **Yedra** | *yedi* (seven), after the seven-headed dragons of folk tales | |
| the Ashen Tyrant | **Kulhan** | *kül* (ash) + *han*: "the ash lord" | yes |

### Monsters of Buzkar (#191)

The lesser monsters keep a plain description after their coined name, which
is the same in every language ("Kirak Slime" / "Kirak Balçığı").

| Working name | Name | Built from | In game |
|---|---|---|---|
| Frost slime | **Kirak** Slime | *kırağı* (hoarfrost) | yes |
| Ice bat | **Yelbuz** Bat | *yel* (wind) + *buz* (ice): "the ice-wind" | yes |
| Yeti brute | **Iriboz** Brute | *iri* (huge) + *boz* (grey): "the great grey one" | yes |
| Snow wolf | **Karbori** Wolf | *kar* (snow) + *böri* (wolf, Old Turkic): "snow-wolf" | yes |

### Monsters of Kumsar (#193)

Like Buzkar's, each keeps a plain description after its coined name
("Agrep Scorpion" / "Agrep Akrebi").

| Working name | Name | Built from | In game |
|---|---|---|---|
| Scarab | **Kumbit** Scarab | *kum* (sand) + *bit* (mite): "the sand-mite", tiny and many | yes |
| Mummy archer | **Kefnok** Archer | *kefen* (shroud) + *ok* (arrow): "the shrouded arrow" | yes |
| Dune scorpion | **Agrep** Scorpion | *ağu* (venom, Old Turkic) + *akrep* (scorpion): "the venom-scorpion" | yes |
| Sand wurm | **Gomul** Wurm | *gömül-* (to be buried): "the buried one" | yes |

### Monsters of Sazkara (#194)

Like Kumsar's, each keeps a plain description after its coined name
("Emsul Leech" / "Emsul Sülüğü").

| Working name | Name | Built from | In game |
|---|---|---|---|
| Bog toad | **Batbak** Toad | *bat-* (to sink) + *baka* (frog, Old Turkic): "the sunken frog" | yes |
| Leech | **Emsul** Leech | *em-* (to suck) + *sülük* (leech): "the sucking leech" | yes |
| Drowned knight | **Bogalp** Knight | *boğ-* (to drown) + *alp* (warrior): "the drowned warrior" | yes |
| Will-o'-wisp | **Sonyan** Wisp | *sön-* (to go out) + *yan-* (to flare up): "goes out and flares up" | yes |

### Monsters of Kulzar (#195)

Like Sazkara's, each keeps a plain description after its coined name
("Odcin Imp" / "Odcin Cini").

| Working name | Name | Built from | In game |
|---|---|---|---|
| Magma slime | **Kizgun** Slime | *kızgın* (red-hot): "the red-hot one", which splits in two when it dies | yes |
| Imp | **Odcin** Imp | *od* (fire) + *cin* (jinn): "the fire-jinn", a little fire spirit that blinks away | yes |
| Obsidian golem | **Karkaya** Golem | *kara* (black) + *kaya* (rock): "the black rock" | yes |
| Ash wraith | **Kulyel** Wraith | *kül* (ash) + *yel* (wind): "the ash-wind", which drifts through anything | yes |

### Newer monsters, two a realm (#598)

| Working name | Realm | Name | Built from | In game |
|---|---|---|---|---|
| Boar | Yarpak | **Aziban** Boar | *azı* (tusk) + *yaban* (wild): "the tusked wild one" | yes |
| Goblin drummer | Yarpak | **Davcin** Drummer | *davul* (drum) + *cin* (jinn): "the drum-jinn" | yes |
| Icicle thrower | Buzkar | **Buzatan** Imp | *buz* (ice) + *atan* (thrower): "the ice-thrower" | yes |
| Frost sprite | Buzkar | **Ayazper** Sprite | *ayaz* (frost) + *peri* (fairy): "the frost-fairy" | yes |
| Vulture | Kumsar | **Leskan** Vulture | *leş* (carrion) + *kanat* (wing): "the carrion-wing" | yes |
| Bursting beetle | Kumsar | **Patbit** Beetle | *patla-* (to burst) + *bit* (mite, as in Kumbit): "the bursting mite" | yes |
| Mosquito | Sazkara | **Vizkan** Mosquito | *vız* (buzz) + *kan* (blood): "buzz-blood" | yes |
| Crocodile | Sazkara | **Batdis** Crocodile | *batak* (bog) + *diş* (tooth): "the bog-tooth" | yes |
| Ember hound | Kulzar | **Korit** Hound | *kor* (ember) + *it* (dog): "the ember-dog" | yes |
| Cinder bomb | Kulzar | **Kulpat** Cinder | *kül* (ash) + *patla-* (to burst): "the bursting ash" | yes |

### Bosses of Buzkar (#192)

Buzkar's own boss chain: the Yeti chieftain, the Frost shaman and Buzhan's
true form. Like the elders, each boss's name is the same in every language
and its epithet is translated ("Bozbek, the Yeti Chieftain" / "Bozbek, Yeti
Beyi"). Buzhan keeps his name in his true form, the elder met in Yarpak
Woods, and takes an epithet of his home.

| Working name | Name | Epithet (EN / TR) | Built from | In game |
|---|---|---|---|---|
| Yeti chieftain | **Bozbek** | the Yeti Chieftain / Yeti Beyi | *boz* (grey) + *bek* (Old Turkic *beg*, chief): "the grey chief", lord of the Iriboz | yes |
| Frost shaman | **Kamayaz** | the Frost Shaman / Ayaz Kamı | *kam* (shaman, Old Turkic) + *ayaz* (frost): "the frost shaman", who calls the Karbori wolves | yes |
| Buzhan's true form | **Buzhan** | the Lord of Buzkar / Buzkar'ın Hanı | the elder's own name (*buz* + *han*, "the ice lord"), at home in Buzkar | yes |

### Bosses of Sazkara (#194)

Sazkara's own chain, four bosses long: the Drowned captain, the Bog witch,
the Leech mother and last Yedra, the Hydra. As in Buzkar, each name is the
same in every language and its epithet is translated ("Puskara, the Bog
Witch" / "Puskara, Bataklık Cadısı").

| Working name | Name | Epithet (EN / TR) | Built from | In game |
|---|---|---|---|---|
| Drowned captain | **Bogbas** | the Drowned Captain / Boğulmuş Kaptan | *boğ-* (to drown) + *baş* (head, chief): "the drowned chief", captain of the Bogalp knights | yes |
| Bog witch | **Puskara** | the Bog Witch / Bataklık Cadısı | *pus* (fog, mist) + *kara* (dark): "the dark mist" she veils the marsh in | yes |
| Leech mother | **Emsana** | the Leech Mother / Sülük Ana | *em-* (to suck, as in Emsul) + *ana* (mother): "the sucking mother", mother of the Emsul leeches | yes |
| Hydra | **Yedra** | the Hydra / Hidra | *yedi* (seven) + *ejderha* (dragon): "the seven-dragon", the many-headed serpent of the deep marsh, whose heads grow back | yes |

### Bosses of Kumsar (#193)

Kumsar's own chain: the Scorpion queen, the Tomb guardian and last Sahrak,
the Sand Serpent, whose name was coined with the elders'. As in Buzkar,
each name is the same in every language and its epithet is translated
("Sinbek, the Tomb Guardian" / "Sinbek, Mezar Bekçisi").

| Working name | Name | Epithet (EN / TR) | Built from | In game |
|---|---|---|---|---|
| Scorpion queen | **Akratun** | the Scorpion Queen / Akrep Kraliçesi | *akrep* (scorpion) + *hatun* (lady, queen): "the scorpion lady", mother of the Agrep scorpions | yes |
| Tomb guardian | **Sinbek** | the Tomb Guardian / Mezar Bekçisi | *sın* (tomb, grave figure, Old Turkic) + *bek-* (to guard, as in *bekçi*): "the tomb-guard", a stone sentinel of the old graves | yes |
| Sand serpent | **Sahrak** | the Sand Serpent / Kum Yılanı | *sahra* (desert): coined with the elders (above) | yes |

### Bosses of Kulzar (#195)

Kulzar's own chain, the gauntlet at the end of the game, five steps long:
the Obsidian colossus, the Imp lord, the Ash wraith queen, the elders'
rematch (Yosgar, Buzhan and Sahrak at once, under their own names and
epithets) and last Kulhan's true form. As in Buzkar, each name is the same
in every language and its epithet is translated ("Yeltun, the Ash Wraith
Queen" / "Yeltun, Hortlak Kraliçesi"). Kulhan keeps his name in his true
form, the elder met in Yarpak Woods, and takes an epithet of his home.

| Working name | Name | Epithet (EN / TR) | Built from | In game |
|---|---|---|---|---|
| Obsidian colossus | **Kordag** | the Obsidian Colossus / Obsidyen Dev | *kor* (ember) + *dağ* (mountain): "the ember mountain", a hill of black glass whose slams split the ground to the lava beneath; lord of the Karkaya golems | yes |
| Imp lord | **Cinkagan** | the Imp Lord / Cin Beyi | *cin* (jinn, as in Odcin) + *kağan* (khagan): "the jinn khagan", who steps between portals with his Odcin imps | yes |
| Ash wraith queen | **Yeltun** | the Ash Wraith Queen / Hortlak Kraliçesi | *yel* (wind, as in Kulyel) + *hatun* (lady, queen): "the wind lady", queen of the Kulyel wraiths, who sweeps gales of burning ash | yes |
| The elders' rematch | **Yosgar**, **Buzhan**, **Sahrak** | their own (above) | the elders, met again all at once | yes |
| Kulhan's true form | **Kulhan** | the Ash Lord / Kül Hanı | the elder's own name (*kül* + *han*, "the ash lord"), at home in Kulzar | yes |

### People of the scrolls (#548)

Met only in the lore scrolls (`crates/domain/src/lexicon/scrolls/`).

| Name | Built from | Who |
|---|---|---|
| **Otana** | *od/ot* (fire) + *ana* (mother) | the first to sit beside the flame |
| **Ardil** | *ardıl* (the one who comes after) | the novice who gathers the scrolls; Yarpak's voice |
| **Erkor** | *er* (man) + *kor* (ember) | the last master of the Alazar |
| **Alkor** | *al* (red) + *kor* (ember) | Kulhan's rider |
| **Karsin** | *kar* (snow) | the snow watch's letter writer; Buzkar's voice |
| **Sarkit** | *sarkıt* (icicle) | the old hand of the snow watch |
| **Oyman** | *oy-* (to carve) | the grave carver; Kumsar's voice |

The story they tell: the first flame, Alaz, lent five embers to five keepers.
The Alazar locked it away and it dimmed; they sent Kulhan to call the embers
back; robbed lands forgot their friends (the monsters, whose embers are what
the slain drop). Kulhan swallowed the mixed fire to return it, burned Kulzar,
and shaped what he could into six eggs, the dragon friends. New lore keeps to it.

### What the dragon eats (#567)

Common phrases, translated (EN / TR). Meals: Splitting breath / Bölünen soluk
(slime), Echoing breath / Yankılı soluk (bat), Thieving breath / Hırsız soluk
(goblin), Elder breath / Ulu soluk (wyrmling). Mixes: Cloudburst / Sağanak,
Sticky fingers / Yapışkan eller, Molten rain / Erimiş yağmur, Night market /
Gece pazarı, Dusk curse / Alacakaranlık laneti, Hoard fever / Define ateşi.

Buzkar. Meals: Rime breath / Kırağılı soluk, Shattering breath / Çatlayan soluk, Pack
breath / Sürü soluğu, Avalanche breath / Çığ soluğu. Mixes: Hailstorm / Dolu fırtınası,
Cold hunt / Soğuk av, Deep winter / Kara kış, White wind / Ak yel, Icefall / Buz çöküşü,
Blizzard / Tipi.

Kumsar. Meals: Swarming breath / Kaynaşan soluk, Venomous breath / Zehirli soluk,
Piercing breath / Delici soluk, Devouring breath / Yutan soluk. Mixes: Plague / Salgın,
Arrow storm / Ok yağmuru, Sandstorm / Kum fırtınası, Cursed tomb / Lanetli mezar, Deep
sting / Derin iğne, Buried spear / Gömülü mızrak.

Sazkara. Meals: Mire breath / Balçık soluğu, Bleeding breath / Kanatan soluk, Iron
breath / Demir soluk, Ghostlight breath / Hayalet soluk. Mixes: Black water / Kara su,
Sunken anchor / Batık çapa, Marsh light / Bataklık ışığı, Open wound / Açık yara, Soul
thirst / Can susuzluğu, Drowned host / Boğulmuş ordu.

Kulzar. Meals: Erupting breath / Püsküren soluk, Gleeful breath / Şen soluk, Stone
breath / Taş soluk, Withering breath / Solduran soluk. Mixes: Burning laughter / Yanan
kahkaha, Lava flow / Lav akışı, Falling ash / Yağan kül, Forge fury / Ocak öfkesi, Dark
bargain / Karanlık pazarlık, Gravestone / Mezar taşı.

### The wild herd (#633)

**Yılkı** is the herd of horses left to run wild on the steppe. English says
*wild herd*.

### The balbal (#627)

**Balbal** is the carved stone the old Turks set for the fallen; it keeps its
name in English too. What rises there is *your shade* / *gölgen*.

### Grudge elites (#559)

The names the monster that struck the hero down may come back under, the same
in every language, before its kind ("Kindar the Karbori Wolf" / "Kindar,
Karbori Kurdu").

| Name | Built from |
|---|---|
| **Kindar** | *kin* (grudge) + *-dar* (holder): "the grudge-holder" |
| **Unutmaz** | *unut-* (to forget): "does not forget" |
| **Kankor** | *kan* (blood) + *kor* (ember) |
| **Izbul** | *iz* (trail) + *bul-* (to find): "finds the trail" |
| **Dishan** | *diş* (tooth) + *han*: "the fang lord" |
| **Penkan** | *pençe* (claw) + *kan* (blood) |
| **Hincar** | *hınç* (rancour) + *-ar* |
| **Yaralp** | *yara* (wound) + *alp* (warrior) |
| **Dinmez** | *din-* (to die down): "never dies down" |
| **Kovgun** | *kov-* (to chase) |
| **Donbek** | *dön-* (to return) + *bek* (chief): "the chief who returns" |
| **Azgur** | *azgın* (fierce) + *gür* (strong) |

### The goblin merchant (#558)

No name of their own: "Goblin trader" / "Goblin tüccar". The goblins traded
with people once; they "count in threes and cheat in twos", and what this one
says plays on it.

### Systems and currencies

| Working name | Name | Built from | In game |
|---|---|---|---|
| Boons | **Kut** | heaven-given blessing | yes |
| Gold (#64) | **Altun** | gold (Old Turkic) | |
| Dragon Scales (premium) | **Pul** | both "scale" and "coin" | |
| The Forge | **Ocak** | hearth/forge; also the menu's fire (#59) | yes (TR; EN "Forge") |
| Spark bowl (#650) | EN Spark bowl, TR Kıvılcım çanağı | common nouns, translated; what the dragons play with; "hearts" are TR "kalp" | |
| Ember vale (#650) | EN Ember vale, TR Köz vadisi | common nouns, translated; where the spark bowl leads and the player flies the dragon; Kivo's own area there | |
| The other dragons' areas | EN Frozen lake, Storm steppe, Moss glade, Shadow marsh, Sun and moon dunes; TR Donmuş göl, Fırtına bozkırı, Yosunlu açıklık, Gölge sazlığı, Güneş ve ay kumulları | common nouns, translated; where Ayazel, Simrek, Ormak, Karanu and Kunay fly, each by what their name means | |
| The camp's places (#649) | EN The hearth, Dragon meadow, Bazaar, Old stones; TR Ocak başı, Ejder otlağı, Pazar yeri, Eski taşlar | common nouns, translated; the old stones are balbals, as in the undercity | |
| Wyrmwarden's Pact (#76) | **Tamga Pact** | clan seal; echoes Tamrin | |
| In-run embers (XP) | EN "embers", TR "köz" | common noun, translated | yes |
| Achievements (#141) | EN "Achievements", TR "Başarımlar" | common noun, translated; each achievement's name is translated too | yes |
| Gear (#138) | EN Ring, Amulet, Boots, Bracers; TR Yüzük, Tılsım, Çizme, Bileklik | common nouns, translated; each item's name is translated too (the Alazar Signet keeps the order's name) | yes |

### Synergies (run variety)

Sets of kuts that, held together, awaken a power. Each synergy's name is a
common phrase, translated (EN / TR), in the tone of the kuts it joins: fire,
the hearth, the sky and the old omens of the steppe.

| Synergy | EN | TR | Kuts | Meaning |
|---|---|---|---|---|
| CometTrail | Comet Trail | Kuyrukluyıldız | Fleetfoot, Wingbeat, Ember Wake | a "tailed star", the omen that falls where the hero lands |
| Bloodmoon | Blood Moon | Kızıl Ay | Keen Eye, Sanguine Edge | the red moon of the war omens; crits leap on |
| Dragonstorm | Dragonstorm | Ejder Fırtınası | Ember Heart, Stoked Flame, Twin Flame | the dragon's fire grown into a storm |
| BrambleFortress | Bramble Fortress | Diken Kale | Thornhide, Scalemail | a keep of thorns: hit it and it bites back |
| PyreReborn | Pyre Reborn | Közden Doğuş | Phoenix Feather, Kindling | "birth from the embers": a second rising |
| EmberHarvest | Ember Harvest | Köz Hasadı | Lodestone, Ember Tithe | the embers reaped from afar |
| WildfireCrown | Wildfire Crown | Yangın Tacı | Wildfire, Molten Heart | a crown of fire on the slain |
| Tidebreaker | Tidebreaker | Dalgakıran | Crescent Wave, Long Reach (twice) | the breakwater; waves of light come often |
| HearthAndHome | Hearth and Home | Ocak ve Yurt | Hearthkeeper, Alazar's Vigor | the hearth (*ocak*) and the homeland (*yurt*) |
| LastLight | Last Light | Son Işık | Last Stand, Fervor | the last light before dark: blows come fast |

## Name check

First pass, 2026-11-29, by web search. The formal trademark searches still
have to be done before launch.

| Check | Result |
|---|---|
| Games called "Alaz" on Google Play, the App Store, Steam | None found. Closest titles: *Alaa: Mogus Must Die* (Steam, Yakut mythology action game) and *Almazy* (Steam puzzle game); neither is a conflict. |
| "Alaz: Dragon Bond" | No game found. **Note:** *Dragonbond: Lords of Vaala* (2022 board game) uses "Dragonbond" in its title; consider the overlap when finalising the store subtitle. |
| Second pass, 2026-12-27 | *ALAZ Horde Tower Defense* (LCN Studio) is on Google Play now: pixel art, a roguelike, the last fire of the world. "Dragon Bond" is close to *Dragonbound: Wings of Magic* and the *Dragonbond* games. So the store title is **Alazar: Dragon of Embers**, after the hero's order. No game called "Alazar" was found on Google Play, the App Store (US) or Steam. |
| Trademarks on "Alaz" | A Turkish woodworking company, Alaz Ahşap Teknolojileri, holds a US mark (TECHNOWOOD, display boards and frames). Different goods; no game or software mark found. |
| Hero and dragon names (Tamrin, Kivo, Yosgar, Buzhan, Kulhan) | No well-known characters or brands found with these names. |

Still to do before the store listing (v1.0):

- [ ] TÜRKPATENT search for "Alazar" (and "Alaz") in classes 9 (software) and 41 (entertainment).
- [ ] EUIPO (eSearch plus) and USPTO searches for the same classes.
- [ ] Re-check the stores for "Alazar" and the final subtitle right before submitting.
