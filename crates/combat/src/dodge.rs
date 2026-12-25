//! The perfect dodge (#555): sees which blows the hero's special move turned
//! aside early in its untouchable time, and strengthens the strike after it.
//! The rules are [`emberbound_domain::dodge`]; the numbers the progression's
//! `perfect_dodge`. The slowed time is `ui`'s: it never changes a run.
//!
//! A touch counts only if the foe would have reached the hero where the move
//! began, so dashing into the horde earns nothing, and neither does crossing
//! a lava bank.

use bevy::prelude::*;
use emberbound_core::{
    Body, ContactDamage, DamageRequest, Guarding, Health, HeroState, Invulnerable, PerfectDodged, Player,
    SignatureUsed, Team, Terrain, Tuning,
};
use emberbound_domain::dodge::Dodge;

use crate::lava;
use crate::projectile::Projectile;

#[derive(Resource, Default, Debug)]
pub struct Dodging {
    state: Dodge,
    /// Where the hero stood as the move began.
    start: Vec2,
    /// A shot met the untouchable hero this step.
    shot: bool,
    /// Seconds the hero was still untouchable at the end of the last step.
    mercy: f32,
}

pub fn reset(mut dodging: ResMut<Dodging>) {
    *dodging = Dodging::default();
}

/// Notes the start of a special move that made the hero untouchable. One
/// that did not (the Rally, or any move under a longer mercy) earns nothing.
pub fn begin(
    mut used: MessageReader<SignatureUsed>,
    hero: Single<Option<&Invulnerable>, With<Player>>,
    mut dodging: ResMut<Dodging>,
) {
    let Some(used) = used.read().last() else { return };
    // Not counted down yet: this very step's.
    if hero.is_some_and(|cover| cover.0.elapsed_secs() == 0.0) {
        let mercy = dodging.mercy;
        dodging.state.begin(mercy);
        dodging.start = used.origin;
    }
}

/// Looks for a horde shot that meets the untouchable hero: it flies on
/// through them (or back, off the Bulwark), so it never asks for damage.
pub fn see_shots(
    tuning: Res<Tuning>,
    hero: Single<(&Transform, &Body, Has<Invulnerable>, Has<Guarding>), With<Player>>,
    shots: Query<(&Transform, &Projectile)>,
    mut dodging: ResMut<Dodging>,
) {
    let (at, body, untouchable, guarding) = *hero;
    dodging.shot = false;
    if !untouchable || !dodging.state.open(&tuning.progression.perfect_dodge) {
        return;
    }
    let at = at.translation.truncate();
    let margin = if guarding { tuning.roster.bulwark().ward_margin } else { 0.0 };
    dodging.shot = shots.iter().any(|(shot, projectile)| {
        projectile.meets(Team::Hero, shot.translation.truncate(), at, body.radius + margin)
    });
}

/// Strengthens the hero's strike if a perfect dodge's bonus waits, then sees
/// whether this step's blows on the hero made one. Before `damage::resolve`,
/// which drops the blows on an untouchable hero.
#[allow(clippy::type_complexity)]
pub fn judge(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero_state: Res<HeroState>,
    terrain: Res<Terrain>,
    hero: Single<(Entity, &Transform, &Body, &Health, Has<Invulnerable>), With<Player>>,
    struck: Query<&Health, (With<Team>, Without<Player>, Without<Invulnerable>)>,
    touchers: Query<(&Transform, &Body), (With<ContactDamage>, Without<Player>)>,
    mut requests: MessageMutator<DamageRequest>,
    mut dodging: ResMut<Dodging>,
    mut dodged: MessageWriter<PerfectDodged>,
) {
    let rules = &tuning.progression.perfect_dodge;
    let (hero, at, body, health, untouchable) = *hero;
    let feet = at.translation.truncate();
    let open = untouchable && !health.is_dead() && dodging.state.open(rules);
    let factor = dodging.state.strike_factor(rules);
    let (mut spent, mut turned) = (false, open && dodging.shot);
    let start = dodging.start;
    // A touch comes from where the foe stands.
    let ran_into = |origin: Vec2| {
        touchers.iter().any(|(foe, foe_body)| {
            let foe = foe.translation.truncate();
            foe == origin
                && foe.distance(feet) < foe_body.radius + body.radius
                && foe.distance(start) >= foe_body.radius + body.radius
        })
    };
    let on_lava = open && lava::scorches(&tuning, &hero_state, &terrain, feet);
    for request in requests.read() {
        if request.target == hero {
            turned = turned || (open && !(on_lava && request.origin == feet) && !ran_into(request.origin));
        } else if factor > 1.0
            && request.attack.hero_blow
            && struck.get(request.target).is_ok_and(|health| !health.is_dead())
        {
            request.attack.damage *= factor;
            spent = true;
        }
    }
    if spent {
        dodging.state.spend();
    }
    if turned && dodging.state.turned(rules) {
        dodged.write(PerfectDodged { position: feet });
    }
    dodging.state.tick(time.delta_secs());
}

/// Keeps how much longer the hero is untouchable, for a move that starts in
/// the next step.
pub fn remember(hero: Single<Option<&Invulnerable>, With<Player>>, mut dodging: ResMut<Dodging>) {
    dodging.mercy = hero.map_or(0.0, |cover| cover.0.remaining_secs());
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::combat::AttackProfile;
    use emberbound_domain::roster::Signature;

    use super::*;

    const BODY: Body = Body { radius: 5.0, walks: true };
    const TOUCH: ContactDamage = ContactDamage { damage: 5.0, shove: None };

    fn app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<Dodging>()
            .add_systems(Update, (begin, judge, remember).chain());
        let hero =
            app.world_mut().spawn((Player, Team::Hero, Health::full(70.0), BODY, Transform::default()));
        let hero = hero.id();
        (app, hero)
    }

    fn dash(app: &mut App, hero: Entity, origin: Vec2) {
        app.world_mut().entity_mut(hero).insert(Invulnerable::seconds(0.3));
        app.world_mut().write_message(SignatureUsed { signature: Signature::Dash, origin, aim: Vec2::X });
    }

    /// A blow of `attack` on `target` from `origin`: the damage it asks for
    /// once judged, and how many perfect dodges the step made.
    fn blow(app: &mut App, target: Entity, attack: AttackProfile, origin: Vec2) -> (f32, usize) {
        app.world_mut().write_message(DamageRequest { target, attack, origin });
        app.update();
        let asked = app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().last();
        let dodges = app.world_mut().resource_mut::<Messages<PerfectDodged>>().drain().count();
        (asked.expect("the blow is left for `resolve`").attack.damage, dodges)
    }

    const CLAW: AttackProfile = AttackProfile::flat(10.0, 0.0);
    const FAR: Vec2 = Vec2::new(30.0, 0.0);

    #[test]
    fn a_blow_turned_by_a_fresh_dash_pays_once_and_strengthens_one_strike() {
        let (mut app, hero) = app();
        let foe = app.world_mut().spawn((Team::Horde, Health::full(50.0))).id();
        let own = AttackProfile { hero_blow: true, ..CLAW };
        assert_eq!(blow(&mut app, hero, CLAW, FAR).1, 0, "no dash, no dodge");
        dash(&mut app, hero, Vec2::ZERO);
        assert_eq!(blow(&mut app, hero, CLAW, FAR).1, 1);
        assert_eq!(blow(&mut app, hero, CLAW, FAR).1, 0, "once a dash");

        let bonus = 1.0 + app.world().resource::<Tuning>().progression.perfect_dodge.bonus;
        assert_eq!(blow(&mut app, foe, CLAW, FAR).0, 10.0, "not the hero's own blow");
        assert_eq!(blow(&mut app, foe, own, FAR).0, 10.0 * bonus);
        assert_eq!(blow(&mut app, foe, own, FAR).0, 10.0, "spent");
    }

    #[test]
    fn running_into_a_foe_is_no_dodge_but_a_foe_upon_the_hero_is() {
        for (start, dodges) in [(Vec2::new(-20.0, 0.0), 0), (Vec2::ZERO, 1)] {
            let (mut app, hero) = app();
            let foe = Vec2::new(8.0, 0.0);
            app.world_mut().spawn((Team::Horde, TOUCH, BODY, Transform::from_translation(foe.extend(0.0))));
            dash(&mut app, hero, start);
            assert_eq!(blow(&mut app, hero, CLAW, foe).1, dodges, "from {start}");
        }
    }

    #[test]
    fn a_dash_under_a_longer_mercy_earns_nothing() {
        let (mut app, hero) = app();
        app.world_mut().entity_mut(hero).insert(Invulnerable::seconds(0.25));
        app.update();
        dash(&mut app, hero, Vec2::ZERO);
        assert_eq!(blow(&mut app, hero, CLAW, FAR).1, 0, "the old mercy would have turned it");
    }
}
