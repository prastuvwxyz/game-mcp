//! One program for all tests: they share one pool of threads, so a slow test does not hold up the next group.

mod app;
mod boundaries;
mod combat;
mod figure;
mod heavy;
mod hud;
mod island;
mod keep;
mod kit;
mod lantern;
mod looking;
mod market;
mod mcp;
mod model;
mod motion;
mod nature;
mod phone;
mod picture;
mod player;
mod puppet;
mod safari;
mod sharp;
mod sheet;
mod shop;
mod speed;
mod tape;
mod team;
mod terrain;
mod trace;
mod unity;
mod unity_editor;
mod wallet;
mod web;

/// For a page that computes much while it loads: a busy machine takes its time.
fn patient() -> game_mcp::port::OpenOptions {
    game_mcp::port::OpenOptions {
        call_timeout: std::time::Duration::from_secs(90),
        ..game_mcp::port::OpenOptions::default()
    }
}
