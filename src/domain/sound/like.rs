//! Is a sound like the ones that are known to work? It is told in numbers, for those who cannot listen.

use super::Told;

/// Between these two shares of the others it is like them.
const MIDDLE: (f32, f32) = (0.1, 0.9);

/// What differs from the others, with what to do about it.
pub fn unlike(told: &Told, others: &[Told]) -> Vec<String> {
    type Read = fn(&Told) -> f32;
    // What is measured, how much more or less is still the same, and what to do when it is too low or too high.
    const KINDS: [(&str, Read, f32, &str, &str); 6] = [
        (
            "seconds",
            |it| it.seconds,
            0.1,
            "too short: let its tail live",
            "too long: more `damp`, or a shorter `long`",
        ),
        (
            "fades",
            |it| it.fades,
            0.06,
            "over too soon: less `damp`",
            "rings too long: more `damp`, a shorter `room`",
        ),
        (
            "bass",
            |it| it.bass,
            0.1,
            "without weight: a soft, large layer below it",
            "too heavy: a softer low layer",
        ),
        (
            "body",
            |it| it.body,
            0.1,
            "thin: a low thud on the same moment, and `push` 0.4",
            "muffled: less of the low layer",
        ),
        (
            "rises",
            |it| it.rises,
            0.02,
            "begins with a jolt: a `swell`, or let it land later",
            "too slow for a blow: put `lands` of every layer on one second, or cut the recording closer",
        ),
        (
            "bright",
            |it| it.bright,
            0.1,
            "dull: a sharp layer at the blow, or a better recording",
            "too sharp: a larger `size`, less `hard`",
        ),
    ];
    if others.is_empty() {
        return Vec::new();
    }
    KINDS
        .iter()
        .filter_map(|(name, read, same, low, high)| {
            let mut all = others.iter().map(read).collect::<Vec<_>>();
            all.sort_by(f32::total_cmp);
            let at = |share: f32| all[((all.len() - 1) as f32 * share).round() as usize];
            let (least, most) = (at(MIDDLE.0), at(MIDDLE.1));
            let value = read(told);
            let what = if value < least - same {
                low
            } else if value > most + same {
                high
            } else {
                return None;
            };
            Some(format!(
                "{name} is {value:.2}, the others have {least:.2} to {most:.2}; {what}"
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ice(bright: f32, fades: f32) -> Told {
        Told {
            seconds: 0.8,
            lands: 0.03,
            loudness: -12.0,
            on_a_phone: 1.0,
            bass: 0.0,
            body: 0.1,
            bright,
            rises: 0.01,
            fades,
            findings: Vec::new(),
        }
    }

    #[test]
    fn a_dull_sound_that_rings_too_long_is_named() {
        let real = [ice(0.6, 0.2), ice(0.75, 0.3), ice(0.9, 0.4)];
        let found = unlike(&ice(0.14, 0.9), &real);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].starts_with("fades is 0.90") && found[1].contains("dull"));
        assert!(unlike(&ice(0.7, 0.3), &real).is_empty());
        assert!(unlike(&ice(0.1, 9.0), &[]).is_empty());
    }
}
