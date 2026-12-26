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

/// Light in each pixel of one view.
fn one(made: &Made, pose: &Posed, [around, tilt]: [f32; 2], middle: Point, far: f32) -> Vec<Point> {
    let side = SIDE * FINE;
    // Turn the model instead of the camera, then look a little down on it.
    let (turn, tilt) = (rotation([0.0, -around, 0.0]), rotation([tilt, 0.0, 0.0]));
    let seen = |p: Point| apply(&tilt, apply(&turn, p));
    let scale = side as f32 * 0.47 / far;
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
                    let mirror = 0.15 + 1.1 * (n[1] * 2.2 + 0.4).clamp(0.0, 1.0);
                    light[at] = [0, 1, 2].map(|k| {
                        let soft = colour[k] * (sun + sky) * (1.0 - 0.75 * finish.metal);
                        let hard = colour[k] * mirror * finish.metal * 0.75;
                        let spot = shine * (0.5 + finish.metal * colour[k] * 1.5);
                        soft + hard + spot + finish.glow[k]
                    });
                }
            }
        }
    }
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
