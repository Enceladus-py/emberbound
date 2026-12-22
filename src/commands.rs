//! Command handler: carries out the [`Command`]s waiting in the
//! [`CommandQueue`]. It is the only writer of [`PlayerIntent`].
//!
//! Commands are carried out oldest first, in two places:
//!
//! * **Each gameplay step** (in `FixedUpdate`, before [`GameSet::Input`],
//!   while [`fighting`]): debug commands, `SetLoadout` and `Equip` are carried out
//!   until the first command that takes a step. `Intent` takes one step,
//!   `Hold` and `Wait` one step each per tick. A step that no queued command
//!   speaks for uses the devices' live intent. `Pause` freezes the step.
//! * **While gameplay is frozen** (in `Update`): `Pause` at the front of the
//!   queue pauses a fight between steps. Otherwise the first waiting command
//!   that can act on the current screen is carried out, one per frame (states
//!   change once per frame): `Resume` while paused, `ChooseBoon` while
//!   choosing, `StartRun`, `SetLoadout`, `Equip` and `GrantGear` outside a
//!   run. Commands ahead of
//!   it that need the fight (the rest of a `Hold`, debug commands) wait for
//!   it to resume, so a script can say `Hold(..), ChooseBoon(index: 0)` and
//!   the pick lands whenever the level-up comes.
//!
//! `ChooseBoon` reaching the front while fighting has no offer to act on, and
//! `Resume` and `StartRun` have nothing to do then; they are dropped with a
//! warning, so a stray pick cannot answer a later offer. A new run forgets
//! the devices' live intent but keeps the queue: a script queues its run's
//! commands before `StartRun`.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use emberbound_core::{
    AnalyticsSink, Armor, BoonChosen, BoonOffer, BoonStep, CommandQueue, DailyRun, DamageRequest, Dragon,
    GameRng, GameSet, GameState, Health, HeroState, HydraHead, Interpolated, Monster, Player, PlayerIntent,
    PlayerProfile, PotionDrunk, PotionEffects, RunBelt, RunPhase, RunSeed, RunSetup, RunStats, SpawnHorde,
    Tuning, XpCollected, fighting,
};
use emberbound_domain::boons::Boon;
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::command::{Command, Intent};
use emberbound_domain::forge::ForgeBuild;
use emberbound_domain::gear::{Equipped, GearId, Slot};
use emberbound_domain::potions::{Belt, PotionId};
use emberbound_domain::profile::Loadout;
use emberbound_domain::replay::{Recorder, Replay};

pub struct CommandsPlugin;

impl Plugin for CommandsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunRecording>()
            .add_systems(OnEnter(GameState::InRun), (forget_live_intent, fill_belt).in_set(RunSetup::Reset))
            // After the reset, which picks the run's seed.
            .add_systems(OnEnter(GameState::InRun), start_recording.in_set(RunSetup::Spawn))
            // Ahead of every gameplay system, so a command lands before the
            // hero moves or swings in the same step.
            .add_systems(FixedUpdate, apply_commands.before(GameSet::Input).run_if(fighting))
            // Before the pick is applied, so it is read in the frame it was made.
            .add_systems(Update, apply_frozen_commands.in_set(BoonStep::Apply));
    }
}

/// The current run as a replay in the making: its seed, loadout and every
/// step's commands, as the handler carried them out. Saved by the app's
/// presentation side (see `replays`); played back by `sim --replay`.
// Only the presentation side saves recordings.
#[cfg_attr(not(feature = "presentation"), allow(dead_code))]
#[derive(Resource, Debug, Clone, Default)]
pub struct RunRecording {
    seed: u64,
    loadout: Loadout,
    /// The gear worn into the run.
    gear: Equipped,
    /// The Forge build the run started with.
    forge: ForgeBuild,
    /// The potions in the run's belt (#421).
    belt: Belt,
    /// The Ember Trial picked for the run.
    trial: u32,
    /// The wallet when the run started (whether a fall offers the revive).
    gold: u64,
    /// The daily challenge's day, if the run is one.
    daily: Option<u32>,
    recorder: Recorder,
}

#[cfg_attr(not(feature = "presentation"), allow(dead_code))]
impl RunRecording {
    /// The run so far as a replay, with the game's state hash now.
    pub fn replay(&self, hash: Option<u64>) -> Replay {
        let Loadout { hero, weapon, dragon, realm } = self.loadout;
        Replay {
            version: crate::GAME_VERSION.to_owned(),
            seed: self.seed,
            loadout: (hero, dragon, realm),
            weapon: Some(weapon),
            gear: self.gear.items().collect(),
            forge: self.forge.bought(),
            belt: if self.belt.is_empty() { vec![] } else { self.belt.0.to_vec() },
            trial: self.trial,
            daily: self.daily,
            gold: self.gold,
            steps: self.recorder.steps(),
            hash: hash.map(|hash| format!("{hash:016x}")),
            commands: self.recorder.commands().to_vec(),
        }
    }

    /// Whether the recording ran out of room and is incomplete.
    pub fn is_full(&self) -> bool {
        self.recorder.is_full()
    }

    /// The replay to save now, the game's state hash being `live_hash`. A
    /// full recording stops before now, so it carries no hash: `sim
    /// --replay` then dumps its end state instead of reporting a mismatch.
    pub fn replay_to_save(&self, live_hash: u64) -> Replay {
        self.replay((!self.is_full()).then_some(live_hash))
    }
}

fn start_recording(
    seed: Res<RunSeed>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    daily: Res<DailyRun>,
    belt: Res<RunBelt>,
    mut recording: ResMut<RunRecording>,
) {
    // What the run was set up with: run setup wears exactly the profile's
    // gear and Forge build, and the wallet decides a fall's revive offer.
    *recording = RunRecording {
        seed: seed.current,
        loadout: profile.selected,
        gear: profile.equipped,
        forge: profile.forge.active().clone(),
        belt: belt.0,
        // As run setup plays it: at most the realm's open trial.
        trial: profile.trial.min(profile.trials_open(profile.selected.realm, tuning.director.trials.most)),
        gold: profile.gold,
        daily: daily.day,
        recorder: Recorder::default(),
    };
}

/// A blow nothing survives.
fn smite() -> AttackProfile {
    AttackProfile::flat(99_999.0, 0.0)
}

/// Fills the run's belt from the profile's (as far as its satchel holds
/// the potions) and forgets the last run's potion effects (#421).
fn fill_belt(profile: Res<PlayerProfile>, mut belt: ResMut<RunBelt>, mut effects: ResMut<PotionEffects>) {
    belt.0 = profile.satchel.run_belt();
    *effects = PotionEffects::default();
}

fn forget_live_intent(mut queue: ResMut<CommandQueue>, mut intent: ResMut<PlayerIntent>) {
    queue.clear_live();
    *intent = PlayerIntent::default();
}

/// The hero, as debug commands change it.
type HeroQuery<'w, 's> =
    Query<'w, 's, (&'static mut Health, &'static mut Armor, &'static mut Transform), With<Player>>;

/// What one step does with the command at the front of the queue.
enum Turn {
    /// Carried out (or dropped); look at the next one.
    Next,
    /// This step's input; the step can run.
    Step(Intent),
    /// Gameplay is frozen; this step must not run.
    Freeze,
}

/// Takes one step's worth of the tick command at the front of the queue:
/// an `Intent`, or one tick of a `Hold` or `Wait`.
fn take_tick(queue: &mut CommandQueue) -> Option<Intent> {
    let front = queue.front_mut()?;
    let (intent, ticks) = match front {
        Command::Intent(intent) => (*intent, None),
        Command::Hold { intent, ticks } => (*intent, Some(ticks)),
        Command::Wait { ticks } => (Intent::default(), Some(ticks)),
        _ => return None,
    };
    match ticks {
        Some(ticks) if *ticks > 1 => *ticks -= 1,
        _ => {
            queue.pop_front();
        }
    }
    Some(intent)
}

/// The messages debug commands send, as one parameter, so
/// [`apply_commands`] keeps room under Bevy's limit of 16.
#[derive(SystemParam)]
pub(crate) struct CommandMessages<'w> {
    xp: MessageWriter<'w, XpCollected>,
    damage: MessageWriter<'w, DamageRequest>,
    horde: MessageWriter<'w, SpawnHorde>,
}

/// What drinking a potion needs (#421), as one parameter.
#[derive(SystemParam)]
pub(crate) struct Potions<'w> {
    belt: ResMut<'w, RunBelt>,
    effects: ResMut<'w, PotionEffects>,
    run: Res<'w, RunStats>,
    drunk: MessageWriter<'w, PotionDrunk>,
    cues: MessageWriter<'w, emberbound_core::GameCue>,
}

impl Potions<'_> {
    /// Drinks the potion in belt `slot`, if there is one and the cooldown is
    /// over; the satchel loses it. Whether it was drunk.
    fn drink(
        &mut self,
        slot: usize,
        profile: &mut PlayerProfile,
        tuning: &Tuning,
        player: &mut HeroQuery,
    ) -> bool {
        let now = self.run.elapsed;
        let Ok((mut health, _, _)) = player.single_mut() else { return false };
        if health.is_dead() || !self.effects.ready(now) {
            return false;
        }
        let Some(potion) = self.belt.take(slot) else { return false };
        profile.satchel.spend(potion);
        let healed = self.effects.drink(potion, &tuning.potions, now, health.max());
        if healed > 0.0 {
            health.heal(healed);
        }
        self.drunk.write(PotionDrunk { potion, slot });
        self.cues.write(emberbound_core::GameCue::Drink);
        true
    }
}

/// Carries out commands until one takes this step, and writes the step's
/// [`PlayerIntent`].
pub(crate) fn apply_commands(
    mut queue: ResMut<CommandQueue>,
    monsters: Query<(Entity, &Transform), (With<Monster>, Without<Player>)>,
    // A Hydra's heads (and stumps) are part of the boss.
    dragons: Query<(Entity, &Transform), (Or<(With<Dragon>, With<HydraHead>)>, Without<Player>)>,
    mut player: HeroQuery,
    heroes: Query<Entity, With<Player>>,
    mut moved: Query<&mut Interpolated, With<Player>>,
    mut hero: ResMut<HeroState>,
    mut profile: ResMut<PlayerProfile>,
    mut phase: ResMut<NextState<RunPhase>>,
    mut intent: ResMut<PlayerIntent>,
    mut sent: CommandMessages,
    mut recording: ResMut<RunRecording>,
    tuning: Res<Tuning>,
    mut analytics: ResMut<AnalyticsSink>,
    mut potions: Potions,
) {
    let step = loop {
        // A zero-tick `Hold` or `Wait` takes no step.
        if matches!(queue.front(), Some(Command::Hold { ticks: 0, .. } | Command::Wait { ticks: 0 })) {
            queue.pop_front();
            continue;
        }
        if let Some(scripted) = take_tick(&mut queue) {
            break Turn::Step(scripted);
        }
        let Some(command) = queue.pop_front() else {
            break Turn::Step(queue.take_live());
        };
        if command.is_debug() {
            // Exactly as carried out, so a replay does the same.
            recording.recorder.command(command);
        }
        let turn = match command {
            Command::Pause => {
                phase.set(RunPhase::Paused);
                Turn::Freeze
            }
            Command::Resume
            | Command::ChooseBoon { .. }
            | Command::RerollBoons
            | Command::BanishBoon { .. }
            | Command::StartRun { .. }
            | Command::Revive
            | Command::GiveUp
            | Command::LeaveRun
            // The Forge is the menus' business, never a run's.
            | Command::SetForge { .. }
            | Command::BuyForgeNode { .. }
            | Command::ResetForge
            | Command::SellGear { .. }
            | Command::SellCommons => {
                warn!("dropped {command:?}: nothing to do while fighting");
                Turn::Next
            }
            Command::SetLoadout { hero, weapon, dragon, realm } => {
                set_loadout(&mut profile, Loadout::new(hero, weapon, dragon, realm), &tuning);
                Turn::Next
            }
            // Like the loadout: the next run's, never this one's.
            Command::SetTrial { trial } => {
                profile.trial = trial;
                Turn::Next
            }
            // Gear changes the profile, so the next run, never this one.
            Command::Equip { slot, item } => {
                equip(&mut profile, slot, item);
                Turn::Next
            }
            Command::GrantGear { item } => {
                profile.grant_gear(item);
                Turn::Next
            }
            Command::GrantPotion { potion } => {
                grant_potion(&mut profile, potion, &tuning);
                Turn::Next
            }
            // Like gear: the next run's belt, never this one's.
            Command::SetBelt { slot, potion } => {
                set_belt(&mut profile, slot, potion);
                Turn::Next
            }
            Command::UsePotion { slot } => {
                if potions.drink(slot, &mut profile, &tuning, &mut player) {
                    recording.recorder.command(command);
                } else {
                    warn!("ignored {command:?}: no potion there, or not ready");
                }
                Turn::Next
            }
            Command::GrantEmbers { amount } => {
                sent.xp.write(XpCollected { amount });
                Turn::Next
            }
            Command::GrantGold { amount } => {
                // Straight into the wallet: a test's gold, not a run's earnings.
                profile.gold = profile.gold.saturating_add(amount);
                Turn::Next
            }
            Command::SmiteMonsters => {
                for (target, transform) in &monsters {
                    sent.damage.write(DamageRequest {
                        target,
                        attack: smite(),
                        origin: transform.translation.truncate(),
                    });
                }
                Turn::Next
            }
            Command::SmiteDragon => {
                for (target, transform) in &dragons {
                    sent.damage.write(DamageRequest {
                        target,
                        attack: smite(),
                        origin: transform.translation.truncate(),
                    });
                }
                Turn::Next
            }
            Command::Heal => {
                if let Ok((mut health, _, _)) = player.single_mut() {
                    health.heal(99_999.0);
                }
                Turn::Next
            }
            Command::SetHealth { value } => {
                if let Ok((mut health, _, _)) = player.single_mut() {
                    health.set_current(value);
                }
                Turn::Next
            }
            Command::Hurt { amount } if !(amount.is_finite() && amount >= 0.0) => {
                warn!("ignored {command:?}: not a finite, non-negative amount");
                Turn::Next
            }
            Command::Hurt { amount } => {
                if let (Ok(target), Ok((_, _, transform))) = (heroes.single(), player.single()) {
                    // From where the hero stands: no knockback direction.
                    let origin = transform.translation.truncate();
                    sent.damage.write(DamageRequest {
                        target,
                        attack: AttackProfile::flat(amount, 0.0),
                        origin,
                    });
                }
                Turn::Next
            }
            Command::GrantBoon { boon } => {
                grant(boon, &tuning, &mut hero, &mut player, &mut analytics);
                Turn::Next
            }
            Command::SpawnHorde { count } => {
                sent.horde.write(SpawnHorde { count });
                Turn::Next
            }
            Command::Teleport { pos: (x, y) } if !(x.is_finite() && y.is_finite()) => {
                warn!("ignored {command:?}: not a finite position");
                Turn::Next
            }
            Command::Teleport { pos: (x, y) } => {
                if let Ok((_, _, mut transform)) = player.single_mut() {
                    transform.translation.x = x;
                    transform.translation.y = y;
                }
                // Drawn there at once, not slid across the screen.
                if let Ok(mut interpolated) = moved.single_mut() {
                    interpolated.teleport(Vec2::new(x, y));
                }
                Turn::Next
            }
            Command::Intent(_) | Command::Hold { .. } | Command::Wait { .. } => {
                unreachable!("tick commands are taken above")
            }
        };
        match turn {
            Turn::Next => continue,
            other => break other,
        }
    };
    if let Turn::Step(next) = step {
        recording.recorder.step(next);
        *intent = next.into();
    }
}

/// Picks the loadout for the next run, if the profile owns the hero, weapon
/// and dragon and has opened the realm.
fn set_loadout(profile: &mut PlayerProfile, loadout: Loadout, tuning: &Tuning) {
    if profile.has_hero(loadout.hero)
        && profile.has_weapon(loadout.weapon)
        && profile.has_dragon(loadout.dragon)
        && profile.has_realm(loadout.realm, tuning.realms.objectives_to_unlock)
    {
        profile.selected = loadout;
    } else {
        warn!("ignored loadout {loadout:?}: not unlocked");
    }
}

/// Wears `item` in `slot` from the next run on (or empties the slot), if
/// the profile owns it and it goes there.
fn equip(profile: &mut PlayerProfile, slot: Slot, item: Option<GearId>) {
    if !profile.equip(slot, item) {
        warn!("ignored equipping {item:?} as {slot:?}: not owned, or worn elsewhere");
    }
}

/// Puts one `potion` in the satchel, up to its cap.
fn grant_potion(profile: &mut PlayerProfile, potion: PotionId, tuning: &Tuning) {
    if !profile.satchel.add(potion, tuning.potions.stack_cap) {
        warn!("ignored granting {potion:?}: the satchel is full of it");
    }
}

/// Puts `potion` in belt `slot` for the next runs.
fn set_belt(profile: &mut PlayerProfile, slot: usize, potion: Option<PotionId>) {
    if !profile.satchel.set_belt(slot, potion) {
        warn!("ignored belt slot {slot}: the belt has {}", emberbound_domain::potions::BELT_SLOTS);
    }
}

/// Applies `boon` to the hero's stats and their health and armour.
fn grant(
    boon: Boon,
    tuning: &Tuning,
    hero: &mut HeroState,
    player: &mut HeroQuery,
    analytics: &mut AnalyticsSink,
) {
    crate::synergies::take(tuning, hero, boon, analytics);
    if let Ok((mut health, mut armor, _)) = player.single_mut() {
        health.set_max(hero.stats.max_health);
        armor.0 = hero.stats.armor;
    }
}

/// Whether `command` can act on the screen `(state, phase)` while gameplay
/// is frozen.
fn acts_while_frozen(command: &Command, state: GameState, phase: Option<RunPhase>) -> bool {
    match command {
        Command::Resume | Command::LeaveRun => phase == Some(RunPhase::Paused),
        Command::ChooseBoon { .. } | Command::RerollBoons | Command::BanishBoon { .. } => {
            phase == Some(RunPhase::ChoosingBoon)
        }
        Command::Revive | Command::GiveUp => phase == Some(RunPhase::Fallen),
        Command::StartRun { .. }
        | Command::SetLoadout { .. }
        | Command::SetTrial { .. }
        | Command::Equip { .. }
        | Command::SetBelt { .. }
        | Command::GrantPotion { .. }
        | Command::SetForge { .. }
        | Command::BuyForgeNode { .. }
        | Command::ResetForge
        | Command::SellGear { .. }
        | Command::SellCommons
        | Command::GrantGear { .. } => state != GameState::InRun,
        _ => false,
    }
}

/// Carries out pause between steps, and the commands that act while
/// gameplay is frozen (see the module docs).
pub(crate) fn apply_frozen_commands(
    mut queue: ResMut<CommandQueue>,
    state: Res<State<GameState>>,
    phase: Option<Res<State<RunPhase>>>,
    mut offer: ResMut<BoonOffer>,
    mut hero: ResMut<HeroState>,
    mut rng: ResMut<GameRng>,
    mut seed: ResMut<RunSeed>,
    mut profile: ResMut<PlayerProfile>,
    mut next_state: ResMut<NextState<GameState>>,
    mut next_phase: ResMut<NextState<RunPhase>>,
    mut chosen: MessageWriter<BoonChosen>,
    mut recording: ResMut<RunRecording>,
    tuning: Res<Tuning>,
    mut death_screen: crate::session::DeathScreen,
) {
    let phase = phase.map(|phase| *phase.get());
    if phase == Some(RunPhase::Fighting) {
        // Between steps only a pause at the front acts; the rest is the
        // steps' business, in order.
        if queue.front() == Some(&Command::Pause) && matches!(*next_phase, NextState::Unchanged) {
            queue.pop_front();
            next_phase.set(RunPhase::Paused);
        }
        return;
    }
    let state = *state.get();
    let Some(at) = queue.iter().position(|command| acts_while_frozen(command, state, phase)) else {
        return;
    };
    let command = queue.remove(at).expect("found above");
    match command {
        Command::Resume => next_phase.set(RunPhase::Fighting),
        Command::ChooseBoon { index } => match offer.0.get(index) {
            Some(boon) => {
                chosen.write(BoonChosen(*boon));
                recording.recorder.command(command);
            }
            None => warn!("ignored {command:?}: the offer has {} boons", offer.0.len()),
        },
        Command::RerollBoons if hero.rerolls > 0 && !offer.0.is_empty() => {
            hero.rerolls -= 1;
            offer.0 = crate::session::draw_offer(&hero, &tuning, &mut rng);
            recording.recorder.command(command);
        }
        Command::RerollBoons => warn!("ignored {command:?}: no reroll left this run"),
        Command::BanishBoon { index } if hero.banishes > 0 && index < offer.0.len() => {
            // The last card on the table stays unless another can take its
            // place: an offer is never left empty.
            let struck = offer.0[index];
            let others: Vec<Boon> = offer.0.iter().copied().filter(|boon| *boon != struck).collect();
            let mut after = *hero;
            after.banished = after.banished.with(struck);
            match crate::session::draw_replacement(&after, &tuning, &others, &mut rng) {
                Some(fresh) => offer.0[index] = fresh,
                None if offer.0.len() > 1 => {
                    offer.0.remove(index);
                }
                None => {
                    warn!("ignored {command:?}: no other boon to deal");
                    return;
                }
            }
            hero.banished = after.banished;
            hero.banishes -= 1;
            recording.recorder.command(command);
        }
        Command::BanishBoon { .. } => warn!("ignored {command:?}: no banish left, or no such card"),
        Command::StartRun { seed: requested } => {
            seed.requested = requested;
            next_state.set(GameState::InRun);
        }
        Command::SetLoadout { hero, weapon, dragon, realm } => {
            set_loadout(&mut profile, Loadout::new(hero, weapon, dragon, realm), &tuning)
        }
        Command::SetTrial { trial } => profile.trial = trial,
        Command::Equip { slot, item } => equip(&mut profile, slot, item),
        Command::GrantGear { item } => _ = profile.grant_gear(item),
        Command::SetBelt { slot, potion } => set_belt(&mut profile, slot, potion),
        Command::GrantPotion { potion } => grant_potion(&mut profile, potion, &tuning),
        Command::SetForge { slot } => {
            if !profile.forge.select(slot) {
                warn!("ignored {command:?}: no such build");
            }
        }
        Command::BuyForgeNode { node } => {
            if let Err(error) = profile.buy_forge_node(node, &tuning.forge) {
                warn!("ignored {command:?}: {error:?}");
            }
        }
        Command::ResetForge => _ = profile.reset_forge_build(&tuning.forge),
        Command::SellGear { item } => {
            if profile.sell_gear(item, &tuning.gear).is_none() {
                warn!("ignored {command:?}: none to sell, or the last one worn");
            }
        }
        Command::SellCommons => _ = profile.sell_spare_commons(&tuning.gear),
        Command::Revive => {
            if death_screen.revive(&mut profile) {
                recording.recorder.command(command);
                next_phase.set(RunPhase::Fighting);
            } else {
                warn!("ignored {command:?}: the wallet no longer holds the price");
            }
        }
        Command::GiveUp => {
            death_screen.give_up();
            recording.recorder.command(command);
            next_phase.set(RunPhase::Fighting);
        }
        // The run ends with the next step, as a fall does.
        Command::LeaveRun => {
            death_screen.leave();
            recording.recorder.command(command);
            next_phase.set(RunPhase::Fighting);
        }
        _ => unreachable!("only commands that act while frozen are taken"),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::{CorePlugin, RunPhase};
    use emberbound_domain::bestiary::{BossKind, MonsterKind};
    use emberbound_domain::profile::{DragonId, HeroId, RealmId};

    use super::*;

    /// A hero at the origin with 50/100 health, two monsters and a dragon.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<CommandQueue>()
            .init_resource::<HeroState>()
            .init_resource::<PlayerProfile>()
            .init_resource::<PlayerIntent>()
            .init_resource::<NextState<RunPhase>>()
            .init_resource::<RunRecording>()
            .init_resource::<Tuning>()
            .init_resource::<AnalyticsSink>()
            .init_resource::<RunBelt>()
            .init_resource::<PotionEffects>()
            .init_resource::<RunStats>()
            .add_message::<XpCollected>()
            .add_message::<DamageRequest>()
            .add_message::<SpawnHorde>()
            .add_message::<PotionDrunk>()
            .add_message::<emberbound_core::GameCue>()
            .add_systems(Update, apply_commands);
        let mut health = Health::full(100.0);
        health.damage(50.0);
        app.world_mut().spawn((Player, health, Armor(0.0), Transform::from_xyz(0.0, 0.0, 10.0)));
        let bat = || Monster { kind: MonsterKind::Bat, xp_reward: 1 };
        app.world_mut().spawn((bat(), Transform::from_xyz(5.0, 0.0, 0.0)));
        app.world_mut().spawn((bat(), Transform::from_xyz(-5.0, 0.0, 0.0)));
        app.world_mut()
            .spawn((Dragon { kind: BossKind::ALL[0], xp_reward: 1 }, Transform::from_xyz(0.0, 50.0, 0.0)));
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

    fn hero_at(app: &mut App) -> Vec3 {
        app.world_mut().query_filtered::<&Transform, With<Player>>().single(app.world()).unwrap().translation
    }

    fn written<M: Message + Clone>(app: &App) -> Vec<M> {
        let messages = app.world().resource::<Messages<M>>();
        messages.get_cursor().read(messages).cloned().collect()
    }

    fn intent(app: &App) -> PlayerIntent {
        *app.world().resource::<PlayerIntent>()
    }

    fn walk(x: f32) -> Intent {
        Intent { movement: (x, 0.0), ..default() }
    }

    #[test]
    fn a_full_recording_is_saved_without_the_live_hash() {
        let mut recording = RunRecording { seed: 5, recorder: Recorder::with_cap(2), ..default() };
        recording.recorder.step(Intent::default());
        assert_eq!(recording.replay_to_save(0xabc).hash.as_deref(), Some("0000000000000abc"));
        recording.recorder.command(Command::Heal);
        recording.recorder.step(Intent { attack: true, ..default() });
        assert!(recording.is_full());
        let replay = recording.replay_to_save(0xabc);
        assert_eq!(replay.hash, None);
        assert_eq!(replay.steps, 1);
    }

    #[test]
    fn a_belt_potion_is_drunk_once_and_leaves_the_satchel() {
        let mut app = app();
        {
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            profile.satchel.add(PotionId::HealingDraught, 9);
            profile.satchel.add(PotionId::FuryFlask, 9);
        }
        app.world_mut().resource_mut::<RunBelt>().0 =
            Belt([None, Some(PotionId::HealingDraught), Some(PotionId::FuryFlask)]);
        run(&mut app, &[Command::UsePotion { slot: 1 }]);
        assert_eq!(hero_health(&mut app), 90.0, "40% of 100 healed");
        assert_eq!(app.world().resource::<RunBelt>().get(1), None, "the slot is spent");
        let profile = app.world().resource::<PlayerProfile>();
        assert_eq!(profile.satchel.count(PotionId::HealingDraught), 0);
        assert_eq!(written::<PotionDrunk>(&app), [PotionDrunk { potion: PotionId::HealingDraught, slot: 1 }]);
        // The cooldown holds the next one back; an empty slot does nothing.
        run(&mut app, &[Command::UsePotion { slot: 2 }, Command::UsePotion { slot: 0 }]);
        assert_eq!(app.world().resource::<RunBelt>().get(2), Some(PotionId::FuryFlask));
        app.world_mut().resource_mut::<RunStats>().elapsed = 10.0;
        run(&mut app, &[Command::UsePotion { slot: 2 }]);
        assert!(app.world().resource::<PotionEffects>().damage_factor(10.0) > 1.0);
        let recorded = app.world().resource::<RunRecording>().recorder.commands().to_vec();
        let drunk: Vec<_> = recorded.into_iter().filter(|c| matches!(c, Command::UsePotion { .. })).collect();
        assert_eq!(
            drunk,
            [Command::UsePotion { slot: 1 }, Command::UsePotion { slot: 2 }],
            "only what was drunk"
        );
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
    fn smiting_the_dragon_strikes_a_hydras_heads_too() {
        let mut app = app();
        let body = app.world_mut().query_filtered::<Entity, With<Dragon>>().single(app.world()).unwrap();
        let head = HydraHead { hydra: body, kind: BossKind::Hydra };
        app.world_mut().spawn((head, Transform::from_xyz(20.0, 50.0, 0.0)));
        run(&mut app, &[Command::SmiteDragon]);
        assert_eq!(written::<DamageRequest>(&app).len(), 2, "the body and its head");
    }

    #[test]
    fn hurt_is_a_blow_on_the_hero() {
        let mut app = app();
        run(&mut app, &[Command::Hurt { amount: 30.0 }, Command::Hurt { amount: f32::NAN }]);
        let hits = written::<DamageRequest>(&app);
        assert_eq!(hits.len(), 1, "a NaN amount is ignored");
        let hero = app.world_mut().query_filtered::<Entity, With<Player>>().single(app.world()).unwrap();
        assert_eq!(hits[0].target, hero);
        assert_eq!(hits[0].attack.damage, 30.0);
        assert_eq!(hits[0].attack.crit_chance, 0.0);
        assert_eq!(hero_health(&mut app), 50.0, "combat, not the handler, applies the blow");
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

    /// Run variety: the kut that completes a set awakens its synergy.
    #[test]
    fn granting_the_last_kut_of_a_set_awakens_its_synergy() {
        use emberbound_domain::synergy::Synergy;
        let mut app = app();
        run(&mut app, &[Command::GrantBoon { boon: Boon::Hearthkeeper }]);
        assert!(app.world().resource::<HeroState>().stats.awakened().is_empty());
        run(&mut app, &[Command::GrantBoon { boon: Boon::WardensVigor }]);
        let stats = app.world().resource::<HeroState>().stats;
        assert!(stats.awakened().contains(Synergy::HearthAndHome));
        let max =
            app.world_mut().query_filtered::<&Health, With<Player>>().single(app.world()).unwrap().max();
        assert_eq!(max, stats.max_health, "the synergy's health counts too");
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
        assert_eq!(hero_at(&mut app), Vec3::new(0.0, 0.0, 10.0));
    }

    #[test]
    fn commands_with_nothing_to_do_while_fighting_are_dropped() {
        let mut app = app();
        let stats = app.world().resource::<HeroState>().stats;
        run(
            &mut app,
            &[Command::Resume, Command::ChooseBoon { index: 0 }, Command::StartRun { seed: Some(1) }],
        );
        assert_eq!(app.world().resource::<HeroState>().stats, stats);
        assert_eq!(hero_health(&mut app), 50.0);
        assert!(written::<DamageRequest>(&app).is_empty());
    }

    #[test]
    fn teleport_moves_the_hero_at_once_and_keeps_its_layer() {
        let mut app = app();
        let hero = app.world_mut().query_filtered::<Entity, With<Player>>().single(app.world()).unwrap();
        app.world_mut().entity_mut(hero).insert(Interpolated::default());
        run(&mut app, &[Command::Teleport { pos: (120.0, -40.0) }]);
        assert_eq!(hero_at(&mut app), Vec3::new(120.0, -40.0, 10.0));
        let mut jumped = Interpolated::default();
        jumped.teleport(Vec2::new(120.0, -40.0));
        assert_eq!(*app.world().get::<Interpolated>(hero).unwrap(), jumped, "never drawn in between");
    }

    #[test]
    fn debug_commands_and_the_steps_intent_land_in_the_same_step() {
        let mut app = app();
        let queue = [Command::Teleport { pos: (30.0, 0.0) }, Command::Intent(walk(1.0)), Command::Heal];
        app.world_mut().resource_mut::<CommandQueue>().extend(queue);
        app.update();
        assert_eq!(hero_at(&mut app).x, 30.0);
        assert_eq!(intent(&app).movement, Vec2::X);
        assert_eq!(hero_health(&mut app), 50.0, "the heal waits for the next step");
        app.update();
        assert_eq!(hero_health(&mut app), 100.0);
        assert_eq!(intent(&app), PlayerIntent::default(), "no input of its own: the devices' (none)");
    }

    #[test]
    fn hold_and_wait_take_one_step_per_tick() {
        let mut app = app();
        let queue = [
            Command::Hold { intent: walk(1.0), ticks: 3 },
            Command::Wait { ticks: 2 },
            Command::Hold { intent: walk(-1.0), ticks: 0 },
            Command::Intent(walk(0.5)),
        ];
        app.world_mut().resource_mut::<CommandQueue>().extend(queue);
        let mut seen = Vec::new();
        for _ in 0..7 {
            app.update();
            seen.push(intent(&app).movement.x);
        }
        assert_eq!(seen, [1.0, 1.0, 1.0, 0.0, 0.0, 0.5, 0.0]);
        assert!(app.world().resource::<CommandQueue>().is_empty());
    }

    #[test]
    fn scripted_input_wins_over_the_devices_until_it_runs_out() {
        let mut app = app();
        let mut queue = app.world_mut().resource_mut::<CommandQueue>();
        queue.set_live(Intent { dash: true, ..walk(-1.0) });
        queue.push_back(Command::Intent(walk(1.0)));
        app.update();
        assert_eq!(intent(&app).movement, Vec2::X);
        app.update();
        assert_eq!((intent(&app).movement, intent(&app).dash), (Vec2::NEG_X, true));
        app.update();
        assert!(!intent(&app).dash, "one dash per press");
    }

    #[test]
    fn pause_freezes_the_step_and_keeps_what_follows() {
        let mut app = app();
        run(&mut app, &[Command::Intent(walk(1.0))]);
        app.world_mut().resource_mut::<CommandQueue>().extend([Command::Pause, Command::Heal]);
        app.update();
        assert!(matches!(
            *app.world().resource::<NextState<RunPhase>>(),
            NextState::Pending(RunPhase::Paused)
        ));
        assert_eq!(intent(&app).movement, Vec2::X, "no step ran, nothing new was written");
        assert_eq!(app.world().resource::<CommandQueue>().len(), 1, "the heal waits for the fight");
    }

    #[test]
    fn a_loadout_needs_unlocked_picks() {
        let mut app = app();
        let unlocked = app.world().resource::<PlayerProfile>().selected;
        run(
            &mut app,
            &[Command::SetLoadout {
                hero: unlocked.hero,
                weapon: None,
                dragon: unlocked.dragon,
                realm: RealmId::ALL[1],
            }],
        );
        let needed = app.world().resource::<Tuning>().realms.objectives_to_unlock;
        let second_realm_open = app.world().resource::<PlayerProfile>().has_realm(RealmId::ALL[1], needed);
        let selected = app.world().resource::<PlayerProfile>().selected;
        if second_realm_open {
            assert_eq!(selected.realm, RealmId::ALL[1]);
            assert_eq!(selected.weapon, unlocked.hero.starting_weapon());
        } else {
            assert_eq!(selected, unlocked, "a locked realm is not picked");
        }
        let second = unlocked.hero.armory()[1];
        if app.world().resource::<PlayerProfile>().has_weapon(second) {
            run(
                &mut app,
                &[Command::SetLoadout {
                    hero: unlocked.hero,
                    weapon: Some(second),
                    dragon: unlocked.dragon,
                    realm: RealmId::ALL[1],
                }],
            );
            assert_eq!(app.world().resource::<PlayerProfile>().selected.weapon, second);
        }
        let profile = app.world().resource::<PlayerProfile>();
        if let Some(locked) = HeroId::ALL.iter().copied().find(|hero| !profile.has_hero(*hero)) {
            run(
                &mut app,
                &[Command::SetLoadout {
                    hero: locked,
                    weapon: None,
                    dragon: DragonId::ALL[0],
                    realm: RealmId::ALL[0],
                }],
            );
            assert_ne!(app.world().resource::<PlayerProfile>().selected.hero, locked);
        }
    }

    #[test]
    fn a_loadout_in_a_locked_realm_is_ignored() {
        let mut app = app();
        let needed = app.world().resource::<Tuning>().realms.objectives_to_unlock;
        let before = app.world().resource::<PlayerProfile>().selected;
        let realm = RealmId::ALL[1];
        let open = app.world().resource::<PlayerProfile>().has_realm(realm, needed);
        let set = Command::SetLoadout { hero: before.hero, weapon: None, dragon: before.dragon, realm };
        run(&mut app, &[set]);
        let picked = app.world().resource::<PlayerProfile>().selected.realm;
        assert_eq!(picked == realm, open);

        // Enough objectives in the realm before it opens it.
        app.world_mut().resource_mut::<PlayerProfile>().realm_progress.insert(
            RealmId::ALL[0],
            emberbound_domain::profile::RealmProgress { objectives_done: needed, best_time: None, trials: 0 },
        );
        run(&mut app, &[set]);
        assert_eq!(app.world().resource::<PlayerProfile>().selected.realm, realm);
    }

    #[test]
    fn gear_is_granted_and_worn_from_the_next_run_on() {
        let mut app = app();
        let boots = Command::Equip { slot: Slot::Boots, item: Some(GearId::SwiftBoots) };
        run(&mut app, &[boots]);
        assert!(app.world().resource::<PlayerProfile>().equipped.is_empty(), "not owned yet");
        run(&mut app, &[Command::GrantGear { item: GearId::SwiftBoots }, boots]);
        let profile = app.world().resource::<PlayerProfile>();
        assert!(profile.owns_gear(GearId::SwiftBoots));
        assert_eq!(profile.equipped, Equipped::of([GearId::SwiftBoots]));
        let stats = app.world().resource::<HeroState>().stats;
        assert_eq!(stats, HeroState::default().stats, "this run is played as it began");
        run(&mut app, &[Command::Equip { slot: Slot::Boots, item: None }]);
        assert!(app.world().resource::<PlayerProfile>().equipped.is_empty());
    }

    #[test]
    fn gear_set_up_before_a_run_is_recorded_with_it() {
        let mut app = game();
        app.world_mut().resource_mut::<CommandQueue>().extend([
            Command::GrantGear { item: GearId::BoneCharm },
            Command::Equip { slot: Slot::Amulet, item: Some(GearId::BoneCharm) },
            Command::StartRun { seed: Some(5) },
        ]);
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(screen(&app).0, GameState::InRun);
        let replay = app.world().resource::<RunRecording>().replay(None);
        assert_eq!(replay.gear, [GearId::BoneCharm]);
    }

    /// The real game loop around the handler: states, fixed steps (one per
    /// update) and the boon pick, on the main menu.
    fn game() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            // The death screen's answers end the run through the session's.
            .init_resource::<crate::session::Aftermath>()
            .add_plugins((CorePlugin, CommandsPlugin));
        let step = app.world().resource::<Time<Fixed>>().timestep();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(step));
        app.update();
        app
    }

    fn screen(app: &App) -> (GameState, Option<RunPhase>) {
        let phase = app.world().get_resource::<State<RunPhase>>().map(|phase| *phase.get());
        (*app.world().resource::<State<GameState>>().get(), phase)
    }

    #[test]
    fn start_run_enters_a_run_with_the_requested_seed() {
        let mut app = game();
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::StartRun { seed: Some(77) });
        app.update();
        app.update();
        assert_eq!(screen(&app), (GameState::InRun, Some(RunPhase::Fighting)));
        assert_eq!(app.world().resource::<RunSeed>().requested, Some(77), "for the run reset to use");
    }

    #[test]
    fn a_pick_behind_a_hold_lands_when_the_offer_comes() {
        let mut app = game();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        app.world_mut()
            .resource_mut::<CommandQueue>()
            .extend([Command::Hold { intent: walk(1.0), ticks: 10 }, Command::ChooseBoon { index: 1 }]);
        for _ in 0..3 {
            app.update();
        }
        // A level-up three steps in.
        app.insert_resource(BoonOffer(vec![Boon::Scalemail, Boon::Fervor, Boon::WardensVigor]));
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(RunPhase::ChoosingBoon);
        app.update();
        assert_eq!(screen(&app).1, Some(RunPhase::ChoosingBoon));
        app.update();
        let picks: Vec<Boon> = written::<BoonChosen>(&app).iter().map(|pick| pick.0).collect();
        assert_eq!(picks, [Boon::Fervor]);
        let queue = app.world().resource::<CommandQueue>();
        assert_eq!(queue.len(), 1, "the rest of the hold waits for the fight");
        assert!(matches!(queue[0], Command::Hold { ticks: 7, .. }), "{queue:?}");
    }

    #[test]
    fn a_banish_strikes_a_boon_for_the_rest_of_the_run() {
        let mut app = game();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        app.world_mut().resource_mut::<HeroState>().banishes = 1;
        app.insert_resource(BoonOffer(vec![Boon::Scalemail, Boon::Fervor, Boon::WardensVigor]));
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(RunPhase::ChoosingBoon);
        app.update();
        let queue = [Command::BanishBoon { index: 1 }, Command::BanishBoon { index: 0 }];
        app.world_mut().resource_mut::<CommandQueue>().extend(queue);
        app.update();
        app.update();
        let hero = *app.world().resource::<HeroState>();
        assert_eq!(hero.banishes, 0);
        assert!(hero.banished.contains(Boon::Fervor) && hero.banished.len() == 1);
        let offer = &app.world().resource::<BoonOffer>().0;
        assert_eq!(offer.len(), 3, "a fresh card in its place: {offer:?}");
        assert_eq!((offer[0], offer[2]), (Boon::Scalemail, Boon::WardensVigor), "the others stay");
        assert!(!offer.contains(&Boon::Fervor));
        assert!(app.world().resource::<CommandQueue>().is_empty(), "the second ask is dropped");
    }

    #[test]
    fn a_reroll_trades_the_offer_once_a_run() {
        let mut app = game();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        // The run's reset (the session's) gives the progression's rerolls.
        app.world_mut().resource_mut::<HeroState>().rerolls = 1;
        app.insert_resource(BoonOffer(vec![Boon::Scalemail, Boon::Fervor, Boon::WardensVigor]));
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(RunPhase::ChoosingBoon);
        app.update();
        app.world_mut().resource_mut::<CommandQueue>().extend([Command::RerollBoons, Command::RerollBoons]);
        app.update();
        app.update();
        assert_eq!(app.world().resource::<HeroState>().rerolls, 0);
        assert_eq!(app.world().resource::<BoonOffer>().0.len(), 3, "a fresh offer of three");
        assert!(app.world().resource::<CommandQueue>().is_empty(), "the second ask is dropped");
    }

    #[test]
    fn pause_and_resume_between_steps() {
        let mut app = game();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        // A frame with no step still pauses.
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::Pause);
        app.update();
        app.update();
        assert_eq!(screen(&app).1, Some(RunPhase::Paused));
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::Resume);
        app.update();
        app.update();
        assert_eq!(screen(&app).1, Some(RunPhase::Fighting));
    }
}
