//! The MCP server: three tools over one open game.

use std::sync::{Arc, Mutex, PoisonError};

use anyhow::{Context, Result};
use base64::{Engine, prelude::BASE64_STANDARD};
use rmcp::{
    ErrorData, ServiceExt,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock},
    schemars, tool, tool_router,
};
use serde::Deserialize;

use crate::{
    game::{self, Game, OpenOptions, Report, Shot},
    script,
};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct OpenParams {
    /// Folder of a web game (with an index.html), folder of a Unity project, or a localhost URL.
    target: String,
    /// Random seed. The same seed and script give the same result. Default 1.
    seed: Option<u32>,
    /// Viewport width in pixels, web only. Default 1280.
    width: Option<u32>,
    /// Viewport height in pixels, web only. Default 720.
    height: Option<u32>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct PlayParams {
    /// Actions separated by spaces: press:Enter hold:ArrowRight step:60 release:ArrowRight tap:640,360 shot:name
    /// expect:score>=10. An expect names a field of the state (hero.hp, enemies.0.x, enemies.length) or scene,
    /// with = != > >= < or <=. It does not stop the script; what did not hold is listed in `failed`.
    /// Keys are KeyboardEvent.code values. Time moves only on step (usually 60 steps a second).
    /// Empty reads the state only.
    script: String,
}

#[derive(Clone, Default)]
struct GameServer {
    game: Arc<Mutex<Option<Box<dyn Game>>>>,
}

#[tool_router(server_handler)]
impl GameServer {
    #[tool(
        description = "Open a web or Unity game paused at its first frame, closing any game already open. Open it again to load changed code. A Unity project must already be open in the Editor. Returns scene, state and errors."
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
                ..default
            };
            *slot = None;
            let game = game::open(&params.target, &options)?;
            let result = game.play(&[])?;
            *slot = Some(game);
            Ok(result)
        })
        .await
    }

    #[tool(
        description = "Drive the open game with a script, then return scene, state, errors, failed expectations and any screenshots taken."
    )]
    async fn play(
        &self,
        Parameters(params): Parameters<PlayParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.run(move |slot| {
            let actions = script::parse(&params.script)?;
            slot.as_ref()
                .context("no game is open; call open first")?
                .play(&actions)
        })
        .await
    }

    #[tool(description = "Close the open game: its browser, or Play Mode in Unity.")]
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
        work: impl FnOnce(&mut Option<Box<dyn Game>>) -> Result<(Report, Vec<Shot>)> + Send + 'static,
    ) -> Result<CallToolResult, ErrorData> {
        let game = Arc::clone(&self.game);
        let outcome = tokio::task::spawn_blocking(move || {
            work(&mut game.lock().unwrap_or_else(PoisonError::into_inner))
        })
        .await
        .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(match outcome {
            Ok((report, shots)) => {
                let text = serde_json::to_string(&report)
                    .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
                let images = shots
                    .into_iter()
                    .map(|shot| ContentBlock::image(BASE64_STANDARD.encode(shot.png), "image/png"));
                CallToolResult::success(
                    std::iter::once(ContentBlock::text(text))
                        .chain(images)
                        .collect(),
                )
            }
            Err(error) => CallToolResult::error(vec![ContentBlock::text(format!("{error:#}"))]),
        })
    }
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
