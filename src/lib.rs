//! Run, drive and inspect a game through one small contract, the same for the web and Unity.
//!
//! - [`domain`]: the rules. Knows nothing else here.
//! - [`port`]: [`port::Game`], what an engine must do.
//! - [`usecase`]: what takes more than one call to a game. Knows only the port.
//! - [`adapter`]: the engines, files and apps. [`adapter::engine`] is the one place that knows every engine.
//! - [`handler`]: the command line and MCP. They only translate.
//!
//! `tests/all/boundaries.rs` keeps it that way.

pub mod adapter;
pub mod domain;
pub mod handler;
pub mod port;
pub mod usecase;
