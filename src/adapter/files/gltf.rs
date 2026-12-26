//! Reads glTF 2.0 files (.glb, .gltf): only what a check needs, and nothing the file says is trusted.
//!
//! Every index and length is checked where it is used, so a broken file is an error, never a panic.

use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, prelude::BASE64_STANDARD};
use serde::{Deserialize, Serialize, de::IgnoredAny};
use url::Url;

/// A list of columns, as in the file.
pub type Matrix = [[f32; 4]; 4];

pub const IDENTITY: Matrix = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// A model file may come from anywhere, so what it can make this read and hold is limited.
const MAX_FILE_BYTES: u64 = 512 << 20;
/// The size of a picture is in its first bytes, after at most some notes and a colour profile.
const PICTURE_START: u64 = 1 << 20;
/// With these the vertices are packed, and only a decoder can read them.
const PACKED: [&str; 3] = [
    "KHR_draco_mesh_compression",
    "EXT_meshopt_compression",
    "KHR_meshopt_compression",
];

/// An open file with its binary data.
pub struct Gltf {
    document: Document,
    buffers: Vec<Vec<u8>>,
    file: PathBuf,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Document {
    asset: Asset,
    #[serde(default)]
    extensions_required: Vec<String>,
    scene: Option<usize>,
    #[serde(default)]
    scenes: Vec<Scene>,
    #[serde(default)]
    nodes: Vec<Node>,
    #[serde(default)]
    meshes: Vec<Mesh>,
    #[serde(default)]
    skins: Vec<Skin>,
    #[serde(default)]
    materials: Vec<Material>,
    #[serde(default)]
    images: Vec<Image>,
    #[serde(default)]
    textures: Vec<Picture>,
    #[serde(default)]
    animations: Vec<Animation>,
    #[serde(default)]
    accessors: Vec<Accessor>,
    #[serde(default)]
    buffer_views: Vec<View>,
    #[serde(default)]
    buffers: Vec<Buffer>,
}

#[derive(Deserialize)]
struct Asset {
    version: String,
}

#[derive(Deserialize)]
struct Scene {
    #[serde(default)]
    nodes: Vec<usize>,
}

#[derive(Deserialize)]
pub struct Node {
    pub name: Option<String>,
    pub mesh: Option<usize>,
    pub skin: Option<usize>,
    #[serde(default)]
    children: Vec<usize>,
    matrix: Option<[f32; 16]>,
    #[serde(default)]
    translation: [f32; 3],
    rotation: Option<[f32; 4]>,
    scale: Option<[f32; 3]>,
}

impl Node {
    /// Place, turn and size relative to the parent.
    fn local(&self) -> Matrix {
        if let Some(m) = &self.matrix {
            return [0, 4, 8, 12].map(|c| [m[c], m[c + 1], m[c + 2], m[c + 3]]);
        }
        let [x, y, z, w] = self.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
        let [sx, sy, sz] = self.scale.unwrap_or([1.0; 3]);
        let [tx, ty, tz] = self.translation;
        [
            [
                (1.0 - 2.0 * (y * y + z * z)) * sx,
                2.0 * (x * y + z * w) * sx,
                2.0 * (x * z - y * w) * sx,
                0.0,
            ],
            [
                2.0 * (x * y - z * w) * sy,
                (1.0 - 2.0 * (x * x + z * z)) * sy,
                2.0 * (y * z + x * w) * sy,
                0.0,
            ],
            [
                2.0 * (x * z + y * w) * sz,
                2.0 * (y * z - x * w) * sz,
                (1.0 - 2.0 * (x * x + y * y)) * sz,
                0.0,
            ],
            [tx, ty, tz, 1.0],
        ]
    }
}

#[derive(Deserialize)]
pub struct Mesh {
    pub primitives: Vec<Primitive>,
}

#[derive(Deserialize)]
pub struct Primitive {
    pub attributes: HashMap<String, usize>,
    pub indices: Option<usize>,
    pub material: Option<usize>,
    mode: Option<u32>,
}

impl Primitive {
    /// Three corners for each triangle, from the corners in the order of the file.
    pub fn triangles(&self, corners: &[u32]) -> Result<Vec<[u32; 3]>> {
        Ok(match self.mode.unwrap_or(4) {
            // Points and lines.
            0..=3 => Vec::new(),
            4 => corners.as_chunks::<3>().0.to_vec(),
            5 => corners.windows(3).map(|c| [c[0], c[1], c[2]]).collect(),
            6 => corners
                .get(1..)
                .unwrap_or_default()
                .windows(2)
                .map(|c| [corners[0], c[0], c[1]])
                .collect(),
            mode => bail!("{mode} is not a kind of triangles"),
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Skin {
    pub joints: Vec<usize>,
    pub inverse_bind_matrices: Option<usize>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Material {
    pbr_metallic_roughness: Option<Surface>,
    normal_texture: Option<Used>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Surface {
    base_color_texture: Option<IgnoredAny>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Image {
    name: Option<String>,
    uri: Option<String>,
    buffer_view: Option<usize>,
}

/// Which texture a material uses, and with which UV map.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Used {
    index: usize,
    #[serde(default)]
    tex_coord: usize,
    extensions: Option<IgnoredAny>,
}

/// A texture: a picture with a way to repeat it.
#[derive(Deserialize)]
struct Picture {
    source: Option<usize>,
}

#[derive(Deserialize)]
struct Animation {
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Accessor {
    buffer_view: Option<usize>,
    #[serde(default)]
    byte_offset: usize,
    component_type: u32,
    #[serde(default)]
    normalized: bool,
    count: usize,
    #[serde(rename = "type")]
    shape: String,
    sparse: Option<IgnoredAny>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct View {
    buffer: usize,
    #[serde(default)]
    byte_offset: usize,
    byte_length: usize,
    byte_stride: Option<usize>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Buffer {
    uri: Option<String>,
    byte_length: usize,
}

/// A picture in the file or beside it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Texture {
    pub name: String,
    /// Not known for formats other than PNG and JPEG.
    pub size: Option<[u32; 2]>,
}

/// One number of an accessor. `most` is the largest of its kind.
#[derive(Clone, Copy)]
enum Number {
    Whole { value: u32, most: f32 },
    Signed { value: i32, most: f32 },
    Real(f32),
}

impl Gltf {
    pub fn read(file: &Path) -> Result<Self> {
        let file = file.canonicalize()?;
        let bytes = read_file(&file)?;
        let (json, mut binary) = split(&bytes)?;
        let document: Document = serde_json::from_slice(json).context("not a glTF file")?;
        ensure!(
            document.asset.version.starts_with("2."),
            "glTF {} is not supported, only 2.0",
            document.asset.version
        );
        if let Some(packed) = document
            .extensions_required
            .iter()
            .find(|name| PACKED.contains(&name.as_str()))
        {
            bail!("the vertices are packed with {packed}; check the model before packing it");
        }
        let mut total = 0;
        let mut buffers = Vec::with_capacity(document.buffers.len());
        // A loop, not a map: each buffer may fail, and all share one limit.
        for buffer in &document.buffers {
            let bytes = match &buffer.uri {
                Some(uri) => read_uri(uri, &file)?,
                // Taken: only one buffer can be the binary part of the file.
                None => binary
                    .take()
                    .context("a buffer has no data, or two use the binary part")?
                    .to_vec(),
            };
            ensure!(bytes.len() >= buffer.byte_length, "a buffer is cut short");
            total += bytes.len() as u64;
            ensure!(
                total <= MAX_FILE_BYTES,
                "the buffers are too large to check"
            );
            buffers.push(bytes);
        }
        Ok(Self {
            document,
            buffers,
            file,
        })
    }

    pub fn file_name(&self) -> String {
        self.file
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }

    pub fn node(&self, index: usize) -> Result<&Node> {
        at(&self.document.nodes, index, "node")
    }

    pub fn mesh(&self, index: usize) -> Result<&Mesh> {
        at(&self.document.meshes, index, "mesh")
    }

    pub fn skin(&self, index: usize) -> Result<&Skin> {
        at(&self.document.skins, index, "skin")
    }

    /// How many elements an accessor says it has.
    pub fn count(&self, accessor: usize) -> Result<usize> {
        Ok(at(&self.document.accessors, accessor, "accessor")?.count)
    }

    pub fn animations(&self) -> Vec<String> {
        self.document
            .animations
            .iter()
            .map(|a| a.name.clone().unwrap_or_else(|| "unnamed".into()))
            .collect()
    }

    pub fn has_texture(&self, primitive: &Primitive) -> Result<bool> {
        let Some(material) = primitive.material else {
            return Ok(false);
        };
        let material = at(&self.document.materials, material, "material")?;
        let colour = material
            .pbr_metallic_roughness
            .as_ref()
            .is_some_and(|surface| surface.base_color_texture.is_some());
        Ok(colour || material.normal_texture.is_some())
    }

    /// The bytes of the normal map, if it is in the file or beside it and lies on the first UV map as is.
    pub fn normal_map(&self, primitive: &Primitive) -> Result<Option<Vec<u8>>> {
        let Some(material) = primitive.material else {
            return Ok(None);
        };
        let material = at(&self.document.materials, material, "material")?;
        let Some(used) = &material.normal_texture else {
            return Ok(None);
        };
        if used.tex_coord != 0 || used.extensions.is_some() {
            return Ok(None);
        }
        let Some(source) = at(&self.document.textures, used.index, "texture")?.source else {
            return Ok(None);
        };
        let image = at(&self.document.images, source, "picture")?;
        Ok(match (&image.uri, image.buffer_view) {
            (Some(uri), _) => Some(read_uri(uri, &self.file)?),
            (None, Some(view)) => Some(self.view(view)?.to_vec()),
            (None, None) => None,
        })
    }

    /// Every node of the scene, by number, with its place in the world. A list instead of
    /// recursion, and no node twice: a broken file may be very deep, or a circle.
    pub fn placed(&self) -> Result<Vec<(usize, Matrix)>> {
        let scene = self.document.scene.unwrap_or(0);
        let mut waiting: Vec<_> = at(&self.document.scenes, scene, "scene")?
            .nodes
            .iter()
            .map(|&node| (node, IDENTITY))
            .collect();
        let mut placed = Vec::new();
        let mut seen = HashSet::new();
        while let Some((index, parent)) = waiting.pop() {
            ensure!(seen.insert(index), "a node has two parents");
            let node = self.node(index)?;
            let world = times(&parent, &node.local());
            waiting.extend(node.children.iter().map(|&child| (child, world)));
            placed.push((index, world));
        }
        Ok(placed)
    }

    /// `N` numbers for each element. Whole numbers marked as normalised become 0 to 1, or -1 to 1.
    pub fn reals<const N: usize>(&self, accessor: usize) -> Result<Vec<[f32; N]>> {
        let normalized = at(&self.document.accessors, accessor, "accessor")?.normalized;
        self.elements(accessor, |number| {
            Ok(match number {
                Number::Real(value) => value,
                Number::Whole { value, most } if normalized => value as f32 / most,
                Number::Whole { value, .. } => value as f32,
                Number::Signed { value, most } if normalized => (value as f32 / most).max(-1.0),
                Number::Signed { value, .. } => value as f32,
            })
        })
    }

    /// `N` whole numbers for each element: corners of triangles, or bones.
    pub fn wholes<const N: usize>(&self, accessor: usize) -> Result<Vec<[u32; N]>> {
        self.elements(accessor, |number| match number {
            Number::Whole { value, .. } => Ok(value),
            Number::Signed { .. } | Number::Real(_) => bail!("an index is not a whole number"),
        })
    }

    fn elements<T: Copy + Default, const N: usize>(
        &self,
        accessor: usize,
        convert: impl Fn(Number) -> Result<T>,
    ) -> Result<Vec<[T; N]>> {
        let accessor = at(&self.document.accessors, accessor, "accessor")?;
        ensure!(
            accessor.sparse.is_none(),
            "sparse vertices are not supported; export without them"
        );
        let numbers = match accessor.shape.as_str() {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" | "MAT2" => 4,
            "MAT3" => 9,
            "MAT4" => 16,
            other => bail!("{other} is not a kind of element"),
        };
        ensure!(numbers == N, "expected {N} numbers, found {numbers}");
        let width = match accessor.component_type {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            5125 | 5126 => 4,
            other => bail!("{other} is not a kind of number"),
        };
        let size = width * N;
        let view = accessor.buffer_view.context("mesh data is missing")?;
        let stride = at(&self.document.buffer_views, view, "buffer view")?
            .byte_stride
            .unwrap_or(size);
        // A step of 0 would let any count fit.
        ensure!(stride >= size, "mesh data overlaps");
        let data = self
            .view(view)?
            .get(accessor.byte_offset..)
            .unwrap_or_default();
        let needed = match accessor.count {
            0 => Some(0),
            count => (count - 1)
                .checked_mul(stride)
                .and_then(|length| length.checked_add(size)),
        };
        ensure!(
            needed.is_some_and(|needed| needed <= data.len()),
            "mesh data is outside its buffer view"
        );
        // Loops, not maps: each number may fail.
        let mut all = Vec::with_capacity(accessor.count);
        for bytes in data.chunks(stride).take(accessor.count) {
            let mut element = [T::default(); N];
            for (value, bytes) in element.iter_mut().zip(bytes.chunks_exact(width)) {
                *value = convert(number(accessor.component_type, bytes)?)?;
            }
            all.push(element);
        }
        Ok(all)
    }

    fn view(&self, index: usize) -> Result<&[u8]> {
        let view = at(&self.document.buffer_views, index, "buffer view")?;
        at(&self.buffers, view.buffer, "buffer")?
            .get(view.byte_offset..)
            .and_then(|bytes| bytes.get(..view.byte_length))
            .context("a buffer view is outside its buffer")
    }

    pub fn textures(&self) -> Result<Vec<Texture>> {
        self.document
            .images
            .iter()
            .enumerate()
            .map(|(index, image)| {
                let (file, size) = match (&image.uri, image.buffer_view) {
                    (Some(uri), _) => (
                        (!uri.starts_with("data:")).then_some(uri),
                        picture_size(&read_picture_start(uri, &self.file)?),
                    ),
                    (None, Some(view)) => (None, picture_size(self.view(view)?)),
                    (None, None) => bail!("a picture has no data"),
                };
                let name = image.name.as_ref().or(file);
                Ok(Texture {
                    name: name.map_or_else(|| format!("#{index}"), String::clone),
                    size,
                })
            })
            .collect()
    }
}

/// `a` after `b`.
pub fn times(a: &Matrix, b: &Matrix) -> Matrix {
    b.map(|column| [0, 1, 2, 3].map(|row| (0..4).map(|k| a[k][row] * column[k]).sum()))
}

fn at<'a, T>(all: &'a [T], index: usize, what: &str) -> Result<&'a T> {
    all.get(index)
        .with_context(|| format!("{what} {index} does not exist"))
}

fn number(component_type: u32, bytes: &[u8]) -> Result<Number> {
    Ok(match (component_type, bytes) {
        (5120, &[a]) => Number::Signed {
            value: i8::from_le_bytes([a]).into(),
            most: i8::MAX.into(),
        },
        (5121, &[a]) => Number::Whole {
            value: a.into(),
            most: u8::MAX.into(),
        },
        (5122, &[a, b]) => Number::Signed {
            value: i16::from_le_bytes([a, b]).into(),
            most: i16::MAX.into(),
        },
        (5123, &[a, b]) => Number::Whole {
            value: u16::from_le_bytes([a, b]).into(),
            most: u16::MAX.into(),
        },
        (5125, &[a, b, c, d]) => Number::Whole {
            value: u32::from_le_bytes([a, b, c, d]),
            most: u32::MAX as f32,
        },
        (5126, &[a, b, c, d]) => Number::Real(f32::from_le_bytes([a, b, c, d])),
        _ => bail!("{component_type} is not a kind of number"),
    })
}

/// The JSON and, in a .glb, the binary part.
fn split(bytes: &[u8]) -> Result<(&[u8], Option<&[u8]>)> {
    if !bytes.starts_with(b"glTF") {
        return Ok((bytes, None));
    }
    let word = |at: usize| {
        let four = bytes.get(at..)?.first_chunk::<4>()?;
        Some(u32::from_le_bytes(*four))
    };
    ensure!(word(4) == Some(2), "only version 2 of .glb is supported");
    // The kind of the part, its bytes, and where the next part starts.
    let part = |at: usize| {
        let length = usize::try_from(word(at)?).ok()?;
        let content = bytes.get(at + 8..)?.get(..length)?;
        Some((word(at + 4)?.to_le_bytes(), content, at + 8 + length))
    };
    let (kind, json, next) = part(12).context("the file is cut short")?;
    ensure!(&kind == b"JSON", "the .glb does not start with its JSON");
    if next >= bytes.len() {
        return Ok((json, None));
    }
    let (kind, binary, _) = part(next).context("the file is cut short")?;
    Ok((json, (&kind == b"BIN\0").then_some(binary)))
}

fn read_file(path: &Path) -> Result<Vec<u8>> {
    let about = fs::metadata(path).with_context(|| format!("could not read {}", path.display()))?;
    ensure!(about.is_file(), "{} is not a file", path.display());
    ensure!(
        about.len() <= MAX_FILE_BYTES,
        "{} is too large to check",
        path.display()
    );
    fs::read(path).with_context(|| format!("could not read {}", path.display()))
}

fn read_uri(uri: &str, file: &Path) -> Result<Vec<u8>> {
    match embedded(uri)? {
        Some(bytes) => Ok(bytes),
        None => read_file(&beside(uri, file)?),
    }
}

/// Only the start: a file can name any number of pictures, and only their size is needed.
fn read_picture_start(uri: &str, file: &Path) -> Result<Vec<u8>> {
    if let Some(bytes) = embedded(uri)? {
        return Ok(bytes);
    }
    let path = beside(uri, file)?;
    let about = || format!("could not read {}", path.display());
    ensure!(path.is_file(), "{} is not a file", path.display());
    let mut start = Vec::new();
    fs::File::open(&path)
        .with_context(about)?
        .take(PICTURE_START)
        .read_to_end(&mut start)
        .with_context(about)?;
    Ok(start)
}

fn embedded(uri: &str) -> Result<Option<Vec<u8>>> {
    let Some(data) = uri.strip_prefix("data:") else {
        return Ok(None);
    };
    let (_, data) = data
        .split_once(";base64,")
        .context("embedded data is not base64")?;
    Ok(Some(BASE64_STANDARD.decode(data)?))
}

/// The path of a file the model names, which must be in the folder of the model.
fn beside(uri: &str, file: &Path) -> Result<PathBuf> {
    let outside = || format!("{uri} is not a file in the folder of the model");
    let folder = file.parent().with_context(outside)?;
    let base = Url::from_file_path(file)
        .ok()
        .and_then(|file| file.join(".").ok())
        .with_context(outside)?;
    // Compared as text first: on Windows only looking at //server/... already logs in there.
    let path = base
        .join(uri)
        .ok()
        .filter(|url| url.as_str().starts_with(base.as_str()))
        .and_then(|url| url.to_file_path().ok())
        .with_context(outside)?
        .canonicalize()
        .with_context(|| format!("could not read {uri}"))?;
    // And again after following links.
    ensure!(path.starts_with(folder), outside());
    Ok(path)
}

/// Width and height from the first bytes of a PNG or JPEG.
fn picture_size(bytes: &[u8]) -> Option<[u32; 2]> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        let side = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
        return Some([side(16)?, side(20)?]);
    }
    let mut at = bytes.starts_with(&[0xff, 0xd8]).then_some(2)?;
    loop {
        let marker = *bytes.get(at + 1)?;
        let short = |at: usize| Some(u16::from_be_bytes([*bytes.get(at)?, *bytes.get(at + 1)?]));
        if bytes[at] != 0xff {
            return None;
        }
        if marker == 0xff {
            at += 1;
            continue;
        }
        // Start of frame; C4, C8 and CC in this range are something else.
        if matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc) {
            return Some([short(at + 7)?.into(), short(at + 5)?.into()]);
        }
        at += 2 + usize::from(short(at + 2)?);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_size_of_a_jpeg_is_after_its_notes() {
        let mut jpeg = vec![0xff, 0xd8, 0xff, 0xe0, 0, 4, 1, 2, 0xff, 0xff, 0xc0];
        jpeg.extend([0, 17, 8, 1, 0, 2, 0]);
        assert_eq!(picture_size(&jpeg), Some([512, 256]));
        assert_eq!(picture_size(&jpeg[..12]), None);
        assert_eq!(picture_size(b"RIFF"), None);
    }

    #[test]
    fn a_node_is_sized_then_turned_then_moved() {
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let node: Node = serde_json::from_value(serde_json::json!({
            "translation": [10, 0, 0], "rotation": [0, 0, half, half], "scale": [2, 1, 1],
        }))
        .unwrap();
        // A quarter turn about z brings x to y.
        let [x, y, ..] = node.local();
        assert!((x[1] - 2.0).abs() < 1e-5 && x[0].abs() < 1e-5, "{x:?}");
        assert!((y[0] + 1.0).abs() < 1e-5, "{y:?}");
        assert_eq!(node.local()[3], [10.0, 0.0, 0.0, 1.0]);
    }
}
