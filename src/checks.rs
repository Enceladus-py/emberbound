//! Checks on how the gameplay step is put together, and that a run plays
//! out the same from the same seed and inputs, and that the gameplay crates
//! keep their tuning numbers in data (`tuning`), and that every weapon hurts
//! every enemy (`unhurt`).

#[cfg(test)]
mod tuning;

#[cfg(test)]
mod unhurt;

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};
    use bevy::prelude::*;

    /// Two systems that touch the same data with no order between them run
    /// in either order on a multi-threaded executor, so a run would not play
    /// out the same twice. Order them (see `emberbound_core::Owner`).
    #[test]
    fn no_two_gameplay_systems_race_for_the_same_data() {
        let mut app = crate::headless_gameplay();
        let world = app.world_mut();
        let mut schedule = world.resource_mut::<Schedules>().remove(FixedUpdate).expect("gameplay step");
        schedule
            .set_build_settings(ScheduleBuildSettings { ambiguity_detection: LogLevel::Error, ..default() });
        if let Err(error) = schedule.initialize(world) {
            panic!("{}", error.to_string(schedule.graph(), world));
        }
    }

    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::{
        CommandQueue, GameRng, GameState, Health, HeroState, Interpolated, Monster, Player, RunPhase,
        RunSeed, RunStats,
    };
    use emberbound_domain::command::{Command, Intent};

    /// A minute of play: walking a square, swinging all the while, dashing
    /// at every corner. Every boon offer takes its first card.
    fn script(seed: u64) -> Vec<Command> {
        let mut commands = vec![Command::StartRun { seed: Some(seed) }];
        let sides = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
        for side in sides.iter().cycle().take(20) {
            let walk = Intent { movement: *side, attack: true, ..default() };
            commands.push(Command::Intent(Intent { dash: true, ..walk }));
            commands.push(Command::Hold { intent: walk, ticks: 179 });
        }
        // Stop at exactly this tick, however many steps the frame has left.
        commands.push(Command::Pause);
        // Picks wait at the back and land whenever an offer comes.
        commands.extend((0..40).map(|_| Command::ChooseBoon { index: 0 }));
        commands
    }

    /// Plays `script(seed)` headless in frames of `steps_per_frame`
    /// gameplay steps, then describes everything the run decided.
    fn play(seed: u64, steps_per_frame: f64) -> String {
        play_commands(script(seed), steps_per_frame)
    }

    /// A hero with the gold for the death screen's revive falls mid-fight,
    /// then answers the offer with `answer` and fights on.
    fn fall_and_answer(seed: u64, answer: Command) -> Vec<Command> {
        let walk = Intent { movement: (1.0, 0.0), attack: true, ..default() };
        let mut commands = vec![
            Command::StartRun { seed: Some(seed) },
            Command::GrantGold { amount: 150 },
            Command::Hold { intent: walk, ticks: 300 },
            Command::Hurt { amount: 9999.0 },
            Command::Hold { intent: walk, ticks: 600 },
            Command::Pause,
            // Acts whenever the offer comes, like the picks after it.
            answer,
        ];
        commands.extend((0..40).map(|_| Command::ChooseBoon { index: 0 }));
        commands
    }

    /// Plays `commands` headless in frames of `steps_per_frame` gameplay
    /// steps, until they pause the run or it ends, then describes
    /// everything the run decided.
    fn play_commands(commands: Vec<Command>, steps_per_frame: f64) -> String {
        let mut app = crate::headless_gameplay();
        let step = app.world().resource::<Time<Fixed>>().timestep();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(step.mul_f64(steps_per_frame)));
        app.world_mut().resource_mut::<CommandQueue>().extend(commands);
        let mut frames = 0;
        let mut started = false;
        // Until the script pauses the run, or the run is over.
        while frames < 20_000 {
            app.update();
            frames += 1;
            let in_run = *app.world().resource::<State<GameState>>().get() == GameState::InRun;
            started |= in_run;
            let paused =
                app.world().get_resource::<State<RunPhase>>().map(|p| *p.get()) == Some(RunPhase::Paused);
            if started && (!in_run || paused) {
                break;
            }
        }
        assert!(frames < 20_000, "the script never finished");
        fingerprint(&mut app)
    }

    /// Gameplay positions (not the blends drawn between steps), health, progress, run stats, every monster and the next
    /// roll of the run's rng: two runs that agree here played out the same.
    fn fingerprint(app: &mut App) -> String {
        let world = app.world_mut();
        let state = *world.resource::<State<GameState>>().get();
        let phase = world.get_resource::<State<RunPhase>>().map(|phase| *phase.get());
        let seed = world.resource::<RunSeed>().current;
        let hero = *world.resource::<HeroState>();
        let stats = world.resource::<RunStats>().clone();
        let player = world
            .query_filtered::<(&Interpolated, &Health), With<Player>>()
            .iter(world)
            .map(|(at, h)| format!("{:?} {}/{}", at.position(), h.current(), h.max()))
            .collect::<Vec<_>>();
        let mut monsters = world
            .query::<(&Monster, &Interpolated, &Health)>()
            .iter(world)
            .map(|(m, at, h)| format!("{:?} {:?} {}", m.kind, at.position(), h.current()))
            .collect::<Vec<_>>();
        monsters.sort();
        let roll = world.resource_mut::<GameRng>().next_u64();
        format!(
            "{state:?} {phase:?} seed {seed}\nlevel {} xp {} {:?}\n{stats:?}\nhero {player:?}\n{} monsters {monsters:?}\nroll {roll}",
            hero.progress.level(),
            hero.progress.xp(),
            hero.stats,
            monsters.len(),
        )
    }

    #[test]
    fn the_same_seed_and_inputs_play_out_the_same_at_any_frame_rate() {
        let first = play(42, 1.0);
        assert!(first.contains("seed 42"), "{first}");
        assert!(!first.contains(" 0 monsters"), "the run should have met monsters: {first}");
        assert_eq!(play(42, 1.0), first, "the same run twice");
        // A 30 Hz screen and an uneven one see the same run as a 60 Hz one.
        assert_eq!(play(42, 2.0), first, "two steps per frame");
        assert_eq!(play(42, 0.7), first, "an uneven frame rate");
        assert_ne!(play(43, 1.0), first, "another seed, another run");
    }

    /// The death screen's offer freezes the run in the step that ends the
    /// fall, so a revive, or giving up, plays out the same at any frame
    /// rate too (#64).
    #[test]
    fn a_revive_and_a_give_up_play_out_the_same_at_any_frame_rate() {
        for answer in [Command::Revive, Command::GiveUp] {
            let first = play_commands(fall_and_answer(42, answer), 1.0);
            for steps_per_frame in [2.0, 3.0, 0.7] {
                let other = play_commands(fall_and_answer(42, answer), steps_per_frame);
                assert_eq!(other, first, "{answer:?} at {steps_per_frame} steps per frame");
            }
            assert!(first.contains("revive_offered: true"), "the offer came: {first}");
            match answer {
                Command::Revive => assert!(first.contains("Paused"), "the revived run fights on: {first}"),
                _ => assert!(first.contains("GameOver"), "giving up ends the run: {first}"),
            }
        }
    }

    /// The Katana's cut carries the Duelist along it, as far as its reach,
    /// even when the game pauses right after the blow (a pause, or a boon
    /// pick, stops the steps that would have read a message).
    #[test]
    fn a_katana_cut_carries_the_duelist_even_through_a_pause() {
        use emberbound_domain::profile::{DragonId, HeroId, RealmId};
        use emberbound_domain::roster::{Roster, WeaponId};

        let roster = Roster::shipped();
        let reach = roster.weapons[&WeaponId::Katana].reach;
        // The lunge covers whole steps of dash speed, paced to the view
        // (#396), so it falls short of the reach by less than one.
        let stretch = emberbound_core::ViewAngle::get().stretch(Vec2::X);
        let dash_step =
            roster.heroes[&HeroId::Duelist].move_speed * roster.movement.dash_speed_factor * stretch / 60.0;
        for pause in [false, true] {
            let mut app = crate::headless_gameplay();
            let mut commands = vec![
                Command::SetLoadout {
                    hero: HeroId::Duelist,
                    weapon: Some(WeaponId::Katana),
                    dragon: DragonId::Cinder,
                    realm: RealmId::Emberwood,
                },
                Command::StartRun { seed: Some(3) },
                Command::Wait { ticks: 2 },
            ];
            commands.push(Command::Intent(Intent { attack: true, aim: Some((1.0, 0.0)), ..default() }));
            if pause {
                commands.extend([Command::Pause, Command::Resume]);
            }
            commands.push(Command::Wait { ticks: 30 });
            app.world_mut().resource_mut::<CommandQueue>().extend(commands);
            let hero_x = |app: &mut App| {
                let mut query = app.world_mut().query_filtered::<&Interpolated, With<Player>>();
                query.single(app.world()).map(|at| at.position().x).ok()
            };
            let mut start = None;
            // Each update is one step; the pause and the resume take a frame each.
            for _ in 0..60 {
                app.update();
                if start.is_none() && app.world().resource::<RunStats>().elapsed > 0.0 {
                    start = hero_x(&mut app);
                }
            }
            let moved = hero_x(&mut app).unwrap() - start.unwrap();
            assert!(
                moved <= reach + 0.5 && moved >= reach - dash_step - 0.5,
                "pause {pause}: moved {moved} for a reach of {reach} (steps of {dash_step})"
            );
        }
    }

    /// Regression: a Katana cut aimed at an elder dragon never ends inside
    /// it (where its touch lands the moment the lunge's cover runs out). Cuts
    /// that start with the dragon already on her (it charged into her), or while
    /// a blow still throws her back, are not the cut's doing and are left out.
    /// A driver chases the first dragon of seeds 1-30 to cutting range and
    /// cuts, with kuts that take the reach past what a lunge covers (seeds 8
    /// and 23); every lunge must finish clear of the dragon's body.
    #[test]
    fn a_katana_cut_never_ends_inside_a_dragon() {
        use emberbound_core::{Body, Dragon, Knockback, Lunging};
        use emberbound_domain::profile::{DragonId, HeroId, RealmId};
        use emberbound_domain::roster::WeaponId;

        let mut lunges = 0;
        for seed in 1..=30u64 {
            let mut app = crate::headless_gameplay();
            let mut tuning = app.world_mut().resource_mut::<emberbound_core::Tuning>();
            tuning.rush_bosses();
            // Nothing about that shoves the hero into the dragon mid-cut, as
            // a boar would.
            tuning.only_foes(&[emberbound_domain::bestiary::MonsterKind::Slime]);
            let mut commands = vec![
                Command::SetLoadout {
                    hero: HeroId::Duelist,
                    weapon: Some(WeaponId::Katana),
                    dragon: DragonId::Cinder,
                    realm: RealmId::Emberwood,
                },
                Command::StartRun { seed: Some(seed) },
                Command::GrantEmbers { amount: 3000 },
            ];
            // Kills lure the first dragon out.
            for _ in 0..4 {
                commands.extend([
                    Command::SpawnHorde { count: 20 },
                    Command::Wait { ticks: 2 },
                    Command::SmiteMonsters,
                    Command::Wait { ticks: 28 },
                ]);
            }
            commands.extend((0..30).map(|_| Command::ChooseBoon { index: 0 }));
            app.world_mut().resource_mut::<CommandQueue>().extend(commands);
            let mut was_lunging = false;
            // How far clear of the dragon the hero stood as the lunge began,
            // and where the dragon was: one that walks into the end of a cut
            // did so itself.
            let mut start_gap = 0.0;
            let mut stood = Vec2::ZERO;
            let mut fought = 0;
            for _ in 0..2_000 {
                app.update();
                let hero = {
                    let mut query = app
                        .world_mut()
                        .query_filtered::<(&Transform, &Body, Has<Lunging>, &Health, &Knockback), With<Player>>();
                    query.single(app.world()).ok().map(|(t, b, l, h, k)| {
                        (t.translation.truncate(), b.radius, l, h.is_dead(), k.0 != Vec2::ZERO)
                    })
                };
                let dragon = {
                    // Blows do not throw it along the cut (Ram's Horn, three
                    // at a time, would).
                    let world = app.world_mut();
                    let mut query =
                        world.query_filtered::<(&Transform, &Body, &mut Knockback), With<Dragon>>();
                    query.iter_mut(world).next().map(|(t, b, mut thrown)| {
                        thrown.0 = Vec2::ZERO;
                        (t.translation.truncate(), b.radius)
                    })
                };
                let (Some((at, radius, lunging, dead, thrown)), Some((centre, dragon_radius))) =
                    (hero, dragon)
                else {
                    if fought > 0 {
                        break;
                    }
                    continue;
                };
                if dead {
                    break;
                }
                fought += 1;
                let gap = at.distance(centre) - radius - dragon_radius;
                if lunging && !was_lunging {
                    start_gap = if thrown { -1.0 } else { gap };
                    stood = centre;
                }
                if was_lunging && !lunging && start_gap >= 0.0 {
                    lunges += 1;
                    let clear = gap.max(at.distance(stood) - radius - dragon_radius);
                    assert!(clear >= 0.0, "seed {seed}: a cut ended {:.1} inside the dragon", -clear);
                }
                was_lunging = lunging;
                // Close to cutting range, then stand and cut at it.
                let toward = (centre - at).normalize_or(Vec2::X);
                let walk = if at.distance(centre) > dragon_radius + 30.0 {
                    (toward.x, toward.y)
                } else {
                    (0.0, 0.0)
                };
                let intent =
                    Intent { movement: walk, attack: true, dash: false, aim: Some((toward.x, toward.y)) };
                app.world_mut().resource_mut::<CommandQueue>().set_live(intent);
            }
        }
        assert!(lunges >= 5, "the driver should get some cuts in: {lunges}");
    }

    /// Ten minutes of game time with no window, renderer, audio, assets or
    /// input devices: walking, swinging, dashing, picking boons, and a new
    /// run whenever one ends. A gameplay system that comes to need a
    /// presentation resource (`Res<Assets<Image>>`, a window, ...) panics here.
    #[test]
    fn ten_minutes_of_play_need_no_window_renderer_or_audio() {
        const GOAL: f32 = 600.0;
        let mut app = crate::headless_app(7);
        assert!(!app.world().contains_resource::<Assets<Image>>(), "no image assets headless");
        let started = std::time::Instant::now();
        let sides = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
        // Game time and kills of the runs that are over.
        let (mut played, mut kills, mut runs) = (0.0, 0, 1);
        let mut corner = 0;
        let mut was_in_run = true;
        for frame in 0.. {
            let state = *app.world().resource::<State<GameState>>().get();
            let phase = app.world().get_resource::<State<RunPhase>>().map(|phase| *phase.get());
            let stats = app.world().resource::<RunStats>().clone();
            let in_run = state == GameState::InRun;
            if in_run && played + stats.elapsed >= GOAL {
                played += stats.elapsed;
                kills += stats.kills;
                break;
            }
            assert!(frame < 200_000, "stuck after {played:.0} s: {state:?} {phase:?} {stats:?}");
            let mut queue = app.world_mut().resource_mut::<CommandQueue>();
            if was_in_run && !in_run {
                // The run just ended: count it and start the next.
                played += stats.elapsed;
                kills += stats.kills;
                runs += 1;
                queue.push_back(Command::StartRun { seed: Some(7 + runs) });
            }
            was_in_run = in_run;
            // Earlier runs' gold can buy a revive: take the fall instead.
            if phase == Some(RunPhase::Fallen) && !queue.has_waiting(&Command::GiveUp) {
                queue.push_back(Command::GiveUp);
            }
            // Every offer gets a pick, however many level-ups a walk brings.
            if phase == Some(RunPhase::ChoosingBoon) && !queue.has_waiting(&Command::ChooseBoon { index: 0 })
            {
                queue.push_back(Command::ChooseBoon { index: corner % 3 });
            }
            if in_run && !queue.iter().any(|command| matches!(command, Command::Hold { .. })) {
                // Five seconds along one side of a square, swinging and
                // dashing, healed now and then so runs last a while.
                let walk = Intent { movement: sides[corner % 4], attack: true, dash: true, ..default() };
                corner += 1;
                queue.push_back(Command::Heal);
                queue.push_back(Command::Hold { intent: walk, ticks: 300 });
            }
            app.update();
        }
        println!(
            "{played:.0} s of game time over {runs} run(s), {kills} kills, simulated in {:.1} s",
            started.elapsed().as_secs_f32()
        );
        assert!(kills > 0, "the hero fought");
    }

    /// The chest (#200, #201): finishing all three of a run's objectives is
    /// worth one boon pick on top of the level-ups, once. Each seed draws
    /// from the kinds a driver can finish (not the crits, nor the races
    /// against the clock, nor the unhurt streak: a hero who stands still
    /// for minutes is shot at sooner or later; `objective_untouched.ron`
    /// covers it), and the driver finishes the draw: it steps onto each
    /// place (relic, shrine, beacons, the ember and home), smites hordes for
    /// the hunts and frenzies, hands over embers, then smites the field
    /// until the elite (at 30 s) falls. Every offer gets a pick; at the end
    /// every level-up (the bursts of embers for each objective included)
    /// and the chest have each given one boon.
    #[test]
    fn finishing_every_objective_opens_the_chest_once() {
        use emberbound_core::Tuning;
        use emberbound_domain::objective::{Objective, ObjectiveKind};

        let driven = [
            ObjectiveKind::Relic,
            ObjectiveKind::Elite,
            ObjectiveKind::Hunter,
            ObjectiveKind::Shrine,
            ObjectiveKind::Beacons,
            ObjectiveKind::Homecoming,
            ObjectiveKind::Frenzy,
            ObjectiveKind::Embers,
        ];
        for seed in 1..=10u64 {
            let mut app = crate::headless_gameplay();
            app.world_mut()
                .resource_mut::<Tuning>()
                .0
                .objectives
                .kinds
                .retain(|entry| driven.contains(&entry.kind));
            app.world_mut().resource_mut::<CommandQueue>().push_back(Command::StartRun { seed: Some(seed) });
            for _ in 0..10 {
                app.update();
            }
            let mut done_at = None;
            let mut finished = false;
            let mut picks = 0;
            let mut owed_before = 0;
            for frame in 0..20_000 {
                let phase = app.world().get_resource::<State<RunPhase>>().map(|phase| *phase.get());
                let stats = app.world().resource::<RunStats>().clone();
                let objectives = &stats.objectives;
                assert_eq!(objectives.0.len(), 3, "seed {seed}: a run draws three objectives");
                let state = *app.world().resource::<State<GameState>>().get();
                assert_eq!(state, GameState::InRun, "seed {seed}: the hero fell at frame {frame}: {stats:?}");
                if objectives.all_done() && done_at.is_none() {
                    done_at = Some(frame);
                }
                let owed = app.world().resource::<crate::session::PendingBoons>().0;
                // A pick answered settles one; the run stands still for it.
                picks += u32::saturating_sub(owed_before, owed);
                owed_before = owed;
                let hero = {
                    let world = app.world_mut();
                    let at =
                        world.query_filtered::<&Transform, With<Player>>().single(world).unwrap().translation;
                    (at.x, at.y)
                };
                let mut queue = app.world_mut().resource_mut::<CommandQueue>();
                if phase == Some(RunPhase::ChoosingBoon) {
                    if !queue.has_waiting(&Command::ChooseBoon { index: 0 }) {
                        queue.push_back(Command::ChooseBoon { index: 0 });
                    }
                } else if queue.is_empty() && phase == Some(RunPhase::Fighting) {
                    let open = |kind: fn(&Objective) -> bool| {
                        objectives.0.iter().any(|goal| kind(&goal.objective) && !goal.is_done())
                    };
                    if let Some(pos) = objectives.nearest_place(hero) {
                        // A shrine takes some seconds in its ring: stay.
                        queue.extend([
                            Command::Teleport { pos },
                            Command::SmiteMonsters,
                            Command::Heal,
                            Command::Wait { ticks: 5 },
                        ]);
                    } else if open(|goal| matches!(goal, Objective::Hunter { .. } | Objective::Frenzy { .. }))
                    {
                        queue.extend([
                            Command::SpawnHorde { count: 40 },
                            Command::Wait { ticks: 2 },
                            Command::SmiteMonsters,
                            Command::Heal,
                            Command::Wait { ticks: 5 },
                        ]);
                    } else if open(|goal| matches!(goal, Objective::Embers { .. })) {
                        queue.extend([Command::GrantEmbers { amount: 100 }, Command::Wait { ticks: 2 }]);
                    } else if !objectives.all_done() {
                        queue.extend([Command::SmiteMonsters, Command::Heal, Command::Wait { ticks: 20 }]);
                    } else if done_at.is_some_and(|at| frame > at + 60) && owed == 0 {
                        // Every pick is in, and nothing is owed.
                        finished = true;
                        break;
                    } else {
                        queue.extend([Command::Heal, Command::Wait { ticks: 1 }]);
                    }
                }
                app.update();
            }
            let left = app.world().resource::<RunStats>().objectives.clone();
            assert!(done_at.is_some(), "seed {seed}: the objectives were never all done: {left:?}");
            assert!(finished, "seed {seed}: the driver never settled every pick");
            let hero = *app.world().resource::<HeroState>();
            let level = hero.progress.level();
            let offered = app.world().resource::<Tuning>().kut_picks(hero.realm).picks(level, level - 1);
            assert_eq!(picks, offered + 1, "seed {seed}: every pick its levels owe, and one chest");
        }
    }
}
