//! What the wishing tree (#615) shows on the field: the birch, its two loose
//! ribbons, each in a ring on the ground that fills while the hero stands in
//! it, what the nearer one gives and takes, and, once one is tied, a small
//! ring in its colour at the hero's feet for as long as the bargain holds.
//! Presentation only: the tree is `RunStats::wishes`'s.

use bevy::prelude::*;
use bevy::sprite::Text2dShadow;
use emberbound_core::{
    GameState, Language, Player, RunStats, SpriteId, SpriteLibrary, Tuning, ViewAngle, YSort, layer,
};
use emberbound_domain::lexicon::{Key, text, upper};
use emberbound_domain::wishes::{Tree, Wish, WishRules};
use emberbound_pixelart::{CHARGE_RING_FRAMES, charge_ring_frame};

use crate::announce::Banner;
use crate::theme;

const SWAY_FPS: f32 = 3.0;
const BLOW_FPS: f32 = 6.0;
/// The birch stands on its roots, this far below its middle.
const ROOTS: f32 = 15.0;
/// How much larger a ribbon shows as it is being tied.
const TYING: f32 = 0.5;
/// How far below the ribbon each line of its words stands: over it they would
/// lie on the tree's crown, where nobody can read them.
const BELOW: [f32; 4] = [24.0, 31.5, 37.5, 43.5];
/// Its words are told from this near, in units.
const TOLD_FROM: f32 = 75.0;
/// Rasterised large and scaled down, as the damage numbers are.
const FONT_SIZE: f32 = 40.0;
const NAME_SCALE: f32 = 0.18;
const LINE_SCALE: f32 = 0.12;
/// Rings lie on the ground under everything, this far below the middle of who
/// stands in them: at their feet.
const RING_Z: f32 = layer::SHADOW + 0.3;
const FEET: f32 = 7.0;
/// How far out the ring's art is lit, in its pixels.
const RING_ART: f32 = 16.0;
/// How strongly the part of a ribbon's ring still to fill shows, and how much
/// that wavers, and how fast.
const EMPTY: f32 = 0.4;
const WAVER: f32 = 0.12;
const WAVER_RATE: f32 = 4.0;
/// The radius of the ring at the hero's feet once a ribbon is tied.
const WORN_RADIUS: f32 = 8.0;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::InRun), spawn_labels).add_systems(
        Update,
        (show_tree, grow_ribbons, fill_rings, show_label, wear_ribbon).run_if(in_state(GameState::InRun)),
    );
}

/// Part of the tree on show: the tree itself, or the ribbon at an index.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
struct Part {
    at: Vec2,
    ribbon: Option<usize>,
}

/// The ring round the ribbon at `ribbon`: the whole of it, faint, or the part
/// already filled.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
struct Ring {
    ribbon: usize,
    filled: bool,
}

/// The ring at the hero's feet, and which ribbon is tied.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
struct Worn(Wish);

/// A line under the nearer ribbon: its name, its gift, its price, or how to
/// tie it.
#[derive(Component, Debug, Clone, Copy)]
struct Label(usize);

/// The colour of a bargain's cloth.
fn dye(wish: Wish) -> Color {
    let (r, g, b) = match wish {
        Wish::Wrath => (0.95, 0.30, 0.26),
        Wish::Gale => (0.45, 0.80, 1.00),
        Wish::Harvest => (1.00, 0.80, 0.30),
        Wish::Dragonsong => (1.00, 0.55, 0.20),
        Wish::Bloodroot => (0.75, 0.35, 0.80),
        Wish::Feather => (0.95, 0.97, 1.00),
    };
    Color::srgb(r, g, b)
}

fn parts(tree: Option<&Tree>, rules: &WishRules) -> Vec<Part> {
    let Some(tree) = tree else { return Vec::new() };
    let ribbons = (0..tree.ribbons.len())
        .map(|index| Part { at: tree.ribbon(index, rules).into(), ribbon: Some(index) });
    [Part { at: tree.at.into(), ribbon: None }].into_iter().chain(ribbons).collect()
}

/// Puts the tree and its ribbons up, and takes them down.
fn show_tree(
    mut commands: Commands,
    stats: Res<RunStats>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    shown: Query<(Entity, &Part, Has<Ring>)>,
) {
    let mut wanted = parts(stats.wishes.tree.as_ref(), &tuning.wishes);
    for (entity, part, _) in shown.iter().filter(|(.., ring)| *ring) {
        if !wanted.contains(part) {
            commands.entity(entity).despawn();
        }
    }
    for (entity, part, _) in shown.iter().filter(|(.., ring)| !*ring) {
        match wanted.iter().position(|other| other == part) {
            Some(index) => {
                wanted.swap_remove(index);
            }
            None => commands.entity(entity).despawn(),
        }
    }
    let up = ViewAngle::get().to_ground(Vec2::Y * ROOTS);
    for part in wanted {
        let (id, fps, at) = match part.ribbon {
            None => (SpriteId::WishingTree, SWAY_FPS, part.at + up),
            Some(_) => (SpriteId::WishRibbon, BLOW_FPS, part.at),
        };
        let (mut sprite, animation) = library.animated(id, fps);
        if let Some((index, tree)) = part.ribbon.zip(stats.wishes.tree) {
            sprite.color = dye(tree.ribbons[index]);
        }
        let place = Transform::from_translation(at.extend(layer::PICKUP));
        let mut shown = commands.spawn((part, sprite, animation, YSort, place));
        shown.insert(DespawnOnExit(GameState::InRun));
        if let Some((ribbon, tree)) = part.ribbon.zip(stats.wishes.tree) {
            for filled in [false, true] {
                let color = dye(tree.ribbons[ribbon]).with_alpha(if filled { 1.0 } else { EMPTY });
                let z = RING_Z + if filled { 0.1 } else { 0.0 };
                commands.spawn((
                    part,
                    Ring { ribbon, filled },
                    whole_ring(&library, color),
                    ring_place(part.at, z, tuning.wishes.reach),
                    if filled { Visibility::Hidden } else { Visibility::Inherited },
                    DespawnOnExit(GameState::InRun),
                ));
            }
        }
    }
}

/// The ring's art, lit all round.
fn whole_ring(library: &SpriteLibrary, color: Color) -> Sprite {
    let mut sprite = library.sprite(SpriteId::WishRing);
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = CHARGE_RING_FRAMES - 1;
    }
    sprite.color = color;
    sprite
}

/// A ring of `radius` on the ground at the feet of who stands at `at`, turned
/// so that it begins at the top of the screen.
fn ring_place(at: Vec2, z: f32, radius: f32) -> Transform {
    let view = ViewAngle::get();
    Transform {
        translation: (at + view.to_ground(Vec2::NEG_Y * FEET)).extend(z),
        rotation: Quat::from_rotation_z(view.turn),
        scale: Vec2::splat(radius / RING_ART).extend(1.0),
    }
}

/// How far the ribbon at `index` is tied, from 0 to 1.
fn tied(tree: Option<&Tree>, index: usize, rules: &WishRules) -> f32 {
    tree.and_then(|tree| tree.beside)
        .filter(|&(which, _)| which == index)
        .map_or(0.0, |(_, seconds)| (seconds / rules.stand).clamp(0.0, 1.0))
}

/// Each ribbon's ring fills while the hero stands in it, and wavers while it
/// waits.
fn fill_rings(
    time: Res<Time>,
    stats: Res<RunStats>,
    tuning: Res<Tuning>,
    mut rings: Query<(&Ring, &mut Sprite, &mut Visibility)>,
) {
    let empty = EMPTY + WAVER * (time.elapsed_secs() * WAVER_RATE).sin();
    for (ring, mut sprite, mut visibility) in &mut rings {
        if !ring.filled {
            sprite.color.set_alpha(empty);
            continue;
        }
        let lit = charge_ring_frame(tied(stats.wishes.tree.as_ref(), ring.ribbon, &tuning.wishes));
        visibility.set_if_neq(if lit.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some((lit, atlas)) = lit.zip(sprite.texture_atlas.as_mut()) {
            atlas.index = lit;
        }
    }
}

/// The ribbon the hero stands by swells until it is tied.
fn grow_ribbons(
    stats: Res<RunStats>,
    tuning: Res<Tuning>,
    mut shown: Query<(&Part, &mut Transform), Without<Ring>>,
) {
    for (part, mut transform) in &mut shown {
        let Some(index) = part.ribbon else { continue };
        let along = tied(stats.wishes.tree.as_ref(), index, &tuning.wishes);
        let scale = Vec2::splat(1.0 + TYING * along).extend(1.0);
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

fn spawn_labels(mut commands: Commands) {
    for index in 0..BELOW.len() {
        commands.spawn((
            Label(index),
            Text2d::default(),
            theme::text_font(FONT_SIZE),
            TextColor(theme::PARCHMENT),
            Text2dShadow { offset: Vec2::new(5.0, -5.0), color: Color::BLACK.with_alpha(0.85) },
            Visibility::Hidden,
            DespawnOnExit(GameState::InRun),
        ));
    }
}

/// The ribbon nearer to `hero`, if its words are to be told.
fn told(tree: &Tree, hero: Vec2, rules: &WishRules) -> Option<(Vec2, Wish)> {
    (0..tree.ribbons.len())
        .map(|index| (Vec2::from(tree.ribbon(index, rules)), tree.ribbons[index]))
        .filter(|(at, _)| at.distance(hero) <= TOLD_FROM)
        .min_by(|a, b| a.0.distance(hero).total_cmp(&b.0.distance(hero)))
}

fn show_label(
    stats: Res<RunStats>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    hero: Query<&Transform, (With<Player>, Without<Label>)>,
    // A banner stands in the same place.
    banners: Query<(), With<Banner>>,
    mut labels: Query<(&Label, &mut Transform, &mut Visibility, &mut Text2d, &mut TextColor)>,
) {
    let lang = language.0;
    let told = hero
        .single()
        .ok()
        .filter(|_| banners.is_empty())
        .zip(stats.wishes.tree.as_ref())
        .and_then(|(hero, tree)| told(tree, hero.translation.truncate(), &tuning.wishes));
    let view = ViewAngle::get();
    let (rotation, squash) = view.camera();
    for (label, mut transform, mut visibility, mut line, mut color) in &mut labels {
        let Some((at, wish)) = told else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let (key, dyed, scale) = match label.0 {
            0 => (Key::WishName(wish), dye(wish), NAME_SCALE),
            1 => (Key::WishGift(wish), theme::PARCHMENT, LINE_SCALE),
            2 => (Key::WishPrice(wish), theme::FLAME, LINE_SCALE),
            _ => (Key::WishStand, theme::EMBER, LINE_SCALE),
        };
        let under = at + view.to_ground(Vec2::NEG_Y * BELOW[label.0]);
        *transform =
            Transform { translation: under.extend(layer::FX + 1.0), rotation, scale: squash * scale };
        color.set_if_neq(TextColor(dyed));
        // Laid out again only when it changes.
        let words = upper(lang, text(lang, key));
        if line.0 != words {
            line.0 = words;
        }
    }
}

/// Keeps a small ring in the tied ribbon's colour at the hero's feet.
fn wear_ribbon(
    mut commands: Commands,
    stats: Res<RunStats>,
    library: Res<SpriteLibrary>,
    hero: Query<&Transform, (With<Player>, Without<Worn>)>,
    mut worn: Query<(Entity, &Worn, &mut Transform)>,
) {
    let bound = stats.wishes.bound.map(|(wish, _)| wish);
    let Ok(hero) = hero.single() else { return };
    let place = ring_place(hero.translation.truncate(), RING_Z, WORN_RADIUS);
    let mut found = false;
    for (entity, cloth, mut transform) in &mut worn {
        if Some(cloth.0) == bound {
            (*transform, found) = (place, true);
        } else {
            commands.entity(entity).despawn();
        }
    }
    if let Some(wish) = bound.filter(|_| !found) {
        let ring = whole_ring(&library, dye(wish));
        commands.spawn((Worn(wish), ring, place, DespawnOnExit(GameState::InRun)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tree_shows_with_both_ribbons_and_tells_the_nearer_one() {
        let rules = WishRules::shipped();
        assert!(parts(None, &rules).is_empty());
        let tree = Tree { at: (100.0, 50.0), ribbons: [Wish::Gale, Wish::Wrath], found: true, beside: None };
        assert_eq!(parts(Some(&tree), &rules).len(), 3);
        let told_at = |x: f32| told(&tree, Vec2::new(x, 50.0), &rules).map(|(_, wish)| wish);
        assert_eq!(
            (told_at(80.0), told_at(120.0), told_at(400.0)),
            (Some(Wish::Gale), Some(Wish::Wrath), None)
        );
    }

    #[test]
    fn only_the_ring_the_hero_stands_in_fills() {
        let rules = WishRules::shipped();
        let beside = Some((1, rules.stand / 2.0));
        let tree = Tree { at: (0.0, 0.0), ribbons: [Wish::Gale, Wish::Wrath], found: true, beside };
        assert_eq!((tied(Some(&tree), 0, &rules), tied(Some(&tree), 1, &rules)), (0.0, 0.5));
        assert_eq!(charge_ring_frame(tied(Some(&tree), 0, &rules)), None);
        assert_eq!(tied(None, 1, &rules), 0.0);
    }

    #[test]
    fn every_bargain_has_a_colour_of_its_own() {
        for (index, wish) in Wish::ALL.iter().enumerate() {
            assert!(Wish::ALL[..index].iter().all(|other| dye(*other) != dye(*wish)), "{wish:?}");
        }
    }
}
