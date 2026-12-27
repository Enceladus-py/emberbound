//! The name of an item of gear (#422), a lore scroll (#548) or a ware bought
//! of the goblin merchant (#558) gathered in a fight, or the word for a
//! perfect dodge (#555) or a dragon duet (#557), rising over the hero: `+ Ember Ring` in its rarity's
//! colour. Never capped away like
//! damage numbers, but at most two at once: a newer one pushes the older up,
//! and a third drops the oldest.

use bevy::prelude::*;
use bevy::sprite::Text2dShadow;
use emberbound_core::{
    DuetStruck, GameState, GearPickedUp, Language, PerfectDodged, Player, ScrollFound, Tuning, ViewAngle,
    WareBought, layer,
};
use emberbound_domain::lexicon::{Key, Lang, fill, text, upper};
use emberbound_domain::merchant::Ware;

use crate::end_screens::gear_rarity_color;
use crate::theme;

/// Seconds a name stays.
const LIFETIME: f32 = 1.8;
/// World units it rises over its life, and between two stacked names.
const RISE: f32 = 8.0;
const LINE: f32 = 9.0;
/// Above the hero's head.
const ABOVE: f32 = 22.0;
/// Rasterised large and scaled down, as the damage numbers are.
const FONT_SIZE: f32 = 40.0;
const SCALE: f32 = 0.22;
/// Names shown at once.
const MOST: usize = 2;

pub(crate) fn plugin(app: &mut App) {
    app.add_message::<ScrollFound>().add_systems(
        Update,
        (spawn_names.run_if(not(emberbound_core::catching_up)), float_names)
            .chain()
            .run_if(in_state(GameState::InRun)),
    );
}

#[derive(Component)]
struct PickupName {
    age: f32,
    /// 0 for the newest; each newer name pushes it up a line.
    line: usize,
}

fn spawn_names(
    mut commands: Commands,
    mut picked: MessageReader<GearPickedUp>,
    mut scrolls: MessageReader<ScrollFound>,
    mut wares: MessageReader<WareBought>,
    mut dodged: MessageReader<PerfectDodged>,
    mut duets: MessageReader<DuetStruck>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    mut names: Query<(Entity, &mut PickupName)>,
) {
    // Several can come in one frame (a Lodestone's pull): only the newest
    // few are shown, each pushing the older ones up a line.
    let lang = language.0;
    let mut frame: Vec<(String, Color, Vec2)> = picked
        .read()
        .map(|found| {
            let line = format!("+ {}", text(lang, Key::GearName(found.item)));
            (line, gear_rarity_color(tuning.gear.rarity(found.item)), found.position)
        })
        .collect();
    frame.extend(scrolls.read().map(|scroll| (scroll_line(scroll, lang), theme::XP, scroll.position)));
    frame.extend(wares.read().filter_map(|bought| {
        let line = match bought.ware {
            Ware::Heal => Key::WareHeal,
            Ware::Reroll => Key::WareReroll,
            // Named as the item it turned out to be.
            Ware::Gear => return None,
        };
        Some((text(lang, line).to_owned(), theme::MOSS, bought.position))
    }));
    frame.extend(
        dodged.read().map(|dodge| (text(lang, Key::PerfectDodge).to_string(), theme::XP, dodge.position)),
    );
    frame.extend(
        duets.read().map(|duet| (text(lang, Key::DuetStruck).to_string(), theme::EMBER, duet.position)),
    );
    let new = frame.len().min(MOST);
    if new == 0 {
        return;
    }
    for (entity, mut name) in &mut names {
        name.line += new;
        if name.line >= MOST {
            commands.entity(entity).despawn();
        }
    }
    let shown = frame.len() - new;
    for (index, (line, color, position)) in frame.drain(shown..).enumerate() {
        commands.spawn((
            DespawnOnExit(GameState::InRun),
            PickupName { age: 0.0, line: new - 1 - index },
            Text2d::new(upper(lang, &line)),
            theme::text_font(FONT_SIZE),
            TextColor(color),
            Text2dShadow { offset: Vec2::new(5.0, -5.0), color: Color::BLACK.with_alpha(0.85) },
            Transform::from_translation(position.extend(layer::FX + 2.0)),
        ));
    }
}

/// A scroll's title, or what a spare one pays.
fn scroll_line(scroll: &ScrollFound, lang: Lang) -> String {
    match scroll.found {
        Ok(id) => fill(lang, Key::ScrollPicked, &[&text(lang, Key::ScrollTitle(id))]),
        Err(gold) => fill(lang, Key::ScrollSpare, &[&gold]),
    }
}

fn float_names(
    time: Res<Time>,
    mut commands: Commands,
    hero: Query<&Transform, (With<Player>, Without<PickupName>)>,
    mut names: Query<(Entity, &mut PickupName, &mut Transform, &mut TextColor, &mut Text2dShadow)>,
) {
    let Ok(hero) = hero.single() else { return };
    let over = hero.translation.truncate();
    let (rotation, squash) = ViewAngle::get().camera();
    for (entity, mut name, mut transform, mut color, mut shadow) in &mut names {
        name.age += time.delta_secs();
        let t = name.age / LIFETIME;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let rise = ABOVE + RISE * t + LINE * name.line as f32;
        let at = over + ViewAngle::get().to_ground(Vec2::Y * rise);
        *transform = Transform { translation: at.extend(layer::FX + 2.0), rotation, scale: squash * SCALE };
        let alpha = (1.0 - (t - 0.7).max(0.0) / 0.3).clamp(0.0, 1.0);
        color.0.set_alpha(alpha);
        shadow.color.set_alpha(0.85 * alpha);
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::gear::GearId;

    use super::*;

    #[test]
    fn at_most_two_names_show_and_each_reads_its_item() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, plugin));
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        for item in [GearId::EmberRing, GearId::SwiftBoots, GearId::PhoenixAmulet] {
            app.world_mut().write_message(GearPickedUp { item, position: Vec2::ZERO });
            app.update();
        }
        let mut names = app.world_mut().query_filtered::<&Text2d, With<PickupName>>();
        let shown: Vec<String> = names.iter(app.world()).map(|text| text.0.clone()).collect();
        assert_eq!(shown.len(), 2, "{shown:?}");
        assert!(
            shown.contains(&"+ PHOENIX AMULET".to_owned()) && shown.contains(&"+ SWIFT BOOTS".to_owned())
        );
    }
}
