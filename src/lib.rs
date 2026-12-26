//! Run, drive and inspect a game through one small contract, the same for the web and Unity.
//!
//! The core is [`game::Game`], which knows no engine. [`web`], [`unity`] and [`party`] implement it, and
//! [`engine`] picks one. [`tape`] records a person, for [`web`] to play back. [`app`] makes a game an app for a person to play. `main.rs` (CLI) and [`mcp`] (MCP server) only translate to it.

pub mod app;
pub mod backend;
mod credits;
pub mod engine;
pub mod expect;
pub mod game;
pub mod guide;
mod keys;
pub mod mcp;
mod models;
mod page;
pub mod party;
pub mod script;
pub mod serve;
pub mod sweep;
pub mod tape;
pub mod unity;
pub mod web;
#[cfg(target_os = "macos")]
pub mod window;
