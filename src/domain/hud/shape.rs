//! Simple shapes as SVG and as pixels: the parts of icons and frames.

use std::{f32::consts::TAU, fmt::Write};

use anyhow::{Context, Result, bail, ensure};

pub type Spot = [f32; 2];

/// What a shape is painted with; the skin knows the colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paint {
    Main,
    Second,
    Light,
    Dark,
    Line,
    /// Takes away what is under it.
    Cut,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Form {
    /// A closed line, filled.
    Area(Vec<Spot>),
    /// An open line of this width, round at its ends.
    Stroke(Vec<Spot>, f32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub form: Form,
    pub paint: Paint,
}

impl Shape {
    pub fn area(points: Vec<Spot>, paint: Paint) -> Self {
        Self {
            form: Form::Area(points),
            paint,
        }
    }

    pub fn stroke(points: Vec<Spot>, width: f32, paint: Paint) -> Self {
        Self {
            form: Form::Stroke(points, width),
            paint,
        }
    }

    pub fn dot(at: Spot, radius: f32, paint: Paint) -> Self {
        Self::area(circle(at, radius), paint)
    }

    /// Reads one part of a line of `icons.txt`, such as `-c 8,11 2.3`.
    pub fn parse(text: &str) -> Result<Self> {
        let text = text.trim();
        let (paint, text) = match text.as_bytes().first() {
            Some(b'-') => (Paint::Cut, &text[1..]),
            Some(b'+') => (Paint::Second, &text[1..]),
            _ => (Paint::Main, text),
        };
        let mut words = text.split_whitespace();
        let kind = words.next().context("an empty shape")?;
        let (mut numbers, mut spots) = (Vec::new(), Vec::new());
        // A loop, not a map: a word is a point or a number, and may be neither.
        for word in words {
            match word.split_once(',') {
                Some((x, y)) => spots.push([x.parse()?, y.parse()?]),
                None => numbers.push(word.parse::<f32>()?),
            }
        }
        let number = |i: usize| numbers.get(i).copied().context("a number is missing");
        ensure!(!spots.is_empty(), "a shape without points");
        let form = match kind {
            "p" => Form::Area(spots),
            "s" => Form::Area(smooth(&spots)),
            "c" => Form::Area(circle(spots[0], number(0)?)),
            "l" => Form::Stroke(spots, number(0)?),
            "o" => {
                let mut ring = circle(spots[0], number(0)?);
                ring.push(ring[0]);
                Form::Stroke(ring, number(1)?)
            }
            _ => bail!("unknown shape {kind}"),
        };
        Ok(Self { form, paint })
    }

    /// How far a place is inside; below 0 it is outside.
    pub fn depth(&self, at: Spot) -> f32 {
        match &self.form {
            Form::Stroke(points, width) => width / 2.0 - to_line(points.windows(2), at),
            Form::Area(points) => {
                let far = to_line(points.windows(2), at).min(to_line(
                    [[points[points.len() - 1], points[0]].as_slice()].into_iter(),
                    at,
                ));
                if holds(points, at) { far } else { -far }
            }
        }
    }

    /// As a path; `grow` makes it fatter on all sides, for the line around it.
    pub fn svg(&self, colour: &str, grow: f32) -> String {
        let points = match &self.form {
            Form::Area(points) | Form::Stroke(points, _) => path(points),
        };
        match self.form {
            Form::Area(_) if grow > 0.0 => format!(
                "<path d='{points}Z' fill='{colour}' stroke='{colour}' stroke-width='{}' stroke-linejoin='round'/>",
                short(grow * 2.0)
            ),
            Form::Area(_) => format!("<path d='{points}Z' fill='{colour}'/>"),
            Form::Stroke(_, width) => format!(
                "<path d='{points}' fill='none' stroke='{colour}' stroke-width='{}' stroke-linecap='round' stroke-linejoin='round'/>",
                short(width + grow * 2.0)
            ),
        }
    }
}

fn path(points: &[Spot]) -> String {
    points
        .iter()
        .enumerate()
        .fold(String::new(), |mut text, (i, [x, y])| {
            let _ = write!(
                text,
                "{}{} {}",
                if i == 0 { 'M' } else { 'L' },
                short(*x),
                short(*y)
            );
            text
        })
}

/// One digit behind the point is a hundredth of what anybody sees here.
pub fn short(number: f32) -> String {
    let rounded = (number * 10.0).round() / 10.0;
    // Without the minus of -0.
    (rounded + 0.0).to_string()
}

pub fn circle(at: Spot, radius: f32) -> Vec<Spot> {
    const CORNERS: usize = 28;
    (0..CORNERS)
        .map(|i| {
            let turn = i as f32 / CORNERS as f32 * TAU;
            [at[0] + radius * turn.cos(), at[1] + radius * turn.sin()]
        })
        .collect()
}

/// A soft closed line through the points (Catmull-Rom).
fn smooth(points: &[Spot]) -> Vec<Spot> {
    const PIECES: usize = 6;
    let count = points.len();
    let at = |i: usize| points[i % count];
    (0..count)
        .flat_map(|i| (0..PIECES).map(move |piece| (i, piece as f32 / PIECES as f32)))
        .map(|(i, t)| {
            let (a, b, c, d) = (at(i + count - 1), at(i), at(i + 1), at(i + 2));
            [0, 1].map(|k| {
                0.5 * (2.0 * b[k]
                    + (c[k] - a[k]) * t
                    + (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]) * t * t
                    + (3.0 * b[k] - a[k] - 3.0 * c[k] + d[k]) * t * t * t)
            })
        })
        .collect()
}

fn to_line<'a>(sides: impl Iterator<Item = &'a [Spot]>, at: Spot) -> f32 {
    sides
        .map(|side| {
            let (a, b) = (side[0], side[1]);
            let way = [b[0] - a[0], b[1] - a[1]];
            let long = way[0] * way[0] + way[1] * way[1];
            let share = if long > 0.0 {
                (((at[0] - a[0]) * way[0] + (at[1] - a[1]) * way[1]) / long).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (at[0] - a[0] - way[0] * share).hypot(at[1] - a[1] - way[1] * share)
        })
        .fold(f32::INFINITY, f32::min)
}

pub fn holds(points: &[Spot], [x, y]: Spot) -> bool {
    let sides = points.iter().zip(points.iter().cycle().skip(1));
    sides
        .filter(|(a, b)| {
            (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0]
        })
        .count()
        % 2
        == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_icons_becomes_shapes() {
        let cut = Shape::parse("-c 8,11 2").unwrap();
        assert_eq!(cut.paint, Paint::Cut);
        assert!(cut.depth([8.0, 11.0]) > 1.9 && cut.depth([8.0, 14.0]) < 0.0);
        let line = Shape::parse("l 2 0,0 10,0").unwrap();
        assert!(line.depth([5.0, 0.9]) > 0.0 && line.depth([5.0, 1.1]) < 0.0);
        for bad in ["", "p", "q 1,2", "c 1,2", "p 1,x"] {
            assert!(Shape::parse(bad).is_err(), "{bad}");
        }
    }
}
