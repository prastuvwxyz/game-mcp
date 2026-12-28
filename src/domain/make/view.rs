//! A picture of a model without a browser or an engine, to see at once what a recipe gave.

use super::{
    Clip, Drawn, Made, Piece, Point, dot,
    glb::screen,
    minus,
    recipe::Wave,
    vector::{apply, cross, length, rotation, unit},
};

/// Side of one view in pixels.
const SIDE: usize = 384;
/// Each pixel is drawn this many times in both directions, for smooth edges.
const FINE: usize = 2;
const GREY: Point = [0.16, 0.17, 0.19];
/// Where the camera stands, in degrees around the model: front, half, side, back.
const AROUND: [f32; 4] = [0.0, 40.0, 90.0, 180.0];
/// How far the camera looks down, in degrees.
const TILT: f32 = 14.0;
/// Moments of a clip, as shares of it.
const MOMENTS: [f32; 4] = [0.0, 0.25, 0.5, 0.75];
/// The same for one that ends in another pose than it began.
const TO_THE_END: [f32; 4] = [0.0, 0.4, 0.7, 1.0];

/// The colour of the light from behind.
const RIM: Point = [0.75, 0.9, 1.25];
/// A picture for a bag or a shop is drawn finer: it is looked at for long.
const FINEST: usize = 4;

/// How to take the picture of one thing.
#[derive(Debug, Clone, Copy)]
pub struct Shot {
    /// Side in pixels.
    pub size: usize,
    /// Around, down and sideways, in degrees.
    pub turn: [f32; 3],
    /// A dark line around it, as a share of the side. 0 is none.
    pub line: f32,
}

/// One picture of the thing alone, as large as fits, with nothing behind it.
pub fn shot(made: &Made, shot: Shot) -> Drawn {
    let pose = posed(made, None);
    let mut stand = Stand::new(shot.turn);
    let points = || {
        pose.iter()
            .flat_map(|(points, _)| points)
            .map(|p| stand.seen(*p))
    };
    let ends = [0, 1, 2].map(|k| {
        points().fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), p| {
            (low.min(p[k]), high.max(p[k]))
        })
    });
    // The middle of what is seen, turned back into the model.
    let centre = ends.map(|(low, high)| (low + high) / 2.0);
    let middle = stand.turn.iter().rev().fold(centre, |p, turn| {
        [0, 1, 2].map(|k| (0..3).map(|i| turn[i][k] * p[i]).sum())
    });
    let wide = ends[..2]
        .iter()
        .map(|(low, high)| high - low)
        .fold(1e-6, f32::max);
    // Room for the line, and one pixel of air.
    let room = 1.0 - 2.0 * shot.line - 2.0 / shot.size as f32;
    stand.middle = middle;
    stand.far = wide / 2.0 * 0.94 / room;
    stand.rim = 0.9;

    let side = shot.size * FINEST;
    let (light, depth) = lit(made, &pose, &stand, side);
    let is_thing = |x: usize, y: usize| depth[y * side + x].is_finite();
    let near = near(side, (shot.line * side as f32) as usize, is_thing);
    let mut pixels = Vec::with_capacity(shot.size * shot.size * 4);
    for i in 0..shot.size * shot.size {
        let (left, top) = (i % shot.size * FINEST, i / shot.size * FINEST);
        let (mut colour, mut covered) = ([0.0; 3], 0.0);
        for f in 0..FINEST * FINEST {
            let (x, y) = (left + f % FINEST, top + f / FINEST);
            if is_thing(x, y) {
                colour = [0, 1, 2].map(|k| colour[k] + light[y * side + x][k].min(1.0));
            } else if !near[y * side + x] {
                continue;
            } else {
                colour = [0, 1, 2].map(|k| colour[k] + LINE[k]);
            }
            covered += 1.0;
        }
        let each = f32::max(covered, 1.0);
        pixels.extend(colour.map(|n| (screen(n / each).clamp(0.0, 1.0) * 255.0) as u8));
        pixels.push((covered / (FINEST * FINEST) as f32 * 255.0) as u8);
    }
    Drawn {
        width: shot.size as u32,
        height: shot.size as u32,
        pixels,
    }
}

/// What a metal mirrors in a studio: a large lamp above left, a narrow one at the right, a dark floor. Without the hard
/// change from bright to dark a metal looks like grey clay.
fn studio(n: Point) -> f32 {
    let mirrored = [
        2.0 * n[2] * n[0],
        2.0 * n[2] * n[1],
        2.0 * n[2] * n[2] - 1.0,
    ];
    let soft = |from: f32, to: f32, v: f32| {
        let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let sky = soft(-0.05, 0.12, mirrored[1]);
    let lamp = soft(0.45, 0.6, mirrored[1] - 0.45 * mirrored[0]);
    let strip = soft(0.72, 0.8, mirrored[0]) * soft(0.99, 0.93, mirrored[0]);
    0.12 + 0.62 * sky + 1.3 * lamp + 0.9 * strip
}

/// The colour of the line around a thing: nearly black, a little blue.
const LINE: Point = [0.006, 0.006, 0.014];

/// Which pixels are at most so far from the thing.
fn near(side: usize, reach: usize, is_thing: impl Fn(usize, usize) -> bool) -> Vec<bool> {
    let mut near = vec![false; side * side];
    if reach == 0 {
        return near;
    }
    // Half the width of a circle at each height.
    let half: Vec<usize> = (0..=reach)
        .map(|y| ((reach * reach - y * y) as f32).sqrt() as usize)
        .collect();
    for (y, x) in (0..side).flat_map(|y| (0..side).map(move |x| (y, x))) {
        let inside = x > 0
            && x + 1 < side
            && y > 0
            && y + 1 < side
            && is_thing(x - 1, y)
            && is_thing(x + 1, y)
            && is_thing(x, y - 1)
            && is_thing(x, y + 1);
        if !is_thing(x, y) || inside {
            continue;
        }
        for row in y.saturating_sub(reach)..(y + reach + 1).min(side) {
            let wide = half[row.abs_diff(y)];
            near[row * side + x.saturating_sub(wide)..row * side + (x + wide + 1).min(side)]
                .fill(true);
        }
    }
    near
}

/// Corners of a piece at one moment: points and normals.
type Posed = Vec<(Vec<Point>, Vec<Point>)>;

/// A terrain from above, as a map, and from three sides.
pub fn land(made: &Made) -> Drawn {
    let rest = posed(made, None);
    let views = [(0.0, 90.0), (0.0, 38.0), (120.0, 38.0), (240.0, 38.0)];
    sheet(
        made,
        &views.map(|(around, tilt)| (rest.clone(), around, tilt)),
    )
}

pub fn draw(made: &Made) -> Drawn {
    let rest = posed(made, None);
    let mut views: Vec<_> = AROUND.map(|a| (rest.clone(), a, TILT)).into();
    for (_, clip) in &made.clips {
        let moments = if clip.has(Wave::Stay) {
            TO_THE_END
        } else {
            MOMENTS
        };
        views.extend(moments.map(|t| (posed(made, Some((clip, t))), 40.0, TILT)));
    }
    sheet(made, &views)
}

/// Four views in each row.
fn sheet(made: &Made, views: &[(Posed, f32, f32)]) -> Drawn {
    // One frame for all views, or a jump would not be seen.
    let all = || {
        views
            .iter()
            .flat_map(|(pose, ..)| pose.iter().flat_map(|(points, _)| points))
    };
    let edge = |pick: fn(f32, f32) -> f32, from: f32| {
        [0, 1, 2].map(|k| all().map(|p| p[k]).fold(from, pick))
    };
    let (low, high) = (
        edge(f32::min, f32::INFINITY),
        edge(f32::max, f32::NEG_INFINITY),
    );
    let middle = [0, 1, 2].map(|k| (low[k] + high[k]) / 2.0);
    let far = all()
        .map(|p| length(minus(*p, middle)))
        .fold(1e-6, f32::max);

    let rows = views.len() / 4;
    let (width, height) = (SIDE * 4, SIDE * rows);
    let mut pixels = vec![255; width * height * 4];
    for (index, (pose, around, tilt)) in views.iter().enumerate() {
        let view = one(made, pose, [*around, *tilt], middle, far);
        let (left, top) = (index % 4 * SIDE, index / 4 * SIDE);
        for y in 0..SIDE {
            for x in 0..SIDE {
                let to = ((top + y) * width + left + x) * 4;
                for k in 0..3 {
                    pixels[to + k] = (screen(view[y * SIDE + x][k]).clamp(0.0, 1.0) * 255.0) as u8;
                }
            }
        }
    }
    Drawn {
        width: width as u32,
        height: height as u32,
        pixels,
    }
}

fn posed(made: &Made, moment: Option<(&Clip, f32)>) -> Posed {
    let Some((clip, time)) = moment else {
        let rest = |p: &Piece| (p.points.clone(), p.normals.clone());
        return made.pieces.iter().map(rest).collect();
    };
    let poses: Vec<_> = made
        .bones
        .iter()
        .map(|bone| bone.pose(clip, time))
        .map(|pose| (pose, rotation(pose.turn)))
        .collect();
    // The bone's own move first, then the ones it hangs on.
    let carried = |bone: usize, mut p: Point, mut n: Point| {
        let mut next = Some(bone);
        while let Some(index) = next {
            let (bone, (pose, turn)) = (&made.bones[index], &poses[index]);
            let own = minus(p, bone.pivot);
            let own = apply(turn, [0, 1, 2].map(|k| own[k] * pose.stretch[k]));
            p = [0, 1, 2].map(|k| own[k] + bone.pivot[k] + pose.shift[k]);
            n = unit(apply(turn, [0, 1, 2].map(|k| n[k] / pose.stretch[k])));
            next = bone.parent;
        }
        (p, n)
    };
    made.pieces
        .iter()
        .map(|piece| {
            piece
                .points
                .iter()
                .zip(&piece.normals)
                .zip(&piece.skins)
                .map(|((p, n), skin)| {
                    let [a, b] = skin.bones.map(|bone| carried(bone, *p, *n));
                    let mix =
                        |a: Point, b: Point| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * skin.share);
                    (mix(a.0, b.0), unit(mix(a.1, b.1)))
                })
                .unzip()
        })
        .collect()
}

/// How a model stands before the camera, in degrees, with the middle and the half width of what is shown.
struct Stand {
    turn: [[Point; 3]; 3],
    middle: Point,
    far: f32,
    /// A cold light from behind along the edges, as in a studio.
    rim: f32,
}

impl Stand {
    /// Turns the model instead of the camera, then looks a little down on it.
    fn new([around, tilt, roll]: [f32; 3]) -> Self {
        Self {
            turn: [[0.0, -around, 0.0], [tilt, 0.0, 0.0], [0.0, 0.0, roll]].map(rotation),
            middle: [0.0; 3],
            far: 1.0,
            rim: 0.0,
        }
    }

    fn seen(&self, p: Point) -> Point {
        self.turn.iter().fold(p, |p, turn| apply(turn, p))
    }
}

/// The light in each pixel of a square, and how near it is; minus infinity where nothing is.
fn lit(made: &Made, pose: &Posed, stand: &Stand, side: usize) -> (Vec<Point>, Vec<f32>) {
    let (seen, middle) = (|p: Point| stand.seen(p), stand.middle);
    let scale = side as f32 * 0.47 / stand.far;
    let mut depth = vec![f32::NEG_INFINITY; side * side];
    let mut light = vec![GREY.map(|n| n * n); side * side];
    let key = unit([-0.45, 0.75, 0.6]);
    let half = unit([key[0], key[1], key[2] + 1.0]);
    for (piece, (points, normals)) in made.pieces.iter().zip(pose) {
        let points: Vec<_> = points
            .iter()
            .map(|p| {
                let p = seen(minus(*p, middle));
                let centre = side as f32 / 2.0;
                [centre + p[0] * scale, centre - p[1] * scale, p[2] * scale]
            })
            .collect();
        let normals: Vec<_> = normals.iter().map(|n| seen(*n)).collect();
        for triangle in &piece.triangles {
            let corner = triangle.map(|i| i as usize);
            let [a, b, c] = corner.map(|i| points[i]);
            let area = cross(minus(b, a), minus(c, a))[2];
            // y points down here, so the front has the other sign. The back is not drawn, as in a game.
            if area >= 0.0 {
                continue;
            }
            let edge = |k: usize| {
                let (low, high) = (a[k].min(b[k]).min(c[k]), a[k].max(b[k]).max(c[k]));
                low.max(0.0) as usize..=(high.max(0.0) as usize).min(side - 1)
            };
            for y in edge(1) {
                for x in edge(0) {
                    let p = [x as f32 + 0.5, y as f32 + 0.5, 0.0];
                    let part = |a: Point, b: Point| cross(minus(b, a), minus(p, a))[2] / area;
                    let share = [part(b, c), part(c, a), part(a, b)];
                    if share.iter().any(|n| *n < 0.0) {
                        continue;
                    }
                    let mix = |all: [Point; 3]| {
                        [0, 1, 2].map(|k| (0..3).map(|i| all[i][k] * share[i]).sum::<f32>())
                    };
                    let z = mix([a, b, c])[2];
                    let at = y * side + x;
                    if z <= depth[at] {
                        continue;
                    }
                    depth[at] = z;
                    let n = unit(mix(corner.map(|i| normals[i])));
                    let colour = mix(corner.map(|i| piece.colours[i]));
                    let finish = piece.finish;
                    let sun = dot(n, key).max(0.0) * 1.15;
                    let sky = 0.32 + 0.22 * n[1] + 0.12 * n[0].abs();
                    let shine = dot(n, half)
                        .max(0.0)
                        .powf(4.0 + 120.0 * (1.0 - finish.rough).powi(2))
                        * (1.0 - finish.rough);
                    // A metal shows the sky and the ground instead of its own soft light.
                    let mirror = if stand.rim > 0.0 {
                        studio(n)
                    } else {
                        0.15 + 1.1 * (n[1] * 2.2 + 0.4).clamp(0.0, 1.0)
                    };
                    let edge = (1.0 - n[2].max(0.0)).powi(3)
                        * (0.35 + 0.65 * (n[0] * 0.8 + n[1] * 0.5).max(0.0));
                    light[at] = [0, 1, 2].map(|k| {
                        let soft = colour[k] * (sun + sky) * (1.0 - 0.75 * finish.metal);
                        let hard = colour[k] * mirror * finish.metal * 0.75;
                        let spot = shine * (0.5 + finish.metal * colour[k] * 1.5);
                        soft + hard + spot + finish.glow[k] + edge * stand.rim * RIM[k]
                    });
                }
            }
        }
    }
    (light, depth)
}

/// Light in each pixel of one view.
fn one(made: &Made, pose: &Posed, [around, tilt]: [f32; 2], middle: Point, far: f32) -> Vec<Point> {
    let side = SIDE * FINE;
    let stand = Stand {
        middle,
        far,
        ..Stand::new([around, tilt, 0.0])
    };
    let (light, _) = lit(made, pose, &stand, side);
    (0..SIDE * SIDE)
        .map(|i| {
            let (x, y) = (i % SIDE * FINE, i / SIDE * FINE);
            let sum = (0..FINE * FINE).fold([0.0; 3], |sum, f| {
                let one = light[(y + f / FINE) * side + x + f % FINE];
                // Cut first, or one bright spot fills the whole pixel.
                [0, 1, 2].map(|k| sum[k] + one[k].min(1.0))
            });
            sum.map(|n| n / (FINE * FINE) as f32)
        })
        .collect()
}
