//! The dragon companion's badge under the hero's portrait: a small round
//! window with the dragon in it, one pip lit for each growth stage
//! reached, and a warm pulse of its rim when it grows. Around the window,
//! a ring fills clockwise as the dragon's next breath charges, turns gold
//! once it is ready, and flashes when the dragon breathes (#66).
//!
//! Presentation only: works the stage out from the hero's level the same
//! way the companion does ([`Growth::stage_for`]), reads the charge
//! from [`DragonCharge`] and changes nothing in the run.

use bevy::prelude::*;
use emberbound_core::{
    DragonCharge, GameState, HeroState, PlayerProfile, RunStats, SpriteId, SpriteLibrary, Tuning,
    companion_sprite, meal_tint,
};
use emberbound_domain::companion::{Growth, GrowthStage};
use emberbound_domain::profile::DragonId;
use emberbound_pixelart::{CHARGE_RING_FRAMES, charge_ring_frame};

use crate::theme;
use crate::widgets::tinted_sprite_image;

/// Side of the round window, in design pixels.
const BADGE: f32 = 44.0;
/// Side of the charge ring around it: the ring's own 48 pixels.
const RING: f32 = 48.0;
/// Seconds the rim glows after the dragon grows.
const GROW_GLOW_SECONDS: f32 = 1.2;
/// Seconds the ring flashes for after the dragon breathes.
const BREATH_FLASH_SECONDS: f32 = 0.3;
/// Frames a second the dragon flaps at in its window.
const BADGE_FPS: f32 = 6.0;

pub(super) fn plugin(app: &mut App) {
    // The combat view plugin fills it; also here so the HUD never waits on it.
    app.init_resource::<DragonCharge>().add_systems(
        Update,
        (update_badge, update_charge_ring, show_meals).run_if(in_state(GameState::InRun)),
    );
}

/// The ring around the window, and what it remembers of the breaths.
#[derive(Component, Debug, Default)]
pub(crate) struct ChargeRing {
    /// The breaths counted when last looked, `None` before the first look.
    breaths: Option<u32>,
    /// Seconds of the breath's flash left.
    flash: f32,
}

impl ChargeRing {
    /// Follows the charge, now with `breaths` taken, over `dt` seconds. A
    /// breath flashes the ring unless the HUD keeps `still`.
    fn step(&mut self, breaths: u32, dt: f32, still: bool) {
        self.flash = (self.flash - dt).max(0.0);
        if self.breaths.is_some_and(|seen| breaths > seen) && !still {
            self.flash = BREATH_FLASH_SECONDS;
        }
        self.breaths = Some(breaths);
    }

    /// How much of the breath's flash is left, `0..=1`.
    fn heat(&self) -> f32 {
        (self.flash / BREATH_FLASH_SECONDS).clamp(0.0, 1.0)
    }
}

/// The ring's frame (`None`: nothing lit) and tint for `charge`, with
/// `heat` (`0..=1`) of a breath's flash left: the whole ring in white as
/// the dragon breathes, fading into the new charge; ember while it
/// charges, brighter while rallied; gold once the breath is ready.
pub(crate) fn ring_look(charge: &DragonCharge, heat: f32) -> (Option<usize>, Color) {
    if heat > 0.0 {
        return (Some(CHARGE_RING_FRAMES - 1), theme::PARCHMENT.with_alpha(heat));
    }
    let color = if charge.charged >= 1.0 {
        theme::XP
    } else if charge.rallied {
        theme::EMBER.lighter(0.08)
    } else {
        theme::EMBER.with_alpha(0.85)
    };
    (charge_ring_frame(charge.charged), color)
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

/// The dot of the power at this index of what the dragon has eaten (#567).
#[derive(Component, Debug)]
struct MealDot(usize);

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

pub(super) fn badge(library: &SpriteLibrary, hero: &HeroState, growth: &Growth) -> impl Bundle + use<> {
    let stage = growth.stage_for(hero.hero, hero.progress.level());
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
                Pickable::IGNORE,
                Node {
                    width: px(RING),
                    height: px(RING),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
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
                    charge_ring(library),
                ],
            ),
            (Pickable::IGNORE, Node { column_gap: px(4), ..default() }, children![pip(0), pip(1), pip(2)],),
            (Pickable::IGNORE, Node { column_gap: px(4), ..default() }, children![meal_dot(0), meal_dot(1)]),
        ],
    )
}

fn meal_dot(index: usize) -> impl Bundle {
    (
        MealDot(index),
        Pickable::IGNORE,
        Node { width: px(10), height: px(10), border_radius: BorderRadius::MAX, ..default() },
        BackgroundColor(Color::NONE),
    )
}

fn show_meals(stats: Res<RunStats>, mut dots: Query<(&MealDot, &mut BackgroundColor)>) {
    for (dot, mut fill) in &mut dots {
        let wanted = stats.hunt.held.get(dot.0).map_or(Color::NONE, |&meal| meal_tint(meal));
        fill.set_if_neq(BackgroundColor(wanted));
    }
}

/// The charge ring, laid over the window's edge; hidden until it charges.
fn charge_ring(library: &SpriteLibrary) -> impl Bundle + use<> {
    (
        ChargeRing::default(),
        Pickable::IGNORE,
        ImageNode::from_atlas_image(
            library.image(SpriteId::ChargeRing),
            TextureAtlas { layout: library.layout(SpriteId::ChargeRing), index: 0 },
        )
        .with_color(theme::EMBER),
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
        Visibility::Hidden,
    )
}

fn update_charge_ring(
    time: Res<Time>,
    charge: Res<DragonCharge>,
    profile: Res<PlayerProfile>,
    mut rings: Query<(&mut ChargeRing, &mut ImageNode, &mut Visibility)>,
) {
    // Low graphics quality keeps the HUD still: no flash.
    let still = profile.settings.graphics.is_low();
    for (mut ring, mut image, mut visibility) in &mut rings {
        ring.step(charge.breaths, time.delta_secs(), still);
        let (frame, color) = ring_look(&charge, ring.heat());
        match frame {
            Some(index) => {
                visibility.set_if_neq(Visibility::Inherited);
                if let Some(atlas) = image.texture_atlas.as_mut()
                    && atlas.index != index
                {
                    atlas.index = index;
                }
                if image.color != color {
                    image.color = color;
                }
            }
            None => {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

fn update_badge(
    mut commands: Commands,
    time: Res<Time>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    mut badges: Query<(Entity, &mut Badge, &mut BorderColor)>,
    mut pips: Query<(&Pip, &mut BackgroundColor), Without<Badge>>,
) {
    let stage = tuning.companions.growth.stage_for(hero.hero, hero.progress.level());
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
    fn the_ring_fills_as_the_breath_charges_and_turns_gold_when_ready() {
        let at = |charged: f32| DragonCharge { charged, ..default() };
        assert_eq!(ring_look(&at(0.0), 0.0).0, None, "nothing lit right after a breath");
        let (half, charging) = ring_look(&at(0.5), 0.0);
        let (full, ready) = ring_look(&at(1.0), 0.0);
        assert!(half.unwrap() < full.unwrap());
        assert_eq!(full, Some(CHARGE_RING_FRAMES - 1), "closed once ready");
        assert_eq!(ready, theme::XP);
        assert_ne!(charging, ready, "charging and ready read apart");
        let rallied = ring_look(&DragonCharge { charged: 0.5, rallied: true, ..default() }, 0.0).1;
        assert_ne!(rallied, charging, "a rally shows on the ring");
    }

    #[test]
    fn a_breath_flashes_the_whole_ring_then_fades() {
        let mut ring = ChargeRing::default();
        ring.step(7, 0.016, false);
        assert_eq!(ring.heat(), 0.0, "the first look is no breath");
        ring.step(8, 0.016, false);
        assert_eq!(ring.heat(), 1.0, "a breath flashes");
        let (frame, color) = ring_look(&DragonCharge::default(), ring.heat());
        assert_eq!(frame, Some(CHARGE_RING_FRAMES - 1));
        assert_eq!(color, theme::PARCHMENT);
        for _ in 0..30 {
            ring.step(8, 0.016, false);
        }
        assert_eq!(ring.heat(), 0.0, "and fades");
        // A new run starts the count again: no flash for that.
        ring.step(0, 0.016, false);
        assert_eq!(ring.heat(), 0.0);
        ring.step(1, 0.016, true);
        assert_eq!(ring.heat(), 0.0, "a still HUD does not flash");
    }

    #[test]
    fn each_stage_lights_one_more_pip() {
        assert_eq!(stages_reached(GrowthStage::Hatchling), 1);
        assert_eq!(stages_reached(GrowthStage::Fledgling), 2);
        assert_eq!(stages_reached(GrowthStage::Drake), 3);
    }
}
