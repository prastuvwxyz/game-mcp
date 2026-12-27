//! Turns the shapes of one frame into a picture: line, light, shadow, wear, fire.

use super::{
    Spot,
    outline::{Around, Edge, Outline, STEPS, bounds, distance, mix, nearest},
    pose::{Chain, Place, Pose},
    recipe::{Bone, Recipe, Shape, Side, Stuff},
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
enum Way<'a> {
    Stiff(Place),
    Soft { chain: &'a Chain, ends: [Spot; 2] },
}

impl Way<'_> {
    fn apply(&self, at: Spot) -> Spot {
        match self {
            Self::Stiff(place) => place.apply(at),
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
    shape: &'a Shape,
    way: Way<'a>,
    outline: Outline,
    far: bool,
    order: i32,
    seed: u64,
    radius: f32,
    grain: Spot,
}

/// All shapes of one frame, from the back to the front.
pub struct Scene<'a> {
    pieces: Vec<Piece<'a>>,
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

impl<'a> Scene<'a> {
    pub fn new(recipe: &'a Recipe, pose: &'a Pose) -> Self {
        let mut pieces = Vec::new();
        for (number, part) in recipe.parts.iter().enumerate() {
            for side in [Side::Far, Side::Near] {
                if !part.is_on(side) {
                    continue;
                }
                let far = side == Side::Far;
                let place = if part.behind {
                    -1000
                } else {
                    part.above
                        .map_or(order(part.on, far), |bone| order(bone, far))
                };
                for (count, shape) in part.shapes.iter().enumerate() {
                    let way = match (part.cloth, pose.cloth(number)) {
                        (Some(ends), Some(chain)) => Way::Soft { chain, ends },
                        _ => Way::Stiff(pose.place(number, part, side)),
                    };
                    let rest = Outline::of(&shape.points);
                    pieces.push(Piece {
                        outline: Outline {
                            line: rest.line.iter().map(|at| way.apply(*at)).collect(),
                        },
                        radius: rest.radius(),
                        grain: rest.grain(),
                        shape,
                        way,
                        far,
                        // A part above a bone comes after it.
                        order: place * 2 + i32::from(part.above.is_some()),
                        seed: hash((number * 64 + count) as u64),
                    });
                }
            }
        }
        // Stable: what comes later in the recipe is in front.
        pieces.sort_by_key(|piece| piece.order);
        Self { pieces }
    }

    /// Low and high corner of every shape.
    pub fn corners(&self) -> impl Iterator<Item = Spot> {
        self.pieces.iter().flat_map(|piece| piece.outline.bounds())
    }

    /// Its highest and its lowest place, without what waves or is held.
    pub fn span(&self) -> Spot {
        let body = self
            .pieces
            .iter()
            .filter(|piece| {
                matches!(piece.way, Way::Stiff(_)) && piece.order != order(Bone::Weapon, false) * 2
            })
            .flat_map(|piece| piece.outline.bounds());
        let [low, high] = bounds(body);
        [low[1], high[1]]
    }

    /// 4 bytes for each pixel. `from` is the low corner of the frame, in pixels.
    pub fn paint(
        &self,
        recipe: &Recipe,
        from: Spot,
        scale: f32,
        [width, height]: [usize; 2],
    ) -> Vec<u8> {
        let far = recipe.light[0].hypot(recipe.light[1]);
        let mut canvas = Canvas {
            width: width * FINE,
            height: height * FINE,
            from,
            scale,
            unit: self.unit(scale),
            light: recipe.light.map(|n| n / far),
            colour: vec![[0.0; 4]; width * height * FINE * FINE],
            fire: vec![[0.0; 3]; width * height * FINE * FINE],
        };
        for piece in &self.pieces {
            canvas.piece(recipe, piece);
        }
        canvas.shine();
        canvas.finish()
    }

    /// One pixel of a figure 400 high.
    fn unit(&self, scale: f32) -> f32 {
        let [top, ground] = self.span();
        (ground - top) * scale / 400.0
    }
}

struct Canvas {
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
    fn of(kind: Stuff, base: Tint, far: bool) -> Self {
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
        if far {
            let away = |tone: Tint| blend(times(tone, 0.72), [0.09, 0.09, 0.14], 0.20);
            ramp.stops = ramp.stops.map(away);
            ramp.shine = away(ramp.shine);
        }
        ramp
    }

    /// Steps with clean borders, over a soft change: a painted look with depth.
    fn at(&self, tone: f32, soft: f32) -> Tint {
        const BORDERS: [f32; 4] = [-0.50, -0.10, 0.36, 0.78];
        let mut steps = self.stops[0];
        let mut even = self.stops[0];
        for (n, border) in BORDERS.iter().enumerate() {
            steps = blend(
                steps,
                self.stops[n + 1],
                smooth(border - soft, border + soft, tone),
            );
            even = blend(
                even,
                self.stops[n + 1],
                ((tone - border) / 0.44 + 0.5).clamp(0.0, 1.0),
            );
        }
        blend(steps, even, 0.5)
    }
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
    folds: Vec<[Spot; 2]>,
    lines: Vec<Vec<Spot>>,
    studs: Vec<Spot>,
    trim: Option<(Ramp, Vec<Spot>, f32)>,
    scratches: Vec<[Spot; 2]>,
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
                Ramp::of(made.kind, tint(&made.colour), piece.far),
                along,
                trim.width * self.scale,
            )
        });
        let radius = piece.radius * self.scale;
        // Scratches lie on the drawing of the recipe, so they move with the thing.
        let mut dice = Dice::new(piece.seed, 7);
        let [low, high] = Outline::of(&shape.points).bounds();
        let count = if material.kind == Stuff::Metal {
            (radius / self.unit * material.wear * 0.5) as usize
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
        Tools {
            ramp: Ramp::of(material.kind, tint(&material.colour), piece.far),
            kind: material.kind,
            wear: material.wear,
            fire: match material.kind {
                Stuff::Glow => Some(tint(&material.colour)),
                _ => material.cracks.as_deref().map(tint),
            },
            radius,
            ridge: shape.ridge.map(show_two),
            folds: shape.folds.iter().copied().map(show_two).collect(),
            lines: shape
                .lines
                .iter()
                .map(|line| line.iter().copied().map(show).collect())
                .collect(),
            studs: shape.studs.iter().copied().map(show).collect(),
            trim,
            scratches,
            outline,
            piece,
        }
    }

    fn piece(&mut self, recipe: &Recipe, piece: &Piece) {
        let tools = self.tools(recipe, piece);
        let u = self.unit;
        let [low, high] = tools.outline.bounds();
        let around = 9.0 * u + recipe.line * u;
        let span = |n: usize, most: usize| {
            let from = ((low[n] - around) * FINE as f32).max(0.0) as usize;
            let to = ((high[n] + around) * FINE as f32).max(0.0) as usize;
            from.min(most)..to.min(most)
        };
        let away = self.light.map(|n| n * 4.2 * u);
        let reach = SQUARE as f32 / FINE as f32 * 0.71;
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
                for y in top..(top + SQUARE).min(self.height) {
                    for x in left..(left + SQUARE).min(self.width) {
                        self.pixel_of(recipe, &tools, [x, y], &near, &lit);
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
        near: &Around,
        lit: &Around,
    ) {
        let u = self.unit;
        let glows = tools.kind == Stuff::Glow;
        let away = self.light.map(|n| n * 4.2 * u);
        let at = [x, y].map(|n| (n as f32 + 0.5) / FINE as f32);
        let edge = near.edge(at);
        let place = y * self.width + x;
        let under = self.colour[place][3];
        if !glows && under > 0.02 && edge.depth < u {
            // The shape is between the light and what lies under it.
            let shade = lit.edge([at[0] + away[0], at[1] + away[1]]).depth;
            let shade = smooth(-3.6 * u, 2.4 * u, shade) * 0.62;
            let close = smooth(-5.0 * u, 0.0, edge.depth) * 0.22;
            let keep = (1.0 - shade) * (1.0 - close);
            for n in 0..3 {
                self.colour[place][n] *= keep;
                self.fire[place][n] *= 1.0 - shade;
            }
        }
        // Thin inside the figure, wide around it.
        let line = recipe.line * u * if under > 0.5 { 0.55 } else { 1.0 };
        let whole = ((edge.depth + line) * FINE as f32 + 0.5).clamp(0.0, 1.0);
        if whole <= 0.0 {
            return;
        }
        let cover = (edge.depth * FINE as f32 + 0.5).clamp(0.0, 1.0);
        let ink = if glows {
            times(tools.ramp.stops[2], 0.45)
        } else {
            blend(times(tools.ramp.stops[0], 0.42), NIGHT, 0.35)
        };
        let (tone, fire) = if cover > 0.0 {
            self.surface(tools, at, edge)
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

    /// The colour of a pixel inside a shape, and the light it gives.
    fn surface(&self, tools: &Tools, at: Spot, edge: Edge) -> (Tint, Tint) {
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
            let hot = smooth(0.0, tools.radius * 0.8, edge.depth);
            let tone = blend(base, [1.0, 0.95, 0.74], hot * 0.85);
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
                        let light = blend(base, [1.0, 0.93, 0.62], core);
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
        if let Some([a, b]) = tools.ridge {
            let long = distance(a, b).max(1e-6);
            let way = [0, 1].map(|n| (b[n] - a[n]) / long);
            let side = way[0] * (at[1] - a[1]) - way[1] * (at[0] - a[0]);
            let lean = 0.40 * smooth(0.0, 0.7 * u, side.abs()) * side.signum();
            face.slope[0] -= way[1] * lean;
            face.slope[1] += way[0] * lean;
        }

        let light = self.lit(&face);
        let soft = match tools.kind {
            Stuff::Metal | Stuff::Stone => 0.035,
            Stuff::Hair => 0.06,
            _ => 0.10,
        };
        let mut tone = tools.ramp.at(light, soft);
        let shine = self.shine_at(&face);
        let gloss = match tools.kind {
            Stuff::Metal => 0.75,
            Stuff::Hair => 0.25,
            Stuff::Leather => 0.18,
            _ => 0.05,
        };
        tone = blend(tone, tools.ramp.shine, shine * gloss);
        // Light from the sky comes back from the ground, on the side the lamp does not reach.
        let back = (-dot(face.slope, self.light)).max(0.0);
        tone = blend(
            tone,
            SKY,
            (back * 0.22).min(0.2) * if piece.far { 0.4 } else { 1.0 },
        );

        if tools.kind == Stuff::Metal {
            tone = self.worked(tools, at, edge, own, tone);
        } else if tools.kind != Stuff::Skin {
            // A thin edge of light, where the thing turns to the lamp.
            let lit = smooth(0.25, 0.7, dot(edge.out, self.light));
            let band = smooth(0.2 * u, 0.6 * u, edge.depth) * smooth(1.9 * u, 1.2 * u, edge.depth);
            tone = blend(tone, tools.ramp.stops[4], lit * band * 0.55);
        }
        let mut tone = times(tone, 1.0 - dark.min(0.85));
        if let Some((colour, share)) = hot {
            tone = blend(tone, colour, share);
            tone = [0, 1, 2].map(|n| tone[n] + fire[n] * 0.45);
        }
        self.cut(tools, at, &mut tone);
        self.studs(tools, at, &mut tone);
        self.trim(tools, at, edge, own, &mut tone, &mut fire);
        (tone.map(|n| n.clamp(0.0, 1.0)), fire)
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
        for [a, b] in &tools.folds {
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
        if wide > 8.0 {
            let border = bevel(tools.radius, u) + 1.2 * u;
            let off = edge.depth - border;
            let deep = smooth(0.75 * u, 0.3 * u, off.abs());
            tone = times(tone, 1.0 - deep * 0.42);
            let far = off - 0.95 * u * dot(edge.out, self.light).signum();
            let lip = smooth(0.6 * u, 0.2 * u, far.abs());
            tone = blend(tone, tools.ramp.stops[4], lip * 0.22);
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
        let u = self.unit;
        for line in &tools.lines {
            let (mut best, mut near) = (f32::MAX, at);
            for two in line.windows(2) {
                let (spot, _) = nearest(at, two[0], two[1]);
                let off = distance(spot, at);
                if off < best {
                    (best, near) = (off, spot);
                }
            }
            let by = [at[0] - near[0], at[1] - near[1]];
            // The wall of the cut that looks to the lamp.
            let lip = smooth(1.7 * u, 1.0 * u, best) * f32::from(dot(by, self.light) < 0.0);
            *tone = blend(*tone, tools.ramp.stops[4], lip * 0.45);
            *tone = blend(
                *tone,
                times(tools.ramp.stops[0], 0.6),
                smooth(0.95 * u, 0.45 * u, best) * 0.9,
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
                tools.ramp.at(self.lit(&face), 0.05),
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
        *tone = times(*tone, 1.0 - smooth(wide + 3.6 * u, *wide, best) * 0.5);
        let x = best / wide;
        let lean = smooth(0.50, 0.12, x) - smooth(0.58, 0.95, x);
        let face = Surface {
            slope: out.map(|n| n * lean * 0.95),
            tone: (noise(tools.piece.seed ^ 11, own.map(|n| n / 4.5)) - 0.5) * 0.45,
        };
        let band = blend(
            ramp.at(self.lit(&face), 0.05),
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
            let air = near[place][0].max(near[place][1]).min(1.0) * 0.45 * (1.0 - cover);
            for n in 0..3 {
                // It never gets brighter than white.
                let own = colour[n];
                colour[n] = own
                    + (cover - own).max(0.0) * light[n].min(1.0) * 0.8
                    + light[n].min(1.0) * air;
            }
            colour[3] = cover + air;
        }
    }

    fn finish(&self) -> Vec<u8> {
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
        (0..small.len())
            .flat_map(|n| {
                let [r, g, b, cover] = sharp(n);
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
            })
            .collect()
    }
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
