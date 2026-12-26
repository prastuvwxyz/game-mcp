//! Turns a web game's folder into a Mac app: a copy of the game, and of this program to show it.
//!
//! The copy finds the game next to itself ([`bundled_game`]) and opens it in a window of its own.

use std::{
    env,
    fs::{self, File},
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, ensure};

use crate::tape;

/// Where apps go inside the game's folder.
pub const FOLDER: &str = "Build";
const GAME: &str = "Contents/Resources/game";

/// Makes `<out>/<title of the page>.app` and returns its path.
pub fn pack(game: &Path, out: &Path) -> Result<PathBuf> {
    let game = game
        .canonicalize()
        .with_context(|| format!("no such folder: {}", game.display()))?;
    let page = fs::read_to_string(game.join("index.html"))
        .with_context(|| format!("{} has no index.html", game.display()))?;
    let folder_name = game
        .file_name()
        .map(|name| name.to_string_lossy().into_owned());
    let name = title(&page)
        .or(folder_name)
        .context("the page has no title")?;
    let app = bundle_path(out, &name)?;
    let programs = app.join("Contents/MacOS");
    fs::create_dir_all(&programs)?;
    fs::write(app.join("Contents/Info.plist"), info(&name))?;
    fs::copy(env::current_exe()?, programs.join("game"))?;
    copy(&game, &app.join(GAME))?;
    if cfg!(target_os = "macos") {
        // For this Mac only; to give it to others it needs a paid Apple signature.
        let signed = Command::new("codesign")
            .args(["--force", "--sign", "-"])
            .arg(&app)
            .output()?;
        ensure!(
            signed.status.success(),
            "could not sign the app: {}",
            String::from_utf8_lossy(&signed.stderr).trim()
        );
    }
    Ok(app)
}

/// `Build` in the game's folder. A downloaded game may have made it a link to somewhere else, such as
/// `/Applications`, where nothing of ours belongs.
pub fn default_folder(game: &Path) -> Result<PathBuf> {
    own_folder(game, FOLDER)
}

/// A folder of ours inside the game's. Refuses a link to somewhere else.
pub(crate) fn own_folder(game: &Path, name: &str) -> Result<PathBuf> {
    let folder = game.join(name);
    ensure!(
        !folder.is_symlink(),
        "{} is a link to another folder",
        folder.display()
    );
    Ok(folder)
}

/// `<out>/<name>.app`, with an older one taken away, but only one that was made here: a note beside
/// the app says so. The name comes from the game, so it could be that of any app.
pub fn bundle_path(out: &Path, name: &str) -> Result<PathBuf> {
    let name = name.replace(['/', ':'], "-");
    let name = name.trim().trim_start_matches('.');
    ensure!(!name.is_empty(), "the game has no name");
    fs::create_dir_all(out).with_context(|| format!("could not make {}", out.display()))?;
    let out = out.canonicalize()?;
    let app = out.join(format!("{name}.app"));
    let note = out.join(format!(".{name}.game-mcp"));
    let noted = fs::symlink_metadata(&note).is_ok_and(|note| note.is_file());
    if let Ok(old) = fs::symlink_metadata(&app) {
        ensure!(
            noted && old.is_dir(),
            "{} was not made by game-mcp; move it away first",
            app.display()
        );
        fs::remove_dir_all(&app)?;
    }
    if !noted {
        // Never through a link that is already there.
        File::create_new(&note).with_context(|| format!("could not make {}", note.display()))?;
    }
    Ok(app)
}

/// Starts the app. A new one each time: an older build may still be running.
pub fn launch(app: &Path) -> Result<()> {
    let opened = Command::new("open").arg("-n").arg(app).status()?;
    ensure!(opened.success(), "could not open {}", app.display());
    Ok(())
}

/// The game inside the app this program runs from, if it does.
pub fn bundled_game() -> Option<PathBuf> {
    let program = env::current_exe().ok()?.canonicalize().ok()?;
    let app = program.ancestors().nth(3)?;
    Some(app.join(GAME)).filter(|game| game.join("index.html").is_file())
}

/// What the page calls itself.
pub fn title(page: &str) -> Option<String> {
    let (_, rest) = page.split_once("<title>")?;
    let (title, _) = rest.split_once("</title>")?;
    let title = title.replace("&amp;", "&");
    Some(title.trim().to_owned()).filter(|title| !title.is_empty())
}

/// The same port every time: a browser keeps a game's saves by address.
pub fn port(name: &str) -> u16 {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    20_000 + (hasher.finish() % 20_000) as u16
}

/// Copies what the game can load. Hidden files such as `.env` and `.git` are never part of a game.
fn copy(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    // A loop, not a map: each step writes and may fail.
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        let kind = entry.file_type()?;
        if name.to_string_lossy().starts_with('.')
            || name == "node_modules"
            || name == FOLDER
            || name == tape::FOLDER
        {
            continue;
        }
        if kind.is_dir() {
            copy(&entry.path(), &to.join(name))?;
        } else if kind.is_file() {
            fs::copy(entry.path(), to.join(name))?;
        }
    }
    Ok(())
}

fn info(name: &str) -> String {
    let id: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let name = name
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>{name}</string>
<key>CFBundleIdentifier</key><string>game-mcp.{id}</string>
<key>CFBundleExecutable</key><string>game</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>1.0</string>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSAppTransportSecurity</key><dict><key>NSAllowsLocalNetworking</key><true/></dict>
</dict></plist>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_names_the_app() {
        assert_eq!(
            title("<head><title> Tom &amp; Jerry </title>").as_deref(),
            Some("Tom & Jerry")
        );
        assert_eq!(title("<title></title>"), None);
        assert_eq!(title("<h1>no title</h1>"), None);
        assert!(info("Tom & Jerry").contains("<string>Tom &amp; Jerry</string>"));
        assert!(info("Tom & Jerry").contains("game-mcp.tom---jerry"));
    }

    #[test]
    fn a_game_keeps_its_port() {
        assert_eq!(port("Arena"), port("Arena"));
        assert_ne!(port("Arena"), port("Village"));
        assert!(port("Arena") >= 20_000);
    }

    #[test]
    fn only_an_app_made_here_is_replaced() {
        let out = tempfile::tempdir().unwrap();
        let theirs = out.path().join("Mail.app/Contents");
        fs::create_dir_all(&theirs).unwrap();
        fs::write(theirs.join("Info.plist"), "").unwrap();
        let error = bundle_path(out.path(), "Mail").unwrap_err();
        assert!(format!("{error}").contains("not made by game-mcp"));
        assert!(theirs.join("Info.plist").is_file());

        let ours = bundle_path(out.path(), "Cat").unwrap();
        fs::create_dir(&ours).unwrap();
        assert_eq!(bundle_path(out.path(), "Cat").unwrap(), ours);
        assert!(!ours.exists());

        let safe = bundle_path(out.path(), "../a:b").unwrap();
        assert_eq!(safe.parent().unwrap(), out.path().canonicalize().unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn links_in_a_game_lead_nowhere() {
        use std::os::unix::fs::symlink;
        let (game, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let kept = other.path().join("kept");
        fs::write(&kept, "1").unwrap();
        symlink(other.path(), game.path().join(FOLDER)).unwrap();
        assert!(default_folder(game.path()).is_err());

        symlink(other.path(), game.path().join("Cat.app")).unwrap();
        File::create(game.path().join(".Cat.game-mcp")).unwrap();
        assert!(bundle_path(game.path(), "Cat").is_err());
        symlink(&kept, game.path().join(".Dog.game-mcp")).unwrap();
        assert!(bundle_path(game.path(), "Dog").is_err());
        assert_eq!(fs::read_to_string(&kept).unwrap(), "1");
    }
}
