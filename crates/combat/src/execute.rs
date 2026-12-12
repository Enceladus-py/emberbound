//! Run variety: Mercy Stroke. A lesser monster (no elite, no dragon) that
//! one of the hero's own blows leaves on its last sliver of health falls at
//! once: a blow that kills it is owed (see [`crate::blows::FollowUps`]).

use bevy::prelude::*;
use emberbound_core::{ActorKind, Armor, Elite, Health, HeroState};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::powers;

use crate::blows::{BlowLanded, FollowUps};

pub fn judge(
    mut landed: MessageReader<BlowLanded>,
    hero_state: Res<HeroState>,
    victims: Query<(&Health, Option<&Armor>), Without<Elite>>,
    mut follow_ups: ResMut<FollowUps>,
) {
    let stats = &hero_state.stats;
    for blow in landed.read() {
        if blow.fatal || !matches!(blow.victim, ActorKind::Monster(_)) {
            continue;
        }
        let Ok((health, armor)) = victims.get(blow.target) else { continue };
        if !health.is_dead() && powers::executes(stats, health.fraction()) {
            // Enough to fell it through its armour; struck from where it
            // stands, so no shield turns it and nothing is thrown.
            let lethal = health.current() + armor.map_or(0.0, |armor| armor.0) + 1.0;
            follow_ups.owe(blow.target, AttackProfile::flat(lethal, 0.0), blow.position);
        }
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::bestiary::{BossKind, MonsterKind};
    use emberbound_domain::objective::EliteTrait;

    use super::*;

    fn app(below: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<BlowLanded>()
            .init_resource::<HeroState>()
            .init_resource::<FollowUps>()
            .add_systems(Update, judge);
        app.world_mut().resource_mut::<HeroState>().stats.execute_below = below;
        app
    }

    fn wounded(app: &mut App, left: f32) -> Entity {
        let mut health = Health::full(100.0);
        health.damage(100.0 - left);
        app.world_mut().spawn((health, Armor(2.0))).id()
    }

    fn land(app: &mut App, target: Entity, victim: ActorKind) {
        let blow =
            BlowLanded { target, victim, amount: 10.0, critical: false, position: Vec2::ONE, fatal: false };
        app.world_mut().write_message(blow);
        app.update();
    }

    fn owed(app: &mut App) -> usize {
        let mut follow_ups = app.world_mut().resource_mut::<FollowUps>();
        let owed = if follow_ups.is_empty() { 0 } else { 1 };
        *follow_ups = FollowUps::default();
        owed
    }

    #[test]
    fn a_monster_on_its_last_sliver_is_owed_a_killing_blow() {
        let mut app = app(0.08);
        let slime = ActorKind::Monster(MonsterKind::Slime);
        let low = wounded(&mut app, 5.0);
        land(&mut app, low, slime);
        assert_eq!(owed(&mut app), 1);
        let hale = wounded(&mut app, 40.0);
        land(&mut app, hale, slime);
        assert_eq!(owed(&mut app), 0, "not low enough");
    }

    #[test]
    fn elites_dragons_and_the_kutless_are_spared() {
        let mut app = app(0.08);
        let elite = wounded(&mut app, 5.0);
        app.world_mut().entity_mut(elite).insert(Elite { quirk: EliteTrait::Swift, size: 1.3 });
        land(&mut app, elite, ActorKind::Monster(MonsterKind::Slime));
        assert_eq!(owed(&mut app), 0, "an elite stands");
        let dragon = wounded(&mut app, 5.0);
        land(&mut app, dragon, ActorKind::Dragon(BossKind::AshenTyrant));
        assert_eq!(owed(&mut app), 0, "a dragon stands");

        let mut app = self::app(0.0);
        let low = wounded(&mut app, 1.0);
        land(&mut app, low, ActorKind::Monster(MonsterKind::Slime));
        assert_eq!(owed(&mut app), 0);
    }
}
