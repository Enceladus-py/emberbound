//! Command handler: carries out the [`Command`]s waiting in the
//! [`CommandQueue`] at the start of the gameplay step.
//!
//! Debug commands (cheat keys, scenarios, tests) are handled here. Player
//! commands (`Intent`, `Hold`, `Wait`, `ChooseBoon`, `Pause`, `Resume`,
//! `SetLoadout`, `StartRun`) are not routed through the queue yet: input
//! devices still write [`emberbound_core::PlayerIntent`] directly until the
//! next part of #91, so for now they are dropped with a warning.
//!
//! The handler runs only while fighting, before [`GameSet::Input`]; commands
//! queued at other times wait for the next gameplay frame.

use bevy::prelude::*;
use emberbound_core::{
    Armor, CommandQueue, DamageRequest, Dragon, GameSet, Health, HeroState, Monster, Player, RunPhase,
    SpawnHorde, XpCollected,
};
use emberbound_domain::boons::Boon;
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::command::Command;

pub struct CommandsPlugin;

impl Plugin for CommandsPlugin {
    fn build(&self, app: &mut App) {
        // Ahead of every gameplay system, so a command lands before the hero
        // moves or swings in the same step.
        app.add_systems(
            FixedUpdate,
            apply_commands.before(GameSet::Input).run_if(in_state(RunPhase::Fighting)),
        );
    }
}

/// A blow nothing survives.
fn smite() -> AttackProfile {
    AttackProfile::flat(99_999.0, 0.0)
}

/// Drains the queue, oldest command first.
pub(crate) fn apply_commands(
    mut queue: ResMut<CommandQueue>,
    monsters: Query<(Entity, &Transform), (With<Monster>, Without<Player>)>,
    dragons: Query<(Entity, &Transform), (With<Dragon>, Without<Player>)>,
    mut player: Query<(&mut Health, &mut Armor, &mut Transform), With<Player>>,
    mut hero: ResMut<HeroState>,
    mut xp: MessageWriter<XpCollected>,
    mut damage: MessageWriter<DamageRequest>,
    mut horde: MessageWriter<SpawnHorde>,
) {
    for command in queue.drain(..) {
        match command {
            Command::GrantEmbers { amount } => {
                xp.write(XpCollected { amount });
            }
            Command::SmiteMonsters => {
                for (target, transform) in &monsters {
                    damage.write(DamageRequest {
                        target,
                        attack: smite(),
                        origin: transform.translation.truncate(),
                    });
                }
            }
            Command::SmiteDragon => {
                for (target, transform) in &dragons {
                    damage.write(DamageRequest {
                        target,
                        attack: smite(),
                        origin: transform.translation.truncate(),
                    });
                }
            }
            Command::Heal => {
                if let Ok((mut health, _, _)) = player.single_mut() {
                    health.heal(99_999.0);
                }
            }
            Command::SetHealth { value } => {
                if let Ok((mut health, _, _)) = player.single_mut() {
                    health.set_current(value);
                }
            }
            Command::GrantBoon { boon } => grant(boon, &mut hero, &mut player),
            Command::SpawnHorde { count } => {
                horde.write(SpawnHorde { count });
            }
            Command::Teleport { pos: (x, y) } if !(x.is_finite() && y.is_finite()) => {
                warn!("ignored {command:?}: not a finite position");
            }
            Command::Teleport { pos: (x, y) } => {
                if let Ok((_, _, mut transform)) = player.single_mut() {
                    transform.translation.x = x;
                    transform.translation.y = y;
                }
            }
            Command::Intent(_)
            | Command::Hold { .. }
            | Command::Wait { .. }
            | Command::ChooseBoon { .. }
            | Command::Pause
            | Command::Resume
            | Command::SetLoadout { .. }
            | Command::StartRun { .. } => {
                warn!("{command:?} is not handled through the command queue yet");
            }
        }
    }
}

/// Applies `boon` to the hero's stats and their health and armour.
fn grant(
    boon: Boon,
    hero: &mut HeroState,
    player: &mut Query<(&mut Health, &mut Armor, &mut Transform), With<Player>>,
) {
    hero.stats.apply(boon);
    if let Ok((mut health, mut armor, _)) = player.single_mut() {
        health.set_max(hero.stats.max_health);
        armor.0 = hero.stats.armor;
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::bestiary::{DragonKind, MonsterKind};

    use super::*;

    /// A hero at the origin with 50/100 health, two monsters and a dragon.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<CommandQueue>()
            .init_resource::<HeroState>()
            .add_message::<XpCollected>()
            .add_message::<DamageRequest>()
            .add_message::<SpawnHorde>()
            .add_systems(Update, apply_commands);
        let mut health = Health::full(100.0);
        health.damage(50.0);
        app.world_mut().spawn((Player, health, Armor(0.0), Transform::from_xyz(0.0, 0.0, 10.0)));
        let bat = || Monster { kind: MonsterKind::Bat, xp_reward: 1 };
        app.world_mut().spawn((bat(), Transform::from_xyz(5.0, 0.0, 0.0)));
        app.world_mut().spawn((bat(), Transform::from_xyz(-5.0, 0.0, 0.0)));
        app.world_mut()
            .spawn((Dragon { kind: DragonKind::ALL[0], xp_reward: 1 }, Transform::from_xyz(0.0, 50.0, 0.0)));
        app
    }

    fn run(app: &mut App, commands: &[Command]) {
        app.world_mut().resource_mut::<CommandQueue>().extend(commands.iter().copied());
        app.update();
        assert!(app.world().resource::<CommandQueue>().is_empty(), "the queue is drained");
    }

    fn hero_health(app: &mut App) -> f32 {
        app.world_mut().query_filtered::<&Health, With<Player>>().single(app.world()).unwrap().current()
    }

    fn written<M: Message + Clone>(app: &App) -> Vec<M> {
        let messages = app.world().resource::<Messages<M>>();
        messages.get_cursor().read(messages).cloned().collect()
    }

    #[test]
    fn smiting_hits_every_monster_or_every_dragon() {
        let mut app = app();
        run(&mut app, &[Command::SmiteMonsters]);
        assert_eq!(written::<DamageRequest>(&app).len(), 2);
        let mut app = self::app();
        run(&mut app, &[Command::SmiteDragon]);
        let hits = written::<DamageRequest>(&app);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].origin, Vec2::new(0.0, 50.0));
    }

    #[test]
    fn embers_and_hordes_become_messages() {
        let mut app = app();
        run(&mut app, &[Command::GrantEmbers { amount: 40 }, Command::SpawnHorde { count: 12 }]);
        assert_eq!(written::<XpCollected>(&app).iter().map(|m| m.amount).collect::<Vec<_>>(), [40]);
        assert_eq!(written::<SpawnHorde>(&app).iter().map(|m| m.count).collect::<Vec<_>>(), [12]);
    }

    #[test]
    fn health_commands_apply_in_order() {
        let mut app = app();
        run(&mut app, &[Command::Heal]);
        assert_eq!(hero_health(&mut app), 100.0);
        run(&mut app, &[Command::SetHealth { value: 30.0 }, Command::SetHealth { value: 12.0 }]);
        assert_eq!(hero_health(&mut app), 12.0);
    }

    #[test]
    fn granting_a_boon_updates_stats_and_the_hero() {
        let mut app = app();
        let before = app.world().resource::<HeroState>().stats.max_health;
        run(&mut app, &[Command::GrantBoon { boon: Boon::WardensVigor }]);
        let after = app.world().resource::<HeroState>().stats.max_health;
        assert!(after > before);
        let max =
            app.world_mut().query_filtered::<&Health, With<Player>>().single(app.world()).unwrap().max();
        assert_eq!(max, after);
    }

    #[test]
    fn non_finite_values_are_ignored() {
        let mut app = app();
        run(
            &mut app,
            &[
                Command::SetHealth { value: f32::NAN },
                Command::Teleport { pos: (f32::INFINITY, 0.0) },
                Command::Teleport { pos: (0.0, f32::NAN) },
            ],
        );
        assert_eq!(hero_health(&mut app), 50.0);
        let at = app
            .world_mut()
            .query_filtered::<&Transform, With<Player>>()
            .single(app.world())
            .unwrap()
            .translation;
        assert_eq!(at, Vec3::new(0.0, 0.0, 10.0));
    }

    #[test]
    fn player_commands_leave_the_game_alone() {
        let mut app = app();
        let stats = app.world().resource::<HeroState>().stats;
        run(
            &mut app,
            &[Command::Pause, Command::ChooseBoon { index: 0 }, Command::StartRun { seed: Some(1) }],
        );
        assert_eq!(app.world().resource::<HeroState>().stats, stats);
        assert_eq!(hero_health(&mut app), 50.0);
        assert!(written::<DamageRequest>(&app).is_empty());
        assert!(written::<XpCollected>(&app).is_empty());
    }

    #[test]
    fn teleport_moves_the_hero_and_keeps_its_layer() {
        let mut app = app();
        run(&mut app, &[Command::Teleport { pos: (120.0, -40.0) }]);
        let at = app
            .world_mut()
            .query_filtered::<&Transform, With<Player>>()
            .single(app.world())
            .unwrap()
            .translation;
        assert_eq!(at, Vec3::new(120.0, -40.0, 10.0));
    }
}
