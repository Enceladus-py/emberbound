//! Play-testing shortcuts, compiled only with `--features cheats`.
//!
//! * `G` - grant a pile of embers (levels up)
//! * `H` - smite every lesser monster on the map
//! * `N` - smite the elder dragon
//! * `T` - fill the hero's health
//! * `B` - take the next boon in catalogue order (announced on screen)
//! * `X` - stress scenario: a horde of [`STRESS_HORDE`] monsters around the
//!   hero plus a late-run set of boons. Pair it with `?debug` (or
//!   `EMBERBOUND_DEBUG=1`) for the frame-time report in `diagnostics`.

use bevy::prelude::*;
use emberbound_core::{
    Announce, Armor, DamageRequest, Dragon, GameSet, Health, HeroState, Language, Monster, Player,
    SpawnHorde, XpCollected,
};
use emberbound_domain::boons::Boon;
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::lexicon::{Key, text};

/// Monsters the stress scenario adds at once.
const STRESS_HORDE: u32 = 300;
/// Boons the stress scenario grants: a late run's worth, cycling the catalogue.
const STRESS_BOONS: usize = 12;

pub struct CheatsPlugin;

impl Plugin for CheatsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (cheat, bless, stress).in_set(GameSet::Input));
    }
}

fn cheat(
    keys: Res<ButtonInput<KeyCode>>,
    monsters: Query<(Entity, &Transform), With<Monster>>,
    dragons: Query<(Entity, &Transform), With<Dragon>>,
    mut hero: Query<&mut Health, With<Player>>,
    mut xp: MessageWriter<XpCollected>,
    mut damage: MessageWriter<DamageRequest>,
) {
    if keys.just_pressed(KeyCode::KeyG) {
        xp.write(XpCollected { amount: 40 });
    }
    let smite = AttackProfile::flat(99_999.0, 0.0);
    if keys.just_pressed(KeyCode::KeyH) {
        for (target, transform) in &monsters {
            damage.write(DamageRequest { target, attack: smite, origin: transform.translation.truncate() });
        }
    }
    if keys.just_pressed(KeyCode::KeyN) {
        for (target, transform) in &dragons {
            damage.write(DamageRequest { target, attack: smite, origin: transform.translation.truncate() });
        }
    }
    if keys.just_pressed(KeyCode::KeyT)
        && let Ok(mut health) = hero.single_mut()
    {
        health.heal(99_999.0);
    }
}

/// Walks through the boon catalogue one key press at a time.
fn bless(
    keys: Res<ButtonInput<KeyCode>>,
    mut next: Local<usize>,
    mut hero: ResMut<HeroState>,
    mut player: Query<(&mut Health, &mut Armor), With<Player>>,
    mut announce: MessageWriter<Announce>,
    language: Res<Language>,
) {
    if !keys.just_pressed(KeyCode::KeyB) {
        return;
    }
    let boon = Boon::ALL[*next % Boon::ALL.len()];
    *next += 1;
    grant(boon, &mut hero, &mut player);
    let lang = language.0;
    announce.write(Announce {
        title: text(lang, Key::BoonTitle(boon)).into(),
        subtitle: text(lang, Key::BoonDescription(boon)).into(),
    });
}

/// Applies `boon` to the hero's stats and their health and armour.
fn grant(boon: Boon, hero: &mut HeroState, player: &mut Query<(&mut Health, &mut Armor), With<Player>>) {
    hero.stats.apply(boon);
    if let Ok((mut health, mut armor)) = player.single_mut() {
        health.set_max(hero.stats.max_health);
        armor.0 = hero.stats.armor;
    }
}

/// The stress scenario: crowds, projectiles and effects as a long run
/// would have them, all at once.
fn stress(
    keys: Res<ButtonInput<KeyCode>>,
    mut hero: ResMut<HeroState>,
    mut player: Query<(&mut Health, &mut Armor), With<Player>>,
    mut horde: MessageWriter<SpawnHorde>,
) {
    if !keys.just_pressed(KeyCode::KeyX) {
        return;
    }
    for boon in Boon::ALL.into_iter().cycle().take(STRESS_BOONS) {
        grant(boon, &mut hero, &mut player);
    }
    horde.write(SpawnHorde { count: STRESS_HORDE });
}
