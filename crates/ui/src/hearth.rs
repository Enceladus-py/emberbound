//! The Hearth: the procedural bonfire behind the menus. The simulation
//! lives in `emberbound_pixelart` ([`Hearth`]); this module steps it about
//! 30 times a second while a menu shows it, and draws it into a small image
//! that the UI stretches over the screen with crisp, nearest-neighbour
//! pixels.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use emberbound_pixelart::Hearth;

/// Cells across and down: a 16:9 pixel-art canvas.
const WIDTH: usize = 160;
const HEIGHT: usize = 90;
/// Simulation steps per second.
const STEPS_PER_SECOND: f32 = 30.0;
/// Most steps to catch up in one frame after a hitch.
const MAX_CATCH_UP: u32 = 3;

pub(crate) fn plugin(app: &mut App) {
    // Lit while the app is built: the first menu is entered before `Startup`.
    let fire = light_hearth(&mut app.world_mut().resource_mut::<Assets<Image>>());
    app.insert_resource(fire).add_systems(Update, burn.run_if(any_with_component::<HearthBackdrop>));
}

/// The fire and the image it is drawn into.
#[derive(Resource)]
pub struct HearthFire {
    sim: Hearth,
    image: Handle<Image>,
    /// Seconds owed to the simulation.
    owed: f32,
}

impl HearthFire {
    /// Fuel on the fire: it flares up for a moment.
    pub fn flare(&mut self) {
        self.sim.flare();
    }

    /// A puff of sparks.
    pub fn burst(&mut self, count: usize) {
        self.sim.burst(count);
    }
}

/// The full-screen image of the fire.
#[derive(Component)]
pub struct HearthBackdrop;

/// How far the fire behind every menu but the main one is darkened: to a
/// faint glow, so the screen's own cards and text are all that catch the
/// eye (#340); the warm wash at the bottom of every backdrop keeps the
/// hearth's mood.
pub const MENU_DIM: f32 = 0.94;

/// The fire behind a menu, filling the screen; `dim` darkens it for screens
/// that need their text to stand out.
pub fn backdrop(fire: &HearthFire, dim: f32) -> impl Bundle {
    (
        HearthBackdrop,
        // Faded into the night behind it, so a dimmed fire is a glow.
        ImageNode { color: Color::WHITE.with_alpha(1.0 - dim), ..ImageNode::new(fire.image.clone()) },
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            ColorStop::new(Color::NONE, percent(55)),
            ColorStop::new(crate::theme::FLAME.with_alpha(0.07), percent(100)),
        ])),
    )
}

pub(crate) fn light_hearth(images: &mut Assets<Image>) -> HearthFire {
    let mut sim = Hearth::new(WIDTH, HEIGHT, 0x9e37_79b9_7f4a_7c15);
    // Already burning when the menu first shows.
    for _ in 0..90 {
        sim.step();
    }
    let mut pixels = vec![0; WIDTH * HEIGHT * 4];
    sim.render(&mut pixels);
    let image = images.add(Image::new(
        Extent3d { width: WIDTH as u32, height: HEIGHT as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        // Kept in the main world too: it is redrawn in place every step.
        RenderAssetUsages::default(),
    ));
    HearthFire { sim, image, owed: 0.0 }
}

fn burn(time: Res<Time<Real>>, mut fire: ResMut<HearthFire>, mut images: ResMut<Assets<Image>>) {
    let fire = &mut *fire;
    fire.owed += time.delta_secs();
    let mut steps = 0;
    while fire.owed >= 1.0 / STEPS_PER_SECOND && steps < MAX_CATCH_UP {
        fire.owed -= 1.0 / STEPS_PER_SECOND;
        fire.sim.step();
        steps += 1;
    }
    fire.owed = fire.owed.min(1.0 / STEPS_PER_SECOND);
    if steps == 0 {
        return;
    }
    if let Some(mut image) = images.get_mut(&fire.image)
        && let Some(pixels) = image.data.as_mut()
    {
        fire.sim.render(pixels);
    }
}
