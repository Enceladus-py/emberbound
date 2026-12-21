//! The top-centre bars: the slim "next dragon" lure while none is up, and
//! the boss bar once one is. The boss bar is cut into the boss's phases (a
//! notch where it enrages, another where a last phase begins, such as
//! Buzhan's blizzard), flashes as each one starts, burns hotter while
//! enraged, and for a hydra (Sazkara's Yedra) counts the heads still
//! standing, greying its fill while they guard the body. While several
//! bosses stand at once (Kulzar's elders, #195) it shows the healthiest of
//! them, whose fall ends the fight last, and says how many more stand.
//!
//! Presentation only: these systems run in `Update`, read the bosses'
//! [`Health`] and the hydra's heads, and change nothing in the run.

use bevy::prelude::*;
use emberbound_core::{
    ContactDamage, Dragon, GameState, Health, HydraHead, Language, RunStats, SpriteLibrary, Tuning,
};
use emberbound_domain::bestiary::{BossKind, BossPattern, BossSpec, DragonPhase};
use emberbound_domain::lexicon::{Key, Lang, text};

use crate::theme::{self, font};
use emberbound_pixelart::UiIcon;

use crate::widgets::{Bar, bar, say, say_with, scrim, set_text, shadowed_label, ui_icon};

/// Seconds the flash of a new phase lasts.
const PHASE_FLASH_SECONDS: f32 = 0.45;
/// How grey a hydra's fill turns while its heads guard the body.
const GUARDED_GREY: f32 = 0.55;
/// The notches a boss bar can show.
const MARKS: usize = 2;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (update_dragon_bars, show_phases_and_heads).chain().run_if(in_state(GameState::InRun)),
    );
}

/// The slim "next dragon" progress box.
#[derive(Component)]
struct LureBox;
#[derive(Component)]
struct LureFill;
#[derive(Component)]
struct LureText;
/// The big boss health box, and what it remembers of the boss it shows.
#[derive(Component, Debug, Default)]
struct BossBox {
    boss: Option<Entity>,
    phase: usize,
    flash: f32,
}
#[derive(Component)]
struct BossFill;
#[derive(Component)]
struct BossName;
#[derive(Component)]
struct BossEpithet;
/// A notch between two of the boss's phases, the `0`th or `1`st.
#[derive(Component)]
struct PhaseMark(usize);
/// A hydra's heads still standing, under its bar.
#[derive(Component, Default)]
struct HeadsText {
    shown: Option<(u32, u32, Lang)>,
}

/// Where a boss's phases begin, as shares of its health, highest first:
/// its enrage, then the last phase of a dragon with one (a blizzard).
pub(crate) fn phase_marks(spec: &BossSpec) -> [Option<f32>; MARKS] {
    let inside = |share: f32| (share > 0.0 && share < 1.0).then_some(share);
    let enrage = inside(spec.enrage_below);
    let last = match spec.pattern {
        BossPattern::Dragon(pattern) => pattern.last_phase_below().and_then(inside),
        _ => None,
    };
    match (enrage, last) {
        (Some(a), Some(b)) if b > a => [Some(b), Some(a)],
        (a, b) => [a, b],
    }
}

/// Which phase a boss at `fraction` of its health is in: how many of its
/// notches it has fallen past.
pub(crate) fn phase_index(marks: &[Option<f32>; MARKS], fraction: f32) -> usize {
    marks.iter().flatten().filter(|&&mark| fraction < mark).count()
}

/// The heads of hydra `boss` still standing: those that bite, not stumps
/// or scars.
fn standing_heads(boss: Entity, heads: &Query<(&HydraHead, Option<&Health>, Has<ContactDamage>)>) -> u32 {
    heads
        .iter()
        .filter(|(head, health, bites)| {
            head.hydra == boss && *bites && health.is_some_and(|health| !health.is_dead())
        })
        .count() as u32
}

/// The necks a boss of `spec` grows heads on; none for a boss that is no hydra.
fn necks(spec: &BossSpec) -> Option<u32> {
    match spec.pattern {
        BossPattern::Hydra(pattern) => Some(pattern.heads),
        _ => None,
    }
}

/// The line under a hydra's bar: the heads standing, or that the body is open.
pub(crate) fn heads_line(lang: Lang, standing: u32, necks: u32) -> String {
    if standing == 0 {
        say(lang, Key::HudBodyOpen)
    } else {
        say_with(lang, Key::HudHeads, &[&standing, &necks])
    }
}

pub(super) fn dragon_bars(library: &SpriteLibrary) -> impl Bundle + use<> {
    let mark = |index: usize| {
        (
            PhaseMark(index),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                top: px(0),
                width: px(2),
                height: percent(100),
                margin: UiRect::left(px(-1)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(theme::NIGHT.with_alpha(0.9)),
        )
    };
    (
        Node {
            flex_grow: 1.0,
            min_width: px(0),
            max_width: px(BOSS_BAR_WIDTH),
            align_items: AlignItems::Center,
            ..column(0.0)
        },
        children![
            // The dragon that comes next: a small pill with its name and how
            // near it is, out of the way until it rises.
            (
                LureBox,
                scrim(Node {
                    align_items: AlignItems::Center,
                    column_gap: px(10),
                    padding: UiRect::new(px(10), px(14), px(6), px(8)),
                    ..default()
                }),
                children![
                    ui_icon(library, UiIcon::Dragon, 2.0, theme::EMBER),
                    (
                        Node { width: px(220), ..column(5.0) },
                        children![
                            (shadowed_label("", font::SMALL, theme::PARCHMENT), LureText),
                            bar(LureFill, percent(100), px(6), theme::EMBER),
                        ],
                    ),
                ],
            ),
            // The boss: one bar with its name written across it.
            (
                BossBox::default(),
                Node {
                    width: percent(100),
                    align_items: AlignItems::Center,
                    display: Display::None,
                    ..column(4.0)
                },
                children![
                    (
                        Pickable::IGNORE,
                        Node {
                            width: percent(100),
                            height: px(BOSS_BAR_HEIGHT),
                            border: px(2).all(),
                            border_radius: BorderRadius::all(px(8)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(theme::NIGHT.with_alpha(0.85)),
                        BorderColor::all(theme::PANEL_BORDER.mix(&theme::PARCHMENT, 0.15)),
                        children![
                            (
                                BossFill,
                                Bar::default(),
                                Pickable::IGNORE,
                                Node { width: percent(0), height: percent(100), ..default() },
                                BackgroundColor(theme::FLAME),
                            ),
                            mark(0),
                            mark(1),
                            (
                                Pickable::IGNORE,
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: percent(100),
                                    height: percent(100),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                children![(shadowed_label("", font::SMALL, theme::PARCHMENT), BossName)],
                            ),
                        ],
                    ),
                    (
                        shadowed_label("", font::SMALL, theme::FLAME),
                        BossEpithet,
                        Node { display: Display::None, ..default() },
                    ),
                    (
                        shadowed_label("", font::SMALL, theme::MOSS),
                        HeadsText::default(),
                        Node { display: Display::None, ..default() },
                    ),
                ],
            ),
        ],
    )
}

/// The boss bar's longest width and its height, in design pixels.
const BOSS_BAR_WIDTH: f32 = 460.0;
const BOSS_BAR_HEIGHT: f32 = 26.0;

fn column(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(gap), ..default() }
}

fn dragon_color(kind: BossKind) -> Color {
    match kind {
        BossKind::MossWyrm => theme::MOSS,
        BossKind::FrostDrake => theme::FROST,
        BossKind::AshenTyrant => theme::FLAME,
        BossKind::YetiChieftain => theme::PARCHMENT,
        BossKind::FrostShaman | BossKind::FrostDrakeTrue => theme::FROST,
        BossKind::DrownedCaptain => theme::MUTED,
        BossKind::BogWitch => theme::MOSS,
        BossKind::LeechMother => theme::HEALTH,
        BossKind::Hydra => theme::MOSS,
        BossKind::ScorpionQueen => theme::HEALTH,
        BossKind::TombGuardian => theme::XP,
        BossKind::SandSerpent => theme::EMBER,
        BossKind::ObsidianColossus => theme::MUTED,
        BossKind::ImpLord => theme::HEALTH,
        BossKind::WraithQueen => theme::PARCHMENT,
        BossKind::AshenTyrantTrue => theme::FLAME,
        BossKind::GoblinKing => theme::EMBER,
        BossKind::IceSentinel => theme::FROST,
        BossKind::DuneBreaker => theme::XP,
        BossKind::ReedWatcher => theme::MOSS,
        BossKind::CinderCaller => theme::FLAME,
    }
}

/// The boss the bar shows, and how many bosses stand: the only one, or,
/// while several stand at once, the healthiest still standing (the first
/// of them on a tie). None while no boss is up.
fn shown_boss<'a>(
    dragons: impl Iterator<Item = (Entity, &'a Dragon, &'a Health)>,
) -> Option<((Entity, &'a Dragon, &'a Health), usize)> {
    let bosses: Vec<_> = dragons.collect();
    let standing = bosses.iter().filter(|(_, _, health)| !health.is_dead()).count();
    let shown = bosses
        .iter()
        .copied()
        .filter(|(_, _, health)| !health.is_dead() || standing == 0)
        .max_by(|a, b| a.2.fraction().total_cmp(&b.2.fraction()).then(b.0.cmp(&a.0)))?;
    Some((shown, standing.max(1)))
}

fn show(node: &mut Node, visible: bool) {
    let display = if visible { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}

#[allow(clippy::too_many_arguments)]
fn update_dragon_bars(
    time: Res<Time>,
    stats: Res<RunStats>,
    language: Res<Language>,
    tuning: Res<Tuning>,
    dragons: Query<(Entity, &Dragon, &Health)>,
    heads: Query<(&HydraHead, Option<&Health>, Has<ContactDamage>)>,
    mut lure_box: Single<&mut Node, (With<LureBox>, Without<BossBox>)>,
    mut boss_box: Single<(&mut Node, &mut BossBox), Without<LureBox>>,
    mut lure_fill: Single<&mut Bar, (With<LureFill>, Without<BossFill>)>,
    mut boss_fill: Single<(&mut Bar, &mut BackgroundColor), (With<BossFill>, Without<LureFill>)>,
    mut lure_text: Single<&mut Text, (With<LureText>, Without<BossName>, Without<BossEpithet>)>,
    mut boss_name: Single<&mut Text, (With<BossName>, Without<LureText>, Without<BossEpithet>)>,
    mut boss_epithet: Single<
        (&mut Text, &mut Node),
        (With<BossEpithet>, Without<LureText>, Without<BossName>, Without<LureBox>, Without<BossBox>),
    >,
) {
    let shown = shown_boss(dragons.iter());
    let boss = shown.map(|(boss, _)| boss);
    let standing = shown.map_or(0, |(_, standing)| standing);
    let (boss_node, memo) = &mut *boss_box;
    show(boss_node, boss.is_some());
    show(&mut lure_box, boss.is_none() && stats.next_dragon.is_some());

    let Some((entity, dragon, health)) = boss else {
        memo.boss = None;
        if let Some(next) = stats.next_dragon {
            lure_fill.target = stats.lure_progress;
            let epithet = text(language.0, Key::DragonEpithet(next));
            set_text(&mut lure_text, say_with(language.0, Key::LureStirs, &[&epithet]));
        }
        return;
    };

    let spec = tuning.bestiary.dragon(dragon.kind);
    let fraction = health.fraction();
    // A new phase flashes the bar; a boss just risen starts where it is.
    let phase = phase_index(&phase_marks(&spec), fraction);
    if memo.boss != Some(entity) {
        **memo = BossBox { boss: Some(entity), phase, flash: 0.0 };
    } else if phase > memo.phase {
        memo.phase = phase;
        memo.flash = PHASE_FLASH_SECONDS;
    }
    memo.flash = (memo.flash - time.delta_secs()).max(0.0);

    let enraged = spec.phase(fraction) == DragonPhase::Enraged;
    boss_fill.0.target = fraction;
    let name = say(language.0, Key::DragonName(dragon.kind));
    let name =
        if standing > 1 { say_with(language.0, Key::HudMoreBosses, &[&name, &(standing - 1)]) } else { name };
    set_text(&mut boss_name, name);
    let base = dragon_color(dragon.kind);
    let mut color = if enraged {
        // An enraged dragon's bar burns hotter and throbs, and says so
        // under it; a calm one's bar says only its name.
        let throb = 0.5 + 0.5 * (time.elapsed_secs() * 9.0).sin();
        base.mix(&theme::FLAME, 0.45).lighter(0.05 + 0.12 * throb)
    } else {
        base
    };
    show(&mut boss_epithet.1, enraged);
    if enraged {
        let epithet = text(language.0, Key::DragonEpithet(dragon.kind));
        set_text(&mut boss_epithet.0, say_with(language.0, Key::BossEnraged, &[&epithet]));
    }
    // A hydra's body, guarded while a head stands, shows its fill in grey.
    if necks(&spec).is_some() && standing_heads(entity, &heads) > 0 {
        color = color.mix(&theme::MUTED, GUARDED_GREY);
    }
    let color = color.mix(&theme::PARCHMENT, memo.flash / PHASE_FLASH_SECONDS);
    if boss_fill.1.0 != color {
        boss_fill.1.0 = color;
    }
}

/// Places the notches between the boss's phases, and counts a hydra's heads.
fn show_phases_and_heads(
    tuning: Res<Tuning>,
    language: Res<Language>,
    dragons: Query<(Entity, &Dragon, &Health)>,
    heads: Query<(&HydraHead, Option<&Health>, Has<ContactDamage>)>,
    mut marks: Query<(&PhaseMark, &mut Node), Without<HeadsText>>,
    mut heads_text: Single<(&mut Text, &mut Node, &mut HeadsText), Without<PhaseMark>>,
) {
    let Some(((entity, dragon, _), _)) = shown_boss(dragons.iter()) else { return };
    let spec = tuning.bestiary.dragon(dragon.kind);
    let shares = phase_marks(&spec);
    for (PhaseMark(index), mut node) in &mut marks {
        let share = shares[*index];
        show(&mut node, share.is_some());
        if let Some(share) = share {
            let left = percent(share * 100.0);
            if node.left != left {
                node.left = left;
            }
        }
    }

    let (text, node, memo) = &mut *heads_text;
    let necks = necks(&spec);
    show(node, necks.is_some());
    let Some(necks) = necks else { return };
    // The words change only when the count or the language does.
    let shown = (standing_heads(entity, &heads), necks, language.0);
    if memo.shown != Some(shown) {
        memo.shown = Some(shown);
        set_text(text, heads_line(shown.2, shown.0, shown.1));
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::{CorePlugin, Team};

    use super::*;

    #[test]
    fn a_boss_bar_is_cut_where_each_phase_begins() {
        let tuning = Tuning::default();
        let moss = tuning.bestiary.dragon(BossKind::MossWyrm);
        assert_eq!(phase_marks(&moss), [Some(moss.enrage_below), None]);
        let buzhan = tuning.bestiary.dragon(BossKind::FrostDrakeTrue);
        let BossPattern::Dragon(pattern) = buzhan.pattern else { panic!("Buzhan is a dragon") };
        let blizzard = pattern.blizzard.expect("Buzhan's last phase is a blizzard").below;
        let marks = phase_marks(&buzhan);
        assert_eq!(marks.iter().flatten().count(), 2, "an enrage and a blizzard: {marks:?}");
        assert!(marks.contains(&Some(blizzard)) && marks.contains(&Some(buzhan.enrage_below)));
        assert!(marks[0] >= marks[1], "highest first");

        assert_eq!(phase_index(&marks, 1.0), 0);
        let low = marks[1].unwrap();
        assert_eq!(phase_index(&marks, low - 0.01), 2, "past both notches");
        assert_eq!(phase_index(&marks, marks[0].unwrap()), 0, "a notch is crossed only below it");
    }

    #[test]
    fn a_hydras_line_counts_its_heads_in_both_languages() {
        assert_eq!(heads_line(Lang::En, 2, 3), "HEADS 2/3 - BODY GUARDED");
        assert_eq!(heads_line(Lang::En, 0, 3), "BODY OPEN - STRIKE!");
        assert_eq!(heads_line(Lang::Tr, 3, 3), "KAFA 3/3 - GÖVDE KAPALI");
        assert_eq!(heads_line(Lang::Tr, 0, 3), "GÖVDE AÇIK - VUR!");
    }

    struct Fight {
        app: App,
        boss: Entity,
    }

    impl Fight {
        fn new(kind: BossKind) -> Self {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, StatesPlugin))
                .init_resource::<Assets<Image>>()
                .init_resource::<Assets<TextureAtlasLayout>>()
                .add_plugins((CorePlugin, plugin));
            app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
            let bars = dragon_bars(app.world().resource::<SpriteLibrary>());
            app.world_mut().spawn(bars);
            let max = app.world().resource::<Tuning>().bestiary.dragon(kind).max_health;
            let boss = app.world_mut().spawn((Dragon { kind, xp_reward: 0 }, Health::full(max))).id();
            app.update();
            Fight { app, boss }
        }

        fn head(&mut self, standing: bool) -> Entity {
            let (boss, kind) = (self.boss, BossKind::Hydra);
            let mut head = self.app.world_mut().spawn((HydraHead { hydra: boss, kind }, Health::full(10.0)));
            if standing {
                head.insert((Team::Horde, ContactDamage::new(5.0)));
            }
            head.id()
        }

        fn hurt_to(&mut self, share: f32) {
            let mut health = self.app.world_mut().get_mut::<Health>(self.boss).unwrap();
            let cut = health.current() - health.max() * share;
            health.damage(cut);
        }

        fn heads(&mut self) -> Option<String> {
            let world = self.app.world_mut();
            let (text, node) =
                world.query_filtered::<(&Text, &Node), With<HeadsText>>().single(world).unwrap();
            (node.display != Display::None).then(|| text.0.clone())
        }

        fn fill(&mut self) -> Color {
            let world = self.app.world_mut();
            world.query_filtered::<&BackgroundColor, With<BossFill>>().single(world).unwrap().0
        }

        fn marks(&mut self) -> Vec<Val> {
            let world = self.app.world_mut();
            let mut marks: Vec<_> = world
                .query::<(&PhaseMark, &Node)>()
                .iter(world)
                .filter(|(_, node)| node.display != Display::None)
                .map(|(mark, node)| (mark.0, node.left))
                .collect();
            marks.sort_by_key(|(index, _)| *index);
            marks.into_iter().map(|(_, left)| left).collect()
        }
    }

    #[test]
    fn the_hydras_bar_counts_heads_and_greys_while_they_guard_the_body() {
        let mut fight = Fight::new(BossKind::Hydra);
        let standing = [fight.head(true), fight.head(true)];
        fight.head(false);
        fight.app.update();
        assert_eq!(fight.heads().as_deref(), Some("HEADS 2/3 - BODY GUARDED"));
        let guarded = fight.fill();
        for head in standing {
            fight.app.world_mut().entity_mut(head).remove::<ContactDamage>();
        }
        fight.app.update();
        assert_eq!(fight.heads().as_deref(), Some("BODY OPEN - STRIKE!"));
        let open = fight.fill();
        let grey = |color: Color| {
            let c = color.to_srgba();
            c.red.max(c.green).max(c.blue) - c.red.min(c.green).min(c.blue)
        };
        assert!(grey(guarded) < grey(open), "the guarded fill is greyer: {guarded:?} {open:?}");
        fight.app.world_mut().resource_mut::<Language>().0 = Lang::Tr;
        fight.app.update();
        assert_eq!(fight.heads().as_deref(), Some("GÖVDE AÇIK - VUR!"));
    }

    /// While Kulzar's elders stand together (#195), the bar shows the
    /// healthiest of them and says how many more stand.
    #[test]
    fn several_bosses_share_one_bar_showing_the_healthiest() {
        let mut fight = Fight::new(BossKind::MossWyrm);
        let max = fight.app.world().resource::<Tuning>().bestiary.dragon(BossKind::FrostDrake).max_health;
        let frost = fight
            .app
            .world_mut()
            .spawn((Dragon { kind: BossKind::FrostDrake, xp_reward: 0 }, Health::full(max)))
            .id();
        fight.hurt_to(0.4);
        fight.app.update();
        let name = |fight: &mut Fight| {
            let world = fight.app.world_mut();
            world.query_filtered::<&Text, With<BossName>>().single(world).unwrap().0.clone()
        };
        assert_eq!(name(&mut fight), "BUZHAN AND 1 MORE");
        let world = fight.app.world_mut();
        let target = world.query_filtered::<&Bar, With<BossFill>>().single(world).unwrap().target;
        assert_eq!(target, 1.0, "the healthier boss's share");
        let cut = fight.app.world().get::<Health>(frost).unwrap().max();
        fight.app.world_mut().get_mut::<Health>(frost).unwrap().damage(cut);
        fight.app.update();
        assert_eq!(name(&mut fight), "YOSGAR", "the one still standing, alone");
    }

    #[test]
    fn other_bosses_show_no_head_count() {
        let mut fight = Fight::new(BossKind::MossWyrm);
        fight.app.update();
        assert_eq!(fight.heads(), None);
        let enrage = fight.app.world().resource::<Tuning>().bestiary.dragon(BossKind::MossWyrm).enrage_below;
        assert_eq!(fight.marks(), vec![percent(enrage * 100.0)], "one notch, at the enrage");
    }

    #[test]
    fn a_new_phase_flashes_the_bar_once() {
        let mut fight = Fight::new(BossKind::MossWyrm);
        fight.app.update();
        let calm = fight.fill();
        let enrage = fight.app.world().resource::<Tuning>().bestiary.dragon(BossKind::MossWyrm).enrage_below;
        fight.hurt_to(enrage - 0.05);
        fight.app.update();
        let world = fight.app.world_mut();
        let memo = world.query::<&BossBox>().single(world).unwrap();
        assert_eq!(memo.phase, 1);
        assert!(memo.flash > 0.0, "the enrage flashes");
        assert_ne!(fight.fill(), calm);
    }
}
