//! Keeps what lies along the screen's left and right edges clear of a
//! phone's camera cut-out and rounded corners ([`Notch`]). All of it moves in
//! by the same amount, so the screens keep their shape; a screen without a
//! notch is laid out as designed.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::UiSystems;
use emberbound_core::Notch;

/// How much of a notch the design's own margins already clear, in design
/// pixels: the least any of them keeps.
const CLEARED: f32 = 20.0;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Notch>().add_systems(PostUpdate, move_in.before(UiSystems::Prepare));
}

/// The edge a node keeps to, and how far from it the design has it, in design
/// pixels.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) enum Edge {
    /// The node's `left`.
    Left(f32),
    /// The node's `right`.
    Right(f32),
    /// The node's padding, on both sides.
    Both(f32),
}

/// How far everything along the edges moves in.
#[derive(SystemParam)]
pub(crate) struct Inwards<'w> {
    notch: Option<Res<'w, Notch>>,
    scale: Option<Res<'w, UiScale>>,
}

impl Inwards<'_> {
    /// In design pixels.
    pub(crate) fn get(&self) -> f32 {
        let notch = self.notch.as_ref().map_or(0.0, |notch| notch.0);
        inwards(notch, self.scale.as_ref().map_or(1.0, |scale| scale.0))
    }
}

fn inwards(notch: f32, scale: f32) -> f32 {
    (notch / scale.max(0.01) - CLEARED).max(0.0)
}

fn move_in(inwards: Inwards, mut nodes: Query<(&Edge, &mut Node)>) {
    let by = inwards.get();
    for (&edge, mut node) in &mut nodes {
        let wanted = match edge {
            Edge::Left(own) => Node { left: px(own + by), ..node.clone() },
            Edge::Right(own) => Node { right: px(own + by), ..node.clone() },
            Edge::Both(own) => Node {
                padding: UiRect { left: px(own + by), right: px(own + by), ..node.padding },
                ..node.clone()
            },
        };
        node.set_if_neq(wanted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screen_without_a_notch_is_laid_out_as_designed() {
        assert_eq!(inwards(0.0, 0.5), 0.0);
        assert_eq!(inwards(5.0, 0.5), 0.0, "the margins clear it");
    }

    #[test]
    fn what_lies_along_the_edges_moves_in_past_the_notch() {
        let mut app = App::new();
        app.insert_resource(Notch(60.0)).insert_resource(UiScale(0.5)).add_systems(Update, move_in);
        let design = || Node { left: px(20), right: px(24), padding: UiRect::all(px(16)), ..default() };
        let world = app.world_mut();
        let [left, right, both] = [Edge::Left(20.0), Edge::Right(24.0), Edge::Both(32.0)]
            .map(|edge| world.spawn((edge, design())).id());
        app.update();
        let node = |entity| app.world().get::<Node>(entity).unwrap();
        // 60 screen pixels are 120 design pixels, 20 of them cleared already.
        assert_eq!((node(left).left, node(left).right), (px(120), px(24)));
        assert_eq!((node(right).left, node(right).right), (px(20), px(124)));
        assert_eq!((node(both).padding.left, node(both).padding.right), (px(132), px(132)));
        assert_eq!(node(both).padding.top, px(16));
    }
}
