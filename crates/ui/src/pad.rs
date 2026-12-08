//! The on-screen controls for touch players: a thumb-stick that appears
//! under the left thumb, an attack stick that appears under the right finger
//! (hold to attack, slide away from its centre to aim), both staying where
//! the finger landed, and the special-move button. Drawn from core's
//! [`TouchPad`] and [`PadLayout`], the same layout the input adapter
//! hit-tests against, so every button is exactly where it is drawn.
//!
//! Everything is pixel art from the sprite library, tinted: rings for the
//! stick bases and buttons, knobs for the sticks. The attack button shows
//! the weapon in hand and the special button the hero's signature move.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{
    AIM_DEAD_ZONE, DashCooldown, GameState, HeroState, InputMode, PadLayout, Player, PlayerProfile, RunPhase,
    RunSetup, SpriteId, SpriteLibrary, TouchPad, Tuning,
};
use emberbound_domain::roster::{Signature, WeaponId, WeaponPattern};
use emberbound_pixelart::PadGlyph;

use crate::theme;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::InRun), spawn_pad.in_set(RunSetup::Spawn))
        .add_systems(Update, (show_pad, place_pad, show_icons).chain().run_if(in_state(GameState::InRun)));
}

/// Share of a button an icon covers.
const ICON_SHARE: f32 = 56.0;

/// The icon on the attack button for a weapon. Weapons without an icon of
/// their own yet show their pattern's.
pub(crate) fn attack_glyph(weapon: WeaponId) -> PadGlyph {
    match weapon {
        WeaponId::Greatsword => PadGlyph::Greatsword,
        WeaponId::Crossbow => PadGlyph::Crossbow,
        WeaponId::Glaive => PadGlyph::Glaive,
        WeaponId::EmberStaff => PadGlyph::EmberStaff,
        WeaponId::FlameTome => PadGlyph::FlameTome,
        WeaponId::MeteorRod => PadGlyph::MeteorRod,
        WeaponId::TwinDaggers => PadGlyph::TwinDaggers,
        WeaponId::ShieldMace => PadGlyph::ShieldMace,
        WeaponId::BoneStaff => PadGlyph::BoneStaff,
        WeaponId::DragonWhistle => PadGlyph::DragonWhistle,
        WeaponId::ChainFlail => PadGlyph::ChainFlail,
        WeaponId::Warhammer => PadGlyph::Warhammer,
        WeaponId::Halberd => PadGlyph::Halberd,
        WeaponId::Katana => PadGlyph::Katana,
        WeaponId::ThrowingKnives => PadGlyph::ThrowingKnives,
        _ => match weapon.pattern() {
            WeaponPattern::Thrust => PadGlyph::Spear,
            WeaponPattern::Projectile => PadGlyph::Bow,
            _ => PadGlyph::Sword,
        },
    }
}

/// The icon on the special button for a signature move.
pub(crate) fn signature_glyph(signature: Signature) -> PadGlyph {
    match signature {
        Signature::Dash => PadGlyph::Dash,
        Signature::Shadowstep => PadGlyph::Shadowstep,
        Signature::FlameNova => PadGlyph::FlameNova,
        Signature::VolleyRoll => PadGlyph::VolleyRoll,
        Signature::Bulwark => PadGlyph::Bulwark,
        Signature::Rally => PadGlyph::Rally,
    }
}

/// Which part of the pad a node draws.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum PadPart {
    StickBase,
    StickKnob,
    /// The sword: a resting button, or the base of the sword stick while a
    /// finger is down.
    Sword,
    /// The sword stick's dead zone: inside it the sword swings unaimed.
    AimRing,
    AimKnob,
    Dash,
}

#[derive(Component)]
struct PadRoot;

/// The icon inside a pad part; only the buttons show one.
#[derive(Component)]
struct PadIcon(PadPart);

fn spawn_pad(mut commands: Commands, library: Res<SpriteLibrary>) {
    let part = |part| pad_part(part, &library);
    commands.spawn((
        DespawnOnExit(GameState::InRun),
        PadRoot,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        GlobalZIndex(theme::z::PAD),
        Pickable::IGNORE,
        Visibility::Hidden,
        children![
            part(PadPart::StickBase),
            part(PadPart::StickKnob),
            part(PadPart::Sword),
            part(PadPart::AimRing),
            part(PadPart::AimKnob),
            part(PadPart::Dash),
        ],
    ));
}

/// The pixel art a part is drawn with.
fn art(part: PadPart) -> SpriteId {
    match part {
        PadPart::StickKnob | PadPart::AimKnob => SpriteId::PadKnob,
        _ => SpriteId::PadRing,
    }
}

/// A tinted pixel-art control, positioned every frame by [`place_pad`],
/// with an icon [`show_icons`] fills in on the buttons.
fn pad_part(part: PadPart, library: &SpriteLibrary) -> impl Bundle {
    (
        part,
        Node {
            position_type: PositionType::Absolute,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        ImageNode::new(library.image(art(part))).with_color(Color::NONE),
        Pickable::IGNORE,
        children![(
            PadIcon(part),
            ImageNode::from_atlas_image(
                library.image(SpriteId::PadGlyphs),
                TextureAtlas { layout: library.layout(SpriteId::PadGlyphs), index: 0 },
            ),
            Node { width: percent(ICON_SHARE), height: percent(ICON_SHARE), ..default() },
            Visibility::Hidden,
            Pickable::IGNORE,
        )],
    )
}

/// The pad shows only to touch players and only while fighting.
fn show_pad(
    mode: Res<InputMode>,
    phase: Option<Res<State<RunPhase>>>,
    mut root: Single<&mut Visibility, With<PadRoot>>,
) {
    let fighting = phase.is_some_and(|phase| *phase.get() == RunPhase::Fighting);
    let wanted =
        if *mode == InputMode::Touch && fighting { Visibility::Inherited } else { Visibility::Hidden };
    root.set_if_neq(wanted);
}

fn place_pad(
    pad: Res<TouchPad>,
    scale: Res<UiScale>,
    profile: Res<PlayerProfile>,
    window: Single<&Window, With<PrimaryWindow>>,
    dash: Query<&DashCooldown, With<Player>>,
    mut parts: Query<(&PadPart, &mut Node, &mut ImageNode), Without<PadIcon>>,
) {
    let layout = PadLayout::for_window_with(window.size(), &profile.settings);
    let dash_ready = dash.single().is_ok_and(|cooldown| cooldown.remaining <= 0.0);
    for (part, mut node, mut image) in &mut parts {
        // (The rim's opacity; the art's own inside is fainter.)
        let (center, radius, (_, border_alpha), color) = match part {
            PadPart::StickBase => match pad.stick {
                Some(stick) => (stick.origin, layout.stick_radius, (0.10, 0.45), theme::PARCHMENT),
                None => (layout.stick_home, layout.stick_radius, (0.04, 0.18), theme::PARCHMENT),
            },
            PadPart::StickKnob => match pad.stick {
                Some(stick) => (stick.knob, layout.stick_radius * 0.45, (0.35, 0.7), theme::PARCHMENT),
                None => (layout.stick_home, layout.stick_radius * 0.45, (0.08, 0.2), theme::PARCHMENT),
            },
            PadPart::Sword => match pad.aim {
                Some(aim) => (aim.origin, layout.stick_radius, (0.14, 0.6), theme::EMBER),
                None => {
                    let alpha = if pad.attack_held { (0.45, 0.9) } else { (0.16, 0.5) };
                    (layout.attack_center, layout.attack_radius, alpha, theme::EMBER)
                }
            },
            PadPart::AimRing => match pad.aim {
                Some(aim) => (aim.origin, layout.stick_radius * AIM_DEAD_ZONE, (0.0, 0.35), theme::EMBER),
                None => (layout.attack_center, 0.0, (0.0, 0.0), theme::EMBER),
            },
            PadPart::AimKnob => match pad.aim {
                Some(aim) => {
                    // Brighter once it aims, i.e. past the dead zone ring.
                    let aiming = aim.knob.distance(aim.origin) > layout.stick_radius * AIM_DEAD_ZONE;
                    let alpha = if aiming { (0.5, 0.95) } else { (0.25, 0.6) };
                    (aim.knob, layout.stick_radius * 0.45, alpha, theme::EMBER)
                }
                None => (layout.attack_center, 0.0, (0.0, 0.0), theme::EMBER),
            },
            PadPart::Dash => {
                let alpha = match (pad.dash_held, dash_ready) {
                    (true, _) => (0.45, 0.9),
                    (false, true) => (0.16, 0.55),
                    (false, false) => (0.05, 0.2),
                };
                (layout.dash_center, layout.dash_radius, alpha, theme::FROST)
            }
        };
        // Layout is in window pixels; UI values are scaled by `UiScale`.
        let (left, top, size) =
            ((center.x - radius) / scale.0, (center.y - radius) / scale.0, radius * 2.0 / scale.0);
        let wanted = (px(left), px(top), px(size));
        if (node.left, node.top, node.width) != wanted {
            node.left = wanted.0;
            node.top = wanted.1;
            node.width = wanted.2;
            node.height = wanted.2;
        }
        let tint = color.with_alpha(border_alpha);
        if image.color != tint {
            image.color = tint;
        }
    }
}

/// Puts the weapon's icon on the attack button and the signature move's on
/// the special button, dimmed while it recharges.
fn show_icons(
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    pad: Res<TouchPad>,
    dash: Query<&DashCooldown, With<Player>>,
    mut icons: Query<(&PadIcon, &mut ImageNode, &mut Visibility)>,
) {
    let (hero_id, weapon) = tuning.roster.resolve(hero.hero, hero.weapon);
    let dash_ready = dash.single().is_ok_and(|cooldown| cooldown.remaining <= 0.0);
    for (PadIcon(part), mut image, mut visibility) in &mut icons {
        let (glyph, alpha) = match part {
            // While aiming, the button is the aim stick's base; its knob is the finger.
            PadPart::Sword if pad.aim.is_none() => (Some(attack_glyph(weapon)), 0.9),
            PadPart::Dash => {
                (Some(signature_glyph(hero_id.signature())), if dash_ready { 0.9 } else { 0.35 })
            }
            _ => (None, 0.0),
        };
        visibility.set_if_neq(if glyph.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        let Some(glyph) = glyph else { continue };
        if image.texture_atlas.as_ref().is_some_and(|atlas| atlas.index != glyph as usize) {
            image.texture_atlas.as_mut().unwrap().index = glyph as usize;
        }
        let tint = Color::WHITE.with_alpha(alpha);
        if image.color != tint {
            image.color = tint;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use bevy::window::{PrimaryWindow, WindowResolution};
    use emberbound_core::{CorePlugin, Stick};

    use super::*;

    const WINDOW: Vec2 = Vec2::new(844.0, 390.0);

    fn app(pad: TouchPad) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(UiScale(1.0))
            .insert_resource(pad)
            .add_systems(Update, place_pad);
        app.world_mut().spawn((
            Window { resolution: WindowResolution::new(WINDOW.x as u32, WINDOW.y as u32), ..default() },
            PrimaryWindow,
        ));
        for part in [PadPart::Sword, PadPart::AimRing, PadPart::AimKnob] {
            app.world_mut().spawn((part, Node::default(), ImageNode::default()));
        }
        app.update();
        app
    }

    /// Centre and radius a part was placed at, in window pixels.
    fn placed(app: &mut App, wanted: PadPart) -> (Vec2, f32) {
        let mut parts = app.world_mut().query::<(&PadPart, &Node)>();
        let (_, node) = parts.iter(app.world()).find(|(part, _)| **part == wanted).unwrap();
        let value = |val: Val| match val {
            Val::Px(px) => px,
            other => panic!("{other:?}"),
        };
        let radius = value(node.width) / 2.0;
        (Vec2::new(value(node.left), value(node.top)) + radius, radius)
    }

    #[test]
    fn the_sword_stick_is_drawn_where_the_finger_is() {
        let layout = PadLayout::for_window(WINDOW);
        let origin = Vec2::new(650.0, 250.0);
        let knob = origin + Vec2::new(30.0, -10.0);
        let mut app = app(TouchPad { aim: Some(Stick { origin, knob }), attack_held: true, ..default() });

        let (centre, radius) = placed(&mut app, PadPart::Sword);
        assert!(centre.distance(origin) < 0.01 && (radius - layout.stick_radius).abs() < 0.01);
        let (centre, radius) = placed(&mut app, PadPart::AimRing);
        assert!(centre.distance(origin) < 0.01);
        assert!((radius - layout.stick_radius * AIM_DEAD_ZONE).abs() < 0.01);
        assert!(placed(&mut app, PadPart::AimKnob).0.distance(knob) < 0.01);
    }

    #[test]
    fn at_rest_the_sword_is_its_button_and_the_stick_parts_vanish() {
        let layout = PadLayout::for_window(WINDOW);
        let mut app = app(TouchPad::default());
        let (centre, radius) = placed(&mut app, PadPart::Sword);
        assert!(centre.distance(layout.attack_center) < 0.01);
        assert!((radius - layout.attack_radius).abs() < 0.01);
        assert_eq!(placed(&mut app, PadPart::AimKnob).1, 0.0);
        assert_eq!(placed(&mut app, PadPart::AimRing).1, 0.0);
    }

    #[test]
    fn each_weapon_and_signature_has_its_own_icon() {
        use emberbound_domain::profile::HeroId;
        assert_eq!(attack_glyph(WeaponId::Longsword), PadGlyph::Sword);
        assert_eq!(attack_glyph(WeaponId::Greatsword), PadGlyph::Greatsword);
        assert_eq!(attack_glyph(WeaponId::Spear), PadGlyph::Spear);
        assert_eq!(attack_glyph(WeaponId::Longbow), PadGlyph::Bow);
        assert_eq!(attack_glyph(WeaponId::EmberStaff), PadGlyph::EmberStaff);
        assert_eq!(attack_glyph(WeaponId::TwinDaggers), PadGlyph::TwinDaggers);
        assert_eq!(attack_glyph(WeaponId::ShieldMace), PadGlyph::ShieldMace);
        assert_eq!(attack_glyph(WeaponId::BoneStaff), PadGlyph::BoneStaff);
        assert_eq!(attack_glyph(WeaponId::DragonWhistle), PadGlyph::DragonWhistle);
        assert_eq!(attack_glyph(WeaponId::ChainFlail), PadGlyph::ChainFlail);
        assert_eq!(attack_glyph(WeaponId::Warhammer), PadGlyph::Warhammer);
        assert_eq!(attack_glyph(WeaponId::Halberd), PadGlyph::Halberd);
        assert_eq!(attack_glyph(WeaponId::Katana), PadGlyph::Katana);
        assert_eq!(attack_glyph(WeaponId::ThrowingKnives), PadGlyph::ThrowingKnives);
        assert_eq!(attack_glyph(WeaponId::MeteorRod), PadGlyph::MeteorRod);
        assert_eq!(attack_glyph(WeaponId::Crossbow), PadGlyph::Crossbow);
        assert_eq!(attack_glyph(WeaponId::Glaive), PadGlyph::Glaive);
        assert_eq!(signature_glyph(HeroId::Warrior.signature()), PadGlyph::Dash);
        assert_eq!(signature_glyph(HeroId::Ranger.signature()), PadGlyph::VolleyRoll);
        // Every hero's move has a different icon.
        let mut moves: Vec<_> =
            HeroId::ALL.iter().map(|hero| signature_glyph(hero.signature()) as usize).collect();
        moves.sort();
        moves.dedup();
        assert_eq!(moves.len(), HeroId::ALL.len());
    }
}
