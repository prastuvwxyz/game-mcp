//! Are the model files of the game whole? A small part of what Khronos' glTF Validator checks: what makes a model
//! stay away, or arrive with a wrong picture on it.

use std::{fs, path::Path};

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;

const MOST_MODELS: usize = 200;
const MOST_BYTES: u64 = 256 * 1024 * 1024;
const JSON_PART: u32 = 0x4E4F_534A;
const BINARY_PART: u32 = 0x004E_4942;

/// One line for each file that is not whole.
pub(crate) fn broken(game: &Path) -> Vec<String> {
    crate::credits::files(game, &["glb", "gltf"])
        .iter()
        .take(MOST_MODELS)
        .filter_map(|file| {
            let error = check(&game.join(file)).err()?;
            Some(format!("file: {}: {error:#}", file.display()))
        })
        .collect()
}

fn check(file: &Path) -> Result<()> {
    let size = fs::metadata(file)?.len();
    ensure!(size > 0, "it is empty");
    ensure!(size <= MOST_BYTES, "it is larger than 256 MB");
    let bytes = fs::read(file)?;
    let (json, binary) = if bytes.starts_with(b"glTF") {
        parts(&bytes)?
    } else {
        (bytes.as_slice(), None)
    };
    ensure!(
        !bytes.starts_with(b"version https://git-lfs"),
        "it is only a Git LFS pointer; run git lfs pull"
    );
    let model: Value = serde_json::from_slice(json).context("it is no glTF")?;
    ensure!(
        model["asset"]["version"].as_str() == Some("2.0"),
        "it is not glTF 2.0; export it again"
    );
    whole(&model, binary, file.parent().unwrap_or(Path::new(".")))
}

/// The JSON of a GLB, and its binary part.
fn parts(bytes: &[u8]) -> Result<(&[u8], Option<&[u8]>)> {
    let number = |at: usize| -> Option<u32> {
        Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
    };
    let length = number(8).context("it is cut off")? as usize;
    ensure!(
        length == bytes.len(),
        "it should have {length} bytes and has {}: it is cut off, or was changed as text",
        bytes.len()
    );
    let part = |at: usize| -> Option<(u32, &[u8])> {
        let size = number(at)? as usize;
        Some((
            number(at + 4)?,
            bytes.get(at + 8..at.checked_add(8 + size)?)?,
        ))
    };
    let Some((JSON_PART, json)) = part(12) else {
        bail!("its first part is not JSON");
    };
    let binary = part(20 + json.len())
        .filter(|(kind, _)| *kind == BINARY_PART)
        .map(|(_, binary)| binary);
    Ok((json, binary))
}

fn whole(model: &Value, binary: Option<&[u8]>, folder: &Path) -> Result<()> {
    let list = |name: &str| model[name].as_array().cloned().unwrap_or_default();
    let (buffers, views) = (list("buffers"), list("bufferViews"));
    let number = |value: &Value| value.as_u64().and_then(|n| usize::try_from(n).ok());
    // Loops, not maps: every step may fail.
    for item in buffers.iter().chain(&list("images")) {
        if let Some(uri) = item["uri"].as_str()
            && !uri.starts_with("data:")
            && !uri.contains("://")
        {
            let name = url_text(uri);
            ensure!(
                folder.join(&name).is_file(),
                "it needs {name}, which is not there"
            );
        }
    }
    for (i, view) in views.iter().enumerate() {
        let buffer = number(&view["buffer"]).and_then(|at| buffers.get(at));
        let has = buffer.and_then(|buffer| number(&buffer["byteLength"]));
        let end = number(&view["byteLength"])
            .and_then(|length| length.checked_add(number(&view["byteOffset"]).unwrap_or(0)));
        ensure!(
            has.zip(end).is_some_and(|(has, end)| end <= has),
            "its bufferView {i} reaches past the end of the data"
        );
    }
    for (i, accessor) in list("accessors").iter().enumerate() {
        let view = &accessor["bufferView"];
        ensure!(
            view.is_null() || number(view).is_some_and(|at| at < views.len()),
            "its accessor {i} points to nothing"
        );
    }
    for (i, image) in list("images").iter().enumerate() {
        let Some(view) = number(&image["bufferView"]).and_then(|at| views.get(at)) else {
            continue;
        };
        let start = number(&view["byteOffset"]).unwrap_or(0);
        let Some(bytes) = binary.and_then(|binary| binary.get(start..)) else {
            continue;
        };
        let (said, is) = (image["mimeType"].as_str().unwrap_or("nothing"), kind(bytes));
        ensure!(
            is.is_none_or(|is| is == said),
            "its image {i} is {} and is called {said}: some programs show no picture",
            is.unwrap_or_default()
        );
    }
    ensure!(
        !list("meshes").is_empty() || !list("animations").is_empty(),
        "it has neither a mesh nor an animation"
    );
    Ok(())
}

fn kind(bytes: &[u8]) -> Option<&'static str> {
    [
        (b"\x89PNG".as_slice(), "image/png"),
        (b"\xFF\xD8\xFF", "image/jpeg"),
        (b"\xABKTX 20", "image/ktx2"),
        (b"RIFF", "image/webp"),
    ]
    .into_iter()
    .find_map(|(start, kind)| bytes.starts_with(start).then_some(kind))
}

/// `my%20model.bin` is the file `my model.bin`.
fn url_text(uri: &str) -> String {
    let plain = uri.replace('+', "%2B");
    url::form_urlencoded::parse(format!("={plain}").replace('&', "%26").as_bytes())
        .map(|(_, text)| text.into_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glb(json: &str, binary: &[u8]) -> Vec<u8> {
        let mut json = json.as_bytes().to_vec();
        json.resize(json.len().next_multiple_of(4), b' ');
        let mut binary = binary.to_vec();
        binary.resize(binary.len().next_multiple_of(4), 0);
        let size = |n: usize| u32::try_from(n).unwrap().to_le_bytes();
        [
            b"glTF".as_slice(),
            &2u32.to_le_bytes(),
            &size(28 + json.len() + binary.len()),
            &size(json.len()),
            &JSON_PART.to_le_bytes(),
            &json,
            &size(binary.len()),
            &BINARY_PART.to_le_bytes(),
            &binary,
        ]
        .concat()
    }

    #[test]
    fn a_model_that_is_not_whole_is_told() {
        let game = tempfile::tempdir().unwrap();
        let model = |mime: &str, length: usize| {
            format!(
                r#"{{"asset":{{"version":"2.0"}},"meshes":[{{}}],"buffers":[{{"byteLength":8}}],"bufferViews":[{{"buffer":0,"byteLength":{length}}}],"accessors":[{{"bufferView":0}}],"images":[{{"bufferView":0,"mimeType":"{mime}"}}]}}"#
            )
        };
        let png = b"\x89PNG\r\n\x1a\n";
        let good = glb(&model("image/png", 8), png);
        let told = |bytes: &[u8]| {
            fs::write(game.path().join("fox.glb"), bytes).unwrap();
            broken(game.path()).join("\n")
        };
        assert_eq!(told(&good), "");
        for (bytes, words) in [
            (good[..good.len() - 3].to_vec(), "cut off"),
            (glb(&model("image/jpeg", 8), png), "is called image/jpeg"),
            (glb(&model("image/png", 80), png), "past the end"),
            (glb(r#"{"asset":{"version":"1.0"}}"#, b""), "not glTF 2.0"),
            (b"version https://git-lfs.github.com".to_vec(), "Git LFS"),
            (Vec::new(), "empty"),
            (b"glTF".to_vec(), "cut off"),
            (
                br#"{"asset":{"version":"2.0"},"meshes":[{}],"buffers":[{"uri":"my%20fox.bin","byteLength":1}]}"#.to_vec(),
                "it needs my fox.bin",
            ),
        ] {
            let told = told(&bytes);
            assert!(told.contains(words), "{words}: {told}");
        }
    }
}
