//! Cuts one picture into parts that lie over each other, and gives each what is hidden behind the ones in front.

use std::collections::{HashMap, VecDeque};

use serde::Deserialize;

use super::{FINE, Fill, Grid, NONE, Shape, Spot, borders, bright, fills, shapes};
use crate::domain::figure::skeleton::{Dot, outline};

/// How far a part reaches on behind the one before it, in pixels of the picture.
const BEHIND: u16 = 48;
/// The colour of a drawn line.
const INK: [f32; 3] = [10.0, 7.0, 8.0];

/// How one part is cut out. From the back to the front.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Layer<'a> {
    /// Outlines around it. The one with none of them takes what the others leave; without the list it takes nothing.
    pub areas: Option<&'a [Vec<Spot>]>,
    pub under: &'a [Under],
    pub round: &'a [[f32; 3]],
}

/// What is hidden behind the parts in front, drawn below the part.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Under {
    /// It has the colour of this place of the picture.
    pub like: Spot,
    pub points: Vec<Dot>,
    /// The dark line around it, in pixels of the picture.
    #[serde(default)]
    pub line: f32,
}

impl Layer<'_> {
    /// Whether both have the same round joint.
    fn meets(&self, other: &Self) -> bool {
        let at = |own: &[f32; 3]| [own[0], own[1]];
        self.round
            .iter()
            .any(|own| other.round.iter().any(|two| at(two) == at(own)))
    }
}

impl Under {
    fn shapes(&self, grid: &Grid, labels: &[u32], fills: &HashMap<u32, (Fill, u32)>) -> Vec<Shape> {
        let [x, y] = self.like.map(|n| (n.max(0.0) * FINE as f32) as usize);
        let place = y.min(grid.tall - 1) * grid.wide + x.min(grid.wide - 1);
        let colour = fills
            .get(&labels[place])
            .map_or(INK, |(fill, _)| fill.at(self.like));
        let line = outline(&self.points);
        let mut all = Vec::with_capacity(2);
        if self.line > 0.0 {
            all.push(Shape::plain(wider(&line, self.line / 2.0), INK));
        }
        all.push(Shape::plain(wider(&line, -self.line / 2.0), colour));
        all
    }
}

/// An outline so much further out; less than 0 further in.
fn wider(line: &[Spot], by: f32) -> Vec<Spot> {
    let count = line.len();
    let twice: f32 = (0..count)
        .map(|n| {
            let (a, b) = (line[n], line[(n + 1) % count]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let by = by * twice.signum();
    let out = |a: Spot, b: Spot| {
        let way = [b[0] - a[0], b[1] - a[1]];
        let long = way[0].hypot(way[1]).max(1e-6);
        [way[1] / long, -way[0] / long]
    };
    (0..count)
        .map(|n| {
            let (a, at, b) = (
                line[(n + count - 1) % count],
                line[n],
                line[(n + 1) % count],
            );
            let (one, two) = (out(a, at), out(at, b));
            let sum = [one[0] + two[0], one[1] + two[1]];
            // At a sharp corner no further than twice as far.
            let square = (sum[0] * sum[0] + sum[1] * sum[1]).max(1.0);
            [0, 1].map(|k| at[k] + sum[k] * 2.0 / square * by)
        })
        .collect()
}

/// The shapes of each part.
pub(super) fn cut(grid: &Grid, labels: &[u32], layers: &[Layer]) -> Vec<Vec<Shape>> {
    let mut owners = owners(grid, labels, layers);
    let fills = fills(grid, labels);
    let thin = thin(grid, labels, &fills);
    let start = |label: usize| {
        let fill = fills.get(&(label as u32)).map(|(fill, _)| fill);
        let line = thin[label] && fill.is_some_and(|fill| bright(fill.colour) < 60.0);
        match (line, thin[label]) {
            (true, _) => Start::Never,
            (_, true) => Start::Late,
            _ => Start::Now,
        }
    };
    let starts: Vec<Start> = (0..thin.len()).map(start).collect();
    splinters(grid, labels, &mut owners);
    lines_forward(grid, labels, &mut owners, |label| {
        starts[label as usize] == Start::Never
    });
    let border = border(grid, labels);
    // How near the nearest part so far is to each place.
    let mut near = vec![u16::MAX; labels.len()];
    layers
        .iter()
        .enumerate()
        .map(|(n, layer)| {
            let mut own = if layer.under.is_empty() && layer.round.is_empty() {
                fill_in(grid, labels, &owners, n as u8, &starts, &border, &mut near)
            } else {
                let shown = labels.iter().zip(&owners);
                shown
                    .map(|(label, owner)| if *owner == n as u8 { *label } else { NONE })
                    .collect()
            };
            for [x, y, far] in layer.round {
                let joint = |two: &&Layer| two.round.iter().any(|two| [two[0], two[1]] == [*x, *y]);
                let share: Vec<bool> = layers.iter().map(|two| joint(&two)).collect();
                for (place, label) in labels.iter().enumerate() {
                    let at = [place % grid.wide, place / grid.wide];
                    let [dx, dy] =
                        [(0, x), (1, y)].map(|(k, mid)| (at[k] as f32 + 0.5) / FINE as f32 - mid);
                    if share[owners[place] as usize] && dx * dx + dy * dy <= far * far {
                        own[place] = *label;
                    }
                }
            }
            let under = layer.under.iter();
            let mut all: Vec<Shape> = under
                .flat_map(|under| under.shapes(grid, labels, &fills))
                .collect();
            all.extend(shapes(grid, &own, &fills));
            all
        })
        .collect()
}

/// The part of each place. An area that lies almost whole in one part goes there whole: so the cut follows the lines.
fn owners(grid: &Grid, labels: &[u32], parts: &[Layer]) -> Vec<u8> {
    let rest = parts
        .iter()
        .position(|part| part.areas.is_some_and(<[_]>::is_empty));
    let mut owners = vec![rest.unwrap_or(0) as u8; labels.len()];
    // The later ones lie in front.
    for (n, part) in parts.iter().enumerate() {
        for area in part.areas.into_iter().flatten() {
            grid.inside(area, |span| owners[span].fill(n as u8));
        }
    }
    let mut shares: HashMap<u32, Vec<u32>> = HashMap::new();
    for (label, owner) in labels.iter().zip(&owners) {
        if *label != NONE {
            shares.entry(*label).or_insert_with(|| vec![0; parts.len()])[*owner as usize] += 1;
        }
    }
    let whole: HashMap<u32, u8> = shares
        .into_iter()
        .filter_map(|(label, shares)| {
            let all: u32 = shares.iter().sum();
            let (owner, most) = shares.iter().enumerate().max_by_key(|(_, share)| **share)?;
            // Both sides of a round joint are cut there, whatever is drawn across it.
            let joined = |n: usize| n != owner && parts[n].meets(&parts[owner]);
            if (0..parts.len()).any(|n| shares[n] > 0 && joined(n)) {
                return None;
            }
            (most * 5 >= all * 4).then_some((label, owner as u8))
        })
        .collect();
    for (label, owner) in labels.iter().zip(&mut owners) {
        if let Some(whole) = whole.get(label) {
            *owner = *whole;
        }
    }
    owners
}

/// What two outlines leave between them, or cut off, goes to the part it touches most: else a gap opens there.
fn splinters(grid: &Grid, labels: &[u32], owners: &mut [u8]) {
    let mut seen = vec![false; labels.len()];
    for start in 0..labels.len() {
        if labels[start] == NONE || seen[start] {
            continue;
        }
        seen[start] = true;
        let own = owners[start];
        let (mut piece, mut done) = (vec![start], 0);
        let (mut around, mut touches) = (0_usize, [0_usize; 256]);
        while done < piece.len() {
            for near in grid.around(piece[done]) {
                match near {
                    Some(near) if labels[near] != NONE && owners[near] == own => {
                        if !seen[near] {
                            seen[near] = true;
                            piece.push(near);
                        }
                    }
                    Some(near) if labels[near] != NONE => {
                        around += 1;
                        touches[owners[near] as usize] += 1;
                    }
                    _ => around += 1,
                }
            }
            done += 1;
        }
        let small = piece.len() < 24 * 24 * FINE * FINE;
        let narrow = piece.len() * 2 < around * 9 * FINE;
        let most = (0..256).max_by_key(|part| touches[*part]).unwrap_or(0);
        if (small || narrow) && touches[most] * 3 > around {
            for n in piece {
                owners[n] = most as u8;
            }
        }
    }
}

/// The dark line between two parts goes with the one in front: it is the edge of that one. As far as a line is thick,
/// from what is no line: the line of the part behind stays whole where the two meet.
fn lines_forward(grid: &Grid, labels: &[u32], owners: &mut [u8], line: impl Fn(u32) -> bool) {
    let mut last: Vec<usize> = (0..labels.len())
        .filter(|n| labels[*n] != NONE && !line(labels[*n]))
        .collect();
    // The part that has reached a place, counted from 1.
    let mut reached = vec![0_u8; labels.len()];
    for n in &last {
        reached[*n] = owners[*n] + 1;
    }
    for _ in 0..4 * FINE {
        let next: Vec<(usize, u8)> = last
            .iter()
            .flat_map(|n| {
                let from = reached[*n];
                let around = grid.around(*n).into_iter().flatten();
                around.map(move |near| (near, from))
            })
            .filter(|(near, from)| {
                labels[*near] != NONE && line(labels[*near]) && reached[*near] < *from
            })
            .collect();
        for (near, from) in &next {
            reached[*near] = reached[*near].max(*from);
        }
        last = next.into_iter().map(|(near, _)| near).collect();
    }
    for (owner, reached) in owners.iter_mut().zip(reached) {
        *owner = (*owner).max(reached.saturating_sub(1));
    }
}

/// Areas that are only a line.
fn thin(grid: &Grid, labels: &[u32], fills: &HashMap<u32, (Fill, u32)>) -> Vec<bool> {
    let count = fills.keys().max().map_or(0, |most| *most as usize + 1);
    let mut around = vec![0_u32; count];
    for (two, long) in borders(grid, labels) {
        for label in two {
            // The background has no number to count for.
            if let Some(around) = around.get_mut(label) {
                *around += long;
            }
        }
    }
    let size = |label: usize| fills.get(&(label as u32)).map_or(0, |(_, size)| *size);
    (0..count)
        .map(|label| size(label) * 2 < around[label] * 5 * FINE as u32)
        .collect()
}

/// Steps from each place to the background, up to `BEHIND` pixels.
fn border(grid: &Grid, labels: &[u32]) -> Vec<u16> {
    let mut steps: Vec<u16> = labels
        .iter()
        .map(|label| if *label == NONE { 0 } else { u16::MAX })
        .collect();
    let mut next: VecDeque<usize> = (0..labels.len()).filter(|n| steps[*n] == 0).collect();
    while let Some(n) = next.pop_front() {
        if steps[n] >= BEHIND * FINE as u16 {
            continue;
        }
        for near in grid.around(n).into_iter().flatten() {
            if steps[near] == u16::MAX {
                steps[near] = steps[n] + 1;
                next.push_back(near);
            }
        }
    }
    steps
}

/// Whether what is hidden is filled in from an area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Start {
    Now,
    /// A narrow lock of hair, a trim: only where nothing wider is near.
    Late,
    /// A dark line.
    Never,
}

/// The areas of one part, and on behind the parts before it: each hidden place gets the nearest area that is no line.
/// Beside the background it gets narrow, or a cloth that swings shows the end of what was filled in.
fn fill_in(
    grid: &Grid,
    labels: &[u32],
    owners: &[u8],
    part: u8,
    starts: &[Start],
    border: &[u16],
    before: &mut [u16],
) -> Vec<u32> {
    let shown = |n: usize| labels[n] != NONE && owners[n] == part;
    let hidden = |n: usize| labels[n] != NONE && owners[n] > part;
    let mut own: Vec<u32> = (0..labels.len())
        .map(|n| if shown(n) { labels[n] } else { NONE })
        .collect();
    let mut steps = vec![u16::MAX; labels.len()];
    let mut nearest = own.clone();
    let from = |start: Start| {
        (0..labels.len()).filter(move |n| shown(*n) && starts[labels[*n] as usize] == start)
    };
    let mut next: VecDeque<usize> = from(Start::Now).collect();
    for n in &next {
        steps[*n] = 0;
    }
    let mut later = true;
    let most = BEHIND * FINE as u16;
    let late = 8 * FINE as u16;
    loop {
        if later && next.front().is_none_or(|n| steps[*n] >= late) {
            later = false;
            for n in from(Start::Late) {
                if steps[n] > late {
                    (steps[n], nearest[n]) = (late, labels[n]);
                    next.push_front(n);
                }
            }
        }
        let Some(n) = next.pop_front() else {
            break;
        };
        if steps[n] >= most {
            continue;
        }
        for near in grid.around(n).into_iter().flatten() {
            if steps[near] == u16::MAX && (shown(near) || hidden(near)) {
                steps[near] = steps[n] + 1;
                nearest[near] = nearest[n];
                next.push_back(near);
                let narrow = border[near] < 16 * FINE as u16
                    && steps[near] > border[near] * 2 + 6 * FINE as u16;
                // Between two legs a cape is seen, not more of a leg.
                if hidden(near) && !narrow && steps[near] <= before[near] {
                    own[near] = nearest[near];
                }
            }
        }
    }
    for ((before, steps), own) in before.iter_mut().zip(steps).zip(&own) {
        if *own != NONE {
            *before = steps.min(*before);
        }
    }
    own
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        effect::Drawn,
        trace::{
            Wish, areas,
            show::{bounds, places},
        },
    };

    /// A red arm of 20 by 100 pixels in the middle of a grey body of 60 by 120.
    fn read() -> (Grid, Vec<u32>) {
        let of = |x: u32, y: u32| match (x, y) {
            (40..60, 30..130) => [180, 40, 30, 255],
            (20..80, 20..140) => [110, 110, 130, 255],
            _ => [0, 0, 0, 0],
        };
        let picture = Drawn {
            width: 100,
            height: 160,
            pixels: (0..100 * 160).flat_map(|n| of(n % 100, n / 100)).collect(),
        };
        let wish = Wish {
            crop: None,
            detail: 6,
            background: false,
            without: Vec::new(),
            keep: Vec::new(),
        };
        areas(&picture, &wish).unwrap()
    }

    fn block([left, top, right, bottom]: [f32; 4]) -> Vec<Vec<Spot>> {
        vec![vec![
            [left, top],
            [right, top],
            [right, bottom],
            [left, bottom],
        ]]
    }

    #[test]
    fn both_sides_of_a_round_joint_go_on_around_it_and_take_nothing_of_the_body() {
        let (grid, labels) = read();
        let (upper, lower) = (
            block([40.0, 30.0, 60.0, 80.0]),
            block([40.0, 80.0, 60.0, 130.0]),
        );
        let round = [[50.0, 80.0, 14.0]];
        let arm = |areas| Layer {
            areas: Some(areas),
            round: &round,
            ..Layer::default()
        };
        let body = Layer {
            areas: Some(&[]),
            ..Layer::default()
        };
        let cut = cut(&grid, &labels, &[body, arm(&lower), arm(&upper)]);
        let [low, high] = bounds(places(&cut[1]));
        assert!((low[1] - 66.0).abs() < 1.5 && (high[1] - 130.0).abs() < 1.5);
        assert!(low[0] > 38.5 && high[0] < 61.5, "{low:?} {high:?}");
        let [low, high] = bounds(places(&cut[2]));
        assert!((low[1] - 30.0).abs() < 1.5 && (high[1] - 94.0).abs() < 1.5);
    }

    #[test]
    fn what_is_hidden_is_drawn_below_in_a_colour_of_the_picture_with_a_line_around_it() {
        let (grid, labels) = read();
        let sharp = |x: f32, y: f32| Dot {
            at: [x, y],
            sharp: true,
        };
        let under = [Under {
            like: [50.0, 60.0],
            points: vec![
                sharp(5.0, 50.0),
                sharp(95.0, 50.0),
                sharp(95.0, 90.0),
                sharp(5.0, 90.0),
            ],
            line: 4.0,
        }];
        let hidden = Layer {
            under: &under,
            ..Layer::default()
        };
        let body = Layer {
            areas: Some(&[]),
            ..Layer::default()
        };
        let cut = cut(&grid, &labels, &[hidden, body]);
        let [line, inside] = &cut[0][..] else {
            panic!("{} shapes", cut[0].len());
        };
        assert_eq!(line.fill.colour, INK);
        assert!(inside.fill.colour[0] > 150.0 && inside.fill.colour[1] < 70.0);
        let [low, high] = bounds(places(std::slice::from_ref(line)));
        assert!((low[0] - 3.0).abs() < 0.1 && (high[1] - 92.0).abs() < 0.1);
        // The curve has places close to a corner: less than half a pixel.
        let [low, high] = bounds(places(std::slice::from_ref(inside)));
        assert!(
            (low[0] - 7.0).abs() < 0.5 && (high[1] - 88.0).abs() < 0.5,
            "{low:?} {high:?}"
        );
    }
}
