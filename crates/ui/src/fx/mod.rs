//! World-space feedback during a run: the aim pointer, damage numbers, hit
//! flashes, a perfect dodge, foes knocked into things, the dragon duet, hit reactions, particle effects, the Dragon Whistle's cue and a
//! boss's fog. Purely cosmetic; everything is run-scoped.

mod aim;
mod chain;
mod clash;
mod damage_numbers;
mod dodge;
mod flash;
mod fog;
mod merchant;
mod particles;
mod pickup_text;
mod recoil;
mod whistle;

use bevy::camera::visibility::NoFrustumCulling;
use bevy::prelude::*;

pub(crate) fn plugin(app: &mut App) {
    app.add_plugins((
        aim::plugin,
        chain::plugin,
        clash::plugin,
        damage_numbers::plugin,
        dodge::plugin,
        flash::plugin,
        fog::plugin,
        merchant::plugin,
        particles::plugin,
        pickup_text::plugin,
        recoil::plugin,
        whistle::plugin,
    ))
    .add_systems(Startup, keep_text_laid_out);
}

/// An empty text that is always in sight. Bevy lays out changed words on the
/// field only if some `Text2d` was in sight the frame before, and else forgets
/// that they changed: they would come up with what they last said (#634).
fn keep_text_laid_out(mut commands: Commands) {
    commands.spawn((Text2d::default(), NoFrustumCulling));
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::{
        ActorKind, CorePlugin, DamageApplied, FxKind, FxRequest, FxRng, GameRng, GameState,
    };

    use emberbound_domain::ports::RandomSource;

    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, plugin));
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        app
    }

    /// Requests `bursts` ember bursts and as many damage numbers, then
    /// returns the next draws of the gameplay and the FX rng.
    fn play_effects(bursts: usize) -> (u64, f32) {
        let mut app = app();
        for i in 0..bursts {
            let position = Vec2::splat(i as f32);
            app.world_mut().write_message(FxRequest::scattered(FxKind::EmberBurst, position, 10.0));
            app.world_mut().write_message(DamageApplied {
                target: Entity::PLACEHOLDER,
                victim: ActorKind::Hero,
                amount: 3.0,
                critical: false,
                position,
                fatal: false,
            });
        }
        app.update();
        let gameplay = app.world_mut().resource_mut::<GameRng>().next_u64();
        let fx = app.world_mut().resource_mut::<FxRng>().next_f32();
        (gameplay, fx)
    }

    #[test]
    fn effects_never_draw_from_the_gameplay_rng() {
        let (quiet, quiet_fx) = play_effects(0);
        let (busy, busy_fx) = play_effects(5);
        assert_eq!(quiet, busy, "more particles must not shift gameplay randomness");
        assert_ne!(quiet_fx, busy_fx, "the effects did draw, from their own rng");
    }
}
