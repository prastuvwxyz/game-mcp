//! Run, drive and inspect a game through one small contract, the same for the web and Unity.
//!
//! The core is [`game::Game`], with an adapter per engine: [`web`] and [`unity`]. `main.rs` (CLI) and
//! [`mcp`] (MCP server) only translate to it.

pub mod expect;
pub mod game;
pub mod mcp;
pub mod script;
mod serve;
pub mod unity;
pub mod web;
