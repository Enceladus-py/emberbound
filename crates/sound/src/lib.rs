//! # Emberbound sound
//!
//! Every sound in the game is synthesised here, in code, the way the sprites
//! are painted in `emberbound_pixelart`: a tiny sfxr-style synth turns a
//! [`SoundSpec`] (oscillator, envelope, pitch slide, vibrato, low-pass
//! filter, bit-crush) into 16-bit samples, and [`wav`] wraps them so the
//! engine can play them. No audio files, no engine: plain Rust, unit-tested.
//!
//! The game's sounds are named by [`SoundId`] and described in [`catalogue`].
//! Its music is a small tracker ([`music`]): songs written as note strings
//! for four channels, named by [`TrackId`] and written in [`songs`], and
//! rendered to seamless loops. [`night`] says when the camp's small sounds play.

// Presentation only: its maths never feeds a run, so the platform's float functions are fine here (#410).
#![allow(clippy::disallowed_methods)]

mod catalogue;
pub mod music;
pub mod night;
mod songs;
mod synth;

pub use catalogue::{SoundId, sound};
pub use music::{Rendered, Song};
pub use songs::{TrackId, song};
pub use synth::{Envelope, Layer, Sound, SoundSpec, Wave, render, render_loop, wav};
