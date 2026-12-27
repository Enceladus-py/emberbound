//! Hit reactions: a struck monster or elder dragon squashes for a moment
//! (wider and shorter, springing back), on top of the hit flash. Drawn
//! through the sprite's size only: its tint belongs to the hit flash and
//! its transform to gameplay, whose telegraphs (a lunge's wind-up, a
//! dragon's swell) scale it.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use emberbound_core::{ActorKind, DamageApplied, GameState};

/// Seconds a squash takes to spring back.
const RECOIL_SECONDS: f32 = 0.14;
/// How much wider (and shorter) a struck body gets, as a share of its size.
/// Elder dragons are big and heavy: they barely give.
const MONSTER_SQUASH: f32 = 0.22;
const DRAGON_SQUASH: f32 = 0.08;
/// A critical hit squashes harder.
const CRITICAL: f32 = 1.5;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Recoils>().add_systems(OnExit(GameState::InRun), forget_recoils).add_systems(
        Update,
        (start_recoils.run_if(not(emberbound_core::catching_up)), spring_back)
            .chain()
            .run_if(in_state(GameState::InRun)),
    );
}

/// Per struck body: seconds of recoil left, and how hard it was squashed.
/// Kept here rather than as a component so nothing is ever inserted on an
/// entity that may be gone.
#[derive(Resource, Default)]
struct Recoils(HashMap<Entity, (f32, f32)>);

fn forget_recoils(mut recoils: ResMut<Recoils>) {
    recoils.0.clear();
}

/// How hard a hit squashes what it struck; the hero and the slain don't.
fn squash(hit: &DamageApplied) -> Option<f32> {
    let squash = match hit.victim {
        ActorKind::Hero => return None,
        _ if hit.fatal => return None,
        ActorKind::Monster(_) => MONSTER_SQUASH,
        ActorKind::Dragon(_) => DRAGON_SQUASH,
    };
    Some(if hit.critical { squash * CRITICAL } else { squash })
}

fn start_recoils(mut hits: MessageReader<DamageApplied>, mut recoils: ResMut<Recoils>) {
    for hit in hits.read() {
        if let Some(squash) = squash(hit) {
            recoils.0.insert(hit.target, (RECOIL_SECONDS, squash));
        }
    }
}

/// The squash of a body `size` big, `left` seconds before it has sprung back.
fn squashed(size: Vec2, squash: f32, left: f32) -> Vec2 {
    let k = squash * (left / RECOIL_SECONDS).clamp(0.0, 1.0);
    size * Vec2::new(1.0 + k, 1.0 - k)
}

fn spring_back(
    time: Res<Time>,
    layouts: Res<Assets<TextureAtlasLayout>>,
    mut recoils: ResMut<Recoils>,
    mut sprites: Query<&mut Sprite>,
) {
    if recoils.0.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    recoils.0.retain(|&entity, (left, squash)| {
        let Ok(mut sprite) = sprites.get_mut(entity) else { return false };
        *left -= dt;
        if *left <= 0.0 {
            sprite.custom_size = None;
            return false;
        }
        let size = sprite
            .texture_atlas
            .as_ref()
            .and_then(|atlas| Some(layouts.get(&atlas.layout)?.textures.get(atlas.index)?.size().as_vec2()));
        if let Some(size) = size {
            sprite.custom_size = Some(squashed(size, *squash, *left));
        }
        true
    });
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::{CorePlugin, SpriteId, SpriteLibrary};
    use emberbound_domain::bestiary::{BossKind, MonsterKind};

    use super::*;

    fn hit(target: Entity, victim: ActorKind, critical: bool, fatal: bool) -> DamageApplied {
        DamageApplied { target, victim, amount: 5.0, critical, position: Vec2::ZERO, fatal }
    }

    #[test]
    fn monsters_give_more_than_dragons_and_crits_more_than_plain_hits() {
        let e = Entity::PLACEHOLDER;
        let slime = ActorKind::Monster(MonsterKind::Slime);
        let plain = squash(&hit(e, slime, false, false)).unwrap();
        assert!(squash(&hit(e, slime, true, false)).unwrap() > plain);
        assert!(squash(&hit(e, ActorKind::Dragon(BossKind::MossWyrm), false, false)).unwrap() < plain);
        assert_eq!(squash(&hit(e, ActorKind::Hero, false, false)), None);
        assert_eq!(squash(&hit(e, slime, false, true)), None, "the slain are gone");
    }

    #[test]
    fn a_squash_is_wider_and_shorter_and_springs_back() {
        let size = Vec2::new(16.0, 16.0);
        let hit = squashed(size, MONSTER_SQUASH, RECOIL_SECONDS);
        assert!(hit.x > size.x && hit.y < size.y);
        let later = squashed(size, MONSTER_SQUASH, RECOIL_SECONDS * 0.5);
        assert!(later.x < hit.x && later.x > size.x);
        assert_eq!(squashed(size, MONSTER_SQUASH, 0.0), size);
    }

    #[test]
    fn a_struck_monster_squashes_then_returns_to_its_size() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, plugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.02)));
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        let sprite = app.world().resource::<SpriteLibrary>().sprite(SpriteId::Slime);
        let slime = app.world_mut().spawn(sprite).id();

        app.world_mut().write_message(hit(slime, ActorKind::Monster(MonsterKind::Slime), false, false));
        app.update();
        let size = app.world().get::<Sprite>(slime).unwrap().custom_size.expect("squashed");
        assert!(size.x > size.y, "{size}");

        for _ in 0..10 {
            app.update();
        }
        assert_eq!(app.world().get::<Sprite>(slime).unwrap().custom_size, None, "sprung back");
    }
}
