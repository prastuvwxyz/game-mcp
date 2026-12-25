//! Run, drive and inspect a browser game through one small contract, `window.game`.
//!
//! The core is [`web::WebGame`]; `main.rs` (CLI) and [`mcp`] (MCP server) only translate to it.

pub mod mcp;
pub mod script;
mod serve;
pub mod web;
