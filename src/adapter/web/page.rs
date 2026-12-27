//! What runs inside the page of a web game, put together from its parts.

/// Finds the scene, reads it, moves time for a game without a hook, and records or replays a person.
pub(crate) const PAGE: &str = concat!(
    "(() => {\n",
    include_str!("page/walk.js"),
    include_str!("page/screen.js"),
    include_str!("page/motion.js"),
    include_str!("page/picture.js"),
    include_str!("page/sheet.js"),
    include_str!("page/speed.js"),
    include_str!("page/start.js"),
    include_str!("page/pad.js"),
    include_str!("page/tape.js"),
    include_str!("page/page.js"),
    "})();"
);
