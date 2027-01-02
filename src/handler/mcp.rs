//! The MCP server: a few tools over one open game.

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

use anyhow::{Context, Result, bail};
use base64::{Engine, prelude::BASE64_STANDARD};
use rmcp::{
    ErrorData, ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock},
    schemars, tool, tool_handler, tool_router,
};
use serde::Deserialize;
use serde_json::Value;

use crate::{
    adapter::{
        app, engine,
        files::model::{Budget, Check},
        guide,
    },
    domain::{
        ideas::{self, Plan, Wish},
        report::{Format, Report, Shot},
        script,
        walk::{Walk, Walker},
    },
    port::{Game, Look, OpenOptions},
    usecase::{
        check::{self, Try},
        choices, measure, speed, sweep,
    },
};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct OpenParams {
    /// Folder with index.html or of a Unity project, localhost URL, or tape (guide: tape).
    target: String,
    /// Same seed, same result. Default 1.
    seed: Option<u32>,
    /// Pixels, web only. Default 1280.
    width: Option<u32>,
    /// Pixels, web only. Default 720.
    height: Option<u32>,
    /// How many play together, web only, at most 8.
    players: Option<usize>,
    /// A touch screen, web only: tap and click use a finger.
    touch: Option<bool>,
    /// Draw with the real graphics card, web only: for heavy scenes, WebGPU.
    gpu: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct PlayParams {
    /// Actions separated by spaces. Time moves only on step, 60 a second.
    /// Keys: press:Enter hold:KeyD release:KeyD (KeyboardEvent.code). Pointer: tap:x,y; web only: move:x,y
    /// drag:x1,y1,x2,y2 wheel:dy touch:finger,x,y (down, or moved) lift:finger pad:a stick:left,x,y (gamepad; guide: feel). Page, web only:
    /// click:Start+game (its words or #id; + is a space) type:Ann layout hud (cut
    /// off? unreadable? guide: hud) watch (does anything jump, blink
    /// or overlap from here on? also watch:picture, watch:-arrow) look:hero (is the picture right? guide: look)
    /// sheet (each thing alone, all sides; sheet:chair: one). Time: step:60, or for online games wait:500 (real ms) and
    /// until:players>=2 (real time, 10 s at most). Look: shot:name size:390x844.
    /// Check: expect:score>=10, a path in the state (hero.hp, enemies.length) or scene, with = != > >= < <=.
    /// Online, web only: away:3000 (tab hidden) player:2 (acts next) net:200 (ms of lag) net:offline net:online.
    /// keep:gold twice fails if it changed (players added up). reload (web): page anew, saves stay.
    /// With a tape open: tape. Empty reads the state only.
    script: String,
    /// Code that plays at `bot:<most steps>` in the script until the scene changes (`bot:600,live` at normal
    /// speed, for a server): JavaScript, or C# in Unity, returns the keys that are down (guide: bot).
    bot: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct InspectParams {
    /// The #id, or part of a name or type (Light, Camera, enemy). Empty shows the tree.
    find: Option<String>,
    /// Default 4.
    depth: Option<u32>,
    /// Default 60.
    limit: Option<u32>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct PathParams {
    /// The #id or name of the walker.
    from: String,
    /// The #id, or part of a name: all that match are tried (coin, enemy, door).
    to: String,
    /// Size of the walker in game units. Defaults: radius 0.4, height 1.8.
    radius: Option<f64>,
    height: Option<f64>,
    /// Highest edge it steps onto. Default 0.4.
    step: Option<f64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct SetParams {
    /// The #id or exact name.
    object: String,
    /// Web: position.x, visible, material.color, intensity. Unity: active, position, Light.intensity, Hero._speed.
    property: String,
    /// The value as JSON: 1.5, true, "#ff0000", [0, 1, 0].
    value: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct MeasureParams {
    /// 1 to 600. Default 120.
    steps: Option<u32>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct EvalParams {
    /// JavaScript (scene, camera, renderer, game), or C# in Unity: an expression, or statements with return.
    code: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct SpeedParams {
    /// As in open.
    target: String,
    /// As in play: ends on the frame to time.
    script: Option<String>,
    /// Another build to compare.
    against: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct SweepParams {
    /// As in open.
    target: String,
    /// As in play.
    script: String,
    /// As in play.
    bot: Option<String>,
    /// 1 to 200. Default 10.
    seeds: Option<u32>,
    seed: Option<u32>,
    /// Scene of a won game: compare skilled, careless, hasty and idle players.
    win: Option<String>,
    /// Or: does it matter what the player chooses? (guide: balance)
    choices: Option<Vec<String>>,
    score: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct ModelParams {
    /// Paths. Several are the parts of one character.
    files: Vec<PathBuf>,
    /// The budget for Unity.
    unity: Option<bool>,
    /// Most, all files together.
    triangles: Option<usize>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct IdeasParams {
    about: Option<String>,
    /// Its activities; one alone is shown as many games.
    parts: Option<Vec<String>>,
    /// horror, idle...
    genre: Option<String>,
    /// For several.
    together: Option<bool>,
    many: Option<usize>,
    /// timing, tap...
    avoid: Option<Vec<String>>,
    seed: Option<u32>,
    /// JSON: are its parts too alike? (guide: ideas)
    plan: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct GuideParams {
    /// workflow, techniques, genres, online, kit/web/path.js... Empty lists them.
    topic: Option<String>,
    /// Copies a kit/ file into this folder instead of returning it. Never overwrites.
    copy_to: Option<PathBuf>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct AppParams {
    /// Folder of a web game or a Unity project.
    folder: String,
    /// Also start it, on the person's screen. Default true.
    open: Option<bool>,
}

#[derive(Clone, Default)]
struct GameServer {
    game: Arc<Mutex<Slot>>,
}

impl GameServer {
    /// The tools without what no agent needs: the JSON Schema version, which is the default of MCP, the size of a number
    /// in Rust, and `null` for what may be left out. Every agent pays for it in every conversation.
    fn short_tools() -> ToolRouter<Self> {
        let mut tools = Self::tool_router();
        for route in tools.map.values_mut() {
            let schema = Arc::make_mut(&mut route.attr.input_schema);
            schema.remove("$schema");
            let fields = schema.get_mut("properties").and_then(Value::as_object_mut);
            for field in fields
                .into_iter()
                .flat_map(|it| it.values_mut())
                .filter_map(Value::as_object_mut)
            {
                field.remove("format");
                field.remove("minimum");
                if let Some([kind, Value::String(null)]) = field
                    .get("type")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    && null == "null"
                {
                    let kind = kind.clone();
                    field.insert("type".to_owned(), kind);
                }
            }
        }
        tools
    }
}

#[tool_handler(router = Self::short_tools())]
impl ServerHandler for GameServer {}

#[tool_router]
impl GameServer {
    #[tool(
        description = "Open a web or Unity game paused at its first frame; closes the one before. Again after a change of code. With a window.game hook (guide: hook) the state is richer. Returns scene, state and errors."
    )]
    async fn open(
        &self,
        Parameters(params): Parameters<OpenParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |slot| {
            let default = OpenOptions::default();
            let options = OpenOptions {
                seed: params.seed.unwrap_or(default.seed),
                width: params.width.unwrap_or(default.width),
                height: params.height.unwrap_or(default.height),
                players: params.players.unwrap_or(default.players),
                touch: params.touch.unwrap_or(default.touch),
                gpu: params.gpu.unwrap_or(default.gpu),
                ..default
            };
            *slot = None;
            let game = engine::open(&params.target, &options)?;
            let result = game.play(&[])?;
            *slot = Some(game);
            played(result)
        })
        .await
    }

    #[tool(
        description = "Drive the open game with a script; returns scene, state, errors, failed checks and screenshots."
    )]
    async fn play(
        &self,
        Parameters(params): Parameters<PlayParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |slot| {
            let actions = script::parse_with_bot(&params.script, params.bot.as_deref())?;
            played(opened(slot)?.play(&actions)?)
        })
        .await
    }

    #[tool(
        description = "The scene as text: a tree of objects with position, material, place on screen, and why something is NOT SEEN; or all about one object. three.js, PixiJS, Phaser, Unity."
    )]
    async fn inspect(
        &self,
        Parameters(params): Parameters<InspectParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |slot| {
            let default = Look::default();
            let look = Look {
                find: params.find.unwrap_or(default.find),
                depth: params.depth.unwrap_or(default.depth),
                limit: params.limit.unwrap_or(default.limit).clamp(1, 500),
            };
            said(opened(slot)?.inspect(&look)?)
        })
        .await
    }

    #[tool(
        description = "Path finding over the 3D scene: can a walker reach these objects, how far, where does it get stuck?"
    )]
    async fn path(
        &self,
        Parameters(params): Parameters<PathParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |slot| {
            let default = Walker::default();
            let walker = Walker {
                radius: params.radius.unwrap_or(default.radius),
                height: params.height.unwrap_or(default.height),
                step: params.step.unwrap_or(default.step),
            };
            let walk = Walk::new(&params.from, &params.to, walker)?;
            said(serde_json::to_string(&opened(slot)?.path(&walk)?)?)
        })
        .await
    }

    #[tool(
        description = "Try a value in the running game. Returns before -> after. Nothing is saved."
    )]
    async fn set(
        &self,
        Parameters(params): Parameters<SetParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |slot| {
            // Plain words such as red are not JSON, and mean themselves.
            let value =
                serde_json::from_str(&params.value).unwrap_or_else(|_| params.value.clone().into());
            said(opened(slot)?.set(&params.object, &params.property, &value)?)
        })
        .await
    }

    #[tool(
        description = "Play some steps and report time without the graphics card, draw calls, triangles, network traffic, leaks, the heaviest objects, and a fix for each finding."
    )]
    async fn measure(
        &self,
        Parameters(params): Parameters<MeasureParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |slot| {
            let steps = params.steps.unwrap_or(120);
            said(measure::run(opened(slot)?, steps)?.to_string())
        })
        .await
    }

    #[tool(description = "Run code inside the open game and return its value.")]
    async fn eval(
        &self,
        Parameters(params): Parameters<EvalParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |slot| said(opened(slot)?.eval(&params.code)?))
            .await
    }

    #[tool(
        description = "Time a frame of a web game on the real graphics card: fps, and what takes the time. Closes the game."
    )]
    async fn speed(
        &self,
        Parameters(params): Parameters<SpeedParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |slot| {
            let actions = script::parse(params.script.as_deref().unwrap_or_default())?;
            let options = OpenOptions::default();
            *slot = None;
            let found = match params.against {
                Some(other) => {
                    speed::against(engine::open, (&params.target, &other), &actions, &options)?
                }
                None => speed::run(
                    |options| engine::open(&params.target, options),
                    &actions,
                    &options,
                )?,
            };
            said(found.to_string())
        })
        .await
    }

    #[tool(
        description = "Play one script with many seeds, each in a new game: how they end, which fail, and the spread of every number. Empty script: finds where the game breaks. Closes the game."
    )]
    async fn sweep(
        &self,
        Parameters(params): Parameters<SweepParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |slot| {
            let actions = script::parse_with_bot(&params.script, params.bot.as_deref())?;
            let default = OpenOptions::default();
            let options = OpenOptions {
                seed: params.seed.unwrap_or(default.seed),
                ..default
            };
            *slot = None;
            let compares = match (params.choices, params.score) {
                (Some(choices), Some(score)) => Some((choices, score)),
                (Some(_), None) => {
                    bail!("`score` is missing: the number in the state that a player wants more of")
                }
                (None, _) => None,
            };
            if actions.is_empty() {
                let how = Try {
                    steps: 90 * 60,
                    seeds: params.seeds.unwrap_or(4),
                    win: params.win,
                };
                let open = |options: &OpenOptions| engine::open(&params.target, options);
                let at_once = engine::at_once(&params.target, &options);
                if let Some((buttons, score)) = compares {
                    let compared =
                        choices::compare_buttons(open, at_once, &options, &how, &buttons, &score)?;
                    return said(serde_json::to_string(&compared)?);
                }
                let checked = check::check(open, at_once, &options, &how)?;
                return said(serde_json::to_string(&checked)?);
            }
            if let Some((choices, score)) = compares {
                let compared = choices::compare(
                    |options| engine::open(&params.target, options),
                    engine::at_once(&params.target, &options),
                    &actions,
                    &options,
                    params.seeds.unwrap_or(10),
                    &choices,
                    &score,
                )?;
                return said(serde_json::to_string(&compared)?);
            }
            if let Some(win) = params.win {
                let balance = sweep::balance(
                    |options| engine::open(&params.target, options),
                    engine::at_once(&params.target, &options),
                    &actions,
                    &options,
                    params.seeds.unwrap_or(10),
                    &win,
                )?;
                return said(serde_json::to_string(&balance)?);
            }
            let sweep = sweep::run(
                |options| engine::open(&params.target, options),
                engine::at_once(&params.target, &options),
                &actions,
                &options,
                params.seeds.unwrap_or(10),
            )?;
            said(serde_json::to_string(&sweep)?)
        })
        .await
    }

    #[tool(
        description = "Check 3D model files (.glb, .gltf): triangles, size, bones, textures, and what to repair."
    )]
    async fn model(
        &self,
        Parameters(params): Parameters<ModelParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |_| {
            let default = if params.unity.unwrap_or(false) {
                Budget::UNITY
            } else {
                Budget::WEB
            };
            let budget = Budget {
                triangles: params.triangles.unwrap_or(default.triangles),
                ..default
            };
            said(serde_json::to_string(
                &Check::new(params.files, budget)?.run()?,
            )?)
        })
        .await
    }

    #[tool(
        description = "Before you design gameplay: ways to play any activity in any genre, and a plan."
    )]
    async fn ideas(
        &self,
        Parameters(params): Parameters<IdeasParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |_| {
            if let Some(plan) = params.plan {
                return said(serde_json::to_string(&Plan::read(&plan)?.findings())?);
            }
            let wish = Wish {
                about: params.about.unwrap_or_default(),
                parts: params.parts.unwrap_or_default(),
                avoid: params.avoid.unwrap_or_default(),
                genre: params.genre,
                is_together: params.together.unwrap_or(false),
                many: params.many,
                seed: params.seed.unwrap_or(1).into(),
            };
            said(ideas::page(&wish)?)
        })
        .await
    }

    #[tool(
        description = "Short how-to: workflow, genres, online, 2D, light, the hook, techniques (AI, movement, saves...) with tested code to copy (kit/...)."
    )]
    async fn guide(
        &self,
        Parameters(params): Parameters<GuideParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |_| {
            let topic = params.topic.unwrap_or_default();
            said(match params.copy_to {
                Some(folder) => guide::copy(&topic, &folder)?,
                None => guide::read(&topic)?,
            })
        })
        .await
    }

    #[tool(
        description = "For a person to play: make the game a Mac app in its Build folder and start it. Unity takes minutes. Closes the open game."
    )]
    async fn app(
        &self,
        Parameters(params): Parameters<AppParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |slot| {
            *slot = None;
            let made = engine::app(&params.folder, None)?;
            if params.open.unwrap_or(true) {
                app::launch(&made)?;
            }
            said(made.display().to_string())
        })
        .await
    }

    #[tool(description = "Close the open game.")]
    async fn close(&self) -> Result<CallToolResult, ErrorData> {
        *self.game.lock().unwrap_or_else(PoisonError::into_inner) = None;
        Ok(CallToolResult::success(vec![ContentBlock::text("closed")]))
    }
}

impl GameServer {
    /// Runs blocking work off the protocol thread. A failure is a tool result the agent can
    /// read and act on, not a protocol error.
    async fn run(
        &self,
        work: impl FnOnce(&mut Slot) -> Result<Vec<ContentBlock>> + Send + 'static,
    ) -> Result<CallToolResult, ErrorData> {
        let game = Arc::clone(&self.game);
        let outcome = tokio::task::spawn_blocking(move || {
            work(&mut game.lock().unwrap_or_else(PoisonError::into_inner))
        })
        .await
        .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(match outcome {
            Ok(content) => CallToolResult::success(content),
            Err(error) => CallToolResult::error(vec![ContentBlock::text(format!("{error:#}"))]),
        })
    }
}

type Slot = Option<Box<dyn Game>>;

fn opened(slot: &Slot) -> Result<&dyn Game> {
    slot.as_deref()
        .map(|game| game as &dyn Game)
        .context("no game is open; call open first")
}

fn said(text: String) -> Result<Vec<ContentBlock>> {
    Ok(vec![ContentBlock::text(text)])
}

fn played((report, shots): (Report, Vec<Shot>)) -> Result<Vec<ContentBlock>> {
    let text = serde_json::to_string(&report)?;
    // A model sees only the first picture of a video.
    let images = shots
        .into_iter()
        .filter(|shot| shot.format == Format::Png)
        .map(|shot| ContentBlock::image(BASE64_STANDARD.encode(shot.bytes), "image/png"));
    Ok(std::iter::once(ContentBlock::text(text))
        .chain(images)
        .collect())
}

/// Serves MCP on stdin and stdout until the client hangs up.
pub fn serve() -> Result<()> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
            GameServer::default()
                .serve(rmcp::transport::stdio())
                .await?
                .waiting()
                .await?;
            Ok(())
        })
}
