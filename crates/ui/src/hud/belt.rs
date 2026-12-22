//! The run's potions (#421), a small row under the hero's bars: what is in the
//! belt works by itself, so these only show it. A healing draught drunk or a
//! shield broken goes dark, with a flash as it does.

use bevy::prelude::*;
use emberbound_core::{GameState, PotionEffects, RunBelt, SpriteLibrary};
use emberbound_domain::potions::BELT_SLOTS;

use crate::potions::look;
use crate::theme;
use crate::widgets::ui_icon;

/// How large each picture is drawn (its art is 16 pixels), how dark a spent
/// one is, and how long it flashes as it is spent.
const SCALE: f32 = 1.5;
const SPENT: f32 = 0.22;
const FLASH_SECONDS: f32 = 0.5;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (fill, show_belt).chain().run_if(in_state(GameState::InRun)));
}

/// The row, which [`fill`] fills with the belt's potions; empty without any.
#[derive(Component, Debug)]
pub(super) struct BeltRow;

/// The potion in a belt slot, whether it was still working when last looked
/// at, and the seconds of its flash left.
#[derive(Component, Debug)]
struct Pip {
    slot: usize,
    working: bool,
    flash: f32,
}

fn fill(
    mut commands: Commands,
    rows: Query<Entity, Added<BeltRow>>,
    belt: Res<RunBelt>,
    library: Res<SpriteLibrary>,
) {
    for row in &rows {
        commands.entity(row).with_children(|row| {
            for slot in 0..BELT_SLOTS {
                let Some(potion) = belt.get(slot) else { continue };
                let (icon, tint) = look(potion);
                row.spawn((Pip { slot, working: true, flash: 0.0 }, ui_icon(&library, icon, SCALE, tint)));
            }
        });
    }
}

fn show_belt(
    time: Res<Time>,
    belt: Res<RunBelt>,
    effects: Res<PotionEffects>,
    mut pips: Query<(&mut Pip, &mut ImageNode)>,
) {
    for (mut pip, mut image) in &mut pips {
        let Some(potion) = belt.get(pip.slot) else { continue };
        let working = effects.working(&belt, pip.slot);
        if pip.working && !working {
            pip.flash = FLASH_SECONDS;
        }
        if pip.working != working {
            pip.working = working;
        }
        if pip.flash > 0.0 {
            pip.flash = (pip.flash - time.delta_secs()).max(0.0);
        }
        let tint = look(potion).1;
        let wanted = if pip.flash > 0.0 {
            theme::PARCHMENT
        } else if working {
            tint
        } else {
            tint.with_alpha(SPENT)
        };
        if image.color != wanted {
            image.color = wanted;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_domain::potions::{Belt, BeltEffects, PotionId, PotionTable};

    use super::*;

    /// Every potion in the belt is shown, and goes dark once spent. (Showing
    /// a full belt once crashed the run as it started.)
    #[test]
    fn a_full_belt_shows_and_a_spent_potion_goes_dark() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(emberbound_core::CorePlugin)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs(
                1,
            )))
            .add_systems(Update, (fill, show_belt).chain());
        let belt = Belt::of([PotionId::EmberShield, PotionId::FuryFlask, PotionId::HealingDraught]);
        app.world_mut().resource_mut::<RunBelt>().0 = belt;
        app.world_mut().resource_mut::<PotionEffects>().0 =
            BeltEffects::of(&belt, &PotionTable::shipped(), 100.0);
        app.world_mut().spawn((BeltRow, Node::default()));
        let alphas = |app: &mut App| {
            let mut pips = app.world_mut().query::<(&Pip, &ImageNode)>();
            let mut seen: Vec<_> =
                pips.iter(app.world()).map(|(pip, image)| (pip.slot, image.color.alpha())).collect();
            seen.sort_by_key(|&(slot, _)| slot);
            seen
        };
        app.update();
        assert_eq!(alphas(&mut app), [(0, 1.0), (1, 1.0), (2, 1.0)]);
        app.world_mut().resource_mut::<PotionEffects>().shield = 0.0;
        app.update();
        app.update();
        app.update();
        assert_eq!(alphas(&mut app), [(0, SPENT), (1, 1.0), (2, 1.0)]);
    }
}
