//! Run variety: synergies on screen. A banner when one awakens (the app
//! awakens them in the hero's stats as kuts are taken), and the lines the
//! boon cards and the pause screen show about them.

use bevy::prelude::*;
use emberbound_core::{Announce, GameState, HeroState, Language, PauseScreen, RunPhase, RunStats};
use emberbound_domain::boons::Boon;
use emberbound_domain::lexicon::{Key, Lang, fill, text};
use emberbound_domain::progression::HeroStats;
use emberbound_domain::synergy::{Awakened, SynergyTable};

use crate::calendar::year_line;
use crate::theme::{self, font};
use crate::tutorial::IntroCard;
use crate::widgets::{label, say_with};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        announce_awakenings.run_if(in_state(GameState::InRun)).run_if(resource_changed::<HeroState>),
    )
    .add_systems(OnEnter(RunPhase::Paused), show_awake_on_pause)
    .add_systems(
        Update,
        show_awake_on_pause
            .run_if(in_state(RunPhase::Paused))
            .run_if(resource_exists_and_changed::<PauseScreen>),
    );
}

/// The pause screen's lines of the run's year (#624) and its synergies.
#[derive(Component)]
struct AwakeOnPause;

/// Under the pause card, the year and the synergies awake this run, if any; written anew
/// when the card comes back, in the language it comes back in.
fn show_awake_on_pause(
    mut commands: Commands,
    hero: Res<HeroState>,
    stats: Res<RunStats>,
    language: Res<Language>,
    intro: Query<(), With<IntroCard>>,
    screen: Res<PauseScreen>,
    shown: Query<Entity, With<AwakeOnPause>>,
) {
    for line in &shown {
        commands.entity(line).despawn();
    }
    if *screen != PauseScreen::Card {
        return;
    }
    // The tutorial's opening card freezes the fight and speaks for itself.
    if !intro.is_empty() {
        return;
    }
    let year = stats.wishes.year.map(|(year, _)| year_line(year, language.0));
    let lines: Vec<String> = year.into_iter().chain(awake_line(&hero.stats, language.0)).collect();
    if lines.is_empty() {
        return;
    }
    commands.spawn((
        AwakeOnPause,
        DespawnOnExit(RunPhase::Paused),
        DespawnOnExit(GameState::InRun),
        // Over the pause screen's veil.
        GlobalZIndex(theme::z::BOONS + 1),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            bottom: percent(14),
            left: px(0),
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        },
        Children::spawn(SpawnIter(lines.into_iter().map(|line| label(line, font::SMALL, theme::XP)))),
    ));
}

/// A banner for each synergy awake now that was not when last seen. A new
/// run starts with none awake, so it only forgets the last run's.
fn announce_awakenings(
    hero: Res<HeroState>,
    language: Res<Language>,
    mut shown: Local<Awakened>,
    mut announce: MessageWriter<Announce>,
) {
    let now = hero.stats.awakened();
    if now == *shown {
        return;
    }
    let lang = language.0;
    for synergy in now.iter().filter(|synergy| !shown.contains(*synergy)) {
        announce.write(Announce {
            title: fill(lang, Key::SynergyAwakens, &[&text(lang, Key::SynergyName(synergy))]),
            subtitle: text(lang, Key::SynergyBlurb(synergy)).into(),
        });
    }
    *shown = now;
}

/// What a kut's card says of the synergies taking it would awaken, or else
/// of those it brings closer; empty when neither.
pub(crate) fn card_line(
    boon: Boon,
    stats: &HeroStats,
    synergies: &SynergyTable,
    lang: Lang,
) -> (String, bool) {
    let held = |boon| stats.stacks(boon);
    let names = |list: Vec<String>| list.join(", ");
    let completed = synergies.completed_by(held, boon);
    if !completed.is_empty() {
        let list = completed.into_iter().map(|synergy| text(lang, Key::SynergyName(synergy)).to_owned());
        return (say_with(lang, Key::SynergyCompletes, &[&names(list.collect())]), true);
    }
    let lines: Vec<String> = synergies
        .brought_closer(held, boon)
        .into_iter()
        .map(|closer| {
            say_with(
                lang,
                Key::SynergyCloser,
                &[&text(lang, Key::SynergyName(closer.synergy)), &closer.missing],
            )
        })
        .collect();
    (lines.join("\n"), false)
}

/// The pause screen's line of synergies awake, if any.
pub(crate) fn awake_line(stats: &HeroStats, lang: Lang) -> Option<String> {
    let awake = stats.awakened();
    if awake.is_empty() {
        return None;
    }
    let names: Vec<&str> = awake.iter().map(|synergy| text(lang, Key::SynergyName(synergy))).collect();
    Some(say_with(lang, Key::SynergiesAwake, &[&names.join(", ")]))
}

#[cfg(test)]
mod tests {
    use emberbound_core::CorePlugin;
    use emberbound_domain::boons::BoonTable;
    use emberbound_domain::synergy::Synergy;

    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_systems(Update, announce_awakenings);
        app
    }

    fn take(app: &mut App, boon: Boon) {
        let boons = BoonTable::shipped();
        let mut hero = app.world_mut().resource_mut::<HeroState>();
        SynergyTable::shipped().take(&mut hero.stats, boon, &boons);
    }

    fn banners(app: &mut App) -> Vec<Announce> {
        app.world_mut().resource_mut::<Messages<Announce>>().drain().collect()
    }

    #[test]
    fn an_awakening_is_announced_once() {
        let mut app = app();
        app.update();
        assert!(banners(&mut app).is_empty());
        take(&mut app, Boon::Thornhide);
        app.update();
        assert!(banners(&mut app).is_empty());
        take(&mut app, Boon::Scalemail);
        app.update();
        let shown = banners(&mut app);
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].title, "Bramble Fortress awakens");
        take(&mut app, Boon::Scalemail);
        app.update();
        assert!(banners(&mut app).is_empty(), "never twice");
    }

    #[test]
    fn a_card_names_the_synergy_it_awakens_or_brings_closer() {
        let synergies = SynergyTable::shipped();
        let boons = BoonTable::shipped();
        let mut stats = HeroStats::default();
        assert_eq!(card_line(Boon::Fleetfoot, &stats, &synergies, Lang::En).0, "");
        stats.apply(Boon::Fleetfoot, &boons);
        assert_eq!(
            card_line(Boon::Wingbeat, &stats, &synergies, Lang::En),
            ("TOWARD COMET TRAIL: 1 MORE".into(), false)
        );
        stats.apply(Boon::Wingbeat, &boons);
        assert_eq!(
            card_line(Boon::EmberWake, &stats, &synergies, Lang::En),
            ("AWAKENS: COMET TRAIL".into(), true)
        );
        assert_eq!(awake_line(&stats, Lang::En), None);
        synergies.take(&mut stats, Boon::EmberWake, &boons);
        assert!(stats.awakened().contains(Synergy::CometTrail));
        assert_eq!(awake_line(&stats, Lang::En).as_deref(), Some("AWAKENED: COMET TRAIL"));
    }
}
