//! The Chain Flail's chain, link by link between the hero and the ball: it
//! strikes too (`emberbound_combat`'s flail), so it has to be seen. Drawn
//! from where the two are, so the run itself holds nothing more for it.

use bevy::prelude::*;
use emberbound_core::{GameState, Player, SpriteId, SpriteLibrary, layer};

/// World units between two links.
const SPACING: f32 = 5.0;
/// The most links drawn: enough for the longest reach.
const MOST: usize = 24;

#[derive(Component)]
struct Link(usize);

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Update, show_chain.run_if(in_state(GameState::InRun)));
}

/// Where the links hang on a chain from `hero` to `ball`, both ends left out.
fn links(hero: Vec2, ball: Vec2) -> impl Iterator<Item = Vec2> {
    let count = ((hero.distance(ball) / SPACING) as usize).clamp(1, MOST + 1);
    (1..count).map(move |index| hero.lerp(ball, index as f32 / count as f32))
}

type Balls<'w, 's> = Query<
    'w,
    's,
    (&'static Sprite, &'static Transform, &'static Visibility),
    (Without<Link>, Without<Player>),
>;

fn show_chain(
    mut commands: Commands,
    library: Res<SpriteLibrary>,
    hero: Query<&Transform, (With<Player>, Without<Link>)>,
    balls: Balls,
    mut chain: Query<(&Link, &mut Transform, &mut Visibility)>,
) {
    let art = library.image(SpriteId::FlailBall);
    let ball = balls.iter().find(|(sprite, ..)| sprite.image == art);
    let Some((_, ball, shown)) = ball else { return };
    if chain.is_empty() {
        for index in 0..MOST {
            commands.spawn((
                Link(index),
                library.sprite(SpriteId::ChainLink),
                Transform::from_xyz(0.0, 0.0, layer::PROJECTILE),
                Visibility::Hidden,
                DespawnOnExit(GameState::InRun),
            ));
        }
        return;
    }
    let hangs = hero.single().ok().filter(|_| *shown != Visibility::Hidden);
    let places: Vec<Vec2> = hangs.map_or_else(Vec::new, |hero| {
        links(hero.translation.truncate(), ball.translation.truncate()).collect()
    });
    for (&Link(index), mut transform, mut visibility) in &mut chain {
        match places.get(index) {
            Some(at) => {
                transform.translation = at.extend(transform.translation.z);
                visibility.set_if_neq(Visibility::Inherited);
            }
            None => _ = visibility.set_if_neq(Visibility::Hidden),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_links_hang_between_the_hero_and_the_ball() {
        let (hero, ball) = (Vec2::new(10.0, 0.0), Vec2::new(40.0, 0.0));
        let hung: Vec<Vec2> = links(hero, ball).collect();
        assert_eq!(hung.len(), 5);
        assert!(hung.iter().all(|link| link.x > hero.x && link.x < ball.x && link.y == 0.0), "{hung:?}");
        assert_eq!(links(hero, hero).count(), 0);
        assert!(links(hero, Vec2::new(5_000.0, 0.0)).count() <= MOST);
    }
}
