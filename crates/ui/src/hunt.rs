//! What the hunt (#567) shows on the field: each lair's den, its ring of
//! stones while it is worth a visit, the morsel its guards leave with what it
//! would make of the dragon friend's breath, and a mote round the dragon for
//! each power it holds. Presentation only: the lairs are `RunStats::hunt`'s.

use std::f32::consts::TAU;

use bevy::color::Mix as _;
use bevy::prelude::*;
use bevy::sprite::Text2dShadow;
use emberbound_core::{
    Companion, GameState, Language, Player, RunStats, SpriteId, SpriteLibrary, Tuning, ViewAngle, layer,
    meal_tint,
};
use emberbound_domain::hunt::{Hunt, HuntRules, Lair, LairState, Mix};
use emberbound_domain::lexicon::{Key, Lang, fill, text, upper};
use emberbound_domain::world::WorldMap;

use crate::theme;

/// How far up the screen the den stands behind its morsel, in units.
const DEN_BEHIND: f32 = 14.0;
/// Stones in a lair's ring.
const STONES: usize = 16;
const MORSEL_FPS: f32 = 5.0;
/// The bites a morsel is eaten in, and how much of it each takes.
const BITES: f32 = 3.0;
const BITE: f32 = 0.2;
/// Above the morsel, in units up the screen: what it is called, what it does
/// and what it would put out. Clear of the den behind it.
const NAME_ABOVE: f32 = 44.0;
const DOES_ABOVE: f32 = 37.0;
const LOSES_ABOVE: f32 = 31.5;
/// Rasterised large and scaled down, as the damage numbers are.
const FONT_SIZE: f32 = 40.0;
const NAME_SCALE: f32 = 0.18;
const LINE_SCALE: f32 = 0.12;
/// The motes round the dragon: how far out, how high, and turns a second.
const MOTE_OUT: f32 = 13.0;
const MOTE_TURNS: f32 = 0.45;
/// The most powers drawn round the dragon.
const MOTES: usize = 4;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::InRun), spawn_parts).add_systems(
        Update,
        (show_lairs, nibble, show_label, circle_motes).run_if(in_state(GameState::InRun)),
    );
}

/// One sprite of a lair.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
struct LairMark {
    sprite: SpriteId,
    at: Vec2,
    /// The frame it shows, or `None` to loop through them all.
    frame: Option<usize>,
    tint: Color,
}

/// A line over the nearest morsel.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Label {
    Name,
    Does,
    Loses,
}

/// The mote of the power at this index of `Hunt::held`.
#[derive(Component, Debug, Clone, Copy)]
struct Mote(usize);

fn middle(lair: &Lair) -> Vec2 {
    WorldMap::tile_center(lair.at.0, lair.at.1).into()
}

fn marks(hunt: &Hunt, rules: &HuntRules) -> Vec<LairMark> {
    let mut marks = Vec::new();
    let behind = ViewAngle::get().to_ground(Vec2::Y * DEN_BEHIND);
    for lair in &hunt.lairs {
        let (at, tint) = (middle(lair), meal_tint(lair.meal));
        let roused = lair.state == LairState::Roused;
        marks.push(LairMark {
            sprite: SpriteId::Lair,
            at: at + behind,
            frame: Some(usize::from(roused)),
            tint: Color::WHITE,
        });
        if matches!(lair.state, LairState::Ready { .. }) {
            // Lighter, so that its shape stays.
            let tint = tint.mix(&Color::WHITE, 0.3);
            marks.push(LairMark { sprite: SpriteId::Morsel, at, frame: None, tint });
        }
        let awaits = lair.state == LairState::Quiet && !hunt.held.contains(&lair.meal);
        if roused || awaits {
            marks.extend((0..STONES).map(|stone| LairMark {
                sprite: SpriteId::ShrineStone,
                at: at + Vec2::from_angle(TAU * stone as f32 / STONES as f32) * rules.radius,
                frame: Some(usize::from(roused)),
                tint,
            }));
        }
    }
    marks
}

/// Draws what changed about the lairs. What stays is left alone: drawn anew,
/// a den would blink, as the 3D view shows a sprite only a frame later.
fn show_lairs(
    mut commands: Commands,
    stats: Res<RunStats>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    shown: Query<(Entity, &LairMark)>,
) {
    let mut wanted = marks(&stats.hunt, &tuning.hunt);
    for (entity, mark) in &shown {
        match wanted.iter().position(|other| other == mark) {
            Some(index) => {
                wanted.swap_remove(index);
            }
            None => commands.entity(entity).despawn(),
        }
    }
    for mark in wanted {
        let place = (
            Transform::from_translation(mark.at.extend(layer::PICKUP)),
            mark,
            DespawnOnExit(GameState::InRun),
        );
        match mark.frame {
            None => {
                let (mut sprite, animation) = library.animated(mark.sprite, MORSEL_FPS);
                sprite.color = mark.tint;
                commands.spawn((sprite, animation, place));
            }
            Some(frame) => {
                let mut sprite = library.sprite_frame(mark.sprite, frame);
                sprite.color = mark.tint;
                commands.spawn((sprite, place));
            }
        }
    }
}

/// What is left of a morsel after `eaten` of it (0 to 1): a piece less with
/// each bite the dragon takes.
fn left_of(eaten: f32) -> f32 {
    1.0 - (eaten.clamp(0.0, 1.0) * BITES).floor() * BITE
}

/// Makes the morsel smaller as the dragon eats it.
fn nibble(stats: Res<RunStats>, tuning: Res<Tuning>, mut marks: Query<(&LairMark, &mut Transform)>) {
    for (mark, mut transform) in marks.iter_mut().filter(|(mark, _)| mark.sprite == SpriteId::Morsel) {
        let eaten = stats.hunt.lairs.iter().find_map(|lair| match lair.state {
            LairState::Ready { beside } if middle(lair) == mark.at => Some(beside / tuning.hunt.stand),
            _ => None,
        });
        let scale = Vec2::splat(left_of(eaten.unwrap_or(0.0))).extend(1.0);
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

fn spawn_parts(mut commands: Commands, library: Res<SpriteLibrary>) {
    let hidden = || (Visibility::Hidden, DespawnOnExit(GameState::InRun));
    for label in [Label::Name, Label::Does, Label::Loses] {
        commands.spawn((
            label,
            Text2d::default(),
            theme::text_font(FONT_SIZE),
            TextColor(theme::PARCHMENT),
            Text2dShadow { offset: Vec2::new(5.0, -5.0), color: Color::BLACK.with_alpha(0.85) },
            hidden(),
        ));
    }
    for index in 0..MOTES {
        commands.spawn((Mote(index), library.sprite_frame(SpriteId::Spark, 0), hidden()));
    }
}

/// What a morsel's label tells.
#[derive(Debug, PartialEq)]
struct Offer {
    name: String,
    does: String,
    loses: Option<String>,
}

/// What eating at `lair` would give, and the power it would put out: the mix
/// it would make is told in place of its own power.
fn offer(hunt: &Hunt, lair: &Lair, rules: &HuntRules, lang: Lang) -> Offer {
    let lost = hunt.makes_room(rules).filter(|_| !hunt.held.contains(&lair.meal));
    let mut held: Vec<_> = hunt.held.iter().copied().filter(|&meal| Some(meal) != lost).collect();
    held.push(lair.meal);
    let mix = Mix::of(&held).filter(|mix| mix.meals().contains(&lair.meal)).last();
    let (name, tells) = match mix {
        Some(mix) => (Key::MixName(mix), Key::MixPower(mix)),
        None => (Key::MealName(lair.meal), Key::MealPower(lair.meal)),
    };
    let loses = lost.map(|meal| fill(lang, Key::MorselReplaces, &[&text(lang, Key::MealName(meal))]));
    Offer {
        name: upper(lang, text(lang, name)),
        does: upper(lang, text(lang, tells)),
        loses: loses.map(|line| upper(lang, &line)),
    }
}

fn show_label(
    stats: Res<RunStats>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    hero: Query<&Transform, (With<Player>, Without<Label>)>,
    mut labels: Query<(&Label, &mut Transform, &mut Visibility, &mut Text2d)>,
) {
    let near = hero.single().ok().and_then(|hero| {
        let hero = hero.translation.truncate();
        stats.hunt.lairs.iter().find(|lair| {
            matches!(lair.state, LairState::Ready { .. }) && middle(lair).distance(hero) <= tuning.hunt.radius
        })
    });
    let told = near.map(|lair| (middle(lair), offer(&stats.hunt, lair, &tuning.hunt, language.0)));
    let view = ViewAngle::get();
    let (rotation, squash) = view.camera();
    for (label, mut transform, mut visibility, mut line) in &mut labels {
        let said = told.as_ref().and_then(|(at, offer)| match label {
            Label::Name => Some((*at, &offer.name, NAME_ABOVE, NAME_SCALE)),
            Label::Does => Some((*at, &offer.does, DOES_ABOVE, LINE_SCALE)),
            Label::Loses => offer.loses.as_ref().map(|loses| (*at, loses, LOSES_ABOVE, LINE_SCALE)),
        });
        let Some((at, words, above, scale)) = said else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let over = at + view.to_ground(Vec2::Y * above);
        *transform = Transform { translation: over.extend(layer::FX + 1.0), rotation, scale: squash * scale };
        // Laid out again only when it changes.
        if line.0 != *words {
            line.0.clone_from(words);
        }
    }
}

/// Keeps a mote circling the dragon for each power it holds.
fn circle_motes(
    time: Res<Time>,
    stats: Res<RunStats>,
    dragon: Query<&Transform, (With<Companion>, Without<Mote>)>,
    mut motes: Query<(&Mote, &mut Transform, &mut Visibility, &mut Sprite)>,
) {
    let Ok(dragon) = dragon.single() else { return };
    let held = &stats.hunt.held;
    for (&Mote(index), mut transform, mut visibility, mut sprite) in &mut motes {
        let Some(&meal) = held.get(index) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let turn = TAU * (time.elapsed_secs() * MOTE_TURNS + index as f32 / held.len() as f32);
        let at = dragon.translation.truncate() + Vec2::from_angle(turn) * MOTE_OUT;
        transform.translation = at.extend(dragon.translation.z + 0.1);
        let tint = meal_tint(meal);
        if sprite.color != tint {
            sprite.color = tint;
        }
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::hunt::Meal;

    use super::*;

    fn lair(meal: Meal, state: LairState) -> Lair {
        Lair { meal, at: (4, 5), state }
    }

    #[test]
    fn a_lair_shows_its_ring_while_worth_a_visit_and_its_morsel_once_won() {
        let rules = HuntRules::shipped();
        let count = |state, held: Vec<Meal>, sprite| {
            let hunt = Hunt { lairs: vec![lair(Meal::Bat, state)], held, ..Hunt::default() };
            marks(&hunt, &rules).iter().filter(|mark| mark.sprite == sprite).count()
        };
        assert_eq!(count(LairState::Quiet, vec![], SpriteId::ShrineStone), STONES);
        assert_eq!(count(LairState::Quiet, vec![Meal::Bat], SpriteId::ShrineStone), 0, "held already");
        assert_eq!(count(LairState::Bare { left: 3.0 }, vec![], SpriteId::ShrineStone), 0);
        assert_eq!(count(LairState::Bare { left: 3.0 }, vec![], SpriteId::Lair), 1, "the den stays");
        assert_eq!(count(LairState::Ready { beside: 0.0 }, vec![], SpriteId::Morsel), 1);
        assert_eq!(count(LairState::Roused, vec![], SpriteId::Morsel), 0);
    }

    #[test]
    fn a_morsel_tells_the_mix_it_would_make_and_the_power_it_would_put_out() {
        let rules = HuntRules::shipped();
        let ready = lair(Meal::Wyrmling, LairState::Ready { beside: 0.0 });
        let told = |held: Vec<Meal>| offer(&Hunt { held, ..default() }, &ready, &rules, Lang::En);
        let first = told(vec![]);
        assert_eq!((&*first.name, &*first.does), ("ELDER BREATH", "BIGGER, HARDER SHOTS"));
        assert_eq!(first.loses, None);
        assert_eq!(told(vec![Meal::Slime]).name, "MOLTEN RAIN");
        let third = told(vec![Meal::Slime, Meal::Bat]);
        assert_eq!(third.name, "DUSK CURSE");
        assert_eq!(third.loses.as_deref(), Some("INSTEAD OF: SPLITTING BREATH"));
    }

    #[test]
    fn the_den_stays_up_as_the_morsel_goes() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(emberbound_core::CorePlugin)
            .add_systems(Update, show_lairs);
        let mut drawn = |state| {
            app.world_mut().resource_mut::<RunStats>().hunt.lairs = vec![lair(Meal::Bat, state)];
            app.update();
            let mut marks: Vec<(Entity, SpriteId)> = app
                .world_mut()
                .query::<(Entity, &LairMark)>()
                .iter(app.world())
                .map(|(e, m)| (e, m.sprite))
                .collect();
            marks.sort_by_key(|(_, sprite)| *sprite != SpriteId::Lair);
            marks
        };
        let before = drawn(LairState::Ready { beside: 0.5 });
        let after = drawn(LairState::Bare { left: 9.0 });
        assert_eq!((before.len(), after.len()), (2, 1));
        assert_eq!(before[0], after[0], "the same den, not a new one");
    }
}
