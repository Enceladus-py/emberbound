//! Damage resolution: the only place where health is reduced and actors die.

use bevy::prelude::*;
use emberbound_core::{
    ActorDied, ActorKind, Announce, Armor, Body, Cursed, DamageApplied, DamageRequest, Dragon, FxKind,
    FxRequest, GameRng, Health, HeroState, HydraHead, Invulnerable, Knockback, Language, Monster, Player,
    Raised, ScreenShake, ShadeFoe, Shielded, Team, Tuning,
};
use emberbound_domain::boons::Boon;
use emberbound_domain::combat::resolve_hit;
use emberbound_domain::lexicon::{Key, fill, text};
use emberbound_domain::powers;

use crate::blows::{BlowLanded, Kut};

const HURT_SHAKE: f32 = 0.25;
const DRAGON_DEATH_SHAKE: f32 = 0.9;
const DRAGON_DEATH_BURSTS: usize = 6;
/// Burst spread used when a dragon has no `Body` to take the radius from.
const DRAGON_BURST_RADIUS: f32 = 20.0;

/// A rebirth's look. What it does (the health it restores, how long the
/// hero is then untouchable, the blast that clears space around them) is
/// the progression's `rebirth`.
const REBIRTH_SHAKE: f32 = 0.8;
const REBIRTH_BURSTS: usize = 8;
/// Ember bursts land within this many world units of the reborn hero.
const REBIRTH_BURST_SPREAD: f32 = 18.0;
/// Run variety: Ember Ward's embers scatter this far when it holds.
const WARD_BURST_SPREAD: f32 = 10.0;

/// Rebirths spent this run, whether the bond's free revive is spent, and a
/// blast still owed from the latest rebirth.
#[derive(Resource, Default)]
pub struct Rebirths {
    spent: u32,
    revived: bool,
    blast_at: Option<Vec2>,
    /// Seconds more the hero counts as fighting a boss themselves, so the
    /// dragon's breath bites it in full (`alone` in `dragons.ron`).
    together: f32,
}

pub fn reset_rebirths(mut rebirths: ResMut<Rebirths>) {
    *rebirths = Rebirths::default();
}

/// A slain monster or dragon, despawned at the end of the frame it died in.
/// Until then its components stay readable (loot needs the rewards).
#[derive(Component)]
pub struct Dying;

type Victim = (
    &'static Transform,
    &'static mut Health,
    Option<&'static Armor>,
    Option<&'static mut Knockback>,
    Option<&'static Body>,
    Has<Invulnerable>,
    Has<Player>,
    Option<&'static Monster>,
    Option<&'static Dragon>,
    Option<&'static Cursed>,
    Option<&'static Shielded>,
    // No kill, either of them: one a boss raised, the hero's own shade.
    (Has<Raised>, Has<ShadeFoe>),
    Option<&'static HydraHead>,
);

/// Counts down every invulnerability window, including the ones `world`
/// grants while dashing.
pub fn tick_invulnerability(
    time: Res<Time>,
    mut shielded: Query<(Entity, &mut Invulnerable)>,
    mut rebirths: ResMut<Rebirths>,
    mut commands: Commands,
) {
    rebirths.together = (rebirths.together - time.delta_secs()).max(0.0);
    for (entity, mut invulnerable) in &mut shielded {
        if invulnerable.0.tick(time.delta()).is_finished() {
            commands.entity(entity).try_remove::<Invulnerable>();
        }
    }
}

/// Applies every pending [`DamageRequest`]. Requests against anything that is
/// gone, dead, invulnerable or not an actor (hero, monster, dragon) are dropped.
/// The hero's mercy after a hit, and what a rebirth does, are the
/// progression's `hurt` and `rebirth`.
pub fn resolve(
    mut requests: MessageReader<DamageRequest>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    mut rebirths: ResMut<Rebirths>,
    mut rng: ResMut<GameRng>,
    mut shake: ResMut<ScreenShake>,
    mut announce: MessageWriter<Announce>,
    language: Res<Language>,
    mut victims: Query<Victim>,
    mut commands: Commands,
    mut applied: MessageWriter<DamageApplied>,
    mut died: MessageWriter<ActorDied>,
    mut fx: MessageWriter<FxRequest>,
    // Run variety: the ember ward, and word of the hero's blows for the kut.
    mut kut: Kut,
    // Potions (#421): the Fury Flask's blows and the Ember Shield.
    mut potions: ResMut<emberbound_core::PotionEffects>,
) {
    // The hero's mercy window is inserted through `Commands`, so it is not
    // visible to later requests of this same frame; remember it here.
    let mut hero_hurt = false;
    // Sanguine Edge: health owed to the hero for critical hits this frame.
    let mut crit_healing = 0.0;
    let stats = &hero_state.stats;
    // Aurelion's bond: the share of health her free revive restores.
    let free_revive = tuning.companions.spec(hero_state.dragon).free_revive;
    let (hurt, rebirth) = (tuning.progression.hurt, tuning.progression.rebirth);
    let alone = tuning.companions.alone;
    // A companion weapon's blows are the dragon's.
    let whistles = tuning.roster.specs(hero_state.hero, hero_state.weapon).1.dragon_haste_factor() > 1.0;

    // Blows are resolved in order of place (the victim's, then where the
    // blow came from), not the order they were written in: that follows the
    // query order of whoever struck, which changes as presentation moves
    // entities between tables, and each blow draws from the run's rng (#396).
    let mut pending: Vec<(Vec2, &DamageRequest)> = requests
        .read()
        .map(|request| {
            let at = victims.get(request.target).map_or(Vec2::NAN, |victim| victim.0.translation.truncate());
            (at, request)
        })
        .collect();
    pending.sort_by(|(a, first), (b, second)| {
        let place = |p: Vec2, q: Vec2| p.x.total_cmp(&q.x).then(p.y.total_cmp(&q.y));
        place(*a, *b).then(place(first.origin, second.origin))
    });
    for (_, request) in pending {
        let Ok((
            transform,
            mut health,
            armor,
            knockback,
            body,
            invulnerable,
            is_hero,
            monster,
            dragon,
            cursed,
            shielded,
            (raised, shade),
            head,
        )) = victims.get_mut(request.target)
        else {
            continue;
        };
        if health.is_dead() || invulnerable || (is_hero && hero_hurt) {
            continue;
        }
        let position = transform.translation.truncate();
        // Run variety: the Ember Ward turns one blow on the hero aside.
        if is_hero && kut.ward_blocks(stats) {
            hero_hurt = true;
            commands.entity(request.target).try_insert(Invulnerable::seconds(hurt.mercy_seconds));
            fx.write(FxRequest::scattered(FxKind::EmberBurst, position, WARD_BURST_SPREAD));
            continue;
        }
        // A drowned knight's shield blunts every blow from the front, and a
        // charging Drowned captain's turns it aside.
        let mut through = 1.0;
        if let Some(shield) = shielded.filter(|shield| shield.blocks(position, request.origin)) {
            through = shield.through;
            let rim = shield.facing * body.map_or(0.0, |b| b.radius);
            fx.write(FxRequest::at(FxKind::HitSpark, position + rim));
            if through <= 0.0 {
                continue;
            }
        }
        let kind = match (is_hero, monster, dragon, head) {
            (true, ..) => ActorKind::Hero,
            (_, Some(monster), ..) => ActorKind::Monster(monster.kind),
            (_, _, Some(dragon), _) => ActorKind::Dragon(dragon.kind),
            // A hydra's head: its blows show as the hydra's.
            (.., Some(head)) => ActorKind::Dragon(head.kind),
            _ => continue,
        };

        let mut outcome = resolve_hit(&request.attack, armor.map_or(0.0, |armor| armor.0), &mut *rng);
        // A shadow breath's curse makes every blow land harder.
        if let Some(cursed) = cursed {
            outcome.amount = (outcome.amount * cursed.factor()).round();
        }
        // Run variety: Dragonbane makes the hero's own blows bite deeper
        // into elder dragons (a hydra's heads included).
        if request.attack.hero_blow && matches!(kind, ActorKind::Dragon(_)) {
            outcome.amount = (outcome.amount * powers::against_dragon(stats)).round();
        }
        // A dragon friend is a partner: a boss shrugs off most of its breath
        // while the hero leaves the fight to it.
        if matches!(kind, ActorKind::Dragon(_)) {
            if request.attack.hero_blow {
                rebirths.together = alone.together;
            } else if request.attack.dragon_blow && !whistles && rebirths.together <= 0.0 {
                outcome.amount = (outcome.amount * alone.bosses).round().max(1.0);
            }
        }
        // The Fury Flask: the hero's own blows land harder.
        if request.attack.hero_blow && !is_hero && potions.fury > 0.0 {
            outcome.amount = (outcome.amount * (1.0 + potions.fury)).round();
        }
        // The wishing tree's bargain (#615): blows given and wounds taken.
        let bargain = kut.bargain();
        let share = match (is_hero, request.attack.hero_blow) {
            (true, _) => bargain.wounds,
            (false, true) => bargain.blows,
            _ => 1.0,
        };
        if share != 1.0 {
            outcome.amount = (outcome.amount * share).round().max(1.0);
        }
        // What a shield in the way lets through, never nothing.
        if through < 1.0 {
            outcome.amount = (outcome.amount * through).round().max(1.0);
        }
        // The Ember Shield soaks up blows on the hero while it holds.
        if is_hero && potions.shield > 0.0 {
            outcome.amount = potions.absorb(outcome.amount);
            // All of it soaked up: no hit at all, as the Ember Ward's (no
            // poison, no flinch), with the same mercy after it.
            if outcome.amount <= 0.0 {
                hero_hurt = true;
                commands.entity(request.target).try_insert(Invulnerable::seconds(hurt.mercy_seconds));
                fx.write(FxRequest::scattered(FxKind::EmberBurst, position, WARD_BURST_SPREAD));
                continue;
            }
        }
        // Run variety: what the blow could take, for the kut that answer it.
        let had = health.current().max(0.0);
        let mut fatal = health.damage(outcome.amount);
        if is_hero && fatal && rebirths.spent < stats.rebirths {
            // Phoenix Feather: the blow lands, then the hero rekindles.
            rebirths.spent += 1;
            rebirths.blast_at = Some(position);
            health.revive(rebirth.health);
            fatal = false;
            hero_hurt = true;
            shake.add(REBIRTH_SHAKE);
            commands.entity(request.target).try_insert(Invulnerable::seconds(rebirth.mercy_seconds));
            for _ in 0..REBIRTH_BURSTS {
                fx.write(FxRequest::scattered(FxKind::EmberBurst, position, REBIRTH_BURST_SPREAD));
            }
            announce.write(Announce {
                title: text(language.0, Key::Rekindled).into(),
                subtitle: fill(
                    language.0,
                    Key::BoonBurnsAway,
                    &[&text(language.0, Key::BoonTitle(Boon::PhoenixFeather))],
                ),
            });
        } else if is_hero && fatal && free_revive > 0.0 && !rebirths.revived {
            // Aurelion's bond: once a run, after any Phoenix Feathers, the
            // dragon lifts the hero back up (no blast).
            rebirths.revived = true;
            health.revive(free_revive);
            fatal = false;
            hero_hurt = true;
            shake.add(REBIRTH_SHAKE);
            commands.entity(request.target).try_insert(Invulnerable::seconds(rebirth.mercy_seconds));
            for _ in 0..REBIRTH_BURSTS {
                fx.write(FxRequest::scattered(FxKind::EmberBurst, position, REBIRTH_BURST_SPREAD));
            }
            announce.write(Announce {
                title: text(language.0, Key::Rekindled).into(),
                subtitle: fill(
                    language.0,
                    Key::CompanionRevives,
                    &[&text(language.0, Key::Companion(hero_state.dragon))],
                ),
            });
        }
        if outcome.critical && !is_hero {
            crit_healing += stats.crit_heal;
        }
        if let Some(mut knockback) = knockback {
            let push = request.attack.knockback * through;
            knockback.0 += (position - request.origin).normalize_or_zero() * push;
        }
        applied.write(DamageApplied {
            target: request.target,
            victim: kind,
            amount: outcome.amount,
            critical: outcome.critical,
            position,
            fatal,
        });
        if request.attack.dragon_blow && !is_hero && !fatal {
            kut.breathed_on(request.target);
        }
        // Run variety: the kut that answer the hero's own blows.
        if request.attack.hero_blow && !is_hero {
            // Only what the blow took counts: no lifesteal or lightning off
            // the overkill of a blow that fells a monster with little left.
            kut.landed(BlowLanded {
                target: request.target,
                victim: kind,
                amount: outcome.amount.min(had),
                critical: outcome.critical,
                position,
                fatal,
            });
        }

        if is_hero && !fatal && !hero_hurt {
            hero_hurt = true;
            shake.add(HURT_SHAKE);
            commands.entity(request.target).try_insert(Invulnerable::seconds(hurt.mercy_seconds));
        }
        // A hydra's head that falls is no death: it stays, and `monsters`
        // turns it into a stump.
        if !fatal || head.is_some() {
            if fatal {
                fx.write(FxRequest::at(FxKind::DeathPuff, position));
            }
            continue;
        }

        died.write(ActorDied { entity: request.target, kind, position, raised: raised || shade });
        match kind {
            ActorKind::Hero => {}
            ActorKind::Monster(_) => {
                fx.write(FxRequest::at(FxKind::DeathPuff, position));
                commands.entity(request.target).try_insert(Dying);
            }
            ActorKind::Dragon(_) => {
                let radius = body.map_or(DRAGON_BURST_RADIUS, |body| body.radius);
                for _ in 0..DRAGON_DEATH_BURSTS {
                    fx.write(FxRequest::scattered(FxKind::EmberBurst, position, radius));
                }
                shake.add(DRAGON_DEATH_SHAKE);
                commands.entity(request.target).try_insert(Dying);
            }
        }
    }

    if crit_healing > 0.0
        && let Some((_, mut health, ..)) = victims.iter_mut().find(|victim| victim.6)
    {
        health.heal(crit_healing);
    }
}

/// The Phoenix Feather's blast: everything near the reborn hero is hurt and
/// thrown back, a frame after the rebirth (the progression's `rebirth`).
pub fn rebirth_blast(
    mut rebirths: ResMut<Rebirths>,
    tuning: Res<Tuning>,
    horde: Query<(Entity, &Transform, &Team), With<Health>>,
    mut damage: MessageWriter<DamageRequest>,
) {
    let Some(origin) = rebirths.blast_at.take() else { return };
    let rebirth = &tuning.progression.rebirth;
    let attack = rebirth.blast();
    for (target, transform, team) in &horde {
        if *team == Team::Horde && transform.translation.truncate().distance(origin) <= rebirth.blast_radius {
            damage.write(DamageRequest { target, attack, origin });
        }
    }
}

/// Despawns everything that died this frame.
pub fn bury(dying: Query<Entity, With<Dying>>, mut commands: Commands) {
    for entity in &dying {
        commands.entity(entity).try_despawn();
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::bestiary::{BossKind, MonsterKind};
    use emberbound_domain::combat::AttackProfile;

    use super::*;

    const LETHAL: AttackProfile = AttackProfile::flat(1_000.0, 0.0);
    const GRAZE: AttackProfile = AttackProfile::flat(10.0, 0.0);
    const CRIT: AttackProfile = AttackProfile {
        damage: 5.0,
        crit_chance: 1.0,
        crit_multiplier: 2.0,
        knockback: 0.0,
        hero_blow: false,
        dragon_blow: false,
    };

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<DamageRequest>()
            .add_message::<DamageApplied>()
            .add_message::<ActorDied>()
            .add_message::<Announce>()
            .add_message::<FxRequest>()
            .init_resource::<HeroState>()
            .init_resource::<Tuning>()
            .init_resource::<Rebirths>()
            .init_resource::<GameRng>()
            .init_resource::<ScreenShake>()
            .init_resource::<Language>()
            .add_message::<BlowLanded>()
            .add_message::<crate::duet::BreathLanded>()
            .init_resource::<crate::ward::Ward>()
            .init_resource::<emberbound_core::PotionEffects>()
            .init_resource::<emberbound_core::RunStats>()
            // `bury` runs before `resolve` here so a slain actor keeps its
            // `Dying` marker until the next update, where it is despawned.
            .add_systems(Update, (bury.before(resolve), resolve));
        app
    }

    fn spawn_hero(app: &mut App) -> Entity {
        app.world_mut().spawn((Player, Transform::default(), Health::full(100.0))).id()
    }

    fn spawn_monster(app: &mut App) -> Entity {
        let monster = Monster { kind: MonsterKind::Slime, xp_reward: 1 };
        app.world_mut().spawn((monster, Transform::from_xyz(10.0, 0.0, 0.0), Health::full(20.0))).id()
    }

    fn hit(app: &mut App, target: Entity, attack: AttackProfile) {
        app.world_mut().write_message(DamageRequest { target, attack, origin: Vec2::ZERO });
    }

    fn drain<M: Message>(app: &mut App) -> Vec<M> {
        app.world_mut().resource_mut::<Messages<M>>().drain().collect()
    }

    fn health(app: &App, entity: Entity) -> f32 {
        app.world().get::<Health>(entity).unwrap().current()
    }

    fn invulnerable(app: &App, entity: Entity) -> bool {
        app.world().get::<Invulnerable>(entity).is_some()
    }

    /// A drowned knight's shield (#194) blunts blows from the front only,
    /// and never to nothing; one from behind or the side lands whole, and a
    /// shield not yet raised (facing nowhere) blunts nothing.
    #[test]
    fn a_shield_blunts_blows_from_the_front_only() {
        let knocked = |app: &App, knight| app.world().get::<Knockback>(knight).unwrap().0.length();
        let blow = AttackProfile { knockback: 100.0, ..GRAZE };
        for (through, facing, dealt) in [
            (0.4, Vec2::NEG_X, 4.0),
            (0.01, Vec2::NEG_X, 1.0),
            (0.4, Vec2::Y, 10.0),
            (0.4, Vec2::X, 10.0),
            (0.4, Vec2::ZERO, 10.0),
        ] {
            let mut app = app();
            let knight = spawn_monster(&mut app);
            let shield = Shielded { facing, arc: 70_f32.to_radians(), turn: 1.0, through };
            app.world_mut().entity_mut(knight).insert((shield, Knockback::default()));
            hit(&mut app, knight, blow);
            app.update();
            let blunted = facing == Vec2::NEG_X;
            assert_eq!(health(&app, knight), 20.0 - dealt, "{through} through, facing {facing}");
            assert_eq!(drain::<DamageApplied>(&mut app).len(), 1, "it counts as a hit");
            assert_eq!(drain::<FxRequest>(&mut app).len(), usize::from(blunted), "a spark off the shield");
            let push = if blunted { 100.0 * through } else { 100.0 };
            assert!((knocked(&app, knight) - push).abs() < 1e-3, "it is pushed as much less");
        }
    }

    /// The Drowned captain's shield lets nothing through while it is up.
    #[test]
    fn a_shield_that_lets_nothing_through_blocks_blows_from_the_front_only() {
        let mut app = app();
        let knight = spawn_monster(&mut app);
        // The knight stands at (10, 0) facing the origin, where blows come from.
        let shield = Shielded { facing: Vec2::NEG_X, arc: 70_f32.to_radians(), turn: 1.0, through: 0.0 };
        app.world_mut().entity_mut(knight).insert(shield);
        hit(&mut app, knight, GRAZE);
        app.update();
        assert_eq!(health(&app, knight), 20.0, "blocked from the front");
        assert!(drain::<DamageApplied>(&mut app).is_empty());
        assert_eq!(drain::<FxRequest>(&mut app).len(), 1, "a spark off the shield");

        app.world_mut().get_mut::<Shielded>(knight).unwrap().facing = Vec2::Y;
        hit(&mut app, knight, GRAZE);
        app.update();
        assert_eq!(health(&app, knight), 10.0, "from the side it lands");

        app.world_mut().get_mut::<Shielded>(knight).unwrap().facing = Vec2::ZERO;
        hit(&mut app, knight, GRAZE);
        app.update();
        assert!(health(&app, knight) <= 0.0, "a shield facing nowhere blocks nothing");
    }

    /// Run variety: a blow struck from where the bearer stands (Mercy
    /// Stroke's) comes from no side, so the shield never turns it.
    #[test]
    fn a_point_blank_blow_passes_a_raised_shield() {
        let mut app = app();
        let knight = spawn_monster(&mut app);
        let shield = Shielded { facing: Vec2::NEG_X, arc: 70_f32.to_radians(), turn: 1.0, through: 0.0 };
        app.world_mut().entity_mut(knight).insert(shield);
        let origin = Vec2::new(10.0, 0.0);
        app.world_mut().write_message(DamageRequest { target: knight, attack: GRAZE, origin });
        app.update();
        assert_eq!(health(&app, knight), 10.0);
    }

    #[test]
    fn the_ember_shield_soaks_blows_until_spent() {
        use emberbound_domain::potions::{Belt, BeltEffects, PotionId, PotionTable};
        let mut app = app();
        let hero = spawn_hero(&mut app);
        let belt = Belt::of([PotionId::EmberShield]);
        let effects = BeltEffects::of(&belt, &PotionTable::shipped(), 100.0);
        app.world_mut().resource_mut::<emberbound_core::PotionEffects>().0 = effects;
        let soak = app.world().resource::<emberbound_core::PotionEffects>().shield;
        hit(&mut app, hero, AttackProfile::flat(soak - 1.0, 0.0));
        app.update();
        assert_eq!(health(&app, hero), 100.0, "soaked up");
        assert!(drain::<DamageApplied>(&mut app).is_empty(), "no hit at all, so nothing answers it");
        assert!(invulnerable(&app, hero), "the mercy window as for a hit");
        app.world_mut().entity_mut(hero).remove::<Invulnerable>();
        hit(&mut app, hero, AttackProfile::flat(11.0, 0.0));
        app.update();
        assert_eq!(health(&app, hero), 90.0, "the shield's last point soaked, the rest gets through");
        assert_eq!(drain::<DamageApplied>(&mut app).len(), 1);
    }

    #[test]
    fn hero_is_hurt_at_most_once_per_frame() {
        let mut app = app();
        let hero = spawn_hero(&mut app);
        hit(&mut app, hero, GRAZE);
        hit(&mut app, hero, GRAZE);
        app.update();

        assert_eq!(health(&app, hero), 90.0);
        assert_eq!(drain::<DamageApplied>(&mut app).len(), 1);
        assert!(invulnerable(&app, hero), "a hurt hero gets a mercy window");
    }

    #[test]
    fn a_second_lethal_blow_cannot_undo_a_rebirth_in_the_same_frame() {
        let mut app = app();
        app.world_mut().resource_mut::<HeroState>().stats.rebirths = 1;
        let hero = spawn_hero(&mut app);
        hit(&mut app, hero, LETHAL);
        hit(&mut app, hero, LETHAL);
        app.update();

        assert_eq!(health(&app, hero), 50.0);
        assert_eq!(drain::<DamageApplied>(&mut app).len(), 1);
        assert!(drain::<ActorDied>(&mut app).is_empty());
        assert_eq!(app.world().resource::<Rebirths>().spent, 1);
    }

    #[test]
    fn two_lethal_blows_on_the_hero_land_once() {
        let mut app = app();
        let hero = spawn_hero(&mut app);
        hit(&mut app, hero, LETHAL);
        hit(&mut app, hero, LETHAL);
        app.update();

        assert_eq!(drain::<DamageApplied>(&mut app).len(), 1);
        let died = drain::<ActorDied>(&mut app);
        assert_eq!(died.len(), 1);
        assert_eq!(died[0].kind, ActorKind::Hero);
        assert!(app.world().get_entity(hero).is_ok(), "the hero entity stays");
    }

    #[test]
    fn phoenix_feather_revives_the_hero_once() {
        let mut app = app();
        app.world_mut().resource_mut::<HeroState>().stats.rebirths = 1;
        let hero = spawn_hero(&mut app);
        hit(&mut app, hero, LETHAL);
        app.update();

        assert_eq!(health(&app, hero), 50.0);
        let shield = app.world().get::<Invulnerable>(hero).expect("reborn hero is invulnerable");
        let mercy = app.world().resource::<Tuning>().progression.rebirth.mercy_seconds;
        assert_eq!(shield.0.duration().as_secs_f32(), mercy);
        assert!(drain::<ActorDied>(&mut app).is_empty());
        let applied = drain::<DamageApplied>(&mut app);
        assert_eq!(applied.len(), 1);
        assert!(!applied[0].fatal);
        assert!(app.world().resource::<Rebirths>().blast_at.is_some());

        // Once the rebirth's invulnerability wears off, the next lethal blow kills.
        app.world_mut().entity_mut(hero).remove::<Invulnerable>();
        hit(&mut app, hero, LETHAL);
        app.update();

        assert_eq!(health(&app, hero), 0.0);
        let died = drain::<ActorDied>(&mut app);
        assert_eq!(died.len(), 1);
        assert_eq!(died[0].kind, ActorKind::Hero);
    }

    #[test]
    fn mercy_and_rebirth_follow_the_tuning() {
        let mut app = app();
        {
            let mut tuning = app.world_mut().resource_mut::<Tuning>();
            tuning.progression.hurt.mercy_seconds = 0.5;
            tuning.progression.rebirth.health = 0.25;
            tuning.progression.rebirth.mercy_seconds = 3.0;
        }
        app.world_mut().resource_mut::<HeroState>().stats.rebirths = 1;
        let hero = spawn_hero(&mut app);
        let mercy = |app: &App| app.world().get::<Invulnerable>(hero).map(|i| i.0.duration().as_secs_f32());

        hit(&mut app, hero, GRAZE);
        app.update();
        assert_eq!(mercy(&app), Some(0.5));

        app.world_mut().entity_mut(hero).remove::<Invulnerable>();
        hit(&mut app, hero, LETHAL);
        app.update();
        assert_eq!(health(&app, hero), 25.0);
        assert_eq!(mercy(&app), Some(3.0));
    }

    #[test]
    fn aurelion_lifts_the_hero_back_up_once_after_any_feathers() {
        use emberbound_domain::profile::DragonId;

        let mut app = app();
        let share = app.world().resource::<Tuning>().companions.spec(DragonId::Aurelion).free_revive;
        assert!(share > 0.0);
        {
            let mut hero_state = app.world_mut().resource_mut::<HeroState>();
            hero_state.dragon = DragonId::Aurelion;
            hero_state.stats.rebirths = 1;
        }
        let hero = spawn_hero(&mut app);
        let lethal = |app: &mut App| {
            app.world_mut().entity_mut(hero).remove::<Invulnerable>();
            hit(app, hero, LETHAL);
            app.update();
            drain::<Announce>(app);
            drain::<ActorDied>(app).len()
        };

        // The Phoenix Feather burns first, at its own share and with its blast.
        assert_eq!(lethal(&mut app), 0);
        assert_eq!(health(&app, hero), 50.0);
        app.world_mut().resource_mut::<Rebirths>().blast_at = None;
        // Then Aurelion lifts the hero, at her share, untouchable a while, no blast.
        assert_eq!(lethal(&mut app), 0);
        assert_eq!(health(&app, hero), 100.0 * share);
        assert!(invulnerable(&app, hero));
        assert!(app.world().resource::<Rebirths>().blast_at.is_none());
        // Only once a run.
        assert_eq!(lethal(&mut app), 1);
        assert_eq!(health(&app, hero), 0.0);
    }

    #[test]
    fn no_other_dragon_revives_the_hero() {
        use emberbound_domain::profile::DragonId;

        for &dragon in DragonId::ALL.iter().filter(|&&dragon| dragon != DragonId::Aurelion) {
            let mut app = app();
            app.world_mut().resource_mut::<HeroState>().dragon = dragon;
            let hero = spawn_hero(&mut app);
            hit(&mut app, hero, LETHAL);
            app.update();
            assert_eq!(drain::<ActorDied>(&mut app).len(), 1, "{dragon:?}");
        }
    }

    #[test]
    fn a_cursed_monster_takes_more_from_every_blow() {
        let mut app = app();
        let monster = spawn_monster(&mut app);
        hit(&mut app, monster, GRAZE);
        app.update();
        assert_eq!(health(&app, monster), 10.0, "uncursed: the full graze");

        app.world_mut().entity_mut(monster).insert(Cursed {
            stacks: 2,
            max_stacks: 5,
            per_stack: 0.25,
            remaining: 1.0,
        });
        hit(&mut app, monster, AttackProfile::flat(4.0, 0.0));
        app.update();
        assert_eq!(health(&app, monster), 4.0, "two stacks of a quarter: 6 for a blow of 4");
        assert_eq!(drain::<DamageApplied>(&mut app).last().unwrap().amount, 6.0);
    }

    #[test]
    fn a_slain_monster_dies_and_is_buried() {
        let mut app = app();
        let monster = spawn_monster(&mut app);
        hit(&mut app, monster, LETHAL);
        app.update();

        let died = drain::<ActorDied>(&mut app);
        assert_eq!(died.len(), 1);
        assert_eq!(died[0].entity, monster);
        assert_eq!(died[0].kind, ActorKind::Monster(MonsterKind::Slime));
        assert!(!died[0].raised);
        assert!(app.world().get::<Dying>(monster).is_some());

        app.update();
        assert!(app.world().get_entity(monster).is_err());
    }

    #[test]
    fn a_raised_monster_dies_marked_raised() {
        let mut app = app();
        let summoner = app.world_mut().spawn_empty().id();
        let monster = spawn_monster(&mut app);
        app.world_mut().entity_mut(monster).insert(Raised { by: summoner });
        hit(&mut app, monster, LETHAL);
        app.update();

        let died = drain::<ActorDied>(&mut app);
        assert_eq!(died.len(), 1);
        assert!(died[0].raised, "its death rewards nothing and counts as no kill");
    }

    #[test]
    fn dead_or_invulnerable_targets_are_ignored() {
        let mut app = app();
        let dead = spawn_monster(&mut app);
        app.world_mut().get_mut::<Health>(dead).unwrap().damage(1_000.0);
        let shielded = spawn_monster(&mut app);
        app.world_mut().entity_mut(shielded).insert(Invulnerable::seconds(5.0));
        let hero = spawn_hero(&mut app);
        app.world_mut().entity_mut(hero).insert(Invulnerable::seconds(5.0));
        hit(&mut app, dead, LETHAL);
        hit(&mut app, shielded, LETHAL);
        hit(&mut app, hero, LETHAL);
        app.update();

        assert!(drain::<DamageApplied>(&mut app).is_empty());
        assert!(drain::<ActorDied>(&mut app).is_empty());
        assert_eq!(health(&app, shielded), 20.0);
        assert_eq!(health(&app, hero), 100.0);
        assert!(app.world().get::<Dying>(dead).is_none());
    }

    #[test]
    fn sanguine_edge_heals_a_living_hero_only() {
        let mut app = app();
        app.world_mut().resource_mut::<HeroState>().stats.crit_heal = 5.0;
        let hero = spawn_hero(&mut app);
        app.world_mut().get_mut::<Health>(hero).unwrap().damage(30.0);
        let monster = spawn_monster(&mut app);
        hit(&mut app, monster, CRIT);
        app.update();
        assert_eq!(health(&app, hero), 75.0);

        // `resolve` still owes healing for this crit; it is `Health::heal`
        // that refuses to bring a dead hero back.
        app.world_mut().get_mut::<Health>(hero).unwrap().damage(1_000.0);
        hit(&mut app, monster, CRIT);
        app.update();
        assert_eq!(health(&app, hero), 0.0, "a dead hero is not healed");
    }

    /// Run variety: Dragonbane deepens only the hero's own blows, and only
    /// on dragons; every blow of the hero's that lands is told of.
    #[test]
    fn dragonbane_and_word_of_the_heros_blows() {
        let mut app = app();
        app.world_mut().resource_mut::<HeroState>().stats.boss_damage = 0.5;
        let dragon = Dragon { kind: BossKind::MossWyrm, xp_reward: 1 };
        let dragon = app.world_mut().spawn((dragon, Transform::default(), Health::full(100.0))).id();
        let monster = spawn_monster(&mut app);
        let own = AttackProfile { hero_blow: true, ..GRAZE };
        hit(&mut app, dragon, own);
        hit(&mut app, dragon, GRAZE);
        hit(&mut app, monster, own);
        app.update();
        assert_eq!(health(&app, dragon), 100.0 - 15.0 - 10.0);
        assert_eq!(health(&app, monster), 10.0, "no deeper blows on the horde");
        let landed = drain::<BlowLanded>(&mut app);
        let told: Vec<(Entity, f32)> = landed.iter().map(|blow| (blow.target, blow.amount)).collect();
        assert_eq!(told, vec![(dragon, 15.0), (monster, 10.0)], "only the hero's own blows");
    }

    /// Run variety: a blow that fells a monster tells the kut only of the
    /// health it took, not its overkill; the damage shown stays whole.
    #[test]
    fn word_of_a_felling_blow_counts_no_overkill() {
        let mut app = app();
        let monster = spawn_monster(&mut app);
        let own = AttackProfile { hero_blow: true, ..LETHAL };
        hit(&mut app, monster, own);
        app.update();
        let landed = drain::<BlowLanded>(&mut app);
        assert_eq!(landed.len(), 1);
        assert_eq!((landed[0].amount, landed[0].fatal), (20.0, true), "the slime had 20");
        let applied = drain::<DamageApplied>(&mut app);
        assert_eq!(applied[0].amount, 1_000.0);
    }

    /// The next draw from the gameplay rng after one lethal blow on the
    /// hero (with or without a rebirth) or on a dragon.
    fn rng_after_lethal_blow(rebirth: bool, dragon: bool) -> (u64, usize) {
        let mut app = app();
        app.insert_resource(GameRng::new(9));
        app.world_mut().resource_mut::<HeroState>().stats.rebirths = u32::from(rebirth);
        let target = if dragon {
            let dragon = Dragon { kind: BossKind::MossWyrm, xp_reward: 1 };
            app.world_mut().spawn((dragon, Transform::default(), Health::full(20.0))).id()
        } else {
            spawn_hero(&mut app)
        };
        hit(&mut app, target, LETHAL);
        app.update();
        let bursts = drain::<FxRequest>(&mut app).iter().filter(|fx| fx.kind == FxKind::EmberBurst).count();
        (app.world_mut().resource_mut::<GameRng>().next_u64(), bursts)
    }

    #[test]
    fn ember_bursts_never_draw_from_the_gameplay_rng() {
        let (died, no_bursts) = rng_after_lethal_blow(false, false);
        let (reborn, rebirth_bursts) = rng_after_lethal_blow(true, false);
        let (dragon_slain, dragon_bursts) = rng_after_lethal_blow(false, true);
        assert_eq!(no_bursts, 0);
        assert_eq!((rebirth_bursts, dragon_bursts), (REBIRTH_BURSTS, DRAGON_DEATH_BURSTS));
        assert_eq!(died, reborn, "a rebirth's embers must not shift gameplay randomness");
        assert_eq!(died, dragon_slain, "a dragon's death embers must not shift gameplay randomness");
    }

    /// A hydra's head (#194) is hurt like any of the horde and its blows
    /// show as the hydra's, but its fall is no death: no `ActorDied`, and
    /// it stays for `monsters` to turn into a stump.
    #[test]
    fn a_hydra_head_falls_without_dying() {
        let mut app = app();
        let hydra = app.world_mut().spawn_empty().id();
        let head = app
            .world_mut()
            .spawn((
                HydraHead { hydra, kind: BossKind::Hydra },
                Transform::from_xyz(10.0, 0.0, 0.0),
                Health::full(20.0),
            ))
            .id();
        hit(&mut app, head, GRAZE);
        app.update();
        let applied = drain::<DamageApplied>(&mut app);
        assert_eq!(applied.len(), 1);
        assert_eq!(applied[0].victim, ActorKind::Dragon(BossKind::Hydra));
        assert_eq!(health(&app, head), 10.0);

        hit(&mut app, head, LETHAL);
        app.update();
        app.update();
        let applied = drain::<DamageApplied>(&mut app);
        assert!(applied.len() == 1 && applied[0].fatal, "{applied:?}");
        assert!(drain::<ActorDied>(&mut app).is_empty(), "a head is no death");
        assert!(app.world().get_entity(head).is_ok(), "the head stays");
        assert!(app.world().get::<Dying>(head).is_none());
        assert!(app.world().get::<Health>(head).unwrap().is_dead());
    }
}
