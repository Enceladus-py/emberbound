//! Checks on how the gameplay step is put together.

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};
    use bevy::prelude::*;
    use bevy::state::app::StatesPlugin;

    /// Every plugin that adds gameplay systems, without a window or renderer.
    fn gameplay_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, AssetPlugin::default()))
            // Presentation resources some plugins create while building.
            .init_asset::<Image>()
            .init_asset::<TextureAtlasLayout>()
            .init_asset::<Mesh>()
            .init_asset::<ColorMaterial>()
            .add_plugins(emberbound_core::CorePlugin)
            .add_plugins((crate::session::SessionPlugin, crate::commands::CommandsPlugin))
            .add_plugins((
                emberbound_world::WorldPlugin,
                emberbound_combat::CombatPlugin,
                emberbound_monsters::MonstersPlugin,
            ));
        app
    }

    /// Two systems that touch the same data with no order between them run
    /// in either order on a multi-threaded executor, so a run would not play
    /// out the same twice. Order them (see `emberbound_core::Owner`).
    #[test]
    fn no_two_gameplay_systems_race_for_the_same_data() {
        let mut app = gameplay_app();
        let world = app.world_mut();
        let mut schedule = world.resource_mut::<Schedules>().remove(FixedUpdate).expect("gameplay step");
        schedule
            .set_build_settings(ScheduleBuildSettings { ambiguity_detection: LogLevel::Error, ..default() });
        if let Err(error) = schedule.initialize(world) {
            panic!("{}", error.to_string(schedule.graph(), world));
        }
    }
}
