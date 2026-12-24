//! Run variety: the powers synergies grant (see
//! `emberbound_domain::synergy`). Each is a stat of the hero that is 0
//! until its synergy awakens:
//!
//! - Comet Trail (`dash_blast`): a blast where each special move ends,
//!   once a move that carries the hero is over, or at once where it keeps
//!   them in place.
//! - Blood Moon (`crit_arc`): a critical hit on the horde arcs on to the
//!   nearest other foe for a share of its damage. The arc itself never
//!   crits, so it never arcs again.
//! - Bramble Fortress (`thorn_burst`): each blow the hero takes bursts
//!   thorns at every foe close by.
//!
//! Last Light's faster attacks are the sword's own cooldown
//! (`HeroStats::attack_cooldown_at`).

use bevy::prelude::*;
use emberbound_core::{
    ActorKind, Body, DamageApplied, DamageRequest, FxKind, FxRequest, Health, HeroState, Invulnerable,
    Player, SignatureUsed, Team, Tuning,
};
use emberbound_domain::combat::AttackProfile;

/// Embers thrown up where the comet falls (looks only; its reach and push
/// are the synergies' `powers`).
const COMET_BURSTS: usize = 5;
/// Sparks where thorns burst (looks only).
const THORN_BURSTS: usize = 4;

/// A comet owed to the move under way: seconds until it falls.
#[derive(Resource, Default)]
pub struct Comet {
    falls_in: Option<f32>,
}

pub fn reset_comet(mut comet: ResMut<Comet>) {
    *comet = Comet::default();
}

/// Comet Trail: when a special move starts, a comet is owed for when it
/// ends (at once for one cast where the hero stands); it then falls where
/// the hero is, hurting and throwing back the horde around them.
pub fn comet_trail(
    time: Res<Time>,
    mut used: MessageReader<SignatureUsed>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    hero: Single<(&Transform, &Health), With<Player>>,
    targets: Query<(Entity, &Transform, &Team, &Health, &Body)>,
    mut comet: ResMut<Comet>,
    mut damage: MessageWriter<DamageRequest>,
    mut fx: MessageWriter<FxRequest>,
) {
    let blast = hero_state.stats.dash_blast;
    for used in used.read() {
        if blast > 0.0 {
            let carried = used.signature.carries_the_hero();
            comet.falls_in = Some(if carried { tuning.roster.movement.dash_seconds } else { 0.0 });
        }
    }
    let Some(left) = comet.falls_in else { return };
    let left = left - time.delta_secs();
    if left > 0.0 {
        comet.falls_in = Some(left);
        return;
    }
    comet.falls_in = None;
    let (transform, health) = *hero;
    if blast <= 0.0 || health.is_dead() {
        return;
    }
    let origin = transform.translation.truncate();
    let powers = tuning.synergies.powers;
    for _ in 0..COMET_BURSTS {
        fx.write(FxRequest::scattered(FxKind::EmberBurst, origin, powers.comet_radius * 0.5));
    }
    let attack = AttackProfile::flat(blast, powers.comet_knockback);
    for (target, at, team, health, body) in &targets {
        let close = at.translation.truncate().distance(origin) <= powers.comet_radius + body.radius;
        if *team == Team::Horde && !health.is_dead() && close {
            damage.write(DamageRequest { target, attack, origin });
        }
    }
}

/// Blood Moon: each critical hit that landed on the horde this step arcs on
/// to the nearest other living foe in reach that can be hurt, for a share of its damage.
pub fn arc_crits(
    mut applied: MessageReader<DamageApplied>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    targets: Query<(Entity, &Transform, &Team, &Health), Without<Invulnerable>>,
    mut damage: MessageWriter<DamageRequest>,
    mut fx: MessageWriter<FxRequest>,
) {
    let share = hero_state.stats.crit_arc;
    let powers = tuning.synergies.powers;
    for hit in applied.read() {
        if share <= 0.0 || !hit.critical || hit.victim == ActorKind::Hero {
            continue;
        }
        let nearest = targets
            .iter()
            .filter(|(entity, _, team, health)| {
                *entity != hit.target && **team == Team::Horde && !health.is_dead()
            })
            .map(|(entity, at, ..)| {
                let at = at.translation.truncate();
                (entity, at, at.distance(hit.position))
            })
            .filter(|(.., distance)| *distance <= powers.arc_range)
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((target, at, _)) = nearest else { continue };
        fx.write(FxRequest::at(FxKind::HitSpark, at));
        damage.write(DamageRequest {
            target,
            attack: AttackProfile::flat((hit.amount * share).round().max(1.0), powers.arc_knockback),
            origin: hit.position,
        });
    }
}

/// Bramble Fortress: each blow that lands on the hero bursts thorns at
/// every living foe close by.
pub fn burst_thorns(
    mut applied: MessageReader<DamageApplied>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    targets: Query<(Entity, &Transform, &Team, &Health, &Body)>,
    mut damage: MessageWriter<DamageRequest>,
    mut fx: MessageWriter<FxRequest>,
) {
    let burst = hero_state.stats.thorn_burst;
    let powers = tuning.synergies.powers;
    for hit in applied.read() {
        if burst <= 0.0 || hit.victim != ActorKind::Hero || hit.amount <= 0.0 {
            continue;
        }
        let origin = hit.position;
        for _ in 0..THORN_BURSTS {
            fx.write(FxRequest::scattered(FxKind::HitSpark, origin, powers.thorn_radius * 0.6));
        }
        let attack = AttackProfile::flat(burst, powers.thorn_knockback);
        for (target, at, team, health, body) in &targets {
            let close = at.translation.truncate().distance(origin) <= powers.thorn_radius + body.radius;
            if *team == Team::Horde && !health.is_dead() && close {
                damage.write(DamageRequest { target, attack, origin });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use emberbound_domain::bestiary::MonsterKind;
    use emberbound_domain::roster::Signature;
    use emberbound_domain::synergy::Powers;

    use super::*;

    const BODY: Body = Body { radius: 5.0, walks: true };
    const FRAME: Duration = Duration::from_millis(20);

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<SignatureUsed>()
            .add_message::<DamageApplied>()
            .add_message::<DamageRequest>()
            .add_message::<FxRequest>()
            .init_resource::<HeroState>()
            .init_resource::<Tuning>()
            .init_resource::<Comet>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
            .add_systems(Update, (comet_trail, arc_crits, burst_thorns));
        app.world_mut().spawn((Player, Team::Hero, Health::full(100.0), BODY, Transform::default()));
        // The first update only starts the clock.
        app.update();
        app
    }

    fn spawn(app: &mut App, team: Team, at: Vec2) -> Entity {
        let transform = Transform::from_translation(at.extend(0.0));
        app.world_mut().spawn((team, Health::full(50.0), BODY, transform)).id()
    }

    fn requests(app: &mut App) -> Vec<DamageRequest> {
        app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect()
    }

    fn targets(requests: &[DamageRequest]) -> Vec<Entity> {
        requests.iter().map(|request| request.target).collect()
    }

    fn dash(app: &mut App, signature: Signature) {
        app.world_mut().write_message(SignatureUsed { signature, origin: Vec2::ZERO, aim: Vec2::X });
    }

    fn landed(app: &mut App, target: Entity, victim: ActorKind, amount: f32, critical: bool) {
        let position = app.world().get::<Transform>(target).unwrap().translation.truncate();
        app.world_mut().write_message(DamageApplied {
            target,
            victim,
            amount,
            critical,
            position,
            fatal: false,
        });
    }

    const SLIME: ActorKind = ActorKind::Monster(MonsterKind::Slime);

    #[test]
    fn a_comet_falls_where_a_dash_ends_and_only_with_the_power() {
        let mut app = app();
        let near = spawn(&mut app, Team::Horde, Vec2::new(30.0, 0.0));
        spawn(&mut app, Team::Horde, Vec2::new(200.0, 0.0));
        dash(&mut app, Signature::Dash);
        for _ in 0..30 {
            app.update();
        }
        assert!(requests(&mut app).is_empty(), "no comet without Comet Trail");

        app.world_mut().resource_mut::<HeroState>().stats.dash_blast = 30.0;
        dash(&mut app, Signature::Dash);
        app.update();
        assert!(requests(&mut app).is_empty(), "not while the dash still carries the hero");
        let mut blows = Vec::new();
        for _ in 0..30 {
            app.update();
            blows.extend(requests(&mut app));
        }
        assert_eq!(targets(&blows), vec![near], "once, on the near foe only");
        assert_eq!(blows[0].attack.damage, 30.0);
    }

    #[test]
    fn a_cast_in_place_brings_the_comet_down_at_once() {
        let mut app = app();
        app.world_mut().resource_mut::<HeroState>().stats.dash_blast = 30.0;
        let near = spawn(&mut app, Team::Horde, Vec2::new(-20.0, 10.0));
        spawn(&mut app, Team::Hero, Vec2::new(10.0, 0.0));
        dash(&mut app, Signature::FlameNova);
        app.update();
        assert_eq!(targets(&requests(&mut app)), vec![near], "never a friend");
    }

    #[test]
    fn a_critical_hit_arcs_to_the_nearest_other_foe() {
        let mut app = app();
        let struck = spawn(&mut app, Team::Horde, Vec2::new(0.0, 0.0));
        let nearest = spawn(&mut app, Team::Horde, Vec2::new(20.0, 0.0));
        spawn(&mut app, Team::Horde, Vec2::new(40.0, 0.0));
        let burrowed = spawn(&mut app, Team::Horde, Vec2::new(10.0, 0.0));
        app.world_mut().entity_mut(burrowed).insert(Invulnerable::seconds(100.0));
        spawn(&mut app, Team::Hero, Vec2::new(5.0, 0.0));

        landed(&mut app, struck, SLIME, 20.0, true);
        app.update();
        assert!(requests(&mut app).is_empty(), "no arc without Blood Moon");

        app.world_mut().resource_mut::<HeroState>().stats.crit_arc = 0.6;
        landed(&mut app, struck, SLIME, 20.0, false);
        app.update();
        assert!(requests(&mut app).is_empty(), "only critical hits arc");

        landed(&mut app, struck, SLIME, 20.0, true);
        app.update();
        let arcs = requests(&mut app);
        assert_eq!(targets(&arcs), vec![nearest]);
        assert_eq!(arcs[0].attack.damage, 12.0);
        assert_eq!(arcs[0].attack.crit_chance, 0.0, "an arc never crits, so never arcs again");
    }

    #[test]
    fn an_arc_needs_a_foe_in_reach_and_never_comes_from_the_hero() {
        let mut app = app();
        app.world_mut().resource_mut::<HeroState>().stats.crit_arc = 0.6;
        let struck = spawn(&mut app, Team::Horde, Vec2::ZERO);
        spawn(&mut app, Team::Horde, Vec2::new(Powers::default().arc_range + 10.0, 0.0));
        landed(&mut app, struck, SLIME, 20.0, true);
        app.update();
        assert!(requests(&mut app).is_empty(), "too far");

        let hero = app.world_mut().query_filtered::<Entity, With<Player>>().single(app.world()).unwrap();
        spawn(&mut app, Team::Horde, Vec2::new(10.0, 0.0));
        landed(&mut app, hero, ActorKind::Hero, 20.0, true);
        app.update();
        assert!(requests(&mut app).is_empty(), "a crit on the hero is no arc");
    }

    #[test]
    fn a_blow_on_the_hero_bursts_thorns_at_the_foes_close_by() {
        let mut app = app();
        let hero = app.world_mut().query_filtered::<Entity, With<Player>>().single(app.world()).unwrap();
        let close = spawn(&mut app, Team::Horde, Vec2::new(20.0, 0.0));
        let behind = spawn(&mut app, Team::Horde, Vec2::new(-25.0, -10.0));
        spawn(&mut app, Team::Horde, Vec2::new(120.0, 0.0));
        landed(&mut app, hero, ActorKind::Hero, 10.0, false);
        app.update();
        assert!(requests(&mut app).is_empty(), "no burst without Bramble Fortress");

        app.world_mut().resource_mut::<HeroState>().stats.thorn_burst = 25.0;
        landed(&mut app, close, SLIME, 10.0, false);
        app.update();
        assert!(requests(&mut app).is_empty(), "only blows on the hero");

        landed(&mut app, hero, ActorKind::Hero, 10.0, false);
        app.update();
        let thorns = requests(&mut app);
        assert_eq!(targets(&thorns), vec![close, behind]);
        assert!(thorns.iter().all(|blow| blow.attack.damage == 25.0 && blow.origin == Vec2::ZERO));
    }
}
