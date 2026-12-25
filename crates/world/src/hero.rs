//! The hero: spawning, steering from [`PlayerIntent`], and the dash (the
//! signature move's movement: a dash, the Duelist's Shadowstep through
//! the horde, the Ranger's roll backward, or none for the Emberseer's Flame
//! Nova, cast where they stand, the Bastion's Bulwark, a block held
//! where they stand, and the Wyrmcaller's Rally, a call to her dragon).

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::{
    Aim, Armor, Body, DashCooldown, Facing, GameCue, GameSet, GameState, Guarding, Health, HeroState,
    Invulnerable, Knockback, Lunge, Lunging, Owner, Player, PlayerIntent, Primed, Riding, RunSetup,
    SignatureUsed, SpriteAnim, SpriteId, SpriteLibrary, Team, Terrain, Tuning, Velocity, YSort,
    facing_toward, hero_cycle, hero_strike, hero_tumble,
};
use emberbound_domain::math;
use emberbound_domain::roster::{Signature, WeaponPattern};

/// Frames per second of the idle and walk cycles.
const ANIMATION_FPS: f32 = 8.0;
/// The shadow sits just under the feet of the 16x16 sprite...
const SHADOW_OFFSET_Y: f32 = -7.0;
/// ...and far enough below the hero's y-sorted depth to be under every
/// actor, yet above the ground and pickups.
const SHADOW_OFFSET_Z: f32 = -5.0;

/// The dash in progress, if any. Lives on the [`Player`].
#[derive(Component, Debug, Default)]
struct Dash {
    /// Unit direction of the current dash.
    direction: Vec2,
    /// Seconds of dash left (`0.0` = not dashing).
    remaining: f32,
    /// The hero keeps facing their aim while it lasts (a roll backward).
    keep_facing: bool,
    /// A blow's lunge (the Katana's dash-cut) rather than a signature move.
    lunge: bool,
}

/// A blow that carries the hero (the Katana's dash-cut, written by
/// `combat` in this step's `Input`) becomes a dash along it, unless a
/// signature dash is under way. It spends no signature cooldown, and the
/// hero cannot be hurt while it carries them (a cut into the horde is a
/// committed move): [`Invulnerable`] for exactly the lunge, never cutting a
/// longer grace short, with the [`Lunging`] marker so it does not blink.
/// Taken in the same step, so a pause or a boon pick right after the blow
/// (which stops the steps, and with them the message) cannot lose it.
fn take_lunge(
    time: Res<Time>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    mut lunges: MessageReader<Lunge>,
    mut player: Single<(Entity, &Health, &mut Facing, &mut Dash, Option<&Invulnerable>), With<Player>>,
    mut commands: Commands,
) {
    let Some(lunge) = lunges.read().last() else { return };
    let (entity, health, facing, dash, invulnerable) = &mut *player;
    // A signature move under way wins; a new cut replaces a lunge still
    // finishing (attack-speed boons can make the Katana that quick).
    if health.is_dead() || (dash.remaining > 0.0 && !dash.lunge) {
        return;
    }
    // The speed at the cut: healing or a hit mid-lunge shifts its length a
    // little, as it shifts a walk's.
    let movement = &tuning.roster.movement;
    let speed = (hero.stats.speed(health.fraction()) * movement.dash_speed_factor).max(1.0);
    let step = time.delta_secs().max(f32::EPSILON);
    // Whole steps of dash speed that cover the distance without passing it (a
    // cut lands clear by a margin that a rounded-up step could eat), at
    // most `lunge_max_seconds`. The next step's `update_dash` takes a step
    // off first; the extra half step keeps exactly `steps` of motion.
    // Paced to the view, a lunge up or down the screen crosses more ground a
    // step ([`ViewAngle::pace`]).
    let speed = speed * emberbound_core::ViewAngle::get().stretch(lunge.direction);
    let steps = (lunge.distance / speed / step)
        .floor()
        .clamp(1.0, (movement.lunge_max_seconds / step).floor().max(1.0));
    dash.direction = lunge.direction.normalize_or(facing.0);
    dash.keep_facing = true;
    dash.lunge = true;
    facing.0 = dash.direction;
    dash.remaining = (steps + 0.5) * step;
    // Unhurt from the next step's blows through the motion (as with any
    // cover, Thornhide does not strike back meanwhile).
    let cover = dash.remaining.min(movement.lunge_cover_seconds);
    let mut player_commands = commands.entity(*entity);
    player_commands.insert(Lunging);
    if invulnerable.is_none_or(|i| i.0.remaining_secs() < cover) {
        player_commands.insert(Invulnerable::seconds(cover));
    }
}

/// Ends a lunge once its motion is over, or a signature dash took over.
fn end_lunge(mut player: Single<(Entity, &mut Dash, Has<Lunging>), With<Player>>, mut commands: Commands) {
    let (entity, dash, lunging) = &mut *player;
    if dash.remaining <= 0.0 {
        dash.lunge = false;
    }
    if *lunging && !dash.lunge {
        commands.entity(*entity).remove::<Lunging>();
    }
}

fn spawn_hero(
    mut commands: Commands,
    terrain: Res<Terrain>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
) {
    let (x, y) = terrain.tiles().spawn_point();
    // Collision / hurt radius of the hero.
    let radius = tuning.roster.movement.body_radius;
    let stats = &hero.stats;
    commands.spawn((
        Player,
        library.animated(hero_cycle(hero.weapon, false), ANIMATION_FPS),
        // `YSort` settles the real depth before the first frame is drawn.
        Transform::from_xyz(x, y, 0.0),
        (Health::full(stats.max_health), Armor(stats.armor), Team::Hero),
        (Velocity::default(), Knockback::default(), Body { radius, walks: true }),
        (Facing::default(), Aim::default(), YSort),
        (DashCooldown { remaining: 0.0, total: stats.dash_cooldown, hold: 0.0 }, Dash::default()),
        DespawnOnExit(GameState::InRun),
        children![(
            library.sprite(SpriteId::Shadow),
            Transform::from_xyz(0.0, SHADOW_OFFSET_Y, SHADOW_OFFSET_Z),
        )],
    ));
}

/// Recharges the dash and starts a new one when asked and ready. Most
/// heroes dash where they walk (or face); the Ranger's Volley Roll goes
/// backward from their aim and keeps facing it, so `combat`'s arrows fly
/// where the hero looks; the Emberseer stays put while `combat` bursts the
/// Flame Nova around them; the Bastion raises the Bulwark: no dash, but
/// [`Guarding`] and no hurt for the Bulwark's `seconds`, counted down here; its
/// cooldown only starts once it lowers; the Wyrmcaller calls the Rally where
/// she stands (`combat` hastens her dragon), a call, not a dodge, so with no
/// mercy frames, and its cooldown only starts once it ends.
fn update_dash(
    time: Res<Time>,
    intent: Res<PlayerIntent>,
    hero: Res<HeroState>,
    run: Res<emberbound_core::RunStats>,
    tuning: Res<Tuning>,
    mut commands: Commands,
    mut cues: MessageWriter<GameCue>,
    mut signatures: MessageWriter<SignatureUsed>,
    mut player: Single<
        (
            Entity,
            &Transform,
            &Health,
            &mut Facing,
            Option<&Aim>,
            &mut DashCooldown,
            &mut Dash,
            Option<&Invulnerable>,
            Option<&mut Guarding>,
        ),
        With<Player>,
    >,
) {
    let (entity, transform, health, facing, aim, cooldown, dash, invulnerable, guarding) = &mut *player;
    let dt = time.delta_secs();

    // The wishing tree's bargain (#615) may bring it back sooner.
    let haste = run.wishes.now().special;
    // Boons can shorten the cooldown mid-run, so re-read it every frame.
    cooldown.total = hero.stats.dash_cooldown;
    // The Bulwark's cooldown starts once it lowers, and the Rally's once
    // it ends, so cooldown boons can never keep either up for good: it
    // stays full while the move holds.
    let blocking = guarding.as_ref().is_some_and(|guarding| guarding.remaining > 0.0);
    let holding = blocking || cooldown.hold > 0.0;
    cooldown.hold = (cooldown.hold - dt).max(0.0);
    cooldown.remaining =
        if holding { cooldown.total } else { (cooldown.remaining - dt * haste).clamp(0.0, cooldown.total) };
    dash.remaining = (dash.remaining - dt).max(0.0);
    // The Bulwark lowers once its time is up.
    if let Some(guarding) = guarding.as_mut() {
        guarding.remaining -= dt;
        if guarding.remaining <= 0.0 {
            commands.entity(*entity).remove::<Guarding>();
        }
    }

    if health.is_dead() {
        dash.remaining = 0.0;
        return;
    }
    if !intent.dash || cooldown.remaining > 0.0 {
        return;
    }
    // The hero actually played: one the data does not list plays the Warrior.
    let signature = tuning.roster.resolve(hero.hero, hero.weapon).0.signature();
    let movement = &tuning.roster.movement;
    let bulwark = tuning.roster.bulwark().seconds;
    // The aim settled last step: the player's, an assist lock, or facing.
    let looking = aim.map_or(facing.0, |aim| aim.direction).normalize_or(Vec2::X);
    match signature {
        Signature::VolleyRoll => {
            dash.direction = -looking;
            dash.keep_facing = true;
            dash.lunge = false;
            facing.0 = looking;
            dash.remaining = movement.dash_seconds;
        }
        Signature::FlameNova => {}
        Signature::Rally => cooldown.hold = tuning.roster.rally().map_or(0.0, |rally| rally.seconds),
        Signature::Bulwark => {
            commands.entity(*entity).insert(Guarding { remaining: bulwark });
        }
        _ => {
            dash.direction = intent.movement.try_normalize().unwrap_or(facing.0);
            dash.keep_facing = false;
            dash.lunge = false;
            dash.remaining = movement.dash_seconds;
        }
    }
    cooldown.remaining = cooldown.total;
    cues.write(GameCue::of(signature));
    signatures.write(SignatureUsed { signature, origin: transform.translation.truncate(), aim: looking });
    // Never cut short a longer grace period the hero already enjoys.
    let grace = match signature {
        Signature::Bulwark => bulwark,
        Signature::Rally => return,
        _ => movement.dash_mercy_seconds,
    };
    if invulnerable.is_none_or(|i| i.0.remaining_secs() < grace) {
        commands.entity(*entity).insert(Invulnerable::seconds(grace));
    }
}

/// Turns intent into velocity and facing. A dash overrides steering; a dead
/// hero stands still. An attacking hero faces their strike when it has a
/// direction of its own (the player's aim or an assist lock), so walking one
/// way while striking the other is a steady backpedal. A companion weapon
/// (the Dragon Whistle) strikes nothing, so its hero just faces where she
/// walks. A dragon's bond may quicken the walk (Volta's `swiftness`).
fn steer_hero(
    intent: Res<PlayerIntent>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    // The Swiftfoot Tonic (#421) quickens the walk, not a dash.
    potions: Res<emberbound_core::PotionEffects>,
    // The wishing tree's bargain (#615) likewise.
    run: Res<emberbound_core::RunStats>,
    mut player: Single<
        (&Health, &Dash, Option<&Aim>, &mut Velocity, &mut Facing, Option<&Riding>),
        With<Player>,
    >,
) {
    let (health, dash, aim, velocity, facing, riding) = &mut *player;
    // On the dragon friend's back (#591).
    let carried = if riding.is_some() { tuning.progression.ride.speed } else { 1.0 };
    let steered = riding.and_then(|riding| riding.onward).unwrap_or(intent.movement);
    let speed = hero.stats.speed(health.fraction());
    velocity.0 = if health.is_dead() {
        Vec2::ZERO
    } else if dash.remaining > 0.0 {
        dash.direction * speed * tuning.roster.movement.dash_speed_factor
    } else {
        let swiftness = tuning.companions.spec(hero.dragon).swiftness;
        steered.clamp_length_max(1.0)
            * speed
            * (1.0 + swiftness)
            * (1.0 + potions.swift)
            * run.wishes.now().feet
            * carried
    };
    // Without an aim of its own the strike follows facing, so facing must
    // keep following movement then, or a keyboard player could never turn.
    let strikes = tuning.roster.resolve(hero.hero, hero.weapon).1.pattern() != WeaponPattern::Companion;
    let strike = aim.filter(|aim| strikes && intent.attack && (aim.deliberate || aim.target.is_some()));
    if dash.remaining > 0.0 && dash.keep_facing {
        // Rolling backward: keep looking where the arrows went.
    } else if let Some(aim) = strike {
        facing.0 = aim.direction;
    } else if let Some(direction) = velocity.0.try_normalize() {
        // Standing still keeps the last direction, so attacks still have an aim.
        facing.0 = direction;
    }
}

/// Seconds the hero holds the strike pose after a blow, and at most this
/// share of the weapon's cooldown, so the pose still ends between blows.
const STRIKE_SECONDS: f32 = 0.16;
const STRIKE_SHARE: f32 = 0.6;
/// A weapon this quick (seconds between blows; the Flame Tome, or quick
/// blades with attack-speed boons) holds the pose for as long as it keeps
/// striking, rather than flickering between strike and walk.
const RAPID_COOLDOWN: f32 = 0.2;
/// How long past the next blow a rapid weapon holds the pose.
const RAPID_SLACK: f32 = 0.05;

/// Seconds a blow holds the strike pose, for a weapon with this cooldown.
fn strike_hold(cooldown: f32) -> f32 {
    if cooldown <= RAPID_COOLDOWN {
        cooldown + RAPID_SLACK
    } else {
        STRIKE_SECONDS.min(cooldown * STRIKE_SHARE)
    }
}

/// Seconds of strike pose left, and how long the pose was set to last.
/// Presentation only: gameplay never reads it.
#[derive(Resource, Default)]
struct StrikePose(f32, f32);

/// Picks the pose, the weapon's strike for a moment after each blow
/// (`GameCue::SwordSwing`), else the idle or walk cycle, and turns it to
/// look where the hero faces: one of eight facings for a look drawn from
/// every side, else mirrored left or right. Runs in `Update`, outside the gameplay step,
/// so it never touches a run.
///
/// A flail's ball flies for as long as she attacks, so she swings that long
/// too: her standing and walking looks have the ball hanging from the chain,
/// and there would be two (#504).
#[allow(clippy::type_complexity)]
fn animate_hero(
    time: Res<Time>,
    intent: Res<PlayerIntent>,
    library: Res<SpriteLibrary>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    mut cues: MessageReader<GameCue>,
    mut strike: ResMut<StrikePose>,
    mut player: Single<
        (&Velocity, &Facing, &Dash, Option<&Health>, Has<Riding>, &mut Sprite, &mut SpriteAnim),
        With<Player>,
    >,
) {
    let (velocity, facing, dash, health, riding, sprite, anim) = &mut *player;
    // A rider sits: it is the dragon that runs.
    let walks = velocity.0 != Vec2::ZERO && !*riding;
    let whirls = hero.weapon.pattern() == WeaponPattern::Orbit;
    strike.0 = (strike.0 - time.delta_secs()).max(0.0);
    if cues.read().any(|cue| *cue == GameCue::SwordSwing) {
        let cooldown = hero.stats.attack_cooldown;
        let hold = if whirls { cooldown } else { strike_hold(cooldown) };
        if strike.0 < hold {
            *strike = StrikePose(hold, hold);
        }
    }
    let on_screen = emberbound_core::ViewAngle::get().to_screen(facing.0);
    // Rolling backward (the Volley Roll): a tumble, a quarter turn per
    // quarter of the roll, set by how far the roll has gone.
    if let Some(tumble) = hero_tumble(hero.weapon).filter(|_| dash.remaining > 0.0 && dash.keep_facing) {
        face_side(sprite, on_screen);
        library.switch(sprite, anim, tumble);
        let turns = ((1.0 - dash.remaining / tuning.roster.movement.dash_seconds) * 4.0) as usize;
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = turns.min(3);
        }
        // The roll sets the frame, not the animator.
        anim.timer.reset();
        return;
    }
    let striking =
        if whirls { intent.attack && !health.is_some_and(|health| health.is_dead()) } else { strike.0 > 0.0 };
    let pose = if striking { hero_strike(hero.weapon) } else { hero_cycle(hero.weapon, walks) };
    library.switch(sprite, anim, pose);
    if library.facings(pose) > 1 {
        // Drawn from every side: the facing nearest where the hero looks
        // on the screen, never mirrored. A blow plays through its frames
        // as the pose is held: wind-up, swing, follow-through.
        sprite.flip_x = false;
        let phase = striking.then(|| {
            let done = 1.0 - strike.0 / strike.1.max(f32::EPSILON);
            (done * anim.frames as f32) as usize
        });
        library.face(sprite, anim, pose, facing_toward(on_screen), phase);
        if phase.is_some() {
            anim.timer.reset();
        }
    } else {
        face_side(sprite, on_screen);
    }
}

/// Mirrors a sprite drawn facing right to look left when `on_screen`
/// points left. Straight up or down the screen keeps the previous side;
/// the side is the screen's, however the world is turned (#339).
fn face_side(sprite: &mut Sprite, on_screen: Vec2) {
    if on_screen.x.abs() > 1e-4 {
        let flip = on_screen.x < 0.0;
        if sprite.flip_x != flip {
            sprite.flip_x = flip;
        }
    }
}

/// How high (world units) a rider sits on the dragon friend, and the seconds
/// it takes to be lifted there or set down.
const SEAT: f32 = 7.0;
const SEAT_SECONDS: f32 = 0.2;

/// Lifts the hero onto the dragon friend's back while it carries them (#591):
/// drawn above where they stand, in both views. Presentation only.
fn take_seat(
    time: Res<Time>,
    tuning: Res<Tuning>,
    layouts: Res<Assets<TextureAtlasLayout>>,
    player: Single<(&Sprite, &mut Anchor, Option<&Riding>), With<Player>>,
    // How far onto its back, 0 to 1, and how high the dragon is.
    mut up: Local<(f32, f32)>,
) {
    let (sprite, mut anchor, riding) = player.into_inner();
    let step = time.delta_secs() / SEAT_SECONDS;
    up.0 = if riding.is_some() { up.0 + step } else { up.0 - step }.clamp(0.0, 1.0);
    let over = riding.map(|riding| riding.over);
    up.1 = tuning.progression.ride.climbs(up.1, over, time.delta_secs());
    let frame = || sprite.texture_atlas.as_ref()?.texture_rect(&layouts).map(|rect| rect.size().as_vec2());
    // Drawn from its middle until its picture is there.
    let Some(size) = sprite.custom_size.or_else(frame).filter(|size| size.y > 0.0) else { return };
    let seat = Anchor(Vec2::new(0.0, -(up.0 * SEAT + up.1) / size.y));
    if *anchor != seat {
        *anchor = seat;
    }
}

/// Where the primed blade's glint shows, from the hero's centre when they
/// face right (mirrored when they face left), and how fast it twinkles.
const GLINT_OFFSET: Vec2 = Vec2::new(6.0, 3.0);
const GLINT_TWINKLE: f32 = 12.0;

/// The glint on a primed blade. Presentation only.
#[derive(Component, Debug)]
struct Glint;

/// Shows a glint on the hero's blade while a Shadowstep's sure crit waits
/// for its hit (`Primed`, kept by `combat`), and clears it once spent.
fn show_glint(
    time: Res<Time>,
    primed: Res<Primed>,
    library: Res<SpriteLibrary>,
    player: Single<(&Transform, &Sprite, &Health), With<Player>>,
    mut glints: Query<(Entity, &mut Transform), (With<Glint>, Without<Player>)>,
    mut commands: Commands,
) {
    let (hero, sprite, health) = *player;
    let wanted = primed.is_primed() && !health.is_dead();
    // On the blade's side, in front of the hero by a hair less than one
    // unit of y-sorting, twinkling.
    let side = if sprite.flip_x { -1.0 } else { 1.0 };
    let at = hero.translation.truncate() + GLINT_OFFSET * Vec2::new(side, 1.0);
    let twinkle = 0.45 + 0.35 * math::sin(time.elapsed_secs() * GLINT_TWINKLE).abs();
    let placed = Transform::from_translation(at.extend(hero.translation.z + 0.0002))
        .with_scale(Vec3::new(twinkle, twinkle, 1.0));
    match (wanted, glints.single_mut()) {
        (false, Ok((glint, _))) => commands.entity(glint).despawn(),
        (true, Err(_)) => {
            commands.spawn((Glint, library.sprite(SpriteId::Spark), placed, DespawnOnExit(GameState::InRun)));
        }
        (true, Ok((_, mut glint))) => *glint = placed,
        (false, Err(_)) => {}
    }
}

/// How fast the Bulwark's ward shimmers.
const WARD_FPS: f32 = 8.0;

/// The ward drawn around the hero while the Bulwark holds. Presentation only.
#[derive(Component, Debug)]
struct Ward;

/// Shows a ward of steel around the hero while the Bastion's Bulwark holds
/// ([`Guarding`], kept by the gameplay step), and clears it once lowered.
fn show_ward(
    library: Res<SpriteLibrary>,
    player: Single<(&Transform, Has<Guarding>), With<Player>>,
    mut wards: Query<(Entity, &mut Transform), (With<Ward>, Without<Player>)>,
    mut commands: Commands,
) {
    let (hero, guarding) = *player;
    // Over the hero by a hair less than one unit of y-sorting.
    let at = hero.translation + Vec3::Z * 0.0002;
    match (guarding, wards.single_mut()) {
        (false, Ok((ward, _))) => commands.entity(ward).despawn(),
        (true, Err(_)) => {
            commands.spawn((
                Ward,
                library.animated(SpriteId::BulwarkWard, WARD_FPS),
                Transform::from_translation(at),
                DespawnOnExit(GameState::InRun),
            ));
        }
        (true, Ok((_, mut ward))) => ward.translation = at,
        (false, Err(_)) => {}
    }
}

pub(crate) fn register(app: &mut App) {
    app.add_systems(OnEnter(GameState::InRun), spawn_hero.in_set(RunSetup::Spawn))
        .add_systems(
            FixedUpdate,
            (update_dash, end_lunge, steer_hero).chain().in_set(GameSet::Input.of(Owner::World)),
        )
        .add_systems(FixedUpdate, take_lunge.in_set(GameSet::Resolve.of(Owner::World)));
}

/// Seconds between after-images left along a dash, and how long each one
/// takes to fade.
const GHOST_EVERY: f32 = 0.05;
const GHOST_SECONDS: f32 = 0.22;
/// How opaque an after-image starts.
const GHOST_ALPHA: f32 = 0.6;
/// The after-images a blow's lunge (the Katana's dash-cut) leaves: steel.
const LUNGE_TINT: Color = Color::srgb(0.86, 0.9, 0.96);
/// Seconds the Emberseer holds the casting pose for a Flame Nova.
const CAST_SECONDS: f32 = 0.3;

/// A fading copy of the hero left behind along a dash. Presentation only.
#[derive(Component, Debug)]
struct Afterimage {
    /// Seconds since it was left.
    age: f32,
    tint: Color,
}

/// Seconds until the next after-image of the dash in progress.
#[derive(Resource, Default)]
struct Trail(f32);

/// The tint of the after-images a signature move leaves, if it leaves any:
/// pale frost for the Dash, violet for the Shadowstep, the Ranger's green
/// for the Volley Roll. The Flame Nova moves nobody.
fn afterimage_tint(signature: Signature) -> Option<Color> {
    match signature {
        Signature::Dash => Some(Color::srgb(0.75, 0.92, 1.0)),
        Signature::Shadowstep => Some(Color::srgb(0.62, 0.32, 0.86)),
        Signature::VolleyRoll => Some(Color::srgb(0.45, 0.8, 0.45)),
        Signature::FlameNova | Signature::Bulwark | Signature::Rally => None,
    }
}

/// Shows the signature moves: after-images along a dash, roll or
/// Shadowstep, and a casting pose for the Flame Nova (the strike pose, the
/// staff thrust up and its ember flaring) and the Rally (the Wyrmcaller's
/// strike pose: the bone staff held out, or the whistle at her lips). The Volley Roll also holds the
/// bow's draw for a moment as the fan looses.
fn show_signature(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: Res<HeroState>,
    mut used: MessageReader<SignatureUsed>,
    mut trail: ResMut<Trail>,
    mut strike: ResMut<StrikePose>,
    player: Single<(&Dash, &Transform, &Sprite), With<Player>>,
    mut commands: Commands,
) {
    let signature = tuning.roster.resolve(hero.hero, hero.weapon).0.signature();
    for used in used.read() {
        if matches!(used.signature, Signature::FlameNova | Signature::VolleyRoll | Signature::Rally) {
            strike.0 = strike.0.max(CAST_SECONDS);
        }
    }
    let (dash, transform, sprite) = *player;
    // A blow's lunge leaves a steel streak; a signature move its own tint.
    let tint = if dash.lunge { Some(LUNGE_TINT) } else { afterimage_tint(signature) };
    let Some(tint) = tint.filter(|_| dash.remaining > 0.0) else {
        trail.0 = 0.0;
        return;
    };
    trail.0 -= time.delta_secs();
    if trail.0 > 0.0 {
        return;
    }
    trail.0 = GHOST_EVERY;
    let mut ghost = sprite.clone();
    ghost.color = tint.with_alpha(GHOST_ALPHA);
    // Just behind the hero, wherever y-sorting put them: a hair deeper,
    // well under the depth of one world unit of y (`ysort`'s 0.001), so
    // nothing standing above the hero is drawn over it.
    let at = transform.translation - Vec3::Z * 0.0002;
    commands.spawn((
        Afterimage { age: 0.0, tint },
        ghost,
        Transform::from_translation(at),
        DespawnOnExit(GameState::InRun),
    ));
}

/// Fades the after-images out and clears the faded ones.
fn fade_afterimages(
    time: Res<Time>,
    mut ghosts: Query<(Entity, &mut Afterimage, &mut Sprite)>,
    mut commands: Commands,
) {
    for (entity, mut ghost, mut sprite) in &mut ghosts {
        ghost.age += time.delta_secs();
        let left = 1.0 - ghost.age / GHOST_SECONDS;
        if left <= 0.0 {
            commands.entity(entity).despawn();
        } else {
            sprite.color = ghost.tint.with_alpha(GHOST_ALPHA * left);
        }
    }
}

/// How the hero is drawn: their pose and the signature moves' visuals.
pub(crate) fn register_view(app: &mut App) {
    app.init_resource::<StrikePose>()
        .init_resource::<Trail>()
        .add_systems(OnEnter(GameState::InRun), |mut strike: ResMut<StrikePose>, mut trail: ResMut<Trail>| {
            strike.0 = 0.0;
            trail.0 = 0.0;
        })
        .add_systems(
            Update,
            (
                fade_afterimages,
                // Gameplay freezes outside `Fighting` (a boon pick mid-dash,
                // a pause), and so does the dash: leave no more after-images
                // then, only let the last ones fade.
                show_signature.run_if(emberbound_core::fighting),
                show_glint,
                show_ward,
            )
                .chain()
                .before(animate_hero)
                .run_if(in_state(GameState::InRun)),
        )
        .add_systems(
            Update,
            (animate_hero, take_seat)
                .chain()
                .before(emberbound_core::animate_sprites)
                .run_if(in_state(GameState::InRun)),
        );
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::profile::{DragonId, HeroId};
    use emberbound_domain::roster::{Movement, Roster, WeaponId};

    use super::*;

    /// How dashes and lunges go in the shipped data.
    fn movement() -> Movement {
        Roster::shipped().movement
    }

    fn app(intent: PlayerIntent, aim: Aim) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(intent)
            .add_systems(Update, steer_hero);
        let hero = app
            .world_mut()
            .spawn((Player, Health::full(100.0), Dash::default(), Velocity::default(), Facing(Vec2::X), aim))
            .id();
        (app, hero)
    }

    fn facing(app: &App, hero: Entity) -> Vec2 {
        app.world().get::<Facing>(hero).unwrap().0
    }

    fn walking_left(attack: bool) -> PlayerIntent {
        PlayerIntent { movement: Vec2::NEG_X, attack, ..default() }
    }

    #[test]
    fn voltas_bond_quickens_the_walk() {
        let intent = PlayerIntent { movement: Vec2::X, ..default() };
        let (mut app, hero) = app(intent, Aim::default());
        app.update();
        let walk = app.world().resource::<HeroState>().stats.speed(1.0);
        assert_eq!(velocity(&app, hero), Vec2::X * walk, "Kivo's bond: the usual pace");

        app.world_mut().resource_mut::<HeroState>().dragon = DragonId::Volta;
        app.update();
        let swiftness = app.world().resource::<Tuning>().companions.spec(DragonId::Volta).swiftness;
        assert!(swiftness > 0.0);
        let quick = velocity(&app, hero);
        assert!((quick - Vec2::X * walk * (1.0 + swiftness)).length() < 1e-4, "{quick}");
    }

    #[test]
    fn walking_away_while_striking_with_the_mouse_keeps_facing_the_strike() {
        let aim = Aim { direction: Vec2::X, deliberate: true, ..default() };
        let (mut app, hero) = app(walking_left(true), aim);
        for _ in 0..30 {
            app.update();
            assert_eq!(facing(&app, hero), Vec2::X);
        }
        // Let go and the hero turns to where they walk.
        *app.world_mut().resource_mut::<PlayerIntent>() = walking_left(false);
        app.update();
        assert_eq!(facing(&app, hero), Vec2::NEG_X);
    }

    #[test]
    fn striking_an_assisted_target_faces_it() {
        let aim = Aim { direction: Vec2::Y, target: Some(Entity::PLACEHOLDER), ..default() };
        let (mut app, hero) = app(walking_left(true), aim);
        app.update();
        assert_eq!(facing(&app, hero), Vec2::Y);
    }

    #[test]
    fn a_keyboard_player_holding_attack_still_turns_as_they_walk() {
        // No aim of its own: the strike just follows facing.
        let aim = Aim { direction: Vec2::X, ..default() };
        let (mut app, hero) = app(walking_left(true), aim);
        app.update();
        assert_eq!(facing(&app, hero), Vec2::NEG_X);
    }

    #[test]
    fn aiming_without_striking_does_not_turn_the_hero() {
        let aim = Aim { direction: Vec2::X, deliberate: true, ..default() };
        let (mut app, hero) = app(walking_left(false), aim);
        app.update();
        assert_eq!(facing(&app, hero), Vec2::NEG_X);
    }

    #[test]
    fn each_signature_plays_its_own_cue() {
        for (who, cue) in [
            (HeroId::Warrior, GameCue::Dash),
            (HeroId::Ranger, GameCue::Dash),
            (HeroId::Emberseer, GameCue::FlameNova),
            (HeroId::Bastion, GameCue::Bulwark),
            (HeroId::Wyrmcaller, GameCue::Rally),
        ] {
            let intent = PlayerIntent { movement: Vec2::X, dash: true, ..default() };
            let (mut app, hero) = app(intent, Aim { direction: Vec2::X, ..default() });
            dash_with(&mut app, hero, who);
            let cues: Vec<_> = app.world_mut().resource_mut::<Messages<GameCue>>().drain().collect();
            assert_eq!(cues, vec![cue], "{who:?}");
        }
    }

    #[test]
    fn with_the_dragon_whistle_she_faces_where_she_walks_not_the_aim() {
        let aim = Aim { direction: Vec2::X, deliberate: true, ..default() };
        let (mut app, hero) = app(walking_left(true), aim);
        let mut state = app.world_mut().resource_mut::<HeroState>();
        state.hero = HeroId::Wyrmcaller;
        state.weapon = WeaponId::DragonWhistle;
        app.update();
        assert_eq!(facing(&app, hero), Vec2::NEG_X, "the whistle strikes nothing to face");

        // Her Bone Staff strikes, so she faces the aim with it.
        app.world_mut().resource_mut::<HeroState>().weapon = WeaponId::BoneStaff;
        app.update();
        assert_eq!(facing(&app, hero), Vec2::X);
    }

    fn dash_with(app: &mut App, hero: Entity, who: HeroId) -> Vec<SignatureUsed> {
        app.add_systems(Update, update_dash.before(steer_hero));
        app.world_mut()
            .entity_mut(hero)
            .insert((Transform::default(), DashCooldown { remaining: 0.0, total: 1.0, hold: 0.0 }));
        app.world_mut().resource_mut::<HeroState>().hero = who;
        app.update();
        app.world_mut().resource_mut::<Messages<SignatureUsed>>().drain().collect()
    }

    fn velocity(app: &App, hero: Entity) -> Vec2 {
        app.world().get::<Velocity>(hero).unwrap().0
    }

    #[test]
    fn the_rangers_volley_roll_goes_back_from_the_aim_and_keeps_facing_it() {
        // Walking and looking right: the roll still goes left.
        let intent = PlayerIntent { movement: Vec2::X, dash: true, ..default() };
        let (mut app, hero) = app(intent, Aim { direction: Vec2::X, ..default() });
        let used = dash_with(&mut app, hero, HeroId::Ranger);

        let velocity = velocity(&app, hero);
        assert!(velocity.x < 0.0 && velocity.y == 0.0, "{velocity}");
        assert_eq!(facing(&app, hero), Vec2::X);
        assert_eq!(
            used,
            vec![SignatureUsed { signature: Signature::VolleyRoll, origin: Vec2::ZERO, aim: Vec2::X }]
        );
    }

    #[test]
    fn the_emberseer_casts_the_flame_nova_where_they_stand() {
        let intent = PlayerIntent { movement: Vec2::X, dash: true, ..default() };
        let (mut app, hero) = app(intent, Aim { direction: Vec2::Y, ..default() });
        let used = dash_with(&mut app, hero, HeroId::Emberseer);

        // No dash: they just walk on at their own pace.
        let walk = app.world().resource::<HeroState>().stats.speed(1.0);
        assert_eq!(velocity(&app, hero), Vec2::X * walk);
        assert_eq!(
            used,
            vec![SignatureUsed { signature: Signature::FlameNova, origin: Vec2::ZERO, aim: Vec2::Y }]
        );
        assert!(app.world().get::<Invulnerable>(hero).is_some(), "a moment's grace, like a dash");
    }

    #[test]
    fn the_wyrmcaller_calls_the_rally_where_she_stands_with_no_grace() {
        let intent = PlayerIntent { movement: Vec2::X, dash: true, ..default() };
        let (mut app, hero) = app(intent, Aim { direction: Vec2::Y, ..default() });
        let used = dash_with(&mut app, hero, HeroId::Wyrmcaller);

        // No dash: she walks on at her own pace.
        let walk = app.world().resource::<HeroState>().stats.speed(1.0);
        assert_eq!(velocity(&app, hero), Vec2::X * walk);
        assert_eq!(
            used,
            vec![SignatureUsed { signature: Signature::Rally, origin: Vec2::ZERO, aim: Vec2::Y }]
        );
        assert!(app.world().get::<Invulnerable>(hero).is_none(), "a call, not a dodge");
        let cooldown = *app.world().get::<DashCooldown>(hero).unwrap();
        assert_eq!(cooldown.remaining, cooldown.total, "the cooldown is full");
    }

    /// However short cooldown boons (Wingbeat) make her cooldown, the Rally
    /// can't be kept up for good: the cooldown only starts once it ends.
    #[test]
    fn the_rallys_cooldown_waits_for_it_to_end() {
        use std::time::Duration;

        use bevy::time::TimeUpdateStrategy;

        let intent = PlayerIntent { dash: true, ..default() };
        let (mut app, hero) = app(intent, Aim { direction: Vec2::X, ..default() });
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)));
        let used = dash_with(&mut app, hero, HeroId::Wyrmcaller);
        assert_eq!(used.len(), 1);
        let seconds = app.world().resource::<Tuning>().roster.rally().unwrap().seconds;
        // Four Wingbeats and more: a cooldown far shorter than the Rally.
        app.world_mut().resource_mut::<HeroState>().stats.dash_cooldown = 0.3;

        let mut calls = 0;
        for _ in 0..(seconds * 10.0).round() as usize - 1 {
            app.update();
            calls += app.world_mut().resource_mut::<Messages<SignatureUsed>>().drain().count();
            let cooldown = *app.world().get::<DashCooldown>(hero).unwrap();
            assert_eq!(cooldown.remaining, cooldown.total, "the cooldown waits for the Rally to end");
        }
        assert_eq!(calls, 0, "no new Rally while one holds");
        // Once it ends, the cooldown runs out and she calls it again.
        for _ in 0..6 {
            app.update();
            calls += app.world_mut().resource_mut::<Messages<SignatureUsed>>().drain().count();
        }
        assert_eq!(calls, 1);
    }

    #[test]
    fn the_warriors_dash_goes_where_they_walk() {
        let intent = PlayerIntent { movement: Vec2::NEG_X, dash: true, ..default() };
        let (mut app, hero) = app(intent, Aim { direction: Vec2::X, ..default() });
        let used = dash_with(&mut app, hero, HeroId::Warrior);

        let velocity = velocity(&app, hero);
        assert!(velocity.x < 0.0 && velocity.y == 0.0, "{velocity}");
        assert_eq!(facing(&app, hero), Vec2::NEG_X);
        assert_eq!(used.iter().map(|used| used.signature).collect::<Vec<_>>(), vec![Signature::Dash]);
    }

    /// A Katana's cut carries the hero along it at dash speed, facing it,
    /// with no mercy frames and no signature spent.
    #[test]
    fn a_lunge_carries_the_hero_along_the_cut() {
        let (mut app, hero) = app(PlayerIntent::default(), Aim::default());
        app.add_systems(Update, (take_lunge, end_lunge).chain().before(update_dash));
        app.world_mut().write_message(Lunge { direction: Vec2::NEG_Y, distance: 36.0 });
        let used = dash_with(&mut app, hero, HeroId::Duelist);
        assert!(app.world().get::<Dash>(hero).unwrap().lunge, "a lunge, not a signature dash");

        let walk = app.world().resource::<HeroState>().stats.speed(1.0);
        let velocity = velocity(&app, hero);
        assert!((velocity - Vec2::NEG_Y * walk * movement().dash_speed_factor).length() < 1e-3, "{velocity}");
        assert_eq!(facing(&app, hero), Vec2::NEG_Y);
        assert!(used.is_empty(), "not a signature");
        assert!(app.world().get::<Invulnerable>(hero).is_some(), "unhurt while the cut carries her");
        assert!(app.world().get::<Lunging>(hero).is_some(), "a lunge, not a hit taken: no blink");
        assert_eq!(app.world().get::<DashCooldown>(hero).unwrap().remaining, 0.0, "the dash stays ready");
        let cover = app.world().get::<Invulnerable>(hero).unwrap().0.duration().as_secs_f32();
        assert!(cover <= movement().lunge_cover_seconds, "{cover}");

        // Once the motion is over, the lunge ends.
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(20),
        ));
        for _ in 0..40 {
            app.update();
        }
        assert!(!app.world().get::<Dash>(hero).unwrap().lunge);
        assert!(app.world().get::<Lunging>(hero).is_none(), "the marker goes with the lunge");
    }

    #[test]
    fn the_duelists_shadowstep_dashes_where_they_walk_unhurt() {
        let intent = PlayerIntent { movement: Vec2::Y, dash: true, ..default() };
        let (mut app, hero) = app(intent, Aim { direction: Vec2::X, ..default() });
        let used = dash_with(&mut app, hero, HeroId::Duelist);

        let velocity = velocity(&app, hero);
        assert!(velocity.y > 0.0 && velocity.x == 0.0, "{velocity}");
        assert!(app.world().get::<Invulnerable>(hero).is_some(), "through the horde unhurt");
        assert_eq!(
            used,
            vec![SignatureUsed { signature: Signature::Shadowstep, origin: Vec2::ZERO, aim: Vec2::X }]
        );
    }

    #[test]
    fn the_bastions_bulwark_holds_still_unhurt_then_lowers() {
        use std::time::Duration;

        use bevy::time::TimeUpdateStrategy;

        let intent = PlayerIntent { movement: Vec2::Y, dash: true, ..default() };
        let (mut app, hero) = app(intent, Aim { direction: Vec2::X, ..default() });
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)));
        let used = dash_with(&mut app, hero, HeroId::Bastion);

        assert_eq!(
            used,
            vec![SignatureUsed { signature: Signature::Bulwark, origin: Vec2::ZERO, aim: Vec2::X }]
        );
        let seconds = app.world().resource::<Tuning>().roster.bulwark().seconds;
        assert_eq!(app.world().get::<Guarding>(hero), Some(&Guarding { remaining: seconds }));
        let grace = app.world().get::<Invulnerable>(hero).unwrap().0.remaining_secs();
        assert_eq!(grace, seconds, "unhurt for the whole block");
        // No dash: they walk on at their usual pace.
        let speed = app.world().resource::<HeroState>().stats.move_speed;
        assert!((velocity(&app, hero) - Vec2::Y * speed).length() < 1e-3, "{}", velocity(&app, hero));

        app.world_mut().resource_mut::<PlayerIntent>().dash = false;
        let mut held = 0;
        while app.world().get::<Guarding>(hero).is_some() {
            let cooldown = *app.world().get::<DashCooldown>(hero).unwrap();
            assert_eq!(cooldown.remaining, cooldown.total, "the cooldown waits for the block to lower");
            app.update();
            held += 1;
            assert!(held < 100, "the Bulwark never lowers");
        }
        // 0.1 s steps: up for 1.5 s, gone on the step that ends it (or the
        // next, as the tenths add up).
        assert!((15..=16).contains(&held), "{held}");
    }

    /// After a blow the hero holds their weapon's strike pose for a moment
    /// (shorter than the weapon's cooldown), then walks on.
    #[test]
    fn a_blow_shows_the_weapons_strike_pose_for_a_moment() {
        let (mut app, hero) = posing(HeroId::Warrior, WeaponId::Spear);
        app.update();
        assert!(shows(&app, hero, hero_cycle(WeaponId::Spear, true)), "walking");

        app.world_mut().write_message(GameCue::SwordSwing);
        app.update();
        assert!(shows(&app, hero, hero_strike(WeaponId::Spear)), "striking");
        // The spear's pose lasts under its 0.48 s cooldown: walking again.
        for _ in 0..6 {
            app.update();
        }
        assert!(shows(&app, hero, hero_cycle(WeaponId::Spear, true)), "walking on");
    }

    /// The flail's ball flies all the while she attacks, and hangs from the
    /// chain in her standing and walking looks: she swings until the button
    /// is let go, and never a frame longer (#504).
    #[test]
    fn a_flail_is_swung_for_as_long_as_its_ball_flies() {
        let flail = WeaponId::ChainFlail;
        let (mut app, hero) = posing(HeroId::Wyrmcaller, flail);
        app.update();
        assert!(shows(&app, hero, hero_cycle(flail, true)), "walking");

        // Pressed before the weapon is ready, the ball flies ahead of the blow.
        app.world_mut().resource_mut::<PlayerIntent>().attack = true;
        app.update();
        assert!(shows(&app, hero, hero_strike(flail)), "the ball is out");
        for step in 0..30 {
            if step % 10 == 0 {
                app.world_mut().write_message(GameCue::SwordSwing);
            }
            app.update();
            assert!(shows(&app, hero, hero_strike(flail)), "step {step}: the ball still flies");
        }
        app.world_mut().resource_mut::<PlayerIntent>().attack = false;
        app.update();
        assert!(shows(&app, hero, hero_cycle(flail, true)), "let go, it hangs again");
    }

    /// Whether `hero` shows `id`.
    fn shows(app: &App, hero: Entity, id: SpriteId) -> bool {
        app.world().get::<Sprite>(hero).unwrap().image == app.world().resource::<SpriteLibrary>().image(id)
    }

    /// `who` walking right with `weapon`, only posed, 0.05 s an update.
    fn posing(who: HeroId, weapon: WeaponId) -> (App, Entity) {
        use std::time::Duration;

        use bevy::time::TimeUpdateStrategy;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.05)))
            .init_resource::<StrikePose>()
            .add_systems(Update, animate_hero);
        let tuning = app.world().resource::<Tuning>().clone();
        *app.world_mut().resource_mut::<HeroState>() = HeroState::new(&tuning, who, weapon);
        let (sprite, anim) = app.world().resource::<SpriteLibrary>().animated(hero_cycle(weapon, false), 8.0);
        let hero = app
            .world_mut()
            .spawn((Player, Dash::default(), Velocity(Vec2::X), Facing(Vec2::X), sprite, anim))
            .id();
        (app, hero)
    }

    #[test]
    fn a_rapid_weapon_holds_the_strike_pose_between_blows() {
        // The Flame Tome breathes every 0.15 s: the pose outlasts the gap.
        assert!(strike_hold(0.15) > 0.15);
        // A spear's thrust holds a moment, then the hero walks on.
        assert_eq!(strike_hold(0.48), STRIKE_SECONDS);
        assert!(strike_hold(0.24) < 0.24);
    }

    /// An app with `who` spawned: with the view `registered` as the game
    /// does (run conditions and all), else with its systems always running.
    fn view_app_with(who: HeroId, registered: bool) -> App {
        use std::time::Duration;

        use bevy::time::TimeUpdateStrategy;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.02)));
        if registered {
            register_view(&mut app);
            app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        } else {
            app.init_resource::<StrikePose>()
                .init_resource::<Trail>()
                .add_systems(Update, (fade_afterimages, show_signature).chain());
        }
        let tuning = app.world().resource::<Tuning>().clone();
        let weapon = who.starting_weapon();
        *app.world_mut().resource_mut::<HeroState>() = HeroState::new(&tuning, who, weapon);
        let (sprite, anim) = app.world().resource::<SpriteLibrary>().animated(hero_cycle(weapon, false), 8.0);
        app.world_mut().spawn((
            Player,
            Dash::default(),
            Transform::default(),
            Velocity::default(),
            Facing(Vec2::X),
            Health::full(100.0),
            sprite,
            anim,
        ));
        app.update();
        app
    }

    fn view_app(who: HeroId) -> App {
        view_app_with(who, false)
    }

    fn ghosts(app: &mut App) -> Vec<Color> {
        let mut query = app.world_mut().query::<(&Afterimage, &Sprite)>();
        query.iter(app.world()).map(|(ghost, _)| ghost.tint).collect()
    }

    fn dash_for(app: &mut App, seconds: f32) {
        let mut query = app.world_mut().query_filtered::<&mut Dash, With<Player>>();
        query.single_mut(app.world_mut()).unwrap().remaining = seconds;
    }

    #[test]
    fn a_shadowstep_leaves_violet_afterimages_that_fade() {
        let mut app = view_app(HeroId::Duelist);
        dash_for(&mut app, 0.15);
        for _ in 0..5 {
            app.update();
        }
        let left = ghosts(&mut app);
        assert!(left.len() >= 2, "a trail along the dash: {left:?}");
        let violet = afterimage_tint(Signature::Shadowstep).unwrap();
        assert!(left.iter().all(|tint| *tint == violet));

        dash_for(&mut app, 0.0);
        for _ in 0..15 {
            app.update();
        }
        assert!(ghosts(&mut app).is_empty(), "faded away");
    }

    #[test]
    fn each_moving_signature_has_its_own_trail_and_the_nova_casts() {
        let tints: Vec<_> = [Signature::Dash, Signature::Shadowstep, Signature::VolleyRoll]
            .into_iter()
            .map(|signature| afterimage_tint(signature).unwrap())
            .collect();
        assert!(tints[0] != tints[1] && tints[1] != tints[2] && tints[0] != tints[2]);
        assert_eq!(afterimage_tint(Signature::FlameNova), None);

        let mut app = view_app(HeroId::Emberseer);
        dash_for(&mut app, 0.15);
        app.update();
        assert!(ghosts(&mut app).is_empty(), "the Emberseer does not dash");
        app.world_mut().write_message(SignatureUsed {
            signature: Signature::FlameNova,
            origin: Vec2::ZERO,
            aim: Vec2::X,
        });
        app.update();
        assert!(app.world().resource::<StrikePose>().0 >= CAST_SECONDS, "a casting pose");
    }

    /// While gameplay is frozen mid-dash (a boon pick, a pause) the dash
    /// stands still, so no more after-images pile up on the hero.
    #[test]
    fn a_frozen_dash_leaves_no_more_afterimages() {
        let mut app = view_app_with(HeroId::Duelist, true);
        dash_for(&mut app, 0.15);
        app.update();
        app.update();
        assert!(!ghosts(&mut app).is_empty(), "a trail while fighting");

        app.world_mut()
            .resource_mut::<NextState<emberbound_core::RunPhase>>()
            .set(emberbound_core::RunPhase::Paused);
        app.update();
        let frozen = ghosts(&mut app).len();
        for _ in 0..20 {
            app.update();
            assert!(ghosts(&mut app).len() <= frozen, "no new after-images while frozen");
        }
        assert!(ghosts(&mut app).is_empty(), "the last ones fade");
    }

    #[test]
    fn the_volley_roll_tumbles_a_quarter_turn_at_a_time() {
        use emberbound_core::hero_tumble;

        let mut app = view_app_with(HeroId::Ranger, true);
        app.update();
        {
            let mut query = app.world_mut().query_filtered::<&mut Dash, With<Player>>();
            let mut dash = query.single_mut(app.world_mut()).unwrap();
            // Well into the roll: past its first quarter.
            dash.remaining = movement().dash_seconds * 0.6;
            dash.keep_facing = true;
        }
        app.update();
        let tumble = hero_tumble(app.world().resource::<HeroState>().weapon).unwrap();
        let mut query = app.world_mut().query_filtered::<&Sprite, With<Player>>();
        let sprite = query.single(app.world()).unwrap();
        assert_eq!(sprite.image, app.world().resource::<SpriteLibrary>().image(tumble));
        assert_eq!(sprite.texture_atlas.as_ref().unwrap().index, 1, "a quarter turn in");
    }

    #[test]
    fn a_primed_blade_glints_until_the_crit_is_spent() {
        let mut app = view_app_with(HeroId::Duelist, true);
        let glints = |app: &mut App| app.world_mut().query::<&Glint>().iter(app.world()).count();
        app.update();
        assert_eq!(glints(&mut app), 0);

        app.world_mut().resource_mut::<Primed>().prime();
        app.update();
        app.update();
        assert_eq!(glints(&mut app), 1, "one glint while primed");

        app.world_mut().resource_mut::<Primed>().spend();
        app.update();
        assert_eq!(glints(&mut app), 0, "gone once spent");
    }

    #[test]
    fn a_plain_dash_never_tumbles_and_a_roll_ends_on_its_feet() {
        use emberbound_core::hero_tumble;

        let mut app = view_app_with(HeroId::Ranger, true);
        app.update();
        let weapon = app.world().resource::<HeroState>().weapon;
        let tumble = app.world().resource::<SpriteLibrary>().image(hero_tumble(weapon).unwrap());
        let shows_tumble = |app: &mut App| {
            let mut query = app.world_mut().query_filtered::<&Sprite, With<Player>>();
            query.single(app.world()).unwrap().image == tumble
        };
        // A dash that does not keep facing (not a roll) never tumbles.
        dash_for(&mut app, movement().dash_seconds * 0.5);
        app.update();
        assert!(!shows_tumble(&mut app));
        // A roll tumbles, and once over the Ranger stands again.
        {
            let mut query = app.world_mut().query_filtered::<&mut Dash, With<Player>>();
            let mut dash = query.single_mut(app.world_mut()).unwrap();
            (dash.remaining, dash.keep_facing) = (movement().dash_seconds * 0.5, true);
        }
        app.update();
        assert!(shows_tumble(&mut app));
        dash_for(&mut app, 0.0);
        app.update();
        assert!(!shows_tumble(&mut app), "back on their feet");
    }
}
