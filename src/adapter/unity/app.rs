//! Builds a Unity project as an app.

use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};

use super::{
    PACKAGE,
    editor::{Editor, find_cli},
};
use crate::adapter::app;
/// Builds the project as a Mac app with Unity's own `unity build`, in an Editor without a window.
pub fn build_app(project: &Path, out: &Path) -> Result<PathBuf> {
    build_app_with(find_cli(), project, out)
}

/// Like [`build_app`], with the path of the `unity` command line given.
pub fn build_app_with(cli: PathBuf, project: &Path, out: &Path) -> Result<PathBuf> {
    let editor = Editor {
        cli,
        project: project.canonicalize()?,
        started: Cell::new(false),
    };
    ensure!(
        !editor.is_open(),
        "Unity opens a project once: close the Editor that has {} open, then try again",
        editor.project.display()
    );
    let name = product_name(&editor.project)?;
    let path = app::bundle_path(out, &name)?;
    let output = path.to_str().context("the path is not UTF-8")?;
    let mut flags = vec!["--target", "StandaloneOSX", "--output", output, "--no-tail"];
    // The package also builds a game that is all code and has no scene; Unity by itself does not.
    if editor.packages()?.contains(PACKAGE) {
        flags.extend(["--execute-method", "GameMcp.AppBuild.Run"]);
    }
    editor.cli(&["build"], &flags)?;
    ensure!(path.exists(), "Unity built nothing at {output}");
    Ok(path)
}

fn product_name(project: &Path) -> Result<String> {
    let settings = fs::read_to_string(project.join("ProjectSettings/ProjectSettings.asset"))
        .context("the project has no ProjectSettings/ProjectSettings.asset")?;
    settings
        .lines()
        .find_map(|line| line.trim().strip_prefix("productName:"))
        .map(|name| name.trim().trim_matches(['"', '\'']).to_owned())
        .context("the project has no product name")
}
