//! What a real phone tells about a game while someone plays it: does it start soon, run smoothly, and stay so?

use serde::Deserialize;

use super::speed::{LONG_START, UNSMOOTH};

/// What one page on one phone tells every few seconds.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Reading {
    /// The same for as long as the page is open.
    pub page: u32,
    pub ready_ms: u32,
    /// The longest time without a picture before the game was there.
    pub longest_ms: u32,
    /// Seconds since the game was there.
    pub seconds: u32,
    pub fps: u32,
    /// One picture in twenty took at least so long.
    pub slow_ms: u32,
    /// Width, height and pixel ratio.
    pub screen: (u32, u32, f32),
}

/// The game is judged after its first moments, when pictures and shaders are still being made.
const SETTLED: u32 = 5;
/// So much slower than it was is not chance.
const TIRED: f64 = 0.85;
/// A phone needs this long to get warm.
const WARM: u32 = 20;

/// One page on one phone, from its first reading on.
#[derive(Debug, Default)]
pub struct Visit {
    begun: bool,
    best: u32,
    slow: u32,
    told: Vec<&'static str>,
}

impl Visit {
    /// One line for each reading, and one for each thing that is wrong, the first time it is seen.
    pub fn take(&mut self, it: &Reading) -> Vec<String> {
        let (width, height, ratio) = it.screen;
        let mut lines = Vec::new();
        if !self.begun {
            self.begun = true;
            lines.push(format!(
                "phone {}: {width}x{height} at {ratio:.1}, the game was there after {:.1} s, longest without a picture {} ms",
                it.page,
                f64::from(it.ready_ms) / 1000.0,
                it.longest_ms
            ));
            if it.ready_ms > LONG_START {
                lines.push(self.finding(it, "start", "slow to start: `game-mcp speed` says what takes the time; models made by code at every start belong in files"));
            }
        }
        lines.push(format!(
            "phone {}: {:>4} s  {:>3} fps  slow pictures {} ms",
            it.page, it.seconds, it.fps, it.slow_ms
        ));
        if it.seconds < SETTLED {
            return lines;
        }
        self.best = self.best.max(it.fps);
        let tired = it.seconds > WARM && f64::from(it.fps) < f64::from(self.best) * TIRED;
        // Twice in a row: one slow reading is a message that came in, or a hand that opened the menu.
        self.slow = if tired || it.fps < UNSMOOTH {
            self.slow + 1
        } else {
            0
        };
        if self.slow >= 2 && tired && !self.told.contains(&"tired") {
            lines.push(self.finding(it, "tired", "slower than it was at first: the phone gets warm. Fewer triangles and draw calls, fewer pixels, and half the pictures while nothing happens"));
        } else if self.slow >= 2 && !tired && !self.told.contains(&"slow") {
            lines.push(self.finding(
                it,
                "slow",
                "not smooth: `game-mcp speed` says what takes the time; guide optimise",
            ));
        }
        lines
    }

    fn finding(&mut self, it: &Reading, kind: &'static str, what: &str) -> String {
        self.told.push(kind);
        format!("phone {}: FOUND, {what}", it.page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn visit(ready_ms: u32, readings: &[(u32, u32)]) -> String {
        let mut visit = Visit::default();
        let lines: Vec<String> = readings
            .iter()
            .flat_map(|&(seconds, fps)| {
                visit.take(&Reading {
                    page: 7,
                    ready_ms,
                    seconds,
                    fps,
                    screen: (393, 695, 3.0),
                    ..Reading::default()
                })
            })
            .collect();
        lines.join("\n")
    }

    #[test]
    fn a_good_game_is_left_alone() {
        let good = visit(
            850,
            &[
                (3, 41),
                (4, 50),
                (8, 60),
                (13, 59),
                (30, 45),
                (35, 60),
                (60, 58),
            ],
        );
        assert!(!good.contains("FOUND"), "{good}");
        assert_eq!(good.matches("393x695").count(), 1, "{good}");
        assert!(
            good.contains("after 0.8 s") || good.contains("after 0.9 s"),
            "{good}"
        );
    }

    #[test]
    fn what_is_wrong_is_told_once() {
        // As measured on an iPhone.
        let hot = visit(
            18_449,
            &[
                (3, 55),
                (8, 60),
                (13, 61),
                (25, 47),
                (30, 46),
                (35, 44),
                (40, 45),
            ],
        );
        assert_eq!(hot.matches("FOUND, slow to start").count(), 1, "{hot}");
        assert_eq!(hot.matches("FOUND, slower than it was").count(), 1, "{hot}");
        let slow = visit(900, &[(3, 30), (8, 31), (13, 30), (18, 30)]);
        assert_eq!(slow.matches("FOUND, not smooth").count(), 1, "{slow}");
    }
}
