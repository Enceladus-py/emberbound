//! The map's pixel icons as UI images, and which icon stands for what: the
//! same one on the minimap, the large map, the arrows at the screen's edges
//! and the objective's line, so a player learns each once.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{SpriteId, SpriteLibrary};
use emberbound_domain::hunt::Challenge;
use emberbound_domain::objective::{ObjectiveKind, Place};
use emberbound_pixelart::MapIcon;

use super::crisp;

pub(super) fn plugin(app: &mut App) {
    // After the UI has settled its scale for the frame, before layout.
    app.add_systems(PostUpdate, size_icons.before(bevy::ui::UiSystems::Prepare));
}

/// Side of an icon's picture, in its own pixels.
pub(crate) const SIDE: f32 = 11.0;

/// A map icon, each of its pixels drawn about this many design pixels wide:
/// as near as whole screen pixels allow, so its art stays even.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct IconSize(pub f32);

/// `icon` in the flow of a layout.
pub(crate) fn map_icon(library: &SpriteLibrary, icon: MapIcon, size: f32) -> impl Bundle + use<> {
    (
        ImageNode::from_atlas_image(
            library.image(SpriteId::MapIcons),
            TextureAtlas { layout: library.layout(SpriteId::MapIcons), index: icon as usize },
        ),
        IconSize(size),
        Node { width: px(SIDE * size), height: px(SIDE * size), flex_shrink: 0.0, ..default() },
        Pickable::IGNORE,
    )
}

/// Shows `icon` in an image drawn by [`map_icon`], touching it only when it
/// changes.
pub(crate) fn show_icon(image: &mut Mut<ImageNode>, icon: MapIcon) {
    let shown = image.texture_atlas.as_ref().map(|atlas| atlas.index);
    if shown != Some(icon as usize)
        && let Some(atlas) = image.texture_atlas.as_mut()
    {
        atlas.index = icon as usize;
    }
}

fn size_icons(
    scale: Res<UiScale>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut icons: Query<(&IconSize, &mut Node)>,
) {
    let density = scale.0 * window.map_or(1.0, |window| window.scale_factor());
    for (size, mut node) in &mut icons {
        let side = px(SIDE * crisp(size.0, density));
        if node.width != side {
            (node.width, node.height) = (side, side);
        }
    }
}

/// The picture of an objective of `kind`.
pub(crate) fn kind_icon(kind: ObjectiveKind) -> MapIcon {
    match kind {
        ObjectiveKind::Relic => MapIcon::Relic,
        ObjectiveKind::Elite => MapIcon::Elite,
        ObjectiveKind::Hunter => MapIcon::Hunter,
        ObjectiveKind::Shrine => MapIcon::Shrine,
        ObjectiveKind::Beacons => MapIcon::Beacon,
        ObjectiveKind::Homecoming => MapIcon::Ember,
        ObjectiveKind::Untouched => MapIcon::Untouched,
        ObjectiveKind::Frenzy => MapIcon::Frenzy,
        ObjectiveKind::Keen => MapIcon::Keen,
        ObjectiveKind::Reckoning => MapIcon::Reckoning,
        ObjectiveKind::Embers => MapIcon::Embers,
        ObjectiveKind::Ascent => MapIcon::Ascent,
        ObjectiveKind::Cull => MapIcon::Cull,
        ObjectiveKind::Sprint => MapIcon::Sprint,
        ObjectiveKind::Purge => MapIcon::Purge,
        ObjectiveKind::Wander => MapIcon::Wander,
        ObjectiveKind::Shards => MapIcon::Shard,
        ObjectiveKind::Captive => MapIcon::Cage,
        ObjectiveKind::Cache => MapIcon::Hoard,
        ObjectiveKind::Wisp => MapIcon::Wisp,
    }
}

/// The picture of a lair, by what it asks (#610).
pub(crate) fn lair_icon(challenge: Challenge) -> MapIcon {
    match challenge {
        Challenge::Hold => MapIcon::LairHold,
        Challenge::Giant => MapIcon::LairGiant,
        Challenge::Runaway => MapIcon::LairRunaway,
    }
}

/// The picture of a place an objective has in the world.
pub(crate) fn place_icon(place: &Place) -> MapIcon {
    match place {
        Place::Relic { .. } => MapIcon::Relic,
        Place::Shrine { .. } => MapIcon::Shrine,
        Place::Beacon { .. } => MapIcon::Beacon,
        Place::Ember { .. } => MapIcon::Ember,
        Place::Home { .. } => MapIcon::Home,
        Place::Cull { .. } => MapIcon::Cull,
        Place::Stone { .. } => MapIcon::Sprint,
        Place::Shard { .. } => MapIcon::Shard,
        Place::Cage { .. } => MapIcon::Cage,
        Place::Hoard { .. } => MapIcon::Hoard,
        Place::Wisp { .. } => MapIcon::Wisp,
    }
}

/// Which of three drawn frames points along `towards` (screen y down), and
/// how it is flipped across and down: eight ways in all.
fn eighth(towards: Vec2) -> (usize, bool, bool) {
    let (flip_x, flip_y) = (towards.x < 0.0, towards.y > 0.0);
    // An eighth of a turn either side of an axis is that axis's.
    let (x, y) = (towards.x.abs(), towards.y.abs());
    let edge = std::f32::consts::FRAC_PI_8.tan();
    if x < y * edge {
        (0, false, flip_y)
    } else if y < x * edge {
        (2, flip_x, false)
    } else {
        (1, flip_x, flip_y)
    }
}

/// Turns a directed icon (its frames up, up-right and right) along
/// `towards` (screen y down).
pub(crate) fn turn_icon(image: &mut Mut<ImageNode>, frames: [MapIcon; 3], towards: Vec2) {
    let (frame, flip_x, flip_y) = eighth(towards);
    show_icon(image, frames[frame]);
    if image.flip_x != flip_x || image.flip_y != flip_y {
        (image.flip_x, image.flip_y) = (flip_x, flip_y);
    }
}

/// The hero's arrowhead, by where it points.
pub(crate) const HERO: [MapIcon; 3] = [MapIcon::HeroUp, MapIcon::HeroUpRight, MapIcon::HeroRight];
/// The arrow of the pointers at the screen's edges.
pub(crate) const ARROW: [MapIcon; 3] = [MapIcon::ArrowUp, MapIcon::ArrowUpRight, MapIcon::ArrowRight];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_objective_has_its_own_picture() {
        let mut seen: Vec<usize> = ObjectiveKind::ALL.iter().map(|&kind| kind_icon(kind) as usize).collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), ObjectiveKind::ALL.len());
    }

    #[test]
    fn a_directed_icon_turns_eight_ways() {
        assert_eq!(eighth(Vec2::new(0.1, -9.0)), (0, false, false), "up");
        assert_eq!(eighth(Vec2::new(0.1, 9.0)), (0, false, true), "down");
        assert_eq!(eighth(Vec2::new(-9.0, 0.1)), (2, true, false), "left");
        assert_eq!(eighth(Vec2::new(5.0, -5.0)), (1, false, false), "up right");
        assert_eq!(eighth(Vec2::new(-5.0, 5.0)), (1, true, true), "down left");
    }
}
