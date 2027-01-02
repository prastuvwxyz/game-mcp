//! Traces a picture: areas of one colour become shapes with smooth edges, sharp at any size.

use std::{
    collections::{HashMap, HashSet},
    fmt::Write as _,
};

use anyhow::{Result, ensure};
use serde::Serialize;

use super::{cores::each, effect::Drawn};

pub mod cutout;
mod layers;
pub mod puppet;
pub mod show;

type Tint = [f32; 3];
type Spot = [f32; 2];

/// The picture is made this much larger first: a soft edge tells where the line runs between two pixels.
const FINE: usize = 3;
const NONE: u32 = u32::MAX;

/// What to trace.
#[derive(Debug, Clone)]
pub struct Wish {
    /// Left, top, width, height in pixels: one figure of a picture with more.
    pub crop: Option<[u32; 4]>,
    /// 1 to 10: how small a difference of colour still makes a shape.
    pub detail: u32,
    /// Keep what is behind the figure.
    pub background: bool,
    /// Places in the picture that do not belong to the figure, as its shadow on the ground: their areas go.
    pub without: Vec<[u32; 2]>,
    /// Places that stay, though they look like the background.
    pub keep: Vec<[u32; 2]>,
}

/// One area of the picture.
#[derive(Debug, Clone)]
struct Shape {
    /// Its edge, and the edges of its holes.
    edges: Vec<Vec<Spot>>,
    fill: Fill,
}

impl Shape {
    /// One colour inside of one outline.
    fn plain(line: Vec<Spot>, colour: Tint) -> Self {
        let middle = line.first().copied().unwrap_or_default();
        Self {
            edges: vec![line],
            fill: Fill {
                middle,
                colour,
                change: [[0.0; 2]; 3],
                ends: [middle, [middle[0], middle[1] + 1.0]],
                range: [colour; 2],
            },
        }
    }
}

/// A colour that changes evenly from one place to another.
#[derive(Debug, Clone, Copy)]
struct Fill {
    middle: Spot,
    colour: Tint,
    /// How much each colour changes for a pixel to the right, and one down.
    change: [Spot; 3],
    /// Two places on the line along which it changes most.
    ends: [Spot; 2],
    /// The darkest and the brightest of each colour that is there: a change must not go past them.
    range: [Tint; 2],
}

impl Fill {
    fn at(&self, at: Spot) -> Tint {
        let by = [at[0] - self.middle[0], at[1] - self.middle[1]];
        [0, 1, 2].map(|n| {
            let own = self.colour[n] + self.change[n][0] * by[0] + self.change[n][1] * by[1];
            own.clamp(self.range[0][n], self.range[1][n])
        })
    }
}

/// The shapes of a picture, in its pixels.
#[derive(Debug)]
pub struct Traced {
    pub width: f32,
    pub height: f32,
    shapes: Vec<Shape>,
}

/// What came out, for the one who asked.
#[derive(Debug, Serialize)]
pub struct Sheet {
    pub file: String,
    pub width: u32,
    pub height: u32,
    pub shapes: usize,
}

pub fn trace(picture: &Drawn, wish: &Wish) -> Result<Traced> {
    let (grid, labels) = areas(picture, wish)?;
    let shapes = shapes(&grid, &labels, &fills(&grid, &labels));
    ensure!(!shapes.is_empty(), "nothing is left without the background");
    Ok(Traced {
        width: (grid.wide / FINE) as f32,
        height: (grid.tall / FINE) as f32,
        shapes,
    })
}

/// The number of its area for each place of the picture, `NONE` for the background.
fn areas(picture: &Drawn, wish: &Wish) -> Result<(Grid, Vec<u32>)> {
    ensure!(
        (1..=10).contains(&wish.detail),
        "detail must be from 1 to 10"
    );
    let [left, top, width, height] = wish.crop.unwrap_or([0, 0, picture.width, picture.height]);
    ensure!(
        width >= 8
            && height >= 8
            && left
                .checked_add(width)
                .is_some_and(|end| end <= picture.width)
            && top
                .checked_add(height)
                .is_some_and(|end| end <= picture.height),
        "the part {width}x{height} at {left},{top} is not in a picture of {}x{}",
        picture.width,
        picture.height
    );
    let grid = Grid::of(picture, [left, top, width, height].map(|n| n as usize));
    let mut areas = Areas::grow(&grid, wish.detail);
    areas.absorb(&grid, (10 / wish.detail as usize).max(1) * FINE * FINE);
    let mut labels = areas.labels();
    blend(&grid, &mut labels, 15.0 / wish.detail as f32);
    let inside = |places: &[[u32; 2]]| -> Result<Vec<[usize; 2]>> {
        places
            .iter()
            .map(|[x, y]| {
                ensure!(
                    (left..left + width).contains(x) && (top..top + height).contains(y),
                    "the place {x},{y} is not in the part that is traced"
                );
                Ok([x - left, y - top].map(|n| n as usize * FINE + FINE / 2))
            })
            .collect()
    };
    let (without, keep) = (inside(&wish.without)?, inside(&wish.keep)?);
    clear(&grid, &mut labels, &without, &keep, wish.background)?;
    again(&grid, &mut labels, wish.detail);
    Ok((grid, labels))
}

struct Grid {
    wide: usize,
    tall: usize,
    colour: Vec<Tint>,
    /// The colours before the edges were made hard.
    first: Vec<Tint>,
    /// Nothing is painted here.
    clear: Vec<bool>,
}

impl Grid {
    fn of(picture: &Drawn, [left, top, width, height]: [usize; 4]) -> Self {
        let pixels = picture.pixels.as_chunks::<4>().0;
        let all = picture.width as usize;
        let at = |x: isize, y: isize| {
            let x = x.clamp(0, width as isize - 1) as usize + left;
            let y = y.clamp(0, height as isize - 1) as usize + top;
            pixels[y * all + x].map(f32::from)
        };
        let (wide, tall) = (width * FINE, height * FINE);
        let mut colour = Vec::with_capacity(wide * tall);
        let mut clear = Vec::with_capacity(wide * tall);
        // Catmull and Rom: it goes through the pixels, and keeps an edge steep.
        let weights = |t: f32| {
            [
                ((2.0 - t) * t - 1.0) * t / 2.0,
                ((3.0 * t - 5.0) * t * t + 2.0) / 2.0,
                ((4.0 - 3.0 * t) * t + 1.0) * t / 2.0,
                (t - 1.0) * t * t / 2.0,
            ]
        };
        for y in 0..tall {
            let v = (y as f32 + 0.5) / FINE as f32 - 0.5;
            let down = weights(v - v.floor());
            for x in 0..wide {
                let u = (x as f32 + 0.5) / FINE as f32 - 0.5;
                let along = weights(u - u.floor());
                let mut sum = [0.0; 4];
                for (j, down) in down.iter().enumerate() {
                    for (i, along) in along.iter().enumerate() {
                        let near = at(
                            u.floor() as isize + i as isize - 1,
                            v.floor() as isize + j as isize - 1,
                        );
                        for n in 0..4 {
                            sum[n] += near[n] * down * along;
                        }
                    }
                }
                colour.push([0, 1, 2].map(|n| sum[n].clamp(0.0, 255.0)));
                clear.push(sum[3] < 128.0);
            }
        }
        let mut grid = Self {
            wide,
            tall,
            first: colour.clone(),
            colour,
            clear,
        };
        // More of either makes the lines of an eye one spot.
        grid.follow();
        grid.sharpen();
        grid.sharpen();
        grid
    }

    /// The way of the lines at each place, of length 1; none where nothing changes.
    fn ways(&self) -> Vec<Spot> {
        let (wide, tall) = (self.wide, self.tall);
        let light: Vec<f32> = self.colour.iter().map(|tint| bright(*tint)).collect();
        let at = |x: usize, y: usize| light[y.min(tall - 1) * wide + x.min(wide - 1)];
        // How much it changes to the right and down, multiplied: signs do not cancel out when they are spread.
        let mut change: Vec<Tint> = each(wide * tall, |n| {
            let (x, y) = (n % wide, n / wide);
            let (left, up) = (x.saturating_sub(1), y.saturating_sub(1));
            let dx = at(x + 1, up) + 2.0 * at(x + 1, y) + at(x + 1, y + 1)
                - at(left, up)
                - 2.0 * at(left, y)
                - at(left, y + 1);
            let dy = at(left, y + 1) + 2.0 * at(x, y + 1) + at(x + 1, y + 1)
                - at(left, up)
                - 2.0 * at(x, up)
                - at(x + 1, up);
            [dx * dx, dy * dy, dx * dy]
        });
        for _ in 0..3 {
            for step in [1, wide] {
                let old = change.clone();
                for (n, change) in change.iter_mut().enumerate() {
                    let line = if step == 1 { n % wide } else { n / wide };
                    let last = if step == 1 { wide } else { tall } - 1;
                    let sides = [
                        if line > 1 { n - 2 * step } else { n },
                        if line > 0 { n - step } else { n },
                        n,
                        if line < last { n + step } else { n },
                        if line + 1 < last { n + 2 * step } else { n },
                    ];
                    *change = [0, 1, 2]
                        .map(|k| sides.iter().map(|side| old[*side][k]).sum::<f32>() / 5.0);
                }
            }
        }
        change
            .into_iter()
            .map(|[xx, yy, xy]| {
                if xx + yy < 4.0 {
                    return [0.0; 2];
                }
                // Across the steepest change.
                let turn = f32::atan2(2.0 * xy, xx - yy) / 2.0;
                [-turn.sin(), turn.cos()]
            })
            .collect()
    }

    /// Evens the colours along the lines, not across them: a line drawn in steps becomes one stroke.
    fn follow(&mut self) {
        let (wide, tall) = (self.wide, self.tall);
        let ways = self.ways();
        let place = |at: Spot| {
            let x = (at[0].round().max(0.0) as usize).min(wide - 1);
            let y = (at[1].round().max(0.0) as usize).min(tall - 1);
            y * wide + x
        };
        self.colour = each(wide * tall, |n| {
            let own = self.colour[n];
            if ways[n] == [0.0; 2] {
                return own;
            }
            let (mut sum, mut all) = (own, 1.0);
            for side in [1.0, -1.0] {
                let mut at = [(n % wide) as f32, (n / wide) as f32];
                let mut way = ways[n].map(|k| k * side);
                for step in 1..=3 * FINE {
                    at = [0, 1].map(|k| at[k] + way[k]);
                    let there = place(at);
                    let next = ways[there];
                    let along = next[0] * way[0] + next[1] * way[1];
                    // Where lines cross it stops.
                    if along.abs() < 0.6 {
                        break;
                    }
                    way = next.map(|k| k * along.signum());
                    let tint = self.colour[there];
                    let far = step as f32 / (3 * FINE) as f32;
                    let share = (1.0 - far * far) / (1.0 + (apart(own, tint) / 16.0).powi(2));
                    for k in 0..3 {
                        sum[k] += tint[k] * share;
                    }
                    all += share;
                }
            }
            sum.map(|sum| sum / all)
        });
    }

    /// Every place takes the colour of the calmest of the four squares it is a corner of (Kuwahara): a soft edge
    /// becomes a hard one where it was, and grain goes. Else each edge is a band of colours in between.
    fn sharpen(&mut self) {
        let (wide, tall) = (self.wide, self.tall);
        let calm: Vec<(f32, Tint)> = each(wide * tall, |n| {
            let (x, y) = (n % wide, n / wide);
            let (mut sum, mut square) = ([0.0; 3], [0.0; 3]);
            for v in [y.saturating_sub(1), y, (y + 1).min(tall - 1)] {
                for u in [x.saturating_sub(1), x, (x + 1).min(wide - 1)] {
                    let own = self.colour[v * wide + u];
                    for k in 0..3 {
                        sum[k] += own[k];
                        square[k] += own[k] * own[k];
                    }
                }
            }
            let mean = sum.map(|sum| sum / 9.0);
            let spread = [0, 1, 2].map(|k| (square[k] / 9.0 - mean[k] * mean[k]).max(0.0));
            (spread[0] * 0.30 + spread[1] * 0.55 + spread[2] * 0.15, mean)
        });
        self.colour = each(wide * tall, |n| {
            let (x, y) = (n % wide, n / wide);
            let across = [x.saturating_sub(1), (x + 1).min(wide - 1)];
            let down = [y.saturating_sub(1), (y + 1).min(tall - 1)];
            let four = down
                .into_iter()
                .flat_map(|v| across.map(|u| calm[v * wide + u]));
            four.min_by(|a, b| a.0.total_cmp(&b.0))
                .map_or(self.colour[n], |(_, mean)| mean)
        });
    }

    /// The places inside an outline, row by row.
    fn inside(&self, area: &[Spot], mut row: impl FnMut(std::ops::Range<usize>)) {
        for y in 0..self.tall {
            let level = (y as f32 + 0.5) / FINE as f32;
            let mut cuts: Vec<f32> = area
                .iter()
                .zip(area.iter().cycle().skip(1))
                .filter(|(a, b)| (a[1] <= level) != (b[1] <= level))
                .map(|(a, b)| a[0] + (b[0] - a[0]) * (level - a[1]) / (b[1] - a[1]))
                .collect();
            cuts.sort_unstable_by(f32::total_cmp);
            for two in cuts.as_chunks::<2>().0 {
                let [from, to] =
                    two.map(|x| ((x * FINE as f32).round().max(0.0) as usize).min(self.wide));
                row(y * self.wide + from..y * self.wide + to);
            }
        }
    }

    /// Takes away what lies outside of an outline.
    fn keep_inside(&self, labels: &mut [u32], area: &[Spot]) {
        let mut kept = vec![NONE; labels.len()];
        self.inside(area, |span| {
            kept[span.clone()].copy_from_slice(&labels[span]);
        });
        labels.copy_from_slice(&kept);
    }

    /// The four places beside one; none past the border.
    fn around(&self, n: usize) -> [Option<usize>; 4] {
        let (x, y) = (n % self.wide, n / self.wide);
        [
            (x > 0).then(|| n - 1),
            (x + 1 < self.wide).then_some(n + 1),
            (y > 0).then(|| n - self.wide),
            (y + 1 < self.tall).then_some(n + self.wide),
        ]
    }

    /// Each place with the one on its right and the one below.
    fn pairs(&self) -> impl Iterator<Item = (usize, usize)> {
        let (wide, tall) = (self.wide, self.tall);
        (0..wide * tall).flat_map(move |n| {
            let right = (n % wide + 1 < wide).then_some((n, n + 1));
            let below = (n + wide < wide * tall).then_some((n, n + wide));
            right.into_iter().chain(below)
        })
    }
}

/// How light a colour is for the eye, 0 to 255.
fn bright(tint: Tint) -> f32 {
    tint[0] * 0.30 + tint[1] * 0.55 + tint[2] * 0.15
}

fn apart(a: Tint, b: Tint) -> f32 {
    // The eye sees green best, then red.
    let [r, g, b] = [0, 1, 2].map(|n| (a[n] - b[n]) * (a[n] - b[n]));
    (r * 0.30 + g * 0.55 + b * 0.15).sqrt()
}

/// Places that belong together, joined step by step.
struct Areas {
    parent: Vec<u32>,
    size: Vec<u32>,
    sum: Vec<Tint>,
}

impl Areas {
    fn root(&mut self, mut n: usize) -> usize {
        while self.parent[n] as usize != n {
            self.parent[n] = self.parent[self.parent[n] as usize];
            n = self.parent[n] as usize;
        }
        n
    }

    fn mean(&self, n: usize) -> Tint {
        self.sum[n].map(|sum| sum / self.size[n] as f32)
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = if self.size[a] < self.size[b] {
            (b, a)
        } else {
            (a, b)
        };
        self.parent[b] = a as u32;
        self.size[a] += self.size[b];
        for n in 0..3 {
            self.sum[a][n] += self.sum[b][n];
        }
    }

    /// Joins neighbours, the most alike first, while their middle colours are close. Large areas must be closer
    /// than small ones: a soft shade becomes a few wide bands, and a thin line stays.
    fn grow(grid: &Grid, detail: u32) -> Self {
        let count = grid.colour.len();
        let mut areas = Self {
            parent: (0..count as u32).collect(),
            size: vec![1; count],
            sum: grid.colour.clone(),
        };
        let mut steps: Vec<Vec<(u32, u32)>> = vec![Vec::new(); 256];
        for (a, b) in grid.pairs() {
            if grid.clear[a] == grid.clear[b] {
                let step = if grid.clear[a] {
                    0
                } else {
                    apart(grid.colour[a], grid.colour[b]).min(255.0) as usize
                };
                steps[step].push((a as u32, b as u32));
            }
        }
        let close = 22.0 / detail as f32;
        for (a, b) in steps.into_iter().flatten() {
            let (a, b) = (areas.root(a as usize), areas.root(b as usize));
            if a == b {
                continue;
            }
            let least = areas.size[a].min(areas.size[b]) as f32;
            let most = close + 26.0 / least.sqrt();
            if grid.clear[a] || apart(areas.mean(a), areas.mean(b)) < most {
                areas.join(a, b);
            }
        }
        areas
    }

    /// Gives every area smaller than `least` to the neighbour that is most like it.
    fn absorb(&mut self, grid: &Grid, least: usize) {
        let mut touch: Vec<(u32, u32)> = Vec::new();
        for (a, b) in grid.pairs() {
            if grid.clear[a] == grid.clear[b] {
                let (a, b) = (self.root(a) as u32, self.root(b) as u32);
                if a != b {
                    touch.push((a.min(b), a.max(b)));
                }
            }
        }
        touch.sort_unstable();
        touch.dedup();
        loop {
            let mut best: HashMap<usize, (f32, usize)> = HashMap::new();
            for (a, b) in &touch {
                let (a, b) = (self.root(*a as usize), self.root(*b as usize));
                if a == b {
                    continue;
                }
                for (small, other) in [(a, b), (b, a)] {
                    if (self.size[small] as usize) < least {
                        let far = apart(self.mean(small), self.mean(other));
                        let old = best.entry(small).or_insert((f32::MAX, other));
                        if (far, other) < *old {
                            *old = (far, other);
                        }
                    }
                }
            }
            if best.is_empty() {
                return;
            }
            let mut best: Vec<_> = best.into_iter().collect();
            best.sort_unstable_by_key(|(small, _)| *small);
            for (small, (_, other)) in best {
                let (small, other) = (self.root(small), self.root(other));
                if small != other && (self.size[small] as usize) < least {
                    self.join(small, other);
                }
            }
        }
    }

    /// The number of its area for each place, from 0.
    fn labels(&mut self) -> Vec<u32> {
        let mut names = HashMap::new();
        (0..self.parent.len())
            .map(|n| {
                let next = names.len() as u32;
                *names.entry(self.root(n)).or_insert(next)
            })
            .collect()
    }
}

/// Joins neighbours that one even change of colour fits as well as two: a cheek is one shape, not five bands.
fn blend(grid: &Grid, labels: &mut [u32], most: f32) {
    let count = labels.iter().max().map_or(0, |most| *most as usize + 1);
    let mut sums = vec![Sums::default(); count];
    for (n, label) in labels.iter().enumerate() {
        sums[*label as usize].add(grid, n);
    }
    // How much the colour jumps where two of them touch.
    let mut touch: HashMap<(u32, u32), (f32, u32)> = HashMap::new();
    for (a, b) in grid.pairs() {
        let (own, other) = (labels[a], labels[b]);
        if own != other && !grid.clear[a] && !grid.clear[b] {
            let old = touch.entry((own.min(other), own.max(other))).or_default();
            old.0 += apart(grid.colour[a], grid.colour[b]);
            old.1 += 1;
        }
    }
    let mut touch: Vec<_> = touch
        .into_iter()
        .map(|(two, (step, long))| (step / long as f32, two))
        .filter(|(step, _)| *step < 3.0)
        .collect();
    touch.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut parent: Vec<u32> = (0..count as u32).collect();
    let root = |parent: &[u32], mut n: u32| {
        while parent[n as usize] != n {
            n = parent[n as usize];
        }
        n
    };
    for (_, (a, b)) in touch {
        let [a, b] = [a, b].map(|n| root(&parent, n));
        if a == b {
            continue;
        }
        let (one, two) = (&sums[a as usize], &sums[b as usize]);
        let both = one.with(two);
        let worse = both.rest() - one.rest() - two.rest();
        // Against the smaller one: a large area must not swallow a small one that is another colour.
        if worse < f64::from(most * most) * f64::from(one.size.min(two.size)) {
            sums[a as usize] = both;
            parent[b as usize] = a;
        }
    }
    for label in labels.iter_mut() {
        *label = root(&parent, *label);
    }
}

/// How long the border is between each two areas that touch.
fn borders(grid: &Grid, labels: &[u32]) -> Vec<([usize; 2], u32)> {
    let mut all: HashMap<[usize; 2], u32> = HashMap::new();
    for (a, b) in grid.pairs() {
        if labels[a] != labels[b] {
            let (a, b) = (labels[a] as usize, labels[b] as usize);
            *all.entry([a.min(b), a.max(b)]).or_default() += 1;
        }
    }
    all.into_iter().collect()
}

/// Compares the shapes with the picture and draws what was lost: the light in an eye, a spark, an engraving.
fn again(grid: &Grid, labels: &mut [u32], detail: u32) {
    let count = labels.iter().filter(|label| **label != NONE).max();
    let mut next = count.map_or(0, |most| most + 1);
    let mut all = vec![None; next as usize];
    for (label, (fill, _)) in fills(grid, labels) {
        all[label as usize] = Some(fill);
    }
    let most = 80.0 / detail as f32;
    let miss = each(labels.len(), |n| {
        let at = [n % grid.wide, n / grid.wide].map(|n| (n as f32 + 0.5) / FINE as f32);
        let fill = all.get(labels[n] as usize).copied().flatten();
        fill.is_some_and(|fill: Fill| apart(fill.at(at), grid.first[n]) > most)
    });
    let mut seen = vec![false; labels.len()];
    for start in 0..labels.len() {
        if !miss[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        let (mut spot, mut done, mut edge) = (vec![start], 0, 0);
        while done < spot.len() {
            let n = spot[done];
            done += 1;
            for near in grid.around(n) {
                match near {
                    Some(near)
                        if miss[near] && apart(grid.first[near], grid.first[start]) < most =>
                    {
                        if !seen[near] {
                            seen[near] = true;
                            spot.push(near);
                        }
                    }
                    _ => edge += 1,
                }
            }
        }
        // Along every line lies a thin band that is off by less than a pixel: that is nothing.
        if spot.len() >= 4 * FINE * FINE && spot.len() * 5 > edge * 4 {
            for n in spot {
                labels[n] = next;
            }
            next += 1;
        }
    }
}

/// The white rim of a figure beside a shadow is greyer, and in splinters: small light areas that touch each other,
/// thin together, between the background and the dark line of the figure.
fn halo(
    borders: &[([usize; 2], u32)],
    size: &[u32],
    away: &[bool],
    light: impl Fn(usize) -> bool,
    bright: impl Fn(usize) -> f32,
) -> Vec<usize> {
    let small: Vec<bool> = (0..size.len()).map(|n| !away[n] && light(n)).collect();
    let mut near = vec![Vec::new(); size.len()];
    for ([a, b], long) in borders {
        near[*a].push((*b, *long));
        near[*b].push((*a, *long));
    }
    let mut seen = vec![false; size.len()];
    let mut all = Vec::new();
    for start in (0..size.len()).filter(|n| small[*n]) {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let (mut group, mut done) = (vec![start], 0);
        let (mut inside, mut outside, mut beside) = (0, 0, 0.0);
        while done < group.len() {
            for (other, long) in &near[group[done]] {
                if away[*other] {
                    outside += long;
                } else if !small[*other] {
                    inside += long;
                    beside += bright(*other) * *long as f32;
                } else if !seen[*other] {
                    seen[*other] = true;
                    group.push(*other);
                }
            }
            done += 1;
        }
        let whole: u32 = group.iter().map(|label| size[*label]).sum();
        let thin = whole < (inside + outside) * 3 * FINE as u32;
        // A bead on a cord is small and open on both sides; a light band across the figure has the line on both.
        let bead = whole as usize <= 6 * FINE * FINE && outside > inside;
        let rim = !bead && outside * 3 > inside * 2;
        if thin && rim && beside < 95.0 * inside as f32 {
            all.extend(group);
        }
    }
    all
}

/// Where the line around a kept area is open, its colour runs out along the line: that thin edge goes.
fn peel(grid: &Grid, labels: &mut [u32], label: u32) {
    let own: Vec<usize> = (0..labels.len()).filter(|n| labels[*n] == label).collect();
    // The places up to so many steps from the first ones, inside the area.
    let spread = |from: Vec<usize>, steps: usize| {
        let mut seen: HashSet<usize> = from.iter().copied().collect();
        let mut last = from;
        for _ in 0..steps {
            let next: Vec<usize> = last
                .iter()
                .flat_map(|n| grid.around(*n).into_iter().flatten())
                .filter(|n| labels[*n] == label && seen.insert(*n))
                .collect();
            last = next;
        }
        seen
    };
    let touches = |n: usize, other: &dyn Fn(u32) -> bool| {
        grid.around(n)
            .into_iter()
            .flatten()
            .any(|near| other(labels[near]))
    };
    let reach = FINE + 1;
    let edge = own.iter().copied().filter(|n| touches(*n, &|l| l != label));
    let edge = spread(edge.collect(), reach - 1);
    let core = own.iter().copied().filter(|n| !edge.contains(n)).collect();
    let thick = spread(core, reach + 1);
    // Only from the background inwards: a tip between two lines is thin too, and stays.
    let mut open: Vec<usize> = own
        .into_iter()
        .filter(|n| !thick.contains(n) && touches(*n, &|l| l == NONE))
        .collect();
    while let Some(n) = open.pop() {
        if labels[n] == label {
            labels[n] = NONE;
            let near = grid.around(n).into_iter().flatten();
            open.extend(near.filter(|n| labels[*n] == label && !thick.contains(n)));
        }
    }
}

/// Takes away what lies behind the figure: all that reaches the border, holes in which it is seen again, and the
/// bright rim that some pictures have around a figure.
fn clear(
    grid: &Grid,
    labels: &mut [u32],
    without: &[[usize; 2]],
    keep: &[[usize; 2]],
    background: bool,
) -> Result<()> {
    let (wide, tall) = (grid.wide, grid.tall);
    let count = labels.iter().max().map_or(0, |most| *most as usize + 1);
    let borders = borders(grid, labels);
    let mut size = vec![0_u32; count];
    let mut sum = vec![[0.0_f64; 3]; count];
    let mut away = vec![false; count];
    // Nothing was painted there: it has no colour that a gap or a rim could be compared with.
    let mut empty = vec![false; count];
    let mut span = vec![[usize::MAX, usize::MAX, 0, 0]; count];
    for (n, label) in labels.iter().enumerate() {
        let label = *label as usize;
        size[label] += 1;
        for (sum, own) in sum[label].iter_mut().zip(grid.colour[n]) {
            *sum += f64::from(own);
        }
        let (x, y) = (n % wide, n / wide);
        let [left, top, right, low] = span[label];
        span[label] = [left.min(x), top.min(y), right.max(x), low.max(y)];
        empty[label] |= grid.clear[n];
        away[label] |=
            grid.clear[n] || !background && (x == 0 || y == 0 || x + 1 == wide || y + 1 == tall);
    }
    let mut stays = vec![false; count];
    for [x, y] in keep {
        let label = labels[y * wide + x] as usize;
        ensure!(
            !away[label],
            "a place to keep is the background itself, up to the border of the picture"
        );
        stays[label] = true;
    }
    let mean = |label: usize| sum[label].map(|sum| (sum / f64::from(size[label])) as f32);
    let behind: Vec<(Tint, u32)> = (0..count)
        .filter(|label| away[*label] && !empty[*label] && size[*label] as usize * 200 > wide * tall)
        .map(|label| (mean(label), size[label]))
        .collect();
    // How different the areas around it are.
    let mut around = vec![(0.0_f32, 0_u32); count];
    for ([a, b], long) in &borders {
        let far = apart(mean(*a), mean(*b));
        for label in [*a, *b] {
            around[label].0 += far * *long as f32;
            around[label].1 += long;
        }
    }
    for label in 0..count {
        // A gap between arm and body: of the very colour, or almost, when it is too large for a light on cloth.
        let share = size[label] as f32 / (wide * tall) as f32;
        let most = match share {
            0.01.. => 3.5,
            // A light on a blade has the same colour, but its neighbours are light too.
            0.0002.. if around[label].0 > 32.0 * around[label].1 as f32 => 1.6,
            _ => continue,
        };
        away[label] |= !background
            && !stays[label]
            && behind
                .iter()
                .any(|(ground, _)| apart(*ground, mean(label)) < most);
    }
    // What was pointed at goes with its other shades, and with the thin edge around it.
    let mut pointed = vec![false; count];
    for [x, y] in without {
        // The line of a floor is thin: what lies nearest to the place counts, a few pixels around it.
        let reach = 6 * FINE;
        let near = (y.saturating_sub(reach)..(y + reach + 1).min(tall))
            .flat_map(|v| (x.saturating_sub(reach)..(x + reach + 1).min(wide)).map(move |u| (u, v)))
            .filter(|(u, v)| {
                let label = labels[v * wide + u] as usize;
                !away[label] && !stays[label]
            })
            .min_by_key(|(u, v)| u.abs_diff(*x).pow(2) + v.abs_diff(*y).pow(2));
        if let Some((u, v)) = near {
            pointed[labels[v * wide + u] as usize] = true;
        }
    }
    while pointed.contains(&true) {
        let mut side = vec![[0_u32; 3]; count];
        let mut like = vec![false; count];
        for ([a, b], long) in &borders {
            for [own, other] in [[*a, *b], [*b, *a]] {
                side[own][0] += long;
                side[own][1] += long * u32::from(pointed[other]);
                side[own][2] += long * u32::from(pointed[other] || away[other]);
                like[own] |= pointed[other] && apart(mean(own), mean(other)) < 9.0;
            }
        }
        let more: Vec<usize> = (0..count)
            .filter(|label| {
                let [all, touch, outside] = side[*label];
                let thin = size[*label] < all * 3 * FINE as u32;
                !pointed[*label]
                    && !away[*label]
                    && !stays[*label]
                    && (like[*label] || thin && touch * 6 > all && outside * 5 > all * 3)
            })
            .collect();
        if more.is_empty() {
            break;
        }
        for label in more {
            pointed[label] = true;
        }
    }
    for (away, pointed) in away.iter_mut().zip(pointed) {
        *away |= pointed;
    }
    let ground = behind.iter().max_by_key(|(_, size)| *size);
    if let Some((ground, _)) = ground.filter(|_| !background) {
        loop {
            let mut side = vec![[0_u32; 2]; count];
            for ([a, b], long) in &borders {
                side[*a][usize::from(away[*b])] += long;
                side[*b][usize::from(away[*a])] += long;
            }
            let rim: Vec<usize> = (0..count)
                .filter(|label| {
                    let [inside, outside] = side[*label];
                    let thin = size[*label] < (inside + outside) * 3 * FINE as u32;
                    let pale =
                        outside * 3 > inside && bright(mean(*label)) > bright(*ground) - 14.0;
                    // No dark line lies between them: it is only a lighter place of the same ground.
                    let open = pale && outside * 4 > inside && apart(mean(*label), *ground) < 26.0;
                    // The line of a floor: thin, long and level.
                    let [left, top, right, low] = span[*label];
                    let floor = thin && right - left > 9 * (low - top + 1) && outside > inside;
                    // The white rim around a figure, grown together with a gap. Light hair is darker than that.
                    let white = outside * 10 > inside
                        && bright(mean(*label)) > bright(*ground) - 3.0
                        && apart(mean(*label), *ground) < 24.0;
                    !away[*label] && !stays[*label] && (thin && pale || open || floor || white)
                })
                .collect();
            let light = |label: usize| {
                !stays[label]
                    && (size[label] as usize) < 300 * FINE * FINE
                    && bright(mean(label)) > bright(*ground) - 90.0
            };
            let rim = if rim.is_empty() {
                halo(&borders, &size, &away, light, |label| bright(mean(label)))
            } else {
                rim
            };
            if rim.is_empty() {
                break;
            }
            for label in rim {
                away[label] = true;
            }
        }
    }
    for label in labels.iter_mut() {
        if away[*label as usize] {
            *label = NONE;
        }
    }
    for label in (0..count).filter(|label| stays[*label]) {
        peel(grid, labels, label as u32);
    }
    level(grid, labels);
    slivers(grid, labels);
    Ok(())
}

/// Takes away what is left of a floor beside a foot: at most 3 pixels thick, and level for more than 24.
fn level(grid: &Grid, labels: &mut [u32]) {
    let (wide, tall) = (grid.wide, grid.tall);
    let mut thin = vec![false; labels.len()];
    for x in 0..wide {
        let mut from = 0;
        for y in 0..=tall {
            if y < tall && labels[y * wide + x] != NONE {
                continue;
            }
            if y > from && y - from <= 3 * FINE {
                (from..y).for_each(|y| thin[y * wide + x] = true);
            }
            from = y + 1;
        }
    }
    for y in 0..tall {
        let mut from = 0;
        for x in 0..=wide {
            if x < wide && thin[y * wide + x] {
                continue;
            }
            if x - from > 24 * FINE {
                labels[y * wide + from..y * wide + x].fill(NONE);
            }
            from = x + 1;
        }
    }
}

/// Takes away thin rests that hang on nothing, as the line of a floor.
fn slivers(grid: &Grid, labels: &mut [u32]) {
    let mut seen = vec![false; labels.len()];
    for start in 0..labels.len() {
        if seen[start] || labels[start] == NONE {
            continue;
        }
        seen[start] = true;
        let (mut all, mut next, mut edge) = (vec![start], 0, 0);
        while next < all.len() {
            let n = all[next];
            next += 1;
            for n in grid.around(n) {
                match n {
                    Some(n) if labels[n] != NONE => {
                        if !seen[n] {
                            seen[n] = true;
                            all.push(n);
                        }
                    }
                    _ => edge += 1,
                }
            }
        }
        if all.len() < edge * 3 * FINE / 2 {
            for n in all {
                labels[n] = NONE;
            }
        }
    }
}

/// A corner between pixels: x, y.
type Corner = (u32, u32);

fn shapes(grid: &Grid, labels: &[u32], fills: &HashMap<u32, (Fill, u32)>) -> Vec<Shape> {
    let (wide, tall) = (grid.wide, grid.tall);
    let label = |x: i64, y: i64| {
        if x < 0 || y < 0 || x >= wide as i64 || y >= tall as i64 {
            NONE
        } else {
            labels[y as usize * wide + x as usize]
        }
    };
    // Every side of every area, so that the area lies on its right.
    let mut sides: HashMap<u32, Vec<(Corner, Corner)>> = HashMap::new();
    for y in 0..tall as i64 {
        for x in 0..wide as i64 {
            let own = label(x, y);
            if own == NONE {
                continue;
            }
            let at = |dx: i64, dy: i64| ((x + dx) as u32, (y + dy) as u32);
            for (other, from, to) in [
                (label(x, y - 1), at(0, 0), at(1, 0)),
                (label(x + 1, y), at(1, 0), at(1, 1)),
                (label(x, y + 1), at(1, 1), at(0, 1)),
                (label(x - 1, y), at(0, 1), at(0, 0)),
            ] {
                if other != own {
                    sides.entry(own).or_default().push((from, to));
                }
            }
        }
    }
    // Where three areas meet, the line must stay: there each of them begins a new piece.
    let meets = |(x, y): Corner| {
        let (x, y) = (i64::from(x), i64::from(y));
        // The corners of the picture stay sharp.
        if (x == 0 || x == wide as i64) && (y == 0 || y == tall as i64) {
            return true;
        }
        let four = [
            label(x - 1, y - 1),
            label(x, y - 1),
            label(x, y),
            label(x - 1, y),
        ];
        (0..4).filter(|n| four[*n] != four[(n + 1) % 4]).count() > 2
    };
    let mut sides: Vec<_> = sides.into_iter().collect();
    sides.sort_unstable_by_key(|(own, _)| *own);
    let mut shapes: Vec<(u32, Shape)> = sides
        .into_iter()
        .map(|(own, sides)| {
            let (fill, size) = fills[&own];
            let edges = loops(&sides)
                .into_iter()
                .map(|ring| smooth(&ring, meets))
                .filter(|edge| edge.len() > 2)
                .collect();
            (size, Shape { edges, fill })
        })
        .filter(|(_, shape)| !shape.edges.is_empty())
        .collect();
    // The large ones lie under the small ones.
    shapes.sort_by_key(|(size, _)| std::cmp::Reverse(*size));
    shapes.into_iter().map(|(_, shape)| shape).collect()
}

/// Closed ways along the sides.
fn loops(sides: &[(Corner, Corner)]) -> Vec<Vec<Corner>> {
    let mut next: HashMap<Corner, Vec<Corner>> = HashMap::new();
    for (from, to) in sides {
        next.entry(*from).or_default().push(*to);
    }
    let mut rings = Vec::new();
    for (start, _) in sides {
        while let Some(first) = next.get_mut(start).and_then(Vec::pop) {
            let mut ring = vec![*start];
            let (mut old, mut now) = (*start, first);
            while now != *start {
                ring.push(now);
                let ways = next.get_mut(&now).expect("every side goes on");
                // At a corner where the area touches itself turn right: it stays two areas of the way.
                let turn = |to: &Corner| {
                    let a = (
                        i64::from(now.0) - i64::from(old.0),
                        i64::from(now.1) - i64::from(old.1),
                    );
                    let b = (
                        i64::from(to.0) - i64::from(now.0),
                        i64::from(to.1) - i64::from(now.1),
                    );
                    a.0 * b.1 - a.1 * b.0
                };
                let best = (0..ways.len())
                    .max_by_key(|n| turn(&ways[*n]))
                    .expect("every side goes on");
                (old, now) = (now, ways.swap_remove(best));
            }
            rings.push(ring);
        }
    }
    rings
}

/// The same piece of an edge gives the same line for the areas on both of its sides: no gap between them.
fn smooth(ring: &[Corner], meets: impl Fn(Corner) -> bool) -> Vec<Spot> {
    let count = ring.len();
    let stops: Vec<usize> = (0..count).filter(|n| meets(ring[*n])).collect();
    let spot = |at: Corner| [at.0 as f32, at.1 as f32].map(|n| n / FINE as f32);
    let piece = |from: usize, long: usize| -> Vec<Corner> {
        (0..=long).map(|n| ring[(from + n) % count]).collect()
    };
    if stops.is_empty() {
        // It starts at the same place for both sides.
        let start = (0..count).min_by_key(|n| ring[*n]).unwrap_or(0);
        let mut way = piece(start, count);
        let turned = way[1] > way[count - 1];
        if turned {
            way.reverse();
        }
        let mut line = curve(&way.into_iter().map(spot).collect::<Vec<_>>(), true);
        if turned {
            line.reverse();
        }
        line.pop();
        return line;
    }
    let mut line = Vec::new();
    for (n, from) in stops.iter().enumerate() {
        let to = stops[(n + 1) % stops.len()];
        let long = (to + count - from - 1) % count + 1;
        let mut way = piece(*from, long);
        let turned = (way[0], way[1]) > (way[long], way[long - 1]);
        if turned {
            way.reverse();
        }
        let mut part = curve(&way.into_iter().map(spot).collect::<Vec<_>>(), false);
        if turned {
            part.reverse();
        }
        part.pop();
        line.extend(part);
    }
    line
}

/// Steps between pixels become a soft line, and places that lie on a straight one go.
fn curve(way: &[Spot], closed: bool) -> Vec<Spot> {
    let mut line = way.to_vec();
    let last = line.len() - 1;
    for _ in 0..3 * FINE {
        let old = line.clone();
        for n in 1..last {
            line[n] = [0, 1].map(|k| (old[n - 1][k] + 2.0 * old[n][k] + old[n + 1][k]) / 4.0);
        }
        if closed {
            line[0] = [0, 1].map(|k| (old[last - 1][k] + 2.0 * old[0][k] + old[1][k]) / 4.0);
            line[last] = line[0];
        }
    }
    let mut keep = vec![false; line.len()];
    keep[0] = true;
    keep[last] = true;
    let mut open = Vec::new();
    if closed {
        // A ring has no ends: its farthest place is one.
        let far = (0..last)
            .max_by(|a, b| long(line[0], line[*a]).total_cmp(&long(line[0], line[*b])))
            .unwrap_or(0);
        keep[far] = true;
        open.extend([(0, far), (far, last)]);
    } else {
        open.push((0, last));
    }
    while let Some((from, to)) = open.pop() {
        if to < from + 2 {
            continue;
        }
        let (off, n) = (from + 1..to)
            .map(|n| (beside(line[n], line[from], line[to]), n))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .expect("there is one between");
        if off > 0.16 {
            keep[n] = true;
            open.extend([(from, n), (n, to)]);
        }
    }
    line.into_iter()
        .zip(keep)
        .filter_map(|(at, keep)| keep.then_some(at))
        .collect()
}

fn long(a: Spot, b: Spot) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// How far a place is from the line between two others.
fn beside(at: Spot, a: Spot, b: Spot) -> f32 {
    let way = [b[0] - a[0], b[1] - a[1]];
    let all = way[0] * way[0] + way[1] * way[1];
    let share = if all > 0.0 {
        (((at[0] - a[0]) * way[0] + (at[1] - a[1]) * way[1]) / all).clamp(0.0, 1.0)
    } else {
        0.0
    };
    long(at, [a[0] + way[0] * share, a[1] + way[1] * share])
}

/// Sums over the places of one area.
#[derive(Default, Clone)]
struct Sums {
    size: u32,
    at: [f64; 2],
    square: [f64; 3],
    colour: [f64; 3],
    both: [[f64; 2]; 3],
    /// Of the colours with themselves.
    own: [f64; 3],
    low: [f32; 2],
    high: [f32; 2],
    range: [Tint; 2],
}

impl Sums {
    fn add(&mut self, grid: &Grid, n: usize) {
        let at = [n % grid.wide, n / grid.wide].map(|n| (n as f32 + 0.5) / FINE as f32);
        if self.size == 0 {
            (self.low, self.high) = (at, at);
            self.range = [grid.colour[n]; 2];
        }
        let [x, y] = at.map(f64::from);
        self.size += 1;
        self.at[0] += x;
        self.at[1] += y;
        for (square, own) in self.square.iter_mut().zip([x * x, y * y, x * y]) {
            *square += own;
        }
        for k in 0..3 {
            let own = f64::from(grid.colour[n][k]);
            self.colour[k] += own;
            self.own[k] += own * own;
            self.range[0][k] = self.range[0][k].min(grid.colour[n][k]);
            self.range[1][k] = self.range[1][k].max(grid.colour[n][k]);
            self.both[k][0] += own * x;
            self.both[k][1] += own * y;
        }
        for k in 0..2 {
            self.low[k] = self.low[k].min(at[k]);
            self.high[k] = self.high[k].max(at[k]);
        }
    }

    fn with(&self, other: &Self) -> Self {
        let add = |a: f64, b: f64| a + b;
        Self {
            size: self.size + other.size,
            at: [0, 1].map(|n| add(self.at[n], other.at[n])),
            square: [0, 1, 2].map(|n| add(self.square[n], other.square[n])),
            colour: [0, 1, 2].map(|n| add(self.colour[n], other.colour[n])),
            both: [0, 1, 2].map(|k| [0, 1].map(|n| add(self.both[k][n], other.both[k][n]))),
            own: [0, 1, 2].map(|n| add(self.own[n], other.own[n])),
            low: [0, 1].map(|n| self.low[n].min(other.low[n])),
            high: [0, 1].map(|n| self.high[n].max(other.high[n])),
            range: [
                [0, 1, 2].map(|n| self.range[0][n].min(other.range[0][n])),
                [0, 1, 2].map(|n| self.range[1][n].max(other.range[1][n])),
            ],
        }
    }

    /// The even change of each colour that fits best.
    fn slope(&self) -> [[f64; 2]; 3] {
        let count = f64::from(self.size);
        let [mx, my] = self.at.map(|sum| sum / count);
        let xx = self.square[0] / count - mx * mx;
        let yy = self.square[1] / count - my * my;
        let xy = self.square[2] / count - mx * my;
        let all = xx * yy - xy * xy;
        // A small or a very thin area says nothing sure about a change.
        if self.size < 60 || all < 1e-3 * (xx + yy) * (xx + yy) {
            return [[0.0; 2]; 3];
        }
        [0, 1, 2].map(|k| {
            let x = self.both[k][0] / count - self.colour[k] / count * mx;
            let y = self.both[k][1] / count - self.colour[k] / count * my;
            [(x * yy - y * xy) / all, (y * xx - x * xy) / all]
        })
    }

    /// What that change leaves unsaid: the sum of the squares.
    fn rest(&self) -> f64 {
        let count = f64::from(self.size.max(1));
        let [mx, my] = self.at.map(|sum| sum / count);
        let slope = self.slope();
        (0..3)
            .map(|k| {
                let mean = self.colour[k] / count;
                let x = self.both[k][0] - self.colour[k] * mx;
                let y = self.both[k][1] - self.colour[k] * my;
                let left = self.own[k] - mean * self.colour[k] - slope[k][0] * x - slope[k][1] * y;
                left.max(0.0) * [0.30, 0.55, 0.15][k]
            })
            .sum()
    }
}

/// For each area the even change of colour that fits it best, and its size.
fn fills(grid: &Grid, labels: &[u32]) -> HashMap<u32, (Fill, u32)> {
    let mut all: HashMap<u32, Sums> = HashMap::new();
    for (n, label) in labels.iter().enumerate() {
        if *label == NONE {
            continue;
        }
        all.entry(*label).or_default().add(grid, n);
    }
    all.into_iter()
        .map(|(label, sums)| (label, (fill(&sums), sums.size)))
        .collect()
}

fn fill(sums: &Sums) -> Fill {
    let count = f64::from(sums.size);
    let [mx, my] = sums.at.map(|sum| sum / count);
    let colour = sums.colour.map(|sum| sum / count);
    let change = sums.slope().map(|own| own.map(|n| n as f32));
    let middle = [mx as f32, my as f32];
    let mut way = [0.0, 0.0];
    for (own, weight) in change.iter().zip([0.30, 0.55, 0.15]) {
        way = [0, 1].map(|k| way[k] + own[k] * weight);
    }
    let steep = way[0].hypot(way[1]);
    let way = if steep > 1e-6 {
        way.map(|n| n / steep)
    } else {
        [0.0, 1.0]
    };
    // As far as the area goes that way.
    let reach = |side: f32| {
        [0, 1]
            .map(|k| {
                let end = if way[k] * side > 0.0 {
                    sums.high[k]
                } else {
                    sums.low[k]
                };
                (end - middle[k]) * way[k]
            })
            .iter()
            .sum::<f32>()
    };
    let ends = [reach(-1.0), reach(1.0)].map(|far| [0, 1].map(|k| middle[k] + way[k] * far));
    // Only what changes along that line: a drawing for the web knows no other.
    let change = change.map(|own| {
        let along = own[0] * way[0] + own[1] * way[1];
        way.map(|n| n * along)
    });
    Fill {
        middle,
        colour: colour.map(|n| n as f32),
        change,
        ends,
        range: sums.range,
    }
}

impl Traced {
    pub fn count(&self) -> usize {
        self.shapes.len()
    }

    /// As an .svg: shapes a browser, a game or a drawing program shows sharp at any size.
    pub fn svg(&self) -> String {
        let hex = |tint: Tint| {
            let [r, g, b] = tint.map(|n| n.round().clamp(0.0, 255.0) as u8);
            format!("#{r:02x}{g:02x}{b:02x}")
        };
        let (mut fills, mut paths) = (String::new(), String::new());
        for (n, shape) in self.shapes.iter().enumerate() {
            let [from, to] = shape.fill.ends;
            let [first, last] = [from, to].map(|at| hex(shape.fill.at(at)));
            let paint = if first == last {
                first
            } else {
                let _ = write!(
                    fills,
                    r#"<linearGradient id="g{n}" gradientUnits="userSpaceOnUse" x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}"><stop stop-color="{first}"/><stop offset="1" stop-color="{last}"/></linearGradient>"#,
                    from[0], from[1], to[0], to[1]
                );
                format!("url(#g{n})")
            };
            let mut way = String::new();
            for edge in &shape.edges {
                for (n, at) in edge.iter().enumerate() {
                    let sign = if n == 0 { 'M' } else { 'L' };
                    let _ = write!(way, "{sign}{:.1} {:.1}", at[0], at[1]);
                }
                way.push('Z');
            }
            // A thin line of its own colour closes the seam that a browser leaves between two neighbours.
            let _ = writeln!(
                paths,
                r#"<path fill="{paint}" stroke="{paint}" d="{way}"/>"#
            );
        }
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\"><defs>{fills}</defs><g fill-rule=\"evenodd\" stroke-width=\".25\" stroke-linejoin=\"round\">\n{paths}</g></svg>\n",
            self.width, self.height
        )
    }

    /// As pixels, `height` high.
    pub fn draw(&self, height: u32) -> Result<Drawn> {
        ensure!(
            (32..=4096).contains(&height),
            "height must be from 32 to 4096 pixels"
        );
        let scale = height as f32 / self.height;
        let width = ((self.width * scale).round() as u32).max(1);
        ensure!(width <= 4096, "a picture {width} wide is too large");
        Ok(Drawn {
            width,
            height,
            pixels: paint(&self.shapes, [width, height], scale, [0.0; 2]),
        })
    }
}

/// Fills a picture of this size with shapes, the later ones in front. `from` is the place in its upper left corner.
fn paint(shapes: &[Shape], [width, height]: [u32; 2], scale: f32, from: Spot) -> Vec<u8> {
    const MORE: usize = 3;
    let (wide, tall) = (width as usize * MORE, height as usize * MORE);
    let mut on = vec![0_u32; wide * tall];
    let zoom = scale * MORE as f32;
    for (n, shape) in shapes.iter().enumerate() {
        let mut rows: HashMap<usize, Vec<f32>> = HashMap::new();
        for edge in &shape.edges {
            for (a, b) in edge.iter().zip(edge.iter().cycle().skip(1)) {
                let [a, b] = [a, b].map(|at| [0, 1].map(|k| (at[k] - from[k]) * zoom));
                let (up, low) = if a[1] < b[1] { (a, b) } else { (b, a) };
                let first = (up[1] - 0.5).ceil().max(0.0) as usize;
                let to = ((low[1] - 0.5).ceil().max(0.0) as usize).min(tall);
                for y in first..to {
                    let share = (y as f32 + 0.5 - up[1]) / (low[1] - up[1]);
                    rows.entry(y)
                        .or_default()
                        .push(up[0] + (low[0] - up[0]) * share);
                }
            }
        }
        for (y, mut cuts) in rows {
            cuts.sort_unstable_by(f32::total_cmp);
            for two in cuts.as_chunks::<2>().0 {
                let [from, to] = two.map(|x| ((x - 0.5).ceil().max(0.0) as usize).min(wide));
                on[y * wide + from..y * wide + to].fill(n as u32 + 1);
            }
        }
    }
    let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height as usize {
        for x in 0..width as usize {
            let mut sum = [0.0; 4];
            for j in 0..MORE {
                for i in 0..MORE {
                    let (u, v) = (x * MORE + i, y * MORE + j);
                    let shape = on[v * wide + u] as usize;
                    if shape > 0 {
                        let at = [u as f32, v as f32];
                        let at = [0, 1].map(|k| (at[k] + 0.5) / zoom + from[k]);
                        let tint = shapes[shape - 1].fill.at(at);
                        for k in 0..3 {
                            sum[k] += tint[k].clamp(0.0, 255.0);
                        }
                        sum[3] += 1.0;
                    }
                }
            }
            let cover: f32 = sum[3];
            let share = cover.max(1.0);
            pixels.extend([0, 1, 2].map(|k| (sum[k] / share).round() as u8));
            pixels.push((cover / (MORE * MORE) as f32 * 255.0).round() as u8);
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    const WISH: Wish = Wish {
        crop: None,
        detail: 6,
        background: false,
        without: Vec::new(),
        keep: Vec::new(),
    };

    /// A picture of 120 x 80 from a rule for each pixel.
    fn picture(of: impl Fn(f32, f32) -> [u8; 3]) -> Drawn {
        let pixels = (0..120 * 80)
            .flat_map(|n| {
                let [r, g, b] = of((n % 120) as f32 + 0.5, (n / 120) as f32 + 0.5);
                [r, g, b, 255]
            })
            .collect();
        Drawn {
            width: 120,
            height: 80,
            pixels,
        }
    }

    /// A blue ring that gets lighter to the right, on grey, with a red block beside it.
    fn ring(x: f32, y: f32) -> [u8; 3] {
        let far = (x - 45.0).hypot(y - 40.0);
        if (12.0..30.0).contains(&far) {
            [20, 40, (90.0 + x * 1.6) as u8]
        } else if (90.0..108.0).contains(&x) && (30.0..60.0).contains(&y) {
            [200, 30, 30]
        } else {
            [232, 232, 234]
        }
    }

    fn at(drawn: &Drawn, x: usize, y: usize) -> [u8; 4] {
        drawn.pixels.as_chunks::<4>().0[y * drawn.width as usize + x]
    }

    #[test]
    fn a_ring_keeps_its_colours_and_loses_the_ground_and_its_hole() {
        let traced = trace(&picture(ring), &WISH).unwrap();
        // A soft change of colour is not cut into many bands.
        assert!(traced.count() < 30, "{}", traced.count());
        let drawn = traced.draw(160).unwrap();
        assert_eq!((drawn.width, drawn.height), (240, 160));
        for [x, y] in [[4, 4], [90, 80], [170, 20]] {
            assert_eq!(at(&drawn, x, y)[3], 0, "{x},{y}");
        }
        for [x, y] in [[50, 80], [130, 80], [200, 90]] {
            let was = ring(x as f32 / 2.0, y as f32 / 2.0);
            let [r, g, b, a] = at(&drawn, x, y);
            assert_eq!(a, 255);
            for (now, was) in [r, g, b].into_iter().zip(was) {
                assert!(now.abs_diff(was) < 8, "{x},{y}: {now} for {was}");
            }
        }
        // Its edge is round at a larger size too.
        let large = traced.draw(800).unwrap();
        for turn in 0..60 {
            let turn = turn as f32 * std::f32::consts::TAU / 60.0;
            let place = |far: f32| {
                let [x, y] = [45.0 + turn.cos() * far, 40.0 + turn.sin() * far];
                at(&large, (x * 10.0) as usize, (y * 10.0) as usize)[3]
            };
            assert_eq!((place(29.0), place(31.0)), (255, 0));
        }
    }

    #[test]
    fn the_grey_rim_between_a_line_and_a_shadow_goes_with_the_shadow() {
        let shoe = picture(|x, y| {
            let far = (x - 45.0).hypot(y - 40.0);
            if far < 14.0 {
                [150, 150, 165]
            } else if far < 18.0 {
                [20, 18, 22]
            } else if far < 19.6 && y > 40.0 {
                [205, 203, 206]
            } else if (40.0..66.0).contains(&y) && (15.0..75.0).contains(&x) {
                [120, 124, 140]
            } else {
                [232, 232, 234]
            }
        });
        let wish = Wish {
            without: vec![[20, 50], [70, 50]],
            ..WISH
        };
        let drawn = trace(&shoe, &wish).unwrap().draw(80).unwrap();
        // Below the line nothing is left, and the line and what it holds stay.
        assert_eq!(at(&drawn, 45, 59)[3], 0);
        assert_eq!((at(&drawn, 45, 55)[3], at(&drawn, 45, 40)[3]), (255, 255));
    }

    #[test]
    fn a_picture_that_is_clear_already_keeps_its_dark_lines() {
        let mut thin = picture(|x, y| {
            let far = (x - 45.0).hypot(y - 40.0);
            if (28.0..30.0).contains(&far) {
                [12, 10, 14]
            } else {
                [190, 150, 120]
            }
        });
        for (n, pixel) in thin.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let [x, y] = [n % 120, n / 120].map(|n| n as f32 + 0.5);
            if (x - 45.0).hypot(y - 40.0) >= 30.0 {
                *pixel = [0; 4];
            }
        }
        let drawn = trace(&thin, &WISH).unwrap().draw(80).unwrap();
        let seen = [[45, 40], [16, 40], [5, 5]].map(|[x, y]| at(&drawn, x, y)[3]);
        assert_eq!(seen, [255, 255, 0]);
    }

    #[test]
    fn a_part_can_be_cut_out_or_left_away() {
        let picture = picture(ring);
        let block = Wish {
            crop: Some([84, 20, 30, 50]),
            ..WISH
        };
        let traced = trace(&picture, &block).unwrap();
        assert_eq!((traced.width, traced.height), (30.0, 50.0));
        let red = at(&traced.draw(50).unwrap(), 15, 25);
        assert!(
            red.iter()
                .zip([200, 30, 30, 255])
                .all(|(now, was)| now.abs_diff(was) < 3)
        );
        let without = Wish {
            without: vec![[99, 45]],
            ..WISH
        };
        let drawn = trace(&picture, &without).unwrap().draw(80).unwrap();
        assert_eq!((at(&drawn, 99, 45)[3], at(&drawn, 25, 40)[3]), (0, 255));
        let keep = Wish {
            keep: vec![[45, 40]],
            ..WISH
        };
        let drawn = trace(&picture, &keep).unwrap().draw(80).unwrap();
        assert_eq!((at(&drawn, 45, 40)[3], at(&drawn, 2, 2)[3]), (255, 0));
        let all = Wish {
            keep: vec![[2, 2]],
            ..WISH
        };
        assert!(trace(&picture, &all).is_err());
        let ground = Wish {
            background: true,
            ..WISH
        };
        let drawn = trace(&picture, &ground).unwrap().draw(80).unwrap();
        let pixels = drawn.pixels.as_chunks::<4>().0;
        assert!(pixels.iter().all(|pixel| pixel[3] == 255));
    }

    #[test]
    fn the_line_of_a_floor_goes_and_the_figure_on_it_stays() {
        let floor = |x: f32, y: f32| {
            if (69.0..71.0).contains(&y) {
                [150, 150, 156]
            } else if (50.0..60.0).contains(&x) && (20.0..73.0).contains(&y) {
                [30, 30, 60]
            } else {
                [232, 232, 234]
            }
        };
        let drawn = trace(&picture(floor), &WISH).unwrap().draw(80).unwrap();
        let seen = [[10, 69], [90, 70], [55, 40], [55, 70]].map(|[x, y]| at(&drawn, x, y)[3]);
        assert_eq!(seen, [0, 0, 255, 255]);
    }

    #[test]
    fn an_svg_has_every_shape_and_every_fill() {
        let traced = trace(&picture(ring), &WISH).unwrap();
        let svg = traced.svg();
        assert!(svg.starts_with("<svg xmlns") && svg.contains(r#"viewBox="0 0 120 80""#));
        assert_eq!(svg.matches("<path").count(), traced.count());
        let fills = svg.matches("<linearGradient").count();
        assert!(fills > 0);
        assert_eq!(svg.matches("url(#").count(), 2 * fills);
    }

    #[test]
    fn a_wrong_wish_says_what_is_wrong() {
        let picture = picture(ring);
        let crop = Some([100, 0, 60, 40]);
        for (wish, says) in [
            (Wish { detail: 0, ..WISH }, "detail"),
            (Wish { crop, ..WISH }, "120x80"),
            (
                Wish {
                    without: vec![[500, 1]],
                    ..WISH
                },
                "500,1",
            ),
        ] {
            let error = trace(&picture, &wish).unwrap_err().to_string();
            assert!(error.contains(says), "{error}");
        }
        let empty = trace(&self::picture(|_, _| [9; 3]), &WISH).unwrap_err();
        assert!(empty.to_string().contains("nothing"), "{empty}");
    }
}
