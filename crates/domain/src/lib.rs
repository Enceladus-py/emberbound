//! # Emberbound domain
//!
//! Pure game rules for Emberbound. This crate knows nothing about the engine,
//! rendering, input or the browser: every bounded context below is plain Rust
//! that can be unit-tested natively. Outer layers (the Bevy crates) depend on
//! this crate, never the other way round. Anything the domain needs from the
//! outside world is expressed as a port in [`ports`].

pub mod achievements;
pub mod analytics;
pub mod bestiary;
pub mod bond;
pub mod boons;
pub mod bot;
pub mod calendar;
pub mod chunk;
pub mod clash;
pub mod combat;
pub mod combo;
pub mod command;
pub mod companion;
pub mod daily;
pub mod dodge;
pub mod economy;
pub mod encounter;
pub mod flight;
pub mod forge;
pub mod game_account;
pub mod gear;
pub mod grudge;
pub mod guide;
pub mod herd;
pub mod hub;
pub mod hunt;
pub mod interrupted;
pub mod lexicon;
pub mod looks;
pub mod math;
pub mod merchant;
pub mod missions;
pub mod objective;
pub mod ports;
pub mod potions;
pub mod powers;
pub mod privacy;
pub mod profile;
pub mod progression;
pub mod ranking;
pub mod realm;
pub mod records;
pub mod replay;
pub mod ride;
pub mod roster;
pub mod route;
pub mod scenario;
pub mod scrolls;
pub mod shade;
pub mod strength;
pub mod synergy;
pub mod tuning;
pub mod tutorial;
pub mod undercity;
pub mod weather;
pub mod wishes;
pub mod world;
