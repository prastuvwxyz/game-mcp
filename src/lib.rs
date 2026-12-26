//! Run, drive and inspect a game through one small contract, the same for the web and Unity.
//!
//! The core is [`game::Game`], which knows no engine. [`web`], [`unity`] and [`party`] implement it, and
//! [`engine`] picks one. [`app`] makes a game an app for a person to play. [`model`] checks a 3D model before it is in a game,
//! and [`effect`] draws effects for one. `main.rs` (CLI) and [`mcp`] (MCP server) only translate to it.

pub mod app;
pub mod effect;
pub mod engine;
pub mod expect;
pub mod game;
mod gltf;
pub mod guide;
mod keys;
pub mod mcp;
pub mod model;
pub mod party;
pub mod script;
pub mod serve;
mod shade;
pub mod sweep;
pub mod unity;
pub mod web;
#[cfg(target_os = "macos")]
pub mod window;
