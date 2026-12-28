//! What runs inside the page of a web game before the game does, put together from its parts. All parts are in one
//! function: what a file declares is known in those after it, and a name can be used only once.

/// Finds the scene, reads it, moves time for a game without a hook, and records or replays a person.
pub(crate) const PAGE: &str = concat!(
    "(() => {\nif (window.__gameMcp) return;\n",
    include_str!("page/walk.js"),
    include_str!("page/screen.js"),
    include_str!("page/hud.js"),
    include_str!("page/motion.js"),
    include_str!("page/picture.js"),
    include_str!("page/sheet.js"),
    include_str!("page/keep.js"),
    include_str!("page/speed.js"),
    include_str!("page/start.js"),
    include_str!("page/pad.js"),
    include_str!("page/tape.js"),
    include_str!("page/loading.js"),
    include_str!("page/scene.js"),
    include_str!("page/clock.js"),
    include_str!("page/monkey.js"),
    include_str!("page/moving.js"),
    include_str!("page/inspect.js"),
    include_str!("page/measure.js"),
    include_str!("page/bot.js"),
    include_str!("page/page.js"),
    "})();"
);
