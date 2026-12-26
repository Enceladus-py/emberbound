//! What the wandering goblin merchant (#558) shows over their head: the sign
//! of their ware with its price (what the hero has beside it, in red, while
//! that is too little), and what they say. No menu: the hero just walks up.

use bevy::prelude::*;
use bevy::sprite::Text2dShadow;
use emberbound_core::{
    GameState, Language, Merchant, Player, RunStats, SpriteId, SpriteLibrary, ViewAngle, layer,
};
use emberbound_domain::lexicon::{Key, Lang, fill, text, upper};
use emberbound_domain::merchant::{Errand, Ware};

use crate::theme;
use crate::widgets::in_sight;

/// Above their feet, in units up the screen: the price, the sign, the words.
const PRICE_ABOVE: f32 = 14.0;
const SIGN_ABOVE: f32 = 25.0;
const WORDS_ABOVE: f32 = 36.0;
/// Rasterised large and scaled down, as the damage numbers are.
const FONT_SIZE: f32 = 40.0;
const PRICE_SCALE: f32 = 0.22;
const WORDS_SCALE: f32 = 0.18;
/// Seconds a greeting and a thank-you stay.
const WORDS_LAST: f32 = 4.0;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Update, (hang_signs, show_signs).chain().run_if(in_state(GameState::InRun)));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Ware,
    Price,
    Words,
}

/// One thing shown over the merchant `over`.
#[derive(Component, Debug, Clone, Copy)]
struct Sign {
    over: Entity,
    part: Part,
}

/// The sign's frame for `ware`: they are drawn in the wares' order.
fn frame(ware: Ware) -> usize {
    Ware::ALL.iter().position(|each| *each == ware).unwrap_or(0)
}

fn hang_signs(
    mut commands: Commands,
    library: Res<SpriteLibrary>,
    arrived: Query<(Entity, &Merchant), Added<Merchant>>,
) {
    for (over, merchant) in &arrived {
        let hidden = || (Visibility::Hidden, DespawnOnExit(GameState::InRun));
        commands.spawn((
            Sign { over, part: Part::Ware },
            library.sprite_frame(SpriteId::MerchantWares, frame(merchant.call.ware)),
            hidden(),
        ));
        for part in [Part::Price, Part::Words] {
            commands.spawn((
                Sign { over, part },
                Text2d::default(),
                theme::text_font(FONT_SIZE),
                TextColor(theme::PARCHMENT),
                Text2dShadow { offset: Vec2::new(5.0, -5.0), color: Color::BLACK.with_alpha(0.85) },
                hidden(),
            ));
        }
    }
}

/// What the merchant says right now, if anything.
fn words(merchant: &Merchant) -> Option<Key> {
    let fresh = merchant.clock < WORDS_LAST;
    match merchant.errand {
        Errand::Waiting if merchant.refusing > 0.0 => Some(Key::MerchantRefusal),
        Errand::Waiting if fresh => Some(Key::MerchantGreeting(merchant.call.greeting)),
        Errand::Leaving { sold: true } if fresh => Some(Key::MerchantThanks),
        _ => None,
    }
}

/// The price tag: `¤45`, or `¤30/45` for a hero who has only 30.
fn price_tag(price: u64, purse: u64, lang: Lang) -> (String, Color) {
    let price_text = fill(lang, Key::GoldAmount, &[&price]);
    if purse >= price {
        (price_text, theme::XP)
    } else {
        (format!("{}/{price}", fill(lang, Key::GoldAmount, &[&purse])), theme::HEALTH)
    }
}

fn show_signs(
    mut commands: Commands,
    stats: Res<RunStats>,
    language: Res<Language>,
    merchants: Query<(&Transform, &Merchant), Without<Sign>>,
    hero: Query<&Transform, (With<Player>, Without<Sign>)>,
    mut signs: Query<(Entity, &Sign, &mut Transform, &mut Visibility, Option<(&mut Text2d, &mut TextColor)>)>,
) {
    let lang = language.0;
    let view = ViewAngle::get();
    let (rotation, squash) = view.camera();
    for (entity, sign, mut transform, mut visibility, label) in &mut signs {
        let Ok((at, merchant)) = merchants.get(sign.over) else {
            commands.entity(entity).despawn();
            continue;
        };
        let selling = !matches!(merchant.errand, Errand::Leaving { .. });
        let said = words(merchant);
        let (above, scale, shown) = match sign.part {
            Part::Ware => (SIGN_ABOVE, 1.0, selling),
            Part::Price => (PRICE_ABOVE, PRICE_SCALE, selling),
            Part::Words => (WORDS_ABOVE, WORDS_SCALE, said.is_some()),
        };
        let mut at = at.translation.truncate();
        if let (Part::Words, Ok(hero)) = (sign.part, hero.single()) {
            at = in_sight(view, hero.translation.truncate(), at, WORDS_ABOVE);
        }
        let over = at + view.to_ground(Vec2::Y * above);
        *transform = Transform { translation: over.extend(layer::FX + 1.0), rotation, scale: squash * scale };
        visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        let Some((mut line, mut color)) = label else { continue };
        let (new, tint) = match (sign.part, said) {
            (Part::Price, _) => price_tag(merchant.call.price, stats.purse(), lang),
            (_, Some(key)) => (upper(lang, text(lang, key)), theme::PARCHMENT),
            _ => continue,
        };
        // Laid out again only when it changes.
        if line.0 != new {
            line.0 = new;
        }
        color.set_if_neq(TextColor(tint));
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::merchant::{Call, Visit};

    use super::*;

    fn shown(app: &mut App) -> Vec<String> {
        let mut signs = app.world_mut().query::<(&Visibility, &Text2d, &Sign)>();
        signs
            .iter(app.world())
            .filter(|(visibility, ..)| **visibility != Visibility::Hidden)
            .map(|(_, text, _)| text.0.clone())
            .collect()
    }

    #[test]
    fn the_sign_shows_the_price_and_what_they_say_and_goes_with_them() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, plugin));
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        app.world_mut().resource_mut::<RunStats>().kills = 30;
        let visit = Visit::new(Call { at: 0.0, ware: Ware::Reroll, price: 60, greeting: 1 });
        let merchant = app.world_mut().spawn((Transform::default(), Merchant(visit))).id();
        app.update();
        assert_eq!(shown(&mut app), ["¤30/60"]);

        app.world_mut().get_mut::<Merchant>(merchant).unwrap().errand = Errand::Waiting;
        app.world_mut().resource_mut::<RunStats>().kills = 60;
        app.update();
        assert_eq!(shown(&mut app), ["¤60", "I COUNT IN THREES, FRIEND!"]);

        app.world_mut().get_mut::<Merchant>(merchant).unwrap().errand = Errand::Leaving { sold: true };
        app.update();
        assert_eq!(shown(&mut app), ["TWO, TWO, TWO. DONE!"], "nothing left to sell");

        app.world_mut().despawn(merchant);
        app.update();
        assert_eq!(app.world_mut().query::<&Sign>().iter(app.world()).count(), 0);
    }
}
