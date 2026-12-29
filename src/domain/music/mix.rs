//! From a song to what is heard: every player alone, then all of them together, and at last one level for all.

use std::{collections::BTreeMap, f32::consts::TAU};

use anyhow::{Context, Result, ensure};

use super::{
    Stereo, Takes,
    song::{Echo, Event, Hall, Player, Song, Whole},
    synth::Filter,
};
use crate::domain::{
    random::{Dice, mix as scramble},
    sound::{RATE, convolve, loud_to_the_ear, loudest_at},
};

const RATE_F: f32 = RATE as f32;
const PEAK: f32 = 0.84;
/// What rings on behind the last bar is kept this long, in seconds.
const MOST_TAIL: f32 = 5.0;

/// A part as it is heard: each layer in its own file. All begin together and last the bars and a tail.
#[derive(Debug, Clone)]
pub struct Played {
    pub layers: BTreeMap<String, Stereo>,
    /// Seconds from the first beat until the next part may begin. What is behind it rings into that one.
    pub seconds: f32,
}

impl Played {
    pub fn together(&self) -> Stereo {
        let count = self
            .layers
            .values()
            .map(|it| it.left.len())
            .max()
            .unwrap_or(0);
        let mut all = Stereo::silent(count);
        self.layers.values().for_each(|it| all.add(it, 0, 1.0, 1.0));
        all
    }
}

pub struct Mixed {
    pub parts: BTreeMap<String, Played>,
    /// The parts of `order` one after the other.
    pub whole: Option<Stereo>,
}

impl Song {
    /// One player in one part, alone, in the room.
    pub fn play(&self, part: &str, name: &str, takes: Option<&Takes>) -> Result<Stereo> {
        let whole = self.part(part)?;
        let player = &self.players[name];
        let mut events = self.events(&whole, name)?;
        // The same line of the same player is a little different in each part.
        let mut dice = Dice::new(self.seed, scramble(sum(name) ^ sum(part).rotate_left(7)));
        if let Some(takes) = takes {
            ensure!(
                takes.has_notes() || events.iter().all(|it| it.pitch.is_none()),
                "it plays notes, but no file of `from` has one in its name, as in `Cello_A#2.wav`. Drums are written with x"
            );
        }
        let ends = self.seconds(whole.bars as f32 * self.beats as f32);
        let mut dry = Stereo::silent(((ends + MOST_TAIL) * RATE_F) as usize);
        let stops = match &player.stops {
            Some(other) => self.starts(&whole, other)?,
            None => Vec::new(),
        };
        let loose = player.loose.unwrap_or(5.0);
        let (mut last, mut before) = (None, None);
        // Notes that begin together are one hand: they are late together.
        let (mut hand, mut off) = (f32::MIN, 0.0);
        events.sort_by(|a, b| a.at.total_cmp(&b.at));
        for event in &events {
            if event.at > hand + 1e-4 {
                hand = event.at;
                off = player.late + dice.between(-loose, loose);
            }
            let at = self.seconds(event.at) + (off + player.strum * event.place as f32) / 1000.0;
            let at = at.max(0.0);
            let mut long = self.seconds(event.long) * if player.rings { 1.0 } else { 0.97 };
            let force = (event.force + dice.between(-0.05, 0.05)).clamp(0.05, 1.0);
            let event = Event {
                force,
                ..event.clone()
            };
            let mut note = match (takes, &player.synth) {
                (Some(takes), _) => takes.play(player, &event, long, before, &mut last, &mut dice),
                (None, Some(synth)) => {
                    synth.play(player, &event, long, before, self.seconds(1.0), &mut dice)
                }
                (None, None) => anyhow::bail!("needs `from` or `synth`"),
            };
            if let Some(stop) = stops.iter().find(|it| **it > at + 0.01) {
                long = stop - at;
                cut(&mut note, long);
            }
            let by = 10.0_f32.powf((event.loud + player.loud) / 20.0);
            let mut begins = (at * RATE_F) as usize;
            if player.lands {
                let top = loudest_at(&note.middle());
                // What would come before the part is cut off.
                let early = top.saturating_sub(begins);
                note.sides()
                    .into_iter()
                    .for_each(|it| drop(it.drain(..early)));
                begins = (begins + early).saturating_sub(top);
            }
            dry.add(&note, begins, by, by);
            before = event.pitch;
        }
        self.shape(player, &whole, &mut dry)?;
        Ok(dry)
    }

    /// The seconds at which a player begins a note.
    fn starts(&self, part: &Whole, name: &str) -> Result<Vec<f32>> {
        let late = self.players[name].late / 1000.0;
        let events = self.events(part, name)?;
        Ok(events.iter().map(|it| self.seconds(it.at) + late).collect())
    }

    /// Everything between the instrument and the loudspeaker.
    fn shape(&self, player: &Player, part: &Whole, sound: &mut Stereo) -> Result<()> {
        if let Some([low, high]) = player.between {
            for side in sound.sides() {
                let mut filters = [Filter::default(); 2];
                for it in side.iter_mut() {
                    let above = if low > 0.0 {
                        filters[0].split(*it, low, 0.0).1
                    } else {
                        *it
                    };
                    *it = if high < 18_000.0 {
                        filters[1].split(above, high, 0.0).0
                    } else {
                        above
                    };
                }
            }
        }
        if player.push > 0.0 {
            let loud = 10.0_f32.powf(player.loud / 20.0);
            // Measured against its own level, so that turning it down does not make it cleaner.
            let hard = (1.0 + player.push * 9.0) / loud;
            let even = loud / (1.0 + player.push * 9.0).powf(0.8);
            for side in sound.sides() {
                side.iter_mut()
                    .for_each(|it| *it = (*it * hard).tanh() * even);
            }
        }
        if let Some(duck) = &player.duck {
            let starts = self.starts(part, &duck.other)?;
            let mut next = 0;
            let mut since = f32::MAX;
            for i in 0..sound.left.len() {
                let now = i as f32 / RATE_F;
                if starts.get(next).is_some_and(|it| *it <= now) {
                    since = 0.0;
                    next += 1;
                }
                let share = (since / duck.long).min(1.0);
                // Down in 3 ms, or it clicks.
                let down = (since / 0.003).min(1.0);
                let by = 1.0 - duck.by * down * (1.0 - share * share * (3.0 - 2.0 * share));
                sound.left[i] *= by;
                sound.right[i] *= by;
                since += 1.0 / RATE_F;
            }
        }
        let (left, right) = (
            ((1.0 - player.pan) / 2.0).sqrt() * 1.414,
            ((1.0 + player.pan) / 2.0).sqrt() * 1.414,
        );
        sound.left.iter_mut().for_each(|it| *it *= left);
        sound.right.iter_mut().for_each(|it| *it *= right);
        if let Some(echo) = &player.echo {
            echo.add(sound, self.seconds(echo.beats));
        }
        if player.room > 0.0 {
            self.room.add(sound, player.room);
        }
        Ok(())
    }
}

/// The same number for the same name.
fn sum(name: &str) -> u64 {
    name.bytes().fold(7, |sum, it| {
        sum.wrapping_mul(131).wrapping_add(u64::from(it))
    })
}

fn cut(note: &mut Stereo, long: f32) {
    let ends = (long * RATE_F) as usize;
    for side in note.sides() {
        side.truncate(ends + 400);
        let from = ends.min(side.len());
        let count = side.len() - from;
        side[from..]
            .iter_mut()
            .enumerate()
            .for_each(|(i, it)| *it *= 1.0 - i as f32 / count as f32);
    }
}

impl Echo {
    /// It comes back on the other side, and darker each time.
    fn add(&self, sound: &mut Stereo, seconds: f32) {
        let step = (seconds * RATE_F) as usize;
        let count = sound.left.len();
        let mut wet = Stereo::silent(count);
        let mut dark = [0.0_f32; 2];
        for i in step..count {
            let middle = (sound.left[i - step] + sound.right[i - step]) / 2.0;
            dark[0] += (middle + wet.right[i - step] * self.again - dark[0]) * 0.45;
            dark[1] += (wet.left[i - step] - dark[1]) * 0.45;
            wet.left[i] = dark[0];
            wet.right[i] = dark[1] * self.again.max(0.5);
        }
        sound.add(&wet, 0, self.loud, self.loud);
    }
}

impl Hall {
    fn add(&self, sound: &mut Stereo, much: f32) {
        let count = (self.long * RATE_F) as usize;
        let before = (0.012 * RATE_F) as usize;
        let middle = sound.middle();
        let long = sound.left.len();
        for (side, part) in sound.sides().into_iter().zip([1, 2]) {
            // Not the same on both sides: that is what makes a room wide.
            let mut dice = Dice::new(77, part);
            let mut soft = 0.0_f32;
            let mut tail = vec![0.0; before];
            tail.extend((0..count).map(|i| {
                let share = i as f32 / count as f32;
                soft += (dice.between(-1.0, 1.0) - soft) * (0.9 - self.dark * (0.35 + 0.5 * share));
                soft * (-6.9 * share).exp() * (i as f32 / 300.0).min(1.0)
            }));
            // Without its deep tones: they are what makes a mix muddy.
            let mut filter = Filter::default();
            tail.iter_mut()
                .for_each(|it| *it = filter.split(*it, 180.0, 0.0).1);
            let all = tail.iter().map(|it| it * it).sum::<f32>().sqrt().max(1e-9);
            tail.iter_mut().for_each(|it| *it *= 1.0 / all);
            let wet = convolve(&middle, &tail);
            side.iter_mut()
                .zip(&wet[..long])
                .for_each(|(it, wet)| *it += wet * much);
        }
    }
}

/// Puts the players into their layers and sets one level for the whole song, so that no part jumps out.
pub fn mix(song: &Song, played: Vec<((String, String), Stereo)>) -> Result<Mixed> {
    let layers = song.all_layers();
    let mut parts = BTreeMap::<String, Played>::new();
    for ((part, player), sound) in played {
        let whole = song.part(&part)?;
        let (layer, _) = layers
            .iter()
            .find(|it| it.1.contains(&player.as_str()))
            .context("everyone is in a layer")?;
        let seconds = song.seconds(whole.bars as f32 * song.beats as f32);
        let it = parts.entry(part).or_insert(Played {
            layers: BTreeMap::new(),
            seconds,
        });
        it.layers
            .entry((*layer).to_owned())
            .or_insert_with(|| Stereo::silent(sound.left.len()))
            .add(&sound, 0, 1.0, 1.0);
    }
    let louds = parts
        .iter()
        .map(|(name, it)| (name.clone(), decibel(&it.together())))
        .collect::<BTreeMap<_, _>>();
    let top = louds.values().copied().fold(-120.0, f32::max);
    for (name, part) in &mut parts {
        // Half of the difference stays: a quiet part must still be heard over the steps and the wind.
        let level = (song.level - (top - louds[name]) * 0.5 + song.parts[name].loud).min(-10.0);
        let even = 10.0_f32.powf((level - louds[name]) / 20.0);
        part.layers.values_mut().for_each(|it| it.scale(even));
        let gain = holds(&part.together());
        for sound in part.layers.values_mut() {
            for side in sound.sides() {
                side.iter_mut()
                    .zip(&gain)
                    .for_each(|(it, gain)| *it *= gain);
            }
        }
        end(part);
    }
    let whole = (!song.order.is_empty()).then(|| after_each_other(song, &parts));
    Ok(Mixed { parts, whole })
}

fn decibel(sound: &Stereo) -> f32 {
    20.0 * loud_to_the_ear(&sound.middle()).max(1e-6).log10()
}

/// How far everything has to go down at each moment so that nothing is above [`PEAK`]. It knows a little ahead.
/// All layers get the same, so they still make up the whole.
fn holds(all: &Stereo) -> Vec<f32> {
    const AHEAD: usize = 160;
    let wanted = all
        .left
        .iter()
        .zip(&all.right)
        .map(|(a, b)| (PEAK / a.abs().max(b.abs()).max(1e-6)).min(1.0))
        .collect::<Vec<_>>();
    let back = 1.0 - (-1.0 / (0.09 * RATE_F)).exp();
    let mut now = 1.0_f32;
    let mut least = wanted
        .chunks(AHEAD)
        .map(|it| it.iter().copied().fold(1.0, f32::min))
        .collect::<Vec<_>>();
    least.push(1.0);
    let mut gain = Vec::with_capacity(wanted.len());
    for i in 0..wanted.len() {
        let next = least[i / AHEAD].min(least[(i / AHEAD + 1).min(least.len() - 1)]);
        now = if next < now {
            now + (next - now) * 0.04
        } else {
            now + (next - now) * back
        };
        gain.push(now.min(wanted[i]));
    }
    gain
}

/// Cuts the silence behind the last note off all layers alike.
fn end(part: &mut Played) {
    let all = part.together();
    let last = all
        .left
        .iter()
        .zip(&all.right)
        .rposition(|(a, b)| a.abs().max(b.abs()) > 0.0006)
        .unwrap_or(0);
    let count = (last + 1).max((part.seconds * RATE_F).ceil() as usize);
    for side in part.layers.values_mut().flat_map(Stereo::sides) {
        side.truncate(count);
        let fades = (0.4 * RATE_F) as usize;
        let from = count
            .saturating_sub(fades)
            .max((part.seconds * RATE_F) as usize)
            .min(side.len());
        let left = (side.len() - from).max(1) as f32;
        side[from..]
            .iter_mut()
            .enumerate()
            .for_each(|(i, it)| *it *= 0.5 + 0.5 * (TAU / 2.0 * i as f32 / left).cos());
    }
}

fn after_each_other(song: &Song, parts: &BTreeMap<String, Played>) -> Stereo {
    let all = song
        .order
        .iter()
        .filter_map(|it| parts.get(it))
        .collect::<Vec<_>>();
    let seconds = all.iter().map(|it| it.seconds).sum::<f32>();
    let mut whole = Stereo::silent(((seconds + MOST_TAIL) * RATE_F) as usize);
    let mut at = 0.0;
    for part in all {
        whole.add(&part.together(), (at * RATE_F) as usize, 1.0, 1.0);
        at += part.seconds;
    }
    let last = whole
        .left
        .iter()
        .rposition(|it| it.abs() > 0.0006)
        .unwrap_or(0);
    whole
        .sides()
        .into_iter()
        .for_each(|it| it.truncate(last + 1));
    whole
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::sound::peak;

    fn song(more: &str) -> Song {
        Song::read(&format!(
            r#"{{ "bpm": 120, "key": "A minor", "order": ["calm", "fight"], "layers": {{ "beat": ["kick", "hat"] }},
                "players": {{
                  "kick": {{ "synth": {{ "wave": "sine", "drops": 24, "fades": 0.2, "holds": 0 }}, "range": ["A1", "A2"], "rings": true }},
                  "hat": {{ "synth": {{ "wave": "noise", "fades": 0.05, "holds": 0 }}, "rings": true, "loud": -8 }},
                  "bass": {{ "synth": {{ "dark": 400 }}, "range": ["A1", "A2"], "room": 0.2{more} }} }},
                "parts": {{ "calm": {{ "bars": 2, "chords": "Am | F", "play": {{ "bass": "1 - 5 ." }} }},
                  "fight": {{ "like": "calm", "play": {{ "kick": "x... x... x... x...", "hat": "..x. ..x. ..x. ..x." }} }} }} }}"#
        ))
        .unwrap()
    }

    fn made(song: &Song) -> Mixed {
        let mut played = Vec::new();
        for part in song.parts.keys() {
            for player in song.part(part).unwrap().players() {
                let sound = song.play(part, player, None).unwrap();
                played.push(((part.clone(), player.to_owned()), sound));
            }
        }
        mix(song, played).unwrap()
    }

    #[test]
    fn a_part_lasts_its_bars_and_its_layers_are_equally_long() {
        let mixed = made(&song(""));
        let fight = &mixed.parts["fight"];
        assert_eq!(fight.seconds, 4.0);
        assert_eq!(fight.layers.keys().collect::<Vec<_>>(), ["bass", "beat"]);
        let long = fight
            .layers
            .values()
            .map(|it| it.left.len())
            .collect::<Vec<_>>();
        assert!(
            long[0] == long[1] && long[0] >= 4 * RATE as usize,
            "{long:?}"
        );
        assert!(mixed.whole.unwrap().left.len() >= 8 * RATE as usize);
    }

    #[test]
    fn nothing_is_too_loud_and_the_loudest_part_has_the_level() {
        let mixed = made(&song(r#", "push": 1.0, "loud": 6"#));
        let loud = |part: &str| mixed.parts[part].together();
        assert!(
            ["calm", "fight"]
                .iter()
                .all(|it| peak(&loud(it).left) <= PEAK + 0.001)
        );
        let level = 20.0 * loud_to_the_ear(&loud("fight").middle()).log10();
        assert!((level + 16.0).abs() < 2.0, "{level}");
    }

    #[test]
    fn it_goes_down_for_the_kick() {
        let sound = |more| {
            let song = song(more);
            song.play("fight", "bass", None).unwrap().left
        };
        let ducked = sound(r#", "duck": { "for": "kick", "by": 1.0, "long": 0.2 }"#);
        let free = sound("");
        // The second beat is at half a second, and the bass is held.
        let at = RATE as usize / 2 + 1000..RATE as usize / 2 + 2500;
        assert!(peak(&ducked[at.clone()]) < peak(&free[at]) * 0.5);
    }

    #[test]
    fn the_same_song_is_the_same_twice() {
        let song = song("");
        assert_eq!(
            song.play("calm", "bass", None).unwrap(),
            song.play("calm", "bass", None).unwrap()
        );
    }
}
