//! How a game calls its last scene.

const WON: [&str; 4] = ["won", "win", "victory", "youwin"];
const LOST: [&str; 5] = ["lost", "lose", "over", "gameover", "dead"];

/// Neither won nor lost, and still the end.
const ENDED: [&str; 3] = ["end", "ended", "finished"];

/// Whether a game is over in this scene.
pub fn is_end(scene: &str, win: Option<&str>) -> bool {
    is_won(scene, win) || is_lost(scene) || is_one_of(&ENDED, scene)
}

/// `win` is what this game calls it, when it is none of the usual words.
pub fn is_won(scene: &str, win: Option<&str>) -> bool {
    win.map_or_else(|| is_one_of(&WON, scene), |win| win == scene)
}

pub fn is_lost(scene: &str) -> bool {
    is_one_of(&LOST, scene)
}

fn is_one_of(words: &[&str], scene: &str) -> bool {
    words.contains(&scene.to_lowercase().as_str())
}
