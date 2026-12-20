//! Off-screen pointers: a pulsing ember at the edge of the screen, on the
//! line from the middle of the view towards the elder dragon, and a pale
//! one towards the nearest place an objective still sends the hero to (a
//! relic, shrine, beacon, ember or home), while they are out of sight.
//!
//! Presentation only: reads where things are and changes nothing in the
//! run.

use bevy::prelude::*;
use emberbound_core::{Dragon, GameState, Health, MainCamera, RunStats};

use crate::theme;

/// How far in from the screen's edges the pointers sit, as a fraction of
/// its width and height: clear of the rounded corners and the HUD's rim.
const INSET: Vec2 = Vec2::new(0.035, 0.06);
/// Side of a pointer, in design pixels.
const SIZE: f32 = 14.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, point.run_if(in_state(GameState::InRun)));
}

/// What a pointer points at.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Pointer {
    Dragon,
    /// The nearest objective place still to visit.
    Relic,
}

/// The pointers, laid over the whole screen.
pub(super) fn pointers() -> impl Bundle {
    let pointer = |target: Pointer, fill: Color, rim: Color| {
        (
            target,
            Pickable::IGNORE,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                width: px(SIZE),
                height: px(SIZE),
                margin: UiRect::new(px(-SIZE / 2.0), px(0), px(-SIZE / 2.0), px(0)),
                border: px(2).all(),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(rim),
        )
    };
    (
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
        children![
            pointer(Pointer::Dragon, theme::EMBER, theme::FLAME),
            pointer(Pointer::Relic, theme::PARCHMENT, theme::MUTED),
        ],
    )
}

/// Where on the screen to point at `target`, from its top left in
/// fractions of its size, when `view` (the world area on screen) does not
/// hold it; `None` while it is in sight. The point lies on the line from
/// the view's middle towards the target, kept `inset` from the edges.
pub(crate) fn edge_point(view: Rect, target: Vec2, inset: Vec2) -> Option<Vec2> {
    if view.width() <= 0.0 || view.height() <= 0.0 || view.contains(target) {
        return None;
    }
    let half = view.half_size();
    // The target in the view's own units: -1..1 across it, y up.
    let towards = (target - view.center()) / half;
    let reach = (Vec2::ONE - inset * 2.0).max(Vec2::splat(0.0));
    // Shrink the direction until it touches the inset edge.
    let scale = (reach.x / towards.x.abs()).min(reach.y / towards.y.abs());
    let on_edge = towards * scale.min(1.0);
    Some(Vec2::new(0.5 + on_edge.x * 0.5, 0.5 - on_edge.y * 0.5))
}

fn point(
    time: Res<Time>,
    stats: Res<RunStats>,
    dragons: Query<(&Transform, &Health), With<Dragon>>,
    camera: Query<(&Transform, &Projection), With<MainCamera>>,
    mut pointers: Query<(&Pointer, &mut Node, &mut Visibility, &mut BackgroundColor)>,
) {
    // The screen, in the camera's own units, and the way from the world into
    // them: the camera may be turned and squashed (an isometric view, #339).
    let view = camera.single().ok().and_then(|(transform, projection)| match projection {
        Projection::Orthographic(ortho) => Some((ortho.area, transform.to_matrix().inverse())),
        _ => None,
    });
    let on_screen = |p: Vec2| view.map(|(_, into)| into.transform_point3(p.extend(0.0)).truncate());
    // While several bosses stand (Kulzar's elders), the nearest one.
    let centre = camera.single().map_or(Vec2::ZERO, |(transform, _)| transform.translation.truncate());
    let dragon = dragons
        .iter()
        .filter(|(_, health)| !health.is_dead())
        .map(|(transform, _)| transform.translation.truncate())
        .min_by(|a, b| a.distance_squared(centre).total_cmp(&b.distance_squared(centre)));
    // The nearest place an objective still sends the hero to.
    let relic = stats.objectives.nearest_place(centre.into()).map(Vec2::from);
    let pulse = 0.55 + 0.45 * (time.elapsed_secs() * 5.0).sin();
    for (pointer, mut node, mut visibility, mut fill) in &mut pointers {
        let target = match pointer {
            Pointer::Dragon => dragon,
            Pointer::Relic => relic,
        };
        let at = view
            .zip(target.and_then(on_screen))
            .and_then(|((area, _), target)| edge_point(area, target, INSET));
        let Some(at) = at else {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            continue;
        };
        *visibility = Visibility::Inherited;
        node.left = percent(at.x * 100.0);
        node.top = percent(at.y * 100.0);
        fill.0.set_alpha(pulse);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view() -> Rect {
        Rect::from_center_half_size(Vec2::ZERO, Vec2::new(200.0, 100.0))
    }

    #[test]
    fn nothing_in_sight_is_pointed_at() {
        assert_eq!(edge_point(view(), Vec2::new(150.0, -80.0), INSET), None);
    }

    #[test]
    fn pointers_sit_on_the_edge_towards_the_target() {
        let right = edge_point(view(), Vec2::new(900.0, 0.0), Vec2::ZERO).expect("off to the right");
        assert!((right - Vec2::new(1.0, 0.5)).length() < 1e-5);
        let above = edge_point(view(), Vec2::new(0.0, 500.0), Vec2::ZERO).expect("off the top");
        assert!((above - Vec2::new(0.5, 0.0)).length() < 1e-5);
        let corner = edge_point(view(), Vec2::new(-400.0, -200.0), INSET).expect("off the corner");
        assert!(corner.x < 0.5 && corner.y > 0.5, "down and to the left");
        let slack = 1e-4;
        assert!((INSET.x - slack..=1.0 - INSET.x + slack).contains(&corner.x));
        assert!((INSET.y - slack..=1.0 - INSET.y + slack).contains(&corner.y));
    }
}
