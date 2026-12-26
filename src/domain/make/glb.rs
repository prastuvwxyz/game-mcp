//! Writes a model as glTF 2.0 in one binary file.
//!
//! All parts share one material and one mesh, so the whole model is one draw call. Colours are in the corners.
//! What differs from part to part (metal, roughness, glow) is one pixel for each finish in a tiny texture.

use std::io::Cursor;

use anyhow::{Context, Result};
use serde_json::{Value, json};

use super::{
    Finish, Made, Piece, Point,
    bone::{Pose, Skin},
    minus,
    recipe::Wave,
};

const FLOAT: u32 = 5126;
const SHORT: u32 = 5123;
const BYTE: u32 = 5121;
/// Keys for each second of a clip.
const RATE: f32 = 20.0;
/// The same for a clip with a blow, which is over in a few hundredths.
const FAST: f32 = 60.0;

#[derive(Default)]
struct Writer {
    bytes: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}

impl Writer {
    fn view(&mut self, bytes: &[u8], target: Option<u32>) -> usize {
        self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
        let mut view =
            json!({ "buffer": 0, "byteOffset": self.bytes.len(), "byteLength": bytes.len() });
        if let Some(target) = target {
            view["target"] = json!(target);
        }
        self.bytes.extend(bytes);
        self.views.push(view);
        self.views.len() - 1
    }

    fn accessor(&mut self, bytes: &[u8], target: Option<u32>, about: Value) -> usize {
        let mut about = about;
        about["bufferView"] = json!(self.view(bytes, target));
        self.accessors.push(about);
        self.accessors.len() - 1
    }

    fn floats<const N: usize>(&mut self, all: &[[f32; N]], target: Option<u32>) -> usize {
        let bytes: Vec<_> = all.iter().flatten().flat_map(|n| n.to_le_bytes()).collect();
        let edge = |pick: fn(f32, f32) -> f32, from: f32| -> Vec<f32> {
            (0..N)
                .map(|k| all.iter().map(|n| n[k]).fold(from, pick))
                .collect()
        };
        let kind = ["SCALAR", "VEC2", "VEC3", "VEC4"][N - 1];
        self.accessor(
            &bytes,
            target,
            json!({
                "componentType": FLOAT, "count": all.len(), "type": kind,
                "min": edge(f32::min, f32::INFINITY), "max": edge(f32::max, f32::NEG_INFINITY),
            }),
        )
    }
}

pub fn write(made: &Made) -> Result<Vec<u8>> {
    let mut file = Writer::default();
    let mut finishes: Vec<Finish> = Vec::new();
    for piece in &made.pieces {
        if !finishes.contains(&piece.finish) {
            finishes.push(piece.finish);
        }
    }
    // Parts of one name share a material when they are split: a twin is still one kind of thing.
    let mut groups: Vec<(&str, Vec<&Piece>)> = Vec::new();
    for piece in &made.pieces {
        let name = if made.split { &piece.part } else { "model" };
        match groups.iter_mut().find(|(known, _)| *known == name) {
            Some((_, pieces)) => pieces.push(piece),
            None => groups.push((name, vec![piece])),
        }
    }
    let palette = finishes.len() > 1 && !made.split;
    let mut primitives = Vec::new();
    let mut materials = Vec::new();
    for (name, pieces) in &groups {
        primitives.push(primitive(
            &mut file,
            pieces,
            &finishes,
            palette,
            made.moves(),
            materials.len(),
        ));
        let finish = pieces[0].finish;
        materials.push(if palette {
            json!({ "name": name, "pbrMetallicRoughness": {
                "metallicRoughnessTexture": { "index": 0 } } })
        } else {
            let mut material = json!({ "name": name, "emissiveFactor": finish.glow, "pbrMetallicRoughness": {
                "metallicFactor": finish.metal, "roughnessFactor": finish.rough } });
            if finish.clear > 0.0 {
                material["alphaMode"] = json!("BLEND");
                material["pbrMetallicRoughness"]["baseColorFactor"] = json!([1.0, 1.0, 1.0, 1.0 - finish.clear]);
            }
            material
        });
    }

    let mut nodes = vec![json!({ "name": "model", "mesh": 0 })];
    let mut document = json!({
        "asset": { "version": "2.0", "generator": "game-mcp" },
        "scene": 0,
        "materials": materials,
        "meshes": [{ "name": "model", "primitives": primitives }],
    });
    let mut roots = vec![0];
    if made.moves() {
        nodes[0]["skin"] = json!(0);
        // Bones follow the mesh; bone i is node i + 1.
        for bone in &made.bones {
            let from = bone.parent.map_or([0.0; 3], |p| made.bones[p].pivot);
            nodes.push(json!({ "name": bone.name, "translation": minus(bone.pivot, from) }));
        }
        for (index, bone) in made.bones.iter().enumerate() {
            let Some(parent) = bone.parent else {
                roots.push(index + 1);
                continue;
            };
            let children = &mut nodes[parent + 1]["children"];
            match children.as_array_mut() {
                Some(all) => all.push(json!(index + 1)),
                None => *children = json!([index + 1]),
            }
        }
        let back: Vec<[f32; 16]> = made
            .bones
            .iter()
            .map(|bone| {
                let [x, y, z] = bone.pivot.map(|n| -n);
                [
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, z, 1.0,
                ]
            })
            .collect();
        let bytes: Vec<_> = back
            .iter()
            .flatten()
            .flat_map(|n| n.to_le_bytes())
            .collect();
        let back = file.accessor(
            &bytes,
            None,
            json!({ "componentType": FLOAT, "count": made.bones.len(), "type": "MAT4" }),
        );
        let joints: Vec<_> = (1..=made.bones.len()).collect();
        document["skins"] = json!([{ "joints": joints, "inverseBindMatrices": back }]);
        // The format allows no empty list.
        if !made.clips.is_empty() {
            document["animations"] = clips(&mut file, made);
        }
    }
    if palette {
        let glows = finishes.iter().any(|f| f.glow != [0.0; 3]);
        let mut pictures = vec![strip(&finishes, |f| [0.0, f.rough, f.metal])?];
        if glows {
            pictures.push(strip(&finishes, |f| f.glow.map(screen))?);
            document["materials"][0]["emissiveTexture"] = json!({ "index": 1 });
            document["materials"][0]["emissiveFactor"] = json!([1.0, 1.0, 1.0]);
        }
        let names = ["finish", "glow"];
        document["images"] = pictures
            .iter()
            .zip(names)
            .map(|(bytes, name)| {
                let view = file.view(bytes, None);
                json!({ "name": name, "bufferView": view, "mimeType": "image/png" })
            })
            .collect();
        document["textures"] = (0..pictures.len())
            .map(|i| json!({ "source": i, "sampler": 0 }))
            .collect();
        // Nearest: the pixels are separate values, not a picture.
        document["samplers"] =
            json!([{ "magFilter": 9728, "minFilter": 9728, "wrapS": 33071, "wrapT": 33071 }]);
    }
    document["scenes"] = json!([{ "nodes": roots }]);
    document["nodes"] = json!(nodes);
    document["bufferViews"] = json!(file.views);
    document["accessors"] = json!(file.accessors);
    file.bytes.resize(file.bytes.len().next_multiple_of(4), 0);
    document["buffers"] = json!([{ "byteLength": file.bytes.len() }]);

    let mut text = serde_json::to_vec(&document)?;
    text.resize(text.len().next_multiple_of(4), b' ');
    let mut all = b"glTF".to_vec();
    let size =
        u32::try_from(28 + text.len() + file.bytes.len()).context("the model is too large")?;
    for n in [2, size, text.len() as u32] {
        all.extend(n.to_le_bytes());
    }
    all.extend(b"JSON");
    all.extend(text);
    all.extend((file.bytes.len() as u32).to_le_bytes());
    all.extend(b"BIN\0");
    all.extend(file.bytes);
    Ok(all)
}

fn primitive(
    file: &mut Writer,
    pieces: &[&Piece],
    finishes: &[Finish],
    palette: bool,
    moves: bool,
    material: usize,
) -> Value {
    const CORNERS: Option<u32> = Some(34962);
    let points: Vec<Point> = pieces.iter().flat_map(|p| p.points.clone()).collect();
    let normals: Vec<Point> = pieces.iter().flat_map(|p| p.normals.clone()).collect();
    let mut attributes = json!({
        "POSITION": file.floats(&points, CORNERS),
        "NORMAL": file.floats(&normals, CORNERS),
    });
    let colours: Vec<u8> = pieces
        .iter()
        .flat_map(|p| &p.colours)
        .flat_map(|c| [c[0], c[1], c[2], 1.0])
        // Two bytes: colours are stored as light, where one byte shows steps in the dark.
        .flat_map(|n| ((n.clamp(0.0, 1.0) * 65535.0).round() as u16).to_le_bytes())
        .collect();
    let about = |kind: u32, normalized: bool| json!({ "componentType": kind, "normalized": normalized, "count": points.len(), "type": "VEC4" });
    attributes["COLOR_0"] = json!(file.accessor(&colours, CORNERS, about(SHORT, true)));
    if palette {
        let uv: Vec<[f32; 2]> = pieces
            .iter()
            .flat_map(|p| {
                let index = finishes.iter().position(|f| *f == p.finish).unwrap_or(0);
                let place = (index as f32 + 0.5) / finishes.len() as f32;
                vec![[place, 0.5]; p.points.len()]
            })
            .collect();
        attributes["TEXCOORD_0"] = json!(file.floats(&uv, CORNERS));
    }
    if moves {
        let part = |skin: &Skin| (skin.share * 255.0).round() as u8;
        let bones: Vec<u8> = pieces
            .iter()
            .flat_map(|p| &p.skins)
            // A bone without a share is written as 0, as the format wants it.
            .flat_map(|skin| {
                let [a, b] = skin.bones.map(|bone| bone as u8);
                [a, if part(skin) > 0 { b } else { 0 }, 0, 0]
            })
            .collect();
        let weights: Vec<u8> = pieces
            .iter()
            .flat_map(|p| &p.skins)
            .flat_map(|skin| [255 - part(skin), part(skin), 0, 0])
            .collect();
        attributes["JOINTS_0"] = json!(file.accessor(&bones, CORNERS, about(BYTE, false)));
        attributes["WEIGHTS_0"] = json!(file.accessor(&weights, CORNERS, about(BYTE, true)));
    }
    let mut first = 0;
    let mut corners: Vec<u32> = Vec::new();
    for piece in pieces {
        corners.extend(piece.triangles.iter().flatten().map(|i| i + first));
        first += piece.points.len() as u32;
    }
    let (kind, bytes): (u32, Vec<u8>) = if first <= u32::from(u16::MAX) {
        (
            SHORT,
            corners
                .iter()
                .flat_map(|i| (*i as u16).to_le_bytes())
                .collect(),
        )
    } else {
        (5125, corners.iter().flat_map(|i| i.to_le_bytes()).collect())
    };
    let indices = file.accessor(
        &bytes,
        Some(34963),
        json!({ "componentType": kind, "count": corners.len(), "type": "SCALAR" }),
    );
    json!({ "attributes": attributes, "indices": indices, "material": material })
}

fn clips(file: &mut Writer, made: &Made) -> Value {
    let mut all = Vec::new();
    for (name, clip) in &made.clips {
        let rate = if clip.has(Wave::Strike) { FAST } else { RATE };
        let keys = ((clip.seconds * rate).ceil() as usize).max(8);
        let shares: Vec<f32> = (0..=keys).map(|k| k as f32 / keys as f32).collect();
        let times: Vec<[f32; 1]> = shares.iter().map(|t| [t * clip.seconds]).collect();
        let input = file.floats(&times, None);
        let (mut samplers, mut channels) = (Vec::new(), Vec::new());
        for (index, bone) in made.bones.iter().enumerate() {
            let from = bone.parent.map_or([0.0; 3], |p| made.bones[p].pivot);
            let rest = minus(bone.pivot, from);
            let poses: Vec<Pose> = shares.iter().map(|t| bone.pose(clip, *t)).collect();
            let mut add = |path: &str, output: usize| {
                channels.push(json!({ "sampler": samplers.len(), "target": { "node": index + 1, "path": path } }));
                samplers
                    .push(json!({ "input": input, "output": output, "interpolation": "LINEAR" }));
            };
            // Every path in every clip: a part that one clip leaves alone goes back to rest when clips change.
            let turns: Vec<_> = poses.iter().map(|p| quaternion(p.turn)).collect();
            add("rotation", file.floats(&turns, None));
            let places: Vec<_> = poses
                .iter()
                .map(|p| [0, 1, 2].map(|k| rest[k] + p.shift[k]))
                .collect();
            add("translation", file.floats(&places, None));
            let sizes: Vec<_> = poses.iter().map(|p| p.stretch).collect();
            add("scale", file.floats(&sizes, None));
        }
        all.push(json!({ "name": name, "samplers": samplers, "channels": channels }));
    }
    json!(all)
}

/// The same order as `vector::rotation`: x, then y, then z.
fn quaternion(degrees: Point) -> [f32; 4] {
    let [(sx, cx), (sy, cy), (sz, cz)] = degrees.map(|n| (n.to_radians() / 2.0).sin_cos());
    [
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
        cx * cy * cz + sx * sy * sz,
    ]
}

/// One pixel for each finish.
fn strip(finishes: &[Finish], pick: impl Fn(&Finish) -> Point) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(Cursor::new(&mut bytes), finishes.len() as u32, 1);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let pixels: Vec<u8> = finishes
        .iter()
        .flat_map(pick)
        .map(|n| (n.clamp(0.0, 1.0) * 255.0).round() as u8)
        .collect();
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    writer.finish()?;
    Ok(bytes)
}

/// An amount of light as a colour of the screen.
pub fn screen(light: f32) -> f32 {
    if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    }
}
