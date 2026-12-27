//! Draws a game effect (lightning, slash, flame, burst, hit, dust) as one picture with all its frames.
//!
//! A sheet of frames works in every engine and costs one textured square to show. The same recipe
//! always gives the same picture.

use std::{f32::consts::TAU, thread};

use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use serde::Serialize;

use super::random::{Dice, mix, share};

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
    /// The star of a blow that lands: long points and a few sparks, over at once.
    Hit,
    /// Soft clouds from a foot that lands or runs. It does not glow.
    Dust,
    /// Water thrown up from the ground, in a crown of drops.
    Splash,
    /// The ground breaks under a heavy blow: a flat ring, cracks that glow, stones that fly.
    Slam,
}

impl Kind {
    /// Light is added to what is behind it; dust covers it.
    fn glows(self) -> bool {
        self != Self::Dust
    }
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
    /// Flat shapes with a hard, torn edge, in the colours as they are named, and few frames: drawn, not lit.
    pub ink: bool,
}

impl Recipe {
    pub fn new(kind: Kind) -> Self {
        let (colours, frames, seconds) = match kind {
            // A blow is read in a moment; a longer star looks like a flower.
            Kind::Hit => (["#ffffff", "#ffe08a", "#ff8a2a"], 9, 0.18),
            Kind::Splash => (["#ffffff", "#9fe4ff", "#2f8fd8"], 18, 0.6),
            Kind::Slam => (["#fff0d0", "#ff9a3a", "#7a2a12"], 20, 0.8),
            Kind::Dust => (["#fff3dc", "#c9ae84", "#7d6246"], 16, 0.6),
            _ => (["#fff6d8", "#ffb020", "#e0301c"], 16, 0.5),
        };
        Self {
            kind,
            colours: colours.map(Into::into).into(),
            frames,
            size: 256,
            seconds,
            seed: 1,
            ink: false,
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
    /// Show it with additive blending; without, with normal blending.
    pub glows: bool,
}

/// All frames in one picture, 4 bytes for each pixel.
#[derive(Debug, PartialEq)]
pub struct Drawn {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Drawn {
    /// The same on a ground of one colour, to look at it: black on nothing is not seen.
    pub fn on(mut self, ground: &str) -> Result<Self> {
        let ground = colour(ground)?;
        for pixel in self.pixels.as_chunks_mut::<4>().0 {
            let cover = u32::from(pixel[3]);
            for (own, under) in pixel.iter_mut().zip(ground) {
                *own = ((u32::from(*own) * cover + u32::from(under) * (255 - cover)) / 255) as u8;
            }
            pixel[3] = 255;
        }
        Ok(self)
    }
}

impl Recipe {
    /// Ink: about 12 pictures a second, as by hand. More would look like a machine.
    pub fn in_ink(self) -> Self {
        Self {
            frames: ((self.seconds * 13.0).round() as u32).max(4),
            ink: true,
            ..self
        }
    }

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
            let fine = frame.side / side;
            for (y, line) in pixels[row * side * width * 4..][..side * width * 4]
                .chunks_exact_mut(width * 4)
                .enumerate()
            {
                let target = &mut line[column * side * 4..][..side * 4];
                for (x, pixel) in target.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    *pixel = if self.ink {
                        frame.inked(&colours, [x, y], fine)
                    } else {
                        paint(&colours, frame.heat[y * side + x])
                    };
                }
            }
        }
        Ok(Drawn {
            width: columns * self.size,
            height: rows * self.size,
            pixels,
        })
    }

    /// How to show what [`Recipe::draw`] drew, once it is in this file.
    pub fn sheet(&self, drawn: &Drawn, file: String) -> Sheet {
        Sheet {
            file,
            kind: self.kind,
            columns: drawn.width / self.size,
            rows: drawn.height / self.size,
            frames: self.frames,
            size: self.size,
            seconds: self.seconds,
            looped: self.kind == Kind::Flame,
            glows: self.kind.glows() && !self.ink,
        }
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
        // Hard edges are drawn larger and made smaller.
        let fine = if self.ink { 2 } else { 1 };
        let mut frame = Frame::new(self.size as usize * fine);
        frame.bold = if self.ink { 1.9 } else { 1.0 };
        match self.kind {
            // A loop has no last moment: frame 0 follows the last one.
            Kind::Flame => flame(&mut frame, number as f32 / self.frames as f32, self.seed),
            kind => {
                let time = (number as f32 + 0.5) / self.frames as f32;
                // The last picture of ink is still a shape, not a hair.
                let time = if self.ink { time * 0.86 } else { time };
                match kind {
                    Kind::Lightning => lightning(&mut frame, time, number, self.seed),
                    Kind::Slash => slash(&mut frame, time, self.seed),
                    Kind::Hit => hit(&mut frame, time, self.seed),
                    Kind::Dust => dust(&mut frame, time, self.seed),
                    Kind::Splash => splash(&mut frame, time, self.seed),
                    Kind::Slam => slam(&mut frame, time, self.seed),
                    Kind::Burst | Kind::Flame => burst(&mut frame, time, self.seed),
                }
            }
        }
        if self.ink {
            frame.tear(self.seed ^ mix(u64::from(number)));
        }
        frame.fade_border();
        frame
    }
}

/// How hot each pixel is: 0 is nothing, 1 the middle. Places run from 0 to 1, y down.
struct Frame {
    side: usize,
    /// How much thicker its lines are: thin ones break in ink.
    bold: f32,
    heat: Vec<f32>,
}

impl Frame {
    fn new(side: usize) -> Self {
        Self {
            side,
            bold: 1.0,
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
        let [root, tip] = [root, tip].map(|n| n * self.bold);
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

    /// Every picture has another edge, as when a hand draws each one anew.
    fn tear(&mut self, seed: u64) {
        let (side, noise) = (self.side, Noise(seed));
        for (i, pixel) in self.heat.iter_mut().enumerate() {
            if *pixel > 0.02 {
                let [x, y] = [i % side, i / side].map(|n| n as f32 / side as f32);
                let rough =
                    noise.at(x * 13.0, y * 13.0, 0) * 0.6 + noise.at(x * 34.0, y * 34.0, 0) * 0.4;
                *pixel += (rough - 0.5) * 0.42;
            }
        }
    }

    /// The last colour is the outline, the first the heart; each pixel of the drawing has one of them.
    fn inked(&self, colours: &[Colour], [x, y]: [usize; 2], fine: usize) -> [u8; 4] {
        let mut sum = [0.0_f32; 4];
        for part in 0..fine * fine {
            let place = (y * fine + part / fine) * self.side + x * fine + part % fine;
            let heat = self.heat[place];
            if heat < 0.17 {
                continue;
            }
            let last = colours.len() - 1;
            let step = ((heat - 0.17) / 0.62 * colours.len() as f32) as usize;
            let tone = colours[last - step.min(last)];
            for n in 0..3 {
                sum[n] += f32::from(tone[n]);
            }
            sum[3] += 1.0;
        }
        if sum[3] == 0.0 {
            let [r, g, b] = colours[colours.len() - 1];
            return [r, g, b, 0];
        }
        let [r, g, b] = [0, 1, 2].map(|n| (sum[n] / sum[3]).round() as u8);
        [
            r,
            g,
            b,
            (sum[3] / (fine * fine) as f32 * 255.0).round() as u8,
        ]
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

fn hit(frame: &mut Frame, time: f32, seed: u64) {
    let mut dice = Dice::new(seed, 0);
    let grown = ease(time / 0.4);
    // The points become thin before they become short, so the star snaps shut.
    let thin = 1.0 - smooth(0.2, 1.0, time);
    const POINTS: usize = 8;
    let start = dice.between(0.0, TAU);
    let points: [(f32, f32); POINTS] = std::array::from_fn(|i| {
        let angle = start + (i as f32 + dice.between(-0.22, 0.22)) / POINTS as f32 * TAU;
        let far = if i.is_multiple_of(2) {
            dice.between(0.38, 0.46)
        } else {
            dice.between(0.17, 0.26)
        };
        (angle, far * (0.45 + 0.55 * grown))
    });
    frame.each(|[x, y]| {
        let (x, y) = (x - 0.5, y - 0.5);
        let core = 1.4 - x.hypot(y) / (0.085 * thin).max(1e-4) * 0.9;
        points.iter().fold(core.max(0.0), |heat, (angle, far)| {
            let along = (x * angle.cos() + y * angle.sin()) / far;
            if !(0.0..1.0).contains(&along) {
                return heat;
            }
            let aside = (y * angle.cos() - x * angle.sin()).abs();
            let wide = 0.055 * thin * (1.0 - along).powf(1.4);
            heat.max((1.0 - aside / wide.max(1e-4)) * 2.2 * (1.0 - along * 0.45))
        }) * smooth(0.0, 0.15, thin)
    });
    for _ in 0..9 {
        let angle = dice.between(0.0, TAU);
        let far = dice.between(0.26, 0.45) * grown;
        let [near, end] = [far * (0.72 + 0.25 * time), far]
            .map(|r| [0.5 + angle.cos() * r, 0.5 + angle.sin() * r]);
        let thick = 0.008 * thin;
        frame.line(end, near, [thick, thick * 0.3], thin);
    }
}

fn dust(frame: &mut Frame, time: f32, seed: u64) {
    /// Where the ground is in a frame.
    const GROUND: f32 = 0.88;
    let mut dice = Dice::new(seed, 0);
    let grown = 1.0 - (1.0 - time).powi(3);
    let noise = Noise(seed);
    // Away to both sides. Each cloud lives its own time and then shrinks: together they would only fade.
    let clouds: [[f32; 3]; 14] = std::array::from_fn(|i| {
        let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
        let out = ((i / 2) as f32 + dice.between(0.2, 0.9)) / 7.0;
        let high = dice.between(0.02, 0.3) * (1.0 - out * 0.6);
        let life = dice.between(0.7, 1.0);
        let wide = dice.between(0.1, 0.17) * (1.1 - 0.4 * out);
        let wide = wide * (0.5 + 0.5 * grown) * (1.0 - smooth(0.45 * life, life, time));
        [
            0.5 + side * (0.03 + out * 0.36 * grown),
            GROUND - wide * 0.75 - high * grown,
            wide,
        ]
    });
    frame.each(|[x, y]| {
        let rough = noise.at(x * 14.0, y * 14.0 + time * 2.0, 0) - 0.5;
        // The nearest cloud gives the light, so each keeps its own round shape.
        let (inside, light) = clouds
            .iter()
            .filter(|[.., wide]| *wide > 0.004)
            .map(|[cx, cy, wide]| {
                let (dx, dy) = ((x - cx) / wide, (y - cy) / wide);
                (1.0 - dx.hypot(dy), 0.45 - dy * 0.85 - dx * 0.35)
            })
            .fold(
                (f32::MIN, 0.0),
                |best, one| if one.0 > best.0 { one } else { best },
            );
        let body = smooth(0.0, 0.16, inside + rough * 0.3) * smooth(GROUND + 0.04, GROUND, y);
        body * (0.45 + 0.55 * light.clamp(0.0, 1.0))
    });
}

fn splash(frame: &mut Frame, time: f32, seed: u64) {
    const GROUND: f32 = 0.86;
    let mut dice = Dice::new(seed, 0);
    let noise = Noise(seed);
    // A sheet of water that rises, tears, and falls.
    let up = (time * std::f32::consts::PI).sin().max(0.0).powf(0.7);
    let wide = 0.10 + 0.27 * ease(time * 1.2);
    let left = 1.0 - smooth(0.35, 0.8, time);
    frame.each(|[x, y]| {
        let over = (x - 0.5) / wide;
        if over.abs() > 1.25 || y > GROUND + 0.03 {
            return 0.0;
        }
        let teeth = noise.at(x * 38.0, 3.0 + time * 2.0, 0).powi(2) * 0.8
            + noise.at(x * 90.0, 9.0, 0) * 0.3;
        // Highest at both sides: a crown seen from the front.
        let high = 0.30 * up * (0.35 + 0.65 * over.abs().min(1.0).powi(2)) * (0.35 + teeth);
        let high = high * smooth(1.25, 0.95, over.abs());
        let inside = (GROUND - y) / high.max(1e-4);
        if !(-0.2..1.0).contains(&inside) {
            return 0.0;
        }
        let strands = noise.at(x * 40.0, y * 7.0 + time * 3.0, 0);
        let edge = smooth(1.0, 0.86, inside) * smooth(-0.2, 0.0, inside);
        // Thin water: only its edge and a few strands are white.
        edge * (0.10 + 0.8 * smooth(0.55, 0.95, inside) + 0.45 * smooth(0.55, 0.8, strands)) * left
    });
    // Thick drops of ink would cover the one who stands there.
    let drops = if frame.bold > 1.0 { 44 } else { 110 };
    for _ in 0..drops {
        let side = dice.between(-1.0, 1.0);
        let speed = dice.between(0.35, 1.0);
        let start = dice.between(0.0, 0.16);
        let age = (time - start).max(0.0);
        let at = |age: f32| {
            [
                0.5 + side * (0.05 + 0.46 * age * (0.6 + 0.4 * speed)),
                GROUND - 2.15 * speed * age + 2.1 * age * age,
            ]
        };
        let (now, before) = (at(age), at((age - 0.035).max(0.0)));
        if age <= 0.0 || now[1] > GROUND + 0.02 {
            continue;
        }
        let thick = dice.between(0.002, 0.0095) * (1.0 - age * 0.6);
        frame.line(now, before, [thick, thick * 0.3], 0.95);
    }
}

fn slam(frame: &mut Frame, time: f32, seed: u64) {
    /// The ground is seen from the side: a circle on it is this flat.
    const FLAT: f32 = 0.26;
    const GROUND: f32 = 0.80;
    let mut dice = Dice::new(seed, 0);
    let noise = Noise(seed);
    let grown = ease(time / 0.55);
    let fade = 1.0 - smooth(0.35, 0.95, time);
    frame.each(|[x, y]| {
        let (dx, dy) = (x - 0.5, (y - GROUND) / FLAT);
        let far = dx.hypot(dy);
        let rough = noise.at(
            dx / far.max(1e-4) * 4.0 + 9.0,
            dy / far.max(1e-4) * 4.0 + 9.0,
            0,
        );
        let ring = 1.0 - (far - 0.43 * grown * (0.88 + 0.12 * rough)).abs() / (0.05 * fade + 0.006);
        let ring = ring * smooth(time * 0.9 - 0.2, time * 0.9 + 0.1, rough) * fade;
        // The flash stands on the ground.
        let up = (GROUND - y).max(0.0);
        let flash = (1.3 - dx.abs() / (0.13 * (1.0 - up / 0.5).max(0.0) + 0.01))
            * smooth(0.5, 0.1, up)
            * smooth(-0.05, 0.0, GROUND + 0.03 - y)
            * (1.0 - smooth(0.0, 0.28, time));
        ring.max(flash).max(0.0)
    });
    for i in 0..9 {
        let angle = (i as f32 + dice.between(-0.3, 0.3)) / 9.0 * TAU;
        let far = dice.between(0.26, 0.44) * grown;
        let end = [0.5 + angle.cos() * far, GROUND + angle.sin() * far * FLAT];
        let crack = jagged([0.5, GROUND], end, 0.03, 3, &mut dice);
        let last = (crack.len() - 1) as f32;
        for (n, pair) in crack.windows(2).enumerate() {
            let wide = [n, n + 1].map(|n| 0.006 * (1.0 - n as f32 / last) + 0.0008);
            frame.line(pair[0], pair[1], wide, 0.9 * (1.0 - smooth(0.5, 1.0, time)));
        }
    }
    for _ in 0..26 {
        let side = dice.between(-1.0, 1.0);
        let speed = dice.between(0.4, 1.0);
        let at = |age: f32| {
            [
                0.5 + side * (0.04 + 0.42 * age),
                GROUND - 1.9 * speed * age + 2.3 * age * age,
            ]
        };
        let (now, before) = (at(time), at((time - 0.03).max(0.0)));
        if now[1] > GROUND + 0.04 {
            continue;
        }
        let thick = dice.between(0.004, 0.012) * (1.0 - time * 0.7);
        frame.line(now, before, [thick, thick * 0.5], 0.8 * fade);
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

pub(super) fn colour(text: &str) -> Result<Colour> {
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

    const ALL: [Kind; 6] = [
        Kind::Lightning,
        Kind::Slash,
        Kind::Flame,
        Kind::Burst,
        Kind::Hit,
        Kind::Dust,
    ];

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
    fn on_a_ground_nothing_is_clear_and_what_covers_stays() {
        let drawn = Drawn {
            width: 3,
            height: 1,
            pixels: vec![9, 9, 9, 0, 10, 20, 30, 255, 0, 0, 0, 51],
        };
        let on = drawn.on("#648296").unwrap();
        assert_eq!(
            on.pixels,
            [100, 130, 150, 255, 10, 20, 30, 255, 80, 104, 120, 255]
        );
    }

    #[test]
    fn ink_is_made_of_its_colours_only() {
        for kind in ALL {
            let recipe = small(kind).in_ink();
            let drawn = recipe.draw().unwrap();
            assert!(recipe.frames < Recipe::new(kind).frames);
            let mut colours: Vec<_> = drawn
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|pixel| pixel[3] == 255)
                .copied()
                .collect();
            let all = colours.len();
            colours.sort_unstable();
            let mut runs: Vec<usize> = colours.chunk_by(|a, b| a == b).map(<[_]>::len).collect();
            runs.sort_unstable_by(|a, b| b.cmp(a));
            let flat: usize = runs.iter().take(4).sum();
            assert!(all > 0 && flat * 2 > all, "{kind:?}: {flat} of {all}");
        }
    }

    #[test]
    fn a_flame_runs_on_from_its_last_frame_and_the_others_end() {
        let flame = small(Kind::Flame).heat();
        let steps = flame.windows(2).map(|pair| change(&pair[0], &pair[1]));
        let largest = steps.fold(0.0, f32::max);
        assert!(change(&flame[15], &flame[0]) <= largest * 1.2);
        for kind in [
            Kind::Lightning,
            Kind::Slash,
            Kind::Burst,
            Kind::Hit,
            Kind::Dust,
        ] {
            let frames = small(kind).heat();
            let last = &frames[frames.len() - 1];
            assert!(change(last, &Frame::new(64)) < 0.01, "{kind:?}");
        }
    }

    #[test]
    fn a_sheet_is_as_large_as_it_says() {
        let recipe = Recipe {
            frames: 10,
            ..small(Kind::Burst)
        };
        let drawn = recipe.draw().unwrap();
        let sheet = recipe.sheet(&drawn, "burst.png".into());
        assert_eq!((sheet.columns, sheet.rows, sheet.looped), (4, 3, false));
        assert_eq!((drawn.width, drawn.height), (256, 192));
        assert_eq!(drawn.pixels.len(), 256 * 192 * 4);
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
    }
}
