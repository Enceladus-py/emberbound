use bevy::prelude::*;
use emberbound_domain::bestiary::{BossKind, MonsterKind};
use emberbound_domain::boons::Boon;
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::companion::{Bloom, Chill, Curse};
use emberbound_domain::ride::RideEvent;
use emberbound_domain::roster::Signature;
use emberbound_pixelart::SpriteId;

use crate::Team;

/// What kind of actor something is, for messages that outlive the entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActorKind {
    Hero,
    Monster(MonsterKind),
    Dragon(BossKind),
}

/// Ask `combat` to hit `target`. Anyone may write this.
/// Ignored if the target is dead, [`crate::Invulnerable`] or despawned.
#[derive(Message, Debug, Clone, Copy)]
pub struct DamageRequest {
    pub target: Entity,
    pub attack: AttackProfile,
    /// Where the blow came from; knockback pushes away from here.
    pub origin: Vec2,
}

/// Written by `combat` after a hit actually landed.
#[derive(Message, Debug, Clone, Copy)]
pub struct DamageApplied {
    pub target: Entity,
    pub victim: ActorKind,
    pub amount: f32,
    pub critical: bool,
    pub position: Vec2,
    pub fatal: bool,
}

/// Written by `combat` when something dies. Monsters and dragons are
/// despawned by `combat` in the same frame; the hero entity stays.
#[derive(Message, Debug, Clone, Copy)]
pub struct ActorDied {
    pub entity: Entity,
    pub kind: ActorKind,
    pub position: Vec2,
    /// A monster a summoner raised ([`crate::Raised`]): it drops nothing
    /// and counts towards no kill, hunt or lure.
    pub raised: bool,
}

/// Ask `combat` to launch a projectile. Anyone may write this.
#[derive(Message, Debug, Clone, Copy)]
pub struct SpawnProjectile {
    /// The side that fired it; it only hurts the other side.
    pub team: Team,
    pub sprite: SpriteId,
    pub position: Vec2,
    /// World units per second. The sprite is rotated to face along it.
    pub velocity: Vec2,
    pub attack: AttackProfile,
    pub radius: f32,
    /// Seconds before it fizzles out.
    pub lifetime: f32,
    /// How many extra targets it passes through (0 = dies on first hit).
    pub pierce: u32,
    pub flight: ShotFlight,
    /// What it hits is [`crate::Chilled`] (a frost breath's shards).
    pub chill: Option<Chill>,
    /// What it hits is [`crate::Cursed`] one stack more (a shadow breath's
    /// bolts).
    pub curse: Option<Curse>,
}

/// What a shot does beyond flying straight and hitting what it meets.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ShotFlight {
    #[default]
    Straight,
    /// When it hits, it also hits everything else of the other side within
    /// `radius` of where it struck (the Crossbow's bolts).
    Burst { radius: f32 },
    /// Halfway through its lifetime it turns and flies back the way it came,
    /// and may hit each target again on the way (the Glaive).
    Return,
    /// It turns toward the nearest target of the other side within `seek`
    /// world units, by at most `turn` radians a second (the Ember Staff).
    Homing { seek: f32, turn: f32 },
    /// When it hits, it leaps on to the nearest target of the other side
    /// not yet struck within `range` world units of the last one, up to
    /// `leaps` times, with the same blow (Volta's lightning).
    Chain { leaps: u32, range: f32 },
    /// Where it lands (on a target, or at the end of its flight) a patch of
    /// moss grows that heals the hero standing in it (Mossback's spores).
    Bloom(Bloom),
}

/// Written by `world` when the hero starts their signature move (it moves
/// the hero; other owners add what else the move does, such as the Volley
/// Roll's arrows in `combat`).
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct SignatureUsed {
    pub signature: Signature,
    /// Where the hero stood.
    pub origin: Vec2,
    /// Unit direction the hero aimed in.
    pub aim: Vec2,
}

/// Written by `combat` when the hero's special move turned a blow aside at
/// the last moment (#555). `ui` slows time and shows it, `audio` sounds it,
/// the app counts it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct PerfectDodged {
    pub position: Vec2,
}

/// Written by `combat` when a thrown monster crashed into something (#556),
/// where they met. `ui` shows it, `audio` sounds it, the app counts it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Crashed {
    pub position: Vec2,
}

/// Written by `combat` when a ride on the dragon friend begins or ends (#591).
/// `ui` shows it, `audio` sounds it, the app counts it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct RideTurned {
    pub event: RideEvent,
    pub position: Vec2,
}

/// Written by `combat` when the hero struck the foe the dragon friend had
/// marked (#557). `ui` shows it, `audio` sounds it, the app counts it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct DuetStruck {
    pub position: Vec2,
}

/// Written by `combat` when a blow carries the hero with it (the Katana's
/// dash-cut): `world` moves them `distance` world units along `direction`
/// (a unit vector), at dash speed and through terrain collision, from the
/// next step. `world` reads it in the same step's `Resolve`, so a pause or a
/// boon pick right after the blow cannot drop it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Lunge {
    pub direction: Vec2,
    pub distance: f32,
}

/// Ask `monsters` to spawn this many lesser monsters around the hero at
/// once, in view, on top of the director's pacing. For stress testing (the
/// `cheats` build); anyone may write this.
#[derive(Message, Debug, Clone, Copy)]
pub struct SpawnHorde {
    pub count: u32,
}

/// Written by `combat` when the hero picks up embers.
#[derive(Message, Debug, Clone, Copy)]
pub struct XpCollected {
    pub amount: u32,
}

/// Written by the app each time the hero gains a level. The app also fills
/// [`crate::BoonOffer`] and switches to [`crate::RunPhase::ChoosingBoon`].
#[derive(Message, Debug, Clone, Copy)]
pub struct LeveledUp {
    pub level: u32,
}

/// Written by `ui` when the player picks from [`crate::BoonOffer`]. The app
/// applies it and resumes [`crate::RunPhase::Fighting`].
#[derive(Message, Debug, Clone, Copy)]
pub struct BoonChosen(pub Boon);

/// Ask `ui` to show a big banner (dragon arrivals, growth of the companion...).
#[derive(Message, Debug, Clone)]
pub struct Announce {
    pub title: String,
    pub subtitle: String,
}

/// Written by `world`'s view as the fallen hero hits the ground there, for the
/// 3D view to throw up what lies on it. Presentation only: the views add it.
#[derive(Message, Debug, Clone, Copy)]
pub struct HeroLanded(pub Vec2);

/// One-shot visual effects, rendered by `ui`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FxKind {
    /// Small spark burst where a hit landed.
    HitSpark,
    /// Smoke puff where something died.
    DeathPuff,
    /// Burst of embers (dragon death, level up).
    EmberBurst,
    /// A jagged lightning arc from `position` to the request's `to`
    /// (Stormcall's leap).
    ChainArc,
    /// A bolt of lightning striking down onto `position` (Thunderhead).
    SkyBolt,
    /// A thin ring of frost spreading out from `position` until it reaches
    /// the request's `to` (Frost Nova).
    FrostRing,
    /// The same ring in the colour of war: how far a drum carries (#598).
    DrumRing,
}

/// Ask `ui` to play an effect at a world position. Anyone may write this.
#[derive(Message, Debug, Clone, Copy)]
pub struct FxRequest {
    pub kind: FxKind,
    pub position: Vec2,
    /// The effect lands somewhere within this many world units of
    /// `position`. The scatter is drawn by `ui` from its own rng, so
    /// gameplay never spends `GameRng` on looks.
    pub spread: f32,
    /// Where an effect that spans a distance reaches: an arc's other end, a
    /// ring's edge. `None` for an effect at one spot.
    pub to: Option<Vec2>,
}

impl FxRequest {
    /// `kind` exactly at `position`.
    pub fn at(kind: FxKind, position: Vec2) -> Self {
        Self { kind, position, spread: 0.0, to: None }
    }

    /// `kind` somewhere within `spread` world units of `position`.
    pub fn scattered(kind: FxKind, position: Vec2, spread: f32) -> Self {
        Self { kind, position, spread, to: None }
    }

    /// `kind` spanning from `from` to `to` (an arc, a ring's edge).
    pub fn between(kind: FxKind, from: Vec2, to: Vec2) -> Self {
        Self { kind, position: from, spread: 0.0, to: Some(to) }
    }
}

/// A moment worth a sound that no other message marks. Written by whoever
/// sees it happen; played by `audio`.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameCue {
    /// The hero swung the sword (`combat`).
    SwordSwing,
    /// The hero's blow was a combo finisher (`combat`), on top of its
    /// [`GameCue::SwordSwing`].
    ComboFinisher,
    /// The hero dashed, rolled or stepped through the shadows (`world`).
    Dash,
    /// The Emberseer burst the Flame Nova (`world`).
    FlameNova,
    /// The Bastion raised the Bulwark (`world`).
    Bulwark,
    /// The Wyrmcaller called the Rally (`world`).
    Rally,
    /// An elder dragon arrived or became enraged (`monsters`).
    DragonRoar,
    /// A menu button was pressed (`ui`).
    UiTap,
    /// The hero's healing draught went down (the app, #421).
    Drink,
    /// The goblin merchant sold their ware (`monsters`, #558).
    Trade,
    /// Weather rolls in (`monsters`, #608).
    Weather(emberbound_domain::weather::WeatherKind),
    /// A ribbon of the wishing tree was tied (`monsters`, #615).
    Wish,
    /// The dragon caught an ember over the ember vale, its `streak`th (`ui`,
    /// #650).
    Spark { streak: u8 },
    /// Lightning struck (`monsters`, #608).
    Thunder,
    /// Someone of the camp speaks, each in a `voice` of their own (`ui`, #424).
    Talk { voice: u8 },
}

impl GameCue {
    /// The sound of a hero's signature: the moves that carry the hero share
    /// the dash's whoosh, the ones cast where they stand have their own.
    pub fn of(signature: Signature) -> GameCue {
        match signature {
            Signature::Dash | Signature::Shadowstep | Signature::VolleyRoll => GameCue::Dash,
            Signature::FlameNova => GameCue::FlameNova,
            Signature::Bulwark => GameCue::Bulwark,
            Signature::Rally => GameCue::Rally,
        }
    }
}

/// The hero gathered an item of gear from the field (#422), at `position`.
/// Written by `combat`; the HUD shows its name over the hero.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct GearPickedUp {
    pub item: emberbound_domain::gear::GearId,
    pub position: Vec2,
}

/// The goblin merchant (#558) sold `ware` to the hero, who stood at
/// `position`. Written by `monsters`; the HUD says what it was. An item of
/// gear writes [`GearPickedUp`] too.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct WareBought {
    pub ware: emberbound_domain::merchant::Ware,
    pub position: Vec2,
}

/// The hero gathered a lore scroll (#548), at `position`. Written by
/// `combat`; the app finds which one it is.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct ScrollPickedUp {
    pub position: Vec2,
}

/// Written by the app once it has kept a gathered scroll; the HUD names it
/// over the hero. Registered by the app's scrolls plugin and by `ui`.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct ScrollFound {
    /// Which one, or the gold a spare pays when the run ends.
    pub found: Result<emberbound_domain::scrolls::ScrollId, u64>,
    pub position: Vec2,
}

/// Written by `ui` when the player picks another screen from a menu (Play,
/// Settings, Back...). The app makes the transition.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChangeScreen(pub crate::GameState);

/// Written by `ui` when the player picks today's daily challenge from the
/// main menu. The app sets up the day's loadout, seed and boons and starts
/// the run ([`crate::DailyRun`]).
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartDaily;

/// Written by the app after it replaced [`crate::Tuning`] with edited data
/// files mid-session (the native hot reload). Owners of state built from the
/// tuning at the start of a run (the director's pacing, the hero's stats)
/// adopt the new tables; everything else reads `Tuning` as it goes.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TuningReloaded;

/// Written by the app when an achievement unlocks; `ui` shows a toast for
/// it, unless `at_run_end` (the end screen lists those). Registered by the
/// app's achievements plugin and by `ui`, not with the gameplay messages:
/// achievements are presentation and profile only.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AchievementUnlocked {
    pub id: emberbound_domain::achievements::AchievementId,
    /// Unlocked as the run ended, so listed on the end screen.
    pub at_run_end: bool,
}

pub(crate) fn register(app: &mut App) {
    app.add_message::<DamageRequest>()
        .add_message::<DamageApplied>()
        .add_message::<ActorDied>()
        .add_message::<SpawnProjectile>()
        .add_message::<SignatureUsed>()
        .add_message::<PerfectDodged>()
        .add_message::<Crashed>()
        .add_message::<DuetStruck>()
        .add_message::<RideTurned>()
        .add_message::<Lunge>()
        .add_message::<XpCollected>()
        .add_message::<LeveledUp>()
        .add_message::<BoonChosen>()
        .add_message::<Announce>()
        .add_message::<FxRequest>()
        .add_message::<SpawnHorde>()
        .add_message::<ChangeScreen>()
        .add_message::<StartDaily>()
        .add_message::<GameCue>()
        .add_message::<GearPickedUp>()
        .add_message::<ScrollPickedUp>()
        .add_message::<WareBought>()
        .add_message::<TuningReloaded>();
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    /// Numbers written by gameplay steps and read by a frame system.
    #[derive(Resource, Default)]
    struct Log {
        written: Vec<u32>,
        read: Vec<u32>,
    }

    fn write_in_step(mut log: ResMut<Log>, mut applied: MessageWriter<DamageApplied>) {
        let n = log.written.len() as u32 + 1;
        log.written.push(n);
        applied.write(DamageApplied {
            target: Entity::PLACEHOLDER,
            victim: ActorKind::Hero,
            amount: n as f32,
            critical: false,
            position: Vec2::ZERO,
            fatal: false,
        });
    }

    fn read_in_frame(mut log: ResMut<Log>, mut applied: MessageReader<DamageApplied>) {
        let read: Vec<u32> = applied.read().map(|hit| hit.amount as u32).collect();
        log.read.extend(read);
    }

    #[test]
    fn step_messages_reach_frame_readers_exactly_once_however_many_steps_a_frame_runs() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Log>()
            .add_systems(FixedUpdate, write_in_step)
            .add_systems(Update, read_in_frame);
        register(&mut app);
        crate::interpolate::register(&mut app);
        let step = app.world().resource::<Time<Fixed>>().timestep();

        // Runs of frames with no step, one step, several steps, and a long
        // stretch of step-less frames (a 240 Hz screen) in between.
        let frames: Vec<Duration> = [0.25, 0.25, 0.25, 0.25, 1.0, 3.0, 0.5, 0.5, 5.0, 0.0, 0.0, 1.0]
            .into_iter()
            .chain(std::iter::repeat_n(0.25, 20))
            .chain([4.0, 1.0, 0.1, 2.0])
            .map(|steps| step.mul_f64(steps))
            .collect();
        for frame in frames {
            app.insert_resource(TimeUpdateStrategy::ManualDuration(frame));
            app.update();
        }
        // Let the last steps' messages reach the reader.
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        app.update();

        let log = app.world().resource::<Log>();
        assert!(log.written.len() >= 20, "{:?}", log.written);
        assert_eq!(log.read, log.written, "each message read once, in order");
    }
}
