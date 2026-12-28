//! The recordings and sounds of a game.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
    thread,
};

use anyhow::{Context, Result, ensure};
use serde::Serialize;

use super::{audio, write_own};
use crate::domain::sound::{Cut, Recipe, Recording, Sound, Told, tell, unlike};

/// Which files belong to which sound, for `kit/web/sound.js`.
const LIST: &str = "sounds.json";

#[derive(Debug, Serialize)]
pub struct Made {
    pub file: String,
    /// The recordings in it: read them, a name can lie.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub from: Vec<String>,
    #[serde(flatten)]
    pub told: Told,
}

/// Writes every version of every sound of a recipe into a folder, and the list of them.
pub fn make(recipe: &Path, folder: &Path) -> Result<Vec<Made>> {
    let text = fs::read_to_string(recipe)
        .with_context(|| format!("could not read {}", recipe.display()))?;
    let folder_of = recipe
        .parent()
        .filter(|it| !it.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let recipe = Recipe::read(&text)?;
    let files = recipe
        .things
        .iter()
        .map(|(name, files)| {
            let files = files
                .all()
                .iter()
                .map(|file| alike(file, folder_of))
                .collect::<Result<Vec<_>>>()
                .with_context(|| format!("`{name}` in `things`"))?;
            Ok((name.clone(), files.into_iter().flatten().collect()))
        })
        .collect::<Result<BTreeMap<_, Vec<_>>>>()?;
    let things = files
        .iter()
        .map(|(name, files)| Ok((name.clone(), shared(files, |file| load(file))?)))
        .collect::<Result<BTreeMap<_, _>>>()?;
    let counts = files
        .iter()
        .map(|(name, files)| (name.clone(), files.len()))
        .collect::<BTreeMap<_, _>>();
    let all = recipe
        .sounds
        .iter()
        .flat_map(|(name, sound)| (1..=sound.versions).map(move |version| (name, sound, version)))
        .collect::<Vec<_>>();
    let made = shared(&all, |&(name, sound, version): &(&String, &Sound, u32)| {
        let samples = sound
            .render(&things, recipe.seed, version)
            .with_context(|| format!("sound `{name}`"))?;
        let from = sound.recordings(&counts, version).into_iter();
        let from = from.filter_map(|(name, i)| {
            let file = files.get(name)?.get(i)?.file_name()?;
            Some(file.to_string_lossy().into_owned())
        });
        Ok(Made {
            from: from.collect(),
            ..save(folder, &format!("{name}-{version}.wav"), &samples)?
        })
    })?;
    let list = recipe
        .sounds
        .iter()
        .map(|(name, sound)| {
            let files = (1..=sound.versions).map(|version| format!("{name}-{version}.wav"));
            (name, files.collect())
        })
        .collect::<BTreeMap<_, Vec<_>>>();
    write_own(folder, Path::new(LIST), &serde_json::to_vec(&list)?)?;
    Ok(made)
}

/// Measures recordings and sounds. With `like`, also says where they differ from those.
pub fn check(files: &[PathBuf], like: &[PathBuf]) -> Result<Vec<Made>> {
    let measure = |file: &PathBuf| {
        Ok(Made {
            file: file.display().to_string(),
            from: Vec::new(),
            told: tell(&audio::read(file)?),
        })
    };
    let others = match like {
        [] => Vec::new(),
        _ => shared(&audio::listed(like)?, |file| Ok(measure(file)?.told))?,
    };
    let mut made = shared(&audio::listed(files)?, measure)?;
    for it in &mut made {
        let found = unlike(&it.told, &others);
        it.told.findings.extend(found);
    }
    Ok(made)
}

/// Cuts long recordings into single takes: `<name of the recording>-<number>.wav`.
pub fn cut(files: &[PathBuf], folder: &Path, how: &Cut) -> Result<Vec<Made>> {
    let mut names = BTreeSet::new();
    let mut named = Vec::new();
    // A loop, not a map: a name may only come once.
    for file in audio::listed(files)? {
        let name = file
            .file_stem()
            .and_then(|it| it.to_str())
            .with_context(|| format!("{} has no name", file.display()))?
            .to_owned();
        ensure!(
            names.insert(name.to_lowercase()),
            "two recordings are called `{name}`, and one would replace the other: cut them into two folders"
        );
        let from = file.parent().and_then(|it| it.canonicalize().ok());
        ensure!(
            from.is_none() || from != folder.canonicalize().ok(),
            "{} is the folder of the recordings: give another one, so that none is replaced",
            folder.display()
        );
        named.push((file, name));
    }
    let made = shared(&named, |(file, name)| {
        let samples = audio::read(file)?;
        how.takes(&samples)
            .iter()
            .enumerate()
            .map(|(i, take)| save(folder, &format!("{name}-{}.wav", i + 1), take))
            .collect::<Result<Vec<_>>>()
    })?;
    let made = made.into_iter().flatten().collect::<Vec<_>>();
    ensure!(!made.is_empty(), "no blow was found: try a lower --least");
    Ok(made)
}

fn save(folder: &Path, name: &str, samples: &[f32]) -> Result<Made> {
    let file = write_own(folder, Path::new(name), &audio::wav(samples))?;
    Ok(Made {
        file: file.display().to_string(),
        from: Vec::new(),
        told: tell(samples),
    })
}

/// Does the same with each, on all processors. The order stays.
fn shared<A: Sync, B: Send>(all: &[A], one: impl Fn(&A) -> Result<B> + Sync) -> Result<Vec<B>> {
    let threads = thread::available_parallelism().map_or(1, |it| it.get());
    let parts = all.chunks(all.len().div_ceil(threads).max(1));
    let one = &one;
    thread::scope(|scope| {
        let working = parts
            .map(|part| scope.spawn(move || part.iter().map(one).collect::<Result<Vec<_>>>()))
            .collect::<Vec<_>>();
        working
            .into_iter()
            .map(|it| it.join().expect("a sound does not panic"))
            .collect::<Result<Vec<_>>>()
    })
    .map(|parts| parts.into_iter().flatten().collect())
}

/// One file, or with a star in its name all that are like it, by name; a number counts as a number.
fn alike(name: &str, folder: &Path) -> Result<Vec<PathBuf>> {
    let (inside, last) = name.rsplit_once('/').unwrap_or(("", name));
    let Some((begins, ends)) = last.split_once('*') else {
        return Ok(vec![beside(name, folder)?]);
    };
    ensure!(
        !ends.contains('*') && !inside.contains('*'),
        "{name}: one star, and only in the name of the file"
    );
    // Before anything there is read.
    ensure!(
        is_inside(inside),
        "{name} is not in the folder of the recipe"
    );
    let mut names = folder
        .join(inside)
        .read_dir()
        .with_context(|| format!("{name}: there is no folder {inside}"))?
        .flatten()
        .filter_map(|it| it.file_name().into_string().ok())
        .filter(|it| {
            it.len() >= begins.len() + ends.len() && it.starts_with(begins) && it.ends_with(ends)
        })
        .collect::<Vec<_>>();
    ensure!(!names.is_empty(), "no recording is like {name}");
    names.sort_by_cached_key(|it| {
        let middle = &it[begins.len()..it.len() - ends.len()];
        (middle.parse::<u32>().unwrap_or(u32::MAX), it.clone())
    });
    names
        .iter()
        .map(|it| {
            let parts = [inside, it].into_iter().filter(|it| !it.is_empty());
            beside(&parts.collect::<Vec<_>>().join("/"), folder)
        })
        .collect()
}

/// By its words alone: no way up, and not from the root.
fn is_inside(name: &str) -> bool {
    Path::new(name)
        .components()
        .all(|it| matches!(it, Component::Normal(_)))
}

/// A recipe from a stranger must not read elsewhere, by its words or through a link.
fn beside(name: &str, folder: &Path) -> Result<PathBuf> {
    let outside = || format!("{name} is not a file in the folder of the recipe");
    ensure!(is_inside(name), outside());
    let file = folder.join(name).canonicalize().with_context(outside)?;
    ensure!(
        file.starts_with(folder.canonicalize()?) && file.is_file(),
        outside()
    );
    Ok(file)
}

fn load(file: &Path) -> Result<Recording> {
    audio::read(file)
        .and_then(Recording::new)
        .with_context(|| format!("could not use {}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recipe_stays_in_its_folder() {
        let all = tempfile::tempdir().unwrap();
        let own = all.path().join("own");
        fs::create_dir(&own).unwrap();
        fs::write(own.join("a.wav"), "").unwrap();
        fs::write(all.path().join("secret.wav"), "").unwrap();
        assert!(beside("a.wav", &own).is_ok());
        let secret = all.path().join("secret.wav");
        for name in ["../secret.wav", secret.to_str().unwrap(), "none.wav", "."] {
            assert!(beside(name, &own).is_err(), "{name}");
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&secret, own.join("link.wav")).unwrap();
            assert!(beside("link.wav", &own).is_err());
        }
    }

    #[test]
    fn a_star_stands_for_all_that_are_alike_in_the_order_of_their_numbers() {
        let all = tempfile::tempdir().unwrap();
        let own = all.path().join("own");
        fs::create_dir_all(own.join("takes")).unwrap();
        for name in ["spark-10.wav", "spark-2.wav", "spark-1.wav", "spare.wav"] {
            fs::write(own.join("takes").join(name), "").unwrap();
        }
        fs::write(all.path().join("secret-1.wav"), "").unwrap();
        let names = |it: &str| {
            let found = alike(it, &own)?;
            let names = found.iter().map(|it| it.file_name().unwrap().to_owned());
            anyhow::Ok(
                names
                    .map(|it| it.into_string().unwrap())
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(
            names("takes/spark-*.wav").unwrap(),
            ["spark-1.wav", "spark-2.wav", "spark-10.wav"]
        );
        for wrong in [
            "takes/none-*.wav",
            "../secret-*.wav",
            "/etc/host*",
            "*/spark-1.wav",
            "takes/*-*.wav",
        ] {
            assert!(names(wrong).is_err(), "{wrong}");
        }
    }

    /// The recipes of the kit, with a click for every recording they ask for.
    #[test]
    fn the_recipes_of_the_kit_can_be_made() {
        let folder = tempfile::tempdir().unwrap();
        let click = (0..30_000)
            .map(|i| (i as f32 * 0.09).sin() * (-(i as f32) / 4000.0).exp())
            .collect::<Vec<_>>();
        fs::create_dir(folder.path().join("takes")).unwrap();
        for text in [
            include_str!("../../../kit/sounds/guns.json"),
            include_str!("../../../kit/sounds/spells.json"),
        ] {
            let recipe = Recipe::read(text).unwrap();
            for name in recipe.things.values().flat_map(|it| it.all()) {
                let file = folder.path().join(name.replace('*', "1"));
                fs::write(file, audio::wav(&click)).unwrap();
            }
            let file = folder.path().join("recipe.json");
            fs::write(&file, text).unwrap();
            let made = make(&file, &folder.path().join("made")).unwrap();
            assert!(made.len() > 60 && made.iter().all(|it| !it.from.is_empty()));
        }
    }

    #[test]
    fn a_recording_becomes_takes_and_takes_become_a_sound() {
        let folder = tempfile::tempdir().unwrap();
        let at = |name: &str| folder.path().join(name);
        // Three clicks, a second apart.
        let clicks = (0..3 * 44_100)
            .map(|i| (-((i % 44_100) as f32) / 700.0).exp() * if i % 6 < 3 { 0.7 } else { -0.7 })
            .collect::<Vec<_>>();
        fs::write(at("clicks.wav"), audio::wav(&clicks)).unwrap();
        let takes = cut(&[at("clicks.wav")], &at("takes"), &Cut::default()).unwrap();
        assert_eq!(takes.len(), 3);
        // Neither the recordings nor each other are replaced.
        assert!(cut(&[at("clicks.wav")], folder.path(), &Cut::default()).is_err());
        fs::create_dir(at("more")).unwrap();
        fs::copy(at("clicks.wav"), at("more/Clicks.wav")).unwrap();
        let both = [at("clicks.wav"), at("more/Clicks.wav")];
        assert!(cut(&both, &at("both"), &Cut::default()).is_err());
        fs::write(
            at("takes/recipe.json"),
            r#"{"things":{"click":["clicks-1.wav","clicks-2.wav"]},
                "sounds":{"tick":{"versions":3,"layers":[{"way":"play","from":"click","lands":0.03,"long":0.2}]}}}"#,
        )
        .unwrap();
        let made = make(&at("takes/recipe.json"), &at("made")).unwrap();
        assert!(
            made.iter().all(|it| (it.told.lands - 0.03).abs() < 0.01),
            "{made:?}"
        );
        let list = fs::read_to_string(at("made/sounds.json")).unwrap();
        assert_eq!(list, r#"{"tick":["tick-1.wav","tick-2.wav","tick-3.wav"]}"#);
        let alike = check(&[at("made")], &[at("takes")]).unwrap();
        assert_eq!(alike.len(), 3);
    }
}
