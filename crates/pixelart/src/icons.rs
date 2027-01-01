//! The pictures on gear, menu buttons, the touch pad and boon cards: which
//! frame of their sheets shows each.

#[cfg(doc)]
use crate::SpriteId;

/// Pictures for the four places gear is worn. Frame `glyph as usize` of
/// [`SpriteId::GearGlyphs`] shows it. The art crate knows nothing about
/// gear; the UI maps each slot to its glyph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GearGlyph {
    /// A band with a stone set in it.
    Ring,
    /// A pendant on a chain.
    Amulet,
    /// A boot.
    Boots,
    /// A banded bracer.
    Bracers,
}

impl GearGlyph {
    pub const ALL: [GearGlyph; 4] =
        [GearGlyph::Ring, GearGlyph::Amulet, GearGlyph::Boots, GearGlyph::Bracers];
}

/// Pictures of single items of gear. Frame `icon as usize` of
/// [`SpriteId::GearIcons`] shows it. Like [`GearGlyph`], the art crate knows
/// nothing about gear; the UI maps each item to its picture. Three a place:
/// rings, then pendants, boots and bracers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GearIcon {
    /// A thin plain band.
    PlainBand,
    /// A band with a flame-shaped stone.
    FlameBand,
    /// A heavy signet with a square face marked with wings.
    WingedSignet,
    /// A fang hanging from a cord.
    FangCharm,
    /// A round medallion with a flame cut into it.
    HearthMedallion,
    /// A heart-shaped gem between two small wings.
    WingedHeart,
    /// A laced boot.
    LacedBoot,
    /// A boot with speed streaks behind its heel.
    StreakBoot,
    /// A boot with a wing on its shaft.
    WingedBoot,
    /// A plain bracer, riveted.
    RivetedBracer,
    /// A bracer with thorns along its edge.
    ThornBracer,
    /// A bracer with a jagged bolt across it.
    BoltBracer,
    // The wider armoury (#422).
    /// A thick plain band, riveted.
    IronBandIcon,
    /// A band carved from bone.
    BoneRingIcon,
    /// A band with a round stone.
    SilverRingIcon,
    /// A band with a bolt-shaped stone.
    StormRingIcon,
    /// A band set with a fang.
    FangRingIcon,
    /// A band in a ring of flame.
    BlazeRingIcon,
    /// A band with a slit-eyed stone.
    WyrmEyeIcon,
    /// A feather on a cord.
    FeatherCharmIcon,
    /// A round clay disc on a cord.
    ClayAmuletIcon,
    /// A small carved totem.
    SpiritTotemIcon,
    /// A crescent moon on a chain.
    MoonPendantIcon,
    /// A rayed sun on a chain.
    SunPendantIcon,
    /// A long dragon's tooth on a chain.
    DragonToothIcon,
    /// A bird with spread wings on a chain.
    PhoenixAmuletIcon,
    /// A worn boot with a patch.
    TravelerBootIcon,
    /// A low shoe with a thick sole.
    SoftSoleIcon,
    /// A tall wading boot.
    MarshWaderIcon,
    /// A light boot with a wrapped shaft.
    DuneRunnerIcon,
    /// A dark boot trailing smoke.
    ShadowTreadIcon,
    /// A plated boot.
    IronGreaveIcon,
    /// A boot with a bolt down its shaft.
    StormStriderIcon,
    /// A laced leather cuff.
    LeatherBracerIcon,
    /// A cuff of wrapped cord.
    CordWrapIcon,
    /// A cuff of overlapping scales.
    ScaleBracerIcon,
    /// A cuff with an arrow mark.
    HunterBracerIcon,
    /// A cuff with a red drop.
    BloodBracerIcon,
    /// A cuff with a shield mark.
    WardenBracerIcon,
    /// A heavy gauntlet, scorched.
    AshenGauntletIcon,
}

impl GearIcon {
    pub const ALL: [GearIcon; 40] = [
        GearIcon::PlainBand,
        GearIcon::FlameBand,
        GearIcon::WingedSignet,
        GearIcon::FangCharm,
        GearIcon::HearthMedallion,
        GearIcon::WingedHeart,
        GearIcon::LacedBoot,
        GearIcon::StreakBoot,
        GearIcon::WingedBoot,
        GearIcon::RivetedBracer,
        GearIcon::ThornBracer,
        GearIcon::BoltBracer,
        GearIcon::IronBandIcon,
        GearIcon::BoneRingIcon,
        GearIcon::SilverRingIcon,
        GearIcon::StormRingIcon,
        GearIcon::FangRingIcon,
        GearIcon::BlazeRingIcon,
        GearIcon::WyrmEyeIcon,
        GearIcon::FeatherCharmIcon,
        GearIcon::ClayAmuletIcon,
        GearIcon::SpiritTotemIcon,
        GearIcon::MoonPendantIcon,
        GearIcon::SunPendantIcon,
        GearIcon::DragonToothIcon,
        GearIcon::PhoenixAmuletIcon,
        GearIcon::TravelerBootIcon,
        GearIcon::SoftSoleIcon,
        GearIcon::MarshWaderIcon,
        GearIcon::DuneRunnerIcon,
        GearIcon::ShadowTreadIcon,
        GearIcon::IronGreaveIcon,
        GearIcon::StormStriderIcon,
        GearIcon::LeatherBracerIcon,
        GearIcon::CordWrapIcon,
        GearIcon::ScaleBracerIcon,
        GearIcon::HunterBracerIcon,
        GearIcon::BloodBracerIcon,
        GearIcon::WardenBracerIcon,
        GearIcon::AshenGauntletIcon,
    ];
}

/// Pictures for menu buttons, tabs and the HUD. Frame `icon as usize` of
/// [`SpriteId::UiIcons`] shows it. The art crate knows nothing about menus;
/// the UI picks the icon that fits each button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiIcon {
    /// A chevron pointing left.
    Back,
    /// A cog.
    Settings,
    /// A trophy cup.
    Records,
    /// An anvil with a hammer over it.
    Forge,
    /// A knight's great helm.
    Equipment,
    /// A tied pouch.
    Shop,
    /// A sun with rays.
    Daily,
    /// A solid triangle pointing right.
    Play,
    /// Two bars.
    Pause,
    /// A small skull.
    Kills,
    /// A round clock face with its hands.
    Clock,
    /// A dragon's head in profile, facing right.
    Dragon,
    /// A single dragon scale.
    Scales,
    /// A padlock.
    Lock,
    /// A tick.
    Check,
    /// Two arrows chasing each other round a circle.
    Reroll,
    /// A bold cross.
    Banish,
    /// A sword standing upright.
    Heroes,
    /// Two mountain peaks under snow.
    Realms,
    /// A small thin cross.
    Close,
    /// A five-pointed star.
    Star,
    /// A heart.
    Heart,
    /// A round flask with a cross on it: the Healing Draught (#421).
    PotionHeal,
    /// A squat jar with a shield on it: the Ember Shield.
    PotionShield,
    /// A tall thin vial with a wing: the Swiftfoot Tonic.
    PotionSwift,
    /// A flask with a flame on it: the Fury Flask.
    PotionFury,
    /// A horseshoe magnet: the Lodestone Dust.
    PotionMagnet,
    /// A crown of three points: the first of the day's ranking.
    Crown,
}

impl UiIcon {
    pub const ALL: [UiIcon; 28] = [
        UiIcon::Back,
        UiIcon::Settings,
        UiIcon::Records,
        UiIcon::Forge,
        UiIcon::Equipment,
        UiIcon::Shop,
        UiIcon::Daily,
        UiIcon::Play,
        UiIcon::Pause,
        UiIcon::Kills,
        UiIcon::Clock,
        UiIcon::Dragon,
        UiIcon::Scales,
        UiIcon::Lock,
        UiIcon::Check,
        UiIcon::Reroll,
        UiIcon::Banish,
        UiIcon::Heroes,
        UiIcon::Realms,
        UiIcon::Close,
        UiIcon::Star,
        UiIcon::Heart,
        UiIcon::PotionHeal,
        UiIcon::PotionShield,
        UiIcon::PotionSwift,
        UiIcon::PotionFury,
        UiIcon::PotionMagnet,
        UiIcon::Crown,
    ];
}

/// Pictures for the maps: who and what is on them. Frame `icon as usize` of
/// [`SpriteId::MapIcons`] shows it. The art crate knows nothing about runs;
/// the UI picks the icon for each objective, monster and place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MapIcon {
    /// The hero: an arrowhead pointing up, up and right, and right (flips
    /// give the other five ways).
    HeroUp,
    HeroUpRight,
    HeroRight,
    /// A plain chevron pointing the same three ways: the screen's edge
    /// pointers.
    ArrowUp,
    ArrowUpRight,
    ArrowRight,
    /// A small horned head.
    Monster,
    /// A dragon's head, burning.
    Boss,
    /// A golden crystal on its stone.
    Relic,
    /// A crowned monster.
    Elite,
    /// A target.
    Hunter,
    /// A flame in a ring of stones.
    Shrine,
    /// A brazier on a standing stone.
    Beacon,
    /// A glowing coal.
    Ember,
    /// A yurt: home.
    Home,
    /// A shield.
    Untouched,
    /// Two swords crossed.
    Frenzy,
    /// A four-pointed glint.
    Keen,
    /// A dragon's skull.
    Reckoning,
    /// Ember orbs.
    Embers,
    /// Two chevrons rising.
    Ascent,
    /// A banner.
    Cull,
    /// The tamga stone.
    Sprint,
    /// A skull with red eyes.
    Purge,
    /// A boot.
    Wander,
    /// A piece of a bronze mirror.
    Shard,
    /// A cage with an eagle's head in it.
    Cage,
    /// A chest in chains.
    Hoard,
    /// A cold flame.
    Wisp,
    /// A den with an hourglass in it: ground to hold.
    LairHold,
    /// A den with one great eye in it.
    LairGiant,
    /// A morsel in flight.
    LairRunaway,
    /// The wishing tree (#615).
    Wish,
    /// The balbal of the hero who fell last (#627).
    Balbal,
}

impl MapIcon {
    pub const ALL: [MapIcon; 34] = [
        MapIcon::HeroUp,
        MapIcon::HeroUpRight,
        MapIcon::HeroRight,
        MapIcon::ArrowUp,
        MapIcon::ArrowUpRight,
        MapIcon::ArrowRight,
        MapIcon::Monster,
        MapIcon::Boss,
        MapIcon::Relic,
        MapIcon::Elite,
        MapIcon::Hunter,
        MapIcon::Shrine,
        MapIcon::Beacon,
        MapIcon::Ember,
        MapIcon::Home,
        MapIcon::Untouched,
        MapIcon::Frenzy,
        MapIcon::Keen,
        MapIcon::Reckoning,
        MapIcon::Embers,
        MapIcon::Ascent,
        MapIcon::Cull,
        MapIcon::Sprint,
        MapIcon::Purge,
        MapIcon::Wander,
        MapIcon::Shard,
        MapIcon::Cage,
        MapIcon::Hoard,
        MapIcon::Wisp,
        MapIcon::LairHold,
        MapIcon::LairGiant,
        MapIcon::LairRunaway,
        MapIcon::Wish,
        MapIcon::Balbal,
    ];
}

/// Pictures for the touch pad's attack and special buttons. Frame
/// `glyph as usize` of [`SpriteId::PadGlyphs`] shows it. The UI picks one
/// for the weapon in hand and one for the hero's signature move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PadGlyph {
    Sword,
    Greatsword,
    Spear,
    Bow,
    Crossbow,
    Glaive,
    /// A staff crowned with an ember.
    EmberStaff,
    /// A book with a flame over it.
    FlameTome,
    /// A falling rock trailing fire.
    MeteorRod,
    /// Two daggers crossed.
    TwinDaggers,
    /// A long blade with a streak behind it.
    Katana,
    /// Three small knives fanned out.
    ThrowingKnives,
    /// A round shield with a mace behind it.
    ShieldMace,
    /// A warhammer with a heavy steel head.
    Warhammer,
    /// A halberd: an axe blade and a spike on a long haft.
    Halberd,
    /// A bone staff crowned by a small dragon skull.
    BoneStaff,
    /// A curved bone whistle with notes rising from it.
    DragonWhistle,
    /// A haft, a chain and a spiked ball.
    ChainFlail,
    /// Two chevrons: a dash.
    Dash,
    /// Violet chevrons with a crit star.
    Shadowstep,
    /// A ring of fire.
    FlameNova,
    /// A fan of arrows.
    VolleyRoll,
    /// A shield.
    Bulwark,
    /// Two rising chevrons.
    Rally,
}

impl PadGlyph {
    pub const ALL: [PadGlyph; 24] = [
        PadGlyph::Sword,
        PadGlyph::Greatsword,
        PadGlyph::Spear,
        PadGlyph::Bow,
        PadGlyph::Crossbow,
        PadGlyph::Glaive,
        PadGlyph::EmberStaff,
        PadGlyph::FlameTome,
        PadGlyph::MeteorRod,
        PadGlyph::TwinDaggers,
        PadGlyph::Katana,
        PadGlyph::ThrowingKnives,
        PadGlyph::ShieldMace,
        PadGlyph::Warhammer,
        PadGlyph::Halberd,
        PadGlyph::BoneStaff,
        PadGlyph::DragonWhistle,
        PadGlyph::ChainFlail,
        PadGlyph::Dash,
        PadGlyph::Shadowstep,
        PadGlyph::FlameNova,
        PadGlyph::VolleyRoll,
        PadGlyph::Bulwark,
        PadGlyph::Rally,
    ];
}

/// Pictures for boon cards. Frame `glyph as usize` of
/// [`SpriteId::BoonGlyphs`] shows it. The art crate knows nothing about
/// boons; the UI maps each boon to the glyph that fits it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoonGlyph {
    /// A sword with a glint on a whetstone.
    Whetstone,
    /// A shield with a heart on it.
    ShieldHeart,
    /// A winged boot.
    WingedBoot,
    /// A sharp eye.
    Eye,
    /// A heart made of flame.
    FlameHeart,
    /// A single dragon wing.
    Wing,
    /// A horseshoe magnet pulling embers.
    Magnet,
    /// Overlapping dragon scales.
    Scales,
    /// A wide crescent sweep.
    Crescent,
    /// A small campfire.
    Campfire,
    /// A sword with speed lines.
    QuickSword,
    /// A bellows puffing flame.
    Bellows,
    /// Burning footprints.
    FlameSteps,
    /// A thorny vine.
    Thorns,
    /// A blade dripping a blood drop.
    BloodBlade,
    /// A flying crescent wave of light.
    Wave,
    /// Two flames side by side.
    TwinFlames,
    /// A cracked shield, still standing.
    CrackedShield,
    /// A heart of cracked, glowing lava.
    MoltenHeart,
    /// A burning phoenix feather.
    Feather,
    /// A small pile of embers like coins.
    EmberPile,
    /// A skull wreathed in fire.
    BurningSkull,
    /// A hearth with a heart in its fire.
    Hearth,
    // Run variety: the newer kut's icons.
    /// A goblet brimming with blood.
    Chalice,
    /// A headsman's axe.
    Axe,
    /// A sword burning with low flames.
    BurningBlade,
    /// A fang of ice.
    FrostFang,
    /// A ring of embers around a flame.
    Halo,
    /// A falling star trailing fire.
    FallingStar,
    /// Three raking claw marks.
    ClawMarks,
    /// A dragon scale pierced by a spear.
    PiercedScale,
    /// A round buckler of embers.
    EmberShield,
    /// A forked lightning bolt.
    Lightning,
    /// A heart under a rising arrow.
    HeartArrow,
    /// A ram's curling horn.
    RamHorn,
    /// A falcon's hooked talons.
    Talon,
    /// A smith's anvil throwing sparks.
    Anvil,
    /// A dagger over a drop of blood.
    OathDagger,
    /// A whirlwind funnel.
    Whirlwind,
    /// Curling gusts of wind.
    Gust,
    /// A young tree with deep roots.
    Roots,
    /// A chest spilling embers.
    EmberChest,
    /// A cracked, glowing dragon egg.
    DragonEgg,
    /// A gout of fire blown sideways.
    FireBreath,
    /// A heart borne up on wings.
    WingedHeart,
    // Weapon evolutions: each its paired kut's picture, smaller, in rays.
    /// A sweeping crescent in a ring of dawn light (the Arc's evolution).
    EvolvedDawnblade,
    /// A keen eye in a ring of dawn light (the Thrust's evolution).
    EvolvedSkypiercer,
    /// A burning blade in a ring of dawn light (the Cone's evolution).
    EvolvedInfernoMaw,
    /// A falcon's talon in a ring of dawn light (the Projectile's evolution).
    EvolvedStormVolley,
    /// An ember halo in a ring of dawn light (the Orbit's evolution).
    EvolvedSunWheel,
    /// An anvil in a ring of dawn light (the Ground's evolution).
    EvolvedEarthshaker,
    /// A wing in a ring of dawn light (the Dash-cut's evolution).
    EvolvedShadowRend,
    /// A flame heart in a ring of dawn light (the Dragon Whistle's evolution).
    EvolvedElderBond,
    // The storm and frost kut's icons.
    /// A dark storm cloud with a forked bolt striking below it.
    Thunderhead,
    /// A small star of ice in a ring of frost.
    FrostNova,
}

impl BoonGlyph {
    pub const ALL: [BoonGlyph; 55] = [
        BoonGlyph::Whetstone,
        BoonGlyph::ShieldHeart,
        BoonGlyph::WingedBoot,
        BoonGlyph::Eye,
        BoonGlyph::FlameHeart,
        BoonGlyph::Wing,
        BoonGlyph::Magnet,
        BoonGlyph::Scales,
        BoonGlyph::Crescent,
        BoonGlyph::Campfire,
        BoonGlyph::QuickSword,
        BoonGlyph::Bellows,
        BoonGlyph::FlameSteps,
        BoonGlyph::Thorns,
        BoonGlyph::BloodBlade,
        BoonGlyph::Wave,
        BoonGlyph::TwinFlames,
        BoonGlyph::CrackedShield,
        BoonGlyph::MoltenHeart,
        BoonGlyph::Feather,
        BoonGlyph::EmberPile,
        BoonGlyph::BurningSkull,
        BoonGlyph::Hearth,
        BoonGlyph::Chalice,
        BoonGlyph::Axe,
        BoonGlyph::BurningBlade,
        BoonGlyph::FrostFang,
        BoonGlyph::Halo,
        BoonGlyph::FallingStar,
        BoonGlyph::ClawMarks,
        BoonGlyph::PiercedScale,
        BoonGlyph::EmberShield,
        BoonGlyph::Lightning,
        BoonGlyph::HeartArrow,
        BoonGlyph::RamHorn,
        BoonGlyph::Talon,
        BoonGlyph::Anvil,
        BoonGlyph::OathDagger,
        BoonGlyph::Whirlwind,
        BoonGlyph::Gust,
        BoonGlyph::Roots,
        BoonGlyph::EmberChest,
        BoonGlyph::DragonEgg,
        BoonGlyph::FireBreath,
        BoonGlyph::WingedHeart,
        BoonGlyph::EvolvedDawnblade,
        BoonGlyph::EvolvedSkypiercer,
        BoonGlyph::EvolvedInfernoMaw,
        BoonGlyph::EvolvedStormVolley,
        BoonGlyph::EvolvedSunWheel,
        BoonGlyph::EvolvedEarthshaker,
        BoonGlyph::EvolvedShadowRend,
        BoonGlyph::EvolvedElderBond,
        BoonGlyph::Thunderhead,
        BoonGlyph::FrostNova,
    ];
}
