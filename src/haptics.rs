//! A short buzz when the hero is hurt, for touch players who left haptics
//! on. Phones that can't vibrate (and every desktop) simply ignore it.

use bevy::prelude::*;
use emberbound_core::{ActorKind, DamageApplied, InputMode, PlayerProfile};

/// Milliseconds of buzz for a hit, and for the fatal one.
const HIT_MS: u32 = 35;
const FATAL_MS: u32 = 120;

pub struct HapticsPlugin;

impl Plugin for HapticsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, buzz_on_hurt);
    }
}

fn buzz_on_hurt(mut hits: MessageReader<DamageApplied>, mode: Res<InputMode>, profile: Res<PlayerProfile>) {
    let wanted = *mode == InputMode::Touch && profile.settings.haptics;
    let longest = hits
        .read()
        .filter(|hit| hit.victim == ActorKind::Hero && hit.amount > 0.0)
        .map(|hit| if hit.fatal { FATAL_MS } else { HIT_MS })
        .max();
    if let (true, Some(ms)) = (wanted, longest) {
        vibrate(ms);
    }
}

#[cfg(target_arch = "wasm32")]
fn vibrate(ms: u32) {
    if let Some(window) = web_sys::window() {
        let _ = window.navigator().vibrate_with_duration(ms);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn vibrate(_ms: u32) {}
