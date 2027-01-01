//! Application layer: the life cycle of a run. Resets run resources, turns
//! collected embers into levels and boons, and decides when a run is lost
//! or won. It orchestrates the domain; it holds no rules of its own.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use emberbound_core::{
    ActorDied, ActorKind, AnalyticsSink, Armor, BoonChosen, BoonOffer, BoonStep, ChangeScreen, CommandQueue,
    Crashed, DuetStruck, GameRng, GameSet, GameState, Health, HeroState, Invulnerable, LeveledUp, MenuInput,
    NewBest, Owner, PauseCard, PauseScreen, PerfectDodged, Player, PlayerProfile, Poisoned, RideTurned,
    RunPhase, RunSeed, RunSetup, RunStats, Terrain, Today, Tuning, TuningReloaded, XpCollected,
};
use emberbound_domain::analytics::{GameEvent, RunOutcome};
use emberbound_domain::bestiary::Foe;
use emberbound_domain::boons::{Boon, BoonSet, Rarity};
use emberbound_domain::command::Command;
use emberbound_domain::economy::{REVIVE_COVER_SECONDS, REVIVE_HEALTH, revive_price};
use emberbound_domain::grudge::{GRUDGE_SALT, Grudge, RunGrudge};
use emberbound_domain::missions::Deeds;
use emberbound_domain::profile::Profile;
use emberbound_domain::records::BestRun;
use emberbound_domain::ride::RideEvent;
use emberbound_domain::roster::WeaponPattern;
use emberbound_domain::shade::{RunShade, Shade};

const BOONS_PER_OFFER: usize = 3;
/// Seconds the world lingers after the hero falls or the last dragon dies.
const AFTERMATH_SECONDS: f32 = 1.4;

pub struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        if let Some(seed) = crate::query::setting("seed", "EMBERBOUND_SEED") {
            match crate::query::parse_seed(&seed) {
                Some(seed) => {
                    info!("Every run starts from seed {seed}");
                    app.insert_resource(RunSeed::fixed(seed));
                }
                None => warn!("Ignoring seed {seed:?}: not a whole number"),
            }
        }
        app.init_resource::<PendingBoons>()
            .init_resource::<Aftermath>()
            .add_systems(Startup, |mut analytics: ResMut<AnalyticsSink>| {
                analytics.record(GameEvent::SessionStart)
            })
            .add_systems(OnEnter(GameState::InRun), reset_run.in_set(RunSetup::Reset))
            .add_systems(
                FixedUpdate,
                (
                    track_run,
                    crate::objectives::track_objectives,
                    crate::objectives::renew_objectives,
                    crate::grudge::track_grudge,
                    crate::shade::win_back,
                    grant_levels,
                    raise_vitals,
                    offer_next_boon,
                    finish_run,
                )
                    .chain()
                    .in_set(GameSet::Resolve.of(Owner::App)),
            )
            .add_systems(
                Update,
                apply_chosen_boon
                    .in_set(BoonStep::Apply)
                    // Picks arrive as commands.
                    .after(crate::commands::apply_frozen_commands)
                    .run_if(in_state(RunPhase::ChoosingBoon)),
            )
            .add_systems(
                Update,
                toggle_pause
                    .before(crate::commands::apply_frozen_commands)
                    .run_if(in_state(GameState::InRun)),
            )
            .add_systems(Update, change_screen)
            .add_systems(Update, adopt_reloaded_progression.run_if(in_state(GameState::InRun)));
    }
}

/// Level-ups, and the chest for finishing every objective, that still owe
/// the player a boon choice.
#[derive(Resource, Default)]
pub(crate) struct PendingBoons(pub(crate) u32);

/// Set when the run has been decided; the outcome screen follows shortly.
#[derive(Resource, Default)]
pub(crate) struct Aftermath(Option<(Timer, GameState)>);

/// The death screen's offer, once a run (#64): when the fall's aftermath
/// is over, a run that has not been offered a revive yet freezes on
/// [`RunPhase::Fallen`] instead of ending, if the wallet holds the price. The
/// price rises with each elder dragon slain. Aurelion's bond is the run's
/// revive already (free, at its own share of health), so a run with Aurelion
/// is never offered one, and neither is a run whose last dragon died too
/// (reviving it would leave nothing to win).
fn may_offer_revive(stats: &RunStats, hero: &HeroState, tuning: &Tuning, gold: u64) -> bool {
    let bonded = tuning.companions.spec(hero.dragon).free_revive > 0.0;
    let chain = tuning.realms.spec(hero.realm).chain_length();
    let chain_done = chain > 0 && stats.dragons_slain >= chain;
    !stats.revive_offered && !bonded && !chain_done && gold >= revive_price(stats.dragons_slain)
}

/// What the death screen's answers change: the run's stats, its end, and
/// the hero. Carried out with the other commands that act while frozen.
#[derive(SystemParam)]
pub(crate) struct DeathScreen<'w, 's> {
    stats: ResMut<'w, RunStats>,
    aftermath: ResMut<'w, Aftermath>,
    player: Query<'w, 's, (Entity, &'static mut Health), With<Player>>,
    commands: Commands<'w, 's>,
}

impl DeathScreen<'_, '_> {
    /// Has the next step trade the objective at `index` for another (#708).
    pub(crate) fn swap_objective(&mut self, index: usize) {
        self.stats.objective_swap = Some(index);
    }

    /// Pays the revive's price from `profile` and brings the hero back at
    /// half health, out of harm's way a moment. False, and nothing changed,
    /// if the wallet is short.
    pub(crate) fn revive(&mut self, profile: &mut Profile) -> bool {
        if !profile.spend(revive_price(self.stats.dragons_slain)) {
            return false;
        }
        if let Ok((hero, mut health)) = self.player.single_mut() {
            health.revive(REVIVE_HEALTH);
            // Whoever struck them down did not end the run.
            self.stats.grudge.killer = None;
            // A paid revive starts clean: a scorpion's poison doesn't follow the hero back.
            self.commands
                .entity(hero)
                .try_insert(Invulnerable::seconds(REVIVE_COVER_SECONDS))
                .try_remove::<Poisoned>();
        }
        true
    }

    /// The run ends as it would have without the offer: its end screen
    /// follows with the next step. A realm cleared stays won, and an end
    /// already decided (a fall just before the last boss's) stays as it was.
    pub(crate) fn give_up(&mut self) {
        let outcome = match &self.aftermath.0 {
            Some((_, decided)) => *decided,
            None if self.stats.cleared => GameState::Victory,
            None => GameState::GameOver,
        };
        self.aftermath.0 = Some((Timer::from_seconds(0.0, TimerMode::Once), outcome));
    }

    /// The player left the run from the pause screen: it ends as a fall
    /// would, with the next step, and offers no revive (they chose to go).
    pub(crate) fn leave(&mut self) {
        self.stats.revive_offered = true;
        self.give_up();
    }
}

/// Menus ask for screens; picking Play enters a fresh run.
fn change_screen(mut requests: MessageReader<ChangeScreen>, mut next: ResMut<NextState<GameState>>) {
    if let Some(ChangeScreen(screen)) = requests.read().last() {
        next.set(*screen);
    }
}

fn reset_run(
    time: Res<Time<Real>>,
    mut seed: ResMut<RunSeed>,
    mut rng: ResMut<GameRng>,
    mut terrain: ResMut<Terrain>,
    mut hero: ResMut<HeroState>,
    mut stats: ResMut<RunStats>,
    mut offer: ResMut<BoonOffer>,
    mut pending: ResMut<PendingBoons>,
    mut aftermath: ResMut<Aftermath>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    mut analytics: ResMut<AnalyticsSink>,
) {
    // A hero, weapon, dragon or realm the player can't pick (a damaged save,
    // say) falls back to the default.
    let loadout = profile.playable(profile.selected, tuning.realms.objectives_to_unlock);
    *hero = HeroState::new(&tuning, loadout.hero, loadout.weapon);
    // The gear worn goes into every run (the profile only wears what it owns).
    hero.equip(&tuning, profile.equipped);
    // The active Forge build starts every run.
    profile.forge.active().strengthen(&tuning.forge, &mut hero.stats);
    // A dragon the tuning does not list yet plays as Cinder.
    hero.dragon = tuning.companions.resolve(loadout.dragon);
    let hearts = tuning.bond.hearts(profile.bond(hero.dragon));
    hero.befriend(&tuning, hearts);
    // Likewise a realm it does not list yet plays as Emberwood, and so does
    // one the player has not opened (a damaged save, say).
    let realm = if profile.has_realm(loadout.realm, tuning.realms.objectives_to_unlock) {
        tuning.realms.resolve(loadout.realm)
    } else {
        emberbound_domain::profile::RealmId::Emberwood
    };
    hero.realm = realm;
    // An Ember Trial only where it is open.
    hero.trial = profile.trial.min(profile.trials_open(realm, tuning.director.trials.most));
    hero.returning = profile.realm(realm).best_time.is_some();
    analytics.record(GameEvent::RunStart { hero: hero.hero, dragon: hero.dragon, realm });
    // Unless a seed was asked for, the moment the player pressed start is
    // as good a seed as any.
    let seed = seed.next(time.elapsed().as_nanos() as u64);
    info!("Run seed: {seed}");
    *rng = GameRng::new(seed);
    *terrain = Terrain::endless_in(rng.next_u64(), tuning.realms.spec(realm).terrain);
    *stats = RunStats::default();
    stats.grudge.foe = profile.grudge;
    stats.shade = RunShade::new(profile.shade);
    let year = tuning.calendar.year(profile.stats.runs);
    stats.wishes.year = year.map(|year| tuning.calendar.bargain(year));
    offer.0.clear();
    pending.0 = 0;
    aftermath.0 = None;
}

/// Rebuilds the hero from reloaded tuning data mid-run: the new starting
/// stats (with the run's gear and the Forge) with the boons taken so far,
/// and the new XP curve.
fn adopt_reloaded_progression(
    mut reloads: MessageReader<TuningReloaded>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    mut hero: ResMut<HeroState>,
    mut player: Query<(&mut Health, &mut Armor), With<Player>>,
) {
    if reloads.read().count() == 0 {
        return;
    }
    // A hero the reloaded roster no longer lists plays as `resolve` says.
    (hero.hero, hero.weapon) = tuning.roster.resolve(hero.hero, hero.weapon);
    hero.dragon = tuning.companions.resolve(hero.dragon);
    let mut start = tuning.hero_stats(hero.hero, hero.weapon);
    tuning.gear.equip(&hero.gear, &mut start);
    profile.forge.active().strengthen(&tuning.forge, &mut start);
    tuning.bond.strengthen(hero.hearts, &mut start);
    // The synergies the kuts complete stay awake (run variety).
    hero.stats = tuning.synergies.rebuild(&hero.stats, start, &tuning.boons);
    hero.progress.set_curve(tuning.progression.xp_curve);
    // A fallen hero stays fallen: raising the max would heal them.
    if let Ok((mut health, mut armor)) = player.single_mut()
        && !health.is_dead()
    {
        health.set_max(hero.stats.max_health);
        armor.0 = hero.stats.armor;
    }
}

fn track_run(
    time: Res<Time>,
    // Unread since the clear stopped ending the run (#358), but kept, so
    // the gameplay step's systems keep their order and replays their runs.
    _tuning: Res<Tuning>,
    _hero: Res<HeroState>,
    mut stats: ResMut<RunStats>,
    mut deaths: MessageReader<ActorDied>,
    mut dodged: MessageReader<PerfectDodged>,
    (mut crashed, mut duets, mut rides): (
        MessageReader<Crashed>,
        MessageReader<DuetStruck>,
        MessageReader<RideTurned>,
    ),
    mut aftermath: ResMut<Aftermath>,
) {
    stats.elapsed += time.delta_secs();
    stats.perfect_dodges += dodged.read().count() as u32;
    stats.crashes += crashed.read().count() as u32;
    stats.duets += duets.read().count() as u32;
    stats.rides += rides.read().filter(|ride| ride.event == RideEvent::Mounted).count() as u32;
    for death in deaths.read() {
        let outcome = match death.kind {
            // One a summoner raised is no kill: no gold, no achievement.
            ActorKind::Monster(_) if death.raised => None,
            ActorKind::Monster(kind) => {
                stats.kills += 1;
                stats.slain.add(Foe::Monster(kind), 1);
                None
            }
            // The fall that ends the realm's chain clears it, but the run
            // goes on as an encore (#358; `monsters` marks it cleared).
            ActorKind::Dragon(kind) => {
                stats.dragons_slain += 1;
                stats.slain.add(Foe::Boss(kind), 1);
                None
            }
            // A hero who cleared the realm falls a winner.
            ActorKind::Hero if stats.cleared => Some(GameState::Victory),
            ActorKind::Hero => Some(GameState::GameOver),
        };
        if let (Some(outcome), None) = (outcome, &aftermath.0) {
            aftermath.0 = Some((Timer::from_seconds(AFTERMATH_SECONDS, TimerMode::Once), outcome));
        }
    }
}

/// Gives the hero `amount` experience. Each level it brings owes a kut or,
/// later in the run, mostly a small boost at once
/// ([`emberbound_domain::progression::KutPicks`], #554).
pub(crate) fn gain_xp(
    amount: u32,
    tuning: &Tuning,
    hero: &mut HeroState,
    pending: &mut PendingBoons,
    leveled: &mut MessageWriter<LeveledUp>,
) {
    let gained = hero.progress.add_xp(amount);
    if gained == 0 {
        return;
    }
    let (level, rules) = (hero.progress.level(), tuning.kut_picks(hero.realm));
    let picks = rules.picks(level, gained);
    pending.0 += picks;
    if picks < gained {
        tuning.synergies.boost(&mut hero.stats, &rules.boost.effects(), gained - picks);
    }
    leveled.write(LeveledUp { level });
}

/// The health a level's boost gave shows at once.
fn raise_vitals(
    mut levels: MessageReader<LeveledUp>,
    hero: Res<HeroState>,
    mut player: Query<&mut Health, With<Player>>,
) {
    if levels.read().count() > 0
        && let Ok(mut health) = player.single_mut()
        && health.max() != hero.stats.max_health
    {
        health.set_max(hero.stats.max_health);
    }
}

fn grant_levels(
    mut collected: MessageReader<XpCollected>,
    tuning: Res<Tuning>,
    mut hero: ResMut<HeroState>,
    mut pending: ResMut<PendingBoons>,
    mut leveled: MessageWriter<LeveledUp>,
) {
    for xp in collected.read() {
        gain_xp(xp.amount, &tuning, &mut hero, &mut pending, &mut leveled);
    }
    // A boss chest gathered: one more offer, of rare and legendary kut.
    if hero.chests > hero.chests_queued {
        pending.0 += hero.chests - hero.chests_queued;
        hero.chests_queued = hero.chests;
    }
}

/// How the run's weapon strikes: boon offers leave out what it can't use.
fn pattern(hero: &HeroState, tuning: &Tuning) -> WeaponPattern {
    tuning.roster.resolve(hero.hero, hero.weapon).1.pattern()
}

/// A fresh offer of boons for the hero's level, drawn from the run's
/// random source.
pub(crate) fn draw_offer(hero: &HeroState, tuning: &Tuning, rng: &mut GameRng) -> Vec<Boon> {
    let pattern = pattern(hero, tuning);
    // A boss chest deals the weapon's evolution first, once it is awake.
    let evolution = (hero.chests > 0)
        .then(|| tuning.boons.evolution(&hero.stats, pattern))
        .flatten()
        .filter(|boon| !hero.banished.contains(*boon));
    let mut offer: Vec<Boon> = evolution.into_iter().collect();
    offer.extend(tuning.boons.offer_excluding(
        BOONS_PER_OFFER - offer.len(),
        &hero.stats,
        pattern,
        hero.progress.level(),
        excluded(hero, tuning),
        tuning.synergies.lean(|boon| hero.stats.stacks(boon)),
        rng,
    ));
    offer
}

/// What an offer leaves out: the banished boons, and while a boss chest is
/// open the common ones, so it deals rare and legendary kut only (all of
/// them, if every rarer one is taken to its limit).
fn excluded(hero: &HeroState, tuning: &Tuning) -> BoonSet {
    if hero.chests == 0 {
        return hero.banished;
    }
    let commons = Boon::ALL
        .into_iter()
        .filter(|boon| tuning.boons.rarity(*boon) == Rarity::Common)
        .fold(hero.banished, BoonSet::with);
    let rarer_left = Boon::ALL
        .into_iter()
        .any(|boon| !commons.contains(boon) && tuning.boons.dealt(boon, &hero.stats, pattern(hero, tuning)));
    if rarer_left { commons } else { hero.banished }
}

/// A card to deal in place of a banished one: never one already on the
/// table or banished. `None` when no boon is left to deal.
pub(crate) fn draw_replacement(
    hero: &HeroState,
    tuning: &Tuning,
    table: &[Boon],
    rng: &mut GameRng,
) -> Option<Boon> {
    let excluded = table.iter().fold(excluded(hero, tuning), |set, boon| set.with(*boon));
    let lean = tuning.synergies.lean(|boon| hero.stats.stacks(boon));
    tuning
        .boons
        .offer_excluding(1, &hero.stats, pattern(hero, tuning), hero.progress.level(), excluded, lean, rng)
        .pop()
}

fn offer_next_boon(
    pending: Res<PendingBoons>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    aftermath: Res<Aftermath>,
    mut rng: ResMut<GameRng>,
    mut offer: ResMut<BoonOffer>,
    mut phase: ResMut<NextState<RunPhase>>,
) {
    if pending.0 > 0 && aftermath.0.is_none() {
        offer.0 = draw_offer(&hero, &tuning, &mut rng);
        phase.set(RunPhase::ChoosingBoon);
    }
}

/// Applies the first pick of the frame that names a boon from the current
/// offer. Key, tap and click can all fire in one frame; the rest are dropped,
/// so each offer yields at most one boon and the next offer is always seen.
fn apply_chosen_boon(
    mut chosen: MessageReader<BoonChosen>,
    mut hero: ResMut<HeroState>,
    tuning: Res<Tuning>,
    mut pending: ResMut<PendingBoons>,
    mut rng: ResMut<GameRng>,
    mut offer: ResMut<BoonOffer>,
    mut phase: ResMut<NextState<RunPhase>>,
    mut player: Query<(&mut Health, &mut Armor), With<Player>>,
    mut analytics: ResMut<AnalyticsSink>,
) {
    // Read every pick, so none is left over for a later offer.
    let picks: Vec<Boon> = chosen.read().map(|&BoonChosen(boon)| boon).collect();
    let Some(boon) = picks.into_iter().find(|boon| offer.0.contains(boon)) else {
        return;
    };
    if pending.0 == 0 {
        return;
    }
    analytics.record(GameEvent::BoonPicked { boon, level: hero.progress.level() });
    for dose in 0..hero.kut_doses(&tuning) {
        // A kut at its limit takes no more, but the first always counts.
        if dose == 0 || hero.stats.can_take(boon, &tuning.boons) {
            crate::synergies::take(&tuning, &mut hero, boon, &mut analytics);
        }
    }
    if let Ok((mut health, mut armor)) = player.single_mut() {
        health.set_max(hero.stats.max_health);
        armor.0 = hero.stats.armor;
    }
    pending.0 -= 1;
    // A chest's offer is answered: the next offer deals as usual.
    if hero.chests > 0 {
        hero.chests -= 1;
        hero.chests_queued -= 1;
    }
    if pending.0 > 0 {
        offer.0 = draw_offer(&hero, &tuning, &mut rng);
    } else {
        offer.0.clear();
        phase.set(RunPhase::Fighting);
    }
}

/// Seconds after another pause screen closed before a tap off the card
/// resumes the run.
const CARD_SETTLES: f32 = 0.4;

/// Esc / P pause and resume a fight; Enter or a tap also resume, except
/// that while the pause screen's card shows ([`PauseCard`]) a tap on it and
/// Enter are its buttons' (Resume, Leave run). Losing window focus (another
/// tab, app or notification) pauses too, so the hero is never left to die
/// unattended. Boon choice is never paused. While the pause shows another
/// screen ([`PauseScreen`]: the settings, the large map), presses are that screen's, also
/// the one that closes it, whichever system hears it first; and for
/// [`CARD_SETTLES`] seconds after it a tap off the card is only the second of
/// a double tap on that screen's Back. Each asks with a [`Command`], which
/// `commands` carries out.
fn toggle_pause(
    time: Res<Time>,
    input: Res<MenuInput>,
    phase: Res<State<RunPhase>>,
    card: Res<PauseCard>,
    screen: Res<PauseScreen>,
    mut unsettled: Local<f32>,
    mut queue: ResMut<CommandQueue>,
) {
    let switched = screen.is_changed() && !screen.is_added();
    *unsettled = if switched { CARD_SETTLES } else { (*unsettled - time.delta_secs()).max(0.0) };
    let on_card = *screen == PauseScreen::Card && !screen.is_changed();
    let tap_resumes = *unsettled == 0.0 && input.tap.is_some_and(|tap| !card.covers(tap));
    let enter_resumes = input.confirm && !card.shown();
    let command = match phase.get() {
        RunPhase::Fighting if input.pause || input.unwatched => Command::Pause,
        RunPhase::Paused if on_card && (input.pause || enter_resumes || tap_resumes) => Command::Resume,
        _ => return,
    };
    if !queue.has_waiting(&command) {
        queue.push_back(command);
    }
}

/// The share more gold a run pays, in percent: the Forge's Greed and the
/// run's Ember Trial.
pub(crate) fn run_bonus_percent(profile: &Profile, hero: &HeroState, tuning: &Tuning) -> u64 {
    profile.forge.active().gold_percent(&tuning.forge) + tuning.director.trials.gold_percent_at(hero.trial)
}

/// Shows the outcome once the aftermath is over, after weighing the run
/// against the best one so far and paying its gold into the wallet. Counts
/// gameplay steps, like the rest of the run, so the final stats never depend
/// on the frame rate.
fn finish_run(
    time: Res<Time>,
    tuning: Res<Tuning>,
    seed: Res<RunSeed>,
    mut stats: ResMut<RunStats>,
    hero: Res<HeroState>,
    mut profile: ResMut<PlayerProfile>,
    mut new_best: ResMut<NewBest>,
    mut today: ResMut<Today>,
    mut aftermath: ResMut<Aftermath>,
    mut next: ResMut<NextState<GameState>>,
    mut phase: ResMut<NextState<RunPhase>>,
    mut analytics: ResMut<AnalyticsSink>,
) {
    if let Some((timer, outcome)) = aftermath.0.as_mut()
        && timer.tick(time.delta()).is_finished()
    {
        // Set from the gameplay step, so the steps after it freeze in the
        // same frame, whatever the frame rate.
        if *outcome == GameState::GameOver && may_offer_revive(&stats, &hero, &tuning, profile.gold) {
            stats.revive_offered = true;
            aftermath.0 = None;
            phase.set(RunPhase::Fallen);
            return;
        }
        let run = BestRun {
            dragons_slain: stats.dragons_slain,
            level: hero.progress.level(),
            kills: stats.kills,
            elapsed: stats.elapsed,
            // Weighed against its own realm's chain (Sazkara's is four long).
            chain: tuning.realms.spec(hero.realm).chain_length(),
        };
        new_best.0 = profile.record_run(run);
        profile.slain.merge(&stats.slain);
        if stats.elapsed >= tuning.bond.run_seconds {
            profile.bonds.entry(hero.dragon).or_default().runs += 1;
        }
        let RunGrudge { settled, killer, .. } = stats.grudge;
        let mut dice = GameRng::new(seed.current ^ GRUDGE_SALT);
        profile.grudge = Grudge::after(profile.grudge, settled, killer, &mut dice);
        let lasted = stats.elapsed >= tuning.director.shade.least_seconds;
        let fell = (*outcome == GameState::GameOver && lasted)
            .then(|| Shade::of(hero.weapon, &hero.stats, &tuning.boons));
        profile.shade = stats.shade.after(profile.shade, fell.flatten());
        let objectives_done = stats.objectives_done();
        let victory = *outcome == GameState::Victory;
        profile.record_realm_run(hero.realm, objectives_done, run.elapsed, victory);
        if victory {
            profile.record_trial(hero.realm, hero.trial);
        }
        let paid = stats.payout(victory, run_bonus_percent(&profile, &hero, &tuning));
        profile.earn(paid.total());
        let deeds = deeds(&stats, &hero, paid.total());
        today.run = profile.record_missions(&deeds);
        let forge = tuning.forge.points_of(&profile.forge.active().bought());
        let score = tuning.ranking.score(&deeds, tuning.ranking.light(forge, &hero.gear, &tuning));
        today.score = Some((score, profile.ranking.record(today.day, score)));
        analytics.record(GameEvent::RunEnd {
            outcome: if victory { RunOutcome::Victory } else { RunOutcome::Fallen },
            realm: hero.realm,
            seconds: run.elapsed,
            level: run.level,
            kills: run.kills,
            dragons_slain: run.dragons_slain,
            objectives_done,
            gold: paid.total(),
            used: stats.uses(),
        });
        next.set(*outcome);
        aftermath.0 = None;
    }
}

/// What the run did, for the daily missions; `gold` is what it paid.
fn deeds(stats: &RunStats, hero: &HeroState, gold: u64) -> Deeds {
    Deeds {
        hero: hero.hero,
        weapon: hero.weapon,
        dragon: hero.dragon,
        realm: hero.realm,
        trial: hero.trial,
        cleared: stats.cleared,
        seconds: stats.elapsed,
        level: hero.progress.level(),
        kills: stats.kills,
        bosses: stats.dragons_slain,
        slain: stats.slain.clone(),
        objectives: stats.objectives_done(),
        lairs: stats.hunt.fed,
        rides: stats.rides,
        wishes: stats.wishes.tied,
        dodges: stats.perfect_dodges,
        crashes: stats.crashes,
        duets: stats.duets,
        grudge_settled: stats.grudge.settled,
        shade_beaten: stats.shade.beaten,
        spent: stats.gold_spent,
        gold,
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;
    use emberbound_domain::bestiary::{BossKind, MonsterKind};
    use emberbound_domain::profile::Loadout;
    use emberbound_domain::progression::Progress;

    use super::*;

    /// Every event recorded, for checking what analytics would see.
    #[derive(Clone, Default)]
    struct Recorder(std::sync::Arc<std::sync::Mutex<Vec<GameEvent>>>);

    impl emberbound_domain::analytics::Analytics for Recorder {
        fn record(&mut self, event: &GameEvent) {
            self.0.lock().unwrap().push(event.clone());
        }
    }

    impl Recorder {
        fn events(&self) -> Vec<GameEvent> {
            self.0.lock().unwrap().clone()
        }
    }

    /// A run in progress, fighting, with a deterministic rng.
    fn app() -> App {
        app_recording(Recorder::default())
    }

    /// Like [`app`], with analytics going to `recorder` from the start.
    fn app_recording(recorder: Recorder) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, SessionPlugin, crate::commands::CommandsPlugin))
            .insert_resource(AnalyticsSink(Box::new(recorder)));
        // Exactly one gameplay step per update.
        let step = app.world().resource::<Time<Fixed>>().timestep();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(step));
        app.world_mut().write_message(ChangeScreen(GameState::InRun));
        app.update(); // Play asks for the run...
        app.update(); // ...which begins (and resets) here.
        assert_eq!(*app.world().resource::<State<RunPhase>>().get(), RunPhase::Fighting);
        app.insert_resource(GameRng::new(7));
        app
    }

    /// The run plays the weapon the profile has selected, once the roster
    /// lists it.
    #[test]
    fn a_boss_chest_deals_the_awake_evolution_first() {
        let tuning = Tuning::default();
        let mut hero = HeroState::default();
        let pattern = pattern(&hero, &tuning);
        let spec = tuning.boons.boons.iter().find(|spec| spec.evolves.is_some_and(|e| e.pattern == pattern));
        let spec = spec.expect("every pattern evolves");
        hero.stats.apply(spec.evolves.unwrap().needs, &tuning.boons);
        let mut rng = GameRng::new(5);

        let ordinary = draw_offer(&hero, &tuning, &mut rng);
        assert!(!ordinary.contains(&spec.boon), "a level up never deals an evolution");
        hero.chests = 1;
        let chest = draw_offer(&hero, &tuning, &mut rng);
        assert_eq!(chest.len(), BOONS_PER_OFFER);
        assert_eq!(chest[0], spec.boon);
        assert!(chest[1..].iter().all(|boon| tuning.boons.rarity(*boon) != Rarity::Common));
    }

    #[test]
    fn the_run_plays_the_selected_weapon() {
        use emberbound_domain::profile::HeroId;
        use emberbound_domain::roster::{WeaponId, WeaponSpec};

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, SessionPlugin, crate::commands::CommandsPlugin));
        let mut tuning = app.world_mut().resource_mut::<Tuning>();
        let longsword = tuning.roster.weapons[&WeaponId::Longsword];
        tuning.roster.weapons.insert(WeaponId::Spear, WeaponSpec { reach: 44.0, ..longsword });
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        let loadout = Loadout { weapon: WeaponId::Spear, ..profile.selected };
        profile.own_and_select(loadout, 0);
        app.world_mut().write_message(ChangeScreen(GameState::InRun));
        app.update();
        app.update();

        let hero = app.world().resource::<HeroState>();
        assert_eq!((hero.hero, hero.weapon), (HeroId::Warrior, WeaponId::Spear));
        let expected = app.world().resource::<Tuning>().hero_stats(HeroId::Warrior, WeaponId::Spear);
        assert_eq!(hero.stats, expected);
        assert_eq!(hero.stats.attack_reach, 44.0);
    }

    /// The active Forge build strengthens the hero from the start.
    #[test]
    fn the_forge_build_starts_the_run() {
        use emberbound_domain::forge::{ForgeBuild, ForgeBuilds, ForgeNode};

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, SessionPlugin, crate::commands::CommandsPlugin));
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        profile.forge =
            ForgeBuilds::with_active(ForgeBuild::of([ForgeNode::HearthVigor, ForgeNode::BladeEdge]));
        let selected = profile.selected;
        app.world_mut().write_message(ChangeScreen(GameState::InRun));
        app.update();
        app.update();

        let hero = app.world().resource::<HeroState>();
        let plain = app.world().resource::<Tuning>().hero_stats(selected.hero, selected.weapon);
        assert_eq!(hero.stats.max_health, plain.max_health + 6.0);
        assert!((hero.stats.attack.damage - plain.attack.damage * 1.03).abs() < 1e-3, "counted once");
    }

    /// A run uses up one of each potion in the belt as it starts, and they
    /// are at work from its first step; the belt stays set for the next.
    #[test]
    fn the_belt_is_used_up_as_the_run_starts() {
        use emberbound_domain::potions::{Belt, PotionId};

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, SessionPlugin, crate::commands::CommandsPlugin));
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        for potion in [PotionId::FuryFlask, PotionId::FuryFlask, PotionId::EmberShield] {
            profile.satchel.add(potion, 9);
        }
        profile.satchel.belt = Belt::of([PotionId::FuryFlask, PotionId::EmberShield]);
        app.world_mut().write_message(ChangeScreen(GameState::InRun));
        app.update();
        app.update();

        let satchel = &app.world().resource::<PlayerProfile>().satchel;
        assert_eq!((satchel.count(PotionId::FuryFlask), satchel.count(PotionId::EmberShield)), (1, 0));
        assert_eq!(satchel.run_belt(), Belt::of([PotionId::FuryFlask]), "the next run takes the next one");
        let effects = app.world().resource::<emberbound_core::PotionEffects>();
        assert!(effects.fury > 0.0);
        let most = app.world().resource::<HeroState>().stats.max_health;
        assert!(effects.shield > 0.0 && effects.shield < most);
    }

    /// The gear worn changes the hero's starting stats, and a reload of the
    /// tuning mid-run keeps it.
    #[test]
    fn worn_gear_starts_the_run_and_a_reload_keeps_it() {
        use emberbound_domain::gear::{Equipped, GearId, Slot};

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, SessionPlugin, crate::commands::CommandsPlugin));
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        profile.grant_gear(GearId::BoneCharm);
        assert!(profile.equip(Slot::Amulet, Some(GearId::BoneCharm)));
        let selected = profile.selected;
        app.world_mut().write_message(ChangeScreen(GameState::InRun));
        app.update();
        app.update();

        let plain = app.world().resource::<Tuning>().hero_stats(selected.hero, selected.weapon);
        let hero = app.world().resource::<HeroState>();
        assert_eq!(hero.gear, Equipped::of([GearId::BoneCharm]));
        assert_eq!(hero.stats.max_health, plain.max_health + 8.0);
        app.world_mut().write_message(TuningReloaded);
        app.update();
        assert_eq!(app.world().resource::<HeroState>().stats.max_health, plain.max_health + 8.0);
    }

    /// The bond's hearts strengthen the dragon's breath (#650), a reload keeps
    /// that.
    #[test]
    fn hearts_strengthen_the_breath() {
        let breath = |hearts: u32| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, StatesPlugin))
                .init_resource::<Assets<Image>>()
                .init_resource::<Assets<TextureAtlasLayout>>()
                .add_plugins((CorePlugin, SessionPlugin, crate::commands::CommandsPlugin));
            let bond = app.world().resource::<Tuning>().bond.with_hearts(hearts);
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            let dragon = profile.selected.dragon;
            profile.bonds.insert(dragon, bond);
            app.world_mut().write_message(ChangeScreen(GameState::InRun));
            app.update();
            app.update();
            let before = app.world().resource::<HeroState>().stats.companion_damage;
            app.world_mut().write_message(TuningReloaded);
            app.update();
            assert_eq!(app.world().resource::<HeroState>().stats.companion_damage, before);
            before
        };
        let times = Tuning::default().bond.breath_times(3);
        assert!(times > 1.0 && (breath(3) - breath(0) * times).abs() < 1e-4);
    }

    /// A finished run counts for the day's missions, whatever was played, and
    /// pays those it finishes.
    #[test]
    fn a_run_counts_for_the_days_missions_as_it_ends() {
        use emberbound_domain::daily::Tally;
        use emberbound_domain::missions::{Deed, Mission, Subject};

        let mut app = crate::headless_gameplay();
        let mission = |deed, goal| Mission { deed, about: Subject::Any, goal, done: 0, pay: 3 };
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        profile.daily.post(9, vec![mission(Deed::Slay, 40), mission(Deed::RunMinutes, 6_000)]);
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::StartRun { seed: Some(3) });
        for _ in 0..5 {
            app.update();
        }
        let mut stats = app.world_mut().resource_mut::<RunStats>();
        (stats.kills, stats.elapsed) = (50, 200.0);
        for _ in 0..300 {
            let mut queue = app.world_mut().resource_mut::<CommandQueue>();
            queue.extend([Command::Hurt { amount: 100_000.0 }, Command::GiveUp]);
            app.update();
            if *app.world().resource::<State<GameState>>().get() == GameState::GameOver {
                break;
            }
        }
        assert_eq!(app.world().resource::<Today>().run, Tally { done: 1, scales: 3 });
        let profile = app.world().resource::<PlayerProfile>();
        assert_eq!((profile.scales, profile.daily.done(), profile.daily.streak), (3, 1, 1));
        assert!((200..300).contains(&profile.daily.missions[1].done), "{:?}", profile.daily);
        // It is in the day's ranking too: as the best so far, whatever it was.
        let (score, best) = app.world().resource::<Today>().score.unwrap();
        assert!(best && score.kills >= 50 && score.points >= 50 && score.light > 0, "{score:?}");
        assert_eq!(profile.ranking.best_on(app.world().resource::<Today>().day), Some(score));
    }

    /// A hero the roster cannot play yet starts the run as the Warrior,
    /// and analytics report the hero actually played.
    #[test]
    fn an_unplayable_pick_plays_the_warrior() {
        use emberbound_domain::profile::HeroId;
        use emberbound_domain::roster::WeaponId;

        let recorder = Recorder::default();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, SessionPlugin, crate::commands::CommandsPlugin))
            .insert_resource(AnalyticsSink(Box::new(recorder.clone())));
        // Every hero ships: take one out of the roster.
        app.world_mut().resource_mut::<Tuning>().roster.heroes.remove(&HeroId::Wyrmcaller);
        app.world_mut().resource_mut::<PlayerProfile>().selected.hero = HeroId::Wyrmcaller;
        app.world_mut().write_message(ChangeScreen(GameState::InRun));
        app.update();
        app.update();

        let hero = app.world().resource::<HeroState>();
        assert_eq!((hero.hero, hero.weapon), (HeroId::Warrior, WeaponId::Longsword));
        assert_eq!(hero.stats, emberbound_domain::progression::HeroStats::default());
        let start = recorder.events().into_iter().find(|event| event.name() == "run_start");
        assert!(matches!(start, Some(GameEvent::RunStart { hero: HeroId::Warrior, .. })), "{start:?}");
    }

    /// A dragon the tuning does not list yet flies as Cinder, and analytics
    /// report the dragon actually played; a listed one plays as picked.
    #[test]
    fn an_unplayable_dragon_plays_cinder() {
        use emberbound_domain::profile::DragonId;

        let run_with = |dragon: DragonId, list: bool| {
            let recorder = Recorder::default();
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, StatesPlugin))
                .init_resource::<Assets<Image>>()
                .init_resource::<Assets<TextureAtlasLayout>>()
                .add_plugins((CorePlugin, SessionPlugin, crate::commands::CommandsPlugin))
                .insert_resource(AnalyticsSink(Box::new(recorder.clone())));
            // Every dragon is listed now: one dropped from the tuning stands
            // in for a dragon still to come.
            let mut tuning = app.world_mut().resource_mut::<Tuning>();
            if !list {
                tuning.companions.dragons.remove(&dragon);
            }
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            let loadout = Loadout { dragon, ..profile.selected };
            profile.own_and_select(loadout, 0);
            app.world_mut().write_message(ChangeScreen(GameState::InRun));
            app.update();
            app.update();
            let start = recorder.events().into_iter().find(|event| event.name() == "run_start");
            (app.world().resource::<HeroState>().dragon, start)
        };
        let (played, start) = run_with(DragonId::Aurelion, false);
        assert_eq!(played, DragonId::Cinder);
        assert!(matches!(start, Some(GameEvent::RunStart { dragon: DragonId::Cinder, .. })), "{start:?}");
        assert_eq!(run_with(DragonId::Rime, true).0, DragonId::Rime);
    }

    /// A run lays out its realm's ground; a realm the tuning does not list
    /// yet plays Emberwood's, and analytics report the realm actually played.
    #[test]
    fn a_run_lays_out_its_realms_ground() {
        use emberbound_domain::profile::RealmId;
        use emberbound_domain::realm::{RealmSpec, TerrainMix};

        let flooded = TerrainMix { water: 0.9, sand: 0.95, ..TerrainMix::default() };
        let run_in = |realm: RealmId, list: bool| {
            let recorder = Recorder::default();
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, StatesPlugin))
                .init_resource::<Assets<Image>>()
                .init_resource::<Assets<TextureAtlasLayout>>()
                .add_plugins((CorePlugin, SessionPlugin, crate::commands::CommandsPlugin))
                .insert_resource(AnalyticsSink(Box::new(recorder.clone())));
            let mut tuning = app.world_mut().resource_mut::<Tuning>();
            let listed = RealmSpec { terrain: flooded, ..tuning.realms.spec(RealmId::Emberwood).clone() };
            tuning.realms.realms.remove(&realm);
            if list {
                tuning.realms.realms.insert(realm, listed);
            }
            let needed = tuning.realms.objectives_to_unlock;
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            let loadout = Loadout { realm, ..profile.selected };
            profile.own_and_select(loadout, needed);
            app.world_mut().write_message(ChangeScreen(GameState::InRun));
            app.update();
            app.update();
            let start = recorder.events().into_iter().find(|event| event.name() == "run_start");
            let Terrain::Endless(world) = app.world().resource::<Terrain>() else { panic!("an endless run") };
            (*world.terrain(), start, app.world().resource::<HeroState>().realm)
        };
        let (ground, start, played) = run_in(RealmId::Frostfang, false);
        assert_eq!(ground, TerrainMix::default());
        assert!(matches!(start, Some(GameEvent::RunStart { realm: RealmId::Emberwood, .. })), "{start:?}");
        assert_eq!(played, RealmId::Emberwood, "the run counts as the realm played");
        let (ground, start, played) = run_in(RealmId::Frostfang, true);
        assert_eq!(ground, flooded);
        assert!(matches!(start, Some(GameEvent::RunStart { realm: RealmId::Frostfang, .. })), "{start:?}");
        assert_eq!(played, RealmId::Frostfang);
    }

    /// Picking Buzkar (#190) plays Buzkar with the shipped tuning: its own
    /// snowy ground, not the woods'.
    #[test]
    fn picking_buzkar_plays_on_its_own_ground() {
        use emberbound_domain::profile::RealmId;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, SessionPlugin, crate::commands::CommandsPlugin));
        let realms = app.world().resource::<Tuning>().realms.clone();
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        let loadout = Loadout { realm: RealmId::Frostfang, ..profile.selected };
        profile.own_and_select(loadout, realms.objectives_to_unlock);
        app.world_mut().write_message(ChangeScreen(GameState::InRun));
        app.update();
        app.update();
        assert_eq!(app.world().resource::<HeroState>().realm, RealmId::Frostfang);
        let Terrain::Endless(world) = app.world().resource::<Terrain>() else { panic!("an endless run") };
        assert_eq!(*world.terrain(), realms.spec(RealmId::Frostfang).terrain);
        assert_ne!(*world.terrain(), realms.spec(RealmId::Emberwood).terrain);
    }

    fn spawn_hero(app: &mut App) -> Entity {
        app.world_mut().spawn((Player, Health::full(100.0), Armor(0.0))).id()
    }

    fn phase(app: &App) -> RunPhase {
        *app.world().resource::<State<RunPhase>>().get()
    }

    fn set_phase(app: &mut App, phase: RunPhase) {
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(phase);
        app.update();
    }

    fn pending(app: &App) -> u32 {
        app.world().resource::<PendingBoons>().0
    }

    fn offer(app: &App) -> Vec<Boon> {
        app.world().resource::<BoonOffer>().0.clone()
    }

    /// Picks `boon`, first making sure the current offer holds it.
    fn choose(app: &mut App, boon: Boon) {
        let mut offer = app.world_mut().resource_mut::<BoonOffer>();
        if !offer.0.contains(&boon) {
            offer.0.push(boon);
        }
        app.world_mut().write_message(BoonChosen(boon));
    }

    fn outcome(app: &App) -> Option<GameState> {
        app.world().resource::<Aftermath>().0.as_ref().map(|(_, outcome)| *outcome)
    }

    fn drain<M: Message>(app: &mut App) -> Vec<M> {
        app.world_mut().resource_mut::<Messages<M>>().drain().collect()
    }

    fn die(app: &mut App, kind: ActorKind) {
        app.world_mut().write_message(ActorDied {
            entity: Entity::PLACEHOLDER,
            kind,
            position: Vec2::ZERO,
            raised: false,
        });
    }

    /// Embers that take a fresh hero up exactly `levels` levels.
    fn xp_for_levels(levels: u32) -> (u32, u32) {
        let mut progress = Progress::default();
        let mut xp = 0;
        for _ in 0..levels {
            let needed = progress.xp_to_next() - progress.xp();
            xp += needed;
            progress.add_xp(needed);
        }
        (xp, progress.level())
    }

    #[test]
    fn one_big_haul_grants_several_levels_and_a_single_level_up() {
        let mut app = app();
        let (xp, level) = xp_for_levels(3);
        app.world_mut().write_message(XpCollected { amount: xp });
        app.update();

        assert_eq!(pending(&app), 3);
        let leveled: Vec<u32> = drain::<LeveledUp>(&mut app).iter().map(|m| m.level).collect();
        assert_eq!(leveled, vec![level]);
        assert_eq!(offer(&app).len(), BOONS_PER_OFFER);
        app.update();
        assert_eq!(phase(&app), RunPhase::ChoosingBoon);
    }

    /// Past the early levels only each third stops the run, for a kut that
    /// counts for several; the others make the hero a little stronger (#554).
    #[test]
    fn a_later_level_gives_a_boost_or_a_kut_that_counts_for_several() {
        let mut app = app();
        let hero = spawn_hero(&mut app);
        let picks = app.world().resource::<Tuning>().progression.kut_picks;
        let (to_eighth, level) = xp_for_levels(7);
        assert_eq!(level, 8);
        app.world_mut().resource_mut::<HeroState>().progress.add_xp(to_eighth);
        let before = app.world().resource::<HeroState>().stats;
        app.world_mut().write_message(XpCollected { amount: xp_for_levels(9).0 - to_eighth });
        app.update();

        assert_eq!(pending(&app), 0, "levels 9 and 10 stop nothing");
        assert_eq!(drain::<LeveledUp>(&mut app).len(), 1);
        let stats = app.world().resource::<HeroState>().stats;
        assert!(stats.attack.damage > before.attack.damage);
        assert_eq!(stats.max_health, before.max_health + 2.0 * picks.boost.max_health);
        assert_eq!(app.world().get::<Health>(hero).unwrap().max(), stats.max_health);

        let to_twelfth = xp_for_levels(11).0 - xp_for_levels(9).0;
        app.world_mut().write_message(XpCollected { amount: to_twelfth });
        app.update();
        app.update();
        assert_eq!((pending(&app), phase(&app)), (1, RunPhase::ChoosingBoon));
        choose(&mut app, Boon::Scalemail);
        app.update();
        let stacks = app.world().resource::<HeroState>().stats.stacks(Boon::Scalemail);
        assert_eq!(u32::from(stacks), picks.doses);
    }

    /// Levels up in a frame of `steps` gameplay steps and reports what the
    /// run looks like afterwards.
    fn level_up_in_a_frame_of(steps: u32) -> (Vec<Boon>, f32, f32) {
        use emberbound_domain::ports::RandomSource;
        let mut app = app();
        app.world_mut().write_message(XpCollected { amount: xp_for_levels(1).0 });
        let step = app.world().resource::<Time<Fixed>>().timestep();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(step * steps));
        app.update();
        let elapsed = app.world().resource::<RunStats>().elapsed;
        let roll = app.world_mut().resource_mut::<GameRng>().next_f32();
        (offer(&app), elapsed, roll)
    }

    #[test]
    fn a_level_up_freezes_the_rest_of_the_frames_steps() {
        let one = level_up_in_a_frame_of(1);
        assert_eq!(one.0.len(), BOONS_PER_OFFER);
        assert_eq!(level_up_in_a_frame_of(3), one, "same offer, time and rng however many steps ran");
    }

    #[test]
    fn no_boon_screen_once_the_run_is_decided() {
        let mut app = app();
        die(&mut app, ActorKind::Hero);
        app.world_mut().write_message(XpCollected { amount: xp_for_levels(1).0 });
        app.update();
        app.update();

        assert_eq!(outcome(&app), Some(GameState::GameOver));
        assert_eq!(pending(&app), 1);
        assert!(offer(&app).is_empty());
        assert_eq!(phase(&app), RunPhase::Fighting);
    }

    #[test]
    fn the_boon_queue_drains_back_to_fighting_and_syncs_the_hero() {
        let mut app = app();
        let hero = spawn_hero(&mut app);
        app.world_mut().get_mut::<Health>(hero).unwrap().damage(40.0);
        app.world_mut().write_message(XpCollected { amount: xp_for_levels(2).0 });
        app.update();
        app.update();
        assert_eq!(phase(&app), RunPhase::ChoosingBoon);

        choose(&mut app, Boon::Scalemail);
        app.update();
        assert_eq!(pending(&app), 1);
        assert_eq!(offer(&app).len(), BOONS_PER_OFFER, "a fresh offer for the next level");
        assert_eq!(app.world().get::<Armor>(hero).unwrap().0, 2.0);
        assert_eq!(phase(&app), RunPhase::ChoosingBoon);

        choose(&mut app, Boon::WardensVigor);
        app.update();
        assert_eq!(pending(&app), 0);
        assert!(offer(&app).is_empty());
        let health = app.world().get::<Health>(hero).unwrap();
        assert_eq!((health.current(), health.max()), (85.0, 125.0));
        let stats = app.world().resource::<HeroState>().stats;
        assert_eq!((stats.stacks(Boon::Scalemail), stats.stacks(Boon::WardensVigor)), (1, 1));

        app.update();
        assert_eq!(phase(&app), RunPhase::Fighting);
        assert!(offer(&app).is_empty(), "no new offer once the queue is empty");
    }

    #[test]
    fn a_stray_boon_choice_is_ignored() {
        let mut app = app();
        let hero = spawn_hero(&mut app);
        set_phase(&mut app, RunPhase::ChoosingBoon);
        choose(&mut app, Boon::Scalemail);
        app.update();
        app.update();

        assert_eq!(app.world().resource::<HeroState>().stats.stacks(Boon::Scalemail), 0);
        assert_eq!(app.world().get::<Armor>(hero).unwrap().0, 0.0);
        assert_eq!(pending(&app), 0);
        assert_eq!(phase(&app), RunPhase::ChoosingBoon);
    }

    /// Two level-ups pending, on the boon screen; returns the first offer.
    fn choosing_with_two_pending(app: &mut App) -> Vec<Boon> {
        app.world_mut().write_message(XpCollected { amount: xp_for_levels(2).0 });
        app.update();
        app.update();
        assert_eq!((phase(app), pending(app)), (RunPhase::ChoosingBoon, 2));
        offer(app)
    }

    fn stacks(app: &App, boon: Boon) -> u8 {
        app.world().resource::<HeroState>().stats.stacks(boon)
    }

    #[test]
    fn picks_landing_in_one_frame_apply_only_once() {
        let mut app = app();
        let first = choosing_with_two_pending(&mut app);
        let (a, b) = (first[0], first[1]);
        // A key press and a click (or a tap) in the same frame.
        app.world_mut().write_message(BoonChosen(a));
        app.world_mut().write_message(BoonChosen(b));
        app.world_mut().write_message(BoonChosen(a));
        app.update();

        assert_eq!((stacks(&app, a), stacks(&app, b)), (1, 0), "only the first pick counts");
        assert_eq!(pending(&app), 1);
        assert_eq!(offer(&app).len(), BOONS_PER_OFFER, "a fresh offer for the next level");
        assert_eq!(phase(&app), RunPhase::ChoosingBoon);

        app.update();
        assert_eq!(pending(&app), 1, "the extra picks are not carried into the next frame");
        assert_eq!(phase(&app), RunPhase::ChoosingBoon);
    }

    #[test]
    fn a_boon_outside_the_offer_is_ignored() {
        let mut app = app();
        let first = choosing_with_two_pending(&mut app);
        let outsider =
            Boon::ALL.iter().copied().find(|boon| !first.contains(boon)).expect("more boons than one offer");
        app.world_mut().write_message(BoonChosen(outsider));
        app.update();

        assert_eq!(stacks(&app, outsider), 0);
        assert_eq!(pending(&app), 2, "nothing is consumed");
        assert_eq!(offer(&app), first, "the offer stands");
        assert_eq!(phase(&app), RunPhase::ChoosingBoon);
    }

    #[test]
    fn kills_are_counted_and_a_hero_who_cleared_the_realm_falls_a_winner() {
        let mut app = app();
        die(&mut app, ActorKind::Monster(MonsterKind::Slime));
        die(&mut app, ActorKind::Monster(MonsterKind::Slime));
        die(&mut app, ActorKind::Dragon(BossKind::MossWyrm));
        app.update();
        let stats = app.world().resource::<RunStats>().clone();
        assert_eq!((stats.kills, stats.dragons_slain), (2, 1));
        let slain: Vec<_> = stats.slain.iter().collect();
        assert_eq!(slain, [(Foe::Monster(MonsterKind::Slime), 2), (Foe::Boss(BossKind::MossWyrm), 1)]);
        assert_eq!(outcome(&app), None, "an earlier dragon does not end the run");

        // A monster a summoner raised is no kill.
        app.world_mut().write_message(ActorDied {
            entity: Entity::PLACEHOLDER,
            kind: ActorKind::Monster(MonsterKind::Leech),
            position: Vec2::ZERO,
            raised: true,
        });
        app.update();
        assert_eq!(app.world().resource::<RunStats>().kills, 2);

        // The last boss of the chain clears the realm but does not end the
        // run (#358); `monsters` marks the clear.
        die(&mut app, ActorKind::Dragon(BossKind::AshenTyrant));
        app.update();
        assert_eq!(outcome(&app), None, "the run goes on as an encore");
        app.world_mut().resource_mut::<RunStats>().cleared = true;
        die(&mut app, ActorKind::Hero);
        app.update();
        die(&mut app, ActorKind::Hero);
        app.update();
        assert_eq!(outcome(&app), Some(GameState::Victory), "the first outcome wins");
    }

    /// Leaving the encore keeps the win, as falling in it does.
    #[test]
    fn leaving_a_cleared_run_keeps_the_win() {
        for cleared in [true, false] {
            let mut app = app();
            app.world_mut().resource_mut::<RunStats>().cleared = cleared;
            set_phase(&mut app, RunPhase::Paused);
            app.world_mut().resource_mut::<CommandQueue>().push_back(Command::LeaveRun);
            for _ in 0..4 {
                app.update();
            }
            let end = if cleared { GameState::Victory } else { GameState::GameOver };
            assert_eq!(*app.world().resource::<State<GameState>>().get(), end);
            let realm = app.world().resource::<HeroState>().realm;
            let best = app.world().resource::<PlayerProfile>().realm(realm).best_time;
            assert_eq!(best.is_some(), cleared, "only a clear is noted");
        }

        // The hero fell first: a boss falling after them wins nothing.
        let mut app = app();
        die(&mut app, ActorKind::Hero);
        app.update();
        app.world_mut().resource_mut::<RunStats>().cleared = true;
        set_phase(&mut app, RunPhase::Paused);
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::LeaveRun);
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(*app.world().resource::<State<GameState>>().get(), GameState::GameOver);
    }

    #[test]
    fn the_heros_death_loses_the_run() {
        let mut app = app();
        die(&mut app, ActorKind::Hero);
        app.update();
        assert_eq!(outcome(&app), Some(GameState::GameOver));
    }

    #[test]
    fn a_new_run_starts_clean() {
        let mut app = app();
        app.world_mut().write_message(XpCollected { amount: xp_for_levels(2).0 });
        die(&mut app, ActorKind::Monster(MonsterKind::Slime));
        app.update();
        // Boon choice freezes the run, so decide it directly.
        app.world_mut().resource_mut::<Aftermath>().0 =
            Some((Timer::from_seconds(60.0, TimerMode::Once), GameState::GameOver));
        assert!(pending(&app) > 0 && !offer(&app).is_empty() && outcome(&app).is_some());

        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::MainMenu);
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();

        assert_eq!(pending(&app), 0);
        assert!(offer(&app).is_empty());
        assert_eq!(outcome(&app), None);
        let stats = app.world().resource::<RunStats>().clone();
        assert_eq!((stats.kills, stats.dragons_slain), (0, 0));
        assert_eq!(app.world().resource::<HeroState>().progress.level(), Progress::default().level());
        assert_eq!(phase(&app), RunPhase::Fighting);
    }

    fn restart(app: &mut App) {
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::MainMenu);
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
    }

    /// The terrain's seed and the next draw from the rng: enough to tell
    /// two runs apart.
    fn run_fingerprint(app: &mut App) -> (u64, u64) {
        let Terrain::Endless(world) = app.world().resource::<Terrain>() else { panic!("a run is endless") };
        let world_seed = world.seed();
        (world_seed, app.world_mut().resource_mut::<GameRng>().next_u64())
    }

    #[test]
    fn a_fixed_seed_replays_the_same_world() {
        let mut app = app();
        app.insert_resource(RunSeed::fixed(1234));
        restart(&mut app);
        assert_eq!(app.world().resource::<RunSeed>().current, 1234);
        let first = run_fingerprint(&mut app);
        restart(&mut app);
        assert_eq!(run_fingerprint(&mut app), first);
        assert_eq!(app.world().resource::<RunSeed>().current, 1234);
    }

    #[test]
    fn the_run_seed_names_the_runs_rng() {
        let mut app = app();
        restart(&mut app);
        let seed = app.world().resource::<RunSeed>().current;
        let fingerprint = run_fingerprint(&mut app);
        // Replaying that seed gives the same run.
        app.insert_resource(RunSeed::fixed(seed));
        restart(&mut app);
        assert_eq!(run_fingerprint(&mut app), fingerprint);
    }

    fn press(app: &mut App, edit: impl FnOnce(&mut MenuInput)) {
        edit(&mut app.world_mut().resource_mut::<MenuInput>());
        app.update();
        *app.world_mut().resource_mut::<MenuInput>() = MenuInput::default();
        app.update();
    }

    #[test]
    fn pause_toggles_and_freezes_the_run() {
        let mut app = app();
        press(&mut app, |intent| intent.pause = true);
        assert_eq!(phase(&app), RunPhase::Paused);

        let elapsed = app.world().resource::<RunStats>().elapsed;
        app.world_mut().write_message(XpCollected { amount: xp_for_levels(1).0 });
        app.update();
        app.update();
        assert_eq!(app.world().resource::<RunStats>().elapsed, elapsed, "the clock stops");
        assert_eq!(pending(&app), 0, "nothing is settled while paused");

        press(&mut app, |intent| intent.pause = true);
        assert_eq!(phase(&app), RunPhase::Fighting);
    }

    #[test]
    fn enter_or_a_tap_resumes() {
        let mut app = app();
        press(&mut app, |intent| intent.pause = true);
        press(&mut app, |intent| intent.confirm = true);
        assert_eq!(phase(&app), RunPhase::Fighting);

        press(&mut app, |intent| intent.pause = true);
        press(&mut app, |intent| intent.tap = Some(Vec2::new(10.0, 10.0)));
        assert_eq!(phase(&app), RunPhase::Fighting);
    }

    #[test]
    fn a_screen_over_the_pause_keeps_every_press_to_itself() {
        let mut app = app();
        press(&mut app, |intent| intent.pause = true);
        *app.world_mut().resource_mut::<PauseScreen>() = PauseScreen::Settings;
        press(&mut app, |intent| (intent.pause, intent.back) = (true, true));
        press(&mut app, |intent| intent.confirm = true);
        press(&mut app, |intent| intent.tap = Some(Vec2::new(10.0, 10.0)));
        assert_eq!(phase(&app), RunPhase::Paused, "none of them resumes");
        // The press that closes it, heard after the screen has gone.
        *app.world_mut().resource_mut::<PauseScreen>() = PauseScreen::Card;
        press(&mut app, |intent| (intent.pause, intent.back) = (true, true));
        assert_eq!(phase(&app), RunPhase::Paused, "back lands on the pause card");
        press(&mut app, |intent| intent.pause = true);
        assert_eq!(phase(&app), RunPhase::Fighting, "the next one resumes");
    }

    #[test]
    fn a_double_tap_on_the_settings_back_stays_on_the_pause_card() {
        let mut app = app();
        press(&mut app, |intent| intent.pause = true);
        *app.world_mut().resource_mut::<PauseScreen>() = PauseScreen::Settings;
        app.update();
        *app.world_mut().resource_mut::<PauseScreen>() = PauseScreen::Card;
        app.update();
        let corner = |intent: &mut MenuInput| intent.tap = Some(Vec2::new(10.0, 10.0));
        press(&mut app, corner);
        assert_eq!(phase(&app), RunPhase::Paused, "the second tap was still Back's");
        app.insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(200)));
        for _ in 0..3 {
            app.update();
        }
        press(&mut app, corner);
        assert_eq!(phase(&app), RunPhase::Fighting, "a moment later a tap off the card resumes");
    }

    #[test]
    fn losing_focus_pauses_but_regaining_it_does_not_resume() {
        let mut app = app();
        press(&mut app, |input| input.unwatched = true);
        assert_eq!(phase(&app), RunPhase::Paused);

        app.update();
        app.update();
        assert_eq!(phase(&app), RunPhase::Paused, "the player resumes when ready");
    }

    #[test]
    fn a_boon_choice_cannot_be_paused() {
        let mut app = app();
        set_phase(&mut app, RunPhase::ChoosingBoon);
        press(&mut app, |intent| intent.pause = true);
        press(&mut app, |input| input.unwatched = true);
        assert_eq!(phase(&app), RunPhase::ChoosingBoon);
    }

    #[test]
    fn a_decided_run_waits_while_paused() {
        let mut app = app();
        die(&mut app, ActorKind::Hero);
        app.update();
        press(&mut app, |intent| intent.pause = true);
        app.world_mut()
            .resource_mut::<Aftermath>()
            .0
            .as_mut()
            .unwrap()
            .0
            .set_elapsed(std::time::Duration::from_secs_f32(AFTERMATH_SECONDS));
        app.update();
        app.update();
        assert_eq!(*app.world().resource::<State<GameState>>().get(), GameState::InRun);
        assert_eq!(phase(&app), RunPhase::Paused);
    }

    /// Plays out a run lost at once, in frames of `steps` gameplay steps,
    /// until the outcome screen shows, and returns the recorded run.
    fn lose_in_frames_of(steps: u32) -> BestRun {
        let mut app = app();
        die(&mut app, ActorKind::Hero);
        let step = app.world().resource::<Time<Fixed>>().timestep();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(step * steps));
        for _ in 0..1000 {
            app.update();
            if *app.world().resource::<State<GameState>>().get() == GameState::GameOver {
                return best(&app).expect("the run was recorded");
            }
        }
        panic!("the run never ended");
    }

    #[test]
    fn the_aftermath_lasts_the_same_number_of_steps_at_any_frame_rate() {
        let one = lose_in_frames_of(1);
        assert!(one.elapsed >= AFTERMATH_SECONDS, "{one:?}");
        assert_eq!(lose_in_frames_of(4), one);
        assert_eq!(lose_in_frames_of(7), one);
    }

    /// Lets the decided run's aftermath run out, so the outcome screen follows.
    fn end_aftermath(app: &mut App) {
        let mut aftermath = app.world_mut().resource_mut::<Aftermath>();
        let (timer, _) = aftermath.0.as_mut().expect("the run is decided");
        timer.set_elapsed(std::time::Duration::from_secs_f32(AFTERMATH_SECONDS));
        app.update();
    }

    /// A hero who falls with the revive's price in the wallet waits on the
    /// death screen's offer once the fall has played out: the run is not
    /// over, nothing is paid yet, and the step that ended the fall froze the
    /// rest of the frame (#64).
    #[test]
    fn a_fall_with_the_price_waits_on_the_offer() {
        let mut app = app();
        app.world_mut().resource_mut::<PlayerProfile>().gold = 150;
        die(&mut app, ActorKind::Hero);
        app.update();
        end_aftermath(&mut app);
        assert!(
            matches!(*app.world().resource::<NextState<RunPhase>>(), NextState::Pending(RunPhase::Fallen)),
            "asked for in the step itself"
        );
        app.update();
        assert_eq!(phase(&app), RunPhase::Fallen);
        assert_eq!(*app.world().resource::<State<GameState>>().get(), GameState::InRun);
        assert_eq!(outcome(&app), None);
        assert!(app.world().resource::<RunStats>().revive_offered);
        assert_eq!(best(&app), None, "the run is not recorded yet");
        assert_eq!(app.world().resource::<PlayerProfile>().gold, 150, "nothing paid, nothing spent");
    }

    /// No offer when the realm's last dragon died too, in the same step or
    /// during the fall: a revived run would have nothing left to win.
    #[test]
    fn a_fall_after_the_last_dragon_ends_the_run() {
        let mut app = app();
        app.world_mut().resource_mut::<PlayerProfile>().gold = 10_000;
        let hero = *app.world().resource::<HeroState>();
        let chain = app.world().resource::<Tuning>().realms.spec(hero.realm).chain_length();
        assert!(chain > 0, "the realm has dragons to slay");
        app.world_mut().resource_mut::<RunStats>().dragons_slain = chain;
        die(&mut app, ActorKind::Hero);
        app.update();
        end_aftermath(&mut app);
        app.update();
        assert_eq!(*app.world().resource::<State<GameState>>().get(), GameState::GameOver);
    }

    fn best(app: &App) -> Option<BestRun> {
        app.world().resource::<PlayerProfile>().best_run
    }

    fn new_best(app: &App) -> bool {
        app.world().resource::<NewBest>().0
    }

    #[test]
    fn the_first_run_ever_is_a_new_best() {
        let mut app = app();
        die(&mut app, ActorKind::Monster(MonsterKind::Slime));
        die(&mut app, ActorKind::Hero);
        app.update();
        assert!(best(&app).is_none(), "nothing is recorded before the run ends");
        end_aftermath(&mut app);

        assert!(new_best(&app));
        let best = best(&app).expect("the run was recorded");
        assert_eq!((best.dragons_slain, best.level, best.kills), (0, 1, 1));
        assert!(best.elapsed > 0.0);
        let stats = app.world().resource::<PlayerProfile>().stats;
        assert_eq!((stats.runs, stats.kills), (1, 1), "the run counts towards the lifetime stats");
        let slain: u64 = app.world().resource::<PlayerProfile>().slain.iter().map(|(_, count)| count).sum();
        assert_eq!(slain, 1, "and so does each foe");
    }

    #[test]
    fn a_worse_run_keeps_the_old_record() {
        let mut app = app();
        let old =
            BestRun { dragons_slain: 2, level: 12, kills: 300, elapsed: 600.0, chain: BestRun::USUAL_CHAIN };
        app.world_mut().resource_mut::<PlayerProfile>().best_run = Some(old);
        die(&mut app, ActorKind::Hero);
        app.update();
        end_aftermath(&mut app);
        assert_eq!(best(&app), Some(old));
        assert!(!new_best(&app));
    }

    #[test]
    fn a_better_run_breaks_the_record() {
        let mut app = app();
        let old =
            BestRun { dragons_slain: 0, level: 3, kills: 10, elapsed: 60.0, chain: BestRun::USUAL_CHAIN };
        app.world_mut().resource_mut::<PlayerProfile>().best_run = Some(old);
        die(&mut app, ActorKind::Dragon(BossKind::MossWyrm));
        die(&mut app, ActorKind::Hero);
        app.update();
        end_aftermath(&mut app);
        assert!(new_best(&app));
        assert_eq!(best(&app).map(|best| best.dragons_slain), Some(1));
    }

    #[test]
    fn analytics_sees_the_session_the_run_its_boons_and_its_end() {
        let recorder = Recorder::default();
        let mut app = app_recording(recorder.clone());
        spawn_hero(&mut app);
        let loadout = app.world().resource::<PlayerProfile>().selected;
        app.world_mut().write_message(XpCollected { amount: xp_for_levels(1).0 });
        app.update();
        app.update();
        choose(&mut app, Boon::Scalemail);
        app.update();
        die(&mut app, ActorKind::Monster(MonsterKind::Slime));
        die(&mut app, ActorKind::Hero);
        app.update();
        end_aftermath(&mut app);

        let events = recorder.events();
        let names: Vec<&str> = events.iter().map(GameEvent::name).collect();
        assert_eq!(names, ["session_start", "run_start", "boon_picked", "run_end"]);
        assert_eq!(
            events[1],
            GameEvent::RunStart { hero: loadout.hero, dragon: loadout.dragon, realm: loadout.realm }
        );
        assert_eq!(events[2], GameEvent::BoonPicked { boon: Boon::Scalemail, level: 2 });
        let GameEvent::RunEnd {
            outcome,
            realm,
            level,
            kills,
            dragons_slain,
            seconds,
            objectives_done,
            gold,
            ..
        } = events[3]
        else {
            panic!("the run ends last")
        };
        assert_eq!((outcome, level, kills, dragons_slain, objectives_done), (RunOutcome::Fallen, 2, 1, 0, 0));
        assert_eq!(realm, loadout.realm);
        assert_eq!(gold, app.world().resource::<PlayerProfile>().stats.gold_earned, "the run's pay");
        assert!(seconds > 0.0);
    }

    #[test]
    fn a_finished_run_counts_its_objectives_in_its_realm() {
        use emberbound_domain::objective::{Objective, ObjectiveState};
        use emberbound_domain::profile::{RealmId, RealmProgress};

        let recorder = Recorder::default();
        let mut app = app_recording(recorder.clone());
        let hunt = ObjectiveState::new(Objective::Hunter { kind: MonsterKind::Slime, count: 3 });
        app.world_mut().resource_mut::<RunStats>().objectives.0 = vec![
            ObjectiveState { progress: 3, ..hunt },
            ObjectiveState::new(Objective::Relic { at: (9, 9) }),
            hunt,
        ];
        die(&mut app, ActorKind::Hero);
        app.update();
        end_aftermath(&mut app);

        let progress = app.world().resource::<PlayerProfile>().realm(RealmId::Emberwood);
        assert_eq!(
            progress,
            RealmProgress { objectives_done: 1, best_time: None, trials: 0 },
            "a fall sets no best time"
        );
        let end = recorder.events().into_iter().find(|event| event.name() == "run_end");
        assert!(matches!(end, Some(GameEvent::RunEnd { objectives_done: 1, .. })), "{end:?}");
    }

    #[test]
    fn a_finished_run_pays_its_gold_into_the_wallet() {
        use emberbound_domain::economy::{GOLD_PER_KILL, GOLD_PER_OBJECTIVE};
        use emberbound_domain::objective::{Objective, ObjectiveState};

        let mut app = app_recording(Recorder::default());
        app.world_mut().resource_mut::<PlayerProfile>().gold = 7;
        let hunt = ObjectiveState::new(Objective::Hunter { kind: MonsterKind::Slime, count: 3 });
        app.world_mut().resource_mut::<RunStats>().objectives.0 =
            vec![ObjectiveState { progress: 3, ..hunt }];
        spawn_hero(&mut app);
        die(&mut app, ActorKind::Monster(MonsterKind::Slime));
        die(&mut app, ActorKind::Hero);
        app.update();
        assert_eq!(app.world().resource::<PlayerProfile>().gold, 7, "nothing is paid before the end");
        end_aftermath(&mut app);

        let paid = emberbound_domain::economy::payout(&emberbound_domain::economy::RunTally {
            kills: 1,
            seconds: app.world().resource::<RunStats>().elapsed,
            dragons_slain: 0,
            objectives_done: 1,
            ..Default::default()
        });
        assert_eq!((paid.kills, paid.objectives, paid.clear_bonus), (GOLD_PER_KILL, GOLD_PER_OBJECTIVE, 0));
        let profile = app.world().resource::<PlayerProfile>();
        assert_eq!((profile.gold, profile.stats.gold_earned), (7 + paid.total(), paid.total()));
    }

    /// Gold spent at the goblin merchant (#558) comes off the run's pay,
    /// once, and never out of the wallet.
    #[test]
    fn gold_spent_in_the_run_is_not_paid_out() {
        let mut app = app_recording(Recorder::default());
        app.world_mut().resource_mut::<PlayerProfile>().gold = 7;
        app.world_mut().resource_mut::<RunStats>().kills = 50;
        assert!(app.world_mut().resource_mut::<RunStats>().spend(45));
        spawn_hero(&mut app);
        die(&mut app, ActorKind::Hero);
        app.update();
        assert_eq!(app.world().resource::<PlayerProfile>().gold, 7);
        end_aftermath(&mut app);
        let profile = app.world().resource::<PlayerProfile>();
        assert_eq!((profile.gold, profile.stats.gold_earned), (7 + 5, 5));
    }
}
