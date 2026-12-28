//! Recordings of an instrument, each note in several strengths: which one fits, and how it is played.

use anyhow::{Result, ensure};

use super::{
    Stereo,
    song::{Event, Player},
    theory::{Pitch, hertz, note},
};
use crate::domain::{
    random::Dice,
    sound::{RATE, between, loudest_moment, peak},
};

const RATE_F: f32 = RATE as f32;
/// How loud the hardest note is over its loudest 50 ms, before anybody turns it up or down.
pub const HARD: f32 = 0.2;

/// One recording of one note.
#[derive(Debug, Clone)]
pub struct Take {
    samples: Vec<f32>,
    /// None: no note was in its name.
    pitch: Option<Pitch>,
    loud: f32,
}

/// All recordings of one instrument.
#[derive(Debug, Clone)]
pub struct Takes(Vec<Take>);

impl Takes {
    /// `files`: the name of each without its ending, and its samples.
    pub fn new(files: Vec<(String, Vec<f32>)>) -> Result<Self> {
        let count = files.len();
        // Big libraries hold an empty file now and then: the others still make the instrument.
        let takes = files
            .into_iter()
            .filter(|(_, samples)| peak(samples) > 0.0005)
            .map(|(name, samples)| {
                let samples = samples[begins(&samples)..].to_vec();
                Take {
                    pitch: named(&name),
                    loud: loudest_moment(&samples).max(1e-6),
                    samples,
                }
            })
            .collect::<Vec<_>>();
        ensure!(!takes.is_empty(), "all {count} recordings are silent");
        let mut takes = Self(takes);
        takes.tune();
        Ok(takes)
    }

    /// Libraries do not agree on which C is C4, and an old piano is not in tune: the recordings themselves decide.
    fn tune(&mut self) {
        let heard = self
            .0
            .iter()
            .map(|it| it.pitch.and_then(|pitch| heard(&it.samples, pitch)))
            .collect::<Vec<_>>();
        let octaves = (-3..=3).max_by_key(|octave| {
            let same = heard.iter().flatten().filter(|it| it.0 == *octave).count();
            // When it cannot be heard, the names are believed.
            (same, *octave == 0)
        });
        let octaves = octaves.unwrap_or(0);
        let mut offs = heard
            .iter()
            .flatten()
            .filter(|it| it.0 == octaves)
            .map(|it| it.1)
            .collect::<Vec<_>>();
        offs.sort_by(f32::total_cmp);
        let usual = offs.get(offs.len() / 2).copied().unwrap_or(0.0);
        for (take, heard) in self.0.iter_mut().zip(heard) {
            // One that is far from all the others was heard wrong: a short pluck has hardly a height.
            let off = heard
                .filter(|it| it.0 == octaves && (it.1 - usual).abs() < 0.3)
                .map_or(usual, |it| it.1);
            take.pitch = take.pitch.map(|it| it + octaves as f32 * 12.0 + off);
        }
    }

    pub fn has_notes(&self) -> bool {
        self.0.iter().any(|it| it.pitch.is_some())
    }

    /// The lowest and highest note there is a recording of.
    pub fn reach(&self) -> Option<(Pitch, Pitch)> {
        let notes = || self.0.iter().filter_map(|it| it.pitch);
        Some((
            notes().min_by(f32::total_cmp)?,
            notes().max_by(f32::total_cmp)?,
        ))
    }

    /// How long the recording for this note goes on, in seconds, before it has died away.
    pub fn lasts(&self, pitch: Pitch) -> f32 {
        let near = self.near(Some(pitch));
        let lasts = near.iter().map(|&it| {
            let it = &self.0[it];
            let least = peak(&it.samples) * 0.03;
            let last = it
                .samples
                .iter()
                .rposition(|it| it.abs() > least)
                .unwrap_or(0);
            last as f32 / RATE_F
        });
        lasts.fold(0.0, f32::max)
    }

    /// The recordings of the nearest note, from soft to loud: their places.
    fn near(&self, pitch: Option<Pitch>) -> Vec<usize> {
        let far = |it: &Take| match (pitch, it.pitch) {
            (Some(a), Some(b)) => (a - b).abs(),
            _ => 0.0,
        };
        let least = self.0.iter().map(far).fold(f32::MAX, f32::min);
        let mut near = (0..self.0.len())
            .filter(|&i| far(&self.0[i]) < least + 0.6)
            .collect::<Vec<_>>();
        near.sort_by(|&a, &b| self.0[a].loud.total_cmp(&self.0[b].loud));
        near
    }

    /// A hard blow takes a hard recording. The same one is not taken twice in a row.
    fn choose(
        &self,
        pitch: Option<Pitch>,
        force: f32,
        last: &mut Option<usize>,
        dice: &mut Dice,
    ) -> &Take {
        let near = self.near(pitch);
        let wanted = force * (near.len() - 1) as f32;
        let reach = (near.len() as f32 * 0.17).max(1.01);
        let fit = near
            .iter()
            .enumerate()
            .filter(|(i, _)| (*i as f32 - wanted).abs() <= reach)
            .map(|(_, &it)| it)
            .collect::<Vec<_>>();
        let other = fit
            .iter()
            .copied()
            .filter(|&it| Some(it) != *last)
            .collect::<Vec<_>>();
        let from = if other.is_empty() { &fit } else { &other };
        let one = from[dice.below(from.len())];
        *last = Some(one);
        &self.0[one]
    }

    /// One note. `long`: seconds until the key is let go. `before`: the note it slides from.
    pub fn play(
        &self,
        player: &Player,
        event: &Event,
        long: f32,
        before: Option<Pitch>,
        last: &mut Option<usize>,
        dice: &mut Dice,
    ) -> Stereo {
        let take = self.choose(event.pitch, event.force, last, dice);
        let samples = &take.samples;
        let step = |pitch: Option<Pitch>| match (pitch, take.pitch) {
            (Some(pitch), Some(own)) => f64::from(((pitch - own) / 12.0).exp2()),
            // No two blows of a drum are the same.
            _ => 1.0,
        };
        let wanted = step(event.pitch) * f64::from(dice.between(0.9985, 1.0015));
        let from = if event.slides && before.is_some() {
            step(before)
        } else {
            wanted
        };
        let glide = player.glide.unwrap_or(60.0) / 1000.0 * RATE_F;
        let end = samples.len() as f64 - 2.0;
        let release = player.release.unwrap_or(0.09) * RATE_F;
        let key = long * RATE_F;
        let most = if player.rings {
            (end / wanted) as usize
        } else {
            (key + release) as usize
        };
        // A bowed or blown note goes on as long as it is wanted: its middle is played again, one end melted into the other.
        // One that is shorter than a second has no middle: it ends.
        let goes_on = !player.rings && end > f64::from(RATE_F);
        let (a, b) = (end * 0.35, end * 0.8);
        let melt = ((b - a) * 0.4).min(f64::from(RATE_F) * 0.25);
        let gain = strength(event.force) * HARD / take.loud;
        let attack = (player.attack * RATE_F).max(1.0);
        let mut place = 0.0_f64;
        let mut out = Vec::with_capacity(most);
        for i in 0..most {
            let at = if place < b || !goes_on {
                place
            } else {
                a + (place - a) % (b - a)
            };
            let mut now = between(samples, at);
            if goes_on && at > b - melt {
                // Half the turn of a circle, so that it is no softer in the middle.
                let turn = ((at - (b - melt)) / melt) as f32 * std::f32::consts::FRAC_PI_2;
                now = now * turn.cos() + between(samples, at - (b - a)) * turn.sin();
            }
            let i = i as f32;
            let rises = (i / attack).min(1.0);
            let falls = if player.rings || i < key {
                1.0
            } else {
                (1.0 - (i - key) / release).max(0.0).powi(2)
            };
            out.push(now * gain * rises * falls);
            let share = f64::from((i / glide).min(1.0));
            place += from * (wanted / from).powf(share);
            if place >= end && !goes_on {
                break;
            }
        }
        let count = out.len();
        for (i, it) in out.iter_mut().rev().take(200.min(count)).enumerate() {
            *it *= i as f32 / 200.0;
        }
        Stereo::from(out)
    }
}

/// From how hard it is played to how loud it is: 0.72 is 5 dB softer than 1, 0.22 is 20.
pub fn strength(force: f32) -> f32 {
    force.powf(1.6)
}

/// Just before the first sound: what waits in front of it would come late.
fn begins(samples: &[f32]) -> usize {
    let least = peak(samples) * 0.04;
    samples
        .iter()
        .position(|it| it.abs() > least)
        .unwrap_or(0)
        .saturating_sub(90)
}

/// `Cello_A#2_v1`: the part that is a note.
fn named(name: &str) -> Option<Pitch> {
    let parts = || name.split(['_', ' ', '.']);
    let sharp = |it: &str| {
        let mut letters = it.chars();
        let first = letters.next()?.to_ascii_uppercase();
        let rest = letters.as_str();
        // `As3`: a name that may not hold a #.
        let rest = rest
            .strip_prefix('s')
            .map_or(rest.to_owned(), |it| format!("#{it}"));
        note(&format!("{first}{rest}"))
    };
    let upper = parts()
        .filter(|it| it.starts_with(|it: char| it.is_ascii_uppercase()))
        .find_map(sharp);
    upper.or_else(|| parts().find_map(sharp))
}

/// Which octave a recording is in next to its name, and how far it is out of tune in half tones.
fn heard(samples: &[f32], named: Pitch) -> Option<(i32, f32)> {
    let from = (samples.len() / 8).clamp(1500, 9000).min(samples.len());
    let part = &samples[from..(from + 9000).min(samples.len())];
    // How much the wave differs from itself one turn later: 0 is not at all.
    let differs = |pitch: Pitch| {
        let turn = RATE_F / hertz(pitch);
        let count = part.len() as f32 - turn - 2.0;
        if turn < 4.0 || count < turn {
            return f32::MAX;
        }
        let (mut away, mut all) = (0.0, 1e-9);
        for (i, now) in part.iter().take(count as usize).enumerate() {
            let place = i as f32 + turn;
            let (k, share) = (place as usize, place.fract());
            let later = part[k] * (1.0 - share) + part[k + 1] * share;
            away += (now - later).powi(2);
            all += now * now + later * later;
        }
        away / all
    };
    let best = |octave: i32| {
        let middle = named + octave as f32 * 12.0;
        let tries = (-6..=6).map(|it| it as f32 * 0.1);
        tries
            .map(|off| (differs(middle + off), off))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    };
    let all = (-3..=3)
        .filter_map(|octave| best(octave).map(|(away, off)| (octave, away, off)))
        .collect::<Vec<_>>();
    let least = all.iter().map(|it| it.1).fold(f32::MAX, f32::min);
    if least > 0.25 {
        return None;
    }
    // Two turns are as alike as one: the highest that is nearly as good is the note.
    let (octave, _, off) = all.into_iter().rev().find(|it| it.1 < least + 0.06)?;
    // On an edge it was not found, only nearest.
    let off = if off.abs() > 0.55 {
        0.0
    } else {
        fine(&differs, named + octave as f32 * 12.0 + off) - named - octave as f32 * 12.0
    };
    Some((octave, off))
}

fn fine(differs: &impl Fn(Pitch) -> f32, near: Pitch) -> Pitch {
    let tries = (-10..=10).map(|it| near + it as f32 * 0.01);
    tries
        .map(|it| (differs(it), it))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(near, |it| it.1)
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;

    fn string(pitch: Pitch, loud: f32) -> Vec<f32> {
        (0..RATE)
            .map(|i| i as f32 / RATE_F)
            .map(|t| {
                let turn = TAU * hertz(pitch) * t;
                loud * (turn.sin() + 0.6 * (2.0 * turn).sin() + 0.3 * (3.0 * turn).sin())
                    * (-1.5 * t).exp()
            })
            .collect()
    }

    #[test]
    fn a_note_is_read_from_a_name() {
        for (name, pitch) in [
            ("Cello_A#2_v1", 46.0),
            ("BKCtbss_Pizz_As0_v1_rr1", 22.0),
            ("e0_3_f", 16.0),
            ("Eb2_4_mf", 39.0),
            ("Player_vl1_rr1_A-1", 9.0),
        ] {
            assert_eq!(named(name), Some(pitch), "{name}");
        }
        assert_eq!(named("mid_hh_closed_vl4_rr3"), None);
    }

    #[test]
    fn the_recording_decides_the_octave_and_the_tuning() {
        // The library calls it one octave lower than it is, and it is 0.3 too high.
        let files = [48.0, 52.0, 55.0].map(|it| {
            let name = match it as i32 {
                48 => "x_C3",
                52 => "x_E3",
                _ => "x_G3",
            };
            (name.to_owned(), string(it + 12.3, 0.5))
        });
        let takes = Takes::new(files.to_vec()).unwrap();
        for (take, pitch) in takes.0.iter().zip([60.3, 64.3, 67.3]) {
            assert!(
                (take.pitch.unwrap() - pitch).abs() < 0.03,
                "{:?}",
                take.pitch
            );
        }
    }

    #[test]
    fn an_empty_recording_is_left_out_unless_all_are() {
        let empty = || ("x_C4".to_owned(), vec![0.0; 4410]);
        let takes = Takes::new(vec![empty(), ("x_E4".to_owned(), string(64.0, 0.5))]).unwrap();
        assert_eq!(takes.0.len(), 1);
        let error = Takes::new(vec![empty(), empty()]).unwrap_err().to_string();
        assert!(error.contains("all 2"), "{error}");
    }

    #[test]
    fn a_harder_blow_takes_a_louder_recording() {
        let files = (1..=8)
            .map(|it| (format!("hit_{it}"), string(60.0, it as f32 * 0.1)))
            .collect();
        let takes = Takes::new(files).unwrap();
        let mut dice = Dice::new(1, 1);
        let mut loud = |force| {
            (0..20)
                .map(|_| takes.choose(None, force, &mut None, &mut dice).loud)
                .sum::<f32>()
        };
        assert!(loud(1.0) > loud(0.5) * 1.5 && loud(0.5) > loud(0.1) * 1.5);
    }

    #[test]
    fn a_short_recording_ends_and_is_not_played_again() {
        let short = string(57.0, 0.5)[..RATE as usize / 2].to_vec();
        let takes = Takes::new(vec![("a_A3".to_owned(), short)]).unwrap();
        let event = Event {
            at: 0.0,
            long: 8.0,
            pitch: Some(57.0),
            force: 1.0,
            loud: 0.0,
            slides: false,
            place: 0,
        };
        let player = Player::default();
        let mut dice = Dice::new(1, 1);
        let note = takes.play(&player, &event, 4.0, None, &mut None, &mut dice);
        assert!(note.left.len() < RATE as usize * 6 / 10);
    }

    #[test]
    fn a_held_note_goes_on_after_the_end_of_its_recording() {
        let long = (0..RATE * 2)
            .map(|i| (TAU * 220.0 * i as f32 / RATE_F).sin())
            .collect();
        let takes = Takes::new(vec![("a_A3".to_owned(), long)]).unwrap();
        let event = Event {
            at: 0.0,
            long: 8.0,
            pitch: Some(57.0),
            force: 1.0,
            loud: 0.0,
            slides: false,
            place: 0,
        };
        let note = takes.play(
            &Player::default(),
            &event,
            6.0,
            None,
            &mut None,
            &mut Dice::new(1, 1),
        );
        let late = &note.left[RATE as usize * 5..RATE as usize * 5 + 4410];
        assert!(peak(late) > 0.15 && note.left.len() < RATE as usize * 7);
    }
}
