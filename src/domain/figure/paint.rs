//! Turns the shapes of one frame into a picture: line, light, shadow, wear, fire.

use super::{
    Spot,
    outline::{Around, Edge, Outline, STEPS, bounds, distance, mix, nearest},
    pose::{Chain, Place, Pose},
    recipe::{Bone, Material, Recipe, Shape, Side, Stuff, View},
    style::{Colours, Finish, Ink, Look, Texture, mirrored},
};
use crate::domain::{
    effect::colour,
    random::{Dice, mix as hash, share},
};

type Tint = [f32; 3];

/// Drawn this much larger, and made smaller at the end: clean edges.
const FINE: usize = 2;
/// Pixels are painted in squares of this side.
const SQUARE: usize = 8;
const NIGHT: Tint = [0.05, 0.045, 0.10];
const SUN: Tint = [1.0, 0.95, 0.86];
const SKY: Tint = [0.42, 0.47, 0.66];

/// Where a shape is, and the way back to the drawing of the recipe, so that scratches stay on the thing.
pub enum Way<'a> {
    Stiff(Place),
    /// Mirrored at half of this.
    Mirror(Place, f32),
    Soft {
        chain: &'a Chain,
        ends: [Spot; 2],
    },
}

impl Way<'_> {
    pub fn apply(&self, at: Spot) -> Spot {
        match self {
            Self::Stiff(place) => place.apply(at),
            Self::Mirror(place, wide) => place.apply([wide - at[0], at[1]]),
            Self::Soft { chain, ends } => {
                let [along, aside] = Self::own(*ends, at);
                let last = chain.len() - 1;
                let place = along * last as f32;
                let n = (place.max(0.0) as usize).min(last - 1);
                let way = |n: usize| {
                    let (a, b) = (chain[n.saturating_sub(1)], chain[(n + 1).min(last)]);
                    let long = distance(a, b).max(1e-6);
                    [0, 1].map(|k| (b[k] - a[k]) / long)
                };
                let on = mix(chain[n], chain[n + 1], place - n as f32);
                let ahead = mix(way(n), way(n + 1), (place - n as f32).clamp(0.0, 1.0));
                [on[0] - ahead[1] * aside, on[1] + ahead[0] * aside]
            }
        }
    }

    fn back(&self, at: Spot) -> Spot {
        match self {
            Self::Stiff(place) => place.back(at),
            Self::Mirror(place, wide) => {
                let [x, y] = place.back(at);
                [wide - x, y]
            }
            Self::Soft { chain, ends } => {
                let last = chain.len() - 1;
                let (mut best, mut own) = (f32::MAX, [0.0; 2]);
                for (n, two) in chain.windows(2).enumerate() {
                    let (on, part) = nearest(at, two[0], two[1]);
                    let far = distance(on, at);
                    if far < best {
                        let way = [two[1][0] - two[0][0], two[1][1] - two[0][1]];
                        let side = way[0] * (at[1] - on[1]) - way[1] * (at[0] - on[0]);
                        best = far;
                        own = [(n as f32 + part) / last as f32, far.copysign(side)];
                    }
                }
                let [from, to] = *ends;
                let long = distance(from, to);
                let way = [0, 1].map(|n| (to[n] - from[n]) / long);
                [
                    from[0] + way[0] * own[0] * long - way[1] * own[1],
                    from[1] + way[1] * own[0] * long + way[0] * own[1],
                ]
            }
        }
    }

    /// How far along the cloth as a share, and how far beside its middle.
    fn own([from, to]: [Spot; 2], at: Spot) -> Spot {
        let long = distance(from, to);
        let way = [0, 1].map(|n| (to[n] - from[n]) / long);
        let by = [at[0] - from[0], at[1] - from[1]];
        [
            (by[0] * way[0] + by[1] * way[1]) / long,
            way[0] * by[1] - way[1] * by[0],
        ]
    }
}

struct Piece<'a> {
    /// The number of its part in the recipe.
    part: usize,
    shape: &'a Shape,
    way: Way<'a>,
    outline: Outline,
    far: bool,
    /// Belongs to the weapon.
    held: bool,
    /// Behind the whole body.
    behind: bool,
    /// The arm or leg of the other side, also in a front view.
    other: bool,
    /// The weapon and the arm that holds it, when there is fire on them.
    burns: bool,
    /// The near arm, when its recipe draws no lines on it: from the joint above to the one below. Black on a black body it would be gone.
    arm: Option<[Spot; 2]>,
    shoulder: bool,
    order: i32,
    seed: u64,
    radius: f32,
    grain: Spot,
}

/// A blade that was here a moment ago.
#[derive(Debug, Clone, Copy)]
pub struct Mark {
    /// The middle of the blade, and its tip.
    pub blade: [Spot; 2],
    /// Counted from the start of the move, so that its strands stay where they are.
    pub number: usize,
    /// 1 where it is now, 0 where the air has closed again.
    pub fresh: f32,
}

/// One corner of a piece of a trail, in fine pixels.
#[derive(Clone, Copy)]
struct Corner {
    at: Spot,
    fresh: f32,
    /// From the middle of the blade, 0, to its tip, 1.
    out: f32,
    along: f32,
}

/// All shapes of one frame, from the back to the front.
pub struct Scene<'a> {
    pieces: Vec<Piece<'a>>,
    /// Behind the figure: the way its blade went.
    pub trail: Vec<Mark>,
}

/// Where a frame lies.
pub struct Stage {
    /// Its low corner, in pixels.
    pub from: Spot,
    pub scale: f32,
    /// The side of a large pixel.
    pub cell: usize,
    /// Cloth does not go below this, in the unit of the recipe.
    pub ground: f32,
}

/// The far arm and leg are behind the body, the near ones in front of it.
fn order(bone: Bone, far: bool) -> i32 {
    let near = match bone {
        Bone::Foot => 20,
        Bone::Shin => 21,
        Bone::Thigh => 22,
        Bone::Pelvis => 0,
        Bone::Chest => 40,
        Bone::Head => 50,
        Bone::Weapon => 60,
        Bone::Forearm => 70,
        Bone::Hand => 71,
        Bone::UpperArm => 72,
    };
    if far { near - 200 } else { near }
}

/// The joints of a part of the arm; none when the recipe draws lines on it already.
fn arm_ends(recipe: &Recipe, part: &super::recipe::Part) -> Option<[Spot; 2]> {
    let own = recipe.limbs(Side::Near);
    let lined = part
        .shapes
        .iter()
        .any(|shape| shape.patch && !shape.veins.is_empty());
    match part.on {
        _ if lined || part.cloth.is_some() => None,
        Bone::UpperArm => Some([own.shoulder, own.elbow]),
        Bone::Forearm => Some([own.elbow, own.wrist]),
        Bone::Hand => Some([own.wrist; 2]),
        _ => None,
    }
}

impl<'a> Scene<'a> {
    pub fn new(recipe: &'a Recipe, pose: &'a Pose) -> Self {
        let mut pieces = Vec::new();
        let burning = |name: &str| {
            let made = &recipe.materials[name];
            made.kind == Stuff::Glow || made.cracks.is_some()
        };
        let fire = recipe
            .parts
            .iter()
            .filter(|part| part.on != Bone::Head)
            .flat_map(|part| &part.shapes)
            .any(|shape| burning(&shape.of));
        for (number, part) in recipe.parts.iter().enumerate() {
            for side in [Side::Far, Side::Near] {
                if !part.is_on(side) {
                    continue;
                }
                let front = recipe.view == View::Front;
                let far = side == Side::Far && !front;
                let place = if part.behind {
                    -1000
                } else if front {
                    0
                } else {
                    part.above
                        .map_or(order(part.on, far), |bone| order(bone, far))
                };
                for (count, shape) in part.shapes.iter().enumerate() {
                    let way = match (part.cloth, pose.cloth(number)) {
                        (Some(ends), Some(chain)) => Way::Soft { chain, ends },
                        _ => match mirrored(recipe, part, side) {
                            Some(wide) => Way::Mirror(pose.place(number, part, side), wide),
                            None => Way::Stiff(pose.place(number, part, side)),
                        },
                    };
                    let rest = Outline::of(&shape.points);
                    pieces.push(Piece {
                        part: number,
                        outline: Outline {
                            line: rest.line.iter().map(|at| way.apply(*at)).collect(),
                        },
                        radius: rest.radius(),
                        grain: rest.grain(),
                        shape,
                        way,
                        far,
                        held: part.on == Bone::Weapon,
                        behind: part.behind,
                        other: side == Side::Far
                            && part.on.is_limb()
                            && (!front || recipe.far_joints.is_some()),
                        burns: fire
                            && (part.on == Bone::Weapon
                                || side == Side::Near
                                    && matches!(
                                        part.on,
                                        Bone::UpperArm | Bone::Forearm | Bone::Hand
                                    )),
                        arm: arm_ends(recipe, part)
                            .filter(|_| side == Side::Near && !front)
                            .map(|ends| {
                                let place = pose.place(number, part, side);
                                ends.map(|at| place.apply(at))
                            }),
                        shoulder: part.on == Bone::UpperArm,
                        // A part above a bone comes after it.
                        order: place * 2 + i32::from(part.above.is_some()),
                        seed: hash((number * 64 + count) as u64),
                    });
                }
            }
        }
        // Stable: what comes later in the recipe is in front.
        pieces.sort_by_key(|piece| piece.order);
        Self {
            pieces,
            trail: Vec::new(),
        }
    }

    /// Low and high corner of every shape.
    pub fn corners(&self) -> impl Iterator<Item = Spot> {
        // Drops fly past the tip.
        let trail = self.trail.iter().flat_map(|mark| {
            let [middle, tip] = mark.blade;
            [middle, mix(middle, tip, 1.22)]
        });
        self.pieces
            .iter()
            .flat_map(|piece| piece.outline.bounds())
            .chain(trail)
    }

    /// Parts drawn for this figure that lie wholly behind others: nobody sees them.
    pub fn hidden(&self, recipe: &Recipe) -> Vec<String> {
        // Who draws the whole figure draws under-layers, that show when it moves.
        if !recipe.parts.iter().any(|part| part.ready) {
            return Vec::new();
        }
        let seen: Vec<usize> = self
            .pieces
            .iter()
            .enumerate()
            .filter(|(n, piece)| {
                piece.shape.cut
                    || piece.outline.line.iter().any(|at| {
                        !self.pieces[n + 1..].iter().any(|over| {
                            over.part != piece.part
                                && !over.shape.cut
                                && !over.shape.patch
                                && over.outline.holds(*at)
                        })
                    })
            })
            .map(|(_, piece)| piece.part)
            .collect();
        recipe
            .parts
            .iter()
            .enumerate()
            .filter(|(n, part)| !part.ready && !seen.contains(n))
            .map(|(_, part)| part.name.clone())
            .collect()
    }

    /// Its highest and its lowest place, without what waves or is held.
    pub fn span(&self) -> Spot {
        let body = self
            .pieces
            .iter()
            .filter(|piece| !matches!(piece.way, Way::Soft { .. }) && !piece.held)
            .flat_map(|piece| piece.outline.bounds());
        let [low, high] = bounds(body);
        [low[1], high[1]]
    }

    /// 4 bytes for each pixel.
    pub fn paint(
        &self,
        recipe: &Recipe,
        look: &Look,
        stage: &Stage,
        [width, height]: [usize; 2],
    ) -> Vec<u8> {
        let &Stage {
            from,
            scale,
            cell,
            ground,
        } = stage;
        let far = recipe.light[0].hypot(recipe.light[1]);
        let pixel = |at: Spot| [0, 1].map(|n| at[n] * scale - from[n]);
        let hearth = self
            .pieces
            .iter()
            .filter(|_| look.colours == Colours::Black)
            .flat_map(|piece| {
                let glows = recipe.materials[&piece.shape.of].kind == Stuff::Glow;
                let edge = piece.outline.line.iter().copied().filter(move |_| glows);
                let veins = piece.shape.veins.iter().flatten();
                edge.chain(veins.map(|at| piece.way.apply(*at)))
            })
            .map(pixel)
            .collect();
        // What is held burns, not the eyes.
        let ember = recipe
            .parts
            .iter()
            .filter(|part| part.on != Bone::Head)
            .flat_map(|part| &part.shapes)
            .find_map(|shape| {
                let made = &recipe.materials[&shape.of];
                match made.kind {
                    Stuff::Glow => Some(tint(&made.colour)),
                    _ => made.cracks.as_deref().map(tint),
                }
            })
            .unwrap_or(SUN);
        let mut canvas = Canvas {
            ember,
            lined: recipe.line > 0.0,
            hearth,
            ground: ground * scale - from[1],
            width: width * FINE,
            height: height * FINE,
            look: *look,
            cell,
            from,
            scale,
            unit: self.unit(scale),
            light: recipe.light.map(|n| n / far),
            colour: vec![[0.0; 4]; width * height * FINE * FINE],
            fire: vec![[0.0; 3]; width * height * FINE * FINE],
            arm: vec![false; width * height * FINE * FINE],
        };
        canvas.trail(recipe, &self.trail);
        for piece in &self.pieces {
            canvas.piece(recipe, piece);
        }
        canvas.shine();
        canvas.finish(&palette(recipe, look))
    }

    /// One pixel of a figure 400 high.
    fn unit(&self, scale: f32) -> f32 {
        let [top, ground] = self.span();
        (ground - top) * scale / 400.0
    }
}

struct Canvas {
    /// The recipe leaves lines to us; without a line it draws each one itself, as veins.
    lined: bool,
    /// Places where something burns, for the light on edges near them.
    hearth: Vec<Spot>,
    ember: Tint,
    /// Cloth lies on it, in pixels from the top.
    ground: f32,
    look: Look,
    /// The side of a large pixel.
    cell: usize,
    width: usize,
    height: usize,
    from: Spot,
    scale: f32,
    unit: f32,
    light: Spot,
    /// Multiplied by how much is covered.
    colour: Vec<[f32; 4]>,
    /// Light that things give by themselves.
    fire: Vec<Tint>,
    /// Covered by the near arm: no line where its own parts meet.
    arm: Vec<bool>,
}

/// The colours of a material from its deepest shadow to its shine.
struct Ramp {
    stops: [Tint; 5],
    shine: Tint,
}

/// The surface at one pixel, before light falls on it.
struct Surface {
    /// Towards the viewer is what is left of 1.
    slope: Spot,
    /// Added to the light: stains, folds, strokes.
    tone: f32,
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn blend(a: Tint, b: Tint, share: f32) -> Tint {
    [0, 1, 2].map(|n| a[n] + (b[n] - a[n]) * share)
}

fn times(a: Tint, by: f32) -> Tint {
    a.map(|n| n * by)
}

fn dot(a: Spot, b: Spot) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

fn tint(text: &str) -> Tint {
    // The recipe has been checked.
    colour(text)
        .unwrap_or_default()
        .map(|n| f32::from(n) / 255.0)
}

/// Soft noise from 0 to 1, one hill for each whole number.
fn noise(seed: u64, at: Spot) -> f32 {
    let cell = at.map(f32::floor);
    let [x, y] = [at[0] - cell[0], at[1] - cell[1]].map(|t| t * t * (3.0 - 2.0 * t));
    let corner = |dx: i64, dy: i64| dice(seed, cell[0] as i64 + dx, cell[1] as i64 + dy);
    let top = corner(0, 0) + (corner(1, 0) - corner(0, 0)) * x;
    let low = corner(0, 1) + (corner(1, 1) - corner(0, 1)) * x;
    top + (low - top) * y
}

fn dice(seed: u64, x: i64, y: i64) -> f32 {
    share(hash(
        seed ^ hash((x as u64).wrapping_mul(0x9e37_79b9).wrapping_add(y as u64)),
    ))
}

/// Stones side by side: how far the next one is, and the number of this one.
fn stones(seed: u64, at: Spot) -> (f32, u64) {
    let cell = at.map(|n| n.floor() as i64);
    let (mut first, mut second, mut own) = (f32::MAX, f32::MAX, 0);
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (x, y) = (cell[0] + dx, cell[1] + dy);
            let middle = [
                x as f32 + 0.12 + 0.76 * dice(seed, x, y),
                y as f32 + 0.12 + 0.76 * dice(seed ^ 0x55, x, y),
            ];
            let far = distance(at, middle);
            if far < first {
                (second, first) = (first, far);
                own = hash((x as u64) << 20 ^ y as u64);
            } else if far < second {
                second = far;
            }
        }
    }
    ((second - first) / 2.0, own)
}

impl Ramp {
    fn of(look: &Look, kind: Stuff, base: Tint, far: bool) -> Self {
        let base = saturate(base, look.saturation);
        // Shadows turn to blue and light to yellow: grey steps look like plastic.
        let (deep, dark, light, high) = match kind {
            Stuff::Metal => (0.26, 0.56, 1.5, 2.15),
            Stuff::Stone => (0.30, 0.60, 1.35, 1.75),
            Stuff::Cloth | Stuff::Hair => (0.34, 0.64, 1.26, 1.55),
            Stuff::Leather | Stuff::Glow => (0.32, 0.62, 1.32, 1.7),
            Stuff::Skin => (0.50, 0.78, 1.10, 1.2),
        };
        let warm = |by: f32, white: f32| blend(times(base, by), SUN, white).map(|n| n.min(1.0));
        let mut ramp = Self {
            stops: [
                blend(times(base, deep), NIGHT, 0.45),
                blend(times(base, dark), NIGHT, 0.20),
                base,
                warm(light, 0.03),
                warm(high, 0.12),
            ],
            shine: warm(high * 1.2, 0.55),
        };
        match look.colours {
            Colours::Own => {}
            Colours::BlackWhite => ramp.black_white(kind),
            Colours::Wash => ramp.wash(kind, base),
            Colours::Black => ramp.black(),
        }
        if far && look.colours == Colours::Own {
            let away = |tone: Tint| {
                blend(
                    tone,
                    blend(times(tone, 0.72), [0.09, 0.09, 0.14], 0.20),
                    look.away,
                )
            };
            ramp.stops = ramp.stops.map(away);
            ramp.shine = away(ramp.shine);
        }
        ramp
    }

    /// Three tones that stay apart when the picture becomes black and white.
    fn black_white(&mut self, kind: Stuff) {
        let tones = match kind {
            Stuff::Glow => [1.0; 5],
            Stuff::Cloth | Stuff::Skin | Stuff::Hair => [0.0, 0.0, 0.5, 0.5, 1.0],
            _ => [0.0, 0.0, 0.0, 0.0, 0.5],
        };
        self.stops = tones.map(|tone| [tone; 3]);
        self.shine = [1.0; 3];
    }

    /// Ink with more and more water; cloth keeps its colour, and all ends in the white of the paper.
    fn wash(&mut self, kind: Stuff, base: Tint) {
        const PAPER: Tint = [0.97, 0.96, 0.93];
        if matches!(kind, Stuff::Glow) {
            return;
        }
        let ink = match kind {
            Stuff::Cloth | Stuff::Skin | Stuff::Hair => blend(base, [0.95, 0.35, 0.2], 0.35),
            _ => [0.10, 0.10, 0.12],
        };
        let water = match kind {
            Stuff::Cloth | Stuff::Skin | Stuff::Hair => [0.0, 0.10, 0.26, 0.48, 0.80],
            _ => [0.0, 0.26, 0.58, 0.88, 1.0],
        };
        self.stops = water.map(|share| blend(ink, PAPER, share));
        self.stops[0] = blend(ink, [0.04; 3], 0.6);
        self.shine = PAPER;
    }

    fn black(&mut self) {
        self.stops = [0.012, 0.016, 0.022, 0.030, 0.30].map(|tone| [tone, tone, tone * 1.15]);
        self.shine = [0.85, 0.62, 0.42];
    }

    fn at(&self, look: &Look, tone: f32, soft: f32) -> Tint {
        let tone = tone + look.light;
        let mut steps = self.stops[look.first];
        for (border, stop) in look.steps {
            steps = blend(
                steps,
                self.stops[*stop],
                smooth(border - soft, border + soft, tone),
            );
        }
        if look.even <= 0.0 {
            return steps;
        }
        let mut even = self.stops[0];
        for (n, border) in [-0.50, -0.10, 0.36, 0.78].iter().enumerate() {
            even = blend(
                even,
                self.stops[n + 1],
                ((tone - border) / 0.44 + 0.5).clamp(0.0, 1.0),
            );
        }
        blend(steps, even, look.even)
    }
}

fn saturate(tone: Tint, by: f32) -> Tint {
    let grey = tone[0] * 0.3 + tone[1] * 0.59 + tone[2] * 0.11;
    tone.map(|n| (grey + (n - grey) * by).clamp(0.0, 1.0))
}

fn grey(tone: Tint) -> f32 {
    tone[0] * 0.3 + tone[1] * 0.59 + tone[2] * 0.11
}

/// The colours a picture with few colours may use. It comes from the recipe, so every frame has the same.
fn palette(recipe: &Recipe, look: &Look) -> Vec<Tint> {
    let Finish::Pixels { tones, .. } = look.finish else {
        return Vec::new();
    };
    let which: &[usize] = match tones {
        0..=2 => &[1, 3],
        3 | 4 => &[0, 1, 2, 4],
        _ => &[0, 1, 2, 3, 4],
    };
    let mut colours = vec![NIGHT.map(|n| n * 0.6)];
    for material in recipe.materials.values() {
        let base = tint(&material.colour);
        if material.kind == Stuff::Glow {
            colours.extend([times(base, 0.75), base, blend(base, [1.0, 0.95, 0.6], 0.6)]);
            continue;
        }
        let ramp = Ramp::of(look, material.kind, base, false);
        colours.extend(which.iter().map(|n| ramp.stops[*n]));
        if tones > 2 {
            colours.push(ramp.shine);
        }
        if let Some(fire) = material.cracks.as_deref().map(tint) {
            colours.extend([fire, blend(fire, [1.0, 0.93, 0.62], 0.6)]);
        }
    }
    colours
}

/// Everything about a piece that is the same for all its pixels, in pixels.
struct Tools<'a> {
    piece: &'a Piece<'a>,
    ramp: Ramp,
    outline: Outline,
    kind: Stuff,
    wear: f32,
    fire: Option<Tint>,
    radius: f32,
    ridge: Option<[Spot; 2]>,
    folds: Vec<Vec<Spot>>,
    lines: Vec<Vec<Spot>>,
    veins: Vec<Vec<Spot>>,
    /// Where at least three of their ends meet, or one ends on another.
    nodes: Vec<Spot>,
    studs: Vec<Spot>,
    trim: Option<(Ramp, Vec<Spot>, f32)>,
    scratches: Vec<[Spot; 2]>,
    /// The corners and their middle, for facets.
    corners: Vec<Spot>,
    middle: Spot,
    bounds: [Spot; 2],
}

impl Canvas {
    fn pixel(&self, at: Spot) -> Spot {
        [0, 1].map(|n| at[n] * self.scale - self.from[n])
    }

    fn tools<'a>(&self, recipe: &Recipe, piece: &'a Piece<'a>) -> Tools<'a> {
        let shape = piece.shape;
        let material = &recipe.materials[&shape.of];
        let show = |at: Spot| self.pixel(piece.way.apply(at));
        let show_two = |two: [Spot; 2]| two.map(show);
        let outline = Outline {
            line: piece
                .outline
                .line
                .iter()
                .map(|at| self.pixel(*at))
                .collect(),
        };
        let trim = shape.trim.as_ref().map(|trim| {
            let made = &recipe.materials[&trim.of];
            let [from, to] = trim.along.unwrap_or([0, shape.points.len()]);
            let count = outline.line.len();
            let along = (from * STEPS..=to * STEPS)
                .map(|n| outline.line[n % count])
                .collect();
            (
                Ramp::of(&self.look, made.kind, tint(&made.colour), piece.far),
                along,
                trim.width * self.scale,
            )
        });
        let radius = piece.radius * self.scale;
        // Scratches lie on the drawing of the recipe, so they move with the thing.
        let mut dice = Dice::new(piece.seed, 7);
        let [low, high] = Outline::of(&shape.points).bounds();
        let count = if material.kind == Stuff::Metal {
            (radius / self.unit * material.wear * self.look.detail * 0.5) as usize
        } else {
            0
        };
        let scratches = (0..count.min(9))
            .map(|_| {
                let at = [0, 1].map(|n| dice.between(low[n], high[n]));
                let turn = dice.between(-0.5, 0.5) + 0.9;
                let long = dice.between(3.0, 11.0) * self.unit / self.scale;
                [at, [at[0] + turn.cos() * long, at[1] - turn.sin() * long]].map(show)
            })
            .collect();
        let corners: Vec<Spot> = shape.points.iter().map(|dot| show(dot.at)).collect();
        let middle =
            [0, 1].map(|n| corners.iter().map(|at| at[n]).sum::<f32>() / corners.len() as f32);
        let cracks: Vec<Vec<Spot>> = shape
            .veins
            .iter()
            .map(|line| curve(line).into_iter().map(show).collect())
            .collect();
        Tools {
            nodes: nodes(&cracks, self.unit),
            bounds: outline.bounds(),
            corners,
            middle,
            ramp: Ramp::of(&self.look, material.kind, tint(&material.colour), piece.far),
            kind: material.kind,
            wear: material.wear * self.look.detail,
            fire: match material.kind {
                Stuff::Glow => Some(tint(&material.colour)),
                _ => material.cracks.as_deref().map(tint),
            },
            radius,
            ridge: shape.ridge.map(show_two),
            folds: shape
                .folds
                .iter()
                .map(|line| curve(line).into_iter().map(show).collect())
                .collect(),
            lines: shape
                .lines
                .iter()
                .map(|line| curve(line).into_iter().map(show).collect())
                .collect(),
            veins: cracks,
            studs: shape.studs.iter().copied().map(show).collect(),
            trim,
            scratches,
            outline,
            piece,
        }
    }

    /// Air that a blade has cut: strands of its fire or water, and drops that fly off.
    fn trail(&mut self, recipe: &Recipe, marks: &[Mark]) {
        if marks.is_empty() {
            return;
        }
        let shining = |made: &&Material| made.kind == Stuff::Glow;
        let base = recipe
            .materials
            .values()
            .find(shining)
            .map(|made| &made.colour)
            .or_else(|| {
                recipe
                    .materials
                    .values()
                    .find_map(|made| made.cracks.as_ref())
            })
            .map_or([0.82, 0.88, 0.94], |own| tint(own));
        let mut strong = vec![[0.0_f32; 2]; self.colour.len()];
        for two in marks.windows(2) {
            let [a, b, c, d]: [Corner; 4] = [
                (&two[0], 0, 0.0),
                (&two[0], 1, 1.0),
                (&two[1], 0, 0.0),
                (&two[1], 1, 1.0),
            ]
            .map(|(mark, end, out)| Corner {
                at: [0, 1].map(|n| (mark.blade[end][n] * self.scale - self.from[n]) * FINE as f32),
                fresh: mark.fresh,
                out,
                along: mark.number as f32,
            });
            for corners in [[a, b, c], [b, c, d]] {
                self.sweep(corners, &mut strong);
            }
        }
        self.drops(marks, &mut strong);
        // Where the figure is drawn in flat shapes, so is the air: an outline, one colour, a white heart.
        let flat = self.look.cel || self.look.colours == Colours::Black;
        for (place, [share, hot]) in strong.into_iter().enumerate() {
            if flat {
                let cover = smooth(0.16, 0.24, share);
                if cover > 0.0 {
                    let inner = smooth(0.40, 0.47, share);
                    let tone = blend(base, [1.0; 3], smooth(0.50, 0.55, hot));
                    let tone = blend([0.03, 0.04, 0.05], tone, inner);
                    self.colour[place] = [tone[0], tone[1], tone[2], 1.0].map(|n| n * cover);
                }
            } else if share > 0.0 {
                let tone = blend(times(base, 0.92), [1.0, 0.97, 0.90], hot * hot * 0.9);
                self.colour[place] = [tone[0], tone[1], tone[2], 1.0].map(|n| n * share);
                self.fire[place] = times(base, share * hot * 0.4);
            }
        }
    }

    fn sweep(&self, corners: [Corner; 3], strong: &mut [[f32; 2]]) {
        let [a, b, c] = corners.map(|corner| corner.at);
        let cross = |a: Spot, b: Spot, c: Spot| {
            (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        };
        let whole = cross(a, b, c);
        if whole.abs() < 1e-3 {
            return;
        }
        let [low, high] = bounds([a, b, c].into_iter());
        let span = |n: usize, most: usize| {
            (low[n].max(0.0) as usize).min(most)..((high[n].max(0.0) as usize) + 1).min(most)
        };
        for y in span(1, self.height) {
            for x in span(0, self.width) {
                let at = [x as f32 + 0.5, y as f32 + 0.5];
                let shares = [cross(at, b, c), cross(a, at, c), cross(a, b, at)].map(|n| n / whole);
                if shares.iter().any(|share| *share < -1e-4) {
                    continue;
                }
                let sum = |own: fn(&Corner) -> f32| {
                    (0..3).map(|n| shares[n] * own(&corners[n])).sum::<f32>()
                };
                let (fresh, out) = (sum(|own| own.fresh), sum(|own| own.out));
                let along = sum(|own| own.along);
                // Strands run along the way of the blade; the old end falls apart into them.
                let strand = 0.7 * noise(71, [along / 30.0, out * 11.0])
                    + 0.3 * noise(72, [along / 11.0, out * 30.0]);
                let torn = smooth(
                    0.0,
                    0.22,
                    strand - (1.0 - fresh) * 0.62 - (0.55 - out) * 0.5,
                );
                // The way of the tip is one clean line.
                let rim = smooth(0.90, 0.95, out) * smooth(0.05, 0.4, fresh);
                // It grows thin towards its end, and stays longest where the tip went.
                let inner = 1.0 - fresh.powf(0.7) * 0.95;
                let body = smooth(inner, inner + 0.3, out) * smooth(0.0, 0.3, fresh) * torn;
                let share = body.max(rim) * smooth(1.0, 0.985, out);
                let old = &mut strong[y * self.width + x];
                let hot = (fresh * (0.35 + 0.65 * strand)).max(rim * fresh.sqrt());
                *old = [old[0].max(share * 0.95), old[1].max(share * hot)];
            }
        }
    }

    /// Thrown off by the tip, each at its own moment; they fly on and become small.
    fn drops(&self, marks: &[Mark], strong: &mut [[f32; 2]]) {
        let unit = self.unit * FINE as f32;
        for two in marks.windows(2) {
            for one in 0..3_i64 {
                let own = |k: i64| dice(83 + k as u64, two[0].number as i64, one);
                if own(0) > 0.62 || !(0.02..0.8).contains(&two[0].fresh) {
                    continue;
                }
                let [old, new] = [two[0].blade[1], two[1].blade[1]]
                    .map(|at| [0, 1].map(|n| (at[n] * self.scale - self.from[n]) * FINE as f32));
                let step = distance(old, new).max(1e-3);
                let way = [0, 1].map(|n| (new[n] - old[n]) / step);
                let hilt =
                    [0, 1].map(|n| (two[0].blade[0][n] * self.scale - self.from[n]) * FINE as f32);
                let reach = distance(hilt, old).max(1e-3);
                let out = [0, 1].map(|n| (old[n] - hilt[n]) / reach);
                let age = 1.0 - two[0].fresh;
                let far = age * (14.0 + 46.0 * own(1)) * unit;
                let side = (own(2) * 1.3 - 0.35) * age * 34.0 * unit;
                let at = [0, 1].map(|n| {
                    old[n]
                        + way[n] * far
                        + out[n] * side
                        + if n == 1 { age * age * 12.0 * unit } else { 0.0 }
                });
                let wide = (1.6 + 4.4 * own(3) * own(3)) * (1.0 - age * 0.75) * unit;
                let long = wide * (1.0 + 2.2 * (1.0 - age));
                let size = long.ceil() as i64 + 1;
                for y in at[1] as i64 - size..=at[1] as i64 + size {
                    for x in at[0] as i64 - size..=at[0] as i64 + size {
                        if x < 0 || y < 0 || x >= self.width as i64 || y >= self.height as i64 {
                            continue;
                        }
                        let by = [x as f32 + 0.5 - at[0], y as f32 + 0.5 - at[1]];
                        let ahead = dot(by, way) / long;
                        let aside = (by[0] * way[1] - by[1] * way[0]) / wide;
                        let inside = (1.0 - ahead.hypot(aside)) * wide;
                        let share = (inside + 0.5).clamp(0.0, 1.0);
                        let place = &mut strong[y as usize * self.width + x as usize];
                        *place = [place[0].max(share), place[1].max(share * 0.75)];
                    }
                }
            }
        }
    }

    fn piece(&mut self, recipe: &Recipe, piece: &Piece) {
        let tools = self.tools(recipe, piece);
        let u = self.unit;
        let [low, high] = tools.outline.bounds();
        let around = 9.0 * u + recipe.line * self.look.line * u * (1.0 + self.look.swell);
        let span = |n: usize, most: usize| {
            let from = ((low[n] - around) * FINE as f32).max(0.0) as usize;
            let to = ((high[n] + around) * FINE as f32).max(0.0) as usize;
            from.min(most)..to.min(most)
        };
        let away = self.light.map(|n| n * 4.2 * u);
        let reach = SQUARE as f32 / FINE as f32 * 0.71;
        let round = self.round(&tools);
        for top in span(1, self.height).step_by(SQUARE) {
            for left in span(0, self.width).step_by(SQUARE) {
                let middle = [left, top].map(|n| (n + SQUARE / 2) as f32 / FINE as f32);
                let near = tools.outline.around(middle, reach);
                if near.depth < -around - reach {
                    continue;
                }
                let lit = tools
                    .outline
                    .around([middle[0] + away[0], middle[1] + away[1]], reach);
                let dark = tools
                    .outline
                    .around([middle[0] + round[0], middle[1] + round[1]], reach);
                let around = [&near, &lit, &dark];
                for y in top..(top + SQUARE).min(self.height) {
                    for x in left..(left + SQUARE).min(self.width) {
                        self.pixel_of(recipe, &tools, [x, y], around);
                    }
                }
            }
        }
    }

    fn pixel_of(
        &mut self,
        recipe: &Recipe,
        tools: &Tools,
        [x, y]: [usize; 2],
        [near, lit, dark]: [&Around; 3],
    ) {
        let u = self.unit;
        let glows = tools.kind == Stuff::Glow;
        let away = self.light.map(|n| n * 4.2 * u);
        let at = [x, y].map(|n| (n as f32 + 0.5) / FINE as f32);
        if at[1] > self.ground && matches!(tools.piece.way, Way::Soft { .. }) {
            return;
        }
        let edge = near.edge(at);
        let place = y * self.width + x;
        let under = self.colour[place][3];
        let shape = tools.piece.shape;
        if self.look.colours == Colours::Black {
            self.silhouette(tools, at, edge, place);
            return;
        }
        if shape.patch || shape.cut {
            let cover = (edge.depth * FINE as f32 + 0.5).clamp(0.0, 1.0);
            if shape.cut {
                self.colour[place] = self.colour[place].map(|n| n * (1.0 - cover));
                self.fire[place] = times(self.fire[place], 1.0 - cover);
            } else if cover > 0.0 {
                let tone = tools.ramp.stops[2];
                for n in 0..3 {
                    self.colour[place][n] += (tone[n] * under - self.colour[place][n]) * cover;
                }
            }
            return;
        }
        if !glows && under > 0.02 && edge.depth < u {
            // The shape is between the light and what lies under it.
            let shade = lit.edge([at[0] + away[0], at[1] + away[1]]).depth;
            let (soft, close) = if self.look.cel {
                (0.3 * u, 0.0)
            } else {
                (3.0 * u, smooth(-5.0 * u, 0.0, edge.depth) * 0.22)
            };
            let shade =
                (smooth(-1.2 * soft, 0.8 * soft, shade) * 0.62 * self.look.shadow).min(0.92);
            // Fire is not darker in a shadow.
            let burns = self.fire[place].iter().copied().fold(0.0, f32::max);
            let shade = shade * (1.0 - smooth(0.15, 0.5, burns));
            let keep = (1.0 - shade) * (1.0 - close * self.look.shadow);
            for n in 0..3 {
                self.colour[place][n] *= keep;
                self.fire[place][n] *= 1.0 - shade;
            }
        }
        // Thin inside the figure, wide around it.
        let line =
            recipe.line * self.look.line * u * if under > 0.5 { self.look.inner } else { 1.0 };
        let line = if self.look.swell > 0.0 {
            // A pen that is pressed: wide on the side of the shadow, thin where the light falls.
            let press = 0.5 - 0.5 * dot(edge.out, self.light);
            let hand = noise(tools.piece.seed ^ 21, at.map(|n| n / (16.0 * u)));
            line * (1.0 - self.look.swell
                + self.look.swell * (0.25 + 1.1 * press) * (0.4 + 1.2 * hand))
        } else {
            line
        };
        let line = if self.look.cel && glows {
            line * 0.35
        } else {
            line
        };
        // A line drawn outside makes every spike blunt: by hand it lies mostly on the shape itself.
        let inward = if self.look.cel && !glows {
            line * 0.6
        } else {
            0.0
        };
        let line = line - inward;
        let whole = ((edge.depth + line) * FINE as f32 + 0.5).clamp(0.0, 1.0);
        if whole <= 0.0 {
            return;
        }
        let cover = ((edge.depth - inward) * FINE as f32 + 0.5).clamp(0.0, 1.0);
        let ink = if self.look.ink == Ink::Black {
            [0.02, 0.02, 0.03]
        } else if self.look.ink == Ink::White {
            [1.0; 3]
        } else if self.look.line == 0.0 {
            tools.ramp.stops[1]
        } else if glows {
            times(tools.ramp.stops[2], 0.45)
        } else {
            blend(times(tools.ramp.stops[0], 0.42), NIGHT, 0.35)
        };
        let (tone, fire) = if cover > 0.0 {
            self.surface(tools, at, edge, dark)
        } else {
            (ink, [0.0; 3])
        };
        let tone = blend(ink, tone, cover);
        let old = self.colour[place];
        self.colour[place] = [0, 1, 2, 3].map(|n| {
            let new = if n < 3 { tone[n] } else { 1.0 };
            new * whole + old[n] * (1.0 - whole)
        });
        self.fire[place] = blend(self.fire[place], times(fire, cover), whole);
    }

    /// Black, and only what must be told apart: things behind are paler, fire lights the edges of what holds it.
    fn silhouette(&mut self, tools: &Tools, at: Spot, edge: Edge, place: usize) {
        const BEHIND: Tint = [0.078, 0.090, 0.106];
        const FAR: Tint = [0.030, 0.038, 0.047];
        const BLACK: Tint = [0.004, 0.005, 0.007];
        const STROKE: Tint = [0.105, 0.114, 0.132];
        // An edge far from the fire, and one beside it.
        const COPPER: [Tint; 2] = [[0.31, 0.185, 0.13], [0.80, 0.43, 0.23]];
        const SHEEN: Tint = [0.38, 0.45, 0.51];
        const PLANE: Tint = [0.092, 0.106, 0.124];
        const CREASE: Tint = [0.33, 0.36, 0.40];
        let u = self.unit;
        let piece = tools.piece;
        // Neighbours grow together: no mist shines through the joints of the armour.
        let bare = tools.kind == Stuff::Glow && !self.lined;
        let grown = if piece.behind || piece.shape.cut || bare {
            0.0
        } else {
            0.9 * u
        };
        if piece.shape.patch {
            // Of a patch only what is drawn on it, or a dry stroke of grey for cloth.
            let cover = (edge.depth * FINE as f32 + 0.5).clamp(0.0, 1.0);
            let (tone, share, fire) = if !tools.veins.is_empty() {
                self.lit_cracks(tools, at, cover)
            } else if tools.kind == Stuff::Cloth {
                let own = [
                    dot(at, piece.grain) / (16.0 * u),
                    (at[0] * piece.grain[1] - at[1] * piece.grain[0]) / (0.9 * u),
                ];
                let dry = smooth(
                    0.12,
                    0.30,
                    noise(piece.seed ^ 61, own) + edge.depth / (4.0 * u),
                );
                (STROKE, cover * dry, [0.0; 3])
            } else {
                return;
            };
            let share = share * self.colour[place][3];
            for n in 0..3 {
                self.colour[place][n] += (tone[n] - self.colour[place][n]) * share;
                self.fire[place][n] = self.fire[place][n].max(fire[n]);
            }
            return;
        }
        let cover = ((edge.depth + grown) * FINE as f32 + 0.5).clamp(0.0, 1.0);
        if cover <= 0.0 {
            return;
        }
        let old = self.colour[place];
        if piece.shape.cut {
            self.colour[place] = old.map(|n| n * (1.0 - cover));
            return;
        }
        let waves = matches!(piece.way, Way::Soft { .. });
        let mut tone = if tools.kind == Stuff::Cloth && (piece.behind || waves) {
            // The mist lies between us and its lower end.
            let [low, high] = tools.bounds;
            let down = (at[1] - low[1]) / (high[1] - low[1]).max(1.0);
            times(BEHIND, 0.7 + 0.5 * down)
        } else if piece.other {
            FAR
        } else {
            BLACK
        };
        let mut fire = [0.0; 3];
        if tools.kind == Stuff::Glow {
            // Only the heart of it: a crack, not a lamp.
            let [base, hot_tone, glow] = embers(tools.fire.unwrap_or(SUN));
            let rim = (tools.radius * 0.2).min(0.2 * u);
            let heart = if bare {
                1.0
            } else {
                smooth(rim * 0.8, rim * 1.2, edge.depth)
            };
            let hot = smooth(tools.radius * 0.5, tools.radius * 0.9, edge.depth);
            tone = blend(tone, blend(base, hot_tone, hot * 0.8), heart);
            fire = times(glow, heart * 1.5);
        } else if tools.fire.is_some() && !tools.veins.is_empty() {
            let (light, share, heat) = self.lit_cracks(tools, at, 1.0);
            tone = blend(tone, light, share);
            fire = heat;
        } else if tools.kind == Stuff::Cloth && !piece.behind {
            // A few dry strokes for the folds.
            for fold in &tools.folds {
                let (side, along) = beside(at, fold);
                // The bristles run along the stroke.
                let dry = noise(piece.seed ^ 61, [along * 5.0, side / (1.0 * u)]);
                let wide = 3.0 * u * (along * (1.0 - along) * 4.0).max(0.0).sqrt();
                let stroke = smooth(wide, wide - 0.6 * u, side.abs()) * smooth(0.20, 0.34, dry);
                tone = blend(tone, STROKE, stroke);
            }
        }
        if tools.kind != Stuff::Glow {
            // Lines catch a little light, strongest in their middle.
            for line in &tools.lines {
                let (side, along) = beside(at, line);
                let half = 0.85 * u * (along * (1.0 - along) * 4.0).max(0.0).sqrt();
                let there = smooth(half + 0.3 * u, half - 0.3 * u, side.abs());
                let dim = if piece.other { 0.35 } else { 1.0 };
                tone = blend(tone, CREASE, there * smooth(0.0, 0.3 * u, half) * dim);
            }
        }
        if let (Some([a, b]), true) = (tools.ridge, piece.held) {
            // Of a blade, the half that looks up catches the grey of the sky.
            let way = [b[0] - a[0], b[1] - a[1]];
            let side = way[0] * (at[1] - a[1]) - way[1] * (at[0] - a[0]);
            let out = [-way[1] * side.signum(), way[0] * side.signum()];
            if dot(out, self.light) > 0.0 {
                tone = PLANE;
            }
        }
        if self.lined && piece.burns && tools.kind != Stuff::Glow {
            // Drawn with a brush that runs dry here and there.
            let hand = noise(piece.seed ^ 62, at.map(|n| n / (13.0 * u)));
            let wide = 1.45 * u * smooth(0.30, 0.55, hand);
            let depth = edge.depth + grown;
            let line = smooth(wide, wide * 0.55, depth) * smooth(0.30, 0.42, hand);
            if line > 0.0 {
                let far = self
                    .hearth
                    .iter()
                    .map(|fire| distance(*fire, at))
                    .fold(f32::MAX, f32::min);
                let [cool, hot] = if is_fire(self.ember) {
                    COPPER
                } else {
                    [0.34, 0.85].map(|by| times(self.ember, by))
                };
                let edge = blend(cool, hot, smooth(26.0 * u, 3.0 * u, far));
                tone = blend(tone, edge, line);
            }
        }
        if let Some([top, end]) = piece.arm {
            // Light on its edge, only in front of the body, and not at the shoulder, where it grows out of it.
            if old[3] > 0.5 && !self.arm[place] {
                let way = [end[0] - top[0], end[1] - top[1]];
                let along = dot([at[0] - top[0], at[1] - top[1]], way) / dot(way, way).max(1e-6);
                let out = if piece.shoulder {
                    smooth(0.10, 0.40, along)
                } else {
                    1.0
                };
                let line = smooth(2.4 * u, 1.5 * u, edge.depth + grown);
                tone = blend(tone, SHEEN, line * out);
            }
            self.arm[place] |= cover > 0.5;
        }
        self.colour[place] = [0, 1, 2, 3].map(|n| {
            let new = if n < 3 { tone[n] } else { 1.0 };
            new * cover + old[n] * (1.0 - cover)
        });
        self.fire[place] = blend(self.fire[place], fire, cover);
    }

    /// Cracks of a silhouette: their tone, how much they cover, and the light they give. Dull ones give none.
    fn lit_cracks(&self, tools: &Tools, at: Spot, cover: f32) -> (Tint, f32, Tint) {
        let u = self.unit;
        let own = tools.fire.unwrap_or(SUN);
        let burns = smooth(0.75, 0.9, own.into_iter().fold(0.0, f32::max));
        let [_, hot, glow] = embers(own);
        // It burns where cracks meet, and goes out towards their ends.
        let heat = tools
            .nodes
            .iter()
            .map(|node| smooth(15.0 * u, 1.0 * u, distance(*node, at)))
            .fold(0.0, f32::max);
        let (line, near) = tools
            .veins
            .iter()
            .fold((0.0_f32, 0.0_f32), |(line, near), vein| {
                let (side, along) = beside(at, vein);
                let ends = |end: Spot, away: f32| {
                    let meets = tools
                        .nodes
                        .iter()
                        .any(|node| distance(*node, end) < 0.8 * u);
                    if meets {
                        1.0
                    } else {
                        smooth(-0.15, 0.45, away)
                    }
                };
                let width = ends(vein[0], along) * ends(vein[vein.len() - 1], 1.0 - along);
                // A hand does not draw the same width twice, but it changes slowly.
                let hand = 0.8 + 0.4 * noise(tools.piece.seed ^ 52, at.map(|n| n / (14.0 * u)));
                let half = u * hand * width * (0.60 + burns * (0.26 * heat - 0.16));
                let far = side.abs();
                (
                    line.max(((half - far) * FINE as f32 + 0.5).clamp(0.0, 1.0)),
                    near.max(smooth(half + 5.0 * u, half, far) * width),
                )
            });
        let tone = times(own, 1.0 - 0.28 * burns * (1.0 - heat));
        let tone = blend(tone, hot, heat * burns * 0.85);
        (
            tone,
            line * cover,
            times(glow, near * heat * 0.42 * burns * cover),
        )
    }

    /// The colour of a pixel inside a shape, and the light it gives.
    fn surface(&self, tools: &Tools, at: Spot, edge: Edge, dark_side: &Around) -> (Tint, Tint) {
        let u = self.unit;
        let piece = tools.piece;
        let seed = piece.seed;
        // The same place in the drawing of the recipe, in units.
        let world = [0, 1].map(|n| (at[n] + self.from[n]) / self.scale);
        let own = piece.way.back(world).map(|n| n * self.scale / u);
        let along = dot(own, piece.grain);
        let across = own[0] * piece.grain[1] - own[1] * piece.grain[0];
        let wide = (tools.radius / u).max(1.0);
        let wear = tools.wear;

        if tools.kind == Stuff::Glow {
            let base = tools.fire.unwrap_or(SUN);
            let hot = smooth(
                0.0,
                tools.radius * if self.look.cel { 0.5 } else { 0.8 },
                edge.depth,
            );
            let tone = blend(base, [1.0, 0.86, 0.38], hot * 0.85);
            if self.look.colours == Colours::BlackWhite {
                return ([1.0; 3], [0.0; 3]);
            }
            let dim = if piece.far { 0.6 } else { 1.0 };
            return (times(tone, dim), times(base, (0.55 + 0.6 * hot) * dim));
        }

        let mut face = match tools.kind {
            Stuff::Metal => metal(edge, tools.radius, u),
            Stuff::Stone => round(edge, tools.radius, 0.75),
            _ => round(edge, tools.radius, 0.95),
        };
        let mut fire = [0.0; 3];
        let mut dark = 0.0;
        let mut hot = None;
        match tools.kind {
            Stuff::Metal => {
                face.tone += (noise(seed, own.map(|n| n / (wide * 0.8))) - 0.5) * 0.44 * wear;
                face.tone += (noise(seed ^ 1, [along / 15.0, across / 1.7]) - 0.5) * 0.38 * wear;
                if noise(seed ^ 2, own.map(|n| n / 1.3)) > 0.80 {
                    dark += 0.16 * wear;
                }
            }
            Stuff::Cloth => {
                let bow = noise(seed, [along / (wide * 1.6), 3.0]) * 1.6;
                let fold = (across / (wide * 0.30) + bow) * std::f32::consts::PI;
                let strong = if tools.folds.is_empty() { 0.30 } else { 0.10 };
                face.tone += fold.sin() * strong;
                face.tone += (noise(seed ^ 1, [along / 9.0, across / 2.2]) - 0.5) * 0.30 * wear;
                face.tone += (noise(seed ^ 2, own.map(|n| n / 0.9)) - 0.5) * 0.14 * wear;
            }
            Stuff::Hair => {
                face.tone += (noise(seed, [along / 26.0, across / 1.5]) - 0.5) * 0.9;
                face.tone += (noise(seed ^ 1, [along / 40.0, across / 5.0]) - 0.5) * 0.7;
            }
            Stuff::Leather => {
                face.tone += (noise(seed, own.map(|n| n / 7.0)) - 0.5) * 0.35 * wear;
                face.tone += (noise(seed ^ 1, own.map(|n| n / 1.4)) - 0.5) * 0.30 * wear;
            }
            Stuff::Skin => {
                face.tone += (noise(seed, own.map(|n| n / 14.0)) - 0.5) * 0.14 * wear;
            }
            Stuff::Stone if !tools.veins.is_empty() => {
                let (stone, _) = stones(seed, own.map(|n| n / 15.0));
                face.tone += (noise(seed ^ 8, own.map(|n| n / 11.0)) - 0.5) * 0.5;
                face.tone += (noise(seed ^ 1, own.map(|n| n / 3.0)) - 0.5) * 0.30 * wear;
                dark += (1.0 - smooth(0.01, 0.05, stone)) * 0.25 * wear;
                let base = tools.fire.unwrap_or(SUN);
                let (line, near) = veins(tools, at, u);
                let dim = if piece.far { 0.55 } else { 1.0 };
                fire = times(base, near * 0.22 * dim);
                // Red at its border, then orange, and yellow where it is wide.
                let red = [base[0] * 0.82, base[1] * 0.36, base[2] * 0.4];
                let light = blend(red, base, smooth(0.10, 0.45, line));
                let light = blend(light, [1.0, 0.84, 0.36], smooth(0.50, 0.95, line));
                hot = Some((times(light, dim), smooth(0.0, 0.12, line)));
            }
            Stuff::Stone => {
                let size = (wide * 0.62).clamp(5.0, 17.0);
                // The cracks are not straight.
                let bent = [0, 1].map(|n| {
                    own[n] / size
                        + (noise(seed ^ (3 + n as u64), own.map(|k| k / 5.0)) - 0.5) * 0.22
                });
                let (gap, stone) = stones(seed, bent);
                // Each stone looks another way.
                let turn = share(stone) * std::f32::consts::TAU;
                face.slope[0] += turn.cos() * 0.30;
                face.slope[1] += turn.sin() * 0.30;
                face.tone += (share(hash(stone)) - 0.5) * 0.25;
                face.tone += (noise(seed ^ 1, own.map(|n| n / 3.2)) - 0.5) * 0.45 * wear;
                let (fine, _) = stones(seed ^ 9, own.map(|n| n / (size * 0.42)));
                dark += (1.0 - smooth(0.015, 0.06, fine)) * 0.34 * wear;
                let gap = gap * size;
                match tools.fire {
                    Some(base) => {
                        let heat =
                            smooth(0.16, 0.58, noise(seed ^ 5, own.map(|n| n / (size * 1.25))));
                        let heat = heat * smooth(0.0, tools.radius * 0.35, edge.depth);
                        let half = 0.35 + 0.95 * heat;
                        dark += (1.0 - smooth(half, half * 3.4, gap)) * 0.6;
                        let near = 1.0 - smooth(half * 0.8, half * 4.5 + 1.0, gap);
                        let line = 1.0 - smooth(half * 0.75, half * 1.25, gap);
                        let core = (1.0 - smooth(half * 0.15, half * 0.7, gap)) * heat;
                        let dim = if piece.far { 0.55 } else { 1.0 };
                        fire = times(base, near * near * heat * 0.55 * dim);
                        let light = blend(base, [1.0, 0.86, 0.45], core * 0.8);
                        hot = Some((times(light, dim), line * smooth(0.02, 0.25, heat)));
                    }
                    None => {
                        let there = smooth(0.42, 0.62, noise(seed ^ 5, own.map(|n| n / size)));
                        dark += (1.0 - smooth(0.2, 1.0, gap)) * 0.7 * there;
                    }
                }
            }
            Stuff::Glow => {}
        }
        self.folds(tools, at, &mut face);
        let mut glint = 0.0;
        if let Some([a, b]) = tools.ridge {
            let long = distance(a, b).max(1e-6);
            let way = [0, 1].map(|n| (b[n] - a[n]) / long);
            let side = way[0] * (at[1] - a[1]) - way[1] * (at[0] - a[0]);
            let lean = 0.40 * smooth(0.0, 0.7 * u, side.abs()) * side.signum();
            face.slope[0] -= way[1] * lean;
            face.slope[1] += way[0] * lean;
            // The edge itself catches the light.
            glint = smooth(0.9 * u, 0.35 * u, side.abs()) * f32::from(tools.kind == Stuff::Metal);
        }

        let mut facet = 0;
        match self.look.texture {
            Texture::Facets => (face, facet) = facets(tools, at),
            Texture::Clay => {
                face = round(edge, tools.radius, 0.9);
                // The skin of a finger, in rings, only here and there.
                let press = [0, 1].map(|n| (noise(seed ^ (31 + n), [0.5, 0.5]) - 0.5) * wide * 2.0);
                let ring = distance([along, across], press) * 1.9;
                let there = smooth(0.45, 0.7, noise(seed ^ 33, own.map(|n| n / 11.0)));
                face.tone += ring.sin() * 0.10 * there;
                face.tone += (noise(seed ^ 34, own.map(|n| n / 9.0)) - 0.5) * 0.5;
                face.tone += (noise(seed ^ 35, own.map(|n| n / 1.2)) - 0.5) * 0.08;
            }
            Texture::Paper => {
                face.slope = face.slope.map(|n| n * 0.35);
                face.tone += (noise(seed ^ 36, own.map(|n| n / 0.8)) - 0.5) * 0.12;
            }
            Texture::None | Texture::Hatch => {}
        }
        if self.look.cel {
            let tone = self.cel(tools, at, edge, dark_side);
            return self.drawn(tools, at, edge, own, (tone, fire, hot));
        }
        let light = self.lit(&face);
        let soft = match tools.kind {
            Stuff::Metal | Stuff::Stone => 0.035,
            Stuff::Hair => 0.06,
            _ => 0.10,
        };
        let mut tone = tools.ramp.at(&self.look, light, soft);
        let shine = self.shine_at(&face);
        let gloss = match tools.kind {
            Stuff::Metal => 0.75,
            Stuff::Hair => 0.25,
            Stuff::Leather => 0.18,
            _ => 0.05,
        };
        tone = blend(tone, tools.ramp.shine, shine * gloss * self.look.shine);
        tone = blend(
            tone,
            tools.ramp.shine,
            glint * 0.5 * self.look.plates.min(1.0),
        );
        // Light from the sky comes back from the ground, on the side the lamp does not reach.
        let back = (-dot(face.slope, self.light)).max(0.0);
        tone = blend(
            tone,
            SKY,
            (back * 0.22).min(0.2) * self.look.plates.min(1.0) * if piece.far { 0.4 } else { 1.0 },
        );

        if self.look.texture == Texture::Hatch && (-0.42..0.02).contains(&light) {
            // Lines for the half shadow.
            let line = (at[0] * 0.8 + at[1] * 0.6) / (2.7 * u);
            let thin = (line - line.floor() - 0.5).abs() * 2.0;
            tone = blend(tone, tools.ramp.stops[2], smooth(0.35, 0.65, thin + light));
        }
        if self.look.texture == Texture::Paper {
            tone = times(tone, 0.94 + 0.12 * noise(seed ^ 37, own.map(|n| n / 0.7)));
            // The cut edge is paler.
            let lit = smooth(-0.2, 0.4, dot(edge.out, self.light));
            tone = blend(
                tone,
                tools.ramp.stops[4],
                lit * smooth(1.1 * u, 0.6 * u, edge.depth) * 0.7,
            );
        }
        if self.look.plates == 0.0 {
            // No light on the edges.
        } else if tools.kind == Stuff::Metal {
            let done = self.worked(tools, at, edge, own, tone);
            tone = blend(tone, done, self.look.plates);
        } else if tools.kind != Stuff::Skin {
            // A thin edge of light, where the thing turns to the lamp.
            let lit = smooth(0.25, 0.7, dot(edge.out, self.light));
            let band = smooth(0.2 * u, 0.6 * u, edge.depth) * smooth(1.9 * u, 1.2 * u, edge.depth);
            tone = blend(
                tone,
                tools.ramp.stops[4],
                lit * band * 0.55 * self.look.plates,
            );
        }
        let mut tone = times(tone, 1.0 - dark.min(0.85));
        if let (Texture::Facets, Some(base)) = (self.look.texture, tools.fire) {
            // Whole facets burn, not cracks.
            hot = (share(hash(facet)) > 0.62).then_some((base, 1.0));
            fire = if hot.is_some() {
                times(base, 0.5)
            } else {
                [0.0; 3]
            };
            tone = tools.ramp.at(&self.look, light, soft);
        }
        if let Some((colour, share)) = hot {
            let colour = if self.look.colours == Colours::BlackWhite {
                [1.0; 3]
            } else {
                colour
            };
            tone = blend(tone, colour, share);
            tone = [0, 1, 2].map(|n| tone[n] + fire[n] * 0.45 * self.look.glow);
        }
        self.cut(tools, at, &mut tone);
        self.studs(tools, at, &mut tone);
        self.trim(tools, at, edge, own, &mut tone, &mut fire);
        (tone.map(|n| n.clamp(0.0, 1.0)), fire)
    }

    /// What is drawn on top of a plain area: fire, cuts, rivets, a trim.
    fn drawn(
        &self,
        tools: &Tools,
        at: Spot,
        edge: Edge,
        own: Spot,
        (mut tone, mut fire, hot): (Tint, Tint, Option<(Tint, f32)>),
    ) -> (Tint, Tint) {
        if let Some((colour, share)) = hot {
            // Next to the fire the stone is lit.
            tone = [0, 1, 2].map(|n| tone[n] + fire[n] * 0.8 * self.look.glow);
            tone = blend(tone, colour, share);
        }
        self.cut(tools, at, &mut tone);
        self.studs(tools, at, &mut tone);
        self.trim(tools, at, edge, own, &mut tone, &mut fire);
        (tone.map(|n| n.clamp(0.0, 1.0)), fire)
    }

    /// From a place to where it must still be inside, or it lies in the shadow along the edge.
    fn round(&self, tools: &Tools) -> Spot {
        let wide = (tools.radius * 0.42).clamp(1.2 * self.unit, 7.5 * self.unit);
        self.light.map(|n| -n * wide)
    }

    /// One tone, a shadow that follows the edge, a lighter half beside a ridge, folds as strokes.
    fn cel(&self, tools: &Tools, at: Spot, edge: Edge, dark_side: &Around) -> Tint {
        let u = self.unit;
        let stops = &tools.ramp.stops;
        let hard = |border: f32, x: f32| smooth(border - 0.3 * u, border + 0.3 * u, x);
        let mut tone = stops[2];
        // Slowly darker away from the light, over the whole shape.
        let [low, high] = tools.bounds;
        let middle = mix(low, high, 0.5);
        let size = distance(low, high).max(1e-3) / 2.0;
        let down = -dot([at[0] - middle[0], at[1] - middle[1]], self.light) / size;
        tone = blend(
            tone,
            stops[1],
            smooth(-0.5, 1.2, down) * 0.55 * self.look.plates.min(1.0),
        );
        let mut shade = 0.0_f32;
        let mut light = 0.0_f32;
        if let Some([a, b]) = tools.ridge {
            let long = distance(a, b).max(1e-6);
            let way = [0, 1].map(|n| (b[n] - a[n]) / long);
            let side = way[0] * (at[1] - a[1]) - way[1] * (at[0] - a[0]);
            // The way this half looks.
            let out = [-way[1] * side.signum(), way[0] * side.signum()];
            let turned = dot(out, self.light);
            let there = hard(0.0, side.abs());
            // Brightest at the edge itself, and gone at the border of the plate.
            let fade = smooth(tools.radius * 1.1, 0.0, side.abs());
            light = light.max(turned.max(0.0) * there * (0.18 + 0.62 * fade));
            shade = shade.max((-turned).max(0.0) * there * 0.45);
        }
        let round = self.round(tools);
        if tools.radius > 3.0 * u {
            let inside = dark_side.edge([at[0] + round[0], at[1] + round[1]]).depth;
            shade = shade.max(1.0 - hard(0.0, inside));
        }
        for fold in &tools.folds {
            let (side, along) = beside(at, fold);
            // Wide in the middle, a point at both ends, and only on one side of the line.
            let body = (along * (1.0 - along) * 4.0).max(0.0).sqrt();
            let wide = (tools.radius * 0.26).clamp(1.5 * u, 7.0 * u) * body;
            shade =
                shade.max(hard(-0.2 * u, side) * (1.0 - hard(wide, side)) * f32::from(body > 0.05));
            let lit =
                hard(-wide * 0.45, side) * (1.0 - hard(-0.2 * u, side)) * f32::from(body > 0.05);
            light = light.max(lit * 0.22);
        }
        tone = blend(tone, stops[1], shade.min(1.0) * 0.85);
        tone = blend(tone, stops[3], light * (1.0 - shade));
        if tools.kind == Stuff::Stone {
            // Broken faces: each looks another way.
            let own = at.map(|n| n / (11.0 * u));
            let (_, face) = stones(tools.piece.seed ^ 13, own);
            let turned = share(hash(face)) - 0.5;
            tone = blend(
                tone,
                if turned > 0.0 { stops[3] } else { stops[1] },
                turned.abs() * 0.7,
            );
        }
        if matches!(tools.kind, Stuff::Metal | Stuff::Stone) {
            // The edge that looks to the light: a crescent, not a band.
            let turned = dot(edge.out, self.light);
            let wide = 2.0 * u * ((turned - 0.35) / 0.65).max(0.0) * self.look.plates.min(1.0);
            tone = blend(tone, stops[4], (1.0 - hard(wide, edge.depth)) * 0.65);
        }
        if let (Some([a, b]), Stuff::Metal) = (tools.ridge, tools.kind) {
            let (spot, along) = nearest(at, a, b);
            let wide = 0.75 * u * (along * (1.0 - along) * 4.0).sqrt();
            let line = 1.0 - hard(wide, distance(spot, at));
            tone = blend(tone, stops[4], line * 0.55 * self.look.shine.min(1.0));
        }
        if self.look.texture == Texture::Hatch {
            // Lines for the half shadow, where the plate turns away.
            let line = (at[0] * 0.8 + at[1] * 0.6) / (2.7 * u);
            let thin = (line - line.floor() - 0.5).abs() * 2.0;
            let there = smooth(0.15, 0.75, down) * (1.0 - shade);
            tone = blend(
                stops[0],
                tone,
                smooth(there - 0.15, there + 0.15, thin + 0.05),
            );
        }
        tone
    }

    /// -1 in the dark, 1 in full light.
    fn lit(&self, face: &Surface) -> f32 {
        let [x, y] = face.slope;
        let up = 1.0 / (1.0 + x * x + y * y).sqrt();
        let straight = (dot(face.slope, self.light) * 0.80 + 0.60) * up;
        (straight - 0.60) * 1.55 + 0.10 + face.tone
    }

    fn shine_at(&self, face: &Surface) -> f32 {
        let [x, y] = face.slope;
        let up = 1.0 / (1.0 + x * x + y * y).sqrt();
        // Halfway between the lamp and the eye.
        let half = (dot(face.slope, self.light) * 0.45 + 0.893) * up;
        half.max(0.0).powi(60)
    }

    /// Folds that were drawn: a valley beside a hill.
    fn folds(&self, tools: &Tools, at: Spot, face: &mut Surface) {
        for fold in &tools.folds {
            let (a, b) = (&fold[0], &fold[fold.len() - 1]);
            let long = distance(*a, *b).max(1e-6);
            let way = [0, 1].map(|n| (b[n] - a[n]) / long);
            let by = [at[0] - a[0], at[1] - a[1]];
            let along = dot(by, way) / long;
            let side = way[0] * by[1] - way[1] * by[0];
            let wide =
                (tools.radius * 0.20).max(1.5 * self.unit) * (0.45 + 0.75 * along.clamp(0.0, 1.0));
            let there = smooth(-0.06, 0.08, along) * smooth(1.08, 0.75, along);
            let hill = |middle: f32| (-((side - middle) / wide).powi(2)).exp();
            face.tone += there * (hill(-wide * 0.7) * 0.40 - hill(wide * 0.7) * 0.62);
        }
    }

    /// Worn edges, an engraved border, scratches.
    fn worked(&self, tools: &Tools, at: Spot, edge: Edge, own: Spot, tone: Tint) -> Tint {
        let u = self.unit;
        let seed = tools.piece.seed;
        let wide = tools.radius / u;
        let mut tone = tone;
        let engraved = self.look.engraved;
        if wide > 8.0 && engraved > 0.0 {
            let border = bevel(tools.radius, u) + 1.2 * u;
            let off = edge.depth - border;
            let deep = smooth(0.75 * u, 0.3 * u, off.abs());
            tone = times(tone, 1.0 - deep * 0.42 * engraved);
            let far = off - 0.95 * u * dot(edge.out, self.light).signum();
            let lip = smooth(0.6 * u, 0.2 * u, far.abs());
            tone = blend(tone, tools.ramp.stops[4], lip * 0.22 * engraved);
        }
        for [a, b] in &tools.scratches {
            let (spot, along) = nearest(at, *a, *b);
            let off = distance(spot, at);
            let thin = 0.45 * u * (1.0 - (along * 2.0 - 1.0).powi(2) * 0.8);
            let line = smooth(thin, thin * 0.4, off);
            tone = blend(tone, tools.ramp.shine, line * 0.5);
        }
        let lit = smooth(0.10, 0.55, dot(edge.out, self.light));
        let rough = noise(seed ^ 6, own.map(|n| n / 4.2));
        let reach = u * (0.9 + 1.7 * tools.wear * rough);
        let band = smooth(0.15 * u, 0.5 * u, edge.depth) * smooth(reach, reach * 0.6, edge.depth);
        let kept = smooth(0.20, 0.38, noise(seed ^ 7, own.map(|n| n / 6.0)));
        tone = blend(tone, tools.ramp.shine, lit * band * kept * 0.9);
        let dim = if tools.piece.far { 0.35 } else { 1.0 };
        let away = smooth(0.25, 0.75, -dot(edge.out, self.light));
        let band = smooth(0.3 * u, 0.7 * u, edge.depth) * smooth(2.1 * u, 1.3 * u, edge.depth);
        blend(tone, SKY, away * band * 0.42 * dim)
    }

    fn cut(&self, tools: &Tools, at: Spot, tone: &mut Tint) {
        // Without engraving a cut is only a thin line of ink.
        let deep = 0.5 + 0.5 * (self.look.engraved * 2.5).min(1.0);
        let u = self.unit * deep;
        for line in &tools.lines {
            let (side, along) = beside(at, line);
            let far = side.abs();
            let thin = if self.look.cel {
                0.35 + 0.65 * (along * (1.0 - along) * 4.0).max(0.0).sqrt()
            } else {
                1.0
            };
            if !self.look.cel {
                // The wall of the cut that looks to the lamp.
                let lip = smooth(1.7 * u, 1.0 * u, far) * f32::from(side > 0.0);
                *tone = blend(*tone, tools.ramp.stops[4], lip * 0.45 * deep);
            }
            *tone = blend(
                *tone,
                times(tools.ramp.stops[0], 0.6),
                smooth(1.05 * u * thin, 0.5 * u * thin, far) * 0.9,
            );
        }
    }

    fn studs(&self, tools: &Tools, at: Spot, tone: &mut Tint) {
        let size = 2.0 * self.unit;
        for stud in &tools.studs {
            let by = [at[0] - stud[0], at[1] - stud[1]];
            let far = by[0].hypot(by[1]) / size;
            if far > 1.8 {
                continue;
            }
            let shade = [
                by[0] + self.light[0] * size * 0.5,
                by[1] + self.light[1] * size * 0.5,
            ];
            let shade = shade[0].hypot(shade[1]) / size;
            *tone = times(*tone, 1.0 - smooth(1.5, 0.8, shade) * 0.6);
            let slope = by.map(|n| n / size / (1.05 - far * far).max(0.15).sqrt());
            let face = Surface { slope, tone: 0.1 };
            let ball = blend(
                tools.ramp.at(&self.look, self.lit(&face), 0.05),
                tools.ramp.shine,
                self.shine_at(&face),
            );
            *tone = blend(*tone, ball, smooth(1.1, 0.9, far));
        }
    }

    /// A raised band along the edge.
    fn trim(
        &self,
        tools: &Tools,
        at: Spot,
        edge: Edge,
        own: Spot,
        tone: &mut Tint,
        fire: &mut Tint,
    ) {
        let Some((ramp, line, wide)) = &tools.trim else {
            return;
        };
        let u = self.unit;
        if edge.depth > wide + 4.0 * u {
            return;
        }
        let (mut best, mut near) = (f32::MAX, at);
        for two in line.windows(2) {
            let (spot, _) = nearest(at, two[0], two[1]);
            let off = distance(spot, at);
            if off < best {
                (best, near) = (off, spot);
            }
        }
        if best > wide + 4.0 * u {
            return;
        }
        let out = if best > 1e-4 {
            [0, 1].map(|n| (near[n] - at[n]) / best)
        } else {
            edge.out
        };
        if self.look.cel {
            let (_, along) = beside(at, line);
            // An open band ends in a point.
            let open = distance(line[0], line[line.len() - 1]) > 0.5;
            let end = if open {
                smooth(0.0, 0.16, along.min(1.0 - along))
            } else {
                1.0
            };
            let wide = wide * (0.12 + 0.88 * end);
            let turned = dot(out, self.light);
            let band = blend(
                ramp.stops[2],
                ramp.stops[1],
                smooth(0.1, -0.5, turned) * 0.7,
            );
            let band = blend(band, ramp.stops[3], smooth(0.45, 0.8, turned) * 0.8);
            let ink = smooth(wide - 0.75 * u, wide - 0.35 * u, best);
            let band = blend(band, times(ramp.stops[0], 0.5), ink);
            let cover = ((wide - best) * FINE as f32 + 0.5).clamp(0.0, 1.0);
            *tone = blend(*tone, band, cover);
            *fire = times(*fire, 1.0 - cover);
            return;
        }
        *tone = times(*tone, 1.0 - smooth(wide + 3.6 * u, *wide, best) * 0.5);
        let x = best / wide;
        let lean = smooth(0.50, 0.12, x) - smooth(0.58, 0.95, x);
        let face = Surface {
            slope: out.map(|n| n * lean * 0.95),
            tone: (noise(tools.piece.seed ^ 11, own.map(|n| n / 4.5)) - 0.5) * 0.45,
        };
        let band = blend(
            ramp.at(&self.look, self.lit(&face), 0.05),
            ramp.shine,
            self.shine_at(&face) * 0.8,
        );
        let ink = blend(times(ramp.stops[0], 0.42), NIGHT, 0.35);
        let band = blend(band, ink, smooth(wide - 0.9 * u, wide - 0.3 * u, best));
        let cover = ((wide - best) * FINE as f32 + 0.5).clamp(0.0, 1.0);
        *tone = blend(*tone, band, cover);
        *fire = times(*fire, 1.0 - cover);
    }

    /// Fire lights what is around it.
    fn shine(&mut self) {
        if self
            .fire
            .iter()
            .all(|fire| fire[0] + fire[1] + fire[2] <= 0.0)
        {
            return;
        }
        let near = soften(
            &self.fire,
            self.width,
            (2.2 * self.unit * FINE as f32) as usize,
        );
        let wide = soften(
            &self.fire,
            self.width,
            (7.0 * self.unit * FINE as f32) as usize,
        );
        for (place, colour) in self.colour.iter_mut().enumerate() {
            let cover = colour[3];
            let light = [0, 1, 2].map(|n| near[place][n] * 0.55 + wide[place][n] * 0.75);
            // Beside the figure only a little of it is left.
            let air = near[place][0].max(near[place][1]).min(1.0)
                * 0.45
                * self.look.glow.min(1.6)
                * (1.0 - cover);
            for n in 0..3 {
                // It never gets brighter than white.
                let own = colour[n];
                colour[n] = own
                    + (cover - own).max(0.0) * light[n].min(1.0) * 0.8 * self.look.glow.min(1.2)
                    + light[n].min(1.0) * air;
            }
            colour[3] = cover + air;
        }
    }

    fn finish(&self, palette: &[Tint]) -> Vec<u8> {
        let (width, height) = (self.width / FINE, self.height / FINE);
        let share = 1.0 / (FINE * FINE) as f32;
        let small: Vec<[f32; 4]> = (0..width * height)
            .map(|n| {
                let (x, y) = (n % width * FINE, n / width * FINE);
                let mut all = [0.0; 4];
                for dy in 0..FINE {
                    for dx in 0..FINE {
                        let from = self.colour[(y + dy) * self.width + x + dx];
                        all = [0, 1, 2, 3].map(|k| all[k] + from[k] * share);
                    }
                }
                all
            })
            .collect();
        let small = match self.look.finish {
            Finish::None => small,
            Finish::Brush { strokes } => brush(&small, width, self.unit, strokes),
            Finish::Pixels { dots, .. } => pixels(&small, width, self.cell, true, |tones, x, y| {
                let push = (BAYER[y % 4][x % 4] / 16.0 - 0.47) * 0.10 * dots;
                most(palette, tones, push)
            }),
            Finish::BlackWhite { .. } => pixels(&small, width, self.cell, false, |tones, x, y| {
                let bright = tones.iter().map(|tone| grey(*tone)).sum::<f32>() / tones.len() as f32;
                [f32::from(bright > 0.62 || bright > 0.34 && (x + y) % 2 == 0); 3]
            }),
        };
        if self.cell > 1 {
            return small.iter().flat_map(|own| bytes(*own)).collect();
        }
        let sharp = |n: usize| {
            let own = small[n];
            let (x, y) = (n % width, n / width);
            if own[3] < 0.99 || x == 0 || y == 0 || x + 1 == width || y + 1 == height {
                return own;
            }
            let around = [n - 1, n + 1, n - width, n + width].map(|n| small[n]);
            if around.iter().any(|from| from[3] < 0.99) {
                return own;
            }
            [0, 1, 2, 3].map(|k| {
                let mean = around.iter().map(|from| from[k]).sum::<f32>() / 4.0;
                own[k] + (own[k] - mean) * 0.5
            })
        };
        (0..small.len()).flat_map(|n| bytes(sharp(n))).collect()
    }
}

fn bytes([r, g, b, cover]: [f32; 4]) -> [u8; 4] {
    let cover = cover.clamp(0.0, 1.0);
    let byte = |n: f32| (n * 255.0).round().clamp(0.0, 255.0) as u8;
    if cover < 0.004 {
        return [0; 4];
    }
    [
        byte(r / cover),
        byte(g / cover),
        byte(b / cover),
        byte(cover),
    ]
}

const BAYER: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

/// The colour that most of these tones are nearest to. A mean would be a colour that nobody drew. Fire counts more:
/// thin cracks are what the eye looks for.
fn most(palette: &[Tint], tones: &[Tint], push: f32) -> Tint {
    let mut votes = vec![0.0_f32; palette.len()];
    for tone in tones {
        let tone = tone.map(|n| n + push);
        let far = |other: &Tint| {
            // Eyes see a change of brightness first.
            let by = [0, 1, 2].map(|n| other[n] - tone[n]);
            by[0] * by[0] * 0.5 + by[1] * by[1] + by[2] * by[2] * 0.3
        };
        let near = palette
            .iter()
            .enumerate()
            .min_by(|a, b| far(a.1).total_cmp(&far(b.1)));
        if let Some((n, colour)) = near {
            votes[n] += if colour[0] > 0.9 && colour[2] < 0.6 {
                1.8
            } else {
                1.0
            };
        }
    }
    (0..palette.len())
        .max_by(|a, b| votes[*a].total_cmp(&votes[*b]))
        .map_or([0.0; 3], |n| palette[n])
}

/// Large square pixels: each is drawn or not, and has one colour. `line`: a dark one around the figure.
fn pixels(
    from: &[[f32; 4]],
    width: usize,
    cell: usize,
    line: bool,
    choose: impl Fn(&[Tint], usize, usize) -> Tint,
) -> Vec<[f32; 4]> {
    let height = from.len() / width;
    let (across, down) = (width / cell, height / cell);
    let cells: Vec<Option<Tint>> = (0..across * down)
        .map(|n| {
            let (x, y) = (n % across, n / across);
            let own: Vec<_> = (0..cell)
                .flat_map(|dy| &from[(y * cell + dy) * width + x * cell..][..cell])
                .filter(|own| own[3] > 0.5)
                .map(|own| [0, 1, 2].map(|k| own[k] / own[3]))
                .collect();
            (own.len() * 2 > cell * cell).then(|| choose(&own, x, y))
        })
        .collect();
    let full = |x: usize, y: usize| cells[y * across + x].is_some();
    (0..from.len())
        .map(|n| {
            let (x, y) = (n % width / cell, n / width / cell);
            if x >= across || y >= down {
                return [0.0; 4];
            }
            if let Some([r, g, b]) = cells[y * across + x] {
                return [r, g, b, 1.0];
            }
            let beside = x > 0 && full(x - 1, y)
                || x + 1 < across && full(x + 1, y)
                || y > 0 && full(x, y - 1)
                || y + 1 < down && full(x, y + 1);
            if line && beside {
                [0.03, 0.025, 0.05, 1.0]
            } else {
                [0.0; 4]
            }
        })
        .collect()
}

/// Every place takes the colour of the quietest of four squares around it: small things melt, borders stay.
fn brush(from: &[[f32; 4]], width: usize, unit: f32, strokes: bool) -> Vec<[f32; 4]> {
    let height = from.len() / width;
    let reach = (unit * 2.6).round().clamp(1.0, 7.0) as usize;
    (0..from.len())
        .map(|n| {
            let own = from[n];
            let (x, y) = (n % width, n / width);
            if own[3] < 0.02 || x < reach || y < reach || x + reach >= width || y + reach >= height
            {
                return own;
            }
            let (mut best, mut tone) = (f32::MAX, own);
            for (left, top) in [
                (x - reach, y - reach),
                (x, y - reach),
                (x - reach, y),
                (x, y),
            ] {
                let count = ((reach + 1) * (reach + 1)) as f32;
                let (mut sum, mut squares) = ([0.0; 4], 0.0);
                for row in top..=top + reach {
                    for there in &from[row * width + left..][..=reach] {
                        sum = [0, 1, 2, 3].map(|k| sum[k] + there[k]);
                        let bright = grey([there[0], there[1], there[2]]);
                        squares += bright * bright;
                    }
                }
                let mean = sum.map(|all| all / count);
                let bright = grey([mean[0], mean[1], mean[2]]);
                // An empty place is no colour.
                let spread = squares / count - bright * bright + (1.0 - mean[3]) * 0.2;
                if spread < best {
                    (best, tone) = (spread, mean);
                }
            }
            let share = own[3] / tone[3].max(0.05);
            let tone = [0, 1, 2].map(|k| tone[k] * share);
            let tone = if strokes {
                stroke(from, width, unit, [x, y], tone)
            } else {
                tone
            };
            let [r, g, b] = tone.map(|n| n.min(own[3]));
            [r, g, b, own[3]]
        })
        .collect()
}

/// The stroke of a brush that lies on top here: it carries the colour of its own middle, and bristles leave marks.
fn stroke(from: &[[f32; 4]], width: usize, unit: f32, [x, y]: [usize; 2], tone: Tint) -> Tint {
    /// Between two strokes, half a length and half a width, against the unit.
    const EACH: f32 = 5.0;
    const HALF: Spot = [8.5, 2.3];
    let at = [x as f32 / unit, y as f32 / unit];
    let cell = at.map(|n| (n / EACH).floor() as i64);
    let near = (0..25).filter_map(|n| {
        let place = [cell[0] + n % 5 - 2, cell[1] + n / 5 - 2];
        let id = hash((place[0] as u64) << 24 ^ place[1] as u64);
        let middle = [
            (place[0] as f32 + share(hash(id))) * EACH,
            (place[1] as f32 + share(hash(id ^ 1))) * EACH,
        ];
        // Neighbours go nearly the same way.
        let turn = noise(43, middle.map(|k| k / 34.0)) * 5.0 + share(hash(id ^ 2)) * 0.7;
        let by = [at[0] - middle[0], at[1] - middle[1]];
        let along = by[0] * turn.cos() + by[1] * turn.sin();
        let across = by[1] * turn.cos() - by[0] * turn.sin();
        let end = HALF[0] * (0.7 + 0.5 * noise(id, [across * 1.6, 0.0]));
        (along.abs() < end && across.abs() < HALF[1]).then_some((id, middle, along, across))
    });
    let Some((id, middle, along, across)) = near.max_by_key(|found| found.0) else {
        return tone;
    };
    let place = middle.map(|n| (n * unit).max(0.0) as usize);
    let there = from
        .get(place[1] * width + place[0])
        .filter(|there| there[3] > 0.98 && place[0] < width);
    // Where the stroke would carry a colour far away from its own, a painter lifts the brush.
    let carried = there.map_or(tone, |there| {
        let other = [there[0], there[1], there[2]];
        let far = (0..3).map(|k| (other[k] - tone[k]).abs()).sum::<f32>();
        blend(tone, other, 0.75 * smooth(0.75, 0.25, far))
    });
    let bristle = noise(id, [across / 0.42 + 9.0, along / 9.0]);
    let ridge = smooth(HALF[1] * 0.70, HALF[1], across.abs());
    times(
        carried,
        0.86 + 0.30 * bristle + 0.10 * ridge * across.signum(),
    )
}

/// How far beside a line a place is, above 0 on its right hand, and how far along it, 0 to 1.
fn beside(at: Spot, line: &[Spot]) -> (f32, f32) {
    let last = (line.len() - 1) as f32;
    let (mut best, mut found) = (f32::MAX, (f32::MAX, 0.0));
    for (n, two) in line.windows(2).enumerate() {
        let (spot, part) = nearest(at, two[0], two[1]);
        let far = distance(spot, at);
        if far < best {
            let way = [two[1][0] - two[0][0], two[1][1] - two[0][1]];
            let side = way[0] * (at[1] - spot[1]) - way[1] * (at[0] - spot[0]);
            best = far;
            found = (far.copysign(side), (n as f32 + part) / last);
        }
    }
    found
}

/// A soft line through these places.
fn curve(line: &[Spot]) -> Vec<Spot> {
    const PIECES: usize = 4;
    let last = line.len() - 1;
    (0..last * PIECES + 1)
        .map(|step| {
            let (n, t) = (step / PIECES, (step % PIECES) as f32 / PIECES as f32);
            let at = |n: usize| line[n.min(last)];
            let (a, b, c, d) = (at(n.saturating_sub(1)), at(n), at(n + 1), at(n + 2));
            [0, 1].map(|k| {
                0.5 * (2.0 * b[k]
                    + (c[k] - a[k]) * t
                    + (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]) * t * t
                    + (3.0 * b[k] - a[k] - 3.0 * c[k] + d[k]) * t * t * t)
            })
        })
        .collect()
}

/// Orange: only fire is yellow in its heart and red around it. Any other colour stays what it is.
fn is_fire([r, g, b]: Tint) -> bool {
    r > 0.5 && (0.35..0.82).contains(&(g / r)) && b < g * 0.7
}

/// Of a thing that shines in the dark: its body, its heart, and its light around it.
fn embers(own: Tint) -> [Tint; 3] {
    if is_fire(own) {
        [
            blend(own, [0.93, 0.56, 0.32], 0.55),
            [1.0, 0.75, 0.44],
            [1.0, 0.40, 0.13],
        ]
    } else {
        [own, [0.94, 0.99, 1.0], times(own, 0.7)]
    }
}

/// Places where cracks meet.
fn nodes(cracks: &[Vec<Spot>], u: f32) -> Vec<Spot> {
    let mut found: Vec<Spot> = Vec::new();
    for (n, crack) in cracks.iter().enumerate() {
        for end in [crack[0], crack[crack.len() - 1]] {
            let meets = cracks
                .iter()
                .enumerate()
                .any(|(other, line)| other != n && beside(end, line).0.abs() < 0.8 * u);
            if meets && found.iter().all(|node| distance(*node, end) > 0.8 * u) {
                found.push(end);
            }
        }
    }
    found
}

/// How hot a place is from cracks drawn by hand (above 0 in the crack, 1 in its middle), and how much light falls on it.
fn veins(tools: &Tools, at: Spot, u: f32) -> (f32, f32) {
    tools.veins.iter().fold((0.0, 0.0), |(line, light), vein| {
        let (side, along) = beside(at, vein);
        // An end that meets another crack is as wide as the rest; a free one is a point.
        let meets = |end: Spot| {
            tools
                .veins
                .iter()
                .any(|other| !std::ptr::eq(other, vein) && beside(end, other).0.abs() < 1.5 * u)
        };
        let point = |end: Spot, away: f32| {
            if meets(end) {
                1.0
            } else {
                smooth(0.0, 0.4, away)
            }
        };
        let width = point(vein[0], along) * point(vein[vein.len() - 1], 1.0 - along);
        let rough = noise(tools.piece.seed ^ 51, at.map(|n| n / (7.0 * u)));
        let half = u * (0.25 + (0.25 + 1.5 * rough * rough) * width);
        let far = side.abs();
        (
            f32::max(line, 1.0 - far / half),
            f32::max(light, smooth(half * 3.0 + 1.5 * u, half, far) * width),
        )
    })
}

/// A triangle from the middle to two corners, and its number: flat, as in a model with few triangles.
fn facets(tools: &Tools, at: Spot) -> (Surface, u64) {
    let count = tools.corners.len();
    let cross =
        |a: Spot, b: Spot, c: Spot| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let two = |n: usize| (tools.corners[n], tools.corners[(n + 1) % count]);
    let inside = |n: &usize| {
        let (a, b) = two(*n);
        let sides = [
            cross(tools.middle, a, at),
            cross(a, b, at),
            cross(b, tools.middle, at),
        ];
        sides.iter().all(|n| *n >= 0.0) || sides.iter().all(|n| *n <= 0.0)
    };
    let to = |n: &usize| {
        let (a, b) = two(*n);
        distance(nearest(at, a, b).0, at)
    };
    let own = (0..count)
        .find(inside)
        .or_else(|| (0..count).min_by(|a, b| to(a).total_cmp(&to(b))))
        .unwrap_or(0);
    let (a, b) = two(own);
    let seed = hash(tools.piece.seed ^ own as u64);
    let half = mix(a, b, 0.5);
    let far = distance(half, tools.middle).max(1e-3);
    let lean = 0.45 + 0.35 * share(seed);
    let slope = [0, 1].map(|n| (half[n] - tools.middle[n]) / far * lean);
    let tone = (share(hash(seed)) - 0.5) * 0.35;
    (Surface { slope, tone }, seed)
}

fn bevel(radius: f32, u: f32) -> f32 {
    (radius * 0.30).clamp(1.2 * u, 6.5 * u)
}

/// Hammered plate: a slanted border and a nearly flat middle, with clean edges between them.
fn metal(edge: Edge, radius: f32, u: f32) -> Surface {
    let border = bevel(radius, u);
    let lean = if edge.depth < border {
        0.92 - 0.25 * edge.depth / border
    } else {
        0.34 * (1.0 - (edge.depth - border) / (radius * 1.7)).max(0.0)
    };
    Surface {
        slope: edge.out.map(|n| n * lean),
        tone: 0.0,
    }
}

/// A soft body, highest in the middle.
fn round(edge: Edge, radius: f32, strong: f32) -> Surface {
    let lean = (1.0 - edge.depth / (radius * 1.15)).max(0.0) * strong;
    Surface {
        slope: edge.out.map(|n| n * lean),
        tone: 0.0,
    }
}

/// Three times the mean of the places around: close to a soft lens.
fn soften(from: &[Tint], width: usize, reach: usize) -> Vec<Tint> {
    let mut now = from.to_vec();
    let height = from.len() / width;
    let reach = reach.max(1);
    let run = |now: &[Tint], lines: usize, long: usize, step: usize, next: usize| {
        let mut new = vec![[0.0; 3]; now.len()];
        for line in 0..lines {
            let at = |n: usize| line * next + n * step;
            let mut sum = [0.0_f64; 3];
            let add = |place: usize, sign: f64, sum: &mut [f64; 3]| {
                for k in 0..3 {
                    sum[k] += f64::from(now[place][k]) * sign;
                }
            };
            for n in 0..reach.min(long) {
                add(at(n), 1.0, &mut sum);
            }
            for n in 0..long {
                if n + reach < long {
                    add(at(n + reach), 1.0, &mut sum);
                }
                if n > reach {
                    add(at(n - reach - 1), -1.0, &mut sum);
                }
                new[at(n)] = sum.map(|all| (all / (2 * reach + 1) as f64) as f32);
            }
        }
        new
    };
    for _ in 0..3 {
        now = run(&now, height, width, 1, width);
        now = run(&now, width, height, width, 1);
    }
    now
}
