//! Makes music for a game: players, chords and patterns in, layers out that can be turned up and down while it plays.

mod ideas;
mod mix;
mod signs;
mod song;
mod synth;
mod takes;
mod theory;

pub use ideas::{Idea, feels, idea, ideas, styles};
pub use mix::{Mixed, Played, mix};
pub use signs::signs;
pub use song::{Player, Song};
pub use takes::Takes;

/// Left and right, equally long.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stereo {
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

impl From<Vec<f32>> for Stereo {
    fn from(samples: Vec<f32>) -> Self {
        Self {
            left: samples.clone(),
            right: samples,
        }
    }
}

impl Stereo {
    pub fn silent(count: usize) -> Self {
        Self {
            left: vec![0.0; count],
            right: vec![0.0; count],
        }
    }

    pub fn middle(&self) -> Vec<f32> {
        self.left
            .iter()
            .zip(&self.right)
            .map(|(a, b)| (a + b) / 2.0)
            .collect()
    }

    fn sides(&mut self) -> [&mut Vec<f32>; 2] {
        [&mut self.left, &mut self.right]
    }

    fn scale(&mut self, by: f32) {
        for side in self.sides() {
            side.iter_mut().for_each(|it| *it *= by);
        }
    }

    /// Adds another one, from this sample on. What goes over the end is lost.
    fn add(&mut self, other: &Self, at: usize, left: f32, right: f32) {
        for (all, more, by) in [
            (&mut self.left, &other.left, left),
            (&mut self.right, &other.right, right),
        ] {
            let from = at.min(all.len());
            all[from..]
                .iter_mut()
                .zip(more)
                .for_each(|(all, more)| *all += more * by);
        }
    }
}
