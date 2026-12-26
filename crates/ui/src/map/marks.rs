//! The icons on a map: which there are, where on the map each goes, and the
//! pool of images that shows them. Both maps draw theirs through here.

use bevy::prelude::*;
use emberbound_core::SpriteLibrary;
use emberbound_pixelart::MapIcon;

use super::ground::{Area, plane};
use super::icons::{HERO, IconSize, SIDE, lair_icon, map_icon, place_icon, show_icon, turn_icon};
use super::sights::Sights;
use super::{crisp, snapped};

/// How a map is laid out this frame, in its own design pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct View {
    /// The world position in the middle of the map.
    pub centre: Vec2,
    /// The map's size.
    pub size: Vec2,
    /// How wide a tile is drawn.
    pub tile: f32,
    /// Screen pixels a design pixel covers.
    pub density: f32,
}

impl View {
    /// Where a world position lies on the map, from its top left corner.
    pub fn spot(&self, world: Vec2) -> Vec2 {
        self.on_plane(plane(world))
    }

    fn on_plane(&self, at: Vec2) -> Vec2 {
        let tiles = at - plane(self.centre);
        self.size / 2.0 + Vec2::new(tiles.x, -tiles.y) * self.tile
    }

    /// Where the picture of `area` goes: its top left corner and its size.
    pub fn picture(&self, area: Area) -> (Vec2, Vec2) {
        let size = area.tiles() * self.tile;
        (snapped(self.on_plane(area.centre()) - size / 2.0, self.density), size)
    }

    /// Whether a spot lies on the map.
    fn holds(&self, spot: Vec2) -> bool {
        spot.cmpge(Vec2::ZERO).all() && spot.cmple(self.size).all()
    }

    /// `spot`, or the nearest to it that has room for an icon `side` across.
    fn pinned(&self, spot: Vec2, side: f32) -> Vec2 {
        let margin = Vec2::splat(side / 2.0).min(self.size / 2.0);
        spot.clamp(margin, self.size - margin)
    }
}

/// One of a map's pool of icons, in the order they are drawn.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Mark(usize);

/// An icon to draw on a map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Drawn {
    icon: MapIcon,
    /// Where its middle goes, from the map's top left corner.
    at: Vec2,
    /// Which way it points (screen y down), for the hero's arrowhead.
    towards: Option<Vec2>,
}

/// Spawns `count` hidden icons under a map, each of their pixels about
/// `size` design pixels wide.
pub(super) fn spawn_marks(map: &mut ChildSpawnerCommands, library: &SpriteLibrary, count: usize, size: f32) {
    for index in 0..count {
        map.spawn((Mark(index), map_icon(library, MapIcon::Monster, size), Visibility::Hidden))
            .insert(Node { position_type: PositionType::Absolute, left: px(0), top: px(0), ..default() })
            // [`show`] sizes them, by the map's own density: the HUD's size
            // setting may stretch it.
            .remove::<IconSize>();
    }
}

/// What a map shows, in the order it is drawn: the monsters under all else,
/// then the lairs, the objectives' places, the elite, the bosses, and the hero on top.
/// Monsters off the map are left out; whatever the hero looks for waits on
/// the map's edge, pointing the way. At most `monsters` monsters show, each
/// at least half an icon from the next.
pub(super) fn drawn(view: &View, sights: &Sights, monsters: usize, size: f32) -> Vec<Drawn> {
    let side = SIDE * crisp(size, view.density);
    let hero = sights.hero().unwrap_or(view.centre);
    let apart = side * 0.5 / view.tile;
    let mark = |icon, at| Drawn { icon, at, towards: None };
    let pinned = |icon, world| mark(icon, view.pinned(view.spot(world), side));
    let mut drawn: Vec<Drawn> = sights
        .monsters(hero, apart, monsters)
        .into_iter()
        .map(|world| mark(MapIcon::Monster, view.spot(world)))
        .filter(|mark| view.holds(mark.at))
        .collect();
    // The wishing tree (#615) is come upon: it shows where the map holds it,
    // and the way to it only once it was found.
    if let Some(tree) = sights.stats.wishes.tree {
        let spot = mark(MapIcon::Wish, view.spot(tree.at.into()));
        if tree.found {
            drawn.push(pinned(MapIcon::Wish, tree.at.into()));
        } else if view.holds(spot.at) {
            drawn.push(spot);
        }
    }
    // The balbal (#627) likewise, until its shade has risen.
    let shade = &sights.stats.shade;
    if let Some(at) = shade.stone.map(Vec2::from).filter(|_| !shade.risen) {
        if shade.found {
            drawn.push(pinned(MapIcon::Balbal, at));
        } else if view.holds(view.spot(at)) {
            drawn.push(mark(MapIcon::Balbal, view.spot(at)));
        }
    }
    // The nearest last, so it lies on top where two meet.
    drawn.extend(sights.lairs(hero).iter().rev().map(|(at, lair)| pinned(lair_icon(lair.challenge), *at)));
    drawn.extend(sights.places(hero).iter().rev().map(|(at, place)| pinned(place_icon(place), *at)));
    drawn.extend(sights.elite().into_iter().chain(sights.grudge()).map(|at| pinned(MapIcon::Elite, at)));
    drawn.extend(sights.bosses(hero).iter().rev().map(|&(at, _)| pinned(MapIcon::Boss, at)));
    drawn.push(Drawn {
        icon: MapIcon::HeroUp,
        at: view.pinned(view.spot(hero), side),
        towards: Some(plane(sights.facing()) * Vec2::new(1.0, -1.0)),
    });
    drawn
}

pub(super) type MarkParts<'w> =
    (&'w Mark, &'w mut ImageNode, &'w mut Node, &'w mut UiTransform, &'w mut Visibility);

/// Shows `drawn` with a map's pool of icons (its `children`), and hides the
/// rest.
pub(super) fn show<F: bevy::ecs::query::QueryFilter>(
    marks: &mut Query<MarkParts, F>,
    children: &Children,
    drawn: &[Drawn],
    view: &View,
    size: f32,
) {
    let side = SIDE * crisp(size, view.density);
    let half = Vec2::splat(side / 2.0);
    for child in children.iter() {
        let Ok((&Mark(index), mut image, mut node, mut transform, mut visibility)) = marks.get_mut(child)
        else {
            continue;
        };
        let Some(mark) = drawn.get(index) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        if node.width != px(side) {
            (node.width, node.height) = (px(side), px(side));
        }
        match mark.towards {
            Some(towards) => turn_icon(&mut image, HERO, towards),
            None => {
                show_icon(&mut image, mark.icon);
                if image.flip_x || image.flip_y {
                    (image.flip_x, image.flip_y) = (false, false);
                }
            }
        }
        move_to(&mut transform, snapped(mark.at - half, view.density));
    }
}

/// Moves a node laid out at its parent's top left corner, without a new
/// layout.
pub(super) fn move_to(transform: &mut Mut<UiTransform>, at: Vec2) {
    let translation = Val2::px(at.x, at.y);
    if transform.translation != translation {
        transform.translation = translation;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view() -> View {
        View { centre: Vec2::new(800.0, 1600.0), size: Vec2::new(150.0, 100.0), tile: 2.0, density: 1.5 }
    }

    #[test]
    fn the_hero_is_in_the_middle_and_up_the_screen_is_up_the_map() {
        let view = view();
        assert_eq!(view.spot(view.centre), Vec2::new(75.0, 50.0));
        let up = emberbound_core::ViewAngle::get().steer(Vec2::Y) * 200.0;
        let spot = view.spot(view.centre + up);
        assert!((spot.x - 75.0).abs() < 1e-2 && spot.y < 45.0, "{spot}");
        let right = emberbound_core::ViewAngle::get().steer(Vec2::X) * 200.0;
        let spot = view.spot(view.centre + right);
        assert!((spot.y - 50.0).abs() < 1e-2 && spot.x > 80.0, "{spot}");
    }

    #[test]
    fn the_ground_glides_under_a_steady_hero_by_whole_screen_pixels() {
        let area = Area::around(Vec2::new(800.0, 1600.0), Vec2::splat(180.0), 1.0);
        let tree = Vec2::new(830.0, 1580.0);
        for step in 0..40 {
            let view = View { centre: Vec2::new(800.0 + step as f32 * 1.7, 1600.0 - step as f32), ..view() };
            let (corner, size) = view.picture(area);
            assert_eq!(size, Vec2::splat(360.0));
            let pixels = corner * view.density;
            assert!((pixels - pixels.round()).length() < 1e-2);
            // Where the tree is in the picture, and where its mark goes.
            let on_picture = (plane(tree) - area.centre()) * Vec2::new(1.0, -1.0) * view.tile + size / 2.0;
            let off = (corner + on_picture - view.spot(tree)).abs().max_element();
            assert!(off <= 0.5 / view.density + 1e-2, "within half a screen pixel, not {off}");
        }
    }

    #[test]
    fn a_far_goal_waits_whole_on_the_edge() {
        let view = view();
        let right = emberbound_core::ViewAngle::get().steer(Vec2::X);
        let far = view.spot(view.centre + right * 9000.0);
        assert!(!view.holds(far));
        assert!((view.pinned(far, 11.0) - Vec2::new(144.5, 50.0)).length() < 0.1);
        assert_eq!(view.pinned(Vec2::new(30.0, 40.0), 11.0), Vec2::new(30.0, 40.0), "a near one is left be");
    }
}
