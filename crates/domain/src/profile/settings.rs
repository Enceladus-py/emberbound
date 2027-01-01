//! The player's preferences: controls, HUD, graphics and sound.

use crate::lexicon::Lang;

/// Size of the touch movement stick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum StickSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl StickSize {
    pub const ALL: [StickSize; 3] = [StickSize::Small, StickSize::Medium, StickSize::Large];

    pub(super) fn slug(self) -> &'static str {
        match self {
            StickSize::Small => "s",
            StickSize::Medium => "m",
            StickSize::Large => "l",
        }
    }

    pub(super) fn from_slug(slug: &str) -> Option<StickSize> {
        StickSize::ALL.into_iter().find(|size| size.slug() == slug)
    }
}

/// How large the in-run HUD is drawn (#66): its vitals, the dragon badge,
/// the run facts, the objectives, the minimap and the boons beneath the
/// vitals. Menus keep their size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum HudSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl HudSize {
    pub const ALL: [HudSize; 3] = [HudSize::Small, HudSize::Medium, HudSize::Large];

    /// How much bigger than its designed size the HUD is drawn. The UI may
    /// draw a Large HUD smaller where it would not fit the screen.
    pub fn scale(self) -> f32 {
        match self {
            HudSize::Small => 0.8,
            HudSize::Medium => 1.0,
            HudSize::Large => 1.25,
        }
    }

    pub(super) fn slug(self) -> &'static str {
        match self {
            HudSize::Small => "s",
            HudSize::Medium => "m",
            HudSize::Large => "l",
        }
    }

    pub(super) fn from_slug(slug: &str) -> Option<HudSize> {
        HudSize::ALL.into_iter().find(|size| size.slug() == slug)
    }
}

/// How large the smallest text is drawn, menus and HUD alike (#713). Titles and
/// body text keep their size, so the layouts hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TextSize {
    #[default]
    Normal,
    Large,
}

impl TextSize {
    pub const ALL: [TextSize; 2] = [TextSize::Normal, TextSize::Large];

    pub(super) fn slug(self) -> &'static str {
        match self {
            TextSize::Normal => "normal",
            TextSize::Large => "large",
        }
    }

    pub(super) fn from_slug(slug: &str) -> Option<TextSize> {
        TextSize::ALL.into_iter().find(|size| size.slug() == slug)
    }
}

/// How much the game draws around the fight (#70). Low is for slow phones:
/// a coarser 3D picture, fewer particles and damage numbers, a gentler screen
/// shake and calmer HUD touches. It only changes what is drawn, never how a run plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GraphicsQuality {
    Low,
    #[default]
    High,
}

impl GraphicsQuality {
    pub const ALL: [GraphicsQuality; 2] = [GraphicsQuality::Low, GraphicsQuality::High];

    pub fn is_low(self) -> bool {
        self == GraphicsQuality::Low
    }

    pub(super) fn slug(self) -> &'static str {
        match self {
            GraphicsQuality::Low => "low",
            GraphicsQuality::High => "high",
        }
    }

    pub(super) fn from_slug(slug: &str) -> Option<GraphicsQuality> {
        GraphicsQuality::ALL.into_iter().find(|quality| quality.slug() == slug)
    }
}

/// Who set the graphics quality. The game picks Low by itself at most once,
/// and only while nobody has set it (`Default`); once the game or the player
/// has, it never changes it again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum QualitySetBy {
    /// Nobody: still the default, High.
    #[default]
    Default,
    /// The game, because the first seconds of a run played too slowly.
    Auto,
    /// The player, on the Settings screen.
    Player,
}

impl QualitySetBy {
    pub const ALL: [QualitySetBy; 3] = [QualitySetBy::Default, QualitySetBy::Auto, QualitySetBy::Player];

    pub(super) fn slug(self) -> &'static str {
        match self {
            QualitySetBy::Default => "default",
            QualitySetBy::Auto => "auto",
            QualitySetBy::Player => "player",
        }
    }

    pub(super) fn from_slug(slug: &str) -> Option<QualitySetBy> {
        QualitySetBy::ALL.into_iter().find(|by| by.slug() == slug)
    }
}

/// A sound bus, mixed on top of the master volume.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bus {
    Music,
    Effects,
    Interface,
}

impl Bus {
    pub const ALL: [Bus; 3] = [Bus::Music, Bus::Effects, Bus::Interface];

    pub(super) fn slug(self) -> &'static str {
        match self {
            Bus::Music => "music",
            Bus::Effects => "sfx",
            Bus::Interface => "ui",
        }
    }
}

/// Volume steps: `0` is silent, [`Volumes::MAX`] is full.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Volumes {
    pub master: u8,
    pub music: u8,
    pub effects: u8,
    pub interface: u8,
    pub muted: bool,
}

impl Default for Volumes {
    fn default() -> Self {
        Volumes { master: 8, music: 6, effects: 8, interface: 7, muted: false }
    }
}

impl Volumes {
    pub const MAX: u8 = 10;

    pub fn bus(&self, bus: Bus) -> u8 {
        match bus {
            Bus::Music => self.music,
            Bus::Effects => self.effects,
            Bus::Interface => self.interface,
        }
    }

    pub fn bus_mut(&mut self, bus: Bus) -> &mut u8 {
        match bus {
            Bus::Music => &mut self.music,
            Bus::Effects => &mut self.effects,
            Bus::Interface => &mut self.interface,
        }
    }

    /// The loudness `0..=1` a sound on `bus` plays at: master times bus,
    /// nothing when muted.
    pub fn gain(&self, bus: Bus) -> f32 {
        if self.muted {
            return 0.0;
        }
        let step = |value: u8| f32::from(value.min(Volumes::MAX)) / f32::from(Volumes::MAX);
        step(self.master) * step(self.bus(bus))
    }
}

/// The player's preferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// The device's language ([`Settings::follow_device`]) until the player
    /// picks one.
    pub language: Lang,
    /// Whether the player picked the language: the device's never changes it
    /// after that. A save from before this was kept counts as picked.
    pub language_picked: bool,
    pub screen_shake: bool,
    pub haptics: bool,
    pub stick_size: StickSize,
    /// Swap the touch stick and buttons to the other sides.
    pub left_handed: bool,
    pub show_fps: bool,
    /// The old grid menu instead of the Hearth camp (#424).
    pub simple_menu: bool,
    /// Share anonymous play stats (#71). Off until the player turns it on.
    pub analytics: bool,
    /// Whether the player chose about the play stats: they are asked once,
    /// in the camp after their first run ([`super::Profile::asks_to_share`]).
    pub analytics_asked: bool,
    /// The player linked the game to their account at the phone's game service
    /// (#143, `crate::game_account`). Off until they do.
    pub game_account: bool,
    pub volumes: Volumes,
    /// High unless the player or the game's one look at the frame rate
    /// lowered it (#70). A save from before it loads as High, unset.
    pub graphics: GraphicsQuality,
    pub graphics_set_by: QualitySetBy,
    /// How large the in-run HUD is (#66). A save from before it loads as
    /// Medium.
    pub hud_size: HudSize,
    /// How large the smallest text is (#713). A save from before it loads as
    /// Normal.
    pub text_size: TextSize,
}

impl Settings {
    /// The player shares their play stats, or not: they are not asked again.
    pub fn choose_analytics(&mut self, share: bool) {
        self.analytics = share;
        self.analytics_asked = true;
    }

    /// The player picks `language` on the Settings screen: it holds from then
    /// on, whatever the device speaks.
    pub fn choose_language(&mut self, language: Lang) {
        self.language = language;
        self.language_picked = true;
    }

    /// Speaks the device's language (English when the game doesn't have it)
    /// while the player has not picked one.
    pub fn follow_device(&mut self, device: Option<Lang>) {
        if !self.language_picked {
            self.language = device.unwrap_or_default();
        }
    }

    /// The player picks `quality` on the Settings screen: the game never
    /// changes it by itself after that.
    pub fn choose_graphics(&mut self, quality: GraphicsQuality) {
        self.graphics = quality;
        self.graphics_set_by = QualitySetBy::Player;
    }

    /// Whether the game may still lower the quality by itself: only while
    /// nobody has set it.
    pub fn graphics_unset(&self) -> bool {
        self.graphics_set_by == QualitySetBy::Default
    }

    /// The game found the device too slow: Low, once and for good.
    pub fn auto_lower_graphics(&mut self) {
        if self.graphics_unset() {
            self.graphics = GraphicsQuality::Low;
            self.graphics_set_by = QualitySetBy::Auto;
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            language: Lang::En,
            language_picked: false,
            screen_shake: true,
            haptics: true,
            stick_size: StickSize::Medium,
            left_handed: false,
            show_fps: false,
            simple_menu: false,
            analytics: false,
            analytics_asked: false,
            game_account: false,
            volumes: Volumes::default(),
            graphics: GraphicsQuality::High,
            graphics_set_by: QualitySetBy::Default,
            hud_size: HudSize::Medium,
            text_size: TextSize::Normal,
        }
    }
}
