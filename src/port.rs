//! What the use cases need from an engine: play a script, get a report and pictures.

use std::time::Duration;

use anyhow::Result;
use serde_json::Value;

use crate::domain::{
    report::{Report, Shot},
    script::Action,
    speed::Start,
    walk::{Paths, Walk},
};

/// An open game. Dropping it closes what `open` started.
pub trait Game: Send {
    /// Runs the actions in order, then reads the game. Stops at the first action that fails.
    fn play(&self, actions: &[Action]) -> Result<(Report, Vec<Shot>)>;

    /// The tree of objects, or the one(s) `look.find` names, as short text.
    fn inspect(&self, look: &Look) -> Result<String>;

    /// Can a walker get from one object to others, and how? What it cannot reach, and where it got stuck.
    fn path(&self, walk: &Walk) -> Result<Paths>;

    /// Changes a property in the running game only. Says what it was and what it is.
    fn set(&self, object: &str, property: &str, value: &Value) -> Result<String>;

    /// Plays `steps` steps and reports time, draw calls, growth and what looks wrong.
    fn measure(&self, steps: u32) -> Result<Value>;

    /// How long one frame takes until the graphics card is done, for a game opened with `gpu`. With `causes`,
    /// also what takes the time.
    fn speed(&self, causes: bool) -> Result<Value>;

    /// Waits until a game that was just opened is there, and tells how long a player waits for it. None where that cannot be told.
    fn start(&self) -> Result<Option<Start>> {
        Ok(None)
    }

    /// Runs code inside the game: JavaScript on the web, C# in Unity.
    fn eval(&self, code: &str) -> Result<String>;
}

/// What to inspect.
#[derive(Debug, Clone)]
pub struct Look {
    /// An `#id`, or part of a name or type. Empty shows the tree.
    pub find: String,
    pub depth: u32,
    /// The most objects to list.
    pub limit: u32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            find: String::new(),
            depth: 4,
            limit: 60,
        }
    }
}

/// One check of a game, ready to be played.
#[derive(Debug)]
pub struct Case {
    pub name: String,
    /// A folder, an address or a tape.
    pub target: String,
    pub actions: Vec<Action>,
    pub options: OpenOptions,
    /// Play it with so many seeds.
    pub seeds: Option<u32>,
    /// The scene of a won game.
    pub win: Option<String>,
}

#[derive(Debug, Clone)]
pub struct OpenOptions {
    /// How many play together, each in a browser of its own.
    pub players: usize,
    pub seed: u32,
    /// Web only: a Unity screenshot has the size of the Game view.
    pub width: u32,
    pub height: u32,
    /// Web only: the screen can be touched, as on a phone, and `tap` and `click` use a finger.
    pub touch: bool,
    /// Web only: draw with the graphics card of this machine. Fast, but no two machines draw the same picture.
    pub gpu: bool,
    /// Web only: play in Safari, with what `safaridriver` can do.
    pub safari: bool,
    /// Web only: a game with a hook too runs its own loop, with real keys, as for a person. Slower: every step is drawn.
    pub own_loop: bool,
    /// Web only: a command that starts the game's own server, for `restart`.
    pub server: Option<String>,
    /// How long one call into the game may run, so an endless loop in the game ends as an error. A web page may take
    /// as long to load.
    pub call_timeout: Duration,
}

impl Default for OpenOptions {
    fn default() -> Self {
        Self {
            players: 1,
            seed: 1,
            width: 1280,
            height: 720,
            touch: false,
            gpu: false,
            safari: false,
            own_loop: false,
            server: None,
            call_timeout: Duration::from_secs(20),
        }
    }
}
