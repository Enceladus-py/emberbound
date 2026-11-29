//! # Emberbound sound
//!
//! Every sound in the game is synthesised here, in code, the way the sprites
//! are painted in `emberbound_pixelart`: a tiny sfxr-style synth turns a
//! [`SoundSpec`] (oscillator, envelope, pitch slide, vibrato, low-pass
//! filter, bit-crush) into 16-bit samples, and [`wav`] wraps them so the
//! engine can play them. No audio files, no engine: plain Rust, unit-tested.
//!
//! The game's sounds are named by [`SoundId`] and described in [`catalogue`].

mod catalogue;
mod synth;

pub use catalogue::{SoundId, sound};
pub use synth::{Envelope, Layer, Sound, SoundSpec, Wave, render, wav};
