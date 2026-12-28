//! The music of a game.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use serde::Serialize;

use super::{audio, shared, sound, write_own};
use crate::domain::{
    music::{Idea, Mixed, Song, Stereo, Takes, mix, signs},
    sound::{Told, loud_to_the_ear, tell},
};

/// What `kit/web/music.js` reads.
const LIST: &str = "music.json";

#[derive(Debug, Serialize)]
pub struct Made {
    /// What was written, and where.
    pub wrote: String,
    pub parts: BTreeMap<String, Part>,
    pub findings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Part {
    pub seconds: f32,
    /// To the ear, in dB below full.
    pub loud: f32,
    /// The shares of its energy: below 200 Hz, 100 to 500, above 4000, and above 300, which is what a phone gives.
    pub bass: f32,
    pub body: f32,
    pub bright: f32,
    pub on_a_phone: f32,
    /// How much softer than the whole part each player is, in dB.
    pub players: BTreeMap<String, f32>,
}

#[derive(Serialize)]
struct List<'a> {
    bpm: f32,
    beats: u32,
    order: &'a [String],
    parts: BTreeMap<&'a str, Files>,
}

#[derive(Serialize)]
struct Files {
    seconds: f32,
    once: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    then: Option<String>,
    layers: BTreeMap<String, String>,
}

/// Writes each layer of each part, the whole song, and the list of them.
pub fn make(recipe: &Path, folder: &Path) -> Result<Made> {
    let text = fs::read_to_string(recipe)
        .with_context(|| format!("could not read {}", recipe.display()))?;
    let song = Song::read(&text)?;
    let folder_of = sound::folder_of(recipe);
    let sampled = song
        .players
        .iter()
        .filter_map(|(name, it)| Some((name, it.from.as_ref()?)))
        .collect::<Vec<_>>();
    let takes = sampled
        .into_iter()
        .map(|(name, files)| {
            let read = || {
                let files = files
                    .all()
                    .iter()
                    .map(|it| recordings(it, folder_of))
                    .collect::<Result<Vec<_>>>()?;
                let files = files.into_iter().flatten().collect::<Vec<_>>();
                Takes::new(shared(&files, |file| {
                    let name = file
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    Ok((name, audio::read(file)?))
                })?)
            };
            Ok((
                name.clone(),
                read().with_context(|| format!("player `{name}`"))?,
            ))
        })
        .collect::<Result<BTreeMap<_, _>>>()?;
    let mut all = Vec::new();
    // A loop, not a map: each part is read, and may fail.
    for part in song.parts.keys() {
        all.extend(
            song.part(part)?
                .players()
                .map(|player| (part.clone(), player.to_owned())),
        );
    }
    let played = shared(&all, |(part, player)| {
        let sound = song
            .play(part, player, takes.get(player))
            .with_context(|| format!("part `{part}`, `{player}`"))?;
        Ok(((part.clone(), player.clone()), sound))
    })?;
    let alone = played
        .iter()
        .map(|(who, sound)| (who.clone(), decibel(sound)))
        .collect::<Vec<_>>();
    let Mixed { parts, whole } = mix(&song, played)?;
    let mut list = List {
        bpm: song.bpm,
        beats: song.beats,
        order: &song.order,
        parts: BTreeMap::new(),
    };
    let files = parts.values().map(|it| it.layers.len()).sum::<usize>();
    let mut made = Made {
        wrote: format!(
            "{}: {files} layers, {LIST}{}",
            folder.display(),
            if whole.is_some() {
                ", whole.wav"
            } else {
                "; no whole.wav, which needs `order`"
            }
        ),
        parts: BTreeMap::new(),
        findings: signs(&song, &takes)?,
    };
    for (name, part) in &parts {
        let mut layers = BTreeMap::new();
        for (layer, sound) in &part.layers {
            let file = format!("{name}-{layer}.wav");
            save(folder, &file, sound)?;
            layers.insert(layer.clone(), file);
        }
        list.parts.insert(
            name,
            Files {
                seconds: part.seconds,
                once: song.parts[name].once,
                then: song.parts[name].then.clone(),
                layers,
            },
        );
        let players = alone
            .iter()
            .filter(|it| it.0.0 == *name)
            .map(|it| (it.0.1.clone(), it.1))
            .collect::<BTreeMap<_, _>>();
        let all = part.together();
        made.parts
            .insert(name.clone(), told(part.seconds, &all, players));
    }
    if let Some(whole) = whole {
        save(folder, "whole.wav", &whole)?;
    }
    write_own(folder, Path::new(LIST), &serde_json::to_vec(&list)?)?;
    Ok(made)
}

/// Writes the recipe of an idea. What stands there already may be somebody's song, and stays.
pub fn save_idea(idea: &Idea, folder: &Path, recordings: &str) -> Result<PathBuf> {
    let name = format!("{}.json", idea.file());
    let file = folder.join(&name);
    ensure!(
        !file.exists(),
        "{} is there already, and stays: choose another folder",
        file.display()
    );
    let is_there = |it: &Path| it.join(recordings).is_dir();
    ensure!(
        idea.needs.is_empty() || is_there(folder) || !is_there(Path::new("")),
        "a recipe finds only what is in its own folder: save it beside `{recordings}`, with `--save .`"
    );
    write_own(folder, Path::new(&name), idea.start.as_bytes())
}

/// A file, a name with a star, or a folder with all that is in it.
fn recordings(name: &str, folder: &Path) -> Result<Vec<PathBuf>> {
    let whole = name.trim_end_matches('/');
    if name.contains('*') || !folder.join(whole).is_dir() {
        return sound::alike(name, folder);
    }
    let mut files = sound::alike(&format!("{whole}/*"), folder)?;
    files.retain(|it| audio::is_recording(it));
    ensure!(!files.is_empty(), "no recordings in {name}");
    Ok(files)
}

fn told(seconds: f32, all: &Stereo, mut players: BTreeMap<String, f32>) -> Part {
    let Told {
        bass,
        body,
        bright,
        on_a_phone,
        ..
    } = tell(&all.middle());
    // All together, before the level was set: powers add up.
    let sum = 10.0
        * players
            .values()
            .map(|it| 10.0_f32.powf(it / 10.0))
            .sum::<f32>()
            .max(1e-9)
            .log10();
    players
        .values_mut()
        .for_each(|it| *it = ((*it - sum) * 10.0).round() / 10.0);
    Part {
        seconds,
        loud: decibel(all),
        bass,
        body,
        bright,
        on_a_phone,
        players,
    }
}

fn decibel(sound: &Stereo) -> f32 {
    20.0 * loud_to_the_ear(&sound.middle()).max(1e-6).log10()
}

fn save(folder: &Path, name: &str, sound: &Stereo) -> Result<()> {
    write_own(
        folder,
        Path::new(name),
        &audio::wav(&[&sound.left, &sound.right]),
    )?;
    Ok(())
}
