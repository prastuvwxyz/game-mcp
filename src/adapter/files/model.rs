//! Is a 3D model (glTF) ready for a game? Reads the file only: no browser, no engine, no Blender.
//!
//! Several files are the parts of one character: they share the budget, and must share the skeleton.

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;

use super::{
    gltf::{Gltf, IDENTITY, Matrix, Primitive, Skin, Texture, times},
    picture,
};
use crate::domain::{
    make::{About, Recipe, Shot},
    shade::{Map, Relief, Relieved, relief},
};

type Point = [f32; 3];

/// A gap whose edge is shorter than this share of the model is a defect, not an opening.
const SMALL_HOLE: f32 = 0.1;
/// A piece with more open edges than this share is a sheet, such as a leaf or an eyelash.
const SHEET: f32 = 0.25;
/// How far a joint may sit from the same joint in another part, as a share of the model.
const JOINT_DRIFT: f32 = 0.01;
/// The attributes of a vertex that are read.
const READ: [&str; 5] = ["POSITION", "NORMAL", "TEXCOORD_0", "JOINTS_0", "WEIGHTS_0"];
/// Elements of all data that is read, counted again for each node that shows the mesh.
const MAX_NUMBERS: usize = 20_000_000;
/// How many names or places a finding lists.
const EXAMPLES: usize = 3;

/// What one character or thing may cost.
#[derive(Debug, Clone, Copy)]
pub struct Budget {
    pub triangles: usize,
    pub materials: usize,
    /// The longest side of a texture, in pixels.
    pub texture: u32,
}

impl Budget {
    /// For a three.js game, phones included.
    pub const WEB: Self = Self {
        triangles: 15_000,
        materials: 1,
        texture: 2048,
    };
    pub const UNITY: Self = Self {
        triangles: 30_000,
        materials: 2,
        texture: 2048,
    };
}

/// One or more model files, with the budget they share.
#[derive(Debug, Clone)]
pub struct Check {
    files: Vec<PathBuf>,
    budget: Budget,
}

impl Check {
    pub fn new(files: Vec<PathBuf>, budget: Budget) -> Result<Self> {
        ensure!(!files.is_empty(), "name at least one .glb or .gltf file");
        ensure!(
            budget.triangles > 0 && budget.materials > 0 && budget.texture > 0,
            "a budget must be more than 0"
        );
        Ok(Self { files, budget })
    }

    pub fn run(&self) -> Result<Checked> {
        // A loop, not a map: each file may fail.
        let mut models = Vec::with_capacity(self.files.len());
        for file in &self.files {
            models.push(
                Model::read(file).with_context(|| format!("could not check {}", file.display()))?,
            );
        }
        let mut findings: Vec<_> = models.iter().flat_map(Model::findings).collect();
        findings.extend(over_budget(&models, self.budget));
        findings.extend(misfits(&models));
        Ok(Checked {
            triangles: models.iter().map(|m| m.part.triangles).sum(),
            parts: models.into_iter().map(|m| m.part).collect(),
            findings,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Checked {
    pub triangles: usize,
    pub parts: Vec<Part>,
    /// What to repair. Empty means ready.
    pub findings: Vec<Finding>,
}

impl Checked {
    pub fn is_clean(&self) -> bool {
        self.findings.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    pub file: String,
    pub problem: String,
    pub fix: &'static str,
}

/// What is in one file.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Part {
    pub file: String,
    pub triangles: usize,
    /// Pieces that are not joined to each other.
    pub pieces: usize,
    pub materials: usize,
    pub textures: Vec<Texture>,
    /// What each normal map does to the light.
    pub relief: Vec<Relief>,
    /// Lowest and highest corner in the rest pose, y up. Feet on the ground: y starts at 0.
    pub low: Point,
    pub high: Point,
    pub bones: usize,
    pub animations: Vec<String>,
}

/// A model that was made here.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Written {
    pub file: PathBuf,
    /// Front, half, side and back; below, four moments of each clip.
    pub picture: PathBuf,
    pub bytes: usize,
    #[serde(flatten)]
    pub about: About,
    /// What to repair. Empty means ready.
    pub findings: Vec<Finding>,
}

/// Makes the model of a recipe file, with a picture next to it, and checks it.
pub fn make(recipe: &Path, file: &Path, triangles: Option<usize>) -> Result<Written> {
    ensure!(
        file.extension()
            .is_some_and(|kind| kind.eq_ignore_ascii_case("glb")),
        "a model is a .glb file, not {}",
        file.display()
    );
    let text = fs::read_to_string(recipe)
        .with_context(|| format!("could not read {}", recipe.display()))?;
    let recipe = Recipe::read(&text, triangles)?;
    let made = recipe.make()?;
    let bytes = made.glb()?;
    fs::write(file, &bytes).with_context(|| format!("could not write {}", file.display()))?;
    // Not the plain name: a texture of the game may be called that.
    let picture = file.with_extension("preview.png");
    picture::save(&made.picture(), &picture)?;
    let about = made.about();
    let budget = Budget {
        triangles: recipe.triangles,
        materials: usize::MAX,
        ..Budget::WEB
    };
    let checked = Check::new(vec![file.to_owned()], budget)?.run()?;
    let mut findings = checked.findings;
    findings.extend(about.off.iter().map(|(part, far)| Finding {
        file: file.display().to_string(),
        problem: format!(
            "{part} is up to {:.0}% of its size away from the recipe",
            far * 100.0
        ),
        fix: "give the model more triangles, the part more `detail`, or make another part simpler",
    }));
    findings.extend(about.flicker.iter().map(|[a, b]| Finding {
        file: file.display().to_string(),
        problem: format!("{a} and {b} have a face in the same place, which flickers"),
        fix: "make one of them a little larger or smaller, or move it",
    }));
    Ok(Written {
        file: file.to_owned(),
        picture,
        bytes: bytes.len(),
        about,
        findings,
    })
}

/// Draws the thing of a recipe alone, for a bag, a shop or a card: a square .png with nothing behind it.
pub fn draw(recipe: &Path, file: &Path, shot: Shot) -> Result<()> {
    ensure!(
        (16..=1024).contains(&shot.size),
        "a picture is 16 to 1024 pixels wide, not {}",
        shot.size
    );
    ensure!(
        (0.0..=0.1).contains(&shot.line),
        "a line is 0 to 0.1 of the picture, not {}",
        shot.line
    );
    ensure!(
        shot.turn.iter().all(|it| it.abs() <= 360.0),
        "a turn is up to 360 degrees, not {:?}",
        shot.turn
    );
    let text = fs::read_to_string(recipe)
        .with_context(|| format!("could not read {}", recipe.display()))?;
    picture::save(&Recipe::read(&text, None)?.make()?.shot(shot), file)
}

struct Model {
    part: Part,
    surface: Surface,
    joints: Vec<Joint>,
    /// Vertices that no bone moves, in a mesh that has bones.
    unweighted: usize,
    textured_without_uv: bool,
}

struct Joint {
    name: Option<String>,
    at: Point,
}

impl Model {
    fn read(file: &Path) -> Result<Self> {
        let gltf = Gltf::read(file)?;
        let placed = gltf.placed()?;
        ensure_not_huge(&gltf, &placed)?;
        let world: HashMap<usize, Matrix> = placed.iter().copied().collect();

        let mut surface = Surface::default();
        let mut unweighted = 0;
        let mut textured_without_uv = false;
        let mut materials = HashSet::new();
        let mut reliefs = Vec::new();
        let mut lit = HashSet::new();
        let mut seen_joints = HashSet::new();
        let mut joints = Vec::new();
        for &(node, at) in &placed {
            let node = gltf.node(node)?;
            let Some(mesh) = node.mesh else { continue };
            let bones = match node.skin {
                Some(skin) => {
                    let skin = gltf.skin(skin)?;
                    for &joint in skin
                        .joints
                        .iter()
                        .filter(|joint| seen_joints.insert(**joint))
                    {
                        joints.push(Joint {
                            name: gltf.node(joint)?.name.clone(),
                            at: origin(world.get(&joint).unwrap_or(&IDENTITY)),
                        });
                    }
                    Some(rest_pose(&gltf, skin, &world)?)
                }
                None => None,
            };
            let mut welded = HashMap::new();
            for (number, primitive) in gltf.mesh(mesh)?.primitives.iter().enumerate() {
                let shape = Shape::read(&gltf, primitive, at, bones.as_deref())?;
                unweighted += shape.unweighted;
                textured_without_uv |= gltf.has_texture(primitive)?
                    && !primitive.attributes.contains_key("TEXCOORD_0");
                materials.insert(primitive.material);
                // One mesh shown twice has one normal map.
                if lit.insert((mesh, number)) {
                    reliefs.extend(shape.relief(&gltf, primitive)?);
                }
                surface.add(&shape, &mut welded);
            }
        }
        ensure!(!surface.triangles.is_empty(), "the file has no triangles");

        let (low, high) = surface.bounds();
        surface.join();
        Ok(Self {
            part: Part {
                file: gltf.file_name(),
                triangles: surface.triangles.len(),
                pieces: surface.pieces(),
                materials: materials.len(),
                textures: gltf.textures()?,
                relief: reliefs,
                low,
                high,
                bones: joints.len(),
                animations: gltf.animations(),
            },
            surface,
            joints,
            unweighted,
            textured_without_uv,
        })
    }

    fn size(&self) -> f32 {
        longest(self.part.low, self.part.high)
    }

    fn finding(&self, problem: String, fix: &'static str) -> Finding {
        Finding {
            file: self.part.file.clone(),
            problem,
            fix,
        }
    }

    fn findings(&self) -> Vec<Finding> {
        let mut found = Vec::new();
        let mut say = |problem, fix| found.push(self.finding(problem, fix));
        let holes = self.surface.small_holes(self.size() * SMALL_HOLE);
        if !holes.is_empty() {
            say(
                format!(
                    "{} small holes, seen as dark specks, at {}",
                    holes.len(),
                    places(&holes)
                ),
                "close them before reducing triangles and again after (Blender: Select Non Manifold, then Fill)",
            );
        }
        let tangled = self.surface.tangled();
        if !tangled.is_empty() {
            say(
                format!(
                    "{} edges shared by more than two triangles, at {}",
                    tangled.len(),
                    places(&tangled)
                ),
                "remove the triangles inside, or separate the surfaces that touch",
            );
        }
        let flat = self.surface.flat();
        if flat > 0 {
            say(
                format!("{flat} triangles with no area"),
                "merge vertices by distance, or dissolve degenerate faces",
            );
        }
        if self.textured_without_uv {
            say(
                "a textured mesh has no UV map".into(),
                "unwrap it and bake the texture again",
            );
        }
        let worst = |of: fn(&Relief) -> f32| self.part.relief.iter().map(of).fold(0.0, f32::max);
        let facets = worst(|relief| relief.facets);
        if facets >= Relief::FACETS {
            say(
                format!(
                    "the normal map shows the triangles: the light jumps {facets} degrees at their edges"
                ),
                "bake it again with smooth shading on both meshes, and without a flat or split normal on the light one",
            );
        }
        let dents = worst(|relief| relief.dents);
        if dents >= Relief::DENTS {
            say(
                format!(
                    "the normal map is pitted: {dents} of 1000 pixels are dents in a smooth surface"
                ),
                "smooth the dense mesh, shorten the ray distance of the bake, and bake overlapping pieces apart",
            );
        }
        if self.unweighted > 0 {
            say(
                format!(
                    "{} vertices follow no bone and stay behind",
                    self.unweighted
                ),
                "give them weights (Blender: Weights, Normalize All, then paint what is black)",
            );
        }
        let mut names = HashSet::new();
        let twice: Vec<_> = self
            .joints
            .iter()
            .filter_map(|joint| joint.name.as_deref())
            .filter(|name| !names.insert(*name))
            .collect();
        if !twice.is_empty() {
            say(
                format!("bone names used twice: {}", some(&twice)),
                "give every bone its own name; animations and parts find bones by name",
            );
        }
        found
    }
}

fn over_budget(models: &[Model], budget: Budget) -> Vec<Finding> {
    let all = models
        .iter()
        .map(|m| m.part.file.as_str())
        .collect::<Vec<_>>()
        .join(" + ");
    let mut found = Vec::new();
    let triangles: usize = models.iter().map(|m| m.part.triangles).sum();
    if triangles > budget.triangles {
        found.push(Finding {
            file: all.clone(),
            problem: format!(
                "{triangles} triangles, over the budget of {}",
                budget.triangles
            ),
            fix: "reduce triangles and keep the detail in a normal map",
        });
    }
    // Parts are drawn one by one, so each has its own budget of materials.
    found.extend(
        models
            .iter()
            .filter(|m| m.part.materials > budget.materials)
            .map(|m| {
                m.finding(
                    format!(
                        "{} materials, over the budget of {}: each is one more draw call",
                        m.part.materials, budget.materials
                    ),
                    "join them into one material with one texture",
                )
            }),
    );
    found.extend(models.iter().flat_map(|m| {
        m.part.textures.iter().filter_map(move |texture| {
            let [width, height] = texture.size?;
            (width.max(height) > budget.texture).then(|| {
                m.finding(
                    format!(
                        "texture {} is {width}x{height}, over {}",
                        texture.name, budget.texture
                    ),
                    "make it smaller",
                )
            })
        })
    }));
    found
}

/// What keeps the parts from moving as one. The part with the most bones is the body.
fn misfits(models: &[Model]) -> Vec<Finding> {
    let Some(body) = models
        .iter()
        .rev()
        .max_by_key(|m| m.joints.len())
        .filter(|m| models.len() > 1 && !m.joints.is_empty())
    else {
        return Vec::new();
    };
    let bones: HashMap<&str, Point> = body
        .joints
        .iter()
        .filter_map(|joint| Some((joint.name.as_deref()?, joint.at)))
        .collect();
    let mut found = Vec::new();
    for part in models.iter().filter(|m| !std::ptr::eq(*m, body)) {
        let mut unknown = Vec::new();
        let mut moved = Vec::new();
        for joint in &part.joints {
            let name = joint.name.as_deref().unwrap_or("unnamed");
            match bones.get(name) {
                None => unknown.push(name),
                Some(at) if distance(*at, joint.at) > body.size() * JOINT_DRIFT => moved.push(name),
                Some(_) => {}
            }
        }
        if !unknown.is_empty() {
            found.push(part.finding(
                format!(
                    "{} bones are not in {}: {}",
                    unknown.len(),
                    body.part.file,
                    some(&unknown)
                ),
                "skin every part to the same skeleton, with the same bone names",
            ));
        }
        if !moved.is_empty() {
            found.push(part.finding(
                format!(
                    "{} bones are in another place than in {}: {}",
                    moved.len(),
                    body.part.file,
                    some(&moved)
                ),
                "export every part from the same skeleton in the same rest pose",
            ));
        }
    }
    found
}

/// Triangles of one primitive, where they are in the rest pose.
struct Shape {
    /// As stored: vertices split at a texture seam still have equal numbers here.
    stored: Vec<Point>,
    points: Vec<Point>,
    triangles: Vec<[u32; 3]>,
    unweighted: usize,
}

impl Shape {
    fn read(
        gltf: &Gltf,
        primitive: &Primitive,
        at: Matrix,
        bones: Option<&[Matrix]>,
    ) -> Result<Self> {
        let attribute = |name| primitive.attributes.get(name).copied();
        let stored: Vec<Point> =
            gltf.reals(attribute("POSITION").context("a mesh has no positions")?)?;
        ensure!(
            stored.iter().flatten().all(|n| n.is_finite()),
            "a position is not a number"
        );
        let corners: Vec<u32> = match primitive.indices {
            Some(indices) => gltf.wholes::<1>(indices)?.concat(),
            None => (0..u32::try_from(stored.len())?).collect(),
        };
        ensure!(
            corners.iter().all(|&i| (i as usize) < stored.len()),
            "a triangle uses a vertex that does not exist"
        );
        let triangles = primitive.triangles(&corners)?;
        let Some(bones) = bones else {
            return Ok(Self {
                points: stored.iter().map(|&p| moved(&at, p)).collect(),
                stored,
                triangles,
                unweighted: 0,
            });
        };
        let (Some(joints), Some(weights)) = (attribute("JOINTS_0"), attribute("WEIGHTS_0")) else {
            bail!("a mesh has a skeleton but no weights");
        };
        let (joints, weights) = (gltf.wholes::<4>(joints)?, gltf.reals::<4>(weights)?);
        ensure!(
            joints.len() == stored.len() && weights.len() == stored.len(),
            "some vertices have no weights"
        );
        let mut unweighted = 0;
        let mut points = Vec::with_capacity(stored.len());
        // A loop, not a map: it counts, and a wrong bone number stops it.
        for ((&point, joints), weights) in stored.iter().zip(joints).zip(weights) {
            let mut sum = [0.0; 3];
            let mut total = 0.0;
            for (joint, weight) in joints.into_iter().zip(weights).filter(|(_, w)| *w > 0.0) {
                let bone = bones
                    .get(joint as usize)
                    .context("a vertex follows a bone that does not exist")?;
                let place = moved(bone, point);
                sum = [0, 1, 2].map(|i| sum[i] + place[i] * weight);
                total += weight;
            }
            if total > 0.0 {
                points.push(sum.map(|n| n / total));
            } else {
                unweighted += 1;
                points.push(moved(&at, point));
            }
        }
        Ok(Self {
            stored,
            points,
            triangles,
            unweighted,
        })
    }
}

impl Shape {
    /// `None` without a normal map that can be read, or without what it needs.
    fn relief(&self, gltf: &Gltf, primitive: &Primitive) -> Result<Option<Relief>> {
        let attribute = |name| primitive.attributes.get(name).copied();
        let (Some(normals), Some(uv)) = (attribute("NORMAL"), attribute("TEXCOORD_0")) else {
            return Ok(None);
        };
        let Some(map) = gltf.normal_map(primitive)? else {
            return Ok(None);
        };
        let Some(map) = Map::read(&map)? else {
            return Ok(None);
        };
        let (normals, uv) = (gltf.reals(normals)?, gltf.reals(uv)?);
        ensure!(
            normals.len() == self.stored.len() && uv.len() == self.stored.len(),
            "some vertices have no normal or no place on the texture"
        );
        let mesh = Relieved {
            points: &self.stored,
            normals: &normals,
            uv: &uv,
            triangles: &self.triangles,
        };
        Ok(relief(&mesh, &map))
    }
}

/// All triangles of a file, with vertices split for the texture joined again.
#[derive(Default)]
struct Surface {
    points: Vec<Point>,
    triangles: Vec<[usize; 3]>,
    /// How many triangles use each edge.
    edges: HashMap<[usize; 2], usize>,
    /// For each vertex, one vertex that stands for its piece.
    piece: Vec<usize>,
}

impl Surface {
    /// `welded` joins the primitives of one mesh; two meshes that only touch stay apart.
    fn add(&mut self, shape: &Shape, welded: &mut HashMap<[u32; 3], usize>) {
        let ids: Vec<usize> = shape
            .stored
            .iter()
            .zip(&shape.points)
            .map(|(stored, &point)| {
                // + 0.0 makes -0 and 0 the same.
                *welded
                    .entry(stored.map(|n| (n + 0.0).to_bits()))
                    .or_insert_with(|| {
                        self.points.push(point);
                        self.points.len() - 1
                    })
            })
            .collect();
        self.triangles.extend(
            shape
                .triangles
                .iter()
                .map(|corners| corners.map(|i| ids[i as usize])),
        );
    }

    /// Finds edges and pieces, once all triangles are in.
    fn join(&mut self) {
        let mut groups = Groups::new(self.points.len());
        for &[a, b, c] in &self.triangles {
            groups.join(a, b);
            groups.join(b, c);
            // A flat triangle has no edges of its own; it is reported by itself.
            if a != b && b != c && c != a {
                for edge in [[a, b], [b, c], [c, a]] {
                    *self.edges.entry(sorted(edge)).or_default() += 1;
                }
            }
        }
        self.piece = (0..self.points.len()).map(|i| groups.find(i)).collect();
    }

    fn bounds(&self) -> (Point, Point) {
        self.triangles.iter().flatten().fold(
            ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]),
            |(low, high), &i| {
                let p = self.points[i];
                (
                    [0, 1, 2].map(|k| low[k].min(p[k])),
                    [0, 1, 2].map(|k| high[k].max(p[k])),
                )
            },
        )
    }

    fn pieces(&self) -> usize {
        self.triangles
            .iter()
            .map(|t| self.piece[t[0]])
            .collect::<HashSet<_>>()
            .len()
    }

    fn flat(&self) -> usize {
        self.triangles
            .iter()
            .filter(|[a, b, c]| a == b || b == c || c == a)
            .count()
    }

    fn tangled(&self) -> Vec<Point> {
        self.edges
            .iter()
            .filter(|(_, uses)| **uses > 2)
            .map(|(edge, _)| self.points[edge[0]])
            .collect()
    }

    /// One place for each gap with a rim no longer than `rim`, in pieces that are not sheets.
    fn small_holes(&self, rim: f32) -> Vec<Point> {
        let mut edges_of: HashMap<usize, [usize; 2]> = HashMap::new();
        for (edge, uses) in &self.edges {
            let [all, open] = edges_of.entry(self.piece[edge[0]]).or_default();
            *all += 1;
            *open += usize::from(*uses == 1);
        }
        let open: Vec<_> = self
            .edges
            .iter()
            .filter(|(edge, uses)| {
                let [all, open] = edges_of[&self.piece[edge[0]]];
                **uses == 1 && (open as f32) < all as f32 * SHEET
            })
            .map(|(edge, _)| *edge)
            .collect();
        let mut groups = Groups::new(self.points.len());
        for &[a, b] in &open {
            groups.join(a, b);
        }
        let mut length: HashMap<usize, f32> = HashMap::new();
        for &[a, b] in &open {
            *length.entry(groups.find(a)).or_default() += distance(self.points[a], self.points[b]);
        }
        length
            .into_iter()
            .filter(|(_, length)| *length <= rim)
            .map(|(vertex, _)| self.points[vertex])
            .collect()
    }
}

/// Which things are joined, directly or through others.
struct Groups(Vec<usize>);

impl Groups {
    fn new(count: usize) -> Self {
        Self((0..count).collect())
    }

    fn find(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        self.0[a.max(b)] = a.min(b);
    }
}

/// Checked before any of it is read: many nodes can show one mesh, and each is held apart.
fn ensure_not_huge(gltf: &Gltf, placed: &[(usize, Matrix)]) -> Result<()> {
    let mut numbers = 0_usize;
    // A loop, not a sum: each number in the file may lead nowhere.
    for &(node, _) in placed {
        let node = gltf.node(node)?;
        let Some(mesh) = node.mesh else { continue };
        let mut read = Vec::new();
        if let Some(skin) = node.skin {
            let skin = gltf.skin(skin)?;
            numbers = numbers.saturating_add(skin.joints.len());
            read.extend(skin.inverse_bind_matrices);
        }
        for primitive in &gltf.mesh(mesh)?.primitives {
            read.extend(
                READ.iter()
                    .filter_map(|name| primitive.attributes.get(*name)),
            );
            read.extend(primitive.indices);
        }
        for accessor in read {
            numbers = numbers.saturating_add(gltf.count(accessor)?);
        }
    }
    ensure!(
        numbers <= MAX_NUMBERS,
        "the model is too large to check: {numbers} numbers, at most {MAX_NUMBERS}"
    );
    Ok(())
}

/// For each joint, what brings a vertex from the stored pose to the rest pose.
fn rest_pose(gltf: &Gltf, skin: &Skin, world: &HashMap<usize, Matrix>) -> Result<Vec<Matrix>> {
    let bind = match skin.inverse_bind_matrices {
        Some(accessor) => gltf
            .reals::<16>(accessor)?
            .iter()
            .map(|m| [0, 4, 8, 12].map(|c| [m[c], m[c + 1], m[c + 2], m[c + 3]]))
            .collect(),
        None => vec![IDENTITY; skin.joints.len()],
    };
    ensure!(bind.len() >= skin.joints.len(), "a bone has no bind matrix");
    Ok(skin
        .joints
        .iter()
        .zip(&bind)
        .map(|(joint, bind)| times(world.get(joint).unwrap_or(&IDENTITY), bind))
        .collect())
}

fn moved(by: &Matrix, p: Point) -> Point {
    [0, 1, 2].map(|row| by[0][row] * p[0] + by[1][row] * p[1] + by[2][row] * p[2] + by[3][row])
}

fn origin(at: &Matrix) -> Point {
    [at[3][0], at[3][1], at[3][2]]
}

fn distance(a: Point, b: Point) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

fn longest(low: Point, high: Point) -> f32 {
    (0..3).map(|i| high[i] - low[i]).fold(0.0, f32::max)
}

fn sorted([a, b]: [usize; 2]) -> [usize; 2] {
    [a.min(b), a.max(b)]
}

/// The first few places, highest first, so the same file always gives the same text.
fn places(points: &[Point]) -> String {
    let mut points = points.to_vec();
    points.sort_by(|a, b| {
        b[1].total_cmp(&a[1])
            .then(a[0].total_cmp(&b[0]))
            .then(a[2].total_cmp(&b[2]))
    });
    let shown: Vec<_> = points
        .iter()
        .map(|[x, y, z]| format!("({x:.2}, {y:.2}, {z:.2})"))
        .collect();
    some(&shown.iter().map(String::as_str).collect::<Vec<_>>())
}

fn some(names: &[&str]) -> String {
    let shown = names[..names.len().min(EXAMPLES)].join(", ");
    if names.len() > EXAMPLES {
        format!("{shown}, ...")
    } else {
        shown
    }
}
