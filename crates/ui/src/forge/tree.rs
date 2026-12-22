//! How the Forge's tree is drawn (#423): each node a carved medallion with a
//! picture of its own, its stone dull until it can be had and its rim in the
//! branch's colour once it is; each link a channel in the dark that fills with
//! running embers when both its ends are owned; and behind each branch its
//! great emblem, brighter the more of the branch is owned, with its name and
//! how far it has come. The nodes that can be bought next pulse.

use bevy::prelude::*;
use emberbound_core::{Language, PlayerProfile, SpriteId, SpriteLibrary, Tuning};
use emberbound_domain::forge::{Branch, ForgeBuild, ForgeNode, ForgeTable, NodeKind};
use emberbound_domain::lexicon::Key;

use super::{SPACING, View, ZOOMS, branch_color, node_size};
use crate::theme::{self, font};
use crate::widgets::{label, say_with, set_text, text_shadow};

/// Screen pixels to an art pixel of a medallion at zoom 1, and of an emblem.
const ART: f32 = 2.0;
const EMBLEM: f32 = 5.0;
/// The three branches with an emblem, in the sheet's order.
pub(super) const BRANCHES: [Branch; 3] = [Branch::Blade, Branch::Hearth, Branch::Ember];
/// A channel's width and the bead's side in logical pixels at zoom 1, and the
/// spacing of its beads.
const CHANNEL: f32 = 10.0;
const BEAD: f32 = 5.0;
const BEAD_EVERY: f32 = 11.0;
/// How fast embers run along an owned channel (beads a second), and how many
/// beads lie between two bright ones.
const RUN: f32 = 7.0;
const WAVE: f32 = 6.0;
/// How often a second a node to buy next pulses.
const PULSE_HZ: f32 = 0.7;
/// Seconds a node just bought blazes.
const BLAZE_SECONDS: f32 = 0.7;

/// A part of a node's medallion: what it is, and its art's side in pixels.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Halo,
    Stone,
    Rim,
    Picture,
}

impl Part {
    pub(super) fn sprite(self) -> SpriteId {
        match self {
            Part::Halo => SpriteId::ForgeHalo,
            Part::Stone => SpriteId::ForgeStones,
            Part::Rim => SpriteId::ForgeRims,
            Part::Picture => SpriteId::ForgeNodes,
        }
    }
}

/// The medallion layer of a node.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Layer(pub(super) ForgeNode, pub(super) Part);

/// Seconds a node just bought still blazes.
#[derive(Component, Debug)]
pub(super) struct Blaze(f32);

/// A link between two nodes: a channel in the dark.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Link(pub(super) ForgeNode, pub(super) ForgeNode);

/// A bead of ember in a link's channel, counted from the end nearer the start.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Bead {
    link: (ForgeNode, ForgeNode),
    index: usize,
}

/// A branch's emblem, and the words by it.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Emblem(Branch);
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Banner(Branch);
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct BannerText(Branch);

fn kind_frame(kind: NodeKind) -> usize {
    match kind {
        NodeKind::Small => 0,
        NodeKind::Notable => 1,
        NodeKind::Keystone => 2,
        NodeKind::Start => 3,
    }
}

/// The frame of `part` that shows `node`, its stone polished if `polished`.
pub(super) fn frame(node: ForgeNode, kind: NodeKind, part: Part, polished: bool) -> usize {
    match part {
        Part::Halo => 0,
        Part::Stone => kind_frame(kind) + if polished { 4 } else { 0 },
        Part::Rim => kind_frame(kind),
        Part::Picture => ForgeNode::ALL.iter().position(|&each| each == node).unwrap_or(0),
    }
}

/// How a node stands in the active build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Standing {
    Owned,
    /// Linked to an owned one: it can be bought next.
    Open,
    Shut,
}

pub(super) fn standing(node: ForgeNode, build: &ForgeBuild, table: &ForgeTable) -> Standing {
    if build.owns(node) {
        Standing::Owned
    } else if build.can_reach(node, table) {
        Standing::Open
    } else {
        Standing::Shut
    }
}

/// How many of `branch`'s nodes `build` owns, and how many it has.
fn progress(branch: Branch, build: &ForgeBuild) -> (usize, usize) {
    let of_branch = || ForgeNode::ALL.iter().filter(move |node| node.branch() == branch);
    (of_branch().filter(|&&node| build.owns(node)).count(), of_branch().count())
}

/// The middle of `branch`'s nodes, in node spacings, y up.
fn heart(branch: Branch, table: &ForgeTable) -> Vec2 {
    let spots: Vec<Vec2> =
        table.nodes.iter().filter(|spec| spec.node.branch() == branch).map(|spec| spec.at.into()).collect();
    spots.iter().sum::<Vec2>() / spots.len().max(1) as f32
}

/// Where `branch`'s name begins, in node spacings, y up, clear of its nodes at
/// any zoom: the Hearth's ends there instead, growing away from the tree.
fn banner_at(branch: Branch) -> Vec2 {
    match branch {
        Branch::Hearth => Vec2::new(-2.85, 0.1),
        Branch::Ember => Vec2::new(2.85, 0.1),
        _ => Vec2::new(0.75, 1.1),
    }
}

pub(super) fn layer(
    library: &SpriteLibrary,
    sprite: SpriteId,
    frame: usize,
    tint: Color,
) -> impl Bundle + use<> {
    (
        ImageNode::from_atlas_image(
            library.image(sprite),
            TextureAtlas { layout: library.layout(sprite), index: frame },
        )
        .with_color(tint)
        // Sized here, not by its picture: a pulse then costs no layout.
        .with_mode(NodeImageMode::Stretch),
        Node { position_type: PositionType::Absolute, ..default() },
        Pickable::IGNORE,
    )
}

/// The emblems and the links, which lie under the nodes.
pub(super) fn spawn_ground(anchor: &mut ChildSpawnerCommands, library: &SpriteLibrary, table: &ForgeTable) {
    for (index, &branch) in BRANCHES.iter().enumerate() {
        anchor.spawn((Emblem(branch), layer(library, SpriteId::ForgeEmblems, index, Color::NONE)));
    }
    for spec in &table.nodes {
        for &other in &spec.links {
            let ends = Vec2::from(spec.at).distance(table.spec(other).at.into()) * SPACING;
            let beads = (ends / BEAD_EVERY).round().max(1.0) as usize;
            anchor
                .spawn((
                    Link(other, spec.node),
                    Pickable::IGNORE,
                    Node {
                        position_type: PositionType::Absolute,
                        border: px(2).vertical(),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceEvenly,
                        ..default()
                    },
                    BackgroundColor(theme::NIGHT),
                    BorderColor::all(theme::PANEL),
                    UiTransform::IDENTITY,
                ))
                .with_children(|channel| {
                    for index in 0..beads {
                        channel.spawn((
                            Bead { link: (other, spec.node), index },
                            Pickable::IGNORE,
                            Node::default(),
                            BackgroundColor(theme::PANEL_BORDER),
                        ));
                    }
                });
        }
    }
}

/// The medallion of `node`, in its button.
pub(super) fn spawn_medallion(
    button: &mut ChildSpawnerCommands,
    library: &SpriteLibrary,
    node: ForgeNode,
    kind: NodeKind,
) {
    for part in [Part::Halo, Part::Stone, Part::Rim, Part::Picture] {
        let drawn = layer(library, part.sprite(), frame(node, kind, part, false), Color::NONE);
        button.spawn((Layer(node, part), drawn));
    }
}

/// The branches' names, over the nodes.
pub(super) fn spawn_banners(anchor: &mut ChildSpawnerCommands) {
    for branch in BRANCHES {
        anchor.spawn((
            Banner(branch),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: px(BANNER),
                justify_content: if branch == Branch::Hearth {
                    JustifyContent::FlexEnd
                } else {
                    JustifyContent::FlexStart
                },
                ..default()
            },
            children![(
                BannerText(branch),
                label("", font::BODY, branch_color(branch)),
                text_shadow(font::BODY)
            )],
        ));
    }
}

/// How wide a branch's name may be, in design pixels.
const BANNER: f32 = 260.0;

/// Lays the drawing out for the view, as `super::place_tree` does the nodes.
#[allow(clippy::type_complexity)]
pub(super) fn place(
    view: Option<Res<View>>,
    scale: Option<Res<UiScale>>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    mut layers: Query<(&Layer, &mut Node), (Without<Link>, Without<Bead>)>,
    mut links: Query<(&Link, &mut Node, &mut UiTransform), Without<Bead>>,
    mut beads: Query<&mut Node, With<Bead>>,
    mut emblems: Query<
        (&mut Node, Option<&Emblem>, Option<&Banner>),
        (Or<(With<Emblem>, With<Banner>)>, Without<Layer>, Without<Link>, Without<Bead>),
    >,
) {
    let Some(view) = view else { return };
    let ui = 1.0 / scale.map_or(1.0, |scale| scale.0).max(0.01);
    let zoom = ZOOMS[view.zoom];
    let spot = |at: Vec2| (at * Vec2::new(1.0, -1.0) * SPACING * zoom + view.pan) * ui;
    let at = |node: ForgeNode| spot(tuning.forge.spec(node).at.into());
    let put = |node: &mut Mut<Node>, corner: Vec2, size: Vec2| {
        let wanted = (px(corner.x), px(corner.y), px(size.x), px(size.y));
        if (node.left, node.top, node.width, node.height) != wanted {
            (node.left, node.top, node.width, node.height) = wanted;
        }
    };
    for (&Layer(id, part), mut node) in &mut layers {
        // Centred in the node's button.
        let side = node_size(tuning.forge.spec(id).kind, zoom) * ui;
        let size = library.size(part.sprite()) * ART * zoom * ui;
        put(&mut node, (Vec2::splat(side) - size) * 0.5, size);
    }
    for (&Link(from, to), mut node, mut transform) in &mut links {
        let (a, b) = (at(from), at(to));
        let size = Vec2::new(a.distance(b), CHANNEL * zoom * ui);
        put(&mut node, (a + b - size) * 0.5, size);
        let turn = Rot2::radians((b - a).to_angle());
        if transform.rotation != turn {
            transform.rotation = turn;
        }
    }
    let bead = px(BEAD * zoom * ui);
    for mut node in &mut beads {
        if node.width != bead {
            (node.width, node.height) = (bead, bead);
        }
    }
    for (mut node, emblem, banner) in &mut emblems {
        if let Some(&Emblem(branch)) = emblem {
            let size = library.size(SpriteId::ForgeEmblems) * EMBLEM * zoom * ui;
            put(&mut node, spot(heart(branch, &tuning.forge)) - size * 0.5, size);
        } else if let Some(&Banner(branch)) = banner {
            let begins = spot(banner_at(branch));
            let left = if branch == Branch::Hearth { begins.x - BANNER } else { begins.x };
            let wanted = (px(left), px(begins.y - font::BODY * 0.6));
            if (node.left, node.top) != wanted {
                (node.left, node.top) = wanted;
            }
        }
    }
}

/// Lights the drawing by the active build.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn light(
    time: Res<Time>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    view: Option<Res<View>>,
    mut commands: Commands,
    mut layers: Query<(Entity, &Layer, &mut ImageNode, Option<&mut Blaze>), Without<Emblem>>,
    mut emblems: Query<(&Emblem, &mut ImageNode)>,
    mut beads: Query<(&Bead, &mut BackgroundColor)>,
    mut banners: Query<(&BannerText, &mut Text)>,
    mut owned: Local<Option<(usize, ForgeBuild)>>,
) {
    let Some(view) = view else { return };
    let (build, forge) = (profile.forge.active(), &tuning.forge);
    let now = time.elapsed_secs();
    // What was bought since the last look, on the same build, blazes.
    let slot = profile.forge.active_slot();
    let new = |node: ForgeNode| {
        owned.as_ref().is_some_and(|(at, before)| *at == slot && !view.is_added() && !before.owns(node))
            && build.owns(node)
    };
    let pulse = 0.5 + 0.5 * (now * PULSE_HZ * std::f32::consts::TAU).sin();
    for (entity, &Layer(node, part), mut image, blaze) in &mut layers {
        let tint = branch_color(node.branch());
        let standing = standing(node, build, forge);
        let picked = node == view.picked;
        let mut heat = 0.0;
        if let Some(mut blaze) = blaze {
            blaze.0 -= time.delta_secs();
            heat = (blaze.0 / BLAZE_SECONDS).clamp(0.0, 1.0);
            if blaze.0 <= 0.0 {
                commands.entity(entity).remove::<Blaze>();
            }
        } else if part == Part::Halo && new(node) {
            commands.entity(entity).insert(Blaze(BLAZE_SECONDS));
        }
        let color = match part {
            Part::Halo if heat > 0.0 && standing == Standing::Owned => theme::PARCHMENT.with_alpha(heat),
            Part::Halo if picked => theme::PARCHMENT.with_alpha(0.32),
            Part::Halo => match standing {
                Standing::Owned => tint.with_alpha(0.2),
                Standing::Open => tint.with_alpha(0.08 + 0.42 * pulse),
                Standing::Shut => Color::NONE,
            },
            Part::Stone => Color::WHITE,
            Part::Rim if picked => theme::PARCHMENT,
            Part::Rim => match standing {
                Standing::Owned => tint,
                Standing::Open => tint.mix(&theme::NIGHT, 0.25),
                Standing::Shut => Color::srgb(0.42, 0.4, 0.55),
            },
            Part::Picture => match standing {
                Standing::Owned => Color::WHITE,
                Standing::Open => Color::srgb(0.82, 0.82, 0.86),
                Standing::Shut => Color::srgb(0.38, 0.37, 0.48),
            },
        };
        if image.color != color {
            image.color = color;
        }
        if matches!(part, Part::Stone | Part::Rim) {
            let wanted = frame(node, forge.spec(node).kind, part, standing != Standing::Shut);
            if image.texture_atlas.as_ref().is_some_and(|atlas| atlas.index != wanted)
                && let Some(atlas) = image.texture_atlas.as_mut()
            {
                atlas.index = wanted;
            }
        }
    }
    for (&Bead { link: (from, to), index }, mut fill) in &mut beads {
        // In the colour of its outer end (the bridges' own, where it is one).
        let tint = branch_color(to.branch());
        let color = match (build.owns(from), build.owns(to)) {
            (true, true) => {
                // Embers running outward: a bright bead, its tail behind it.
                let phase = (now * RUN - index as f32).rem_euclid(WAVE) / WAVE;
                tint.mix(&theme::PARCHMENT, (1.0 - phase * 2.0).max(0.0)).with_alpha(1.0 - phase * 0.45)
            }
            // The way on from what is owned.
            (true, false) | (false, true) => tint.with_alpha(0.4),
            (false, false) => theme::PANEL_BORDER.with_alpha(0.55),
        };
        if fill.0 != color {
            fill.0 = color;
        }
    }
    for (&Emblem(branch), mut image) in &mut emblems {
        let (have, all) = progress(branch, build);
        let share = have as f32 / all.max(1) as f32;
        let color = branch_color(branch).with_alpha(0.1 + 0.2 * share);
        if image.color != color {
            image.color = color;
        }
    }
    for (&BannerText(branch), mut text) in &mut banners {
        let (have, all) = progress(branch, build);
        set_text(&mut text, say_with(language.0, Key::ForgeBranch(branch), &[&have, &all]));
    }
    if owned.as_ref().is_none_or(|(at, before)| *at != slot || before != build) {
        *owned = Some((slot, build.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_node_has_its_own_picture_and_every_kind_its_medallion() {
        let library_frames = |id: SpriteId| emberbound_pixelart::sheet(id).frames;
        let pictures = library_frames(SpriteId::ForgeNodes);
        assert_eq!(pictures.len(), ForgeNode::ALL.len());
        for (index, picture) in pictures.iter().enumerate() {
            assert!(!pictures[..index].contains(picture), "{:?}", ForgeNode::ALL[index]);
        }
        assert_eq!(library_frames(SpriteId::ForgeStones).len(), 8);
        assert_eq!(library_frames(SpriteId::ForgeRims).len(), 4);
        assert_eq!(library_frames(SpriteId::ForgeEmblems).len(), BRANCHES.len());
    }

    #[test]
    fn a_branch_counts_what_is_owned_of_it() {
        let build = ForgeBuild::of([ForgeNode::BladeEdge, ForgeNode::BladeHaste, ForgeNode::HearthVigor]);
        assert_eq!(progress(Branch::Blade, &build), (2, 9));
        assert_eq!(progress(Branch::Hearth, &build), (1, 9));
        assert_eq!(progress(Branch::Ember, &build), (0, 9));
    }

    #[test]
    fn no_name_stands_on_a_node() {
        let table = ForgeTable::shipped();
        for branch in BRANCHES {
            for spec in &table.nodes {
                // Its words run some three spacings from where it begins, on
                // the side it grows to, at the closest zoom twice as far.
                let apart = Vec2::from(spec.at) - banner_at(branch);
                let along = if branch == Branch::Hearth { -apart.x } else { apart.x };
                let under = (-0.4..6.0).contains(&along) && apart.y.abs() < 0.6;
                assert!(!under, "{branch:?} on {:?}", spec.node);
            }
        }
    }
}
