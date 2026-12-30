//! What is spoken over the camp, as a visual novel tells it: the opening
//! story and each introduction. Whoever speaks looks out of a box at the
//! bottom of the screen, their words are written out as they are said, and
//! a tap anywhere finishes the line, then goes on ([`super::guide`] turns
//! the pages). The story plays on a stage of its own, the introductions over
//! the camp.

use bevy::prelude::*;
use emberbound_core::{GameCue, SpriteId, SpriteLibrary};
use emberbound_domain::guide::{STORY, STORY_PAGES, Speaker};
use emberbound_domain::hub::NpcId;
use emberbound_domain::lexicon::{Key, Lang};

use super::guide::{CampGuide, Main, Turn};
use super::stage;
use crate::menu::{FocusRing, MenuItem, button};
use crate::theme::{self, font};
use crate::widgets::{coin_color, coin_runs, label, panel, say, say_with, sprite_image, text_shadow};

/// How many letters are said in a second.
const LETTERS: f32 = 55.0;
const BOX_WIDTH: f32 = 1120.0;
const BOX_HEIGHT: f32 = 212.0;
const BOX_UP: f32 = 24.0;
/// The side of the speaker's picture, which is magnified in whole steps.
const FACE: f32 = 144.0;
/// Where the stage's ground is, and how high whoever speaks hops on it.
const GROUND: f32 = 268.0;
const HOP: f32 = 10.0;
const HOP_RATE: f32 = 9.0;
const FPS: f32 = 5.0;

/// The words of the box, and how many letters of them are said.
#[derive(Component)]
pub(super) struct Words {
    letters: usize,
    said: f32,
}

/// One of the words' runs, from its `from`th letter: those said, and after
/// them, unseen but in their place, those still to come.
#[derive(Component)]
pub(super) struct Run {
    text: String,
    from: usize,
    said: bool,
}

/// The picture of whoever speaks, and how they look once they are done.
#[derive(Component)]
pub(super) struct Face {
    rest: SpriteId,
}

/// Whoever on the stage speaks.
#[derive(Component)]
pub(super) struct Hops;

/// What shows that the line is said.
#[derive(Component)]
pub(super) struct Onward;

/// Someone or something on the stage.
struct Cast {
    id: SpriteId,
    scale: f32,
    flip: bool,
    who: Option<Speaker>,
}

fn cast(id: SpriteId, scale: f32) -> Cast {
    Cast { id, scale, flip: false, who: None }
}

impl Cast {
    fn flipped(self) -> Self {
        Self { flip: true, ..self }
    }
    fn speaks_as(self, who: Speaker) -> Self {
        Self { who: Some(who), ..self }
    }
}

/// Who stands on the stage for `line`, left to right, and the light behind.
fn stage_of(line: u8) -> (Vec<Cast>, Color) {
    let teller = || cast(SpriteId::StorytellerTalk, 8.0).speaks_as(Speaker::Storyteller);
    let tamrin = |scale| cast(SpriteId::HeroIdle, scale).speaks_as(Speaker::Tamrin);
    let kivo = |scale| cast(SpriteId::CompanionHatchling, scale).speaks_as(Speaker::Kivo);
    let fire = || cast(SpriteId::CampFire, 7.0);
    match line {
        0 => (
            vec![
                cast(SpriteId::MossbackDrake, 7.0),
                cast(SpriteId::RimeDrake, 7.0),
                fire(),
                cast(SpriteId::AurelionDrake, 7.0).flipped(),
                cast(SpriteId::VoltaDrake, 7.0).flipped(),
                cast(SpriteId::UmbraDrake, 7.0).flipped(),
            ],
            theme::EMBER,
        ),
        1 => (vec![cast(SpriteId::DragonAshen, 7.0)], theme::FLAME),
        2 => (
            vec![
                cast(SpriteId::CharredTree, 9.0),
                cast(SpriteId::AshenRuin, 9.0),
                cast(SpriteId::HeroIdle, 7.0),
                cast(SpriteId::CompanionHatchling, 5.0),
                cast(SpriteId::CharredTree, 9.0).flipped(),
            ],
            theme::HEALTH,
        ),
        3 | 4 => (vec![tamrin(11.0), kivo(9.0), fire()], theme::EMBER),
        5 => (
            vec![
                cast(SpriteId::Slime, 8.0),
                cast(SpriteId::Goblin, 8.0),
                cast(SpriteId::DragonMoss, 5.0),
                cast(SpriteId::Boar, 8.0).flipped(),
                cast(SpriteId::Bat, 8.0).flipped(),
            ],
            theme::MOSS,
        ),
        6 => (vec![tamrin(11.0), kivo(9.0), cast(SpriteId::EmberOrb, 8.0)], theme::XP),
        _ => (vec![teller(), fire(), cast(SpriteId::CampGate, 7.0), tamrin(8.0), kivo(6.0)], theme::EMBER),
    }
}

/// How `line` of the story sounds as it begins.
pub(super) fn voice(line: u8) -> GameCue {
    match STORY[usize::from(line)] {
        Speaker::Storyteller => super::voice(NpcId::Storyteller),
        Speaker::Tamrin => GameCue::Talk { voice: 9 },
        Speaker::Kivo => GameCue::Spark { streak: 3 },
    }
}

/// A line of the story on its stage.
pub(super) fn story(root: &mut ChildSpawnerCommands, library: &SpriteLibrary, lang: Lang, line: u8) {
    let speaker = STORY[usize::from(line)];
    let (cast, light) = stage_of(line);
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::FlexEnd,
            justify_content: JustifyContent::Center,
            padding: UiRect::bottom(px(GROUND)),
            column_gap: px(28),
            ..default()
        },
        BackgroundColor(theme::NIGHT),
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            ColorStop::percent(theme::NIGHT, 0.0),
            ColorStop::percent(theme::NIGHT.mix(&light, 0.45), 62.0),
            ColorStop::percent(theme::NIGHT, 66.0),
        ])),
        Pickable::IGNORE,
    ))
    .with_children(|stage| {
        for each in cast {
            let mut figure = stage.spawn((
                Node { flex_shrink: 0.0, ..default() },
                UiTransform::from_scale(Vec2::new(if each.flip { -1.0 } else { 1.0 }, 1.0)),
                Pickable::IGNORE,
                children![(sprite_image(library, each.id, each.scale, FPS), Pickable::IGNORE)],
            ));
            if each.who == Some(speaker) {
                figure.insert(Hops);
            }
        }
    });
    let (name, talk, rest) = match speaker {
        Speaker::Storyteller => {
            (Key::NpcName(NpcId::Storyteller), SpriteId::StorytellerTalk, SpriteId::StorytellerIdle)
        }
        Speaker::Tamrin => (Key::HeroName, SpriteId::HeroIdle, SpriteId::HeroIdle),
        Speaker::Kivo => (Key::CompanionName, SpriteId::CompanionHatchling, SpriteId::CompanionHatchling),
    };
    let last = line + 1 == STORY_PAGES;
    speech(root, library, (talk, rest), say(lang, name), &say(lang, Key::StoryText(line)), {
        say(lang, if last { Key::GuideDone } else { Key::GuideNext })
    });
    root.spawn((
        crate::notch::Edge::Right(24.0),
        Node {
            position_type: PositionType::Absolute,
            top: px(16),
            right: px(24),
            align_items: AlignItems::Center,
            column_gap: px(20),
            ..default()
        },
    ))
    .with_children(|corner| {
        let count = say_with(lang, Key::GuidePage, &[&(line + 1), &STORY_PAGES]);
        corner.spawn((label(count, font::BODY, theme::MUTED), text_shadow(font::BODY)));
        corner.spawn((Turn::Close, button(101, say(lang, Key::GuideSkip), font::BODY, 140.0)));
    });
}

/// `npc` saying who they are.
pub(super) fn introduction(root: &mut ChildSpawnerCommands, library: &SpriteLibrary, lang: Lang, npc: NpcId) {
    let (rest, talk) = stage::sheets(npc);
    let words = say(lang, Key::NpcIntroduction(npc));
    speech(root, library, (talk, rest), say(lang, Key::NpcName(npc)), &words, say(lang, Key::GuideDone));
}

/// How much `id` is magnified to fill the speaker's picture.
fn face_scale(size: Vec2) -> f32 {
    (FACE / size.max_element().max(1.0)).floor().max(1.0)
}

/// The box: who speaks, `words`, and what the next tap does. The whole
/// screen takes that tap; what is drawn over it takes its own.
fn speech(
    root: &mut ChildSpawnerCommands,
    library: &SpriteLibrary,
    (talk, rest): (SpriteId, SpriteId),
    name: String,
    words: &str,
    onward: String,
) {
    let tap = root
        .spawn((
            Turn::On,
            Main,
            MenuItem { order: 100, adjustable: false },
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
        ))
        .id();
    let mut speech = root.spawn((
        panel(Node {
            position_type: PositionType::Absolute,
            bottom: px(BOX_UP),
            width: px(BOX_WIDTH),
            min_height: px(BOX_HEIGHT),
            padding: UiRect::axes(px(24), px(18)),
            column_gap: px(26),
            align_items: AlignItems::Center,
            ..default()
        }),
        Pickable::IGNORE,
    ));
    speech.with_children(|row| {
        row.spawn((
            Node {
                width: px(FACE),
                height: px(FACE),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
            children![(
                Face { rest },
                sprite_image(library, talk, face_scale(library.body(talk)), FPS),
                Pickable::IGNORE
            )],
        ));
        row.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px(0),
                align_self: AlignSelf::FlexStart,
                row_gap: px(8),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|side| {
            side.spawn(label(name, font::TITLE, theme::EMBER));
            side.spawn((
                Words { letters: words.chars().count(), said: 0.0 },
                label("", font::BODY, theme::PARCHMENT),
                bevy::text::LineHeight::RelativeToFont(1.35),
            ))
            .with_children(|line| {
                let mut from = 0;
                for (text, coin) in coin_runs(words) {
                    let color = if coin { coin_color(theme::PARCHMENT) } else { theme::PARCHMENT };
                    for said in [true, false] {
                        line.spawn((
                            Run { text: text.to_owned(), from, said },
                            TextSpan::new(if said { "" } else { text }),
                            theme::text_font(font::BODY),
                            TextColor(if said { color } else { Color::NONE }),
                            bevy::text::LineHeight::RelativeToFont(1.35),
                        ));
                    }
                    from += text.chars().count();
                }
            });
        });
        row.spawn((
            Onward,
            Visibility::Hidden,
            Node { position_type: PositionType::Absolute, right: px(20), bottom: px(8), ..default() },
            Pickable::IGNORE,
            children![label(format!("{onward} >"), font::SMALL, theme::XP)],
        ));
    });
    let speech = speech.id();
    root.commands().entity(tap).insert(FocusRing(speech));
}

/// `text` cut after its `said`th letter.
fn cut(text: &str, said: usize) -> (&str, &str) {
    text.split_at(text.char_indices().nth(said).map_or(text.len(), |(at, _)| at))
}

/// Writes the words out as they are said, while whoever says them hops.
#[allow(clippy::type_complexity)]
pub(super) fn speak(
    mut commands: Commands,
    time: Res<Time>,
    library: Res<SpriteLibrary>,
    mut guide: ResMut<CampGuide>,
    mut words: Query<&mut Words>,
    mut runs: Query<(&Run, &mut TextSpan)>,
    mut onward: Query<&mut Visibility, With<Onward>>,
    faces: Query<(Entity, &Face)>,
    mut hops: Query<&mut UiTransform, With<Hops>>,
) {
    let Some(mut words) = words.iter_mut().next().filter(|_| guide.open.is_some()) else { return };
    if words.said >= words.letters as f32 {
        return;
    }
    words.said += time.delta_secs() * LETTERS;
    if guide.whole {
        words.said = words.letters as f32;
    }
    let done = words.said >= words.letters as f32;
    for (run, mut span) in &mut runs {
        let (said, to_come) = cut(&run.text, (words.said as usize).saturating_sub(run.from));
        let shown = if run.said { said } else { to_come };
        if span.0 != shown {
            span.0 = shown.to_owned();
        }
    }
    for mut transform in &mut hops {
        let up = if done { 0.0 } else { (time.elapsed_secs() * HOP_RATE).sin().abs() * HOP };
        transform.translation.y = px(-up);
    }
    if done {
        guide.whole = true;
        for mut visibility in &mut onward {
            *visibility = Visibility::Inherited;
        }
        for (face, &Face { rest }) in &faces {
            let still = sprite_image(&library, rest, face_scale(library.body(rest)), 2.5);
            commands.entity(face).insert(still);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::newcomer;
    use super::*;

    #[test]
    fn a_line_is_cut_between_letters() {
        assert_eq!(cut("KÖZ", 2), ("KÖ", "Z"));
        assert_eq!(cut("KÖZ", 9), ("KÖZ", ""));
    }

    /// However much is said, the words lie where they will: what is still to
    /// come is there, unseen. Said to the end, they are all there and seen.
    #[test]
    fn a_line_keeps_its_place_as_it_is_said() {
        let mut app = newcomer();
        app.update();
        let texts = |app: &mut App| {
            let mut runs = app.world_mut().query::<(&Run, &TextSpan)>();
            let mut of = |said: bool| -> String {
                runs.iter(app.world())
                    .filter(|(run, _)| run.said == said)
                    .map(|(_, t)| t.0.as_str())
                    .collect()
            };
            (of(true), of(false))
        };
        let line = say(Lang::default(), Key::StoryText(0));
        let (said, to_come) = texts(&mut app);
        assert_eq!(said + &to_come, line);
        assert!(!to_come.is_empty());
        app.world_mut().resource_mut::<CampGuide>().whole = true;
        app.update();
        assert_eq!(texts(&mut app), (line, String::new()));
    }

    /// Every line fits the box in every language, by the letters a line of
    /// it holds: four under the name.
    #[test]
    fn every_line_fits_the_box() {
        let width = BOX_WIDTH - 2.0 * 26.0 - FACE - 26.0;
        let introductions = NpcId::ALL.iter().map(|&npc| Key::NpcIntroduction(npc));
        for key in (0..STORY_PAGES).map(Key::StoryText).chain(introductions) {
            for lang in Lang::ALL {
                let letters = say(lang, key).chars().count() as f32;
                assert!(letters / (width / (font::BODY * 0.55)) < 3.3, "{lang:?} {key:?}: {letters}");
            }
        }
    }
}
