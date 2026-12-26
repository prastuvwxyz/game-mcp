//! Draws a game effect (lightning, slash, flame, burst) as one picture with all its frames.
//!
//! A sheet of frames works in every engine and costs one textured square to show. The same recipe
//! always gives the same picture.

use std::{f32::consts::TAU, fs, io::BufWriter, path::Path, thread};

use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use serde::Serialize;

type Colour = [u8; 3];
type Spot = [f32; 2];

/// The longest side of a sheet; phones do not show larger textures.
const MAX_SIDE: u32 = 4096;
/// Nothing is drawn in this share at the border of a frame, so frames never leak into each other.
const BORDER: f32 = 0.03;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A bolt from the top to the bottom, with branches.
    Lightning,
    /// The trail of a blade.
    Slash,
    /// A fire that burns without an end: its last frame runs on into the first.
    Flame,
    /// A flash with a ring and sparks.
    Burst,
}

/// What to draw.
#[derive(Debug, Clone)]
pub struct Recipe {
    pub kind: Kind,
    /// From the hot middle to the edge, as #rrggbb.
    pub colours: Vec<String>,
    pub frames: u32,
    /// Side of one frame in pixels.
    pub size: u32,
    pub seconds: f32,
    /// Another number gives another shape.
    pub seed: u64,
}

impl Recipe {
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            colours: ["#fff6d8", "#ffb020", "#e0301c"].map(Into::into).into(),
            frames: 16,
            size: 256,
            seconds: 0.5,
            seed: 1,
        }
    }
}

/// How to show the sheet.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sheet {
    pub file: String,
    pub kind: Kind,
    pub columns: u32,
    pub rows: u32,
    pub frames: u32,
    pub size: u32,
    pub seconds: f32,
    pub looped: bool,
}

/// All frames in one picture, 4 bytes for each pixel.
pub struct Drawn {
    pub columns: u32,
    pub rows: u32,
    pub pixels: Vec<u8>,
}

impl Recipe {
    pub fn draw(&self) -> Result<Drawn> {
        ensure!(
            (1..=256).contains(&self.frames),
            "frames must be from 1 to 256"
        );
        ensure!(
            (16..=1024).contains(&self.size),
            "size must be from 16 to 1024 pixels"
        );
        ensure!(
            self.seconds.is_finite() && self.seconds > 0.0,
            "seconds must be more than 0"
        );
        let colours = self
            .colours
            .iter()
            .map(|text| colour(text))
            .collect::<Result<Vec<_>>>()?;
        ensure!(!colours.is_empty(), "name at least one colour");
        let columns = (1..).find(|n| n * n >= self.frames).unwrap_or(1);
        let rows = self.frames.div_ceil(columns);
        ensure!(
            columns * self.size <= MAX_SIDE,
            "{} frames of {} pixels make a sheet wider than {MAX_SIDE}; use fewer or smaller ones",
            self.frames,
            self.size
        );
        let frames = self.heat();
        let (side, width) = (self.size as usize, (columns * self.size) as usize);
        let mut pixels = vec![0; width * rows as usize * side * 4];
        for (number, frame) in frames.iter().enumerate() {
            let (column, row) = (number % columns as usize, number / columns as usize);
            for (y, line) in frame.heat.chunks_exact(side).enumerate() {
                let start = ((row * side + y) * width + column * side) * 4;
                let target = pixels[start..start + side * 4].as_chunks_mut::<4>().0;
                for (pixel, &heat) in target.iter_mut().zip(line) {
                    *pixel = paint(&colours, heat);
                }
            }
        }
        Ok(Drawn {
            columns,
            rows,
            pixels,
        })
    }

    /// Draws the sheet and writes it as a PNG.
    pub fn save(&self, file: &Path) -> Result<Sheet> {
        ensure!(
            file.extension()
                .is_some_and(|kind| kind.eq_ignore_ascii_case("png")),
            "the sheet is a .png file"
        );
        let drawn = self.draw()?;
        let about = || format!("could not write {}", file.display());
        let mut encoder = png::Encoder::new(
            BufWriter::new(fs::File::create(file).with_context(about)?),
            drawn.columns * self.size,
            drawn.rows * self.size,
        );
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .and_then(|mut writer| {
                writer.write_image_data(&drawn.pixels)?;
                writer.finish()
            })
            .with_context(about)?;
        Ok(Sheet {
            file: file.display().to_string(),
            kind: self.kind,
            columns: drawn.columns,
            rows: drawn.rows,
            frames: self.frames,
            size: self.size,
            seconds: self.seconds,
            looped: self.kind == Kind::Flame,
        })
    }

    /// Every frame, drawn on all cores.
    fn heat(&self) -> Vec<Frame> {
        let workers = thread::available_parallelism().map_or(1, usize::from);
        let numbers: Vec<u32> = (0..self.frames).collect();
        thread::scope(|scope| {
            let parts: Vec<_> = numbers
                .chunks(numbers.len().div_ceil(workers))
                .map(|part| scope.spawn(|| part.iter().map(|&n| self.frame(n)).collect::<Vec<_>>()))
                .collect();
            parts
                .into_iter()
                .flat_map(|part| part.join().expect("drawing does not panic"))
                .collect()
        })
    }

    fn frame(&self, number: u32) -> Frame {
        let mut frame = Frame::new(self.size as usize);
        match self.kind {
            // A loop has no last moment: frame 0 follows the last one.
            Kind::Flame => flame(&mut frame, number as f32 / self.frames as f32, self.seed),
            kind => {
                let time = (number as f32 + 0.5) / self.frames as f32;
                match kind {
                    Kind::Lightning => lightning(&mut frame, time, number, self.seed),
                    Kind::Slash => slash(&mut frame, time, self.seed),
                    Kind::Burst | Kind::Flame => burst(&mut frame, time, self.seed),
                }
            }
        }
        frame.fade_border();
        frame
    }
}

/// How hot each pixel is: 0 is nothing, 1 the middle. Places run from 0 to 1, y down.
struct Frame {
    side: usize,
    heat: Vec<f32>,
}

impl Frame {
    fn new(side: usize) -> Self {
        Self {
            side,
            heat: vec![0.0; side * side],
        }
    }

    fn each(&mut self, heat: impl Fn(Spot) -> f32) {
        let side = self.side;
        for (i, pixel) in self.heat.iter_mut().enumerate() {
            let spot = [i % side, i / side].map(|n| (n as f32 + 0.5) / side as f32);
            *pixel = pixel.max(heat(spot));
        }
    }

    /// A glowing line, thinner towards `b` when `tip` is smaller. Only pixels near it are visited.
    fn line(&mut self, a: Spot, b: Spot, [root, tip]: [f32; 2], strength: f32) {
        let reach = root.max(tip) * 7.0;
        let span = |axis: usize| {
            let low = (a[axis].min(b[axis]) - reach).max(0.0) * self.side as f32;
            let high = (a[axis].max(b[axis]) + reach).clamp(0.0, 1.0) * self.side as f32;
            low as usize..high as usize
        };
        let (d, columns) = ([b[0] - a[0], b[1] - a[1]], span(0));
        let long = (d[0] * d[0] + d[1] * d[1]).max(1e-9);
        for y in span(1) {
            for x in columns.clone() {
                let p = [x, y].map(|n| (n as f32 + 0.5) / self.side as f32);
                let along = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / long).clamp(0.0, 1.0);
                let away = (p[0] - a[0] - along * d[0]).hypot(p[1] - a[1] - along * d[1]);
                let wide = root + (tip - root) * along;
                // A solid middle with a wide, weak glow.
                let far = away / wide.max(1e-5);
                let heat = (1.3 - far * 0.45).max(0.42 * (1.0 - far / 7.0).max(0.0).powi(2));
                let pixel = &mut self.heat[y * self.side + x];
                *pixel = pixel.max(heat * strength);
            }
        }
    }

    fn fade_border(&mut self) {
        let side = self.side;
        for (i, pixel) in self.heat.iter_mut().enumerate() {
            let edge = [i % side, i / side]
                .map(|n| n.min(side - 1 - n) as f32 / side as f32)
                .into_iter()
                .fold(f32::INFINITY, f32::min);
            *pixel *= smooth(0.0, BORDER, edge);
        }
    }
}

fn lightning(frame: &mut Frame, time: f32, number: u32, seed: u64) {
    // A new way every second frame: a bolt that slides looks like a snake.
    let mut dice = Dice::new(seed, u64::from(number / 2));
    let strength =
        (1.0 - smooth(0.35, 1.0, time)) * if number.is_multiple_of(2) { 1.0 } else { 0.8 };
    let bolt = jagged(
        [0.5, 0.05],
        [0.5 + dice.between(-0.08, 0.08), 0.95],
        0.13,
        6,
        &mut dice,
    );
    let width = 0.011;
    for pair in bolt.windows(2) {
        frame.line(pair[0], pair[1], [width; 2], strength);
    }
    for _ in 0..6 {
        let from = bolt[dice.below(bolt.len() * 3 / 4)];
        let side = if dice.between(0.0, 1.0) < 0.5 {
            -1.0
        } else {
            1.0
        };
        let to = [
            from[0] + side * dice.between(0.10, 0.30),
            from[1] + dice.between(0.08, 0.26),
        ];
        let branch = jagged(from, to, 0.05, 4, &mut dice);
        let last = (branch.len() - 1) as f32;
        for (i, pair) in branch.windows(2).enumerate() {
            let thin = [i, i + 1].map(|n| width * 0.6 * (1.0 - n as f32 / last) + 0.001);
            frame.line(pair[0], pair[1], thin, strength * 0.85);
        }
    }
}

/// A line broken in the middle again and again, each time half as far aside.
fn jagged(a: Spot, b: Spot, aside: f32, times: u32, dice: &mut Dice) -> Vec<Spot> {
    let mut line = vec![a, b];
    let mut aside = aside;
    for _ in 0..times {
        let mut finer = Vec::with_capacity(line.len() * 2);
        for pair in line.windows(2) {
            let ([ax, ay], [bx, by]) = (pair[0], pair[1]);
            let push = dice.between(-aside, aside);
            let long = (bx - ax).hypot(by - ay).max(1e-6);
            finer.push(pair[0]);
            finer.push([
                (ax + bx) / 2.0 - (by - ay) / long * push,
                (ay + by) / 2.0 + (bx - ax) / long * push,
            ]);
        }
        finer.push(b);
        line = finer;
        aside *= 0.55;
    }
    line
}

fn slash(frame: &mut Frame, time: f32, seed: u64) {
    // The blade runs ahead; its trail follows and closes up behind it.
    let head = ease(time / 0.45);
    let tail = ((time - 0.25) / 0.75).max(0.0).powf(1.3);
    let fade = 1.0 - smooth(0.6, 1.0, time);
    let noise = Noise(seed);
    frame.each(|[x, y]| {
        // A flat circle that is turned a little, so it reads as a swing and not as a ring.
        let (x, y) = (x - 0.5, y - 0.5);
        let (x, y) = (x * 0.94 + y * 0.34, (y * 0.94 - x * 0.34) * 1.35);
        let radius = x.hypot(y);
        let turn = (y.atan2(x) / TAU + 0.5 + 0.22).fract() / 0.62;
        if turn > head || turn < tail || head <= tail {
            return 0.0;
        }
        let along = (turn - tail) / (head - tail);
        // Widest just behind the point of the blade.
        let point = smooth(0.0, 0.3, 1.0 - along).sqrt();
        let wide = 0.21 * (turn * TAU / 2.0).sin().max(0.0).sqrt() * along * point;
        let deep = (0.42 - radius) / wide.max(1e-4);
        if !(-0.12..1.0).contains(&deep) {
            return 0.0;
        }
        let streaks = noise.at(turn * 5.0, radius * 90.0, 0);
        let body = (1.0 - deep).powf(1.4) * (0.72 + 0.55 * streaks);
        body * smooth(-0.12, 0.04, deep) * 1.25 * along.sqrt() * fade
    });
}

fn flame(frame: &mut Frame, time: f32, seed: u64) {
    /// Cells of noise that pass in one loop; the noise repeats after as many.
    const RISE: i32 = 4;
    let noise = Noise(seed);
    frame.each(|[x, y]| {
        let (x, up) = ((x - 0.5) * 2.0, (0.93 - y) / 0.86);
        if !(0.0..1.0).contains(&up) {
            return 0.0;
        }
        let rise = up * 3.0 - time * RISE as f32;
        let sway = noise.at(x * 1.2 + 9.0, rise, RISE) - 0.5;
        let bite = noise.at(x * 3.2, rise * 1.0, RISE) * 0.6
            + noise.at(x * 6.5 + 40.0, rise * 2.0, RISE * 2) * 0.4;
        let x = x + sway * 1.1 * up;
        let wide = 0.62 * (up / 0.16).min(1.0).powf(0.5) * (1.0 - up).powf(0.75);
        let inside = 1.0 - x.abs() / wide.max(1e-4);
        (inside * 1.5 - up * 0.35 - bite * (0.35 + up * 1.1) + 0.12).clamp(0.0, 1.2)
    });
}

fn burst(frame: &mut Frame, time: f32, seed: u64) {
    let grown = 1.0 - (1.0 - time).powi(3);
    let fade = 1.0 - smooth(0.45, 1.0, time);
    let noise = Noise(seed);
    frame.each(|[x, y]| {
        let (x, y) = (x - 0.5, y - 0.5);
        let radius = x.hypot(y);
        let flash = (-(radius / (0.05 + 0.16 * grown)).powi(2)).exp() * 1.5 * (1.0 - time).powi(3);
        // Taken on a circle, so the ring has no seam.
        let rough = noise.at(
            x / radius.max(1e-4) * 2.5 + 7.0,
            y / radius.max(1e-4) * 2.5 + 7.0,
            0,
        );
        let ring =
            1.0 - (radius - 0.27 * grown - 0.05 * rough).abs() / (0.07 * (1.0 - time) + 0.004);
        // The ring breaks into pieces while it grows.
        let ring = ring * smooth(time * 0.75 - 0.15, time * 0.75 + 0.1, rough);
        flash.max(ring * 0.9 * fade)
    });
    let mut dice = Dice::new(seed, 0);
    const SPARKS: u32 = 18;
    for i in 0..SPARKS {
        let angle = (i as f32 + dice.between(-0.35, 0.35)) / SPARKS as f32 * TAU;
        let far = dice.between(0.33, 0.47);
        let thick = dice.between(0.006, 0.014) * (1.0 - time);
        let [near, end] = [far * grown * (0.5 + 0.45 * time), far * grown]
            .map(|r| [0.5 + angle.cos() * r, 0.5 + angle.sin() * r]);
        // The point is outside, where the spark flies to.
        frame.line(end, near, [thick, thick * 0.2], fade);
    }
}

/// Random numbers that are the same on every machine.
struct Dice(u64);

impl Dice {
    fn new(seed: u64, part: u64) -> Self {
        Self(mix(seed ^ mix(part.wrapping_add(1))))
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        self.0 = mix(self.0);
        low + share(self.0) * (high - low)
    }

    fn below(&mut self, count: usize) -> usize {
        ((self.between(0.0, 1.0) * count as f32) as usize).min(count.saturating_sub(1))
    }
}

/// Soft hills between random heights at whole places.
struct Noise(u64);

impl Noise {
    /// From 0 to 1. Repeats after `period` in y, unless that is 0.
    fn at(&self, x: f32, y: f32, period: i32) -> f32 {
        let (column, row) = (x.floor(), y.floor());
        let [across, down] = [x - column, y - row].map(|n| n * n * (3.0 - 2.0 * n));
        let height = |i: i32, j: i32| {
            let j = row as i32 + j;
            let j = if period > 0 { j.rem_euclid(period) } else { j };
            let place = (u64::from((column as i32 + i) as u32) << 32) | u64::from(j as u32);
            share(mix(self.0 ^ mix(place)))
        };
        let line = |j| height(0, j) + (height(1, j) - height(0, j)) * across;
        line(0) + (line(1) - line(0)) * down
    }
}

/// SplitMix64.
fn mix(n: u64) -> u64 {
    let n = n.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    n ^ (n >> 31)
}

/// The top bits as a number from 0 to 1.
fn share(n: u64) -> f32 {
    (n >> 40) as f32 / (1 << 24) as f32
}

fn smooth(low: f32, high: f32, x: f32) -> f32 {
    let n = ((x - low) / (high - low)).clamp(0.0, 1.0);
    n * n * (3.0 - 2.0 * n)
}

/// Fast at first, then slower.
fn ease(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(2)
}

/// Clear pixels keep the colour of the edge: a black one would draw a dark line around the effect.
fn paint(colours: &[Colour], heat: f32) -> [u8; 4] {
    let last = colours.len() - 1;
    let place = (1.0 - heat.clamp(0.0, 1.0)) * last as f32;
    let from = place as usize;
    let part = place - from as f32;
    let (a, b) = (colours[from], colours[(from + 1).min(last)]);
    let [r, g, b] = [0, 1, 2]
        .map(|k| (f32::from(a[k]) + (f32::from(b[k]) - f32::from(a[k])) * part).round() as u8);
    [r, g, b, (smooth(0.0, 0.45, heat) * 255.0).round() as u8]
}

fn colour(text: &str) -> Result<Colour> {
    let wrong = || format!("{text} is not a colour such as #ffb020");
    let digits = text
        .strip_prefix('#')
        .filter(|digits| digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()))
        .with_context(wrong)?;
    let all = u32::from_str_radix(digits, 16).ok().with_context(wrong)?;
    let [_, r, g, b] = all.to_be_bytes();
    Ok([r, g, b])
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Kind; 4] = [Kind::Lightning, Kind::Slash, Kind::Flame, Kind::Burst];

    fn small(kind: Kind) -> Recipe {
        Recipe {
            size: 64,
            ..Recipe::new(kind)
        }
    }

    /// How different two frames are, for each pixel.
    fn change(a: &Frame, b: &Frame) -> f32 {
        let sum: f32 = a.heat.iter().zip(&b.heat).map(|(a, b)| (a - b).abs()).sum();
        sum / a.heat.len() as f32
    }

    #[test]
    fn every_effect_is_seen_and_leaves_the_border_of_its_frames_clear() {
        for kind in ALL {
            let frames = small(kind).heat();
            let hottest = |frame: &Frame| frame.heat.iter().copied().fold(0.0, f32::max);
            assert!(frames[1..8].iter().all(|f| hottest(f) > 0.7), "{kind:?}");
            for frame in &frames {
                let clear = (0..64 * 64)
                    .filter(|i| [i % 64, i / 64].iter().any(|n| [0, 63].contains(n)))
                    .all(|i| frame.heat[i] == 0.0);
                assert!(clear, "{kind:?}");
            }
        }
    }

    #[test]
    fn one_recipe_gives_one_picture_and_another_seed_another() {
        for kind in ALL {
            let first = small(kind).draw().unwrap().pixels;
            assert!(first == small(kind).draw().unwrap().pixels, "{kind:?}");
            let other = Recipe {
                seed: 2,
                ..small(kind)
            };
            assert!(first != other.draw().unwrap().pixels, "{kind:?}");
        }
    }

    #[test]
    fn a_flame_runs_on_from_its_last_frame_and_the_others_end() {
        let flame = small(Kind::Flame).heat();
        let steps = flame.windows(2).map(|pair| change(&pair[0], &pair[1]));
        let largest = steps.fold(0.0, f32::max);
        assert!(change(&flame[15], &flame[0]) <= largest * 1.2);
        for kind in [Kind::Lightning, Kind::Slash, Kind::Burst] {
            let last = &small(kind).heat()[15];
            assert!(change(last, &Frame::new(64)) < 0.01, "{kind:?}");
        }
    }

    #[test]
    fn a_sheet_is_as_large_as_it_says() {
        let recipe = Recipe {
            frames: 10,
            ..small(Kind::Burst)
        };
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("burst.png");
        let sheet = recipe.save(&file).unwrap();
        assert_eq!((sheet.columns, sheet.rows, sheet.looped), (4, 3, false));
        let reader = png::Decoder::new(std::io::BufReader::new(fs::File::open(&file).unwrap()));
        let reader = reader.read_info().unwrap();
        assert_eq!((reader.info().width, reader.info().height), (256, 192));
    }

    #[test]
    fn a_wrong_recipe_is_refused() {
        let base = || small(Kind::Burst);
        let wrong = [
            Recipe {
                frames: 0,
                ..base()
            },
            Recipe { size: 9, ..base() },
            Recipe {
                size: 1024,
                frames: 25,
                ..base()
            },
            Recipe {
                seconds: f32::NAN,
                ..base()
            },
            Recipe {
                colours: vec![],
                ..base()
            },
            Recipe {
                colours: vec!["red".into()],
                ..base()
            },
            Recipe {
                colours: vec!["#+fffff".into()],
                ..base()
            },
        ];
        for recipe in wrong {
            assert!(recipe.draw().is_err(), "{recipe:?}");
        }
        assert!(base().save(Path::new("burst.jpg")).is_err());
    }
}
