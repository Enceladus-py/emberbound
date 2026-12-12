//! The dragon companion's badge under the hero's portrait: a small round
//! window with the dragon in it, one pip lit for each growth stage
//! reached, and a warm pulse of its rim when it grows.
//!
//! Presentation only: works the stage out from the hero's level the same
//! way the companion does ([`GrowthStage::for_hero`]) and changes nothing
//! in the run.

use bevy::prelude::*;
use emberbound_core::{GameState, HeroState, SpriteLibrary, companion_sprite};
use emberbound_domain::companion::GrowthStage;
use emberbound_domain::profile::DragonId;

use crate::theme;
use crate::widgets::tinted_sprite_image;

/// Side of the round window, in design pixels.
const BADGE: f32 = 44.0;
/// Seconds the rim glows after the dragon grows.
const GROW_GLOW_SECONDS: f32 = 1.2;
/// Frames a second the dragon flaps at in its window.
const BADGE_FPS: f32 = 6.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, update_badge.run_if(in_state(GameState::InRun)));
}

/// The round window, and the stage it shows.
#[derive(Component, Debug)]
struct Badge {
    dragon: DragonId,
    stage: GrowthStage,
    glow: f32,
}

/// One growth stage's pip, lit once it is reached.
#[derive(Component, Debug)]
struct Pip(usize);

/// How many stages `stage` has reached, counting the first.
pub(crate) fn stages_reached(stage: GrowthStage) -> usize {
    match stage {
        GrowthStage::Hatchling => 1,
        GrowthStage::Fledgling => 2,
        GrowthStage::Drake => 3,
    }
}

/// The dragon at `stage`, scaled to sit inside the window.
fn figure(library: &SpriteLibrary, dragon: DragonId, stage: GrowthStage) -> impl Bundle + use<> {
    let id = companion_sprite(dragon, stage);
    let scale = (BADGE - 10.0) / library.size(id).max_element().max(1.0);
    (tinted_sprite_image(library, id, scale, BADGE_FPS, Color::WHITE), Pickable::IGNORE)
}

pub(super) fn badge(library: &SpriteLibrary, hero: &HeroState) -> impl Bundle + use<> {
    let stage = GrowthStage::for_hero(hero.hero, hero.progress.level());
    let pip = |index: usize| {
        (
            Pip(index),
            Pickable::IGNORE,
            Node { width: px(6), height: px(6), border_radius: BorderRadius::MAX, ..default() },
            BackgroundColor(theme::PANEL_BORDER),
        )
    };
    (
        Pickable::IGNORE,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4),
            ..default()
        },
        children![
            (
                Badge { dragon: hero.dragon, stage, glow: 0.0 },
                Pickable::IGNORE,
                Node {
                    width: px(BADGE),
                    height: px(BADGE),
                    border: px(2).all(),
                    border_radius: BorderRadius::MAX,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(theme::NIGHT.with_alpha(0.6)),
                BorderColor::all(theme::PANEL_BORDER),
                children![figure(library, hero.dragon, stage)],
            ),
            (Pickable::IGNORE, Node { column_gap: px(4), ..default() }, children![pip(0), pip(1), pip(2)],),
        ],
    )
}

fn update_badge(
    mut commands: Commands,
    time: Res<Time>,
    hero: Res<HeroState>,
    library: Res<SpriteLibrary>,
    mut badges: Query<(Entity, &mut Badge, &mut BorderColor)>,
    mut pips: Query<(&Pip, &mut BackgroundColor), Without<Badge>>,
) {
    let stage = GrowthStage::for_hero(hero.hero, hero.progress.level());
    for (entity, mut badge, mut rim) in &mut badges {
        if badge.stage != stage || badge.dragon != hero.dragon {
            // A new stage (or, on a new run, another dragon): a new figure.
            if badge.stage < stage && badge.dragon == hero.dragon {
                badge.glow = GROW_GLOW_SECONDS;
            }
            badge.stage = stage;
            badge.dragon = hero.dragon;
            commands.entity(entity).despawn_related::<Children>();
            commands.entity(entity).with_child(figure(&library, hero.dragon, stage));
        }
        if badge.glow > 0.0 {
            badge.glow = (badge.glow - time.delta_secs()).max(0.0);
        }
        let heat = badge.glow / GROW_GLOW_SECONDS;
        let wanted = theme::PANEL_BORDER.mix(&theme::EMBER, heat);
        if rim.top != wanted {
            rim.set_all(wanted);
        }
    }
    let reached = stages_reached(stage);
    for (pip, mut fill) in &mut pips {
        let wanted = if pip.0 < reached { theme::EMBER } else { theme::PANEL_BORDER };
        if fill.0 != wanted {
            fill.0 = wanted;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_stage_lights_one_more_pip() {
        assert_eq!(stages_reached(GrowthStage::Hatchling), 1);
        assert_eq!(stages_reached(GrowthStage::Fledgling), 2);
        assert_eq!(stages_reached(GrowthStage::Drake), 3);
    }
}
