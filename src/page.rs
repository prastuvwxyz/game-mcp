//! What runs inside the page of a web game, put together from its parts.

/// Finds the scene, reads it, moves time for a game without a hook, and records or replays a person.
pub(crate) const PAGE: &str = concat!(
    "(() => {\n",
    include_str!("walk.js"),
    include_str!("screen.js"),
    include_str!("motion.js"),
    include_str!("picture.js"),
    include_str!("tape.js"),
    include_str!("page.js"),
    "})();"
);
