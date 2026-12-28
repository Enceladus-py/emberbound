//! # Emberbound pixel art
//!
//! Every sprite in the game is authored here, in code, as tiny palette-indexed
//! grids that are rasterised to RGBA at start-up. The crate is engine-free:
//! it only knows how to turn a [`SpriteId`] into pixels, and the UI font
//! into a TrueType file ([`pixel_font_ttf`]). The Bevy layer uploads those
//! pixels to the GPU.
//!
//! Conventions: characters face **right** (the engine flips them), frames of
//! one sprite all share the same size, and pixels are RGBA8, row-major,
//! top row first.

// Presentation only: its maths never feeds a run, so the platform's float functions are fine here (#410).
#![allow(clippy::disallowed_methods)]

mod canvas;
mod fire;
mod font;
mod hud;
mod icons;
mod loading;
mod palette;
mod sculpt;
mod sheets;
mod sprite_id;
#[cfg(test)]
mod tests;

pub use canvas::{Canvas, Rgba};
pub use fire::{Hearth, MAX_HEAT};
pub use font::{CAP_HEIGHT, COIN, EM_PIXELS, draw_text, draws, pixel_font_ttf};
pub use hud::{
    CHARGE_RING_FRAMES, COOLDOWN_SWEEP_FRAMES, PortraitBust, PortraitFace, TalkFace, charge_ring_frame,
    cooldown_sweep_frame, portrait_frame, talk_frame,
};
pub use icons::{BoonGlyph, GearGlyph, GearIcon, MapIcon, PadGlyph, UiIcon};
pub use loading::with_loading_art;
pub use sprite_id::SpriteId;

/// The name the credits thank, in its own lettering with a red heart, and
/// without the outline [`SpriteId::ThanksName`] has: for drawing in the sky.
pub fn thanks_name() -> Canvas {
    sheets::thanks::name()
}

/// The radius, in pixels, of the clear hole in the middle of
/// [`SpriteId::FogVeil`].
pub const FOG_CLEAR: f32 = 16.0;

/// The widest image a sheet is laid out in, in pixels: what every WebGL 2
/// device can hold.
const WIDEST: u32 = 2048;

/// The frames of one sprite. All frames are `frame_width` x `frame_height`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpriteSheet {
    pub frame_width: u32,
    pub frame_height: u32,
    /// RGBA8 pixels per frame, row-major, top row first.
    pub frames: Vec<Vec<u8>>,
}

impl SpriteSheet {
    pub fn from_frames(frames: Vec<Canvas>) -> Self {
        assert!(!frames.is_empty(), "a sprite needs at least one frame");
        let (frame_width, frame_height) = (frames[0].width(), frames[0].height());
        assert!(
            frames.iter().all(|f| f.width() == frame_width && f.height() == frame_height),
            "all frames of a sprite must share one size"
        );
        Self { frame_width, frame_height, frames: frames.into_iter().map(Canvas::into_rgba).collect() }
    }

    /// How [`Self::to_image`] lays the frames out: columns and rows. One row,
    /// but for a sheet too wide for a phone's GPU ([`WIDEST`]).
    pub fn grid(&self) -> (u32, u32) {
        let frames = self.frames.len() as u32;
        let columns = (WIDEST / self.frame_width).clamp(1, frames);
        (columns, frames.div_ceil(columns))
    }

    /// All frames as one RGBA8 image, row after row in a [`Self::grid`]:
    /// `(width, height, pixels)`.
    pub fn to_image(&self) -> (u32, u32, Vec<u8>) {
        let (fw, fh) = (self.frame_width as usize, self.frame_height as usize);
        let (columns, rows) = self.grid();
        let (columns, rows) = (columns as usize, rows as usize);
        let width = fw * columns;
        let mut image = vec![0u8; width * fh * rows * 4];
        for (i, frame) in self.frames.iter().enumerate() {
            let (left, top) = (i % columns * fw, i / columns * fh);
            for row in 0..fh {
                let src = row * fw * 4;
                let dst = ((top + row) * width + left) * 4;
                image[dst..dst + fw * 4].copy_from_slice(&frame[src..src + fw * 4]);
            }
        }
        (width as u32, (fh * rows) as u32, image)
    }
}

/// Rasterises the sprite for `id`.
pub fn sheet(id: SpriteId) -> SpriteSheet {
    sheets::sheet(id)
}

/// Rasterises the sprite for `id` with a hero's cloth dyed `dye` (one of
/// [`dyes`]). Sprites that aren't heroes come out as [`sheet`] does.
pub fn dyed_sheet(id: SpriteId, dye: [Rgba; 2]) -> SpriteSheet {
    sheets::dyed(id, Some(dye))
}

/// Whether `id` is a hero sprite a dye recolours.
pub fn takes_dye(id: SpriteId) -> bool {
    sheets::cloth(id).is_some()
}

/// How many facings a sprite that turns is drawn in: south (toward the
/// camera), south-east, east, north-east, north (away from it), north-west,
/// west and south-west, in that order, round the screen.
pub const FACINGS: usize = 8;

/// How many facings `id` is drawn in: [`FACINGS`] for a figure drawn from
/// every side of the isometric view, its frames one run per facing in the
/// order [`FACINGS`] gives, each run as long; 1 for a sprite drawn once and
/// mirrored to look left.
pub fn facings(id: SpriteId) -> usize {
    sheets::facings(id)
}

/// How many frames of a facing of `id` go round as it moves. A dragon friend's
/// facing holds more after those: its breath at a foe, shown only as it
/// breathes. For everything else, all of a facing's frames.
pub fn cycle(id: SpriteId, frames: usize) -> usize {
    sheets::cycle(id).unwrap_or(frames / facings(id))
}

/// How many pixels on each side of `id`'s picture are only there for what
/// reaches out of its body now and then: a dragon friend's wings. Layouts
/// go by the body, without them.
pub fn margin(id: SpriteId) -> u32 {
    sheets::margin(id)
}

/// How many frames a second `id` moves at, for what keeps a pace of its own: a
/// hero's idle, one slow breath every two seconds, and the camp's people at
/// work and talking. `None` for everything else, which moves at the pace of
/// whoever shows it.
pub fn breath_fps(id: SpriteId) -> Option<f32> {
    let name = format!("{id:?}");
    match () {
        () if sheets::is_folk(id) => Some(if name.ends_with("Talk") { 4.0 } else { 5.0 }),
        () if facings(id) > 1 && name.starts_with("HeroIdle") => Some(2.0),
        () => None,
    }
}

/// What a hero's sheet of deeds shows (`HeroDeed` and its kin), each some of a
/// facing's frames, played once through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deed {
    /// The spring, two frames of the stride and the skid.
    Dash,
    /// Thrown back by a blow, and catching themselves.
    Flinch,
    /// Struck down: reeling, the knees giving, over, down, a bounce, still.
    Fall,
}

impl Deed {
    /// Its frames of a facing: the first, and how many.
    pub const fn frames(self) -> (usize, usize) {
        match self {
            Deed::Dash => (0, 4),
            Deed::Flinch => (4, 2),
            Deed::Fall => (6, 6),
        }
    }
}

/// An outfit a hero can wear instead of their own look (a skin): drawn
/// from every side like the hero's own look, holding the same weapons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outfit {
    /// Tamrin as an Ashsteppe Rider: a tall pointed bronze helm trailing an
    /// ember tassel, a teal hood and fur trim, and bronze lamellar over a
    /// flared teal coat.
    Ashsteppe,
    /// Tamrin as the Ashen Bastion: a blackened great helm with a glowing
    /// visor slit, great round pauldrons rimmed in gold, ember seams and a
    /// short red tabard.
    AshenBastion,
    /// Tamrin as the Sky Wolf: a grey wolf's head worn as a hood over an
    /// open helm, its ears up and its muzzle over the brow, a wolf pelt for
    /// a cape with the tail swinging behind, a sky-blue tunic and silver
    /// studs.
    SkyWolf,
    /// Tozgun as the Snowveil Stalker: a white fur hood with a wolf-white
    /// ruff and a pale veil over the lower face, a snow-white mantle, a
    /// grey quiver of white-fletched arrows, frost-blue leathers.
    Snowveil,
    /// Tozgun as the Dune Falconer: a wide ivory turban with a rust band
    /// and a falcon feather, its loose end flying, a rust veil, a rust
    /// mantle striped in ochre over an indigo coat, a leather gauntlet.
    DuneFalconer,
    /// Odhan as the Storm Kam: a shaman's headdress of antlers and storm-
    /// blue feathers over a fringed veil, a deer-hide robe hung with bells
    /// and ribbons, bone beads instead of the gold sash.
    StormKam,
    /// Odhan as the Starweaver: a midnight-blue hat crowned with a silver
    /// crescent, a robe of night scattered with stars, a silver sash and a
    /// long silver beard.
    Starweaver,
    /// Yildra as the Crimson Fox: a red fox hood with tall black-tipped
    /// ears, a white scarf whose tails end in fox-tail tips, a russet
    /// jerkin and a black sash.
    CrimsonFox,
    /// Yildra as the Moonblade: silver hair in a high tail, a dark violet
    /// mask scarf, a black jerkin edged in silver and a crescent clasp.
    Moonblade,
    /// Taskurt as the Cave Bear: a brown bear's head worn over his helm,
    /// a heavy fur cloak, bronze armour and a shield painted with a claw.
    CaveBear,
    /// Taskurt as the Frost Warden: an ice-blue crystal helm with icicle
    /// horns, pale steel armour rimed white, a white cloak and a shield of
    /// ice.
    FrostWarden,
    /// Evrenya as the Ember Priestess: a crimson hood crowned with a ring
    /// of ember flames, black horns, a black robe with ember embroidery
    /// and a glowing ember clasp.
    EmberPriestess,
    /// Evrenya as the Moon Wyrm: a pale silver hood with long branching
    /// pearl horns, a night-blue mantle sewn with pale scales and a pale
    /// robe trimmed in silver.
    MoonWyrm,
}

impl Outfit {
    /// Every outfit, each hero's together.
    pub const ALL: [Outfit; 13] = [
        Outfit::Ashsteppe,
        Outfit::AshenBastion,
        Outfit::SkyWolf,
        Outfit::Snowveil,
        Outfit::DuneFalconer,
        Outfit::StormKam,
        Outfit::Starweaver,
        Outfit::CrimsonFox,
        Outfit::Moonblade,
        Outfit::CaveBear,
        Outfit::FrostWarden,
        Outfit::EmberPriestess,
        Outfit::MoonWyrm,
    ];
}

/// The sheet of `id` drawn in `outfit` in the outfit's own colours, finished
/// for the world like the hero's own look, with the same frame size, count
/// and order as [`sheet`] gives `id`; `None` when `id` isn't one of the
/// sheets of the hero who wears `outfit`.
pub fn outfit_sheet(id: SpriteId, outfit: Outfit) -> Option<SpriteSheet> {
    sheets::outfit(id, outfit, None)
}

/// Like [`outfit_sheet`], with the outfit's cloth dyed `dye` (one of
/// [`dyes`]).
pub fn dyed_outfit_sheet(id: SpriteId, outfit: Outfit, dye: [Rgba; 2]) -> Option<SpriteSheet> {
    sheets::outfit(id, outfit, Some(dye))
}

/// The colours of the cloth of `outfit`, light then deep: what a dye
/// recolours most of.
pub fn outfit_cloth(outfit: Outfit) -> [Rgba; 2] {
    sheets::outfit_cloth(outfit)
}

/// The colours of the cloth hero sprite `id` is drawn in, light then deep:
/// what a dye recolours.
pub fn own_cloth(id: SpriteId) -> Option<[Rgba; 2]> {
    sheets::cloth(id)
}

/// The colours of the dyes a hero's cloth can wear: light, then deep.
pub mod dyes {
    use crate::canvas::{Rgba, rgb};
    use crate::palette;

    pub const EMBER: [Rgba; 2] = [palette::RED, palette::MAROON];
    pub const FROST: [Rgba; 2] = [rgb(0x6ec3e8), rgb(0x2f6aa8)];
    pub const ROYAL: [Rgba; 2] = [palette::VIOLET, palette::PLUM];
    pub const GILDED: [Rgba; 2] = [palette::GOLD, rgb(0xb8862e)];
    pub const NIGHT: [Rgba; 2] = [rgb(0x3a3f5c), palette::COAL];
    pub const JADE: [Rgba; 2] = [rgb(0x45b39a), rgb(0x2a7a6a)];
    pub const ROSE: [Rgba; 2] = [rgb(0xe87aa4), rgb(0xa8406e)];
}
