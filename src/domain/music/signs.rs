//! What gives a machine away, and what no ear would forgive: found in the notes, for those who cannot listen.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;

use super::{
    Song, Takes,
    song::{Event, Whole},
    theory::{Chord, name},
};

/// One line for each, with what to do about it. To follow all of them does not make a song good: only a listener knows.
pub fn signs(song: &Song, takes: &BTreeMap<String, Takes>) -> Result<Vec<String>> {
    let parts = song
        .parts
        .keys()
        .map(|name| Ok((name.as_str(), song.part(name)?)))
        .collect::<Result<Vec<_>>>()?;
    let mut found = of_the_song(song, &parts);
    for (name, part) in &parts {
        if let Some(text) = same_bars(song, part)? {
            found.push(format!("part `{name}`: {text}"));
        }
        if let Some(text) = unused_chords(song, part)? {
            found.push(format!("part `{name}`: {text}"));
        }
        if let Some(text) = again_so_soon(song, name, part) {
            found.push(format!("part `{name}`: {text}"));
        }
        for player in part.players() {
            let events = song.events(part, player)?;
            let about = format!("part `{name}`, `{player}`: ");
            let mut say = |text: String| found.push(format!("{about}{text}"));
            if let Some(text) = no_breath(song, part, &events) {
                say(text);
            }
            if let Some(text) = strange(song, part, &events)? {
                say(text);
            }
            if let Some(text) = takes
                .get(player)
                .and_then(|it| too_far(song, player, it, &events))
            {
                say(text);
            }
        }
    }
    Ok(found)
}

fn of_the_song(song: &Song, parts: &[(&str, Whole)]) -> Vec<String> {
    // What is heard once is not a part to compare.
    let long = parts
        .iter()
        .map(|it| &it.1)
        .filter(|it| !it.once)
        .collect::<Vec<_>>();
    let players = |it: &Whole| it.players().map(str::to_owned).collect::<BTreeSet<_>>();
    let chords = |it: &&Whole| {
        song.chords(it)
            .unwrap_or_default()
            .into_iter()
            .map(|it| it.1)
            .collect::<Vec<_>>()
    };
    let all_same = |same: &dyn Fn(&Whole, &Whole) -> bool| {
        long.len() > 1 && long.windows(2).all(|it| same(it[0], it[1]))
    };
    let sizes = song
        .order
        .iter()
        .filter_map(|it| song.part(it).ok())
        .map(|it| it.players().count())
        .collect::<Vec<_>>();
    // Machines may be on the beat: that is their charm.
    let has_people = song.players.len() > 2 && song.players.values().any(|it| it.from.is_some());
    [
        (all_same(&|a, b| players(a) == players(b)), "every part has the same players: let one wait, or leave"),
        (
            all_same(&|a, b| !chords(&a).is_empty() && chords(&a) == chords(&b)),
            "every part has the same chords: give one part others, or another order",
        ),
        (
            !long.is_empty() && long.iter().all(|it| is_worn(song, it)),
            "the chords that everybody takes: sevenths and ninths, a chord from outside, or another scale; `music ideas` has some",
        ),
        (
            has_people && song.players.values().all(|it| it.late == 0.0),
            "everybody is on the beat: `late` 8 to 20 for a lazy bass or snare, -5 to -10 for one who pushes",
        ),
        (
            has_people && song.players.values().all(|it| it.loose == Some(0.0)),
            "no hand misses by a millisecond: `loose` 3 to 8 for people, 0 for machines only",
        ),
        (
            sizes.len() > 2 && sizes.windows(2).all(|it| it[0] <= it[1]) && sizes.first() < sizes.last(),
            "`order` only grows: take players away before the best moment",
        ),
        (
            song.players.len() > 2 && song.players.values().all(|it| (0.0..=1.0).contains(&it.loud)),
            "everybody is equally loud: `loud` is in dB, 0 as it is and -6 half as loud. Bass -4, tune -6, chords -10, hi-hat -16",
        ),
        (
            song.players.len() > 2 && song.players.values().all(|it| it.room == 0.0),
            "nobody is in the room: `room` 0.1 to 0.5 for each player, more for who is far away",
        ),
        (song.players.values().all(|it| it.pan == 0.0) && song.players.len() > 3, "everybody stands in the middle: `pan` some to the sides"),
    ]
    .into_iter()
    .filter(|it| it.0)
    .map(|it| it.1.to_owned())
    .collect()
}

/// Only plain chords, and only those of a thousand songs: I IV V vi, or i VI III VII.
fn is_worn(song: &Song, part: &Whole) -> bool {
    let Ok(chords) = song.chords(part) else {
        return false;
    };
    let home = song.key().map_or(0, |it| it.root as i32);
    let above = |it: &Chord| (it.root - home).rem_euclid(12);
    let is_plain = |it: &Chord| matches!(it.tones[..], [0, 3 | 4, 7]);
    let roots = chords
        .iter()
        .map(|it| above(&it.1))
        .collect::<BTreeSet<_>>();
    let all_in = |known: [i32; 4]| roots.iter().all(|it| known.contains(it));
    roots.len() > 1
        && chords.iter().all(|it| is_plain(&it.1))
        && (all_in([0, 5, 7, 9]) || all_in([0, 3, 8, 10]))
}

/// Drums that all play the same bar over and over. One of them alone may: a hi-hat does.
fn same_bars(song: &Song, part: &Whole) -> Result<Option<String>> {
    let lines = part
        .players()
        .map(|player| song.events(part, player))
        .collect::<Result<Vec<_>>>()?;
    let drums = lines
        .iter()
        .filter(|it| !it.is_empty() && it.iter().all(|it| it.pitch.is_none()))
        .collect::<Vec<_>>();
    let beats = song.beats as f32;
    let bar = |i: u32| {
        let from = i as f32 * beats;
        let inside = |it: &&Event| (from - 0.01..from + beats - 0.01).contains(&it.at);
        let told = |it: &Event| {
            (
                ((it.at - from) * 48.0).round() as i32,
                (it.force * 100.0) as i32,
            )
        };
        drums
            .iter()
            .map(|line| line.iter().filter(inside).map(told).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    };
    let is_same = part.bars >= 8 && !drums.is_empty() && (1..part.bars).all(|i| bar(i) == bar(0));
    Ok(is_same.then(|| {
        format!(
            "the drums play the same bar {} times: change the fourth or the eighth, or leave a hit out",
            part.bars
        )
    }))
}

/// Chords are written, but everybody plays notes of his own: they are not heard.
fn unused_chords(song: &Song, part: &Whole) -> Result<Option<String>> {
    let is_written = !song.chords(part)?.is_empty();
    let is_heard = part.lines().any(|it| {
        it.split([' ', '|', '+', '~'])
            .any(|it| it.starts_with(|sign: char| sign == 'c' || sign.is_ascii_digit()))
    });
    Ok((is_written && !is_heard).then(|| {
        "nobody plays its `chords`: give a player `c` for the whole chord, or `1 3 5` for its notes".to_owned()
    }))
}

/// What comes back every ten seconds is a nuisance after two minutes.
fn again_so_soon(song: &Song, name: &str, part: &Whole) -> Option<String> {
    let long = |it: &Whole| song.seconds((it.bars * song.beats) as f32);
    let next = song.parts[name].then.as_ref();
    let next = next.and_then(|it| song.part(it).ok());
    let all = long(part) + next.map_or(0.0, |it| long(&it));
    (!part.once && all < 12.0).then(|| {
        format!("comes back every {all:.0} seconds: 8 or 16 bars, and a second version with `then`")
    })
}

/// A tune without a rest cannot be sung.
fn no_breath(song: &Song, part: &Whole, events: &[Event]) -> Option<String> {
    let heights = events.iter().filter_map(|it| it.pitch).collect::<Vec<_>>();
    let mean = heights.iter().sum::<f32>() / heights.len().max(1) as f32;
    let begins = events
        .iter()
        .map(|it| (it.at * 48.0) as i32)
        .collect::<BTreeSet<_>>();
    // One note at a time, high, and with a rhythm: not a carpet and not a bass.
    let is_tune = !heights.is_empty() && mean > 62.0 && begins.len() == events.len();
    let lengths = events
        .iter()
        .map(|it| (it.long * 48.0) as i32)
        .collect::<BTreeSet<_>>();
    let all = part.bars as f32 * song.beats as f32;
    let sounds = events.iter().map(|it| it.long).sum::<f32>();
    (is_tune && lengths.len() > 2 && part.bars >= 4 && sounds > all * 0.93)
        .then(|| "a tune that never breathes: a rest at the end of each phrase".to_owned())
}

/// Notes that are neither in the chord nor in the key.
fn strange(song: &Song, part: &Whole, events: &[Event]) -> Result<Option<String>> {
    let key = song.key()?;
    let chords = song.chords(part)?;
    let strange = events.iter().filter(|it| {
        let chord = chords
            .iter()
            .rev()
            .find(|chord| chord.0 <= it.at + 0.01)
            .map(|it| &it.1);
        let is_in = |pitch: f32| {
            key.holds(pitch)
                || chord.is_some_and(|it| {
                    let above = (pitch - it.root as f32).rem_euclid(12.0);
                    it.tones
                        .iter()
                        .any(|tone| (f32::from(tone % 12) - above).abs() < 0.26)
                })
        };
        it.long >= 0.5 && it.pitch.is_some_and(|it| !is_in(it))
    });
    let places = strange
        .map(|it| {
            format!(
                "{} at {}.{}",
                it.pitch.map(name).unwrap_or_default(),
                (it.at / song.beats as f32) as u32 + 1,
                ((it.at % song.beats as f32 + 1.0) * 100.0).round() / 100.0
            )
        })
        .collect::<Vec<_>>();
    Ok((!places.is_empty()).then(|| {
        let shown = places
            .iter()
            .take(6)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "neither in the chord nor in the key, by bar.beat: {shown}{}. Meant so?",
            if places.len() > 6 { ", ..." } else { "" }
        )
    }))
}

/// Notes the recordings do not reach, or that are held longer than they ring.
fn too_far(song: &Song, player: &str, takes: &Takes, events: &[Event]) -> Option<String> {
    let (low, high) = takes.reach()?;
    let notes = || events.iter().filter_map(|it| Some((it.pitch?, it.long)));
    let far = |it: f32| (low - it).max(it - high);
    let worst = notes().max_by(|a, b| far(a.0).total_cmp(&far(b.0)))?.0;
    if far(worst) > 5.0 {
        return Some(format!(
            "{} is {:.0} half tones beyond its recordings, {} to {}, and will sound like a toy: a `range` that begins at {} or above and ends an octave or more higher, no `^` or `_`, or another instrument",
            name(worst),
            far(worst),
            name(low),
            name(high),
            name(low)
        ));
    }
    if song.players[player].rings {
        return None;
    }
    let short = notes()
        .filter(|it| {
            let lasts = takes.lasts(it.0);
            lasts < 1.0 && song.seconds(it.1) > lasts * 1.8
        })
        .map(|it| name(it.0))
        .collect::<BTreeSet<_>>();
    // A pluck fades by itself; one or two that are held do no harm.
    (short.len() > 2).then(|| {
        let short = short.into_iter().collect::<Vec<_>>().join(", ");
        format!("{short} are held longer than their recordings ring: shorter notes, or another instrument")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(parts: &str) -> String {
        let song = Song::read(&format!(
            r#"{{ "bpm": 100, "key": "C major", "players": {{
                "tune": {{ "synth": {{}}, "range": ["C5", "C6"], "pan": 0.2 }},
                "bass": {{ "synth": {{}}, "range": ["C2", "C3"], "late": 10 }},
                "kick": {{ "synth": {{}} }}, "hat": {{ "synth": {{}} }} }}, "parts": {{ {parts} }} }}"#
        ));
        signs(&song.unwrap(), &BTreeMap::new()).unwrap().join("\n")
    }

    #[test]
    fn a_loop_without_a_change_is_told() {
        let text = found(
            r#""a": { "bars": 8, "chords": "C", "play": { "kick": "x...", "bass": "1" } }, "b": { "bars": 8, "chords": "C", "play": { "kick": "x... | x... | x... | x.xx", "bass": "1" } }"#,
        );
        assert!(
            text.contains("part `a`: the drums play the same bar 8 times"),
            "{text}"
        );
        assert!(!text.contains("part `b`:"), "{text}");
        assert!(
            text.contains("same players") && text.contains("same chords"),
            "{text}"
        );
    }

    #[test]
    fn what_a_beginner_forgets_is_told() {
        let text = found(
            r#""a": { "bars": 2, "chords": "C", "play": { "kick": "x...", "tune": "D5 . . ." } }"#,
        );
        for word in [
            "`loud` is in dB",
            "nobody is in the room",
            "nobody plays its `chords`",
            "every 5 seconds",
        ] {
            assert!(text.contains(word), "{word}: {text}");
        }
    }

    #[test]
    fn a_tune_that_never_breathes_and_a_strange_note_are_told() {
        let text = found(
            r#""a": { "bars": 4, "chords": "C", "play": { "tune": "1 2 3 - | 5 - - 4 | 3 2 - 1 | 2 - - -" } }"#,
        );
        assert!(text.contains("never breathes"), "{text}");
        let text = found(
            r#""a": { "bars": 4, "chords": "C", "play": { "tune": "1 2 3 . | F#5 - . ." } }"#,
        );
        assert!(text.contains("F#5 at 2.1, F#5 at 4.1"), "{text}");
    }
}
