//! Checks models that are built here, so no model file is needed in the repository.

use std::{
    fs,
    path::{Path, PathBuf},
};

use game_mcp::adapter::files::model::{Budget, Check, Checked};
use serde_json::{Value, json};
use tempfile::TempDir;

/// Rows and columns of the test sphere.
const GRID: u32 = 48;

/// A closed sphere, 2 high, standing on the ground.
fn sphere() -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    use std::f32::consts::PI;
    let mut points = vec![[0.0, 2.0, 0.0], [0.0, 0.0, 0.0]];
    for row in 1..GRID {
        for column in 0..GRID {
            let (a, b) = (
                PI * row as f32 / GRID as f32,
                2.0 * PI * column as f32 / GRID as f32,
            );
            points.push([a.sin() * b.cos(), 1.0 + a.cos(), a.sin() * b.sin()]);
        }
    }
    let at = |row: u32, column: u32| match row {
        0 => 0,
        GRID => 1,
        _ => 2 + (row - 1) * GRID + column % GRID,
    };
    let mut triangles = Vec::new();
    for row in 0..GRID {
        for column in 0..GRID {
            let [a, b, c, d] = [
                at(row, column),
                at(row, column + 1),
                at(row + 1, column),
                at(row + 1, column + 1),
            ];
            if row > 0 {
                triangles.push([a, b, c]);
            }
            if row < GRID - 1 {
                triangles.push([b, d, c]);
            }
        }
    }
    (points, triangles)
}

struct Glb {
    points: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
    /// Name and height of each bone; the first one moves every vertex.
    bones: Vec<(&'static str, f32)>,
    weight: f32,
    picture: Option<[u32; 2]>,
}

impl Default for Glb {
    fn default() -> Self {
        let (points, triangles) = sphere();
        Self {
            points,
            triangles,
            bones: Vec::new(),
            weight: 1.0,
            picture: None,
        }
    }
}

impl Glb {
    fn write(&self, folder: &TempDir, name: &str) -> PathBuf {
        let count = self.points.len();
        let mut bin = Vec::new();
        let mut views = Vec::new();
        let mut view = |bytes: Vec<u8>| {
            views.push(json!({ "buffer": 0, "byteOffset": bin.len(), "byteLength": bytes.len() }));
            bin.extend(bytes);
            bin.resize(bin.len().next_multiple_of(4), 0);
        };
        view(
            self.points
                .iter()
                .flatten()
                .flat_map(|n| n.to_le_bytes())
                .collect(),
        );
        view(
            self.triangles
                .iter()
                .flatten()
                .flat_map(|n| n.to_le_bytes())
                .collect(),
        );
        view(vec![0; count * 4]);
        view(
            (0..count)
                .flat_map(|_| [self.weight, 0.0, 0.0, 0.0])
                .flat_map(f32::to_le_bytes)
                .collect(),
        );
        let mut json = json!({
            "asset": { "version": "2.0" },
            "scene": 0,
            "scenes": [{ "nodes": [0] }],
            "nodes": [{ "mesh": 0 }],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 }, "indices": 1, "material": 0 }] }],
            "materials": [{}],
            "accessors": [
                { "bufferView": 0, "componentType": 5126, "count": count, "type": "VEC3", "min": [-1, 0, -1], "max": [1, 2, 1] },
                { "bufferView": 1, "componentType": 5125, "count": self.triangles.len() * 3, "type": "SCALAR" },
                { "bufferView": 2, "componentType": 5121, "count": count, "type": "VEC4" },
                { "bufferView": 3, "componentType": 5126, "count": count, "type": "VEC4" },
            ],
        });
        if !self.bones.is_empty() {
            let joints: Vec<_> = (1..=self.bones.len()).collect();
            json["scenes"][0]["nodes"] = json!((0..=self.bones.len()).collect::<Vec<_>>());
            json["nodes"][0]["skin"] = json!(0);
            json["skins"] = json!([{ "joints": joints }]);
            for (name, height) in &self.bones {
                let bone = json!({ "name": name, "translation": [0, height, 0] });
                json["nodes"].as_array_mut().unwrap().push(bone);
            }
            let attributes = &mut json["meshes"][0]["primitives"][0]["attributes"];
            attributes["JOINTS_0"] = json!(2);
            attributes["WEIGHTS_0"] = json!(3);
        }
        if let Some([width, height]) = self.picture {
            let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
            png.extend([width, height].map(u32::to_be_bytes).concat());
            view(png);
            json["images"] = json!([{ "name": "skin", "bufferView": 4, "mimeType": "image/png" }]);
            json["textures"] = json!([{ "source": 0 }]);
            json["materials"][0] =
                json!({ "pbrMetallicRoughness": { "baseColorTexture": { "index": 0 } } });
        }
        json["bufferViews"] = json!(views);
        json["buffers"] = json!([{ "byteLength": bin.len() }]);
        let path = folder.path().join(name);
        std::fs::write(&path, pack(&json, &bin)).unwrap();
        path
    }

    fn check(&self) -> Checked {
        let folder = TempDir::new().unwrap();
        check(&[self.write(&folder, "a.glb")])
    }
}

fn pack(json: &Value, bin: &[u8]) -> Vec<u8> {
    let mut text = json.to_string().into_bytes();
    text.resize(text.len().next_multiple_of(4), b' ');
    let size = |n: usize| u32::try_from(n).unwrap().to_le_bytes();
    [
        b"glTF",
        &2_u32.to_le_bytes()[..],
        &size(28 + text.len() + bin.len()),
        &size(text.len()),
        b"JSON",
        &text,
        &size(bin.len()),
        b"BIN\0",
        bin,
    ]
    .concat()
}

fn check(files: &[PathBuf]) -> Checked {
    Check::new(files.to_vec(), Budget::WEB)
        .unwrap()
        .run()
        .unwrap()
}

fn problems(checked: &Checked) -> Vec<&str> {
    checked
        .findings
        .iter()
        .map(|f| f.problem.as_str())
        .collect()
}

fn only_problem(checked: &Checked) -> &str {
    match problems(checked)[..] {
        [one] => one,
        ref all => panic!("expected one problem, got {all:?}"),
    }
}

#[test]
fn a_closed_model_is_clean() {
    let checked = Glb::default().check();
    assert_eq!(problems(&checked), [""; 0]);
    let part = &checked.parts[0];
    assert_eq!((part.pieces, part.materials, part.bones), (1, 1, 0));
    assert_eq!(part.triangles, (2 * GRID * (GRID - 1)) as usize);
    assert!((part.high[1] - 2.0).abs() < 1e-5 && part.low[1].abs() < 1e-5);
}

#[test]
fn a_seam_in_the_texture_is_not_a_hole() {
    let mut glb = Glb::default();
    // Every triangle gets its own vertices, as an exporter does at a seam.
    glb.points = glb
        .triangles
        .iter()
        .flatten()
        .map(|&i| glb.points[i as usize])
        .collect();
    glb.triangles = (0..glb.triangles.len() as u32)
        .map(|i| [3 * i, 3 * i + 1, 3 * i + 2])
        .collect();
    let checked = glb.check();
    assert_eq!(problems(&checked), [""; 0]);
    assert_eq!(checked.parts[0].pieces, 1);
}

#[test]
fn a_small_hole_is_found_and_a_large_opening_is_not() {
    let mut glb = Glb::default();
    glb.triangles.remove(0);
    let checked = glb.check();
    assert!(
        only_problem(&checked).starts_with("1 small holes"),
        "{checked:?}"
    );
    assert!(only_problem(&checked).contains("(0.0"), "{checked:?}");

    // The neck of a body: the top quarter is gone.
    let mut glb = Glb::default();
    let quarter = glb.triangles.len() / 4;
    glb.triangles
        .drain(..quarter / GRID as usize * GRID as usize - GRID as usize);
    assert_eq!(problems(&glb.check()), [""; 0]);
}

#[test]
fn an_edge_with_three_triangles_and_a_flat_one_are_found() {
    let mut glb = Glb::default();
    let [a, b, _] = glb.triangles[100];
    glb.triangles.push([a, b, 1]);
    glb.triangles.push([a, a, b]);
    let checked = glb.check();
    let problems = problems(&checked).join("\n");
    assert!(
        problems.contains("1 edges shared by more than two"),
        "{problems}"
    );
    assert!(problems.contains("1 triangles with no area"), "{problems}");
}

#[test]
fn budget_and_texture() {
    let folder = TempDir::new().unwrap();
    let file = Glb {
        picture: Some([4096, 512]),
        ..Glb::default()
    }
    .write(&folder, "big.glb");
    let budget = Budget {
        triangles: 1000,
        ..Budget::WEB
    };
    let checked = Check::new(vec![file], budget).unwrap().run().unwrap();
    let problems = problems(&checked).join("\n");
    assert!(problems.contains("over the budget of 1000"), "{problems}");
    assert!(
        problems.contains("texture skin is 4096x512, over 2048"),
        "{problems}"
    );
    assert!(problems.contains("no UV map"), "{problems}");
}

#[test]
fn vertices_without_a_bone_are_found() {
    let glb = Glb {
        bones: vec![("Hips", 0.0)],
        weight: 0.0,
        ..Glb::default()
    };
    let checked = glb.check();
    assert!(
        only_problem(&checked).contains("follow no bone"),
        "{checked:?}"
    );
}

#[test]
fn the_rest_pose_is_measured_not_the_stored_one() {
    let glb = Glb {
        bones: vec![("Hips", 5.0)],
        ..Glb::default()
    };
    let checked = glb.check();
    assert!((checked.parts[0].low[1] - 5.0).abs() < 1e-4, "{checked:?}");
}

#[test]
fn parts_must_share_the_skeleton() {
    let folder = TempDir::new().unwrap();
    let part = |name: &str, bones: Vec<(&'static str, f32)>| {
        Glb {
            bones,
            ..Glb::default()
        }
        .write(&folder, name)
    };
    let body = part(
        "body.glb",
        vec![("Hips", 0.0), ("Head", 1.5), ("Hand", 1.0)],
    );
    let hair = part("hair.glb", vec![("Hips", 0.0), ("Head", 1.5)]);
    let sword = part("sword.glb", vec![]);
    assert_eq!(
        problems(&check(&[hair.clone(), body.clone(), sword])),
        [""; 0]
    );

    let hat = part("hat.glb", vec![("Hips", 0.0), ("head", 1.5)]);
    let checked = check(&[body.clone(), hat]);
    assert_eq!(checked.findings[0].file, "hat.glb");
    assert_eq!(only_problem(&checked), "1 bones are not in body.glb: head");

    let boots = part("boots.glb", vec![("Hips", 0.3)]);
    assert!(
        only_problem(&check(&[body, boots]))
            .starts_with("1 bones are in another place than in body.glb: Hips")
    );
}

#[test]
fn broken_files_are_errors_not_panics() {
    let folder = TempDir::new().unwrap();
    let good = std::fs::read(Glb::default().write(&folder, "good.glb")).unwrap();
    let fails = |bytes: &[u8], why: &str| {
        let path = folder.path().join("bad.glb");
        std::fs::write(&path, bytes).unwrap();
        let error = Check::new(vec![path], Budget::WEB)
            .unwrap()
            .run()
            .unwrap_err();
        assert!(format!("{error:#}").contains(why), "{why}: {error:#}");
    };
    fails(b"", "not a glTF file");
    fails(b"not a model", "not a glTF file");
    fails(b"glTF", "version 2");
    fails(&good[..good.len() / 2], "cut short");
    let error = refused(|json| json["accessors"][0]["count"] = json!(9_000));
    assert!(error.contains("outside its buffer view"), "{error}");
    let error = refused(|json| json["bufferViews"][0]["byteStride"] = json!(0));
    assert!(error.contains("overlaps"), "{error}");
    let error = refused(|json| json["nodes"][0]["mesh"] = json!(7));
    assert!(error.contains("mesh 7 does not exist"), "{error}");
    let error = refused(|json| json["extensionsRequired"] = json!(["KHR_draco_mesh_compression"]));
    assert!(error.contains("before packing"), "{error}");
    assert!(Check::new(vec![], Budget::WEB).is_err());
    assert!(
        Check::new(vec![Path::new("missing.glb").into()], Budget::WEB)
            .unwrap()
            .run()
            .is_err()
    );
}

/// Changes the JSON of a good .glb, and says why the check refuses it.
fn refused(change: impl Fn(&mut Value)) -> String {
    let folder = TempDir::new().unwrap();
    let path = Glb::default().write(&folder, "a.glb");
    let bytes = std::fs::read(&path).unwrap();
    let end = 20 + u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let mut json = serde_json::from_slice(&bytes[20..end]).unwrap();
    change(&mut json);
    std::fs::write(&path, pack(&json, &bytes[end + 8..])).unwrap();
    let error = Check::new(vec![path], Budget::WEB)
        .unwrap()
        .run()
        .unwrap_err();
    format!("{error:#}")
}

#[test]
fn a_model_reads_only_files_in_its_folder() {
    let folder = TempDir::new().unwrap();
    let secret = folder.path().join("secret.png");
    std::fs::write(&secret, "secret").unwrap();
    let absolute = format!("file://{}", secret.display());
    for uri in [
        &absolute,
        "../../../../../../../../etc/hosts",
        "http://localhost/a.png",
        "//server/share/a.png",
        "file://server/share/a.png",
        "..%2f..%2f..%2f..%2f..%2f..%2f..%2f..%2fetc%2fhosts",
    ] {
        let error = refused(|json| json["images"] = json!([{ "uri": uri }]));
        assert!(
            error.contains("in the folder of the model"),
            "{uri}: {error}"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_link_out_of_the_folder_is_refused() {
    let folder = TempDir::new().unwrap();
    let inside = folder.path().join("model");
    std::fs::create_dir(&inside).unwrap();
    std::fs::write(folder.path().join("secret.bin"), "secret").unwrap();
    std::os::unix::fs::symlink(folder.path().join("secret.bin"), inside.join("a.bin")).unwrap();
    let path = inside.join("a.gltf");
    let json =
        json!({ "asset": { "version": "2.0" }, "buffers": [{ "uri": "a.bin", "byteLength": 6 }] });
    std::fs::write(&path, json.to_string()).unwrap();
    let error = Check::new(vec![path], Budget::WEB)
        .unwrap()
        .run()
        .unwrap_err();
    assert!(
        format!("{error:#}").contains("in the folder of the model"),
        "{error:#}"
    );
}

#[test]
fn a_circle_of_nodes_is_refused_and_a_deep_tree_is_not_a_crash() {
    let error = refused(|json| {
        json["nodes"] = json!([{ "mesh": 0, "children": [1] }, { "children": [0] }])
    });
    assert!(error.contains("two parents"), "{error}");
    let error = refused(|json| {
        let deep = (1..=200_000).map(|next| json!({ "children": [next] }));
        json["nodes"] = deep.chain([json!({})]).collect();
    });
    assert!(error.contains("no triangles"), "{error}");
}

#[test]
fn a_small_file_cannot_ask_for_much_memory() {
    let error = refused(|json| {
        json["nodes"] = (0..10_000).map(|_| json!({ "mesh": 0 })).collect();
        json["scenes"][0]["nodes"] = (0..10_000).collect();
    });
    assert!(error.contains("too large to check"), "{error}");
    let error = refused(|json| {
        // 5,000 nodes with one skin of 5,000 joints, and a mesh of almost nothing.
        json["accessors"][0]["count"] = json!(3);
        json["accessors"][1]["count"] = json!(3);
        json["nodes"] = (0..5_000)
            .map(|_| json!({ "mesh": 0, "skin": 0 }))
            .collect();
        json["scenes"][0]["nodes"] = (0..5_000).collect();
        json["skins"] = json!([{ "joints": (0..5_000).collect::<Vec<_>>() }]);
    });
    assert!(error.contains("too large to check"), "{error}");
    let error = refused(|json| {
        // One joint, but a long list of matrices, read again for each of 10,000 nodes.
        json["accessors"][0]["count"] = json!(3);
        json["accessors"][1]["count"] = json!(3);
        json["nodes"] = (0..10_000)
            .map(|_| json!({ "mesh": 0, "skin": 0 }))
            .collect();
        json["scenes"][0]["nodes"] = (0..10_000).collect();
        json["skins"] = json!([{ "joints": [0], "inverseBindMatrices": 3 }]);
    });
    assert!(error.contains("too large to check"), "{error}");
    let error = refused(|json| {
        let buffer = json["buffers"][0].clone();
        json["buffers"].as_array_mut().unwrap().push(buffer);
    });
    assert!(error.contains("two use the binary part"), "{error}");
}

#[test]
fn a_picture_beside_the_model_is_measured_from_its_start() {
    let folder = TempDir::new().unwrap();
    let path = Glb::default().write(&folder, "a.glb");
    let bytes = std::fs::read(&path).unwrap();
    let end = 20 + u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let mut json: Value = serde_json::from_slice(&bytes[20..end]).unwrap();
    json["images"] = json!([{ "uri": "my%20skin.png" }]);
    std::fs::write(&path, pack(&json, &bytes[end + 8..])).unwrap();
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\x02\0\0\0\x01\0".to_vec();
    png.resize(3 << 20, 0);
    std::fs::write(folder.path().join("my skin.png"), png).unwrap();
    assert_eq!(check(&[path]).parts[0].textures[0].size, Some([512, 256]));
}

/// The maker and the checker know nothing of each other, so each is a test of the other.
#[test]
fn a_made_model_is_clean_with_its_bones_clips_and_picture() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("bat.glb");
    let recipe = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/models/bat.json");
    let made = game_mcp::adapter::files::model::make(Path::new(recipe), &file, None).unwrap();
    assert_eq!(made.findings, []);
    let far = folder.path().join("far.glb");
    let far = game_mcp::adapter::files::model::make(Path::new(recipe), &far, Some(300)).unwrap();
    assert!(far.about.triangles <= 300 && made.about.triangles > 300);
    assert_eq!(far.about.clips, made.about.clips);
    assert_eq!(made.about.clips, ["Bite", "Die", "Fly"]);
    assert!(made.picture.exists());
    let checked = Check::new(vec![file], Budget::WEB).unwrap().run().unwrap();
    assert!(checked.is_clean(), "{:?}", checked.findings);
    // One for each part, and one more for each wing and ear, which bend.
    assert_eq!(checked.parts[0].bones, made.about.parts.len() + 4);
}

#[test]
fn a_made_model_over_its_triangles_is_told_and_leaves_a_texture_of_its_name_alone() {
    let folder = tempfile::tempdir().unwrap();
    let parts: Vec<_> = (0..20)
        .map(|x| {
            json!({ "name": format!("ball {x}"), "colour": "#ffffff",
                "shapes": [{ "form": "ball", "at": [x * 2, 0, 0], "size": [1, 1, 1] }] })
        })
        .collect();
    let recipe = folder.path().join("balls.json");
    fs::write(
        &recipe,
        json!({ "triangles": 50, "parts": parts }).to_string(),
    )
    .unwrap();
    let texture = folder.path().join("balls.png");
    fs::write(&texture, "mine").unwrap();
    let made =
        game_mcp::adapter::files::model::make(&recipe, &folder.path().join("balls.glb"), None)
            .unwrap();
    assert!(
        made.findings
            .iter()
            .any(|f| f.problem.contains("over the budget of 50")),
        "{:?}",
        made.findings
    );
    assert_eq!(fs::read_to_string(texture).unwrap(), "mine");
}
