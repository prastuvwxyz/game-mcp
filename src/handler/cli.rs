use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use super::mcp;
use crate::{
    adapter::{
        app, engine,
        files::{
            figure, hud,
            model::{self, Budget, Check},
            music, picture,
            puppet::{self, Wanted},
            report, snapshots, sound, suite, terrain, trace as tracing,
        },
        guide,
        web::{
            keep::{self, Keep},
            phone::{self, Phone},
            server::StaticServer,
            tape::Recorder,
        },
    },
    domain::{
        effect::{Kind, Recipe},
        figure::{Move, Style, Trail},
        hud::{
            look::{look, look_for, looks},
            plan::{self, Language, Screen},
            skin::{Skin, Thing, icon_names},
        },
        ideas::{self, Plan, Wish},
        make::Shot,
        music::{idea, ideas as music_ideas, styles},
        report::Outcome,
        script::{self, Action},
        sound::Cut,
        trace,
        walk::{Walk, Walker},
    },
    port::{Game, Look, OpenOptions},
    usecase::{
        check::{self, Try},
        choices, measure, speed, sweep, test,
    },
};
use anyhow::{Context, Result, anyhow, ensure};
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde_json::json;

/// Run, drive and inspect a web or Unity game, from a shell or over MCP.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum MusicCommand {
    /// Play a song: a .wav for each layer of each part, `whole.wav`, and music.json for kit/web/music.js.
    /// Prints how loud everybody is and what gives a machine away.
    Make {
        /// The recipe, a .json file.
        recipe: PathBuf,
        /// The folder for the files.
        folder: PathBuf,
    },
    /// Directions for the music of a game, far apart, each with a recipe that already sounds. Take one and go on from it.
    ///
    /// Every third is from another world: the one nobody expects. The same seed gives the same.
    Ideas {
        /// What the game is about, such as "hide from a ghost in an old hotel".
        #[arg(default_value = "")]
        about: String,
        /// Instead of the words: calm, cheerful, sad, dark, frightening, tense, heroic, fast, strange, elegant. Once for each.
        #[arg(long = "feel")]
        feels: Vec<String>,
        /// 1 to 8.
        #[arg(long, default_value_t = 3)]
        many: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Where the recordings are, from the folder of the recipe on.
        #[arg(long, default_value = "instruments")]
        recordings: String,
        /// Writes each recipe into this folder, ready for `music make`, instead of printing it.
        #[arg(long)]
        save: Option<PathBuf>,
        /// Only this one: "dub", "war drums", ...
        #[arg(long, conflicts_with_all = ["feels", "many"])]
        style: Option<String>,
        /// Only the names of all styles.
        #[arg(long, conflicts_with_all = ["feels", "many", "style"])]
        all: bool,
    },
}

#[derive(Subcommand)]
enum SoundCommand {
    /// Make every sound of a recipe as .wav. Prints how long, how loud and how bright each one is.
    Make {
        /// The recipe, a .json file.
        recipe: PathBuf,
        /// The folder for the .wav files, and for sounds.json, the list of them.
        folder: PathBuf,
    },
    /// Measure recordings and sounds: .wav, .ogg, .mp3, .flac, or folders of them.
    Check {
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Recordings that are known to work: says where the others differ from them.
        #[arg(long, num_args = 1..)]
        like: Vec<PathBuf>,
    },
    /// Cut long recordings with many blows, shots or steps into single ones.
    Cut {
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// The folder for the single ones.
        #[arg(long)]
        to: PathBuf,
        /// Seconds kept before each blow: 0.2 for a swing.
        #[arg(long, default_value_t = Cut::default().before)]
        before: f32,
        /// Seconds kept after it.
        #[arg(long, default_value_t = Cut::default().after)]
        after: f32,
        /// Two that are closer than this many seconds are one; 0.09 for a burst of shots.
        #[arg(long, default_value_t = Cut::default().apart)]
        apart: f32,
        /// How loud one must be, as a share of the loudest.
        #[arg(long, default_value_t = Cut::default().least)]
        least: f32,
    },
}

#[derive(Subcommand)]
enum Command {
    /// Open a game, run a script, and print scene, state and errors as JSON.
    ///
    /// Exits 0 when the game is clean, 1 when the run failed, 3 when it ran but something is
    /// wrong: errors, broken numbers, or a failed expect.
    Play {
        #[command(flatten)]
        game: GameArgs,
        /// Folder for screenshots.
        #[arg(long, default_value = "shots")]
        out: PathBuf,
        /// Play the script with this many seeds, starting at --seed, and print how they differ.
        #[arg(long, conflicts_with = "players")]
        seeds: Option<u32>,
        /// The scene of a won game. With --seeds: also play with a careless and an idle bot, and compare.
        #[arg(long, requires = "seeds")]
        win: Option<String>,
        /// With --seeds and --score: does it matter what the player chooses? `fair,greedy`; the bot reads CHOICE.
        #[arg(long, value_delimiter = ',', requires_all = ["seeds", "score"], conflicts_with = "win")]
        choices: Vec<String>,
        /// The number in the state that a player wants more of, such as coins.
        #[arg(long, requires = "choices")]
        score: Option<String>,
    },
    /// Find where a web game breaks, without a script or a bot. See `guide check`.
    ///
    /// Plays the game's own loop with random keys, with random fingers on a phone, and with nobody. Exits 0 when
    /// nothing broke, 3 when something did.
    Check {
        /// Folder of a web game, or a localhost URL.
        target: String,
        /// How long each of them plays, in seconds of the game.
        #[arg(long, default_value_t = 90, value_parser = clap::value_parser!(u32).range(5..=600))]
        seconds: u32,
        /// How many games with keys, and as many with fingers.
        #[arg(long, default_value_t = 4, value_parser = clap::value_parser!(u32).range(1..=50))]
        seeds: u32,
        /// The scene of a won game, when it is not `won` or `victory`.
        #[arg(long)]
        win: Option<String>,
        /// Compare these buttons instead: does it matter which one a player touches? "Take,Refuse"
        #[arg(long, value_delimiter = ',', requires = "score")]
        choices: Vec<String>,
        /// The number in the state that a player wants more of, such as coins.
        #[arg(long, requires = "choices")]
        score: Option<String>,
    },
    /// Check a game as its game-mcp.toml says, and write a report with pictures. See `guide team`.
    ///
    /// One command for every person and for CI. Exits 0 when all checks passed, 3 when not.
    Test {
        /// The folder with the game-mcp.toml.
        #[arg(default_value = ".")]
        folder: PathBuf,
        /// Only the checks with this in their name.
        #[arg(long, default_value = "")]
        only: String,
        /// The new pictures are right: keep them, to compare with from now on.
        #[arg(long)]
        accept: bool,
        /// Write a first game-mcp.toml, and check nothing.
        #[arg(long)]
        start: bool,
    },
    /// Run a script, then print the scene as a tree, or the object that --find names.
    Inspect {
        #[command(flatten)]
        game: GameArgs,
        /// An #id, or part of a name or type.
        #[arg(long, default_value = "")]
        find: String,
        #[arg(long, default_value_t = Look::default().depth)]
        depth: u32,
        #[arg(long, default_value_t = Look::default().limit)]
        limit: u32,
    },
    /// Run a script, then play --steps more and print time, draw calls, traffic, growth and findings.
    Measure {
        #[command(flatten)]
        game: GameArgs,
        #[arg(long, default_value_t = 120)]
        steps: u32,
    },
    /// Run a script, then time the frame it ends on with this machine's graphics card, and say what takes the time.
    ///
    /// Web only.
    Speed {
        #[command(flatten)]
        game: GameArgs,
        /// Another build, a folder or localhost URL: which of the two is faster?
        #[arg(long)]
        against: Option<String>,
    },
    /// Run a script, then say which objects a walker can reach, by which way, and where it gets stuck.
    ///
    /// Exits 3 when one cannot be reached.
    Path {
        #[command(flatten)]
        game: GameArgs,
        /// The walker, by #id or name.
        #[arg(long)]
        from: String,
        /// Where to: an #id, or part of a name for all that match.
        #[arg(long)]
        to: String,
        #[arg(long, default_value_t = Walker::default().radius)]
        radius: f64,
        /// How tall the walker is (`--height` is the height of the window).
        #[arg(long, default_value_t = Walker::default().height)]
        tall: f64,
        /// The highest edge it steps onto.
        #[arg(long, default_value_t = Walker::default().step)]
        step: f64,
    },
    /// Serve a web game's folder on this computer, so a person can play it in a browser.
    Serve {
        folder: PathBuf,
        #[arg(long, default_value_t = 8000)]
        port: u16,
        /// Record what the person does in tapes/, to play it again as a test; see `guide tape`.
        #[arg(long)]
        record: bool,
        /// Open it to phones on the same Wi-Fi, and print how soon it is there and how smoothly it runs on them.
        /// Everyone on that Wi-Fi can then read the files of this folder.
        #[arg(long, conflicts_with = "record")]
        phone: bool,
        /// The random seed of a recording.
        #[arg(long, default_value_t = OpenOptions::default().seed)]
        seed: u32,
    },
    /// Work on 3D models (.glb, .gltf), before they are in a game.
    #[command(subcommand)]
    Model(ModelCommand),
    /// Make a terrain from a recipe: hills, cliffs, paths, water. See `guide terrain`.
    ///
    /// Writes into the folder: for each tile a .glb and a simpler .far.glb, terrain.json and terrain.bin for
    /// kit/web/terrain.js, and preview.png. Exits 3 when a flat place cannot be reached on foot.
    Terrain {
        /// The recipe, a .json file.
        recipe: PathBuf,
        /// Where the tiles go. Tiles of an earlier terrain there are replaced.
        folder: PathBuf,
    },
    /// Draw an effect as a sheet of frames: one .png for any engine. Prints how to show it.
    Effect {
        kind: Kind,
        /// The .png to write.
        file: PathBuf,
        /// From the hot middle to the edge: '#ffffff,#40c0ff,#2040e0'.
        #[arg(long, value_delimiter = ',')]
        colours: Vec<String>,
        #[arg(long)]
        frames: Option<u32>,
        /// Side of one frame, in pixels.
        #[arg(long)]
        size: Option<u32>,
        #[arg(long)]
        seconds: Option<f32>,
        /// Another number gives another shape.
        #[arg(long)]
        seed: Option<u64>,
        /// Flat, with a hard torn edge and few frames, as by hand. The last colour is the outline.
        #[arg(long)]
        ink: bool,
    },
    /// Draw a 2D figure from a recipe of shapes, and move it: one .png with all frames. See `guide figure`.
    ///
    /// Exits 3 when a joint is not covered and opens when it bends.
    Figure {
        /// The recipe, a .json file.
        recipe: PathBuf,
        /// The .png to write.
        file: PathBuf,
        /// Without it: one picture of the figure as it stands in the recipe.
        #[arg(long = "move", value_enum)]
        action: Option<Move>,
        #[arg(long, value_enum, default_value_t)]
        style: Style,
        /// Of the figure, in pixels.
        #[arg(long, default_value_t = 320)]
        height: u32,
        #[arg(long)]
        frames: Option<u32>,
        /// Draw the way of the blade behind a blow, in the colour of its fire.
        #[arg(long)]
        trail: bool,
        /// Tell where the blade is instead, for a game that draws the trail with its own light.
        #[arg(long, conflicts_with = "trail")]
        trail_points: bool,
        /// A colour behind it, only to look at it: "#5b7a8c". Without it the picture is clear around the figure.
        #[arg(long)]
        ground: Option<String>,
    },
    /// Move a picture you may use: cut it into parts with joints, and let it stand and breathe.
    Puppet {
        /// The recipe, a .json file: the picture, its parts and their joints.
        recipe: PathBuf,
        /// The .png to write.
        file: PathBuf,
        /// Of the figure, in pixels.
        #[arg(long, default_value_t = 460)]
        height: u32,
        /// One picture of a whole figure only has `idle`; a picture for each part has them all.
        #[arg(long = "move", value_enum, default_value = "idle")]
        action: Move,
        #[arg(long)]
        frames: Option<u32>,
        /// Write the parts and a .json instead, for `kit/web/puppet.js`: the game moves them, as smooth as the screen.
        #[arg(long, conflicts_with_all = ["action", "frames", "parts", "still", "ground"])]
        live: bool,
        /// The figure as it is put together, without a move: to check the joints.
        #[arg(long, conflicts_with_all = ["action", "frames", "parts"])]
        still: bool,
        /// Show each part alone instead, one in each frame, with what was filled in: to check the cut.
        #[arg(long, conflicts_with_all = ["action", "frames"])]
        parts: bool,
        /// A colour behind it, only to look at it: "#5b7a8c". Without it the picture is clear around the figure.
        #[arg(long)]
        ground: Option<String>,
    },
    /// Make the sounds of a game from recordings: cut them, measure them, put them together.
    #[command(subcommand)]
    Sound(SoundCommand),
    /// Make the music of a game: layers to turn up and down while it plays. See `guide music`.
    #[command(subcommand)]
    Music(MusicCommand),
    /// Trace a picture you may use: its areas of colour become shapes, sharp at any size, without the background.
    Trace {
        /// The picture, a .png.
        picture: PathBuf,
        /// The .svg to write, or a .png.
        file: PathBuf,
        /// One figure of a picture with more: left, top, width and height in pixels, as 1360,95,980,1400.
        #[arg(long, value_delimiter = ',')]
        crop: Option<Vec<u32>>,
        /// A place that is not of the figure, as its shadow on the ground: x,y in the picture. As often as you need.
        #[arg(long, value_name = "X,Y")]
        without: Vec<String>,
        /// A place that stays, as white hair on a white ground: x,y in the picture. As often as you need.
        #[arg(long, value_name = "X,Y")]
        keep: Vec<String>,
        /// 1 to 10: how small a difference of colour still makes a shape.
        #[arg(long, default_value_t = 6)]
        detail: u32,
        /// Of a .png, in pixels; as high as the picture without it.
        #[arg(long)]
        height: Option<u32>,
        /// Keep what is behind the figure.
        #[arg(long)]
        background: bool,
    },
    /// Make a web or Unity game an app that starts with a double click, and open it. On a Mac only.
    App {
        folder: PathBuf,
        /// Where the app goes; by default in `Build` in the game's folder.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Only make it.
        #[arg(long)]
        no_open: bool,
    },
    /// Ways to play for a new game or its parts, each different from the others. See `guide ideas`.
    ///
    /// Without --part: ideas for a whole game. The same seed gives the same ideas.
    Ideas {
        /// What the game is about, such as "a small gym".
        #[arg(default_value = "")]
        about: String,
        /// An activity that needs a way to play; once for each.
        #[arg(long = "part")]
        parts: Vec<String>,
        /// Not wanted: timing, tap, ... Once for each.
        #[arg(long)]
        avoid: Vec<String>,
        /// horror, puzzle, idle, cozy, ... Its rules come along. Without one, a single part is shown in many.
        #[arg(long)]
        genre: Option<String>,
        /// Also ways that need other people, a voice or the whole body.
        #[arg(long)]
        together: bool,
        /// How many ways for each part, 1 to 16. Default 3, or 8 for a single part.
        #[arg(long)]
        many: Option<usize>,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Writes a game into this folder that runs already, made from the plan, and the plan. Never overwrites.
        #[arg(long, requires = "parts")]
        save: Option<PathBuf>,
        /// Instead: a plan (JSON) to look at. Exits 3 when its parts are too much alike.
        #[arg(long, conflicts_with_all = ["about", "parts", "avoid", "save"])]
        check: Option<PathBuf>,
        /// Instead: every way, activity and genre there is.
        #[arg(long, conflicts_with_all = ["about", "parts", "avoid", "check", "save"])]
        all: bool,
    },
    /// What lies over a game and the menus around it: elements and their places, settings, screens, and a look.
    /// See `guide hud`.
    ///
    /// Without a genre: the genres. With --folder it writes a HUD and a settings menu that work, in the style of
    /// the game; a plan.json that is there already is used and kept. Exits 3 when the plan or its colours need repair.
    Hud {
        /// Such as racing, or "tower defense".
        genre: Option<String>,
        #[arg(long, value_enum, default_value_t = Screen::Wide)]
        screen: Screen,
        /// What else is in the game, such as speech, online, shake; `-shake` for not. Decides about the settings.
        #[arg(long, value_delimiter = ',', allow_hyphen_values = true)]
        has: Vec<String>,
        /// Of the names in the plan.
        #[arg(long, value_enum, default_value_t)]
        language: Language,
        /// Where to put it.
        #[arg(long)]
        folder: Option<PathBuf>,
        /// Its look, from `--list looks`, or `all` to see them beside each other. Without it, one that suits the
        /// genre; another seed, another one.
        #[arg(long, conflicts_with_all = ["style", "thing"])]
        look: Option<String>,
        /// Where the screens of a game with loot are, such as camp or hangar. Without it, where the look belongs.
        #[arg(long, conflicts_with_all = ["style", "thing"])]
        place: Option<String>,
        /// Instead of a look: frames made of a thing, drawn as `figure` does.
        #[arg(long, value_enum)]
        style: Option<Style>,
        /// What the frames are made of. Without it, what suits the genre.
        #[arg(long, value_enum)]
        thing: Option<Thing>,
        /// Paper, ink, accent, second: '#f4e8cd,#2b2017,#b5382a'. Without them, those of the thing.
        #[arg(long, value_delimiter = ',')]
        colours: Vec<String>,
        /// Your hero, a .png with nothing behind it, for the bag of a game with loot. Without it, a knight.
        #[arg(long, requires = "folder")]
        hero: Option<PathBuf>,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Instead: look at this plan.json.
        #[arg(long, conflicts_with_all = ["genre", "folder"])]
        check: Option<PathBuf>,
        /// Instead: all that is known about these.
        #[arg(long, value_enum, conflicts_with_all = ["genre", "folder", "check"])]
        list: Option<HudList>,
    },
    /// Print a short how-to; without a topic, the list of topics.
    Guide {
        #[arg(default_value = "")]
        topic: String,
        /// Put the code file (kit/...) in this folder instead of printing it.
        #[arg(long)]
        copy_to: Option<PathBuf>,
    },
    /// Serve MCP over stdin and stdout.
    Mcp,
}

#[derive(Subcommand)]
enum ModelCommand {
    /// Make a light model from a recipe: a weapon, an item, a prop, a monster. See `guide make`.
    ///
    /// Writes the .glb and next to it a .preview.png of all sides and clips, then checks the model.
    /// Exits 3 when something needs repair.
    Make {
        /// The recipe, a .json file.
        recipe: PathBuf,
        /// The .glb to write.
        file: PathBuf,
        /// Most triangles, in place of what the recipe says: a simpler one for far away.
        #[arg(long)]
        triangles: Option<usize>,
    },
    /// Take the picture of one thing for a bag, a shop or a card: a square .png with nothing behind it.
    Picture {
        /// The recipe, a .json file.
        recipe: PathBuf,
        /// The .png to write.
        file: PathBuf,
        /// Side in pixels: twice what it has on the screen.
        #[arg(long, default_value_t = 256)]
        size: usize,
        /// Around, down and sideways, in degrees.
        #[arg(
            long,
            value_delimiter = ',',
            num_args = 1,
            default_value = "30,16,0",
            allow_hyphen_values = true
        )]
        turn: Vec<f32>,
        /// A dark line around it, as a share of the picture. 0 is none.
        #[arg(long, default_value_t = 0.015)]
        line: f32,
    },
    /// Keep a thing that a three.js game makes with code as a .glb, with fewer triangles, so that it is loaded and
    /// not made again at every start. See `guide heavy`.
    Keep {
        #[command(flatten)]
        game: GameArgs,
        /// A name in window.game.things, or an #id or a name in the scene.
        #[arg(long)]
        thing: String,
        /// The .glb to write. One that is there is replaced.
        #[arg(long)]
        file: PathBuf,
        /// It never moves: one mesh for each material, so few draw calls.
        #[arg(long)]
        still: bool,
        /// So much of the triangles is enough.
        #[arg(long, default_value_t = 0.25)]
        share: f64,
        /// But the surface moves by no more than this, in the units of the game.
        #[arg(long, default_value_t = 0.001)]
        error: f64,
    },
    /// Say what is in a model and what to repair: holes, bones, weights, textures, budget.
    ///
    /// Several files are the parts of one character: body, hair, armour. They share the triangle
    /// budget and must share the skeleton. Exits 3 when something needs repair.
    Check {
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Whose budget to use.
        #[arg(long = "for", value_enum, default_value_t = Target::Web)]
        target: Target,
        /// Most triangles, all files together.
        #[arg(long)]
        triangles: Option<usize>,
        /// Most materials in one file.
        #[arg(long)]
        materials: Option<usize>,
        /// Longest side of a texture, in pixels.
        #[arg(long)]
        texture: Option<u32>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum HudList {
    Genres,
    Elements,
    Settings,
    Screens,
    Icons,
    Looks,
    /// Ways to show a value without a bar or a number.
    Ways,
}

#[derive(Clone, Copy, ValueEnum)]
enum Target {
    Web,
    Unity,
}

#[derive(Args)]
struct GameArgs {
    /// Folder of a web game or a Unity project, or a localhost URL.
    target: String,
    /// Actions, for example: press:Enter hold:ArrowRight step:60 shot:run
    script: Vec<String>,
    /// A file with the code that plays at `bot:<steps>` in the script; see `guide bot`.
    #[arg(long)]
    bot: Option<PathBuf>,
    /// The same seed and script give the same result.
    #[arg(long, default_value_t = OpenOptions::default().seed)]
    seed: u32,
    #[arg(long, default_value_t = OpenOptions::default().width)]
    width: u32,
    #[arg(long, default_value_t = OpenOptions::default().height)]
    height: u32,
    /// How many play together, web only.
    #[arg(long, default_value_t = OpenOptions::default().players)]
    players: usize,
    /// A touch screen, as on a phone, web only.
    #[arg(long)]
    touch: bool,
    /// Draw with this machine's graphics card, web only: faster, and WebGPU works, but pictures differ between machines.
    #[arg(long)]
    gpu: bool,
    /// The game runs its own loop, with real keys, as for a person, web only. A hook can hide what breaks there.
    #[arg(long)]
    own_loop: bool,
    /// Play in Safari, on a Mac: a window opens for the time of the script. Allow it once with `safaridriver --enable`.
    #[arg(long)]
    safari: bool,
    /// The command that starts the game's own server, for `restart` in the script. The target is then its
    /// localhost URL, web only.
    #[arg(long)]
    server: Option<String>,
}

impl GameArgs {
    fn actions(&self) -> Result<Vec<Action>> {
        let bot = self
            .bot
            .as_ref()
            .map(|file| {
                fs::read_to_string(file)
                    .with_context(|| format!("could not read the bot {}", file.display()))
            })
            .transpose()?;
        script::parse_with_bot(&self.script.join(" "), bot.as_deref())
    }

    fn options(&self) -> OpenOptions {
        OpenOptions {
            seed: self.seed,
            width: self.width,
            height: self.height,
            players: self.players,
            touch: self.touch,
            gpu: self.gpu,
            safari: self.safari,
            own_loop: self.own_loop,
            server: self.server.clone(),
            ..OpenOptions::default()
        }
    }

    fn open(&self) -> Result<Box<dyn Game>> {
        engine::open(&self.target, &self.options())
    }
}

/// Reads the command line and does what it says. 3 means: it ran, and something is wrong with the game.
pub fn run() -> Result<ExitCode> {
    // This program is also what runs inside the apps it makes.
    #[cfg(target_os = "macos")]
    if let Some(game) = app::bundled_game() {
        crate::adapter::window::show(&game)?;
        return Ok(ExitCode::SUCCESS);
    }
    match Cli::parse().command {
        Command::Play {
            game,
            seeds: Some(seeds),
            choices,
            score: Some(score),
            ..
        } => {
            let compared = choices::compare(
                |options| engine::open(&game.target, options),
                engine::at_once(&game.target, &game.options()),
                &game.actions()?,
                &game.options(),
                seeds,
                &choices,
                &score,
            )?;
            println!("{}", serde_json::to_string_pretty(&compared)?);
            return Ok(clean(compared.findings.is_empty()));
        }
        Command::Play {
            game,
            seeds: Some(seeds),
            win,
            ..
        } => {
            if let Some(win) = win {
                let balance = sweep::balance(
                    |options| engine::open(&game.target, options),
                    engine::at_once(&game.target, &game.options()),
                    &game.actions()?,
                    &game.options(),
                    seeds,
                    &win,
                )?;
                println!("{}", serde_json::to_string_pretty(&balance)?);
                return Ok(clean(balance.is_clean()));
            }
            let sweep = sweep::run(
                |options| engine::open(&game.target, options),
                engine::at_once(&game.target, &game.options()),
                &game.actions()?,
                &game.options(),
                seeds,
            )?;
            println!("{}", serde_json::to_string_pretty(&sweep)?);
            return Ok(clean(sweep.clean == sweep.runs));
        }
        Command::Play { game, out, .. } => return play(&game, &out),
        Command::Check {
            target,
            seconds,
            seeds,
            win,
            choices,
            score,
        } => {
            let options = OpenOptions::default();
            let open = |options: &OpenOptions| engine::open(&target, options);
            let at_once = engine::at_once(&target, &options);
            let how = Try {
                steps: seconds * 60,
                seeds,
                win,
            };
            if let Some(score) = score {
                let compared =
                    choices::compare_buttons(open, at_once, &options, &how, &choices, &score)?;
                println!("{}", serde_json::to_string_pretty(&compared)?);
                return Ok(clean(compared.findings.is_empty()));
            }
            let checked = check::check(open, at_once, &options, &how)?;
            println!("{}", serde_json::to_string_pretty(&checked)?);
            return Ok(clean(checked.problems.is_empty()));
        }
        Command::Test {
            folder,
            start: true,
            ..
        } => println!("{}", suite::start(&folder)?.display()),
        Command::Test {
            folder,
            only,
            accept,
            ..
        } => {
            let checks = suite::open(&folder, &only)?;
            let at_once = if checks.one_by_one {
                1
            } else {
                engine::at_once(&checks.target, &OpenOptions::default())
            };
            let mut outcomes = test::run(engine::open, at_once, &checks.cases);
            snapshots::check(&folder, &mut outcomes, checks.percent, accept)?;
            outcomes.extend(checks.models());
            let (page, text) = report::write(&folder, &outcomes)?;
            println!("{text}\n{}", page.display());
            return Ok(clean(outcomes.iter().all(Outcome::is_clean)));
        }
        Command::Inspect {
            game,
            find,
            depth,
            limit,
        } => {
            let actions = game.actions()?;
            let game = game.open()?;
            game.play(&actions)?;
            println!("{}", game.inspect(&Look { find, depth, limit })?);
        }
        Command::Measure { game, steps } => {
            let actions = game.actions()?;
            let game = game.open()?;
            game.play(&actions)?;
            let measured = measure::run(game.as_ref(), steps)?;
            println!("{}", serde_json::to_string_pretty(&measured)?);
        }
        Command::Speed { game, against } => {
            let (actions, options) = (game.actions()?, game.options());
            let found = match against {
                Some(other) => {
                    speed::against(engine::open, (&game.target, &other), &actions, &options)?
                }
                None => speed::run(
                    |options| engine::open(&game.target, options),
                    &actions,
                    &options,
                )?,
            };
            println!("{}", serde_json::to_string_pretty(&found)?);
        }
        Command::Path {
            game,
            from,
            to,
            radius,
            tall,
            step,
        } => {
            let walker = Walker {
                radius,
                height: tall,
                step,
            };
            let walk = Walk::new(&from, &to, walker)?;
            let actions = game.actions()?;
            let game = game.open()?;
            game.play(&actions)?;
            let found = game.path(&walk)?;
            println!("{}", serde_json::to_string_pretty(&found)?);
            return Ok(clean(found.all_reached()));
        }
        Command::Terrain { recipe, folder } => {
            let made = terrain::make(&recipe, &folder)?;
            println!("{}", serde_json::to_string_pretty(&made)?);
            return Ok(clean(made.findings.is_empty()));
        }
        Command::Effect {
            kind,
            file,
            colours,
            frames,
            size,
            seconds,
            seed,
            ink,
        } => {
            let default = Recipe::new(kind);
            let default = Recipe {
                seconds: seconds.unwrap_or(default.seconds),
                ..default
            };
            let default = if ink { default.in_ink() } else { default };
            let recipe = Recipe {
                colours: Some(colours)
                    .filter(|all| !all.is_empty())
                    .unwrap_or(default.colours),
                frames: frames.unwrap_or(default.frames),
                size: size.unwrap_or(default.size),
                seconds: default.seconds,
                seed: seed.unwrap_or(default.seed),
                ink: default.ink,
                kind,
            };
            let drawn = recipe.draw()?;
            picture::save(&drawn, &file)?;
            let sheet = recipe.sheet(&drawn, file.display().to_string());
            println!("{}", serde_json::to_string_pretty(&sheet)?);
        }
        Command::Music(MusicCommand::Ideas {
            about,
            feels,
            many,
            seed,
            recordings,
            save,
            style,
            all,
        }) => {
            if all {
                println!("{}", styles().collect::<Vec<_>>().join("\n"));
                return Ok(ExitCode::SUCCESS);
            }
            let ideas = match style {
                Some(style) => vec![idea(&style, &recordings, seed)?],
                None => music_ideas(&about, &feels, many, &recordings, seed)?,
            };
            for it in ideas {
                let odd = if it.is_odd {
                    " (from another world: try it before you say no)"
                } else {
                    ""
                };
                println!("## {}{odd}\n{}\nNot: {}", it.name, it.about, it.avoid);
                if !it.needs.is_empty() {
                    let needs = it.needs.join(" ");
                    println!(
                        "Recordings, if you have none: sh instruments.sh {recordings} {needs}"
                    );
                }
                match &save {
                    Some(folder) => {
                        let file = music::save_idea(&it, folder, &recordings)?;
                        let (file, folder) = (file.display(), folder.display());
                        println!(
                            "Listen: game-mcp music make {file} {folder}/{}\n",
                            it.file()
                        );
                    }
                    None => println!("{}", it.start),
                }
            }
            println!(
                "Each is a whole recipe that `music make` plays as it is; `--save .` writes them as files. Take one, or two that you cross. Keep its players and its rhythm, change the tune until it is yours, and write the other parts of the game with `like`. Nobody can hear this for you: let a person choose between two. instruments.sh is `guide kit/music/instruments.sh`."
            );
        }
        Command::Music(MusicCommand::Make { recipe, folder }) => {
            let made = music::make(&recipe, &folder)?;
            println!("{}", serde_json::to_string_pretty(&made)?);
        }
        Command::Sound(command) => {
            let made = match command {
                SoundCommand::Make { recipe, folder } => sound::make(&recipe, &folder)?,
                SoundCommand::Check { files, like } => sound::check(&files, &like)?,
                SoundCommand::Cut {
                    files,
                    to,
                    before,
                    after,
                    apart,
                    least,
                } => {
                    let how = Cut {
                        before,
                        after,
                        apart,
                        least,
                    };
                    sound::cut(&files, &to, &how)?
                }
            };
            println!("{}", serde_json::to_string_pretty(&made)?);
        }
        Command::Figure {
            recipe,
            file,
            action,
            style,
            height,
            frames,
            trail,
            trail_points,
            ground,
        } => {
            let trail = match (trail, trail_points) {
                (true, _) => Trail::Drawn,
                (_, true) => Trail::Points,
                _ => Trail::None,
            };
            let wish = figure::Wish {
                action,
                style,
                height,
                frames,
                trail,
                ground: ground.as_deref(),
            };
            let sheet = figure::make(&recipe, &file, &wish)?;
            println!("{}", serde_json::to_string_pretty(&sheet)?);
            return Ok(clean(sheet.findings.is_empty()));
        }
        Command::Puppet {
            recipe,
            file,
            height,
            action,
            frames,
            live,
            still,
            parts,
            ground,
        } => {
            if live {
                let told = puppet::live(&recipe, &file, height)?;
                println!("{}", serde_json::to_string_pretty(&told)?);
                return Ok(ExitCode::SUCCESS);
            }
            let wanted = match (still, parts) {
                (true, _) => Wanted::Still,
                (_, true) => Wanted::Parts,
                _ => Wanted::Move(action, frames),
            };
            let sheet = puppet::make(&recipe, &file, height, wanted, ground.as_deref())?;
            println!("{}", serde_json::to_string_pretty(&sheet)?);
        }
        Command::Trace {
            picture,
            file,
            crop,
            without,
            keep,
            detail,
            height,
            background,
        } => {
            let crop = crop
                .map(|four| four.try_into())
                .transpose()
                .map_err(|_| anyhow::anyhow!("crop is left,top,width,height"))?;
            let wish = trace::Wish {
                without: places(&without)?,
                keep: places(&keep)?,
                crop,
                detail,
                background,
            };
            let sheet = tracing::make(&picture, &file, &wish, height)?;
            println!("{}", serde_json::to_string_pretty(&sheet)?);
        }
        Command::Serve {
            folder,
            port,
            record,
            phone,
            seed,
        } => {
            let server = if phone {
                let tell = Phone::new(|line| println!("{line}"));
                StaticServer::for_phones(&folder, phone::home_address()?, port, tell)?
            } else if record {
                StaticServer::recording(&folder, port, Recorder::new(&folder, seed, replayed)?)?
            } else {
                StaticServer::start(&folder, port)?
            };
            println!("{}  (Ctrl+C stops it)", server.url());
            if phone {
                println!(
                    "Open this address on a phone in the same Wi-Fi and play for a minute or two. Everyone there can read this folder until you stop."
                );
            }
            loop {
                std::thread::park();
            }
        }
        Command::App {
            folder,
            out,
            no_open,
        } => {
            let folder = folder.to_str().context("the path is not UTF-8")?;
            let made = engine::app(folder, out.as_deref())?;
            if !no_open {
                app::launch(&made)?;
            }
            println!("{}", made.display());
        }
        Command::Model(ModelCommand::Make {
            recipe,
            file,
            triangles,
        }) => {
            let made = model::make(&recipe, &file, triangles)?;
            println!("{}", serde_json::to_string_pretty(&made)?);
            return Ok(clean(made.findings.is_empty()));
        }
        Command::Model(ModelCommand::Picture {
            recipe,
            file,
            size,
            turn,
            line,
        }) => {
            let turn = turn
                .try_into()
                .map_err(|_| anyhow!("--turn has three numbers: around,down,sideways"))?;
            model::draw(&recipe, &file, Shot { size, turn, line })?;
            println!("{}", file.display());
            return Ok(clean(true));
        }
        Command::Model(ModelCommand::Keep {
            game,
            thing,
            file,
            still,
            share,
            error,
        }) => {
            let (actions, options) = (game.actions()?, game.options());
            let how = Keep {
                thing,
                still,
                share,
                error,
            };
            let kept = keep::keep(&game.target, &actions, &options, &how, &file)?;
            println!("{}", serde_json::to_string_pretty(&kept)?);
        }
        Command::Model(ModelCommand::Check {
            files,
            target,
            triangles,
            materials,
            texture,
        }) => {
            let default = match target {
                Target::Web => Budget::WEB,
                Target::Unity => Budget::UNITY,
            };
            let budget = Budget {
                triangles: triangles.unwrap_or(default.triangles),
                materials: materials.unwrap_or(default.materials),
                texture: texture.unwrap_or(default.texture),
            };
            let checked = Check::new(files, budget)?.run()?;
            println!("{}", serde_json::to_string_pretty(&checked)?);
            return Ok(clean(checked.is_clean()));
        }
        Command::Ideas {
            check: Some(plan), ..
        } => {
            let text = fs::read_to_string(&plan)
                .with_context(|| format!("could not read {}", plan.display()))?;
            let findings = Plan::read(&text)?.findings();
            println!("{}", serde_json::to_string_pretty(&findings)?);
            return Ok(clean(findings.is_empty()));
        }
        Command::Ideas { all: true, .. } => {
            for way in ideas::ways() {
                println!("{way}");
            }
            for activity in ideas::activities() {
                println!("\n{}", activity.name);
                for way in &activity.ways {
                    println!("  {way}");
                }
            }
            for genre in ideas::genres() {
                println!("\n{genre}");
            }
        }
        Command::Ideas {
            about,
            parts,
            avoid,
            genre,
            together,
            many,
            seed,
            save,
            check: None,
            all: false,
        } => {
            let wish = Wish {
                about,
                parts,
                avoid,
                genre,
                is_together: together,
                many,
                seed,
            };
            println!("{}", ideas::page(&wish)?);
            if let Some(folder) = save {
                println!(
                    "\n{}",
                    guide::save_plan(&wish.about, &ideas::deal(&wish)?, &folder)?
                );
            }
        }
        Command::Hud {
            check: Some(file), ..
        } => {
            let findings = hud::read(&file)?.findings();
            println!("{}", serde_json::to_string_pretty(&findings)?);
            return Ok(clean(findings.is_empty()));
        }
        Command::Hud {
            list: Some(what), ..
        } => println!("{}", hud_list(what)),
        Command::Hud { genre: None, .. } => println!("{}", hud_list(HudList::Genres)),
        Command::Hud {
            genre: Some(genre),
            screen,
            has,
            language,
            folder,
            look: wanted,
            place,
            style,
            thing,
            colours,
            hero,
            seed,
            ..
        } => {
            let plan = plan::Plan::of(&genre, screen, &has, language)?;
            let Some(folder) = folder else {
                println!("{}\n{}", plan.told(), plan::ways_told(&plan, seed));
                return Ok(ExitCode::SUCCESS);
            };
            let known = plan.genre.clone();
            let plan = hud::plan_in(&folder)?.unwrap_or(plan);
            let code = guide::hud_code(plan.kind())?;
            if wanted.as_deref() == Some("all") {
                ensure!(
                    place.is_none(),
                    "all looks are shown where they belong: leave out --place"
                );
                let made = hud::write_all(&plan, &known, &code, hero.as_deref(), &folder)?;
                println!("{} looks: game-mcp serve {}", made.len(), folder.display());
                return Ok(clean(made.iter().all(|it| it.findings.is_empty())));
            }
            let dress = if style.is_some() || thing.is_some() {
                let thing = thing.map_or_else(|| plan::thing_for(&genre, seed), Ok)?;
                hud::Dress::Framed(Skin::new(
                    style.unwrap_or(Style::Flat),
                    thing,
                    &colours,
                    seed,
                )?)
            } else {
                let mut look = wanted.map_or_else(|| look_for(&known, seed), |it| look(&it))?;
                if let Some(place) = place {
                    ensure!(
                        plan.kind() == plan::Kind::Loot,
                        "--place is for a game with a bag: action rpg, looter or mmorpg"
                    );
                    look.place = hud::place(&place)?;
                }
                hud::Dress::Look(look.with_colours(&colours)?)
            };
            let made = hud::write(&plan, &dress, &code, hero.as_deref(), &folder)?;
            println!("{}", serde_json::to_string_pretty(&made)?);
            return Ok(clean(made.findings.is_empty()));
        }
        Command::Guide {
            topic,
            copy_to: None,
        } => println!("{}", guide::read(&topic)?),
        Command::Guide {
            topic,
            copy_to: Some(folder),
        } => println!("{}", guide::copy(&topic, &folder)?),
        Command::Mcp => mcp::serve()?,
    }
    Ok(ExitCode::SUCCESS)
}

fn hud_list(what: HudList) -> String {
    let all: Vec<String> = match what {
        HudList::Genres => plan::genre_names(),
        HudList::Elements => plan::elements().iter().map(ToString::to_string).collect(),
        HudList::Settings => plan::settings().iter().map(ToString::to_string).collect(),
        HudList::Screens => plan::screens().iter().map(ToString::to_string).collect(),
        HudList::Icons => icon_names().into_iter().map(str::to_owned).collect(),
        HudList::Looks => looks().iter().map(ToString::to_string).collect(),
        HudList::Ways => plan::ways().iter().map(ToString::to_string).collect(),
    };
    all.join("\n")
}

/// Plays a new tape once and says if the game came out the same.
fn replayed(tape: &Path) -> String {
    let played = || {
        let target = tape.to_str().context("the path is not UTF-8")?;
        let script = script::parse("tape")?;
        engine::open(target, &OpenOptions::default())?.play(&script)
    };
    let said = match played() {
        Ok((report, _)) if report.failed.is_empty() => "it plays the same".to_owned(),
        Ok((report, _)) => format!("but it plays differently: {}", report.failed.join("; ")),
        Err(error) => format!("but it could not be played: {error:#}"),
    };
    let said = format!("saved {}, {said}", tape.display());
    println!("{said}");
    said
}

fn clean(yes: bool) -> ExitCode {
    ExitCode::from(if yes { 0 } else { 3 })
}

fn play(game: &GameArgs, out: &Path) -> Result<ExitCode> {
    let actions = game.actions()?;
    let (report, shots) = game.open()?.play(&actions)?;
    if !shots.is_empty() {
        std::fs::create_dir_all(out)?;
    }
    let mut files = Vec::with_capacity(shots.len());
    // A loop, not a map: each step writes a file and may fail.
    for shot in shots {
        let path = out.join(format!("{}.{}", shot.name, shot.format.extension()));
        std::fs::write(&path, shot.bytes)
            .with_context(|| format!("could not write {}", path.display()))?;
        files.push(path);
    }
    let mut printed = serde_json::to_value(&report)?;
    printed["shots"] = json!(files);
    println!("{}", serde_json::to_string_pretty(&printed)?);
    Ok(clean(report.is_clean()))
}

/// Places written as x,y.
fn places(all: &[String]) -> Result<Vec<[u32; 2]>> {
    all.iter()
        .map(|place| {
            let (x, y) = place.split_once(',').context("a place is x,y")?;
            Ok([x.trim().parse()?, y.trim().parse()?])
        })
        .collect()
}
